#!/usr/bin/env python3
"""Measure the production timelapse worker through a test-only entry point."""
import argparse
from fractions import Fraction
import csv
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import re
import shutil
import signal
import sqlite3
import subprocess
import tempfile
import time

TOOLS = Path(__file__).resolve().parent
PROFILES = ("A", "B", "C", "D")
QPS = (20, 26, 32)
MIN_FREE = 24 * 1024**3


def dump(path, obj):
    """Checkpoint only complete results using an in-directory atomic rename."""
    temporary = path.with_suffix(".writing")
    temporary.write_text(json.dumps(obj, indent=2, allow_nan=False) + "\n")
    temporary.replace(path)


def load(path):
    return json.loads(path.read_text())


def run_json(args):
    return json.loads(subprocess.check_output(args, text=True, stderr=subprocess.DEVNULL))


def build(repo, work):
    with tempfile.TemporaryDirectory(prefix="f05-src-", dir=work) as directory:
        root = Path(directory)
        with (root / "source.tar").open("wb") as bundle:
            subprocess.run(["git", "-C", repo, "archive", "HEAD"], stdout=bundle, check=True)
        subprocess.run(["tar", "-xf", root / "source.tar", "-C", root], check=True)
        (root / "source.tar").unlink()
        worker = root / "src-tauri/src/timelapse/worker.rs"
        with worker.open("a") as source:
            source.write('\n#[cfg(test)]\nmod f05_benchmark { include!("f05_fixture.rs"); }\n')
        shutil.copyfile(TOOLS / "fixture.rs", worker.with_name("f05_fixture.rs"))
        env = {**os.environ, "CARGO_TARGET_DIR": str(work / "target"), "CARGO_INCREMENTAL": "0",
               "CARGO_PROFILE_TEST_DEBUG": "0"}
        cargo = subprocess.run(
            ["cargo", "test", "--locked", "--lib", "--no-run", "--message-format=json"],
            cwd=root / "src-tauri", stdout=subprocess.PIPE, text=True, env=env, check=True,
        )
        return Path(next(
            row["executable"] for row in map(json.loads, cargo.stdout.splitlines())
            if row.get("reason") == "compiler-artifact" and row.get("executable")
            and row.get("profile", {}).get("test") and row["target"]["name"] == "tripviewer_lib"
        ))


def fixture_args(binary):
    return [str(binary), "--ignored", "--exact",
            "timelapse::worker::f05_benchmark::run_f05_fixture", "--nocapture"]


def fixture_env(path, output, mode, ffmpeg):
    return {**os.environ, "TV_F05_PLAN": str(path), "TV_F05_OUTPUT": str(output),
            "TV_F05_MODE": mode, "TV_F05_FFMPEG": str(ffmpeg)}


def prepare_plan(binary, original, work, ffmpeg):
    db = original / ".tripviewer/tripviewer.db"
    if not db.is_file() or db.is_symlink() or db.parent.is_symlink():
        raise ValueError("The original test archive needs a real Trip Viewer DB.")
    with tempfile.TemporaryDirectory(prefix="index-", dir=work) as directory:
        index = Path(directory) / "tripviewer.db"
        shutil.copyfile(db, index)
        wal = db.with_name("tripviewer.db-wal")
        if wal.exists():
            if wal.is_symlink():
                raise ValueError("The archive WAL must be a real file.")
            shutil.copyfile(wal, index.with_name(wal.name))
        with sqlite3.connect(index) as conn:
            if conn.execute("PRAGMA user_version").fetchone()[0] != 13:
                raise ValueError("The benchmark archive needs schema 13.")
        plan = work / "private-plan.json"
        result = subprocess.run(
            fixture_args(binary),
            env={**fixture_env(plan, directory, "plan", ffmpeg),
                 "TV_F05_ORIGINALS": str(original), "TV_F05_DB": str(index)},
            capture_output=True, timeout=600,
        )
        if result.returncode:
            raise RuntimeError("The worker could not plan the four-clip trip with all cameras.")
    return load(plan)


def media_info(path, ffprobe):
    return run_json([ffprobe, "-v", "error", "-show_format", "-show_streams", "-show_frames",
                     "-show_entries", "format=duration,size,bit_rate:"
                     "stream=codec_name,codec_type,width,height,pix_fmt,avg_frame_rate,"
                     "color_range,color_space,color_transfer,color_primaries,chroma_location,sample_aspect_ratio:"
                     "frame=media_type,best_effort_timestamp_time", "-of", "json", str(path)])


