#!/usr/bin/env python3
"""Real package playback and short Intel acceptance. See README.md."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import select
import shutil
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from core import HERE, MAIN, PINS, Watch, position, reports, save
from linux import (
    FORK,
    FORK_SHA,
    command,
    intel,
    package,
    play,
    prepare,
    probe,
    real_app,
    resources,
    snapshot,
    sources,
)

LABELS = {"original": "Original", "8x": "8× Daily", "16x": "16× Quick", "60x": "60× Year"}
MONITOR = (HERE / "monitor.js").read_text()


def checkpoint(folder, options, identity):
    # The local resume token never goes into a shareable report.
    signature = hashlib.sha256(json.dumps([options, identity], sort_keys=True).encode()).hexdigest()
    token = folder / ".resume"
    if token.exists():
        if token.read_text() != signature:
            raise ValueError("Workload changed. Use a new --output folder.")
        if (folder / "report.json").exists():
            return json.loads((folder / "report.json").read_text())
    elif any(folder.iterdir()):
        raise ValueError("Use a new report directory")
    token.write_text(signature)
    return dict(schema=1, runs={}, conditions=options, intel_revision=MAIN)


def read(player, items, mode):
    result = player.run(MONITOR, list(items))
    values = list(items.values())
    for video in result["videos"]:
        i = video["source"]
        if i < 0:
            video["channel"] = None
            continue
        label, c, offset, curve = values[i]
        video["channel"] = (
            c if (mode == "original" and curve is None) or label.startswith(mode + "-") else None
        )
        video["trip"] = position(curve, video["time"]) if curve else offset + video["time"]
    return result


def same(sample, channels):
    seen = [v["channel"] for v in sample["videos"] if v["channel"] in channels]
    return set(seen) == set(channels) and len(seen) == len(channels)


def measure(player, tag, mode, seconds, args, items, folder, key):
    # Disambiguate e.g. 4 vs 14 segments. Fail closed if there are two.
    text = str(args.segments) + (" segments" if args.segments != 1 else " segment")
    xpath = "//button[.//*[starts-with(normalize-space(.),'" + text + " ·')]]"
    player.find(xpath)
    if (
        player.run("return document.evaluate(arguments[0],document,null,7,null).snapshotLength", xpath)
        != 1
    ):
        raise ValueError("Trip button ambiguous")
    player.click(xpath)
    time.sleep(3)
    if mode != "original":
        player.button(LABELS[mode])
    limit = time.monotonic() + 30
    while True:
        sample = read(player, items, mode)
        if same(sample, args.channels) and all(
            v["ready"] >= 1 and v["time"] < 1 for v in sample["videos"] if v["channel"]
        ):
            break
        if time.monotonic() > limit:
            raise ValueError("Could not verify trip, source, channels and start position")
        time.sleep(0.25)
    player.click("//button[normalize-space(.)='Play'][not(@disabled)]")
    if tag == "v0.10.0":
        print(mode, "Press Enter here if Front visibly stalls. Otherwise no action.", flush=True)
    start = time.monotonic()
    manual = False
    watch = Watch()
    trace = []
    moved = set()
    last_resource = -1
    details = False
    ended = False
    gaps = 0
    while True:
        sample = read(player, items, mode)
        t = sample["s"] = round(time.monotonic() - start, 3)
        if t - last_resource >= 1:
            sample["resources"] = resources(player.driver.pid)
            last_resource = t
        if not same(sample, args.channels):
            gaps += 1
        sample["videos"] = [v for v in sample["videos"] if v["channel"] in args.channels]
        trace.append(sample)
        for v in sample["videos"]:
            if v["time"] > 0.25 and not v["paused"]:
                moved.add(v["channel"])
        watch.observe(sample)
        ended = any(v["channel"] == "F" and v["ended"] for v in sample["videos"])
        if t > 15 and moved != set(args.channels):
            break
        if tag == "v0.10.0" and sys.stdin.isatty() and select.select([sys.stdin], [], [], 0)[0]:
            manual = bool(sys.stdin.readline())
            if manual:
                break
        if (
            t >= seconds
            or ended
            or (
                tag == "v0.10.0"
                and any(
                    a["channel"] == "F" and a["kind"] in ("clock-stop", "frame-stop", "seek-stop")
                    for a in watch.alerts
                )
            )
        ):
            break
        time.sleep(0.24)
    if tag == "v0.10.0":
        try:
            text = player.details()
            if text.strip():
                (folder / (key + ".private.txt")).write_text(text)
                details = True
        except (Exception, SystemExit):
            print("Playback details unavailable. See README for the manual checkpoint.")
    save(folder / (key + ".json"), trace)
    if moved != set(args.channels):
        raise ValueError("Not every requested camera started. Inspect local trace.")
    front = [v["source"] for row in trace for v in row["videos"] if v["channel"] == "F"]
    if all(row["hidden"] for row in trace):
        raise ValueError("The test window was hidden")
    stats = [row["resources"] for row in trace if "resources" in row]
    begin, end = stats[0], stats[-1]
    total, idle = [y - x for x, y in zip(begin["cpu_ticks"], end["cpu_ticks"])]
    return dict(
        manual_marker=manual,
        system_busy_pct=round(100 * (1 - idle / total), 1) if total else None,
        peak_tree_rss_mib=round(max(row["rss"] for row in stats) / 2**20, 1),
        tree_cpu_seconds=round(end["process_s"] - begin["process_s"], 2),
        switches=sum(x != y for x, y in zip(front, front[1:])),
        events=len([e for row in trace for e in row["events"]]),
        hidden_samples=sum(row["hidden"] for row in trace),
        tag=tag,
        commit=FORK_SHA if tag == FORK else PINS[tag]["commit"],
        mode=mode,
        seconds=t,
        ended=ended,
        alerts=watch.alerts,
        spread=round(watch.max_spread, 3),
        incomplete_samples=gaps,
        details=details,
        samples=len(trace),
    )


def preflight(work):
    if not shutil.which("WebKitWebDriver") and shutil.which("apt-get"):
        # Extract the distribution driver locally without installing packages.
        driver = work / "driver/usr/bin"
        if not (driver / "WebKitWebDriver").exists():
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                command("apt-get", "download", "webkit2gtk-driver", cwd=tmp)
                command("dpkg-deb", "-x", next(Path(tmp).glob("*.deb")), work / "driver")
        os.environ["PATH"] = str(driver) + os.pathsep + os.environ["PATH"]

    required = ["flatpak", "bwrap", "dbus-run-session", "WebKitWebDriver", "ffprobe", "curl"]
    missing = [x for x in required if not shutil.which(x)]
    if missing:
        raise ValueError("Missing: " + ", ".join(missing))
    if not os.getenv("WAYLAND_DISPLAY") and not os.getenv("DISPLAY"):
        raise ValueError("Start in your graphical session")
    if os.getenv("WAYLAND_DISPLAY"):
        os.environ[real_app.WAYLAND] = "1"
    os.environ.update(TAURI_AUTOMATION="true", TAURI_WEBVIEW_AUTOMATION="true")
    command("bwrap", "--ro-bind", "/", "/", "true")
    for service in ("portal.Desktop", "impl.portal.desktop.gtk", "portal.Flatpak"):
        if not Path("/usr/share/dbus-1/services/org.freedesktop." + service + ".service").is_file():
            raise ValueError("Missing desktop portal service: " + service)
    if not (Path.home() / ".var/app" / real_app.FLATPAK_ID).is_dir():
        raise ValueError("Upstream sandbox requires an existing Flatpak profile directory")
    return command("flatpak", "info", "--show-commit", "org.gnome.Platform//51")


def playback(a, work, folder):
    runtime = preflight(work)
    archive = a.archive.resolve(strict=True)
    if archive == Path("/") or work.is_relative_to(archive) or folder.is_relative_to(archive):
        raise ValueError("Keep the lab and reports outside the archive")
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        seed = Path(tmp) / "seed"
        snapshot(archive, seed)
        items = sources(
            archive,
            seed,
            a.segments,
            a.channels,
            a.modes,
            json.loads(a.mapping.read_text()) if a.mapping else None,
        )
        identity = [
            str(archive),
            [
                (p, (archive / p).stat().st_size, (archive / p).stat().st_mtime_ns, v)
                for p, v in items.items()
            ],
        ]
        options = dict(
            runtime=runtime,
            os=platform.freedesktop_os_release().get("PRETTY_NAME"),
            kernel=platform.release(),
            cores=os.cpu_count(),
            session="Wayland" if os.getenv("WAYLAND_DISPLAY") else "X11",
            storage=command("stat", "-f", "-c", "%T", archive),
            cache="uncontrolled",
            channels=a.channels,
            modes=a.modes,
            seconds=a.seconds,
            segments=a.segments,
            ffmpeg=command("ffmpeg", "-version").split()[2],
            flatpak=command("flatpak", "--version"),
            cpu=next(
                (
                    x.split(":")[1].strip()
                    for x in Path("/proc/cpuinfo").read_text().splitlines()
                    if x.startswith("model name")
                ),
                None,
            ),
            ram_kib=int(Path("/proc/meminfo").read_text().split()[1]),
            gpu_vendors=[
                f.read_text().strip() for f in Path("/sys/class/drm").glob("renderD*/device/vendor")
            ],
        )
        state = checkpoint(folder, options, identity)
        if "media" not in state:
            state["media"] = {label: probe(archive / p) for p, (label, *_) in items.items()}
        reports(folder, state)

        def run(tag, mode, pilot=False):
            key = ("pilot-" if pilot else "") + tag + "-" + mode
            if key in state["runs"]:
                return
            print("Testing", key, flush=True)
            bundle = package(tag, work)
            with tempfile.TemporaryDirectory(dir=work) as d:
                launcher = prepare(bundle, Path(d), archive, seed)
                play.wait_until_quiet()
                cpu = play.CpuUse()
                time.sleep(1)
                if cpu.now() > 0.3:
                    raise ValueError("Close busy applications and resume")
                with play.Player(str(launcher)) as player:
                    result = measure(
                        player, tag, mode, 12 if pilot else a.seconds, a, items, folder, key
                    )
                    if pilot and (
                        result["samples"] < 10
                        or result["hidden_samples"]
                        or result["incomplete_samples"] > result["samples"] * 0.25
                    ):
                        raise ValueError("Pilot unreliable. Check visibility and camera availability.")
                state["runs"][key] = result
                print(
                    "Recorded",
                    result["samples"],
                    "samples,",
                    len(result["alerts"]),
                    "anomalies",
                    flush=True,
                )
                reports(folder, state)

        run(a.versions[0], a.modes[0], True)
        if a.action != "pilot":
            for tag in a.versions:
                for mode in a.modes:
                    run(tag, mode)
            if a.action == "all":
                for mode in a.modes:

                    def suspect(tag):
                        row = state["runs"].get(tag + "-" + mode)
                        return None if not row else bool(row["alerts"])

                    if suspect("v0.7.0") is False and suspect("v0.9.1") is True:
                        print("Screening intermediate versions for", mode)
                        for tag in ["v0.8.0", "v0.8.1", "v0.9.0"]:
                            run(tag, mode)
        return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "action", choices=["pilot", "quick", "matrix", "intel", "all"], default="all", nargs="?"
    )
    parser.add_argument("--mapping", type=Path)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--output", type=Path, default=Path.cwd() / "results")
    parser.add_argument("--seconds", type=int, default=390)
    parser.add_argument("--segments", type=int, default=4)
    parser.add_argument("--channels", nargs="+", choices=list("FIR"), default=list("FIR"))
    parser.add_argument("--modes", nargs="+", choices=LABELS, default=["original", "8x"])
    parser.add_argument("--versions", nargs="+", choices=[*PINS, FORK])
    a = parser.parse_args()
    if platform.machine() != "x86_64" or os.getuid() == 0:
        parser.error("Use an unprivileged x86_64 Linux session")
    if not a.versions:
        a.versions = list(reversed(PINS)) if a.action == "matrix" else ["v0.7.0", "v0.9.1", "v0.10.0"]
    if a.seconds < 10 or a.segments < 1 or "F" not in a.channels:
        parser.error("Need Front, positive segment count and at least 10 seconds")
    os.umask(0o077)
    folder = a.output.resolve()
    work = folder.parent / "lab-cache"
    if a.action != "intel":
        if not a.archive:
            a.archive = Path(input("Archive path: ").strip()).expanduser()
        archive = a.archive.resolve(strict=True)
        if any(p.is_relative_to(archive) for p in (work.resolve(), folder)):
            parser.error("Keep the lab outside the archive")
    for p in (folder, work):
        p.mkdir(parents=True, exist_ok=True)
    if shutil.disk_usage(work).free < (6 if a.action in ("intel", "all") else 1) * 2**30:
        raise ValueError("Insufficient disk space")
    lock = real_app.wait_for_turn(True)
    if a.action == "intel":
        state = checkpoint(
            folder,
            {
                "intel_only": True,
                "ffmpeg": command("ffmpeg", "-version").split()[2],
                "os": platform.freedesktop_os_release().get("PRETTY_NAME"),
                "cores": os.cpu_count(),
                "kernel": platform.release(),
                "ram_kib": int(Path("/proc/meminfo").read_text().split()[1]),
                "gpu_vendors": [
                    f.read_text().strip() for f in Path("/sys/class/drm").glob("renderD*/device/vendor")
                ],
            },
            MAIN,
        )
    else:
        state = playback(a, work, folder)
    if a.action in ("intel", "all") and state.get("intel", {}).get("status") != "passed":
        print("Intel acceptance", MAIN, flush=True)
        try:
            state["intel"] = intel(work)
        except Exception as error:
            state["intel"] = {"status": "inconclusive", "error": type(error).__name__}
            reports(folder, state)
            raise
        reports(folder, state)
        print(state["intel"])
        if state["intel"]["status"] != "passed":
            raise SystemExit("Intel not accepted")
    print("Reports:", folder)


if __name__ == "__main__":
    main()
