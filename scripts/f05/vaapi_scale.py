"""Experimental VA-API scale, retaining hardware surfaces through encoding."""
from vaapi_decode import hardware_frames


def decode_gpu_scale(args):
    args = hardware_frames(args)
    index = args.index("-filter_complex") + 1
    original = "[0:v]format=yuv420p,scale=1920:-2"
    graph = args[index]
    if not graph.startswith(original) or ",format=nv12,hwupload[out" not in graph:
        raise ValueError("unrecognized upstream VA-API upload graph")
    args[index] = graph.replace(
        original, "[0:v]scale_vaapi=w=1920:h=-2:format=nv12", 1
    ).replace(",format=nv12,hwupload[out", "[out")
    return args