def compare(output, target, quality_ref, ffmpeg, ffprobe, vmaf, metrics=True):
    """Require matching presentation before computing full-reference metrics."""
    properties = ("codec_name", "width", "height", "pix_fmt", "avg_frame_rate",
                  "color_range", "color_space", "color_transfer", "color_primaries",
                  "chroma_location", "sample_aspect_ratio")
    candidate = media_info(output, ffprobe)
    def video(info):
        return next(s for s in info["streams"] if s["codec_type"] == "video")
    def timestamps(info):
        return [float(f["best_effort_timestamp_time"]) for f in info["frames"]
                if f["media_type"] == "video"]
    actual = timestamps(candidate)
    nbytes = output.stat().st_size
    duration = float(candidate["format"]["duration"])
    row = {**{k: video(candidate).get(k) for k in properties}, "bytes": nbytes,
           "bitrate": nbytes * 8 / duration if duration else None,
           "frames": len(actual), "duration_s": duration,
           "audio_streams": sum(s["codec_type"] == "audio" for s in candidate["streams"])}
    def property_value(info, key):
        value = video(info).get(key)
        if key in ("avg_frame_rate", "sample_aspect_ratio") and value:
            try:
                return Fraction(value.replace(":", "/"))
            except (ValueError, ZeroDivisionError):
                return value
        return value

    mismatches = set()
    for name in (target, quality_ref):
        checked = candidate if name == output else media_info(name, ffprobe)
        expected = timestamps(checked)
        mismatches.update(key for key in properties
                          if property_value(checked, key) != property_value(candidate, key))
        if not actual or len(expected) != len(actual):
            mismatches.add("frame_count")
        if any(abs(x-y) > 0.001 for x, y in zip(expected, actual)):
            mismatches.add("presentation_timestamps")
        if abs(float(checked["format"]["duration"]) - duration) > 0.002:
            mismatches.add("duration")
    if row["audio_streams"]:
        mismatches.add("audio")
    row["alignment_differences"] = sorted(mismatches)
    row["aligned"] = not mismatches
    row["metric_status"] = "alignment or video properties differ"
    if not row["aligned"] or not metrics:
        return row
    row["metric_status"] = "no valid output from metric filter"
    filters = (["libvmaf", "ssim", "psnr"] if vmaf else ["ssim", "psnr"])
    for metric in filters:
        measurement = subprocess.run(
            [ffmpeg, "-hide_banner", "-nostdin", "-i", str(output), "-i", str(quality_ref),
             "-filter_complex_threads", "2", "-lavfi",
             f"[0:v]settb=AVTB,setpts=PTS-STARTPTS[a];[1:v]settb=AVTB,setpts=PTS-STARTPTS[b];"
             f"[a][b]{metric}" + ("=model=version=vmaf_v0.6.1" if metric == "libvmaf" else ""),
             "-an", "-f", "null", "-"],
            capture_output=True, text=True, timeout=1800,
        )
        pattern = {"libvmaf": r"VMAF score:\s*([0-9.]+)",
                   "ssim": r"All:([0-9.]+)", "psnr": r"average:([0-9.]+|inf)"}[metric]
        if measurement.returncode == 0 and (match := re.search(pattern, measurement.stderr)):
            value = match[1]
            row["vmaf" if metric == "libvmaf" else metric] = value if value == "inf" else float(value)
    if any(key in row for key in ("vmaf", "ssim", "psnr")):
        row["metric_status"] = "measured"
    return row


def load_sidecar():
    spec = importlib.util.spec_from_file_location("acceptance_metrics", TOOLS / "measure-acceptance.py")
    metrics = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(metrics)
    return metrics


def sample_drm_engines(processes, totals):
    for pid, started in processes:
        try:
            if Path(f"/proc/{pid}/comm").read_text().strip() != "ffmpeg":
                continue
            for fd in Path(f"/proc/{pid}/fdinfo").iterdir():
                try:
                    fields = dict(line.split(":", 1) for line in fd.read_text().splitlines() if ":" in line)
                except (OSError, ValueError):
                    continue
                client = fields.get("drm-client-id")
                if client is None:
                    continue
                for field, value in fields.items():
                    if field.startswith("drm-engine-") and re.fullmatch(r"[a-z0-9_-]+", field):
                        match = re.fullmatch(r"\s*(\d+) ns\s*", value)
                        if match:
                            key = (pid, started, fields.get("drm-pdev"), client, field[11:])
                            totals[key] = max(totals.get(key, 0), int(match[1]))
        except OSError:
            continue


def throttle_counts():
    counters = {}
    for path in Path("/sys/devices/system/cpu").glob("cpu*/thermal_throttle/core_throttle_count"):
        try:
            counters[path] = int(path.read_text())
        except (OSError, ValueError):
            pass
    return counters


def thermals():
    readings = []
    for path in Path("/sys/class/thermal").glob("thermal_zone*/temp"):
        try:
            value = int(path.read_text()) / 1000
            if 0 < value < 150:
                readings.append(value)
        except (OSError, ValueError):
            pass
    return max(readings, default=None)


