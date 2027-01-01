import os
from pathlib import Path
import signal
import subprocess as sp
import sys
import tempfile
import time
import unittest

from guard import check_workspace, security_state

DRIVER = """import sys,guard,pathlib
sys.exit(guard.controller(sys.argv[2:],pathlib.Path(sys.argv[1])))"""
CHILD = """import os,subprocess,sys,time
from pathlib import Path
child=subprocess.Popen([sys.executable,"-c",
    "import time,signal;signal.signal(signal.SIGTERM,signal.SIG_IGN);time.sleep(30)"],
    start_new_session=True)
Path("ready").write_text(str(child.pid))
time.sleep(30)
"""


class Lifetime(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.initial = security_state()

    def launch(self, *args):
        return sp.Popen(
            [sys.executable, "-B", "-c", DRIVER, str(self.root), *args],
            cwd=self.root,
            env=dict(os.environ, PYTHONPATH=str(Path(__file__).resolve().parent)),
            stderr=sp.DEVNULL,
        )

    def tearDown(self):
        self.assertEqual(self.initial, security_state())
        self.assertFalse(list(self.root.glob("f12-*")))

    def test_repeat_and_failure(self):
        for status in (0, 0, 9):
            self.assertEqual(self.launch("/bin/sh", "-c", f"exit {status}").wait(6), status)
        self.assertNotEqual(self.launch("/missing-f12").wait(6), 0)

    def test_reject_links(self):
        root = self.root / "work"
        root.mkdir()
        (root / "lab-cache").symlink_to(self.root)
        with self.assertRaises(ValueError):
            check_workspace(root, self.root / "archive")

    def exercise(self, sig):
        p = self.launch(sys.executable, "-c", CHILD)
        marker = self.root / "ready"
        for _ in range(100):
            if marker.exists() and marker.stat().st_size:
                break
            time.sleep(0.025)
        pid = int(marker.read_text())
        self.assertNotEqual(self.launch("/bin/true").wait(3), 0)
        p.send_signal(sig)
        self.assertNotEqual(p.wait(6), 0)
        for _ in range(120):
            if not Path(f"/proc/{pid}").exists() and not list(self.root.glob("f12-*")):
                break
            time.sleep(0.05)
        self.assertFalse(Path(f"/proc/{pid}").exists())
        self.assertEqual(self.launch("/bin/true").wait(5), 0)

    def test_ctrl_c(self):
        self.exercise(signal.SIGINT)

    def test_terminate(self):
        self.exercise(signal.SIGTERM)

    def test_hangup(self):
        self.exercise(signal.SIGHUP)

    def test_kill_controller(self):
        self.exercise(signal.SIGKILL)

    def test_denied_archive_gate(self):
        from flatpak_lab import CHECK, identity

        a = self.root / "real library"
        a.mkdir()
        original = a / ".tripviewer"
        original.mkdir()
        file = original / "tripviewer.db"
        file.write_bytes(b"untouched")
        proc = sp.run(
            [
                "/bin/sh",
                "-c",
                CHECK,
                "lab",
                str(a),
                identity(a),
                identity(original),
                identity(self.root),
                "missing",
                str(a),
            ],
            stderr=sp.PIPE,
        )
        self.assertEqual(proc.returncode, 78)
        self.assertEqual(file.read_bytes(), b"untouched")

    def test_settings_change_reported(self):
        from unittest.mock import patch
        import guard

        # The child inherits the mock after fork. No real kernel change.
        with patch.object(guard, "security_state", side_effect=[[b"original"], [b"changed"]]):
            self.assertEqual(guard.controller(["/bin/true"], self.root), 78)

    def test_isolated_deploy_command(self):
        from unittest.mock import patch
        from flatpak_lab import install, RUNTIME

        app = "io.example.Test"
        fake = self.root / "installed/app" / app / "x86_64/master/active"
        (fake / "files/bin").mkdir(parents=True)
        (fake / "files/bin/tripviewer").touch()
        (fake / "metadata").write_text("runtime=" + RUNTIME + "\n")
        with patch("flatpak_lab.subprocess.run") as run:
            self.assertEqual(install(self.root / "sample.flatpak", self.root, app), fake)
        self.assertIn("--user", run.call_args.args[0])
        self.assertIn("--no-deps", run.call_args.args[0])
        self.assertEqual(run.call_args.kwargs["env"]["FLATPAK_USER_DIR"], str(self.root / "installed"))

    def test_untrusted_tool(self):
        from flatpak_lab import check_tool

        bad = self.root / "flatpak"
        bad.touch(mode=0o700)
        with self.assertRaises(RuntimeError):
            check_tool(bad)

    def test_browser_close_reaps_zombie_and_detached_child(self):
        code = """
import os, subprocess, sys
from types import SimpleNamespace
from guard import enable_subreaper
from session import close_browser
enable_subreaper()
zombie = os.fork()
if not zombie:
    os._exit(0)
os.waitid(os.P_PID, zombie, os.WEXITED | os.WNOWAIT)
driver = subprocess.Popen([sys.executable, "-c",
    'import subprocess,time; subprocess.Popen(["sleep","30"], start_new_session=True); print("ready",flush=True); time.sleep(30)'],
    stdout=subprocess.PIPE)
assert driver.stdout.readline().strip() == b"ready"
close_browser(SimpleNamespace(driver=driver))
assert not os.path.exists(f"/proc/{zombie}")
try:
    os.waitpid(-1, os.WNOHANG)
except ChildProcessError:
    pass
else:
    raise AssertionError("Process still owned by browser worker")
"""
        sp.run([sys.executable, "-B", "-c", code], check=True, timeout=10)
