"""Linux package and Cargo adapters. No archive writes or global installs."""

import contextlib
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import sqlite3
import subprocess as sp
import sys
import tempfile
import time

from core import HERE, MAIN, PINS

sys.path.insert(0, str(HERE.parent))
spec = importlib.util.spec_from_file_location("playback", HERE.parent / "playback-test.py")
play = importlib.util.module_from_spec(spec)
spec.loader.exec_module(play)
import real_app


def command(*args, **kw):
    return sp.check_output(args, timeout=kw.pop("timeout", 120), text=True, **kw).strip()


def probe(path):
    fields = "codec_name,profile,width,height,avg_frame_rate,duration,nb_frames,pix_fmt"
    return json.loads(
        command(
            "ffprobe",
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=" + fields,
            "-of",
            "json",
            path,
        )
    )["streams"][0]


def verify(path):
    info = probe(path)
    command("ffmpeg", "-v", "error", "-xerror", "-i", path, "-map", "0:v:0", "-f", "null", "-")
    return info, (
        info["codec_name"] == "hevc"
        and (info["width"], info["height"]) == (1920, 1080)
        and 50 <= int(info["nb_frames"]) <= 70
        and 1.8 <= float(info["duration"]) <= 2.3
    )


def vendor(node):
    return Path(f"/sys/class/drm/renderD{node}/device/vendor").read_text().strip()


def intel(work):
    if not any(
        vendor(p.name[7:]) == "0x8086" and os.access(p, os.R_OK | os.W_OK)
        for p in Path("/dev/dri").glob("renderD*")
    ):
        return {"status": "no accessible Intel render node"}
    if not shutil.which("cargo"):
        raise ValueError("Intel test requires Rust and the Tauri Linux build prerequisites")
    if "hevc_vaapi" not in command("ffmpeg", "-hide_banner", "-encoders"):
        return {"status": "no hevc_vaapi"}
    # Same disposable worker test pattern as scripts/f05/benchmark.py at 5d67322.
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root = Path(tmp)
        command("git", "-C", HERE.parents[1], "archive", MAIN, "-o", root / "src.tar")
        command("tar", "xf", root / "src.tar", "-C", root)
        worker = root / "src-tauri/src/timelapse/worker.rs"
        with worker.open("a") as source:
            source.write('\n#[cfg(test)] mod lab { include!("intel.rs"); }\n')
        shutil.copyfile(HERE / "intel.rs", worker.with_name("intel.rs"))
        clip = root / "input.mp4"
        command(
            "ffmpeg",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=1280x720:rate=30:duration=16",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            clip,
        )
        env = dict(
            os.environ,
            CARGO_TARGET_DIR=str(work / "target"),
            CARGO_INCREMENTAL="0",
            CARGO_PROFILE_TEST_DEBUG="0",
            LAB_CLIP=str(clip),
            LAB_FFMPEG=shutil.which("ffmpeg"),
        )
        log = command(
            "cargo",
            "test",
            "--locked",
            "--lib",
            "-j",
            "2",
            "lab_intel_encode",
            "--",
            "--nocapture",
            cwd=root / "src-tauri",
            env=env,
            timeout=3600,
        )
        data = dict(re.findall(r"LAB_(PICK|NODE|USED) (\w+)", log))
        data["status"] = "not verified"
        if "USED" in data:
            info, valid = verify(root / "result.mp4")
            data["output"] = info
            if (
                valid
                and data["PICK"] == data["USED"] == "hevc_vaapi"
                and vendor(data["NODE"]) == "0x8086"
            ):
                data["status"] = "passed"
        return data


FORK = "fork-v0.14.1"
FORK_SHA = "da60b75237a0fa9796becbc0af7a6bf44a296d9e"
FORK_IMAGE = dict(
    url="https://github.com/Marcus-P/trip-viewer/releases/download/v0.14.1/Trip.Viewer_0.14.1_Ubuntu-24.04_amd64.AppImage",
    sha256="a89e0a925dfb61f06a7a1c7448ebdd29a8b8ceefc268d7bc2ec299785da77c96",
)


def package(tag, work):
    meta = FORK_IMAGE if tag == FORK else PINS[tag]["flatpak"]
    dest = work / (tag + (".AppImage" if tag == FORK else ".flatpak"))
    if not dest.exists():
        part = dest.with_suffix(".partial")
        command("curl", "-fLsS", "--retry", "2", "-o", part, meta["url"], timeout=300)
        part.replace(dest)
    h = hashlib.sha256()
    with dest.open("rb") as f:
        for chunk in iter(lambda: f.read(1048576), b""):
            h.update(chunk)
    if h.hexdigest() != meta["sha256"]:
        raise ValueError("Flatpak digest mismatch")
    return dest