def case(binary, directory, work_spec, ffmpeg, node, profile, qp, observer, mode="encode",
         *, deadline=None, disable_keyframes=False, disk_floors=()):
    receipt = directory / "result.json"
    files = [directory / f"{j['tier']}-{j['channel']}.mp4" for j in work_spec]
    if receipt.is_file():
        saved = load(receipt)
        if (saved["status"] == "ok" and all(path.is_file() for path in files)
                and saved.get("output_stamps") == [file_stamp(path) for path in files]):
            return {**saved, "reused": True}, files
    directory.mkdir(parents=True, exist_ok=True)
    for path in files:
        path.unlink(missing_ok=True)
        scratch = path.with_suffix(".tmp")
        if scratch.is_dir() and not scratch.is_symlink():
            shutil.rmtree(scratch)
    plan = directory / "private-job.json"
    dump(plan, work_spec)
    log = directory / "attempts.jsonl"
    log.unlink(missing_ok=True)
    env = {**fixture_env(plan, directory, mode, TOOLS / "ffmpeg_profile.py"),
           "TV_F05_PROFILE": profile, "TV_F05_NODE": str(node), "TV_F05_QP": str(qp or 26),
           "TV_F05_ENCODER": "libx265" if profile in ("A", "REF") else "hevc_vaapi",
           "TV_F05_REAL_FFMPEG": str(ffmpeg), "TV_F05_ATTEMPTS": str(log),
           "TV_F05_DISABLE_KEYFRAMES": "1" if disable_keyframes else "0"}
    started = time.monotonic()
    throttles_before = throttle_counts()
    samples = 0
    peaks = {"rss_bytes": None, "system_gpu_busy_percent": None, "system_gpu_memory_mib": None,
             "thermal_peak_c": thermals()}
    processes = {}
    ffmpeg_commands = {}
    drm_engines = {}
    with tempfile.TemporaryFile() as output:
        child = subprocess.Popen(fixture_args(binary), env=env, stdout=output,
                                 stderr=output, start_new_session=True)
        try:
            while True:
                pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                if pid:
                    child.returncode = os.waitstatus_to_exitcode(status)
                    break
                stop_at = min(started + 5400, deadline or float("inf"))
                if time.monotonic() >= stop_at:
                    raise TimeoutError("The worker exceeded its case deadline.")
                sampled = observer.proc_sample(child.pid, ffmpeg_commands)
                processes.update(sampled)
                sample_drm_engines(sampled, drm_engines)
                if sampled:
                    peaks["rss_bytes"] = max(peaks["rss_bytes"] or 0, sum(row[1] for row in sampled.values()))
                if samples % 4 == 0:
                    if any(shutil.disk_usage(path).free < floor for path, floor in disk_floors):
                        raise OSError("A benchmark drive reached its minimum free-space limit.")
                    for key, value in zip(("system_gpu_busy_percent", "system_gpu_memory_mib", "thermal_peak_c"),
                                          (*observer.gpu_sample(), thermals())):
                        if value is not None:
                            peaks[key] = max(peaks[key] or value, value)
                samples += 1
                time.sleep(1)
        except BaseException:
            try:
                os.killpg(child.pid, signal.SIGTERM)
                child.wait(timeout=5)
            except (ProcessLookupError, subprocess.TimeoutExpired):
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                child.wait()
            raise
        output.seek(0)
        error = output.read().decode(errors="replace").lower()
    attempts = [json.loads(line) for line in log.read_text().splitlines()] if log.is_file() else []
    ok = child.returncode == 0 and bool(attempts) and all(f.is_file() and f.stat().st_size for f in files)
    known_reasons = ("device creation failed", "permission denied", "invalid argument", "no space left",
                     "not supported", "function not implemented", "no such filter", "invalid surface",
                     "unrecognized upstream", "unknown encoder", "no usable hevc encoder",
                     "failed to configure output pad", "invalid output format",
                     "impossible to convert", "hardware device reference",
                     "failed to initialise vaapi", "failed to initialise output frames",
                     "error reinitializing filters", "unsupported profile", "error while filtering")
    timing = re.search(r"^f05-encode-ms (\d+)$", error, re.MULTILINE)
    throttles_after = throttle_counts()
    thermal_throttling = (any(throttles_after[key] > value
                              for key, value in throttles_before.items() if key in throttles_after)
                          if throttles_before.keys() & throttles_after.keys() else None)
    result = {
        "requested_profile": profile, "successful_profile": profile if ok else None, "qp": qp,
        "worker_mode": mode, "status": "ok" if ok else "failed", "exit_code": child.returncode,
        "diagnostics": [reason for reason in known_reasons if reason in error],
        "wall_s": int(timing[1]) / 1000 if timing else None,
        "process_elapsed_s": round(time.monotonic() - started, 3), "cpu_user_s": usage.ru_utime,
        "monotonic_start_s": started, "monotonic_end_s": time.monotonic(),
        "mean_process_cpu_percent": round(100 * (usage.ru_utime + usage.ru_stime)
                                          / (time.monotonic() - started), 1),
        "cpu_system_s": usage.ru_stime, **peaks, "cpu_peak_single_process_kib": usage.ru_maxrss,
        "thermal_throttling_detected": thermal_throttling,
        "sampled_drm_engine_seconds": {
            name: sum(nanos for key, nanos in drm_engines.items() if key[-1] == name) / 1e9
            for name in sorted({key[-1] for key in drm_engines})
        } if drm_engines else None,
        "sampled_read_bytes": sum(row[2] for row in processes.values()) if processes else None,
        "sampled_write_bytes": sum(row[3] for row in processes.values()) if processes else None,
        "attempts": attempts, "software_fallback_allowed": False,
        "output_stamps": [file_stamp(path) for path in files] if ok else [],
    }
    dump(receipt, result)
    return {**result, "reused": False}, files


