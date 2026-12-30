"""Experimental VA-API decode with explicit download for CPU scaling."""


def hardware_frames(args):
    input_at = args.index("-i")
    return [*args[:input_at], "-hwaccel", "vaapi", "-hwaccel_device", "tv",
            "-hwaccel_output_format", "vaapi", *args[input_at:]]


def decode_cpu_scale(args):
    args = hardware_frames(args)
    index = args.index("-filter_complex") + 1
    original = "[0:v]format=yuv420p,scale="
    if not args[index].startswith(original):
        raise ValueError("unrecognized upstream CPU scale graph")
    args[index] = args[index].replace(
        original, "[0:v]hwdownload,format=nv12,format=yuv420p,scale=", 1
    )
    return args
