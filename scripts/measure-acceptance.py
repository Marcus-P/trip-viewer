#!/usr/bin/env python3
"""Local Trip Viewer acceptance sidecar, extended from the GPS test collector."""
import argparse
from collections import Counter, defaultdict
import datetime
import json
import os
from pathlib import Path
import platform
import re
import shutil
import signal
import sqlite3
import subprocess
import threading
import time

INTERVAL = 2.0
PROFILES = re.compile(
    r"^\[timelapse\] processing: encoder=([\w-]+) decoder=([\w-]+) "
    r"software-scale=(true|false) scaler=(CPU|GPU / (?:CUDA|VA-API|QSV|AMF|D3D11)|[\w-]+) filter-threads=(\d+)\s*$"
)
JOBS = re.compile(
    r"^\[timelapse\] job done: trip=\S+ tier=(8x|16x|60x) channel=([FIR]) "
    r"elapsed=([0-9.]+)s gaps=(\d+) segments=(\d+)\s*$"
)
ARCHIVE = re.compile(r"^\[archive\] phase=(discovering|metadata|grouping|persisting|walking|ready) elapsed_ms=(\d+)\s*$")
EVENTS = (
    ("[video-server] listening on 127.0.0.1:", "video_server_ready"),
    ("[timelapse] shared 8x/16x decode started", "shared_started"),
    ("[timelapse] shared 8x/16x decode fell back", "shared_fallback"),
    ("[timelapse] shared encode failed, encoding separately:", "shared_fallback"),
    ("[gps] read failed for ", "gps_read_error_log"),
    ("[timelapse] keyframe-only decode selected", "keyframe_only"),
    ("[timelapse] hardware processing failed", "processing_fallback"),
    ("[timelapse] GPU job failed", "encoder_fallback"),
    ("[sync] watchdog: kick", "watchdog"),
)


def command(*args):
    try:
        return subprocess.run(
            args, capture_output=True, check=True, text=True, timeout=5,
        ).stdout.strip()
    except (OSError, ValueError, subprocess.SubprocessError):
        return ""


def proc_sample(group, ffmpeg):
    result = {}
    for stat in Path("/proc").glob("[0-9]*/stat"):
        try:
            fields = stat.read_text().rsplit(")", 1)[1].split()
            if int(fields[2]) != group:
                continue
            sample_ffmpeg(stat.parent, (stat.parent.name, fields[19]), ffmpeg)
            io = dict(line.split(":", 1) for line in stat.with_name("io").read_text().splitlines())
            result[(int(stat.parent.name), int(fields[19]))] = (
                int(fields[11]) + int(fields[12]), int(fields[21]) * os.sysconf("SC_PAGE_SIZE"),
                int(io["read_bytes"]), int(io["write_bytes"]),
            )
        except (OSError, ValueError, IndexError, KeyError):
            continue
    return result


def sample_ffmpeg(process, process_key, counts):
    # Read arguments in memory only. Store fixed labels and counts.
    if process_key in counts or process.joinpath("comm").read_text().strip() != "ffmpeg":
        return
    args = process.joinpath("cmdline").read_bytes().split(b"\0")
    encoders = {b"hevc_nvenc", b"hevc_vaapi", b"hevc_qsv", b"hevc_amf", b"libx265"}
    output = [arg.decode("ascii") for arg in args if arg in encoders]
    if not output:
        return
    pairs = list(zip(args, args[1:]))
    hwaccel = next((name for name in ("cuda", "vaapi", "qsv", "d3d11va")
                    if (b"-hwaccel", name.encode()) in pairs), "none_requested")
    filters = next((value for flag, value in pairs if flag in (b"-filter_complex", b"-vf")), b"")
    scaler = next((name for name in ("scale_cuda", "scale_vaapi", "scale_qsv", "vpp_amf", "scale")
                   if name.encode() + b"=" in filters), "unspecified")
    branches = sum(flag == b"-map" and value.startswith(b"[out") for flag, value in pairs)
    counts[process_key] = (
        ",".join(output), hwaccel, scaler, branches > 1, (b"-skip_frame", b"nokey") in pairs,
    )


