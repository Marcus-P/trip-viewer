#!/usr/bin/env python3
"""Compare exact scanner revisions, with test-only counters and read-only media."""
import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile

FIXTURE = Path(__file__).with_name("metadata_benchmark_fixture.rs")


def run(*args, **kwargs):
    return subprocess.run(args, check=True, **kwargs)


def patch(path, before, after, count=1):
    text = path.read_text()
    if text.count(before) != count:
        raise RuntimeError(f"Unexpected benchmark anchor in {path.name}")
    path.write_text(text.replace(before, after))


def build(repo, revision, work, candidate):
    # The source snapshots are small. Both builds share one Cargo target.
    with tempfile.TemporaryDirectory(prefix="source-", dir=work) as temporary:
        root = Path(temporary)
        bundle = root / "source.tar"
        with bundle.open("wb") as file:
            run("git", "-C", str(repo), "archive", revision, stdout=file)
        run("tar", "-xf", str(bundle), "-C", str(root))
        bundle.unlink()
        source = root / "src-tauri/src"
        with (source / "metadata/mod.rs").open("a") as file:
            for name in ("BENCH_PROBES", "BENCH_HITS", "BENCH_MISSES"):
                file.write(f"\n#[cfg(test)]\npub(crate) static {name}: std::sync::atomic::AtomicUsize"
                           " = std::sync::atomic::AtomicUsize::new(0);\n")
        anchor = "pub fn probe(path: &Path) -> Result<ChannelMeta, AppError> {"
        patch(source / "metadata/mp4_probe.rs", anchor, anchor + "\n    #[cfg(test)]\n"
              "    super::BENCH_PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);")
        if candidate:
            anchor = "return Ok(meta.clone());"
            patch(source / "metadata/cache.rs", anchor,
                  "#[cfg(test)]\ncrate::metadata::BENCH_HITS.fetch_add(1, "
                  "std::sync::atomic::Ordering::Relaxed);\n" + anchor, count=2)
            anchor = "self.probe_with(path, || mp4_probe::probe(path))"
            patch(source / "metadata/cache.rs", anchor,
                  "self.probe_with(path, || {\n"
                  "#[cfg(test)]\n"
                  "crate::metadata::BENCH_MISSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);\n"
                  "mp4_probe::probe(path)\n"
                  "})")
        shutil.copyfile(FIXTURE, source / "scan/metadata_benchmark_fixture.rs")
        with (source / "scan/mod.rs").open("a") as file:
            file.write("\n#[cfg(test)]\nmod metadata_benchmark_fixture;\n")
        env = {**os.environ, "CARGO_TARGET_DIR": str(work / "target"), "CARGO_INCREMENTAL": "0",
               "CARGO_PROFILE_TEST_DEBUG": "0"}
        cargo = run("cargo", "test", "--locked", "--lib", "--no-run", "--message-format=json",
                    cwd=root / "src-tauri", stdout=subprocess.PIPE, text=True, env=env)
        binary = next(message["executable"] for message in map(json.loads, cargo.stdout.splitlines())
                      if message.get("reason") == "compiler-artifact" and message.get("executable")
                      and message.get("profile", {}).get("test")
                      and message.get("target", {}).get("name") == "tripviewer_lib")
        result = work / ("candidate" if candidate else "stock")
        shutil.copy2(binary, result)
        return result


# Run only mount utilities with sudo, in a private namespace. The source root
# and every mounted entry are read-only. Scratch stays on the source volume,
# separately from the owner archive; no original footage is copied.
MOUNTS = r'''
source=$1
scratch=$2
uid=$3
gid=$4
shift 4
mount --bind -- "$source" "$source"
mount -o remount,bind,ro -- "$source"
for role in stock candidate; do
    view=$scratch/$role
    for entry in "$source"/* "$source"/.[!.]* "$source"/..?*; do
        [[ ! -L "$entry" && -e "$entry" ]] || continue
        name=${entry##*/}
        case "$name" in .tripviewer|Timelapses) continue ;; esac
        target=$view/$name
        [[ -d "$entry" || -f "$entry" ]] || continue
        [[ ! -L "$target" && -e "$target" ]] || exit 1
        mount --bind -- "$entry" "$target"
        mount -o remount,bind,ro -- "$target"
        case ",$(findmnt -rn -o VFS-OPTIONS --target "$target")," in
            *,ro,*) ;;
            *) echo "Read-only verification failed" >&2; exit 1 ;;
        esac
    done
done
exec setpriv --reuid "$uid" --regid "$gid" --init-groups -- "$@"
'''


