import importlib.util
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("cuda_diagnostic", Path(__file__).with_name("diagnose-cuda-processing.py"))
diagnostic = importlib.util.module_from_spec(spec)
spec.loader.exec_module(diagnostic)


class CudaDiagnosticTests(unittest.TestCase):
    def test_all_commands_limit_frames_and_have_only_a_null_output(self):
        for kind in ["cuda_decode_only", "cuda_with_input_trim", "cuda_without_input_trim", "software_decode_cuda_scale"]:
            args = diagnostic.command("ffmpeg", Path("/private/recording.mp4"), kind)
            self.assertEqual(args[-4:], ["-an", "-f", "null", "-"])
            self.assertEqual(args[args.index("-frames:v") + 1], "4")
            self.assertEqual(args.count("-i"), 1)
            if kind == "cuda_with_input_trim":
                self.assertLess(args.index("-t"), args.index("-i"))
            else:
                self.assertNotIn("-t", args)
            if kind == "software_decode_cuda_scale":
                self.assertNotIn("-hwaccel", args)
                self.assertIn("hwupload_cuda", args[args.index("-filter_complex") + 1])

    def test_log_resolution_and_summary_do_not_publish_recording_paths(self):
        with tempfile.TemporaryDirectory() as folder:
            video = Path(folder) / "private recording.mp4"
            video.write_bytes(b"not read by this diagnostic parser")
            log = Path(folder) / "run.log"
            log.write_text(f"Input file #0 ({video}): | Conversion failed!\n")
            self.assertEqual(diagnostic.source_from_log(log), video)
            noise = "Loaded cuvid decoder symbol\n" * 20
            result = diagnostic.summarize(f"{noise}[h264] Format cuda chosen by get_format().\nFailed on {video}", video)
            self.assertEqual(result["decoderFormats"], ["cuda"])
            self.assertNotIn(str(video), str(result))
            self.assertIn("<recording>", str(result))


if __name__ == "__main__":
    unittest.main()
