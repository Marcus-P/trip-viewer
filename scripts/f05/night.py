#!/usr/bin/env python3
"""Resume the exact F05 measurement revision, then measure bounded gaps."""
import argparse
import csv
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import signal
import subprocess
import threading
import time

import benchmark as b
from night_telemetry import system_sampler

BASE = "b5550fdc65b87fc51f3885ea0300d88b76c88bdc"
CANDIDATE = "3f59ebe3a60054ecbec368c83fd175a2fb7febfc"
LEGACY_TOOL = "4e9fb1d49e0e2bf6d19bbedb750181a3d7dc783c"
GIB = 1024**3
PROFILES = ("A", "B", "C", "D")
VALID_STATES = {"ok", "failed", "skipped"}
DIAGNOSTICS = (
    "device creation failed", "permission denied", "invalid argument", "no space left",
    "not supported", "function not implemented", "no such filter", "invalid surface",
    "unrecognized upstream", "unknown encoder", "no usable hevc encoder",
    "failed to configure output pad", "invalid output format", "impossible to convert",
    "hardware device reference", "failed to initialise vaapi",
    "failed to initialise output frames", "error reinitializing filters",
    "unsupported profile", "error while filtering", "no timely case remaining",
)


def number(value):
    return value if type(value) in (float, int) else None


def load_object(path):
    try:
        if path.is_file() and path.stat().st_size <= 16 * 1024**2:
            value = b.load(path)
            if isinstance(value, dict):
                return value
    except (OSError, ValueError):
        pass
    return {}


def outcome(row):
    return {
        "status": row.get("status") if row.get("status") in VALID_STATES else "unknown",
        **{key: number(row.get(key)) for key in
           ("processing_wall_s", "wall_s", "qp", "size_delta_pct", "vmaf_delta", "ssim_delta")},
        "targets_met": row.get("targets_met") if type(row.get("targets_met")) is bool else None,
    }


def audit(legacy):
    reports = []
    for folder in sorted(legacy.glob("*")):
        if not re.fullmatch(r"[a-f0-9]{16}", folder.name) or folder.is_symlink():
            continue
        data = load_object(folder / "report.json")
        if data.get("candidate") != CANDIDATE or data.get("base") != BASE:
            continue
        shared = {}
        for profile in PROFILES:
            pair = data.get("shared", {}).get(profile, {})
            if pair:
                shared[profile] = {
                    "shared": outcome(pair.get("shared", {})),
                    "separate": outcome(pair.get("separate", {})),
                    "alignment": [row.get("aligned") is True for row in pair.get("output_alignment", [])],
                }
        trials = {}
        for profile in PROFILES:
            rows = data.get("calibration", {}).get(profile, {}).get("trials", [])
            trials[profile] = [{**outcome({**row, **row.get("performance", {})}),
                                "aligned": [output.get("aligned") is True for output in row.get("outputs", [])]}
                               for row in rows]
        notes = {}
        outputs = 0
        receipt_attempts = log_attempts = quality_artifacts = 0
        for path in folder.glob("**/result.json"):
            row = load_object(path)
            label = row.get("requested_profile")
            if label not in (*PROFILES, "REF"):
                continue
            notes.setdefault(label, set()).update(set(row.get("diagnostics", [])) & set(DIAGNOSTICS))
            receipt_attempts += len(row.get("attempts", []))
            quality_artifacts += sum(1 for p in path.parent.glob("*.quality.json") if load_object(p).get("observed"))
            files = [p for p in path.parent.glob("*.mp4") if p.is_file()]
            outputs += len(files)
        for path in folder.glob("**/attempts.jsonl"):
            # Read only bounded local logs. Export fixed profile/codec labels
            # from receipts and a count, never free-form FFmpeg output.
            try:
                if path.stat().st_size <= 2 * 1024**2:
                    log_attempts += sum(1 for line in path.read_text().splitlines() if line.startswith("{"))
            except OSError:
                continue
        repeated = {p: [outcome(row) for row in data.get("short_repetitions", []) if row.get("profile") == p]
                    for p in PROFILES}
        checks = {}
        for profile, values in repeated.items():
            durations = [row["processing_wall_s"] for row in values if row["processing_wall_s"] is not None]
            if len(durations) > 1:
                checks[profile] = {"min_s": min(durations), "max_s": max(durations)}
        reports.append({
            "comparisons": [{**outcome(row), "profile": row["profile"], "series": row["series"]}
                            for row in data.get("comparisons", [])
                            if row.get("profile") in PROFILES and row.get("series") in ("quality", "size", "short")],
            "shared": shared, "calibration": trials, "repetition_spread": checks,
            "known_diagnostics": {profile: sorted(reasons) for profile, reasons in notes.items()},
            "fixed_qp_short_path_comparison": [
                {"from": row["from"], "to": row["to"], **{key: number(row.get(key)) for key in
                 ("qp", "speedup", "vmaf_change")}}
                for row in data.get("fixed_qp_short_path_comparison", [])
                if row.get("from") in PROFILES and row.get("to") in PROFILES
            ],
            "existing_output_count": outputs, "existing_quality_artifacts": quality_artifacts,
            "attempts_in_receipts": receipt_attempts, "attempts_in_logs": log_attempts,
            "d_exclusion": "prior report lists no VA-API scaling filter"
                           if "does not list scale_vaapi" in data.get("capability_notes", {}).get("D", "")
                           else None,
        })
    return reports