def sample(binary, root, repetitions, *, compare_full=False):
    env = {**os.environ, "TRIPVIEWER_BENCH_VIEW": str(root),
           "TRIPVIEWER_BENCH_REPETITIONS": str(repetitions),
           "TRIPVIEWER_BENCH_COMPARE_FULL": "1" if compare_full else "0"}
    with tempfile.TemporaryFile() as output:
        child = subprocess.Popen([binary, "--exact", "scan::metadata_benchmark_fixture::metadata_acceptance_scan",
                                  "--nocapture", "--test-threads=1"],
                                 stdout=output, stderr=output, env=env)
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        output.seek(0)
        rows = [json.loads(line[len("METADATA-BENCH "):])
                for line in output.read().decode(errors="replace").splitlines()
                if line.startswith("METADATA-BENCH ")]
    if child.returncode or len(rows) != repetitions:
        raise RuntimeError("The scanner fixture failed; no private scan log was retained.")
    return {"scans": rows, "cpu_user_seconds": usage.ru_utime,
            "cpu_system_seconds": usage.ru_stime, "peak_rss_kib": usage.ru_maxrss,
            "input_blocks": usage.ru_inblock, "output_blocks": usage.ru_oublock}


def measure(scratch, stock, candidate):
    stock_view, candidate_view = (scratch / name for name in ("stock", "candidate"))
    result = {
        "stock_initial_and_same_process": sample(stock, stock_view, 2),
        "candidate_initial_and_same_process": sample(candidate, candidate_view, 2),
        "stock_restart": sample(stock, stock_view, 1),
        "candidate_restart": sample(candidate, candidate_view, 1),
    }
    cache = candidate_view / ".tripviewer/metadata_cache.db"
    cache.unlink(missing_ok=True)
    result["candidate_after_cache_deletion"] = sample(candidate, candidate_view, 1)
    scans = [scan for group in result.values() for scan in group["scans"]]
    result["metadata_matches_across_scans"] = len({(
        s["metadata_digest"], s["trips"], s["segments"], s["errors"],
    ) for s in scans}) == 1
    print(json.dumps(result))


def archive_arg(value):
    path = Path(value).expanduser().resolve(strict=True)
    if not path.is_dir() or path == path.parent:
        raise argparse.ArgumentTypeError("Use the existing test archive directory.")
    for line in Path("/proc/self/mountinfo").read_text().splitlines():
        target = re.sub(r"\\([0-7]{3})", lambda match: chr(int(match[1], 8)), line.split()[4])
        if target.startswith(str(path) + "/"):
            raise argparse.ArgumentTypeError("Choose an archive without nested mounts.")
    return path


def create_view(archive, view):
    # Precreate mount targets unprivileged. NTFS may ignore chmod/chown.
    (view / ".tripviewer").mkdir(parents=True)
    for entry in archive.iterdir():
        if entry.name in (".tripviewer", "Timelapses") or entry.is_symlink():
            continue
        if entry.is_dir():
            (view / entry.name).mkdir()
        elif entry.is_file():
            (view / entry.name).touch(exist_ok=False)


