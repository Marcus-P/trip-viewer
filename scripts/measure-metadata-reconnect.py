#!/usr/bin/env python3
"""Run the requested old/new USB-reconnect comparison with isolated state."""
import argparse
import csv
import datetime
import hashlib
import importlib.util
import json
import os
import platform
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

TOOLS = Path(__file__).resolve().parent
BASE = "2370047fe01257ebb53fd40bdabaf070b53a9e77"
CANDIDATE = "1954156b51d96f60253d9d17f90bf076527716a8"
PHASES = {
    "after_first_reconnect": ("old_first", "old_control", "new_build", "new_warm"),
    "after_second_reconnect": ("new_first", "new_control"),
}
TEST_FILTER = "scan::metadata_benchmark_fixture::metadata_acceptance_"
COMPATIBILITY_TESTS = (
    "metadata::cache::tests::stale_corrupt_and_incompatible_cache_is_disposable",
    "metadata::cache::tests::an_archive_behind_a_symlink_is_cached",
)
PUBLIC_MOUNT_OPTIONS = frozenset({
    "rw", "ro", "sync", "async", "dirsync", "noatime", "relatime",
    "strictatime", "nodiratime", "lazytime", "flush", "discard",
    "noexec", "nosuid", "nodev", "windows_names", "big_writes",
})

spec = importlib.util.spec_from_file_location("metadata_benchmark", TOOLS / "measure-metadata-cache.py")
bench = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bench)

# The view, including its one private cache, stays on the removable filesystem.
# Iterate the prepared placeholders here rather than walking source recordings.
MOUNTS = r'''
source=$1
view=$2
uid=$3
gid=$4
shift 4
require_ro() {
    case ",$(findmnt -rn -o VFS-OPTIONS --target "$1")," in
      *,ro,*) ;;
      *) echo "Read-only mount verification failed." >&2; exit 1 ;;
    esac
}
mount --bind -- "$source" "$source"
mount -o remount,bind,ro -- "$source"
require_ro "$source"
shopt -s dotglob nullglob
for target in "$view"/*; do
    name=${target##*/}
    [[ "$name" != .tripviewer ]] || continue
    entry=$source/$name
    [[ -e "$entry" && ! -L "$entry" && ! -L "$target" ]] || exit 1
    mount --bind -- "$entry" "$target"
    mount -o remount,bind,ro -- "$target"
    require_ro "$target"
done
exec setpriv --reuid "$uid" --regid "$gid" --init-groups -- "$@"
'''


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def disk_sequence(major_minor):
    node = Path("/sys/dev/block") / major_minor
    try:
        device = node.resolve(strict=True)
        for directory in (device, device.parent):
            sequence = directory / "diskseq"
            if sequence.is_file():
                return int(sequence.read_text().strip())
    except (OSError, ValueError):
        pass
    return None


def inspect_mount(archive):
    """Keep the UUID, mountpoint and kernel identity strictly in memory."""
    info = json.loads(command("findmnt", "--json", "--first-only", "--target", str(archive),
                              "--output", "TARGET,SOURCE,FSTYPE,OPTIONS,UUID,MAJ:MIN"))
    mount, = info["filesystems"]
    if not mount.get("uuid"):
        device = str(mount.get("source", "")).split("[", 1)[0]
        if device.startswith("/dev/"):
            mount["uuid"] = command("lsblk", "-dnro", "UUID", "--", device)
    if not mount.get("uuid") or not mount.get("maj:min"):
        raise RuntimeError("Die USB-Partition hat keine prüfbare Dateisystem-UUID.")
    return mount


def public_mount(mount):
    return {
        "filesystem": mount["fstype"],
        "mount_flags": sorted(set(mount["options"].split(",")) & PUBLIC_MOUNT_OPTIONS),
    }


def verify_mount(before, after):
    if (before["uuid"].casefold() != after["uuid"].casefold()
            or before["target"] != after["target"]
            or public_mount(before) != public_mount(after)):
        raise RuntimeError("Dateisystem-Identität, Mountpunkt oder relevante Mount-Optionen haben sich geändert.")