def receipt(directory, jobs, profile, qp, mode):
    if directory.is_symlink():
        return None
    row = load_object(directory / "result.json")
    files = [directory / f"{job['tier']}-{job['channel']}.mp4" for job in jobs]
    if (row.get("status") != "ok" or row.get("requested_profile") != profile
            or row.get("worker_mode") != mode or row.get("qp") != qp or any(not p.is_file() or p.is_symlink() for p in files)
            or row.get("output_stamps") != [b.file_stamp(p) for p in files]):
        return None
    private_job = directory / "private-job.json"
    try:
        if not private_job.is_file() or b.load(private_job) != jobs:
            return None
    except (OSError, ValueError):
        return None
    return row, files


def fingerprint(jobs):
    return [(len(j["sources"]), [b.file_stamp(Path(p)) for p in j["sources"]], j["curve"])
            for j in jobs]


def quality_rows(job_files, ffmpeg, ffprobe, vmaf, cache, metrics=True):
    rows = []
    for output, stock, gold, tier, camera in job_files:
        identity = [vmaf, metrics, [[str(path), b.file_stamp(path)] for path in (output, stock, gold)]]
        key = hashlib.sha256(json.dumps(identity).encode()).hexdigest()[:20]
        path = cache / f"quality-{key}.json"
        data = load_object(path)
        if not data:
            previous = load_object(output.with_suffix(".quality.json"))
            stamp = [b.file_stamp(item) for item in (output, stock, gold)] + [vmaf, metrics]
            accepted = previous.get("observed") if previous.get("stamp") == stamp else None
            if isinstance(accepted, dict) and accepted.get("aligned") is True:
                data = accepted
        if not data:
            try:
                data = b.compare(output, stock, gold, ffmpeg, ffprobe, vmaf, metrics)
            except (OSError, ValueError, KeyError, StopIteration, subprocess.SubprocessError):
                data = {"aligned": False, "metric_status": "media probe or metric timeout"}
            b.dump(path, data)
        rows.append({"tier": tier, "camera": camera, **data})
    return rows


def matches(score, series):
    if series == "size":
        return "size_delta_pct" in score and abs(score["size_delta_pct"]) <= 5
    if "vmaf_delta" in score:
        return abs(score["vmaf_delta"]) <= 1
    return "ssim_delta" in score and abs(score["ssim_delta"]) <= 0.005


