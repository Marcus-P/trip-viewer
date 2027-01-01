import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

from core import PINS, Watch, position, reports
from linux import command, package, prepare, snapshot, sources
from run import checkpoint, same, measure
from argparse import Namespace


class TestLab(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def test_isolated_copy(self):
        a = self.root / "library"
        meta = a / ".tripviewer"
        meta.mkdir(parents=True)
        for name in ["2026_0101_100000_0001F.MP4", "2026_0101_100000_0002I.MP4"]:
            (a / name).touch()
        db = sqlite3.connect(meta / "tripviewer.db")
        db.executescript("""
        pragma user_version=13;
        create table segments(trip_id,master_path,duration_s,start_time_ms,is_tombstone);
        insert into segments values('t','2026_0101_100000_0001F.MP4',10,0,0);
        create table timelapse_jobs(trip_id,tier,channel,output_path,speed_curve_json,status);
        """)
        db.close()
        before = (meta / "tripviewer.db").read_bytes()
        dest = self.root / "seed"
        snapshot(a, dest)
        self.assertEqual(len(sources(a, dest, 1, "FI", ["original"])), 2)
        with self.assertRaises(ValueError):
            sources(a, dest, 1, "FI", ["8x"])
        (a / "2026_0101_100000_0003I.MP4").touch()
        with self.assertRaises(ValueError):
            sources(a, dest, 1, "FI", ["original"])
        (dest / "tripviewer.db").write_bytes(b"changed")
        self.assertEqual(before, (meta / "tripviewer.db").read_bytes())

    def test_resume_and_reject_different_media(self):
        state = checkpoint(self.root, {}, ["private"])
        state["intel"] = {"status": "passed"}
        reports(self.root, state)
        self.assertEqual(checkpoint(self.root, {}, ["private"]), state)
        with self.assertRaises(ValueError):
            checkpoint(self.root, {}, ["new"])
        self.assertEqual(len(list(self.root.glob("*.md"))), 4)
        for path in self.root.glob("*"):
            self.assertNotIn("private", path.read_text())

    def test_alerts(self):
        watch = Watch()
        for i in range(13):
            v = dict(source=0, channel="F", time=2, trip=2, paused=False, seeking=False, ended=False)
            watch.observe(dict(videos=[v], s=i / 4))
        self.assertEqual([x["kind"] for x in watch.alerts], ["clock-stop"])
        watch.observe(dict(videos=[dict(v, time=0)], s=3.25))
        self.assertEqual(watch.alerts[-1]["kind"], "rewind")
        for i in range(20):
            watch.observe(dict(videos=[dict(v, paused=True)], s=4 + i / 4))
        self.assertEqual(len(watch.alerts), 2)
        self.assertFalse(same(dict(videos=[v, v]), ["F"]))

    def test_curve_with_gaps(self):
        curve = [dict(concatStart=0, concatEnd=8, rate=8), dict(concatStart=12, concatEnd=18, rate=1)]
        self.assertEqual(position(curve, 1.5), 12.5)

    def test_simulated_driver(self):
        class Fake:
            driver = Namespace(pid=1)
            t = 0

            def find(self, x):
                return True

            def click(self, x):
                pass

            def run(self, code, *args):
                if "document.evaluate" in code:
                    return 1
                self.t += 0.25
                return dict(
                    hidden=False,
                    events=[],
                    videos=[
                        dict(
                            source=0,
                            time=min(self.t, 1.5),
                            paused=False,
                            ended=False,
                            seeking=False,
                            ready=4,
                            frames=1,
                        )
                    ],
                )

            def details(self):
                return "local only"

        opt = Namespace(channels=["F"], segments=4)
        readings = dict(cpu_ticks=[1, 0], rss=1, process_s=0)
        with patch("run.resources", return_value=readings), patch("run.time.sleep"), patch(
            "run.time.monotonic", side_effect=[i / 4 for i in range(100)]
        ):
            row = measure(
                Fake(),
                "v0.10.0",
                "original",
                15,
                opt,
                {"private.mp4": ("0-F", "F", 0, None)},
                self.root,
                "sample",
            )
        self.assertTrue(row["details"])
        self.assertIn("frame-stop", [e["kind"] for e in row["alerts"]])
        reports(self.root, dict(runs={"sample": row}))
        self.assertNotIn("private.mp4", (self.root / "sample.json").read_text())
        self.assertNotIn("local only", (self.root / "report.json").read_text())

    def test_bad_bundle(self):
        for tag, row in PINS.items():
            self.assertIn("/" + tag + "/", row["flatpak"]["url"])
            self.assertEqual(len(row["commit"]), 40)
            (self.root / (tag + ".flatpak")).write_bytes(b"wrong")
            with self.assertRaises(ValueError):
                package(tag, self.root)

    def test_flatpak_mounts(self):
        seed = self.root / "seed"
        seed.mkdir()
        root = self.root / "sandbox"
        root.mkdir()
        archive = self.root / "example archive"
        archive.mkdir()
        with patch("flatpak_lab.check_tool"), patch("flatpak_lab.install", return_value=root):
            script = prepare(Path("example.flatpak"), root, archive, seed)
        command("bash", "-n", script)
        body = script.read_text()
        self.assertIn("--nofilesystem=host:reset", body)
        self.assertIn("example archive:ro", body)
        self.assertIn("--bind-mount=", body)
        self.assertIn("exit 78", body)
        self.assertNotIn("bwrap", body)
        self.assertNotIn("--with-appdir", body)
        self.assertNotIn("sudo", body)


if __name__ == "__main__":
    unittest.main()
