#!/usr/bin/env python3
"""Real package playback and short Intel acceptance. See README.md."""

import argparse
import flatpak_lab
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
import uuid

sys.dont_write_bytecode = True
from guard import enable_subreaper
from session import CleanupError, IncompleteMeasurement, close_browser, window_conditions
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
CANDIDATE = "1958bf19a4409b70ca45fad5b601ab7d0622d02c"
CANDIDATE_TAG = "local-1958bf1"


class Player(play.Player):
    def close(self):
        close_browser(self)


MONITOR = (HERE / "monitor.js").read_text()


def bundle_digest(file):
    digest = hashlib.sha256()
    for chunk in iter(lambda: file.read(1048576), b""):
        digest.update(chunk)
    return digest.hexdigest()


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


def measure(player, tag, mode, seconds, args, items, folder, key, trace=None):
    if trace is None:
        trace = []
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
    if tag in ("v0.10.0", CANDIDATE_TAG):
        print(mode, "Press Enter here if Front visibly stalls. Otherwise no action.", flush=True)
    start = time.monotonic()
    manual = False
    watch = Watch()
    moved = set()
    last_resource = -1
    details = False
    ended = False
    gaps = 0
    try:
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
            if (
                tag in ("v0.10.0", CANDIDATE_TAG)
                and sys.stdin.isatty()
                and select.select([sys.stdin], [], [], 0)[0]
            ):
                manual = bool(sys.stdin.readline())
                if manual:
                    break
            if (
                t >= seconds
                or ended
                or (
                    tag in ("v0.10.0", CANDIDATE_TAG)
                    and any(
                        a["channel"] == "F" and a["kind"] in ("clock-stop", "frame-stop", "seek-stop")
                        for a in watch.alerts
                    )
                )
            ):
                break
            time.sleep(0.24)
    finally:
        save(folder / (key + ".json"), trace)
    if tag in ("v0.10.0", CANDIDATE_TAG):
        try:
            text = player.details()
            if text.strip():
                (folder / (key + ".private.txt")).write_text(text)
                details = True
        except (Exception, SystemExit):
            print("Playback details unavailable. See README for the manual checkpoint.")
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
        commit=CANDIDATE if tag == CANDIDATE_TAG else FORK_SHA if tag == FORK else PINS[tag]["commit"],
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
    flatpak_lab.check_tool()
    runtime = command(flatpak_lab.FLATPAK, "info", "--show-commit", flatpak_lab.RUNTIME)
    if not shutil.which("WebKitWebDriver") and shutil.which("apt-get"):
        # Extract the distribution driver locally without installing packages.
        driver = work / "driver/usr/bin"
        if not (driver / "WebKitWebDriver").exists():
            with tempfile.TemporaryDirectory(dir=os.environ.get("F12_SESSION", work)) as tmp:
                command("apt-get", "download", "webkit2gtk-driver", cwd=tmp)
                command("dpkg-deb", "-x", next(Path(tmp).glob("*.deb")), work / "driver")
        os.environ["PATH"] = str(driver) + os.pathsep + os.environ["PATH"]

    required = [flatpak_lab.FLATPAK, "WebKitWebDriver", "ffprobe", "curl"]
    missing = [x for x in required if not shutil.which(x)]
    if missing:
        raise ValueError("Missing: " + ", ".join(missing))
    if not os.getenv("WAYLAND_DISPLAY") and not os.getenv("DISPLAY"):
        raise ValueError("Start in your graphical session")
    if os.getenv("WAYLAND_DISPLAY"):
        os.environ[real_app.WAYLAND] = "1"
    os.environ.update(TAURI_AUTOMATION="true", TAURI_WEBVIEW_AUTOMATION="true")
    return runtime


