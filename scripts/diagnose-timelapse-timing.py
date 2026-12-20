#!/usr/bin/env python3
"""Read only rendered MP4 headers and completion timing; never open originals/DB.

Requirements/test evidence: @Marcus-P. Codex assisted diagnostic tooling.
No encoding, file changes or uploads. Reports omit paths and source references.
"""

import argparse
import json
import math
import os
from pathlib import Path
import re
import subprocess


def timing_summary(receipt):
    curve = receipt.get("curve")
    if not isinstance(curve, list) or not curve:
        return {"error": "missing timing curve"}
    expected = 0.0
    rates = set()
    spans = {}
    previous_end = 0.0
    try:
        for part in curve:
            start, end, rate = (float(part[key]) for key in ("concatStart", "concatEnd", "rate"))
            if not all(math.isfinite(x) for x in (start, end, rate)) or rate <= 0 or start < previous_end or end <= start:
                raise ValueError()
            expected += (end - start) / rate
            previous_end = end
            rates.add(rate)
            spans[str(int(rate))] = spans.get(str(int(rate)), 0.0) + end - start
    except (TypeError, KeyError, ValueError):
        return {"error": "invalid timing curve"}
    return {"origin": receipt.get("timing_origin"), "windows": len(curve),
            "rates": sorted(rates), "source_seconds_by_rate": {rate: round(span, 6) for rate, span in spans.items()},
            "expected_duration_s": round(expected, 6),
            "allowed_difference_s": round(0.15 + len(curve) / 30, 6)}


def inspect(directory, trip_id, ffprobe):
    env = os.environ.copy()
    for key in ("LD_LIBRARY_PATH", "LD_PRELOAD"):
        env.pop(key, None)
    rows = []
    for tier in ("8x", "16x", "60x"):
        for channel in ("F", "I", "R"):
            path = directory / f"{trip_id}_{tier}_{channel}.mp4"
            row = {"tier": tier, "channel": channel, "video_present": path.is_file()}
            rows.append(row)
            if not path.is_file() or path.is_symlink():
                continue
            try:
                result = subprocess.run([ffprobe, "-v", "error", "-select_streams", "v:0",
                    "-show_entries", "format=duration:stream=duration,avg_frame_rate,nb_frames,width,height",
                    "-of", "json", str(path)], env=env, capture_output=True, timeout=10, check=True)
                data = json.loads(result.stdout)
                row["duration_s"] = float(data["format"]["duration"])
                row["video"] = data.get("streams", [])
            except (OSError, ValueError, KeyError, subprocess.SubprocessError):
                row["probe_error"] = "MP4 header probe failed or timed out"
            receipt = path.with_suffix(".mp4.tripviewer.json")
            row["receipt_present"] = receipt.is_file()
            if receipt.is_file() and not receipt.is_symlink():
                try:
                    if receipt.stat().st_size > 1024 * 1024:
                        raise ValueError()
                    row["timing"] = timing_summary(json.loads(receipt.read_bytes()))
                except (OSError, ValueError, TypeError, AttributeError):
                    row["timing"] = {"error": "unreadable completion metadata"}
    return {"report_version": 2, "operation": "read_only_rendered_timing_inventory", "files_changed": False,
            "originals_read": False, "database_opened": False, "outputs": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--trip-id", required=True)
    parser.add_argument("--ffprobe", default="/usr/bin/ffprobe")
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9a-fA-F-]{36}", args.trip_id):
        parser.error("Expected a trip UUID")
    print(json.dumps(inspect(args.directory, args.trip_id, args.ffprobe), indent=2))


if __name__ == "__main__":
    main()
