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

    def test_report_for_failed_cleanup_and_pending_measurement(self):
        rows = {
            "pending": dict(
                tag="v0.7.0", mode="8x", commit="sample", measurement="incomplete", cleanup="pending"
            ),
            "cleanup": dict(
                tag="v0.9.1",
                mode="8x",
                commit="sample",
                measurement="incomplete",
                cleanup="failed",
                trace="partial.json",
                process_diagnostic="PID 10 D",
            ),
        }
        reports(self.root, {"runs": rows})
        self.assertEqual(json.loads((self.root / "report.json").read_text())["runs"], rows)
        self.assertIn("incomplete,failed", (self.root / "comparison.csv").read_text())

    def test_window_geometry(self):
        from session import IncompleteMeasurement, window_conditions
        from unittest.mock import Mock

        player = Mock()
        value = dict(
            visible=True,
            fullscreen=False,
            available_width=1920,
            available_height=1040,
            width=1920,
            height=1040,
            scale=1,
            screen_width=1920,
            screen_height=1080,
            viewport_width=1920,
            viewport_height=1000,
        )
        player.run.side_effect = [dict(value), dict(value, scale=2), dict(value, width=800)]
        with patch("session.sys.stdin") as terminal:
            terminal.isatty.return_value = True
            terminal.readline.return_value = "\n"
            expected = window_conditions(player, None)
            self.assertEqual(expected["width"], 1920)
            with self.assertRaises(IncompleteMeasurement):
                window_conditions(player, expected)
            with self.assertRaises(IncompleteMeasurement):
                window_conditions(player, None)

    def test_playback_saves_measurement_before_cleanup_raises(self):
        from contextlib import ExitStack
        from session import CleanupError
        from run import playback

        archive = self.root / "archive"
        folder = self.root / "results"
        work = self.root / "lab-cache"
        for path in (archive, folder, work):
            path.mkdir()
        opts = Namespace(
            archive=archive,
            segments=4,
            channels=["F"],
            modes=["original"],
            mapping=None,
            seconds=12,
            versions=["v0.7.0"],
            action="pilot",
        )

        class FailingPlayer:
            def __init__(self, _):
                pass

            def __enter__(self):
                return self

            def __exit__(self, *_):
                state = json.loads((folder / "report.json").read_text())
                self_saved = state["runs"]["pilot-v0.7.0-original"]
                assert self_saved["measurement"] == "passed"
                assert self_saved["cleanup"] == "pending"
                raise CleanupError("PID 42 D")

        def measure(*args):
            args[-1].append({"s": 0.1})
            return dict(samples=12, hidden_samples=0, incomplete_samples=0)

        funcs = dict(
            preflight=lambda _: "runtime",
            snapshot=lambda *_: None,
            sources=lambda *_: {},
            command=lambda *_: "ffmpeg version test",
            package=lambda *_: "bundle",
            prepare=lambda *_: "launcher",
            window_conditions=lambda *_: {"width": 1920},
            Player=FailingPlayer,
            measure=measure,
        )
        with ExitStack() as stack:
            for name, replacement in funcs.items():
                stack.enter_context(patch("run." + name, replacement))
            stack.enter_context(patch("run.play.wait_until_quiet"))
            stack.enter_context(patch("run.play.CpuUse", **{"return_value.now.return_value": 0}))
            stack.enter_context(patch("run.time.sleep"))
            with self.assertRaises(CleanupError):
                playback(opts, work, folder)
        row = json.loads((folder / "report.json").read_text())["runs"]["pilot-v0.7.0-original"]
        self.assertEqual((row["measurement"], row["cleanup"]), ("passed", "failed"))
        self.assertEqual(json.loads((folder / row["trace"]).read_text()), [{"s": 0.1}])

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
