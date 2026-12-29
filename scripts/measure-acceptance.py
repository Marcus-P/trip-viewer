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
import signal
import subprocess
import threading
import time

INTERVAL = 2.0
PROFILES = re.compile(
    r"^\[timelapse\] processing: encoder=(\w+) decoder=(\w+) "
    r"software-scale=(true|false) scaler=([\w-]+) filter-threads=(\d+)\s*$"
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


def proc_sample(group):
    result = {}
    for stat in Path("/proc").glob("[0-9]*/stat"):
        try:
            fields = stat.read_text().rsplit(")", 1)[1].split()
            if int(fields[2]) != group:
                continue
            io = dict(line.split(":", 1) for line in stat.with_name("io").read_text().splitlines())
            result[(int(stat.parent.name), int(fields[19]))] = (
                int(fields[11]) + int(fields[12]), int(fields[21]) * os.sysconf("SC_PAGE_SIZE"),
                int(io["read_bytes"]), int(io["write_bytes"]),
            )
        except (OSError, ValueError, IndexError, KeyError):
            continue
    return result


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
        try:
            stream = json.loads(data)["streams"][0]
            output["probed"].append({
                "bytes": after[path][0], "codec": stream.get("codec_name"),
                "duration_s": float(stream["duration"]), "frames": int(stream["nb_frames"]),
            })
        except (ValueError, KeyError, IndexError):
            output["probed"].append({"bytes": after[path][0], "probe": "unavailable"})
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
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{40}", args.commit) or not args.archive.is_dir():
        parser.error("Provide the full commit and an existing archive copy.")
    args.reports.mkdir(parents=True, mode=0o700, exist_ok=True)
    version = command("ffmpeg", "-version").splitlines()
    storage = command("findmnt", "-n", "-o", "FSTYPE", "--target", str(args.archive))
    source = command("findmnt", "-n", "-o", "SOURCE", "--target", str(args.archive))
    medium = command("lsblk", "-ndo", "TRAN,ROTA", source) if source.startswith("/dev/") else ""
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
    before = archive_outputs(args.archive)
    report = Report()
    started = time.monotonic()
    process = subprocess.Popen(
        [str(args.binary.resolve())], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
        text=True, errors="replace", start_new_session=True,
        env={**os.environ, "TRIPVIEWER_ACCEPTANCE_MEASURE": "1"},
    )
    stop = threading.Event()
    usage = {"samples": 0, "peak_process_tree_rss_bytes": 0}
    samples = {}
    gpu_peaks = {"system_gpu_busy_percent": None, "system_nvidia_used_mib": None}

    def sample():
        while not stop.is_set():
            current = proc_sample(process.pid)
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
        }, gps_requests=list(report.gps.values()), encode_profiles=report.profiles,
        completed_timelapse_jobs=report.jobs, archive_phases=report.archive_phases,
        events=report.events, video_server_ready_ms=report.server_ready_ms,
    )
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