def confirm_reconnection(archive, mount, number, terminal):
    subprocess.run(["sudo", "-v"], check=True)
    before = disk_sequence(mount["maj:min"])
    print(f"\nWiederverbindung {number}/2. Der Benchmark greift jetzt nicht auf die HDD zu.\n"
          "1. USB-HDD in Ubuntu sicher auswerfen. Wenn Ubuntu das Auswerfen verweigert, "
          "nicht abziehen.\n"
          "2. USB-Verbindung trennen und die HDD wieder anschließen.\n"
          "3. Den Datenträger im Ubuntu-Dateimanager öffnen und den Dateimanager wieder schließen. "
          "Keine Videos öffnen.\n"
          "4. Erst dann hier Enter drücken.", flush=True)
    if not terminal.readline():
        raise RuntimeError("Keine Bestätigung erhalten.")
    confirmed = time.monotonic_ns()
    remounted = inspect_mount(bench.archive_arg(str(archive)))
    verify_mount(mount, remounted)
    after = disk_sequence(remounted["maj:min"])
    checked = before is not None and after is not None
    if checked and before == after:
        raise RuntimeError("Der Kernel meldet keine neu verbundene Disk-Instanz. Messung gestoppt.")
    return {"number": number, "uuid_matched": True,
            "kernel_disk_instance_changed": True if checked else None}, confirmed


def binary_stamp(path):
    stat = path.stat()
    return [stat.st_size, stat.st_mtime_ns]


def build_pair(repo, work, rustc):
    helpers = (TOOLS / "measure-metadata-cache.py", TOOLS / "metadata_benchmark_fixture.rs")
    identity = [BASE, CANDIDATE, rustc, *[hashlib.sha256(p.read_bytes()).hexdigest() for p in helpers]]
    receipt = work / "build-receipt.json"
    binaries = [work / name for name in ("stock", "candidate")]
    cached = json.loads(receipt.read_text()) if receipt.is_file() else {}
    if (cached.get("identity") == identity and all(p.is_file() for p in binaries)
            and cached.get("stamps") == [binary_stamp(p) for p in binaries]):
        return binaries
    if shutil.disk_usage(work).free < 8 * 1024**3:
        raise RuntimeError("Für beide Scanner-Builds zuerst mindestens 8 GiB auf der NVMe freigeben.")
    print("Baue beide Scanner lokal vor dem ersten Auswurf.", flush=True)
    for revision, candidate in ((BASE, False), (CANDIDATE, True)):
        bench.build(repo, revision, work, candidate)
    for binary in binaries:
        subprocess.run([binary, "--exact", TEST_FILTER + "replacement"], check=True)
    for test in COMPATIBILITY_TESTS:
        output = command(binaries[1], "--exact", test)
        if "1 passed;" not in output:
            raise RuntimeError("Ein Upstream-Kompatibilitätstest konnte nicht bestätigt werden.")
    receipt.write_text(json.dumps({"identity": identity, "stamps": [binary_stamp(p) for p in binaries]}))
    return binaries


def measure_phase(name, view, stock, candidate, confirmed):
    for index, label in enumerate(PHASES[name]):
        binary = stock if label.startswith("old_") else candidate
        elapsed = (time.monotonic_ns() - confirmed) / 1e6 if not index else None
        sample = bench.sample(binary, view, 1, compare_full=True)
        scan, = sample.pop("scans")
        print(json.dumps({"scan": label, "confirmation_to_launch_ms": elapsed, **scan, **sample}),
              flush=True)


def record_scan(rows, scan, digest_reference):
    full_digest = scan.pop("result_digest")
    scan.pop("metadata_digest")
    scan["matches_old_first"] = full_digest == digest_reference
    scan["cache_bypassed_probes"] = (
        scan["metadata_reads"] - scan["cache_misses"] if scan["scan"].startswith("new_") else None
    )
    if scan["scan"].startswith("old_"):
        scan.update(cache_hits=None, cache_misses=None, cache_bytes=None)
    rows.append(scan)


FIELDS = (
    "scan", "duration_ms", "cpu_user_seconds", "cpu_system_seconds", "metadata_reads",
    "cache_hits", "cache_misses", "cache_bypassed_probes", "cache_bytes", "trips",
    "segments", "errors", "matches_old_first", "confirmation_to_launch_ms",
)


