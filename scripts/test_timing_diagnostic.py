import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("timing", Path(__file__).with_name("diagnose-timelapse-timing.py"))
timing = importlib.util.module_from_spec(spec)
spec.loader.exec_module(timing)


class TimingDiagnosticTests(unittest.TestCase):
    def test_summary_excludes_sources_and_validates_curve(self):
        receipt = {"sources": [{"path": "private-original.mp4"}], "timing_origin": "archive_database",
                   "curve": [{"concatStart": 0, "concatEnd": 60, "rate": 60}]}
        summary = timing.timing_summary(receipt)
        self.assertEqual(summary["expected_duration_s"], 1)
        self.assertEqual(summary["source_seconds_by_rate"], {"60": 60.0})
        self.assertNotIn("sources", summary)
        receipt["curve"][0]["rate"] = 0
        self.assertIn("error", timing.timing_summary(receipt))

    def test_inventory_is_bounded_and_does_not_change_media(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            trip_id = "00000000-0000-0000-0000-000000000001"
            video = root / f"{trip_id}_60x_F.mp4"
            video.write_bytes(b"existing video")
            result = type("Probe", (), {"stdout": json.dumps({"format": {"duration": "1.1"}, "streams": []})})()
            receipt = video.with_suffix(".mp4.tripviewer.json")
            receipt.write_text(json.dumps({"curve": [{"concatStart": 0, "concatEnd": 60, "rate": 60}],
                                          "sources": [{"path": "private-original.mp4"}]}))
            receipt_before = receipt.read_bytes()
            with patch.object(timing.subprocess, "run", return_value=result) as probe:
                report = timing.inspect(root, trip_id, "/usr/bin/ffprobe")
            self.assertEqual(len(report["outputs"]), 9)
            self.assertEqual(video.read_bytes(), b"existing video")
            self.assertEqual(len(list(root.iterdir())), 2)
            self.assertEqual(receipt.read_bytes(), receipt_before)
            self.assertEqual(report["outputs"][6]["timing"]["expected_duration_s"], 1)
            self.assertNotIn("private-original", json.dumps(report))
            self.assertEqual(probe.call_args.kwargs["timeout"], 10)
            self.assertNotIn(str(root), json.dumps(report))
            self.assertNotIn("-i", probe.call_args.args[0])


if __name__ == "__main__":
    unittest.main()