def samples(jobs, folder, ffmpeg, ffprobe):
    """Stream-copy excerpts from early and late clips. Keep camera formats."""
    folder.mkdir(exist_ok=True)
    short = []
    for job in jobs:
        clips = []
        for i, original in enumerate((job["sources"][0], job["sources"][-1])):
            out = folder / f"{job['channel']}-{i}.mp4"
            if not out.is_file():
                temporary = out.with_suffix(".partial.mp4")
                subprocess.run([ffmpeg, "-nostdin", "-v", "error", "-y", "-ss", str(8 + i*30),
                                "-i", original, "-t", "24", "-map", "0:v:0", "-c", "copy", str(temporary)],
                               capture_output=True, check=True, timeout=120)
                temporary.replace(out)
            clips.append(str(out))
        span = sum(float(run_json([ffprobe, "-v", "error", "-show_entries", "format=duration",
                                   "-of", "json", path])["format"]["duration"]) for path in clips)
        tier = job["tier"]
        rate = int(tier[:-1])
        curve = [{"concatStart": 0, "concatEnd": span, "rate": rate}]
        if tier == "16x" and span > 28:
            curve[0]["concatEnd"] = 20
            curve += [{"concatStart": 20, "concatEnd": 22, "rate": 1},
                      {"concatStart": 22, "concatEnd": span, "rate": 16}]
        short.append({**job, "sources": clips, "curve": curve})
    return short


def score(rows, reference):
    if not rows or len(rows) != len(reference) or not all(row["aligned"] for row in rows):
        return {}
    values = {}
    for key in ("vmaf", "ssim"):
        if all(key in row for row in [*rows, *reference]):
            weighted = sum((row[key] - ref[key]) * ref["frames"]
                           for row, ref in zip(rows, reference))
            values[f"{key}_delta"] = weighted / sum(row["frames"] for row in reference)
    values["total_bytes"] = sum(row["bytes"] for row in rows)
    values["size_delta_pct"] = 100 * (values["total_bytes"]
                                     / sum(ref["bytes"] for ref in reference) - 1)
    return values


def file_stamp(path):
    stat = path.stat()
    return [stat.st_size, stat.st_mtime_ns]


def compare_set(files, stock, gold, workloads, ffmpeg, ffprobe, vmaf, metrics=True):
    rows = []
    for job, candidate, base, reference in zip(workloads, files, stock, gold):
        stamp = [file_stamp(path) for path in (candidate, base, reference)]
        stamp += [vmaf, metrics]
        cache = candidate.with_suffix(".quality.json")
        saved = load(cache) if cache.is_file() else {}
        if saved.get("stamp") == stamp:
            observed = saved["observed"]
        else:
            try:
                observed = compare(candidate, base, reference, ffmpeg, ffprobe, vmaf, metrics)
            except (KeyError, StopIteration, ValueError, OSError, subprocess.SubprocessError):
                observed = {"aligned": False, "metric_status": "invalid or unavailable media probe"}
            dump(cache, {"stamp": stamp, "observed": observed})
        rows.append({"tier": job["tier"], "camera": job["channel"], **observed})
    return rows


def aggregate(cases):
    succeeded = len(cases) > 0 and all(record["status"] == "ok" for record in cases)
    def count(key):
        numbers = [record[key] for record in cases if record.get(key) is not None]
        return sum(numbers) if numbers else None
    wall = count("wall_s")
    rss = [record["rss_bytes"] for record in cases if record.get("rss_bytes") is not None]
    return {
        "status": "ok" if succeeded else "failed",
        "processing_wall_s": wall, "accumulated_job_s": wall,
        "cpu_user_s": count("cpu_user_s"), "cpu_system_s": count("cpu_system_s"),
        "peak_sampled_rss_bytes": max(rss, default=None), "cases": cases,
    }


