"""Focused protection and reporting tests. Never opens a real archive."""
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location(
    "driver", Path(__file__).with_name("measure-metadata-reconnect.py")
)
driver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(driver)


class ReconnectTests(unittest.TestCase):
    mount = {
        "uuid": "private-volume-id", "target": "/private/name",
        "fstype": "ntfs3", "options": "rw,relatime,uid=1000,gid=1000",
        "maj:min": "8:1",
    }

    def test_mount_identity_and_report_flags(self):
        driver.verify_mount(self.mount, {**self.mount, "maj:min": "8:17"})
        for difference in ({"uuid": "different"}, {"target": "/other"},
                           {"fstype": "fuseblk"}, {"options": "ro,relatime"}):
            with self.assertRaises(RuntimeError):
                driver.verify_mount(self.mount, {**self.mount, **difference})
        self.assertEqual(driver.public_mount(self.mount),
                         {"filesystem": "ntfs3", "mount_flags": ["relatime", "rw"]})

    def test_physical_confirmation_rejects_unchanged_known_disk(self):
        with patch.object(driver.subprocess, "run"), patch.object(driver, "print", create=True),              patch.object(driver.bench, "archive_arg", return_value=Path("/fixture")),              patch.object(driver, "inspect_mount", return_value=self.mount):
            with patch.object(driver, "disk_sequence", side_effect=[4, 4]):
                with self.assertRaisesRegex(RuntimeError, "Disk-Instanz"):
                    driver.confirm_reconnection(Path("/fixture"), self.mount, 1, io.StringIO("\n"))
            with patch.object(driver, "disk_sequence", side_effect=[4, 6]):
                evidence, _ = driver.confirm_reconnection(
                    Path("/fixture"), self.mount, 2, io.StringIO("\n"))
                self.assertEqual(evidence, {"number": 2, "uuid_matched": True,
                                            "kernel_disk_instance_changed": True})
            with patch.object(driver, "disk_sequence", return_value=None):
                evidence, _ = driver.confirm_reconnection(
                    Path("/fixture"), self.mount, 2, io.StringIO("\n"))
                self.assertIsNone(evidence["kernel_disk_instance_changed"])

    def test_report_contains_no_paths_ids_or_digests(self):
        base = dict(duration_ms=3, metadata_reads=2, cache_hits=0, cache_misses=0,
                    cache_bytes=0, trips=1, segments=2, errors=0,
                    metadata_digest="private-media-fingerprint", result_digest="private-scan-fingerprint")
        rows = []
        driver.record_scan(rows, dict(base, scan="old_first"), base["result_digest"])
        driver.record_scan(rows, dict(base, scan="new_first", cache_hits=2, metadata_reads=0,
                                      cache_bytes=4096, duration_ms=1), base["result_digest"])
        self.assertIsNone(rows[0]["cache_misses"])
        self.assertEqual(rows[1]["cache_bypassed_probes"], 0)
        with tempfile.TemporaryDirectory() as output:
            report = dict(scans=rows, source_mount=driver.public_mount(self.mount),
                          status="completed", all_scan_results_equal=True)
            folder = Path(output)
            driver.write_reports(folder, report)
            self.assertEqual({p.name for p in folder.iterdir()}, {"report.json", "scans.csv", "summary.md"})
            for file in folder.iterdir():
                data = file.read_text()
                self.assertNotIn("private-", data)
                self.assertNotIn("/private/", data)
            self.assertEqual(len(json.loads((folder / "report.json").read_text())["scans"]), 2)
            self.assertIn("3.00×", (folder / "summary.md").read_text())


if __name__ == "__main__":
    unittest.main()