def snapshot(archive, target):
    folder = archive / ".tripviewer"
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError("Missing or linked metadata directory")
    files = [folder / ("tripviewer.db" + s) for s in ("", "-wal", "-journal")]

    def stamp():
        return [(p.stat().st_size, p.stat().st_mtime_ns) if p.exists() else None for p in files]

    before = stamp()
    if not before[0] or before[2] or any(p.is_symlink() for p in files):
        raise ValueError("Close Trip Viewer and check the archive database")
    target.mkdir()
    for p in files[:2]:
        if p.exists():
            shutil.copyfile(p, target / p.name)
    if before != stamp():
        raise ValueError("Archive changed during snapshot")
    with contextlib.closing(sqlite3.connect(target / "tripviewer.db")) as db:
        db.execute("pragma journal_mode=delete")
        if db.execute("pragma user_version").fetchone() != (13,) or db.execute(
            "pragma quick_check"
        ).fetchone() != ("ok",):
            raise ValueError("Need a healthy schema 13 snapshot")


def sibling(archive, p, c):
    if c == "F":
        return p
    front = archive / p
    if not front.is_relative_to(archive) or front.resolve() != front:
        raise ValueError("Unsafe master path")
    group = re.fullmatch(r"(\d{4}_\d{4}_\d{6}_)\d*(P?)F\.mp4", front.name, re.I)
    pattern = (group[1] + r"\d*" + group[2] if group else re.escape(front.stem[:-1])) + c + r"\.mp4"
    found = [f for f in front.parent.iterdir() if re.fullmatch(pattern, f.name, re.I)]
    if len(found) != 1:
        raise ValueError("Missing or ambiguous channel. Supply a local channel map.")
    return found[0].relative_to(archive).as_posix()


def sources(archive, folder, count, channels, modes, mapping=None):
    items = {}
    with contextlib.closing(sqlite3.connect(folder / "tripviewer.db")) as db:
        candidates = db.execute(
            "select trip_id from segments where is_tombstone=0 group by trip_id having count(*)=?",
            (count,),
        ).fetchall()
        for (trip,) in candidates:
            rows = db.execute(
                "select master_path,duration_s from segments where trip_id=? and is_tombstone=0 order by start_time_ms",
                (trip,),
            ).fetchall()
            outputs = {
                (t, c): (p, s)
                for t, c, p, s in db.execute(
                    "select tier,channel,output_path,speed_curve_json from timelapse_jobs where trip_id=? and status='done'",
                    (trip,),
                )
            }
            if not all((m, c) in outputs for m in modes if m != "original" for c in channels):
                continue
            if items:
                raise ValueError("More than one matching trip")
            offset = 0
            for i, (p, d) in enumerate(rows):
                if mapping is None and not re.search(r"F\.mp4$", p, re.I):
                    raise ValueError("Automatic channel matching requires F/I/R filenames")
                for c in channels:
                    ref = mapping[i][c] if mapping else sibling(archive, p, c)
                    if c == "F" and ref != p:
                        raise ValueError("Channel map disagrees with archive")
                    items[ref] = (f"{i}-{c}", c, offset, None)
                offset += d
            for (m, c), (p, s) in outputs.items():
                if m in modes and c in channels:
                    curve = json.loads(s)["segments"] if s else None
                    if not curve or any(x["rate"] <= 0 for x in curve):
                        raise ValueError("Missing timing evidence")
                    items[p] = (f"{m}-{c}", c, 0, curve)
    if len(items) != (count + len(set(modes) - {"original"})) * len(channels):
        raise ValueError("No matching trip with completed outputs")
    for p in items:
        path = archive / p
        if (
            Path(p).is_absolute()
            or path.resolve(strict=True) != path
            or not path.is_relative_to(archive)
            or not path.is_file()
        ):
            raise ValueError("Invalid media reference")
    return items