def run_series(invoke, folder, jobs, profile, qp):
    started = time.monotonic()
    results, outputs = [], []
    for job in jobs:
        detail, files = invoke(folder / f"{job['tier']}-{job['channel']}", [job], profile, qp)
        results.append({"tier": job["tier"], "camera": job["channel"], **detail})
        outputs.extend(files)
    return {**aggregate(results), "sequence_wall_s_this_session": round(time.monotonic() - started, 3),
            "reused_jobs": sum(row.get("reused", False) for row in results)}, outputs


def choose(trials):
    valid = [trial for trial in trials if "size_delta_pct" in trial]
    if not valid:
        return {}
    picked = {"size": min(valid, key=lambda row: abs(row["size_delta_pct"]))["qp"]}
    metric = "vmaf_delta" if any("vmaf_delta" in row for row in valid) else "ssim_delta"
    usable = [row for row in valid if metric in row]
    if usable:
        picked["quality"] = min(usable, key=lambda row: abs(row[metric]))["qp"]
    return picked


def refine_qps(trials):
    new = set()
    for metric in ("size_delta_pct", "vmaf_delta", "ssim_delta"):
        seen = sorted((row["qp"], row[metric]) for row in trials if metric in row)
        for (q0, v0), (q1, v1) in zip(seen, seen[1:]):
            if v0 * v1 < 0:
                new.add(round(q0 + (q1 - q0) * v0 / (v0 - v1)))
                break
    return sorted(new - {row["qp"] for row in trials})[:2]


