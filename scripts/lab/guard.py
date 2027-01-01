"""Unprivileged Linux supervisor for one playback-only session."""

import ctypes
import fcntl
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

CONTROLS = ("apparmor_restrict_unprivileged_userns", "unprivileged_userns_clone")
STOP = (signal.SIGINT, signal.SIGHUP, signal.SIGTERM)


def security_state():
    files = [Path("/proc/sys/kernel") / k for k in CONTROLS]
    files += [
        Path("/proc/sys/user/max_user_namespaces"),
        Path("/proc/self/attr/current"),
        Path("/sys/module/apparmor/parameters/enabled"),
    ]
    return [p.read_bytes() if p.exists() else None for p in files]


def children():
    for path in Path("/proc").glob("[0-9]*/stat"):
        try:
            fields = path.read_bytes().rsplit(b")", 1)[1].split()
            if int(fields[1]) == os.getpid():
                yield int(path.parent.name), fields[0].decode()
        except (OSError, IndexError, ValueError):
            continue


def enable_subreaper():
    if ctypes.CDLL(None).prctl(36, 1, 0, 0, 0):  # PR_SET_CHILD_SUBREAPER
        raise RuntimeError("Cannot supervise child processes")


def reap(timeout=None):
    # Direct children cannot be assigned a new PID until we reap them.
    start = time.monotonic()
    term_sent = set()
    while True:
        try:
            if os.waitpid(-1, os.WNOHANG)[0]:
                continue
        except ChildProcessError:
            return
        elapsed = time.monotonic() - start
        pending = list(children())
        if timeout is not None and elapsed >= timeout:
            raise TimeoutError(f"Test children still present (PID, proc state): {pending}")
        for pid, state in pending:
            if state in ("Z", "X") or (elapsed < 2 and pid in term_sent):
                continue
            try:
                os.kill(pid, signal.SIGTERM if elapsed < 2 else signal.SIGKILL)
                term_sent.add(pid)
            except (ProcessLookupError, PermissionError):
                pass
        time.sleep(0.05)


def supervise(args, cache, parent):
    enable_subreaper()
    stop = []
    for sig in STOP:
        signal.signal(sig, lambda signum, frame: stop.append(signum))
    with tempfile.TemporaryDirectory(prefix="f12-", dir=cache) as tmp:
        try:
            worker = subprocess.Popen(args, env=dict(os.environ, F12_SESSION=tmp))
            while worker.poll() is None:
                if stop or os.getppid() != parent:
                    return 128 + (stop[0] if stop else signal.SIGHUP)
                time.sleep(0.15)
            return worker.returncode if worker.returncode >= 0 else 128 - worker.returncode
        finally:
            reap()


def controller(args, cache):
    # Keep the cleanup process independent of the controlling terminal process.
    before = security_state()
    pid = os.getpid()
    lock = os.open(cache, os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise SystemExit("Another F12 controller is using this cache.")
        for sig in STOP:
            signal.signal(sig, signal.SIG_IGN)
        child = os.fork()
        if child == 0:
            try:
                result = supervise(args, cache, pid)
            except BaseException:
                import traceback

                traceback.print_exc()
                result = 1
            if security_state() != before:
                print(
                    "Security state changed externally. Stop and inspect the controls in README.md.",
                    file=sys.stderr,
                )
                result = 78
            else:
                print("F12: monitored kernel settings and process label unchanged.", flush=True)
            os._exit(result)

        def forward(sig, frame):
            try:
                os.kill(child, sig)
            except ProcessLookupError:
                pass

        for sig in STOP:
            signal.signal(sig, forward)
        result = os.waitstatus_to_exitcode(os.waitpid(child, 0)[1])
        if result < 0:
            raise RuntimeError(
                "Supervisor interrupted. Inspect user processes and lab-cache/f12-* before retrying."
            )
        return result
    finally:
        os.close(lock)


def check_workspace(root, archive):
    if not os.getuid() or os.getuid() != os.geteuid():
        raise ValueError("Never use sudo for this test")
    if root.is_relative_to(archive) or archive.is_relative_to(root):
        raise ValueError("Use separate lab and archive directories")
    for folder in (root, root / "lab-cache", root / "playback-results"):
        if folder.is_symlink():
            raise ValueError("Refusing linked work directory")
        folder.mkdir(mode=0o700, exist_ok=True)
        s = folder.stat()
        if s.st_uid != os.getuid() or s.st_mode & 0o022:
            raise ValueError("Test workspace must be owned and writable only by you")
        if folder != root and any(p.is_symlink() for p in folder.iterdir()):
            raise ValueError("Unexpected symlink in lab workspace")
    if not (archive / ".tripviewer/tripviewer.db").is_file():
        raise ValueError("Missing archive database")


if __name__ == "__main__":
    os.umask(0o077)
    root = Path.cwd()
    archive = Path(sys.argv[1]).resolve(strict=True)
    check_workspace(root, archive)
    command = [
        sys.executable,
        "-E",
        "-s",
        "-u",
        "-B",
        str(Path(__file__).with_name("run.py")),
        "playback",
        "--archive",
        str(archive),
        "--output",
        str(root / "playback-results"),
    ]
    sys.exit(controller(command, root / "lab-cache"))
