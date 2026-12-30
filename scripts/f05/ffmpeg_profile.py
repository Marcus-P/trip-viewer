#!/usr/bin/env python3
"""Benchmark-only wrapper for the actual Trip Viewer FFmpeg invocations."""
import json
import os
import sys

from vaapi_decode import decode_cpu_scale
from vaapi_scale import decode_gpu_scale


def profile_args(args, profile, qp, disable_keyframes=False):
    is_hardware = "hevc_vaapi" in args
    is_software = "libx265" in args
    if not is_hardware and not is_software:
        return args, None
    if (profile in ("B", "C", "D")) != is_hardware:
        raise ValueError("the worker chose a different encoder")
    args = list(args)
    if disable_keyframes and "-skip_frame" in args:
        at = args.index("-skip_frame")
        if args[at + 1] == "nokey":
            del args[at:at + 2]
    if is_hardware:
        for i, flag in enumerate(args[:-1]):
            if flag == "-qp":
                args[i + 1] = str(qp)
        if profile == "C":
            args = decode_cpu_scale(args)
        elif profile == "D":
            args = decode_gpu_scale(args)
    if profile == "REF":
        for i, flag in enumerate(args[:-1]):
            if flag == "-x265-params":
                args[i + 1] += ":lossless=1"
    return args, {
        "profile": profile,
        "encoder": "hevc_vaapi" if is_hardware else "libx265",
        "qp": qp if is_hardware else None,
        "decode": "vaapi" if profile in ("C", "D") else "software",
        "scale": "scale_vaapi" if profile == "D" else "scale",
        "shared_outputs": sum(arg.startswith("[out") for arg in args),
        "keyframe_only_requested": "-skip_frame" in args and "nokey" in args,
    }


def main():
    args, event = profile_args(sys.argv[1:], os.environ["TV_F05_PROFILE"],
                               int(os.environ.get("TV_F05_QP", "26")),
                               os.environ.get("TV_F05_DISABLE_KEYFRAMES") == "1")
    if event:
        with open(os.environ["TV_F05_ATTEMPTS"], "a") as out:
            out.write(json.dumps(event) + "\n")
    ffmpeg = os.environ["TV_F05_REAL_FFMPEG"]
    # Preserve the PID so the worker can cancel the FFmpeg process itself.
    os.execv(ffmpeg, [ffmpeg, *args])


if __name__ == "__main__":
    main()
