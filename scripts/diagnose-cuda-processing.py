#!/usr/bin/env python3
"""Bounded, read-only CUDA diagnosis for the owner's timelapse investigation.

Requirements/test evidence: @Marcus-P. Codex assisted this diagnostic tooling.
No database changes, video outputs, network requests or automatic uploads.
"""

import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess

FILTER = "[0:v]scale_cuda=1920:-2:format=yuv420p,setpts=PTS/8[out]"
UPLOAD_FILTER = (
    "[0:v]format=nv12,hwupload_cuda,"
    "scale_cuda=1920:-2:format=yuv420p,setpts=PTS/8[out]"
)


def source_from_log(path):
    with path.open("rb") as stream:
        stream.seek(max(0, path.stat().st_size - 1024 * 1024))
        text = stream.read(1024 * 1024).decode(errors="replace")
    for value in reversed(re.findall(r"Input file #0 \((.+?)\):", text)):
        candidate = Path(value)
        if candidate.is_file():
            return candidate
    raise ValueError("No accessible source in the log; supply --video with one recording.")


def command(binary, source, kind):
    args = [binary, "-hide_banner", "-nostdin", "-loglevel", "debug",
            "-filter_complex_threads", "2", "-threads:v", "1"]
    if kind != "software_decode_cuda_scale":
        args += ["-extra_hw_frames", "8", "-hwaccel", "cuda",
                 "-hwaccel_output_format", "cuda"]
    if kind == "cuda_with_input_trim":
        args += ["-t", "8"]
    args += ["-i", str(source)]
    if kind == "cuda_decode_only":
        args += ["-map", "0:v:0", "-c:v", "wrapped_avframe"]
    else:
        graph = UPLOAD_FILTER if kind == "software_decode_cuda_scale" else FILTER
        args += ["-filter_complex", graph, "-map", "[out]", "-c:v", "hevc_nvenc",
                 "-preset", "p5", "-cq", "26", "-tag:v", "hvc1",
                 "-fps_mode", "cfr"]
    return args + ["-frames:v", "4", "-an", "-f", "null", "-"]


def summarize(text, source):
    formats = re.findall(r"Format (\w+) chosen by get_format\(\)\.", text)
    terms = re.compile(
        r"Impossible to convert|Error reinitializing|Cannot load|Cannot init|"
        r"Failed|failed|unsupported|not supported|No capable|out of memory|"
        r"CUDA_ERROR|Could not open|Conversion failed", re.I,
    )
    lines = []
    for line in text.splitlines():
        if terms.search(line) and "formats:" not in line:
            line = line.replace(str(source), "<recording>").replace(source.name, "<recording>")
            if line not in lines:
                lines.append(line[:800])
    return {"decoderFormats": formats[-6:], "messages": lines[:8]}


def run_case(binary, source, kind):
    try:
        result = subprocess.run(command(binary, source, kind), stdin=subprocess.DEVNULL,
                                stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                timeout=25, check=False)
        return {"test": kind, "exitCode": result.returncode,
                **summarize(result.stderr.decode(errors="replace"), source)}
    except subprocess.TimeoutExpired as error:
        return {"test": kind, "exitCode": None, "timedOut": True,
                **summarize((error.stderr or b"").decode(errors="replace"), source)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--log", type=Path)
    parser.add_argument("--video", type=Path)
    parser.add_argument("--ffmpeg", default="ffmpeg")
    args = parser.parse_args()
    binary = shutil.which(args.ffmpeg)
    if not binary:
        parser.error("FFmpeg was not found.")
    try:
        source = args.video or source_from_log(args.log or (
            Path.home() / "Downloads/TripViewer-0.14.2-bef08f0/TripViewer-0.14.2.log"))
        if not source.is_file():
            raise ValueError("The recording is unavailable.")
        results = []
        for kind in ["cuda_decode_only", "cuda_with_input_trim", "cuda_without_input_trim"]:
            results.append(run_case(binary, source, kind))
        if results[1]["exitCode"] != 0 and results[2]["exitCode"] != 0:
            results.append(run_case(binary, source, "software_decode_cuda_scale"))
        print(json.dumps({"operation": "read_only_four_frame_cuda_checks",
                          "mediaModified": False, "results": results}, indent=2))
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