def seed_inventory(archive):
    """Check persisted associations in the same mounted view the app will use."""
    db_file = archive / ".tripviewer" / "tripviewer.db"
    db = sqlite3.connect(db_file.resolve().as_uri() + "?mode=ro", uri=True, timeout=1)
    try:
        rows = db.execute("""
            SELECT j.trip_id, j.tier, j.channel, j.status, j.output_path,
                   j.speed_curve_json, t.id IS NOT NULL, coalesce(g.point_count, 0)
            FROM timelapse_jobs j
            LEFT JOIN trips t ON t.id = j.trip_id
            LEFT JOIN trip_gps g ON g.trip_id = j.trip_id
        """).fetchall()
        live = db.execute("SELECT COUNT(*) FROM segments WHERE is_tombstone = 0").fetchone()[0]
    finally:
        db.close()

    inventory = Counter()
    attached = set()
    for trip, tier, channel, status, path, curve, trip_exists, gps_count in rows:
        inventory["job_rows"] += 1
        if status != "done":
            continue
        inventory["done_rows"] += 1
        expected = f"Timelapses/{trip}_{tier}_{channel}.mp4"
        if path != expected:
            inventory["unexpected_done_paths"] += 1
            continue
        output = archive / expected
        if output.is_symlink() or not output.is_file() or output.stat().st_size == 0:
            inventory["unavailable_done_files"] += 1
            continue
        if not trip_exists or gps_count <= 0 or not curve:
            inventory["incomplete_done_links"] += 1
            continue
        if tier not in ("8x", "16x", "60x") or channel not in ("F", "I", "R"):
            inventory["unexpected_tier_or_channel"] += 1
            continue
        inventory["ready_outputs"] += 1
        attached.add((trip, tier, channel))
    inventory["complete_trip_sets"] = sum(
        all((trip, tier, channel) in attached
            for tier in ("8x", "16x", "60x") for channel in ("F", "I", "R"))
        for trip in {trip for trip, _, _ in attached}
    )
    inventory["visible_live_segment_rows"] = live
    return dict(inventory)


def cache_rows(archive):
    path = archive / ".tripviewer" / "gps_cache.db"
    if not path.is_file():
        return None
    try:
        with sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True, timeout=0.1) as db:
            return db.execute("SELECT COUNT(*) FROM clips").fetchone()[0]
    except sqlite3.Error:
        return None


def observe_gps_ui(pid, started, stop, events, observer):
    # The unmodified upstream app exposes the progress label through accessibility.
    # This measures visible loading intervals, at the observer's sampling resolution.
    try:
        import gi
        gi.require_version("Atspi", "2.0")
        from gi.repository import Atspi
        Atspi.init()
        Atspi.set_timeout(500, 500)
        observer["status"] = "waiting_for_app"
        desktop = Atspi.get_desktop(0)
        app = None
        active = None
        pattern = re.compile(r"Reading GPS: (\d+) of (\d+) clips")
        while not stop.is_set():
            if app is None:
                for index in range(desktop.get_child_count()):
                    candidate = desktop.get_child_at_index(index)
                    if candidate and candidate.get_process_id() == pid:
                        app = candidate
                        break
                if app is None:
                    stop.wait(0.5)
                    continue
            observer["status"] = "polling"
            stack = [app]
            progress = None
            for _ in range(320):
                if not stack:
                    break
                node = stack.pop()
                if not node:
                    continue
                match = pattern.fullmatch(node.get_name() or "")
                if match:
                    progress = tuple(map(int, match.groups()))
                    break
                stack.extend(node.get_child_at_index(i) for i in
                             reversed(range(min(node.get_child_count(), 320))))
            elapsed = round(time.monotonic() - started, 3)
            if progress is not None:
                done, total = progress
                if active is None or total != active["clips"] or done < active["last_progress"]:
                    active = {"start_s": elapsed, "clips": total, "last_progress": done}
                    events.append(active)
                active["last_progress"] = done
                if done == total:
                    active.setdefault("all_reported_s", elapsed)
            elif active is not None:
                active["label_disappeared_s"] = elapsed
                active = None
            stop.wait(0.5)
    except Exception:
        observer["status"] = "unavailable"