def prepare(bundle, root, archive, seed):
    # Use upstream's private D-Bus, temporary installation and .var/app bind.
    profile = root / "profile"
    data = profile / "data/com.tripviewer.app"
    data.mkdir(parents=True)
    for name in ("config", "cache"):
        (profile / name).mkdir()
    (data / "settings.json").write_text(json.dumps({"schema_version": 1, "last_archive": str(archive)}))
    private = root / "metadata"
    shutil.copytree(seed, private)
    if bundle.suffix == ".AppImage":
        # The fork uses Ubuntu 24.04. Use its host driver, not the 22.04 helper.
        bundle.chmod(0o700)
        command(
            bundle, "--appimage-extract", cwd=root, env=dict(os.environ, APPIMAGELAUNCHER_DISABLE="1")
        )
        appdir = root / "squashfs-root"
        launch = [
            "bwrap",
            "--die-with-parent",
            "--ro-bind",
            "/",
            "/",
            "--dev-bind",
            "/dev",
            "/dev",
            "--proc",
            "/proc",
            "--tmpfs",
            "/tmp",
            "--bind",
            profile,
            profile,
            "--bind",
            private,
            archive / ".tripviewer",
            "--setenv",
            "HOME",
            profile,
            "--setenv",
            "APPDIR",
            appdir,
            "--setenv",
            "APPIMAGE",
            bundle,
            "--setenv",
            "XDG_DATA_HOME",
            profile / "data",
            "--setenv",
            "XDG_CACHE_HOME",
            profile / "cache",
            "--setenv",
            "XDG_CONFIG_HOME",
            profile / "config",
            *real_app.dbus_session(root),
            appdir / "AppRun",
        ]
        return real_app.write_program(root / "start", "exec " + shlex.join(map(str, launch)) + ' "$@"')
    script = real_app.install_flatpak(bundle, root)
    original = script.read_text()
    token = "flatpak run --user " + real_app.FLATPAK_ID
    if original.count(token) != 1 or "XDG_DATA_HOME%/data" not in original:
        raise RuntimeError("Review upstream isolation changes")
    # Explicitly grant only the read-only library and writable disposable metadata.
    grants = [
        "flatpak",
        "run",
        "--user",
        "--nofilesystem=host:reset",
        "--filesystem=" + str(archive) + ":ro",
        "--filesystem=" + str(archive / ".tripviewer") + ":rw",
        real_app.FLATPAK_ID,
    ]
    # Check permissions from *inside* the actual Flatpak before starting Trip Viewer.
    # Only the disposable index contains this unpredictable marker.
    marker = ".lab-" + os.urandom(16).hex()
    (private / marker).touch()
    check = 'test ! -w "$1" && test -w "$1/.tripviewer" && test -f "$1/.tripviewer/$2" && test -f "$XDG_DATA_HOME/com.tripviewer.app/settings.json" || exit 78; shift 2; exec /app/bin/tripviewer "$@"'
    grants[-1:] = ["--command=sh", real_app.FLATPAK_ID, "-c", check, "lab", str(archive), marker]
    script.write_text(original.replace(token, shlex.join(grants)))
    launch = [
        "bwrap",
        "--die-with-parent",
        "--dev-bind",
        "/",
        "/",
        "--ro-bind",
        archive,
        archive,
        "--bind",
        private,
        archive / ".tripviewer",
        "--setenv",
        "XDG_DATA_HOME",
        profile / "data",
        "--setenv",
        "XDG_CONFIG_HOME",
        profile / "config",
        "--setenv",
        "XDG_CACHE_HOME",
        profile / "cache",
        script,
    ]
    return real_app.write_program(root / "start", "exec " + shlex.join(map(str, launch)) + ' "$@"')


def resources(pid):
    ticks = rss = io = 0
    clients = {}
    for p in real_app.descendants(pid):
        try:
            proc = Path("/proc") / str(p)
            a = (proc / "stat").read_text().rsplit(")", 1)[1].split()
            ticks += int(a[11]) + int(a[12])
            rss += int(a[21]) * os.sysconf("SC_PAGE_SIZE")
            io += int(re.search(r"^read_bytes: (\d+)", (proc / "io").read_text(), re.M)[1])
            for fd in (proc / "fdinfo").glob("*"):
                try:
                    text = fd.read_text()
                except OSError:
                    continue
                client = re.search(r"drm-client-id:\s*(\d+)", text)
                if client:
                    clients[client[1]] = dict(
                        re.findall(r"drm-engine-(video\w*|render\w*):\s*(\d+) ns", text)
                    )
        except OSError:
            pass
    vm = dict(line.split() for line in Path("/proc/vmstat").read_text().splitlines())

    def numbers(pattern):
        vals = []
        for f in Path("/sys").glob(pattern):
            try:
                vals.append(int(f.read_text()))
            except (OSError, ValueError):
                pass
        return vals or None

    return dict(
        engine_ns={
            kind: sum(int(d.get(kind, 0)) for d in clients.values())
            for kind in set().union(*(d.keys() for d in clients.values()))
        }
        or None,
        cpu_ticks=play.CpuUse.read(),
        process_s=ticks / os.sysconf("SC_CLK_TCK"),
        rss=rss,
        read_bytes=io,
        swap_pages=[int(vm[x]) for x in ("pswpin", "pswpout")],
        load=os.getloadavg()[0],
        temp_mC=numbers("class/thermal/thermal_zone*/temp"),
        throttles=numbers("devices/system/cpu/cpu0/thermal_throttle/*throttle_count"),
        gpu_percent=numbers("class/drm/card*/device/gpu_busy_percent"),
    )
