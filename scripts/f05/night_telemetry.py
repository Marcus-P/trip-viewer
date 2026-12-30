"""Small local samplers. Retain numeric counters and fixed engine-class names."""
import json
from os import major as os_major, minor as os_minor
import re
from pathlib import Path
import sys
import time


def intel_row(sample):
    frequency = sample.get("frequency") or {}
    engines = {}
    for name, row in (sample.get("engines") or {}).items():
        if isinstance(row, dict) and re.fullmatch(r"[a-zA-Z0-9 /_-]{1,48}", name):
            busy = row.get("busy")
            if isinstance(busy, (int, float)):
                engines[name] = busy
    actual = frequency.get("actual") if isinstance(frequency, dict) else None
    if not engines and not isinstance(actual, (int, float)):
        return None
    return {"monotonic_s": time.monotonic(), "engine_busy_percent": engines,
            "actual_frequency_mhz": actual if isinstance(actual, (int, float)) else None}


def gpu_stream(target, source=sys.stdin):
    decoder = json.JSONDecoder()
    pending = ""
    with target.open("x", encoding="utf-8", buffering=1) as output:
        for line in source:
            pending = (pending + line).lstrip(" \r\n\t[,]")
            while pending:
                try:
                    value, end = decoder.raw_decode(pending)
                except json.JSONDecodeError:
                    # Do not retain arbitrary unparseable text or raw clients.
                    if len(pending) > 1024 * 1024:
                        pending = ""
                    break
                pending = pending[end:].lstrip(" \r\n\t[,]")
                if isinstance(value, dict) and (row := intel_row(value)):
                    output.write(json.dumps(row, allow_nan=False) + "\n")


def system_sampler(output, destinations, stop):
    """System counters can include other programs. Fields are cumulative."""
    allowed = {"MemTotal", "MemAvailable", "SwapTotal", "SwapFree"}
    cpu = Path("/proc/stat")
    memory = Path("/proc/meminfo")
    devices = {}
    for label, directory in destinations.items():
        device = directory.stat().st_dev
        devices[label] = Path("/sys/dev/block") / f"{os_major(device)}:{os_minor(device)}" / "stat"
    with output.open("x", encoding="utf-8", buffering=1) as file:
        while not stop.is_set():
            try:
                cpu_ticks = [int(value) for value in cpu.read_text().splitlines()[0].split()[1:9]]
                mem = {}
                for line in memory.read_text().splitlines():
                    key, value = line.split(":", 1)
                    if key in allowed:
                        mem[key] = int(value.split()[0])
                disks = {}
                for label, path in devices.items():
                    try:
                        record = [int(value) for value in path.read_text().split()]
                        disks[label] = {"sectors_read": record[2], "sectors_written": record[6],
                                        "io_ms": record[9]}
                    except (OSError, ValueError, IndexError):
                        disks[label] = None
                file.write(json.dumps({"monotonic_s": time.monotonic(), "cpu_ticks": cpu_ticks,
                                       "memory_kib": mem, "disks": disks}) + "\n")
            except (OSError, ValueError, IndexError):
                break
            stop.wait(4)


if __name__ == "__main__":
    gpu_stream(Path(sys.argv[1]))