def gpu_hardware():
    cards = []
    for path in Path("/sys/class/drm").glob("card*/device"):
        try:
            vendor = (path / "vendor").read_text().strip()
            device = (path / "device").read_text().strip()
            if all(re.fullmatch(r"0x[0-9a-f]{4}", value) for value in (vendor, device)):
                cards.append({"vendor": vendor, "device": device})
        except OSError:
            pass
    return cards


def gpu_sample():
    busy = []
    memory = []
    for path in Path("/sys/class/drm").glob("card*/device/gpu_busy_percent"):
        try:
            busy.append(int(path.read_text().strip()))
        except (OSError, ValueError):
            pass
    for line in command(
        "nvidia-smi", "--query-gpu=utilization.gpu,memory.used",
        "--format=csv,noheader,nounits",
    ).splitlines():
        if match := re.fullmatch(r"\s*(\d+)\s*,\s*(\d+)\s*", line):
            busy.append(int(match[1]))
            memory.append(int(match[2]))
    return max(busy, default=None), max(memory, default=None)


def archive_outputs(archive):
    outputs = {}
    for path in (archive / "Timelapses").glob("*.mp4"):
        if path.is_file() and not path.is_symlink():
            stat = path.stat()
            outputs[path] = (stat.st_size, stat.st_mtime_ns)
    return outputs


def validate_outputs(before, after):
    changed = [path for path, stamp in after.items() if before.get(path) != stamp]
    output = {"new_or_changed": len(changed), "existing_unchanged": sum(
        before.get(path) == stamp for path, stamp in after.items()
    ), "missing_since_start": len(before.keys() - after.keys()), "probed": []}
    for path in changed[:18]:
        data = command("ffprobe", "-v", "error", "-select_streams", "v:0",
                       "-show_entries", "stream=codec_name,duration,nb_frames",
                       "-of", "json", str(path))
        match = re.search(r"_(8x|16x|60x)_([FIR])\.mp4$", path.name)
        identity = dict(zip(("tier", "channel"), match.groups())) if match else {}
        try:
            stream = json.loads(data)["streams"][0]
            output["probed"].append({**identity,
                "bytes": after[path][0], "codec": stream.get("codec_name"),
                "duration_s": float(stream["duration"]), "frames": int(stream["nb_frames"]),
            })
        except (ValueError, KeyError, IndexError):
            output["probed"].append({**identity, "bytes": after[path][0], "probe": "unavailable"})
    return output