def playback(a, work, folder):
    runtime = preflight(work)
    if FORK in a.versions:
        command("/usr/bin/bwrap", "--ro-bind", "/", "/", "true")
    archive = a.archive.resolve(strict=True)
    if archive == Path("/") or work.is_relative_to(archive) or folder.is_relative_to(archive):
        raise ValueError("Keep the lab and reports outside the archive")
    with tempfile.TemporaryDirectory(dir=os.environ.get("F12_SESSION", work)) as tmp:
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
            flatpak=command(flatpak_lab.FLATPAK, "--version"),
            isolation="flatpak-runtime-private-v1" if FORK not in a.versions else "appimage-bwrap",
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

        def run(tag, mode, pilot=False, candidate=None):
            key = ("pilot-" if pilot else "") + tag + "-" + mode
            previous = state["runs"].get(key)
            if (
                previous
                and previous.get("cleanup") == "passed"
                and previous.get("measurement") == "passed"
                and previous.get("bundle_sha256") == (candidate[1] if candidate else None)
            ):
                return
            print("Testing", key, flush=True)
            attempt = key + "-" + uuid.uuid4().hex[:12]
            row = dict(
                tag=tag,
                mode=mode,
                measurement="incomplete",
                cleanup="pending",
                trace=attempt + ".json",
                bundle_sha256=candidate[1] if candidate else None,
                commit=CANDIDATE if candidate else FORK_SHA if tag == FORK else PINS[tag]["commit"],
            )
            if previous:
                state.setdefault("previous_attempts", []).append(previous)
            state["runs"][key] = row
            reports(folder, state)
            trace = []
            stage = "setup"
            try:
                bundle = candidate[0] if candidate else package(tag, work)
                with tempfile.TemporaryDirectory(dir=os.environ.get("F12_SESSION", work)) as d:
                    launcher = prepare(bundle, Path(d), archive, seed)
                    play.wait_until_quiet()
                    cpu = play.CpuUse()
                    time.sleep(1)
                    if cpu.now() > 0.3:
                        raise ValueError("Close busy applications and resume")
                    stage = "browser"
                    with Player(str(launcher)) as player:
                        stage = "measurement"
                        row["window"] = window_conditions(player, state.get("window"))
                        state.setdefault("window", row["window"])
                        result = measure(
                            player,
                            tag,
                            mode,
                            12 if pilot else a.seconds,
                            a,
                            items,
                            folder,
                            attempt,
                            trace,
                        )
                        row.update(result)
                        if pilot and (
                            result["samples"] < 10
                            or result["hidden_samples"]
                            or result["incomplete_samples"] > result["samples"] * 0.25
                        ):
                            raise IncompleteMeasurement(
                                "Pilot unreliable. Check visibility and camera availability."
                            )
                        row["measurement"] = "passed"
                        stage = "cleanup"
                        reports(folder, state)
                row["cleanup"] = "passed"
            except CleanupError as error:
                row.update(cleanup="failed", process_diagnostic=str(error))
                raise
            except BaseException as error:
                row["measurement"] = (
                    "incomplete"
                    if isinstance(error, (KeyboardInterrupt, IncompleteMeasurement))
                    else "failed"
                )
                row["cleanup"] = "passed" if stage == "measurement" else "not confirmed"
                row["error"] = type(error).__name__
                raise
            finally:
                if trace:
                    save(folder / row["trace"], trace)
                reports(folder, state)

        run(a.versions[0], a.modes[0], True)
        if a.action != "pilot":
            for tag in a.versions:
                for mode in a.modes:
                    run(tag, mode)
            if a.action in ("all", "playback"):
                for mode in a.modes:

                    def suspect(tag):
                        row = state["runs"].get(tag + "-" + mode)
                        return (
                            None if not row or row.get("cleanup") != "passed" else bool(row["alerts"])
                        )

                    if suspect("v0.7.0") is False and suspect("v0.9.1") is True:
                        print("Screening intermediate versions for", mode)
                        for tag in ["v0.8.0", "v0.8.1", "v0.9.0"]:
                            run(tag, mode)
            bundle = os.getenv("F12_CANDIDATE_FLATPAK")
            digest = os.getenv("F12_CANDIDATE_SHA256")
            state["candidate"] = dict(commit=CANDIDATE, status="no verified release artifact available")
            if bundle and digest:
                path = Path(bundle).resolve()
                if not path.is_relative_to(archive) and path.suffix == ".flatpak" and path.is_file():
                    with path.open("rb") as f:
                        actual = bundle_digest(f)
                    if actual.lower() == digest.lower():
                        state["candidate"].update(status="operator-supplied local build", sha256=actual)
                        for mode in a.modes:
                            run(CANDIDATE_TAG, mode, candidate=(path, actual))
                    else:
                        state["candidate"]["status"] = "local bundle checksum mismatch"
            reports(folder, state)
        return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "action",
        choices=["playback", "pilot", "quick", "matrix", "intel", "all"],
        default="all",
        nargs="?",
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
    lock = None if os.getenv("F12_SESSION") else real_app.wait_for_turn(True)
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
        enable_subreaper()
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