def write_reports(folder, result):
    (folder / "report.json").write_text(json.dumps(result, indent=2, allow_nan=False) + "\n")
    with (folder / "scans.csv").open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=FIELDS, extrasaction="ignore")
        writer.writeheader()
        writer.writerows(result["scans"])
    headers = ("Scan", "Wall ms", "CPU user s", "CPU system s", "MP4 probes", "Cache hits",
               "Cache misses", "Bypassed cache", "Cache bytes", "Trips", "Segments", "Errors",
               "Matches old first", "Enter to launch ms")
    lines = ["# USB-HDD metadata cache reconnect benchmark", "",
             f"- Without cache: `{BASE}` (first parent of PR #35's merge).",
             f"- With cache: `{CANDIDATE}` (includes reconnect, corruption and symlink fixes).",
             f"- Filesystem: {result['source_mount']['filesystem']}.",
             f"- Status: {result['status']}.", "",
             "| " + " | ".join(headers) + " |",
             "| " + " | ".join(["---"] * len(headers)) + " |"]
    for row in result["scans"]:
        def display(field):
            value = row.get(field)
            return "—" if value is None else f"{value:.3f}" if isinstance(value, float) else str(value)
        lines.append("| " + " | ".join(display(field) for field in FIELDS) + " |")
    if result.get("status") == "completed":
        old, new = (next(row for row in result["scans"] if row["scan"] == label)
                    for label in ("old_first", "new_first"))
        if result["all_scan_results_equal"] and new["duration_ms"] > 0:
            ratio = old["duration_ms"] / new["duration_ms"]
            lines += ["", f"First scans after reconnect: **{old['duration_ms']:.3f} ms → "
                      f"{new['duration_ms']:.3f} ms** ({ratio:.2f}× in this run). "
                      f"The new first scan recorded {new['cache_hits']} cache hits and "
                      f"{new['metadata_reads']} MP4 probes."]
        else:
            lines += ["", "The first scans cannot be summarized as an equivalent-work speedup."]
    lines += ["", "The drive was physically reconnected under operator control. OS cache state "
              "was uncontrolled. The file manager and bind-mount setup may have warmed metadata. "
              "Each row uses a fresh scanner process. Wall time is scan-only, CPU time includes "
              "the small test harness and result digest. No app startup or timelapse work was measured.",
              "", "Comparison includes trip grouping, ordered segments, channels, media metadata, "
              "and scan errors. Only top-level collection order is ignored. Paths and digests "
              "are excluded from the exported reports."]
    (folder / "summary.md").write_text("\n".join(lines) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--phase", choices=PHASES, help=argparse.SUPPRESS)
    parser.add_argument("phase_args", nargs="*", help=argparse.SUPPRESS)
    parser.add_argument("--archive", type=bench.archive_arg)
    parser.add_argument("--repo", type=Path)
    parser.add_argument("--work", type=Path)
    parser.add_argument("--tool-revision")
    args = parser.parse_args()
    if args.phase:
        view, stock, candidate, confirmed = args.phase_args
        measure_phase(args.phase, Path(view), Path(stock), Path(candidate), int(confirmed))
        return
    if not all((args.archive, args.repo, args.work)):
        parser.error("USB-Archiv, Git-Checkout und Arbeitsordner auf der NVMe angeben.")
    if args.tool_revision and not re.fullmatch(r"[a-f0-9]{40}", args.tool_revision):
        parser.error("Die Werkzeug-Revision muss eine vollständige Git-SHA sein.")
    for tool in ("git", "cargo", "rustc", "sudo", "mount", "unshare", "setpriv", "findmnt", "lsblk", "tar"):
        if not shutil.which(tool):
            parser.error(f"Fehlendes Werkzeug: {tool}")
    archive, work = args.archive, args.work.resolve()
    mount = inspect_mount(archive)
    if archive.parent.stat().st_dev != archive.stat().st_dev:
        parser.error("Der isolierte USB-Cache benötigt einen beschreibbaren Nachbarordner auf derselben Partition.")
    if work.is_relative_to(Path(mount["target"])) or Path.cwd().stat().st_dev == archive.stat().st_dev:
        parser.error("Arbeitsordner und Terminal müssen außerhalb der USB-HDD liegen.")
    work.mkdir(parents=True, exist_ok=True)
    if work.stat().st_dev == archive.stat().st_dev:
        parser.error("Berichte und Builds müssen auf der internen Platte liegen.")
    if command("git", "-C", args.repo, "rev-parse", "b6abf3c8f1effb93b8abd32efef66e235a449cfc^1") != BASE:
        parser.error("Die Basis ist nicht der erste Eltern-Commit des PR-#35-Merges.")
    subprocess.run(["git", "-C", args.repo, "merge-base", "--is-ancestor", BASE, CANDIDATE], check=True)

    import fcntl
    with (work / ".lock").open("w") as lock, open("/dev/tty") as terminal:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        built = build_pair(args.repo, work, command("rustc", "--version"))
        scratch = Path(tempfile.mkdtemp(prefix=".tripviewer-reconnect-", dir=archive.parent))
        view = scratch / "view"
        bench.create_view(archive, view)
        if not os.access(view / ".tripviewer", os.W_OK):
            raise RuntimeError("Der isolierte USB-Cache ist nicht beschreibbar.")
        stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        reports = work / "reports" / stamp
        reports.mkdir(parents=True, exist_ok=False)
        result = {
            "status": "incomplete", "without_cache": BASE, "with_cache": CANDIDATE,
            "tool_revision": args.tool_revision, "kernel": platform.release(),
            "scanner_build": command("rustc", "--version"), "logical_cpus": os.cpu_count(),
            "os_cache": "uncontrolled",
            "source_mount": public_mount(mount), "reconnections": [], "scans": [],
            "cache_location": "isolated view on original USB filesystem",
            "recording_bind_mounts_read_only": True,
            "upstream_compatibility_tests_passed": list(COMPATIBILITY_TESTS),
        }
        print("Beide Scanner sind bereit. Das Benchmark-Profil bleibt getrennt auf der USB-HDD.", flush=True)
        first_digest = None
        try:
            for number, stage in enumerate(PHASES, 1):
                evidence, confirmed = confirm_reconnection(archive, mount, number, terminal)
                result["reconnections"].append(evidence)
                if (not view.is_dir() or view.stat().st_dev != archive.stat().st_dev
                        or view.is_symlink() or (view / ".tripviewer").is_symlink()):
                    raise RuntimeError("Die isolierte USB-Testansicht ist nicht mehr erreichbar.")
                cache = view / ".tripviewer" / "metadata_cache.db"
                if number == 2 and (not cache.is_file() or cache.is_symlink() or cache.stat().st_size == 0):
                    raise RuntimeError("Der vorbereitete Cache fehlt nach dem Wiederanschließen.")
                with subprocess.Popen(
                    ["sudo", "-n", "unshare", "--mount", "--propagation", "private",
                     "/bin/bash", "-eu", "-c", MOUNTS, "metadata-reconnect", str(archive),
                     str(view), str(os.getuid()), str(os.getgid()), "/usr/bin/python3",
                     str(Path(__file__).resolve()), "--phase", stage, str(view),
                     *map(str, built), str(confirmed)], stdout=subprocess.PIPE, text=True,
                ) as process:
                    for line in process.stdout:
                        row = json.loads(line)
                        if first_digest is None:
                            first_digest = row["result_digest"]
                        record_scan(result["scans"], row, first_digest)
                        print(f"{row['scan']}: {row['duration_ms']:.3f} ms", flush=True)
                        write_reports(reports, result)
                    if process.wait():
                        raise RuntimeError("Scan oder Mount fehlgeschlagen. Gegebenenfalls war sudo abgelaufen.")
                if number == 1 and (not cache.is_file() or cache.is_symlink() or cache.stat().st_size == 0):
                    raise RuntimeError("Die neue Version hat keinen isolierten Cache geschrieben.")
            result["status"] = "completed"
            result["all_scan_results_equal"] = all(row["matches_old_first"] for row in result["scans"])
            reconnected = next(row for row in result["scans"] if row["scan"] == "new_first")
            result["cache_reused_after_reconnect"] = reconnected["cache_hits"] > 0
        finally:
            write_reports(reports, result)
            print(f"Lokale Berichte: {reports}", flush=True)


if __name__ == "__main__":
    os.umask(0o077)
    try:
        main()
    except (RuntimeError, ValueError, OSError, subprocess.SubprocessError, argparse.ArgumentTypeError) as error:
        sys.exit(f"Benchmark gestoppt: {error}")