def report_files(root, result):
    dump(root / "report.json", result)
    with (root / "comparison.csv").open("w", newline="") as out:
        writer = csv.writer(out)
        writer.writerow(["profile", "series", "qp", "status", "seconds", "cpu_user_s",
                         "cpu_system_s", "peak_sampled_rss_bytes", "total_bytes", "size_delta_pct",
                         "vmaf_delta", "ssim_delta", "targets_met", "speedup_vs_A"])
        for row in result["comparisons"]:
            writer.writerow([row.get(key) for key in ("profile", "series", "qp", "status",
                "processing_wall_s", "cpu_user_s", "cpu_system_s", "peak_sampled_rss_bytes", "total_bytes",
                "size_delta_pct", "vmaf_delta", "ssim_delta", "targets_met", "speedup_vs_A")])
    lines = ["# Trip Viewer F05", "", f"Application revision `{result['candidate']}`.",
             f"Tool revision `{result['tools']}`.", "",
             "Times cover sequential production encode calls, including their input preparation. "
             "Archive planning, calibration and scoring are reported separately.",
             "Application startup is outside this measurement. OS cache state is uncontrolled.",
             "", "## Matched quality and matched size", "",
             "| Profile | Series | QP | Status | Seconds | Size delta % | VMAF delta | SSIM delta | Target met | Speedup vs. A |",
             "| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- | ---: |"]
    for row in result["comparisons"]:
        def display(key):
            value = row.get(key)
            return f"{value:.3f}" if isinstance(value, float) else value if value is not None else "—"
        lines.append("| " + " | ".join(str(display(key)) for key in ("profile", "series", "qp",
                     "status", "processing_wall_s", "size_delta_pct", "vmaf_delta",
                     "ssim_delta", "speedup_vs_A")) + " |")
    lines += ["", "## Incremental effects", "",
              "Each ratio below requires aligned output and both runs meeting the same target.",
              "The quality target is VMAF within 1 point, or SSIM within 0.005 as a marked proxy.",
              "The size target is within 5%. GPU scaling and frame transfers are included in the observed path."]
    lines += [f"- {row['series']} {row['from']} → {row['to']}. "
              + (f"{row['speedup']:.3f}× speedup." if row["speedup"] else row["reason"])
              for row in result.get("increments", [])]
    for row in result.get("fixed_qp_short_path_comparison", []):
        lines.append(f"- Short fixed-QP {row['from']} → {row['to']}. {row['speedup']:.3f}× speedup.")
    lines += ["", "## Resource use and shared processing", ""]
    for profile, row in result.get("shared", {}).items():
        lines.append(f"- {profile} shared worker status {row['shared']['status']}, "
                     f"shared {row['shared'].get('wall_s')} s, "
                     f"separate {row['separate']['processing_wall_s']} s.")
    lines += ["", "See JSON for resource samples, individual outputs, unsuccessful calibration "
              "trials and per-invocation diagnostics.", "", "## Capability and evidence limits", "",
              "- Only Linux VA-API is included in B–D. The app's Windows AMF and QSV paths need separate hardware acceptance.",
              "- Hardware flags describe attempted configurations. GPU samples are system-wide and may be unavailable.",
              "- No fallback is substituted in the benchmark. Failures and reasons are recorded in JSON.",
              "- DRM client engine counters, when exposed, are sampled per FFmpeg process and can miss the final interval.",
              "- Shared 8×/16× is a separate short run. Individual job timing is unavailable inside a shared encode.",
              "- The report's output section gives timestamps/format agreement and lists invalid metrics per output."]
    lines += [f"- {key}: {value}" for key, value in result["capability_notes"].items()]
    (root / "report.md").write_text("\n".join(lines) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--work", required=True, type=Path)
    parser.add_argument("--repo", required=True, type=Path)
    parser.add_argument("--candidate", required=True)
    parser.add_argument("--base", required=True)
    parser.add_argument("--tools", required=True)
    args = parser.parse_args()
    original = args.archive.resolve(strict=True)
    work = args.work.resolve()
    if work.is_relative_to(original) or not os.statvfs(original).f_flag & os.ST_RDONLY:
        parser.error("Use a read-only mount for the source archive and separate writable work.")
    if subprocess.check_output(["git", "-C", args.repo, "rev-parse", "HEAD"], text=True).strip() != args.candidate:
        parser.error("The application checkout does not match the pinned candidate.")
    subprocess.run(["git", "-C", args.repo, "merge-base", "--is-ancestor", args.base, args.candidate], check=True)
    for dependency in ("git", "cargo", "rustc", "tar", "ffmpeg", "ffprobe"):
        if not shutil.which(dependency):
            parser.error(f"Required dependency missing: {dependency}")
    ffmpeg, ffprobe = map(shutil.which, ("ffmpeg", "ffprobe"))
    work.mkdir(parents=True, exist_ok=True)
    import fcntl
    lock = (work / ".lock").open("w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        parser.error("This benchmark workspace is already in use.")
    build_receipt = work / "fixture-build.json"
    build_key = {
        "candidate": args.candidate, "tools": args.tools,
        "rustc": subprocess.check_output(["rustc", "-Vv"], text=True).strip(),
    }
    cached = load(build_receipt) if build_receipt.is_file() else {}
    binary = Path(cached["binary"]) if cached.get("build_key") == build_key else None
    if binary is not None and (not binary.is_file() or file_stamp(binary) != cached["stamp"]):
        binary = None
    minimum = (8 * 1024**3) if binary else MIN_FREE
    if shutil.disk_usage(work).free < minimum:
        parser.error(f"Need {minimum // 1024**3} GiB free in the benchmark workspace.")
    start = time.monotonic()
    if binary is None:
        binary = build(args.repo, work)
        dump(build_receipt, {"build_key": build_key, "binary": str(binary), "stamp": file_stamp(binary)})
    probe = subprocess.run(fixture_args(binary), text=True, capture_output=True, check=True,
                           timeout=120, env=fixture_env(work / "probe", work, "probe", ffmpeg))
    hardware = json.loads(next(line[4:] for line in probe.stdout.splitlines() if line.startswith("F05 ")))
    full = prepare_plan(binary, original, work, ffmpeg)
    plan_duration = time.monotonic() - start
    ffmpeg_version = subprocess.check_output([ffmpeg, "-version"], text=True).splitlines()[0]
    available_filters = subprocess.check_output([ffmpeg, "-hide_banner", "-filters"], text=True)
    filters = {line.split()[1] for line in available_filters.splitlines() if len(line.split()) >= 2}
    vmaf = "libvmaf" in filters
    observer = load_sidecar()
    evidence_key = hashlib.sha256(json.dumps([
        args.candidate, args.tools, ffmpeg_version, hardware, full,
        [(Path(path).stat().st_size, Path(path).stat().st_mtime_ns)
         for job in full for path in job["sources"]], observer.gpu_hardware(), platform.release()
    ], sort_keys=True).encode()).hexdigest()[:16]
    root = work / evidence_key
    root.mkdir(exist_ok=True)
    nodes = hardware["node"]
    result = {
        "candidate": args.candidate, "base": args.base, "tools": args.tools,
        "host": {"platform": platform.platform(), "gpu_devices": observer.gpu_hardware(),
                 "cpu_count": os.cpu_count(), "originals": observer.storage_details(original),
                 "writable_output": observer.storage_details(work), "ffmpeg": ffmpeg_version},
        "quality_reference": "same software pipeline, lossless libx265, 8-bit upstream scale graph",
        "encode_policy": "HEVC, original timing curves, upstream hvc1 tag and no audio",
        "calibration_policy": {"excerpts_per_camera": 2, "excerpt_requested_seconds": 24,
                               "qp_grid": list(QPS), "refinement_limit": 2,
                               "selection": "frame-weighted quality and aggregate size"},
        "fallback_policy": "production may retry on CPU; benchmark forces its declared profile",
        "metric": {"vmaf": "libvmaf vmaf_v0.6.1 model" if vmaf else None,
                   "ffmpeg_build": ffmpeg_version, "ssim": "FFmpeg native", "psnr": "FFmpeg native"},
        "planning_and_build_s": round(plan_duration, 2), "capability_notes": {},
        "comparisons": [], "calibration": {}, "shared": {}, "workload": [],
        "profiles": {"A": "software / CPU / libx265", "B": "software / CPU / VA-API",
                     "C": "VA-API download / CPU / VA-API", "D": "VA-API / VA-API / VA-API"},
    }
    for job in full:
        result["workload"].append({"tier": job["tier"], "camera": job["channel"],
                                  "file_count": len(job["sources"]), "speed_curve": job["curve"]})
    def invoke(folder, jobs, profile, qp, mode="encode"):
        if shutil.disk_usage(work).free < 2 * 1024**3:
            return {"status": "failed", "wall_s": None, "cpu_user_s": None, "cpu_system_s": None,
                    "rss_bytes": None, "diagnostics": ["less than 2 GiB free"]}, []
        print(f"{profile} {qp or ''} {folder.relative_to(root)}", flush=True)
        try:
            return case(binary, folder, jobs, ffmpeg, nodes, profile, qp, observer, mode)
        except TimeoutError:
            return {"status": "failed", "wall_s": None, "cpu_user_s": None, "cpu_system_s": None,
                    "rss_bytes": None, "diagnostics": ["90-minute case limit"]}, []

    supports = []
    if nodes is not None:
        supports = ["B", "C", "D"] if "scale_vaapi" in filters else ["B", "C"]
        if "D" not in supports:
            result["capability_notes"]["D"] = "FFmpeg does not list scale_vaapi."
    else:
        for profile in PROFILES[1:]:
            result["capability_notes"][profile] = (
                f"F05a selected {hardware['encoder']}; no verified Linux VA-API device was selected."
            )
    short = samples(full, root / "excerpts", ffmpeg, ffprobe)
    core = full[:3]
    short_core = short[:3]
    cal_start = time.monotonic()
    ref_short, gold_short = run_series(invoke, root / "cal-ref", short_core, "REF", None)
    a_short, stock_short = run_series(invoke, root / "cal-A", short_core, "A", None)
    if ref_short["status"] != "ok" or a_short["status"] != "ok":
        result["capability_notes"]["reference"] = "The short software or lossless reference failed."
        result["calibration_reference"] = {"software": a_short, "lossless": ref_short}
        report_files(root, result)
        raise RuntimeError(f"Reference failed. See {root / 'report.json'}.")
    a_quality = compare_set(stock_short, stock_short, gold_short, short_core, ffmpeg, ffprobe, vmaf)
    result["calibration_reference"] = {"software": a_short, "lossless": ref_short, "metrics": a_quality}
    for profile in supports:
        trials = []
        def attempt(qp):
            performance, files = run_series(invoke, root / f"cal-{profile}-{qp}", short_core, profile, qp)
            measured = (compare_set(files, stock_short, gold_short, short_core, ffmpeg, ffprobe, vmaf)
                        if performance["status"] == "ok" else [])
            trial = {"qp": qp, "performance": performance, "outputs": measured,
                     **score(measured, a_quality)}
            trials.append(trial)
            return performance["status"] == "ok"

        if attempt(26):
            for qp in QPS:
                if qp != 26:
                    attempt(qp)
            for qp in refine_qps(trials):
                attempt(qp)
        else:
            result["capability_notes"][profile] = (
                "Representative trial at QP 26 failed; no alternate profile was substituted."
            )
        selected = choose(trials)
        if not selected and profile not in result["capability_notes"]:
            result["capability_notes"][profile] = "Trial output did not meet the temporal/format checks."
        result["calibration"][profile] = {"trials": trials, "selected": selected}
        report_files(root, result)
    result["calibration_wall_s_this_session"] = round(time.monotonic() - cal_start, 2)

    # Repetitions use reversed ordering to expose warm-cache/thermal variability.
    selected_profiles = {p: result["calibration"][p]["selected"].get("size")
                         for p in supports if result["calibration"][p]["selected"]}
    orders = [["A", *selected_profiles], [*reversed(selected_profiles), "A"]]
    result["short_repetitions"] = []
    for rep, order in enumerate(orders, 1):
        for profile in order:
            sample, _ = run_series(invoke, root / f"repeat-{rep}-{profile}", short_core,
                                   profile, selected_profiles.get(profile))
            result["short_repetitions"].append({"repeat": rep, "profile": profile, **sample})
    if not selected_profiles:
        result["capability_notes"]["full_workload"] = "No comparable hardware profile in the short trials."
        result["comparisons"].append({"profile": "A", "series": "short", **a_short, "outputs": a_quality})
        result["comparisons"] += [{"profile": profile, "series": series, "status": "skipped"}
                                  for profile in PROFILES[1:] for series in ("quality", "size")]
        report_files(root, result)
        print(f"Reports: {root / 'report.json'}, comparison.csv, report.md", flush=True)
        return
    for profile, qp in selected_profiles.items():
        shared = [short[0], short[3]]
        independent, individual_files = run_series(invoke, root / f"separate-{profile}", shared, profile, qp)
        part, shared_files = invoke(root / f"shared-{profile}", shared, profile, qp, "shared")
        checked = []
        if independent["status"] == part["status"] == "ok":
            checked = compare_set(shared_files, individual_files, individual_files,
                                  shared, ffmpeg, ffprobe, vmaf, metrics=False)
            for output in checked:
                output.pop("metric_status", None)
        result["shared"][profile] = {"shared": part, "separate": independent,
                                      "output_alignment": checked}
    report_files(root, result)

    a_full, base_files = run_series(invoke, root / "full-A", core, "A", None)
    ref_full, gold_files = run_series(invoke, root / "full-ref", core, "REF", None)
    result["full_lossless_reference"] = ref_full
    if a_full["status"] != "ok" or ref_full["status"] != "ok":
        result["capability_notes"]["full_reference"] = "A full reference job failed."
        result["comparisons"].append({"profile": "A", "series": "primary", **a_full})
        report_files(root, result)
        raise RuntimeError(f"Full reference failed. See {root / 'report.json'}.")
    a_outputs = compare_set(base_files, base_files, gold_files, core, ffmpeg, ffprobe, vmaf)
    for series in ("quality", "size"):
        result["comparisons"].append({"profile": "A", "series": series, **a_full, "outputs": a_outputs,
                                      "targets_met": all(output["aligned"] for output in a_outputs),
                                      **score(a_outputs, a_outputs)})
    finished = {}
    for series in ("quality", "size"):
        for profile in PROFILES[1:]:
            qp = result["calibration"].get(profile, {}).get("selected", {}).get(series)
            if qp is None:
                result["comparisons"].append({"profile": profile, "series": series, "status": "skipped"})
                continue
            key = profile, qp
            if key not in finished:
                perf, files = run_series(invoke, root / f"full-{profile}-{qp}", core, profile, qp)
                rows = (compare_set(files, base_files, gold_files, core, ffmpeg, ffprobe, vmaf)
                        if perf["status"] == "ok" else [])
                finished[key] = perf, rows
            perf, rows = finished[key]
            comparison = score(rows, a_outputs)
            if series == "size":
                matched = "size_delta_pct" in comparison and abs(comparison["size_delta_pct"]) <= 5
            elif "vmaf_delta" in comparison:
                matched = abs(comparison["vmaf_delta"]) <= 1
            else:
                matched = "ssim_delta" in comparison and abs(comparison["ssim_delta"]) <= 0.005
            result["comparisons"].append({
                "profile": profile, "series": series, "qp": qp, **perf, **comparison,
                "outputs": rows, "targets_met": matched,
                "quality_proxy": series == "quality" and "vmaf_delta" not in comparison,
                "speedup_vs_A": a_full["processing_wall_s"] / perf["processing_wall_s"] if matched else None,
            })
            report_files(root, result)

    fixed = {profile: next((row for row in result["calibration"].get(profile, {}).get("trials", [])
                             if row["qp"] == 26 and "size_delta_pct" in row), None)
             for profile in PROFILES[1:]}
    result["fixed_qp_short_path_comparison"] = []
    for before, after in (("B", "C"), ("C", "D")):
        x, y = fixed[before], fixed[after]
        if x and y:
            result["fixed_qp_short_path_comparison"].append({
                "from": before, "to": after, "qp": 26,
                "speedup": x["performance"]["processing_wall_s"] / y["performance"]["processing_wall_s"],
                "vmaf_change": y["vmaf_delta"] - x["vmaf_delta"] if "vmaf_delta" in x and "vmaf_delta" in y else None,
            })
    result["increments"] = []
    for series in ("quality", "size"):
        by_profile = {row["profile"]: row for row in result["comparisons"] if row["series"] == series}
        for old, new in zip(PROFILES, PROFILES[1:]):
            before, after = by_profile[old], by_profile[new]
            speedup = (before["processing_wall_s"] / after["processing_wall_s"]
                       if before.get("targets_met") and after.get("targets_met") else None)
            result["increments"].append({"series": series, "from": old, "to": new, "speedup": speedup,
                                        "reason": "one or both profiles missed the selected target",
                                        "same_hardware_qp": old != "A" and before.get("qp") == after.get("qp")})
    report_files(root, result)
    print(f"Reports: {root / 'report.json'}, comparison.csv, report.md", flush=True)


if __name__ == "__main__":
    os.umask(0o077)
    main()