def create_views(archive, scratch):
    for role in ("stock", "candidate"):
        create_view(archive, scratch / role)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measure", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("paths", nargs="*")
    parser.add_argument("--repo", type=Path)
    parser.add_argument("--base")
    parser.add_argument("--candidate")
    parser.add_argument("--nvme", type=archive_arg)
    parser.add_argument("--usb", type=archive_arg)
    args = parser.parse_args()
    if args.measure:
        measure(*map(Path, args.paths))
        return
    if not all((args.repo, args.base, args.candidate, args.nvme, args.usb)):
        parser.error("Provide the Git checkout, exact revisions and both test archives.")
    if any(not re.fullmatch(r"[a-f0-9]{40}", sha) for sha in (args.base, args.candidate)):
        parser.error("Use full commit IDs.")
    if args.nvme == args.usb or args.nvme in args.usb.parents or args.usb in args.nvme.parents:
        parser.error("Use separate NVMe and USB test archives.")
    repo = args.repo.resolve()
    run("git", "-C", str(repo), "merge-base", "--is-ancestor", args.base, args.candidate)
    work = Path.home() / ".cache" / ("tripviewer-metadata-" + args.candidate[:7])
    reports = Path.home() / "Downloads/TripViewer-metadata-reports"
    if any(path.resolve().is_relative_to(archive) for path in (work, reports)
           for archive in (args.nvme, args.usb)):
        parser.error("Choose test archives outside the build and report folders.")
    work.mkdir(parents=True, exist_ok=True)
    stock = build(repo, args.base, work, False)
    candidate = build(repo, args.candidate, work, True)
    for binary in (stock, candidate):
        run(str(binary), "--exact", "scan::metadata_benchmark_fixture::metadata_acceptance_replacement")
    rustc = run("rustc", "--version", capture_output=True, text=True).stdout.strip()
    result = {"upstream": args.base, "candidate": args.candidate, "os": platform.platform(),
              "logical_cpu_count": os.cpu_count(), "rustc": rustc,
              "cpu_model": next((line.split(":", 1)[1].strip()
                                for line in Path("/proc/cpuinfo").read_text().splitlines()
                                if line.startswith("model name") and ":" in line), None),
              "synthetic_source_replacement_passed": True, "profile": "test, debug info disabled", "os_cache": "uncontrolled", "workloads": {}}
    for label, archive in (("nvme", args.nvme), ("usb", args.usb)):
        print(f"Messtyp: {label}. Aufnahmen werden schreibgeschützt eingebunden.", flush=True)
        try:
            workspace = tempfile.TemporaryDirectory(prefix=".tripviewer-metadata-", dir=archive.parent)
        except PermissionError:
            workspace = tempfile.TemporaryDirectory(prefix="views-", dir=work)
        with workspace as temp:
            scratch = Path(temp)
            create_views(archive, scratch)
            data = run("sudo", "unshare", "--mount", "--propagation", "private", "/bin/bash", "-eu", "-c",
                       MOUNTS, "metadata-acceptance", str(archive), str(scratch), str(os.getuid()),
                       str(os.getgid()), "/usr/bin/python3", str(Path(__file__).resolve()), "--measure",
                       str(scratch), str(stock), str(candidate), stdout=subprocess.PIPE, text=True)
            result["workloads"][label] = json.loads(data.stdout)
            media_fs = run("findmnt", "-n", "-o", "FSTYPE", "--target", str(archive),
                           stdout=subprocess.PIPE, text=True).stdout.strip()
            result["workloads"][label]["filesystem"] = media_fs
            result["workloads"][label]["cache_on_same_filesystem"] = scratch.stat().st_dev == archive.stat().st_dev
    result["metadata_matches_across_drives"] = (
        result["workloads"]["nvme"]["stock_restart"]["scans"][0]["metadata_digest"]
        == result["workloads"]["usb"]["stock_restart"]["scans"][0]["metadata_digest"]
    )
    reports.mkdir(parents=True, mode=0o700, exist_ok=True)
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")
    output = reports / f"metadata-{stamp}.json"
    with output.open("x", encoding="utf-8") as file:
        json.dump(result, file, indent=2)
        file.write("\n")
    print(output)


if __name__ == "__main__":
    main()