class Report:
    """Aggregate the earlier numeric GPS protocol and allowlisted runtime events."""
    def __init__(self):
        self.gps = defaultdict(lambda: {"cache_hits": 0, "cache_misses": 0, "read_errors": 0})
        self.events = Counter()
        self.profiles = Counter()
        self.jobs = []
        self.archive_phases = []
        self.server_ready_ms = None

    def consume(self, line, elapsed):
        if line.startswith("GPS-MEASURE "):
            try:
                event = json.loads(line.removeprefix("GPS-MEASURE "))
                if type(event["id"]) is not int:
                    return
                fields = self.gps[event["id"]]
                if event["event"] == "request":
                    fields["clips"] = int(event["total"])
                elif event["event"] == "clip_read":
                    fields["cache_hits" if event["cache_hit"] else "cache_misses"] += 1
                    fields["read_errors"] += not event["success"]
                elif event["event"] in ("complete", "first_validated_clip", "cancelled"):
                    fields[event["event"] + "_ms"] = float(event["ms"])
            except (ValueError, KeyError, TypeError):
                return
        elif match := PROFILES.match(line):
            self.profiles["/".join(match.groups())] += 1
        elif match := JOBS.match(line):
            tier, channel, seconds, gaps, segments = match.groups()
            self.jobs.append(dict(tier=tier, channel=channel, elapsed_s=float(seconds),
                                  gaps=int(gaps), segments=int(segments)))
        elif match := ARCHIVE.match(line):
            self.archive_phases.append(dict(phase=match[1], elapsed_ms=int(match[2])))
        else:
            for prefix, event in EVENTS:
                if line.startswith(prefix):
                    self.events[event] += 1
                    if event == "video_server_ready" and self.server_ready_ms is None:
                        self.server_ready_ms = round(elapsed * 1000)
                    break


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--reports", required=True, type=Path)
    parser.add_argument("--upstream", action="store_true", help="Observe an unmodified upstream build")
    parser.add_argument("--verify-seeded", action="store_true", help="Require a complete pre-rendered trip")
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{40}", args.commit) or not args.archive.is_dir():
        parser.error("Provide the full commit and an existing archive copy.")
    args.reports.mkdir(parents=True, mode=0o700, exist_ok=True)
    version = command("ffmpeg", "-version").splitlines()
    storage = command("findmnt", "-n", "-o", "FSTYPE", "--target", str(args.archive))
    source = command("findmnt", "-n", "-o", "SOURCE", "--target", str(args.archive))
    medium = command("lsblk", "-ndo", "TRAN,ROTA", source.split("[", 1)[0]) if source.startswith("/dev/") else ""
    if not re.fullmatch(r"[\w -]{1,36}", medium):
        medium = None
    host = {
        "os": platform.freedesktop_os_release().get("PRETTY_NAME"),
        "kernel": platform.release(), "architecture": platform.machine(),
        "logical_cpus": os.cpu_count(), "gpu_devices": gpu_hardware(),
        "host_memory_bytes": os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE"),
        "nvidia_driver_version": next((line for line in command(
            "nvidia-smi", "--query-gpu=driver_version", "--format=csv,noheader"
        ).splitlines() if re.fullmatch(r"[0-9.]+", line)), None),
        "ffmpeg_version": version[0].split()[2] if version else None,
        "ffprobe_available": bool(command("ffprobe", "-version")),
        "wayland": bool(os.environ.get("WAYLAND_DISPLAY")),
        "archive_fs": storage if re.fullmatch(r"[\w-]{1,24}", storage) else None,
        "archive_transport_and_rotational": medium,
        "cache_state": "uncontrolled",
        "cpu_model": next((line.split(":", 1)[1].strip()
                          for line in Path("/proc/cpuinfo").read_text().splitlines()
                          if line.startswith("model name") and ":" in line), None),
    }
    output_folder = args.archive / "Timelapses"
    if not output_folder.is_dir():
        output_folder = args.archive
    free_before = shutil.disk_usage(output_folder).free
    before = archive_outputs(args.archive)
    cache_before = cache_rows(args.archive) if args.upstream else None
    seed_before = None
    if args.verify_seeded:
        seed_before = seed_inventory(args.archive)
        print(f"Seeded archive before startup: {json.dumps(seed_before, sort_keys=True)}", flush=True)
        if seed_before.get("ready_outputs") != 9 or seed_before.get("complete_trip_sets") != 1 or len(before) != 9:
            parser.error("Seeded trip did not resolve all nine existing renders and their metadata. No app launched.")
    report = Report()
    started = time.monotonic()
    process = subprocess.Popen(
        [str(args.binary.resolve())], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
        text=True, errors="replace", start_new_session=True,
        env=os.environ.copy() if args.upstream else {**os.environ, "TRIPVIEWER_ACCEPTANCE_MEASURE": "1"},
    )
    stop = threading.Event()
    usage = {"samples": 0, "peak_process_tree_rss_bytes": 0}
    samples = {}
    ffmpeg = {}
    ui_events = []
    ui_observer = {"status": "disabled"}
    gpu_peaks = {"system_gpu_busy_percent": None, "system_nvidia_used_mib": None}

    def sample():
        while not stop.is_set():
            current = proc_sample(process.pid, ffmpeg)
            samples.update(current)
            usage["samples"] += 1
            usage["peak_process_tree_rss_bytes"] = max(
                usage["peak_process_tree_rss_bytes"], sum(row[1] for row in current.values()),
            )
            if usage["samples"] % 3 == 1:
                for key, value in zip(gpu_peaks, gpu_sample()):
                    if value is not None:
                        gpu_peaks[key] = max(gpu_peaks[key] or 0, value)
            stop.wait(INTERVAL)

    worker = threading.Thread(target=sample, daemon=True)
    worker.start()
    if args.upstream:
        threading.Thread(target=observe_gps_ui,
                         args=(process.pid, started, stop, ui_events, ui_observer), daemon=True).start()

    def forward(signum, _):
        if process.poll() is None:
            try:
                os.killpg(process.pid, signum)
            except ProcessLookupError:
                pass

    signal.signal(signal.SIGINT, forward)
    signal.signal(signal.SIGTERM, forward)
    print("Messung läuft. Bitte ausschließlich die vorbereitete Archivkopie öffnen.", flush=True)
    for line in process.stderr:
        report.consume(line, time.monotonic() - started)
    status = process.wait()
    elapsed = time.monotonic() - started
    stop.set()
    worker.join()
    usage.update(
        sampled_cpu_seconds=sum(row[0] for row in samples.values()) / os.sysconf("SC_CLK_TCK"),
        sampled_read_bytes=sum(row[2] for row in samples.values()),
        sampled_write_bytes=sum(row[3] for row in samples.values()),
    )
    renders = validate_outputs(before, archive_outputs(args.archive))
    result = dict(
        commit=args.commit, exit_status=status, host=host, session_seconds=round(elapsed, 2),
        sampling_interval_seconds=INTERVAL, resources={**usage, **gpu_peaks}, workload={
            "initial_finished_outputs": len(before), "final_outputs": renders,
            "output_filesystem_free_before_bytes": free_before,
            "output_filesystem_free_after_bytes": shutil.disk_usage(output_folder).free,
        }, gps_requests=list(report.gps.values()), encode_profiles=report.profiles,
        completed_timelapse_jobs=report.jobs, archive_phases=report.archive_phases,
        events=report.events, video_server_ready_ms=report.server_ready_ms,
    )
    result["ffmpeg_command_samples"] = [
        {"encoders": encoders.split(","), "decode_requested": decode, "scaler": scaler,
         "shared_outputs": shared, "keyframe_only_requested": keyframes, "process_count": count}
        for (encoders, decode, scaler, shared, keyframes), count in Counter(ffmpeg.values()).items()
    ]
    if args.upstream:
        result["gps_upstream_observer"] = {
            "accessibility": dict(ui_observer), "progress_intervals": [dict(item) for item in ui_events],
            "clip_cache_rows_before": cache_before, "clip_cache_rows_after": cache_rows(args.archive),
        }
    if args.verify_seeded:
        try:
            seed_after = seed_inventory(args.archive)
        except (OSError, sqlite3.Error):
            seed_after = {"status": "unavailable"}
        result["seeded_archive"] = {"before": seed_before, "after": seed_after}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")
    output = args.reports / f"acceptance-{stamp}.json"
    with output.open("x", encoding="utf-8") as file:
        json.dump(result, file, indent=2, allow_nan=False)
        file.write("\n")
    summary = (
        f"{len(report.gps)} GPS-Läufe, {len(report.jobs)} fertige Encode-Jobs, "
        f"{renders['new_or_changed']} neue oder geänderte Dateien, Exit-Code {status}."
    )
    output.with_suffix(".txt").write_text(summary + "\n", encoding="utf-8")
    print(summary)
    print(f"Lokaler Bericht: {output}")
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    raise SystemExit(main())