def sha_media(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").digest()


def make_visuals(folder, paths, duration, ffmpeg):
    folder.mkdir(parents=True, exist_ok=True)
    for index, fraction in enumerate((0.2, 0.5, 0.8), 1):
        output = folder / f"view-{index}.png"
        if output.is_file():
            continue
        argv = [ffmpeg, "-nostdin", "-v", "error"]
        for path in paths:
            argv += ["-ss", f"{duration * fraction:.4f}", "-i", str(path)]
        graph = ";".join(f"[{i}:v]scale=480:-2,setsar=1[v{i}]" for i in range(len(paths)))
        graph += ";" + "".join(f"[v{i}]" for i in range(len(paths))) + f"hstack=inputs={len(paths)}[out]"
        try:
            subprocess.run([*argv, "-filter_complex_threads", "1", "-filter_complex", graph,
                            "-map", "[out]", "-frames:v", "1", "-threads", "1", str(output)],
                           capture_output=True, check=True, timeout=90)
        except (OSError, subprocess.SubprocessError):
            return False
    return True


def write_report(run, result):
    b.dump(run / "report.json", result)
    with (run / "comparison.csv").open("w", newline="") as file:
        fields = ("scope", "profile", "series", "qp", "status", "wall_s", "cpu_user_s", "cpu_system_s",
                  "bytes", "size_delta_pct", "vmaf_delta", "ssim_delta", "targets_met")
        writer = csv.DictWriter(file, fieldnames=fields, extrasaction="ignore")
        writer.writeheader()
        writer.writerows(result["comparisons"])
    lines = ["# F05 overnight benchmark", "",
             f"Measurement build `{CANDIDATE}`. Forward-port measurements are separate.",
             f"Run status: {result['status']}.",
             "Prior full A/B/C timings are preliminary: 1497.440 / 691.594 / 850.083 seconds.",
             "They have no established like-for-like quality or size match.", "",
             "| Scope | Profile | Series | QP | Seconds | Size delta % | VMAF delta | SSIM delta | Match verified |",
             "| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- |"]
    for row in result["comparisons"]:
        columns = ("scope", "profile", "series", "qp", "wall_s", "size_delta_pct",
                   "vmaf_delta", "ssim_delta", "targets_met")
        values = [row.get(key) for key in columns]
        lines.append("| " + " | ".join("—" if value is None else str(value) for value in values) + " |")
    lines += ["", "GPU samples expose shared engine activity and are not separate decoder/encoder counters.",
              "The OS cache was uncontrolled. The storage samples use one verified identical clip.",
              "Sanitized case/sample details are in the JSON/JSONL files. Visual comparisons are private."]
    (run / "report.md").write_text("\n".join(lines) + "\n")

    comparable = {(row["scope"], row["profile"], row["series"]): row
                  for row in result["comparisons"] if row.get("targets_met") and row.get("wall_s")}
    answers = ["# F05 decisions", ""]
    for title, old, new in (("Encoding", "A", "B"), ("Decoding", "B", "C"), ("Scaling", "C", "D")):
        qualified = []
        for scope in ("full", "legacy-full", "short"):
            for series in ("quality", "size"):
                before = comparable.get((scope, old, series))
                after = comparable.get((scope, new, series))
                if before and after:
                    speed = before["wall_s"] / after["wall_s"]
                    qualified.append(f"{scope} {series}: {speed:.2f}× observed")
        answers.append(f"- **{title}.** " + (". ".join(qualified) if qualified
                      else "No verified like-for-like effect in the available cases.") + ".")
    shared = result.get("shared") or {}
    if shared.get("aligned") and shared.get("ratio"):
        answers.append(f"- **Shared decode.** {shared['ratio']:.2f}× on the short tested pair.")
    else:
        answers.append("- **Shared decode.** No new aligned throughput result. See prior and current evidence in JSON.")
    answers.append("- **Quality/size.** Ratios apply to the stated series. QP, per-output alignment "
                   "and quality deviations remain visible. SSIM alone is a proxy for the quality target.")
    storage = result.get("storage", {})
    valid_storage = [f"{name} {row['wall_s']:.3f}s" for name, row in storage.items()
                     if row.get("status") == "ok" and row.get("aligned") is True and row.get("wall_s") is not None]
    answers.append("- **Storage.** " + (", ".join(valid_storage) if valid_storage else "No aligned storage comparison yet.")
                   + " Cache state was uncontrolled.")
    answers.append("- **Upstream.** Keep F05a to encoders, runtime tests and software retry. "
                   "Treat decoding and scaling as experimental until aligned results and practical visual acceptance justify them.")
    answers.append("- **Remaining.** Hardware support, unmatched targets, and missing telemetry are listed in the JSON. "
                   "A short synthetic or excerpt case does not establish a full-trip benefit.")
    if result.get("keyframe_comparison"):
        answers.append("- **Keyframes.** See the paired 60× observations in JSON. "
                       "Throughput alone cannot establish equal timing or quality.")
    if not result.get("intel_gpu_samples_available") and result["status"] != "in_progress":
        answers.append("- **Telemetry.** Intel GPU engine counters were unavailable for this run.")
    (run / "decision.md").write_text("\n".join(answers) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("nvme", "usb", "legacy", "work", "run", "repo"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--tools", required=True)
    args = parser.parse_args()
    args.nvme, args.usb, args.work, args.run = [
        path.resolve(strict=True) for path in (args.nvme, args.usb, args.work, args.run)
    ]
    if any(not (os.statvfs(root).f_flag & os.ST_RDONLY) or args.work.is_relative_to(root)
           for root in (args.nvme, args.usb)):
        parser.error("Both original archives must be read-only and outside the work directory.")
    if args.nvme.stat().st_dev == args.usb.stat().st_dev or not args.run.is_relative_to(args.work):
        parser.error("Require distinct volumes and an isolated result directory.")
    head = subprocess.check_output(["git", "-C", args.repo, "rev-parse", "HEAD"], text=True).strip()
    if head != CANDIDATE:
        parser.error("The benchmark checkout must match the original measurement build.")
    lock = (args.work / ".night-lock").open("w")
    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    deadline = time.monotonic() + 7 * 3600 + 55 * 60
    result = {
        "status": "in_progress", "measurement_revision": CANDIDATE, "base": BASE, "night_tools": args.tools,
        "inputs_and_output_cache": "uncontrolled",
        "prior_owner_reported_unmatched_full_s": {"A": 1497.440, "B": 691.594, "C": 850.083, "D": None},
        "existing_evidence": audit(args.legacy), "cases": {}, "calibration": {}, "comparisons": [],
        "notes": [],
    }
    write_report(args.run, result)
    stop = threading.Event()
    sampler = threading.Thread(target=system_sampler, args=(args.run / "system.jsonl",
                               {"nvme": args.work, "usb": args.usb.parent}, stop), daemon=True)
    sampler.start()
    try:
        run_suite(args, result, deadline)
        result["status"] = "complete"
    except (KeyboardInterrupt, TimeoutError):
        result["status"] = "stopped_or_deadline"
    except (RuntimeError, ValueError, OSError, subprocess.SubprocessError):
        result["status"] = "stopped_at_setup_or_safety_check"
        result["notes"].append("A setup or safety check stopped the remaining work. See the local terminal.")
        print("F05 stopped at setup/safety check. See report.json for completed evidence.", flush=True)
        raise
    finally:
        stop.set()
        sampler.join(timeout=5)
        gpu = args.run / "gpu.jsonl"
        result["intel_gpu_samples_available"] = gpu.is_file() and gpu.stat().st_size > 0
        write_report(args.run, result)


def run_suite(args, result, deadline):
    ffmpeg, ffprobe = map(shutil.which, ("ffmpeg", "ffprobe"))
    observer = b.load_sidecar()
    ffmpeg_version = subprocess.check_output([ffmpeg, "-version"], text=True).splitlines()[0]
    rustc = subprocess.check_output(["rustc", "-Vv"], text=True).strip()
    result["ffmpeg"] = ffmpeg_version
    result["kernel"] = platform.release()
    result["metric_policy"] = "PTS/format validation, libvmaf v0.6.1 when available, SSIM proxy otherwise, and PSNR"
    legacy_build = load_object(args.legacy / "fixture-build.json")
    current_build = load_object(args.work / "fixture-build.json")
    binary = None
    for cache, folder, tool in ((legacy_build, args.legacy, LEGACY_TOOL), (current_build, args.work, args.tools)):
        if cache.get("build_key") != {"candidate": CANDIDATE, "rustc": rustc, "tools": tool}:
            continue
        path = Path(cache.get("binary", "")).resolve()
        expected_target = (folder / "target").resolve()
        if path.is_relative_to(expected_target) and path.is_file() and b.file_stamp(path) == cache.get("stamp"):
            binary = path
            break
    if binary is None:
        if shutil.disk_usage(args.work).free < 24 * GIB:
            raise RuntimeError("Need 24 GiB free for a new Rust fixture build.")
        binary = b.build(args.repo, args.work)
        b.dump(args.work / "fixture-build.json", {
            "build_key": {"candidate": CANDIDATE, "rustc": rustc, "tools": args.tools},
            "binary": str(binary), "stamp": b.file_stamp(binary),
        })
    hardware_run = subprocess.run(b.fixture_args(binary), text=True, capture_output=True, check=True,
                                  timeout=120, env=b.fixture_env(args.work / "probe", args.work, "probe", ffmpeg))
    hardware = json.loads(next(line[4:] for line in hardware_run.stdout.splitlines() if line.startswith("F05 ")))
    full = b.prepare_plan(binary, args.nvme, args.work, ffmpeg)
    node = hardware["node"]
    filters = subprocess.check_output([ffmpeg, "-hide_banner", "-filters"], text=True)
    vmaf = bool(re.search(r"\blibvmaf\b", filters))
    legacy_key = hashlib.sha256(json.dumps([
        CANDIDATE, LEGACY_TOOL, ffmpeg_version, hardware, full,
        [(Path(path).stat().st_size, Path(path).stat().st_mtime_ns) for job in full for path in job["sources"]],
        observer.gpu_hardware(), platform.release()
    ], sort_keys=True).encode()).hexdigest()[:16]
    legacy_root = args.legacy / legacy_key
    legacy_report = load_object(legacy_root / "report.json")
    verified_old = legacy_report.get("candidate") == CANDIDATE and legacy_report.get("tools") == LEGACY_TOOL
    result["matching_legacy_workload_found"] = verified_old
    result["hardware_encoder_probe"] = hardware["encoder"]
    result["host"] = {"os": platform.platform(), "cpu_count": os.cpu_count(),
                      "gpu_devices": observer.gpu_hardware()}
    result["workload"] = [{"tier": job["tier"], "camera": job["channel"],
                          "clips": len(job["sources"]), "speed_curve": job["curve"]} for job in full]
    result["storage_mounts"] = {"nvme": observer.storage_details(args.nvme),
                                "usb": observer.storage_details(args.usb)}
    cache_key = hashlib.sha256(json.dumps([legacy_key, args.tools, fingerprint(full)]).encode()).hexdigest()[:16]
    cache = args.work / "cases" / cache_key
    if cache.is_symlink() or cache.parent.is_symlink() or (cache / "excerpts").is_symlink():
        raise RuntimeError("Unexpected local case or excerpt directory.")
    cache.mkdir(parents=True, exist_ok=True)
    old_excerpts = legacy_root / "excerpts"
    legacy_clips = [old_excerpts / f"{camera}-{index}.mp4" for camera in "FIR" for index in (0, 1)]
    reuse_excerpts = verified_old and not old_excerpts.is_symlink() and all(
        path.is_file() and not path.is_symlink() for path in legacy_clips)
    short = b.samples(full, old_excerpts if reuse_excerpts else cache / "excerpts", ffmpeg, ffprobe)
    core = full[:3]
    short_core = short[:3]

    def execute(name, jobs, profile, qp=None, *, old_name=None, mode="encode",
                store=None, disable_keyframes=False, limit=900):
        if time.monotonic() + 8 >= deadline:
            raise TimeoutError("run budget")
        store = cache if store is None else store
        prior = None
        if old_name and verified_old:
            old_jobs = jobs
            if old_name.startswith(("cal-", "repeat-", "shared-", "separate-")):
                old_jobs = [{**job, "sources": [str(legacy_root / "excerpts" / Path(p).name)
                           for p in job["sources"]]} for job in jobs]
                old_paths = [Path(p) for job in old_jobs for p in job["sources"]]
                if not reuse_excerpts or not all(path.is_file() for path in old_paths):
                    old_jobs = []
            if old_jobs:
                prior = receipt(legacy_root / old_name, old_jobs, profile, qp, mode)
        if prior:
            row, files = prior
            evidence = "verified legacy job and output receipts"
        else:
            folder = store / name
            resumed = receipt(folder, jobs, profile, qp, mode)
            if not resumed and (folder.exists() or folder.is_symlink()):
                for attempt in range(1, 3):
                    other = store / f"{name}-retry-{attempt}"
                    resumed = receipt(other, jobs, profile, qp, mode)
                    folder = other
                    if resumed or not (other.exists() or other.is_symlink()):
                        break
            if resumed:
                row, files = resumed
                evidence = "resumed night job"
            else:
                floor = 1 * GIB if store == cache else 512 * 1024**2
                if (folder.exists() or folder.is_symlink() or shutil.disk_usage(store).free < floor
                        or shutil.disk_usage(args.work).free < GIB):
                    row, files = {"status": "skipped", "diagnostics": ["retry limit or storage floor"]}, []
                else:
                    try:
                        row, files = b.case(binary, folder, jobs, ffmpeg, node, profile, qp, observer, mode,
                                            deadline=min(deadline, time.monotonic() + limit),
                                            disable_keyframes=disable_keyframes,
                                            disk_floors=((args.work, GIB), (args.usb.parent, 512 * 1024**2)))
                    except (TimeoutError, subprocess.SubprocessError):
                        row, files = {"status": "failed", "diagnostics": ["per-case timeout or worker failure"]}, []
                evidence = "night job"
        measured = {**row, "evidence": evidence}
        if evidence != "night job":
            measured.pop("monotonic_start_s", None)
            measured.pop("monotonic_end_s", None)
        result["cases"][name] = measured
        write_report(args.run, result)
        print(f"{name}: {row.get('status')}", flush=True)
        return measured, files if row.get("status") == "ok" else []

    def series(stem, jobs, profile, qp=None, *, old_stem=None, limit=900):
        cases, files = [], []
        for job in jobs:
            label = f"{job['tier']}-{job['channel']}"
            detail, output = execute(f"{stem}-{label}", [job], profile, qp,
                                     old_name=f"{old_stem}/{label}" if old_stem else None, limit=limit)
            cases.append(detail)
            files.extend(output)
        measured = b.aggregate(cases)
        return measured, files if measured["status"] == "ok" else []

    def compare_group(outputs, stock, gold, jobs, metrics=True):
        return quality_rows([(output, base, ref, job["tier"], job["channel"])
                             for output, base, ref, job in zip(outputs, stock, gold, jobs)],
                            ffmpeg, ffprobe, vmaf, cache, metrics)

    def comparison(scope, profile, tag, qp, perf, rows, baseline):
        score = b.score(rows, baseline)
        row = dict(scope=scope, profile=profile, series=tag, qp=qp, status=perf["status"],
                   wall_s=perf.get("processing_wall_s"), cpu_user_s=perf.get("cpu_user_s"),
                   cpu_system_s=perf.get("cpu_system_s"), bytes=score.get("total_bytes"),
                   targets_met=matches(score, tag),
                   quality_proxy=tag == "quality" and "vmaf_delta" not in score,
                   outputs=rows, **score)
        result["comparisons"].append(row)
        write_report(args.run, result)

    a_short, stock = series("cal-A", short_core, "A", old_stem="cal-A")
    _, gold = series("cal-ref", short_core, "REF", old_stem="cal-ref")
    aq = compare_group(stock, stock, gold, short_core)
    for tag in ("quality", "size"):
        comparison("short", "A", tag, None, a_short, aq, aq)

    choices = {}
    if stock and gold and node is not None:
        for profile in ("B", "C", "D"):
            if profile == "D" and not re.search(r"\bscale_vaapi\b", filters):
                result["notes"].append("D skipped: the installed FFmpeg does not list scale_vaapi.")
                continue
            trials = {}
            def trial(qp):
                perf, files = series(f"cal-{profile}-{qp}", short_core, profile, qp,
                                      old_stem=f"cal-{profile}-{qp}", limit=360)
                rows = compare_group(files, stock, gold, short_core)
                match = b.score(rows, aq)
                trials[qp] = perf, files, rows, match
                result["calibration"][profile] = [
                    {"qp": q, "status": p["status"], "outputs": r, **score}
                    for q, (p, _, r, score) in trials.items()]
                write_report(args.run, result)
                return perf["status"] == "ok"
            if trial(26):
                for qp in (20, 32):
                    trial(qp)
                for qp in b.refine_qps([{"qp": q, **data[3]} for q, data in trials.items()])[:1]:
                    trial(qp)
            else:
                result["notes"].append(f"{profile} QP 26 failed. No transparent substitution.")
            selection = b.choose([{"qp": q, **data[3]} for q, data in trials.items()])
            choices[profile] = {}
            for tag, qp in selection.items():
                perf, files, rows, match = trials[qp]
                comparison("short", profile, tag, qp, perf, rows, aq)
                if rows and rows[0]["aligned"]:
                    visuals = result.setdefault("private_visuals_created", {})
                    if not visuals.get(profile):
                        visuals[profile] = make_visuals(args.run / "private-visuals" / profile,
                            [gold[0], stock[0], files[0]], rows[0]["duration_s"], ffmpeg)
                        result["private_visuals_order"] = ["lossless reference", "A", "named profile"]
                if matches(match, tag):
                    choices[profile][tag] = qp
            if not selection and trials:
                result["notes"].append(f"{profile}: no temporally and structurally comparable short output.")
    elif node is None:
        result["notes"].append("No verified Linux VA-API encoder. Hardware profiles were skipped.")

    # Use one successful fixed profile for the controlled auxiliary comparisons.
    active = "B" if any(case.get("successful_profile") == "B" for case in result["cases"].values()) else "A"
    old_qp = legacy_report.get("calibration", {}).get(active, {}).get("selected", {}).get("size")
    qp = old_qp if active == "B" and type(old_qp) is int else (26 if active == "B" else None)
    old_pair = verified_old and active == "B" and qp == old_qp
    shared = [short[0], short[3]]
    separate, individual = series(f"separate-{active}", shared, active, qp, old_stem=f"separate-{active}" if old_pair else None, limit=420)
    joined, joined_paths = execute(f"shared-{active}", shared, active, qp, old_name=f"shared-{active}" if old_pair else None, mode="shared", limit=420)
    aligned = compare_group(joined_paths, individual, individual, shared, metrics=False)
    result["shared"] = {"profile": active, "aligned": bool(aligned) and all(row["aligned"] for row in aligned),
                        "compare": aligned,
                        "ratio": separate["processing_wall_s"] / joined["wall_s"]
                        if separate["status"] == joined["status"] == "ok" and joined.get("wall_s") else None}

    selected = [short[2]]
    enabled, enabled_files = execute(f"keyframes-{active}-auto", selected, active, qp,
                                     old_name=f"cal-{active}{f'-{qp}' if qp else ''}/60x-R", limit=420)
    if any(item.get("keyframe_only_requested") for item in enabled.get("attempts", [])):
        disabled, disabled_files = execute(f"keyframes-{active}-full", selected, active, qp,
                                            disable_keyframes=True, limit=420)
        alignment = compare_group(disabled_files, enabled_files, enabled_files, selected)
        result["keyframe_comparison"] = {"profile": active, "auto_s": enabled.get("wall_s"),
            "full_decode_s": disabled.get("wall_s"), "output_comparison_against_keyframe_variant": alignment}
    else:
        result["keyframe_comparison"] = {"status": "not triggered on selected excerpt"}
    write_report(args.run, result)

    # Read the same original clip, without re-staging it to the other source disk.
    original = Path(full[2]["sources"][0]).resolve(strict=True)
    usb_clip = (args.usb / original.relative_to(args.nvme)).resolve()
    if not usb_clip.is_relative_to(args.usb):
        raise RuntimeError("The matched USB clip resolves outside the read-only archive.")
    equal = False
    try:
        equal = (usb_clip.is_file() and original.stat().st_size == usb_clip.stat().st_size
                 and sha_media(original) == sha_media(usb_clip))
    except OSError:
        result["notes"].append("Storage verification could not read both clip copies.")
    if equal:
        usb_work = args.usb.parent / f".tripviewer-f05-night-{cache_key}"
        if usb_work.is_symlink() or (usb_work.exists() and usb_work.stat().st_dev != args.usb.stat().st_dev):
            raise RuntimeError("Unexpected USB benchmark directory.")
        usb_work.mkdir(exist_ok=True)
        storage = {}
        storage_files = {}
        span = float(b.run_json([ffprobe, "-v", "error", "-show_entries", "format=duration",
                                "-of", "json", str(original)])["format"]["duration"])
        job = {**full[2], "sources": [str(original)],
               "curve": [{"concatStart": 0, "concatEnd": span, "rate": 60}]}
        for label, src, store in (("nvme-to-nvme", original, cache),
                                  ("usb-to-nvme", usb_clip, cache),
                                  ("usb-to-usb", usb_clip, usb_work)):
            local = [{**job, "sources": [str(src)]}]
            measured, output = execute(f"storage-{label}", local, active, qp, store=store, limit=900)
            storage[label] = outcome(measured)
            storage_files[label] = output
            baseline = storage_files["nvme-to-nvme"]
            aligned = compare_group(output, baseline, baseline, local, metrics=False)
            storage[label]["aligned"] = bool(aligned) and all(row["aligned"] for row in aligned)
            result["storage"] = storage
            write_report(args.run, result)
        result["storage_inputs_sha256_equal"] = True
    else:
        result["storage_inputs_sha256_equal"] = False
        result["notes"].append("Storage skipped: identical readable originals could not be verified.")
    write_report(args.run, result)

    # Recheck available full renders even when no new short calibration qualifies.
    # This can resolve an earlier metadata-comparison failure without an encode.
    if verified_old:
        def old_full(stem, profile, qp):
            items = [receipt(legacy_root / stem / f"{job['tier']}-{job['channel']}",
                             [job], profile, qp, "encode") for job in core]
            if not all(items):
                return b.aggregate([]), []
            return b.aggregate([row for row, _ in items]), [files[0] for _, files in items]

        known_a, known_base = old_full("full-A", "A", None)
        _, known_ref = old_full("full-ref", "REF", None)
        if known_base and known_ref:
            known_quality = compare_group(known_base, known_base, known_ref, core)
            for tag in ("quality", "size"):
                comparison("legacy-full", "A", tag, None, known_a, known_quality, known_quality)
                for profile in PROFILES[1:]:
                    qp = legacy_report.get("calibration", {}).get(profile, {}).get("selected", {}).get(tag)
                    if type(qp) is not int:
                        continue
                    perf, files = old_full(f"full-{profile}-{qp}", profile, qp)
                    if files:
                        rows = compare_group(files, known_base, known_ref, core)
                        comparison("legacy-full", profile, tag, qp, perf, rows, known_quality)

    if not any(choices.values()):
        result["notes"].append("Full encoding skipped: the short cases did not establish a comparable setting.")
        return
    if deadline - time.monotonic() < 45 * 60:
        result["notes"].append("Full encoding deferred: insufficient remaining budget.")
        return

    a_full, base_files = series("full-A", core, "A", old_stem="full-A", limit=2100)
    _, gold_files = series("full-ref", core, "REF", old_stem="full-ref", limit=2100)
    a_outputs = compare_group(base_files, base_files, gold_files, core)
    for tag in ("quality", "size"):
        comparison("full", "A", tag, None, a_full, a_outputs, a_outputs)
    if not base_files or not gold_files:
        result["notes"].append("Full matched runs skipped after a failed reference.")
        return
    evaluated = {}
    for tag in ("quality", "size"):
        for profile, selection in choices.items():
            qp = selection.get(tag)
            if qp is None or deadline - time.monotonic() < 15 * 60:
                continue
            key = profile, qp
            if key not in evaluated:
                perf, outputs = series(f"full-{profile}-{qp}", core, profile, qp,
                                       old_stem=f"full-{profile}-{qp}", limit=2100)
                rows = compare_group(outputs, base_files, gold_files, core)
                evaluated[key] = perf, rows, outputs
            perf, rows, outputs = evaluated[key]
            comparison("full", profile, tag, qp, perf, rows, a_outputs)


def interrupt(_signum, _frame):
    raise KeyboardInterrupt


if __name__ == "__main__":
    os.umask(0o077)
    signal.signal(signal.SIGTERM, interrupt)
    main()
