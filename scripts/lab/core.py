"""Portable analysis. The observations are evidence, not release verdicts."""

import csv
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PINS = json.loads((HERE / "releases.json").read_text())
MAIN = "ed46fd8ea4f26edded1a73c566a3eb2e03f7edc6"
REPLY = """Happy New Year, Chris! I appreciate the testing and the new playback diagnostics.

I traced -async_depth 1 to fork commit 6af6250 (November 18). It was one of several
queue and surface limits introduced after an allocation failure on the combined
hardware decode, resize and encode path. I carried it into the encoder contribution.
I have no isolated evidence that depth 1 fixed that failure or is needed for
encoding alone. I'd keep your removal, including for FFmpeg 4.4 compatibility.
"""


def position(curve, seconds):
    for part in curve:
        length = (part["concatEnd"] - part["concatStart"]) / part["rate"]
        if seconds <= length:
            return part["concatStart"] + seconds * part["rate"]
        seconds -= length
    return curve[-1]["concatEnd"]


class Watch:
    def __init__(self):
        self.last = {}
        self.alerts = []
        self.max_spread = 0
        self.holds = {}
        self.clock = None

    def observe(self, sample):
        times = []
        t = sample["s"]
        if sample.get("hidden"):
            self.last.clear()
            self.holds.clear()
            self.clock = None
            return
        clock = sample.get("displaySeconds")
        if clock is not None and self.clock is not None and clock < self.clock:
            self.alerts.append(dict(s=t, channel="UI", kind="display-rewind"))
        self.clock = clock
        for v in sample["videos"]:
            key = v["channel"]
            previous = self.last.get(key)
            for name, value in (("seek", v["seeking"]), ("frame", v.get("frames"))):
                state = (key, name)
                if not value or v["ended"] or v["paused"]:
                    self.holds.pop(state, None)
                    continue
                old, since, last_seen = self.holds.get(state, (None, t, t))
                if old != (v["source"], value) or t - last_seen >= 1:
                    since = t
                elif last_seen - since < 2 <= t - since:
                    self.alerts.append(dict(s=t, channel=key, kind=name + "-stop"))
                self.holds[state] = ((v["source"], value), since, t)
            if v["paused"] or v["ended"] or v["seeking"]:
                self.last.pop(key, None)
                continue
            times.append(v["trip"])
            if previous:
                start, old, seen = previous
                if old["source"] == v["source"] and 0 <= t - seen < 1:
                    delta = v["time"] - old["time"]
                    if delta < -0.25:
                        self.alerts.append(dict(s=t, channel=key, kind="rewind"))
                    if abs(delta) < 0.02:
                        if t - start >= 2 and seen - start < 2:
                            self.alerts.append(dict(s=t, channel=key, kind="clock-stop"))
                        self.last[key] = (start, old, t)
                        continue
            self.last[key] = (t, v, t)
        if times:
            self.max_spread = max(self.max_spread, max(times) - min(times))


def save(path, data):
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")
    tmp.replace(path)


def reports(folder, state):
    save(folder / "report.json", state)
    runs = {k: v for k, v in state["runs"].items() if not k.startswith("pilot-")}
    lines = [
        "# Playback observations",
        "",
        "OS cache uncontrolled. Clock stops are candidates, not proof of frozen pictures.",
    ]
    with (folder / "comparison.csv").open("w") as f:
        out = csv.writer(f)
        out.writerow(
            [
                "tag",
                "commit",
                "mode",
                "seconds",
                "suspicions",
                "max_trip_spread_s",
                "ended",
                "measurement",
                "cleanup",
            ]
        )
        for r in runs.values():
            out.writerow(
                [r.get(k) for k in ("tag", "commit", "mode", "seconds")]
                + [
                    len(r.get("alerts", [])),
                    r.get("spread"),
                    r.get("ended"),
                    r.get("measurement", "historical"),
                    r.get("cleanup", "historical"),
                ]
            )
            if "measurement" in r:
                lines.append(
                    f"- {r['tag']} {r['mode']} — measurement {r['measurement']}, cleanup {r['cleanup']}."
                )
                if r["measurement"] != "passed":
                    continue
            lines.append(
                f"- {r['tag']} {r['mode']} ({r['seconds']} s): {len(r['alerts'])} clock anomalies, peak trip spread {r['spread']} s."
            )
            lines.append(
                f"  - {r['switches']} Front source changes, {r['incomplete_samples']} incomplete samples, {r['hidden_samples']} hidden, {r['events']} events. Details captured: {r['details']}."
            )
            lines.append(
                f"  - System busy {r['system_busy_pct']}%, sampled process tree {r['tree_cpu_seconds']} CPU s and peak summed RSS {r['peak_tree_rss_mib']} MiB. Manual marker: {r['manual_marker']}."
            )
    if state.get("candidate"):
        lines.append(
            f"Additional upstream candidate: {state['candidate']['status']} ({state['candidate']['commit']})."
        )
    intel = state.get("intel", {"status": "separate run, see existing Intel report"})
    summary = f"Intel check on {MAIN}: {json.dumps(intel)}"
    (folder / "hardware-acceptance.md").write_text(summary + "\n")
    if state.get("media"):
        lines.append(
            "Official Flatpaks with the same GNOME 51 runtime and fresh profiles per mode. Fork entries, if any, are separate Ubuntu AppImage observations."
        )
        lines += ["", "First segment and rendered streams"]
        for name, stream in state["media"].items():
            if name.startswith(("0-", "8x-")):
                lines.append(
                    f"- {name} {stream['codec_name']} {stream['width']}×{stream['height']} {stream['avg_frame_rate']} fps"
                )
    lines += [
        "",
        summary,
        "Check local playback details for seeks, drift corrections and waiting. No visual or causal verdict inferred.",
    ]
    (folder / "report.md").write_text("\n".join(lines) + "\n")
    (folder / "maintainer-response-draft.md").write_text(REPLY + "\n" + "\n".join(lines[2:]) + "\n")
    suspects = [
        tag
        for tag in reversed(PINS)
        if any(
            r["tag"] == tag and r.get("cleanup") == "passed" and r.get("alerts") for r in runs.values()
        )
    ]
    (folder / "regression-analysis.md").write_text(
        f"Releases with clock anomalies: {suspects}. Last good, first bad and causal commit undetermined. "
        "Check confounders, source changes, resource samples and repeatability before bisecting. "
        "Compare F02 positioning, camera failure handling and last-frame hold. Drift corrections may amplify an earlier stall.\n"
    )
