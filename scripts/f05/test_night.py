import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import night
from night_telemetry import gpu_stream


class OvernightTests(unittest.TestCase):
    def test_receipt_requires_same_inputs_profile_and_unchanged_output(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            output = directory / "8x-F.mp4"
            output.write_bytes(b"output")
            jobs = [{"tier": "8x", "channel": "F", "sources": ["source"], "curve": []}]
            night.b.dump(directory / "private-job.json", jobs)
            night.b.dump(directory / "result.json", {
                "status": "ok", "requested_profile": "B", "qp": 26, "worker_mode": "encode",
                "output_stamps": [night.b.file_stamp(output)],
            })
            self.assertIsNotNone(night.receipt(directory, jobs, "B", 26, "encode"))
            self.assertIsNone(night.receipt(directory, jobs, "C", 26, "encode"))
            self.assertIsNone(night.receipt(directory, jobs, "B", 20, "encode"))
            self.assertIsNone(night.receipt(directory, jobs, "B", 26, "shared"))
            self.assertIsNone(night.receipt(directory, [{**jobs[0], "sources": ["other"]}], "B", 26, "encode"))
            output.write_bytes(b"replaced output")
            self.assertIsNone(night.receipt(directory, jobs, "B", 26, "encode"))

    def test_alignment_normalizes_aspect_ratio_but_rejects_timestamp_changes(self):
        with tempfile.TemporaryDirectory() as root:
            a, b = [Path(root) / name for name in ("a.mp4", "b.mp4")]
            for path in (a, b):
                path.write_bytes(b"x")
            def metadata(ratio, pts):
                return {"format": {"duration": "1"}, "streams": [
                    {"codec_type": "video", "sample_aspect_ratio": ratio}],
                    "frames": [{"media_type": "video", "best_effort_timestamp_time": pts}]}
            stock, candidate = metadata("1:1", "0"), metadata("2:2", "0")
            def probe(path, _):
                return stock if path == a else candidate
            with patch.object(night.b, "media_info", side_effect=probe):
                self.assertTrue(night.b.compare(b, a, a, None, None, False, False)["aligned"])
                candidate["frames"][0]["best_effort_timestamp_time"] = "0.05"
                result = night.b.compare(b, a, a, None, None, False, False)
                self.assertEqual(result["alignment_differences"], ["presentation_timestamps"])

    def test_audit_and_gpu_stream_export_only_known_fields(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            old = directory / "0123456789abcdef"
            old.mkdir()
            night.b.dump(old / "report.json", {
                "candidate": night.CANDIDATE, "base": night.BASE,
                "comparisons": [{"profile": "A", "series": "quality", "processing_wall_s": 1,
                                 "private": "/home/person/example"}],
            })
            self.assertNotIn("/home/person", json.dumps(night.audit(directory)))
            gpu = directory / "gpu.jsonl"
            gpu_stream(gpu, io.StringIO('[\n{"frequency":{"actual":850},"engines":{"Video/0":{"busy":12}},'
                                        '"clients":{"1234":"/home/person"}},\n'
                                        '{"engines":{"Render/3D":{"busy":40}}}\n]\n'))
            rows = [json.loads(line) for line in gpu.read_text().splitlines()]
            self.assertEqual(rows[0]["engine_busy_percent"], {"Video/0": 12})
            self.assertEqual(rows[1]["engine_busy_percent"], {"Render/3D": 40})
            self.assertNotIn("/home/person", gpu.read_text())

    def test_quality_and_size_are_independent_gates(self):
        self.assertTrue(night.matches({"ssim_delta": 0.003, "size_delta_pct": 45}, "quality"))
        self.assertFalse(night.matches({"ssim_delta": 0.003, "size_delta_pct": 45}, "size"))
        self.assertFalse(night.matches({"vmaf_delta": 2, "ssim_delta": 0.001}, "quality"))


if __name__ == "__main__":
    unittest.main()
