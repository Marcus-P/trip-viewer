# Optional Linux playback and Intel check

This is an offer to reproduce [F12](https://github.com/chrisl8/trip-viewer/issues/30)
and check [#46](https://github.com/chrisl8/trip-viewer/pull/46). No action is
expected from maintainers. Test design by @Marcus-P, implementation assisted by
Codex. This branch adds tools only to upstream ed46fd8. No installed app changes.

## Run

Use an unprivileged x86-64 Linux desktop with Python 3.10+, Git, curl,
FFmpeg/ffprobe, Flatpak, GNOME Platform 51, a distribution-authorized /usr/bin/flatpak and WebKitWebDriver.
If missing, the driver is extracted locally with apt-get download on Ubuntu.
No existing Trip Viewer installation is required. The bundle is deployed into a private temporary installation. No system or regular user packages are changed. For Intel use Rust, the Linux
Tauri build prerequisites, libx264 and access to an Intel DRM render node.
Keep the checkout and results on local disk outside the library. Use a trusted
clean checkout including base ed46fd8 in Git history.

Close Trip Viewer and other heavy programs. Keep the test window visible and
do not interact with it. Copy playback details may replace the clipboard.
For playback only, from a private workspace outside the archive, run
`bash /path/to/checkout/scripts/lab/resume.sh "/path/to/library"`. Keep the
same workspace to reuse verified bundles in lab-cache. Results go into
playback-results. The Intel fixture, older results and optional AppImage are
excluded. This is the supervised entry point. See [Isolation](#isolation).

For developers running the individual stages directly from the repository root
without the extra process supervisor:

```bash
python3 scripts/lab/run.py playback --output ../results
```

Enter the path to a closed schema-13 library with a unique four-segment trip
and existing 8× renders. No test media is distributed. The launcher checks
the index copy, cursor, camera sources and initial playback. It first runs a
12-second pilot. It restarts each version separately per mode, waits for idle
CPU, plays for up to 390 seconds or Front end, then closes the app. It screens
0.8.0, 0.8.1 and 0.9.0 per mode when 0.9.1 shows clock anomalies absent in
0.7.0. This screening does not assume monotonic behavior. Use Ctrl+C to stop.
Repeat the command to resume completed cases. Use a fresh output directory to
repeat a measurement. A missing prerequisite stops playback. Never disable AppArmor to continue.

- `pilot`, `quick` (0.7.0, 0.9.1 and 0.10.0), `matrix` (all six),
  `intel` or `all` (includes a new Intel test). Override with `--versions v0.9.1 v0.10.0`,
  `--segments 3 --channels F R --modes original 8x --seconds 180` or
  `--archive PATH`. Channel selection filters measurements, not app decoding.
- VIOFO F/I/R siblings use a unique timestamp group. For other file layouts
  pass `--mapping FILE`, a **private** JSON list ordered by segment, one object
  per segment mapping F, I and R to archive-relative filenames. F must agree
  with the database. Ambiguous selections stop. No path belongs in Git.
- Optional `--versions fork-v0.14.1` uses the Ubuntu 24.04 AppImage with
  the host driver. Its runtime and packaging differ. Use a separate output
  directory on the same desktop. This path is experimental.
- Allow 6 GiB free for a new build, more with a cold Cargo cache. Playback
  alone checks for 1 GiB. Keep space for a snapshot of the library database.
  No original or rendered footage is copied. The full primary schedule
  caps measured playback at 39 minutes plus pilot, startup and quiet waits,
  usually less when 8× ends. The Intel build has a one-hour timeout.

## Interpretation and boundaries

`report.json`, `comparison.csv`, `report.md`, `regression-analysis.md`,
`hardware-acceptance.md` and `maintainer-response-draft.md` are local.
Review before sharing. Keep traces, .resume, logs and *.private.txt local.
No report is uploaded. Normal package downloads, maps and update requests can
use the network. The upstream Player reads Settings → Copy playback details
on 0.10.0 after a suspected Front stop or at the end of the observation.
If missing, rerun only that mode in an isolated profile, manually click that
button immediately after a visible Front stall and save the text separately
outside Git. Identify mode and version. Do not send unreviewed output.

`core.py` handles mapping and analysis. `linux.py` adapts upstream
real_app.py and playback-test.py. Each Flatpak uses a temporary install,
private profile and writable database copy over a read-only archive. The in-package shell checks a temporary marker and permissions before
launch. The Desktop is real, unlike upstream's virtual KWin test. Fresh
settings, driver/runtime differences, automatic updates, competing load and
uncontrolled filesystem caching can change results.

Traces sample media time, state, buffered ranges, frame counters and events
about four times a second. Source indices replace paths. The UI clock is
whole seconds. Original time is the segment offset plus media time. Rendered
time uses each saved speed curve, as in src/utils/speedCurve.ts. Large spreads
at transitions can be transient. A ≥2 s stationary clock, seek or unchanged
nonzero presented-frame counter, or a >250 ms backwards media jump on the same
source, merits review. A hidden tab, a missing counter, delayed polling or
a static picture cannot establish a stall. Neither a frame callback nor
the UI clock proves what reached the monitor or GPS marker. Compare waiting,
source changes, seeking, frame loss and the playback log in order. Settings
opens only after the observation. No production transport hooks are added.

One-second samples include cumulative process-tree CPU seconds, read bytes,
summed RSS (shared pages may count twice), system CPU ticks, swap page counts
and available GPU/thermal counters. DRM engine nanoseconds are cumulative,
not utilization percentages. Missing data means unavailable. Process exit
can lower totals. Polling, frame callbacks and foreground window state affect
the test. Compare similar conditions only.

Intel uses a temporary Cargo worker test, 16 s of synthetic H.264 and an 8×
encode. A pass requires the upstream probe and actual worker result both to
select hevc_vaapi on Intel, plausible HEVC dimensions, frames and duration,
and a full error-free FFmpeg decode. No estimate of speed or GPU decoding.
The UI fallback notice is not exercised by this fixture.

## Evidence and next decision

All six official releases from v0.7.0 to v0.10.0 have x86-64 Flatpak and
AppImage assets. See releases.json for tag commits, download locations and
GitHub SHA-256 values. Their Flatpak builds target GNOME Platform 51. The
observed runtime revision matters. AppImage libraries are a separate variable.
The automation uses the real desktop. If you see Front stop in v0.10.0, you
can also press Enter in the terminal during that mode to request details early.
Leave the window visible. A manual marker only records an observation.

Between 2c3f4c9 and 16f9aaa, SyncEngine.ts, video_server.rs, speedCurve.ts
and flatpak/ have no net changes. The video display restart gained window
size saving. Inspect the first divergent event before blaming shared timers.
Candidate changes include ca83061/33452d9 (cross-clip positioning), 2370047
(camera failure handling), 14bf5d4 (layout and camera mapping) and e3a46ae
(last image at transitions). Compare PlayerShell, useSyncEngine, VideoGrid,
ChannelPanel and the store against the actual affected interval. A steady
8× single-file stall needs separate evidence from a natural source switch.
The WebKit reconciler may move other cameras after a Front stall. Compare
the earlier waiting/seeking event to the correction. A backwards UI clock
could also involve competing frame and timeupdate writers (KNOWN_BUGS.md §8).
Neither is an established cause. The fork at da60b75 tracks play intent and
transport generations and guards stale events. Its packaging, recovery,
audio policy and source lifecycle vary together. Do not infer a fix from a
faster fork run.

If an anomaly repeats, repeat only that mode and bracket with adjacent
releases. Compare the same files in a bare WebKit player, single camera then
all cameras, if the trace points at decoding. A bisect needs a reproducible
classifier under like-for-like builds. Skip inconsistent results, inspect
later releases for reversals, then validate the candidate and both adjacent
states. No commit is classified automatically from this screening.

For #46 see 46301d2, 3f1dd0d and 3adb745. The CPU retry now inherits the
normal thread allocation, the Timelapse tab reports retries and VA-API omits
async_depth. The [fork record](https://github.com/Marcus-P/trip-viewer/blob/5d67322/docs/PROJECT_STATE.md#memory-follow-up-implementation-new-acceptance-pending)
documents the combined surface constraints. The earlier Intel pass on
e1b80db predates these changes. No independent controlled depth comparison
is available here. The archived reports are not required to run the test.

## Isolation

The previous outer bwrap launcher failed before playback on Ubuntu 24.04.5.
AppArmor denied uid_map access after unconfined user namespace creation.
The new Flatpak path requests no exception, sudo, sysctl, setuid helper,
profile load or administrator service. Use the existing distro policy or stop.

The distribution's Flatpak runs the digest-checked release binary via
`flatpak build --runtime --readonly` in a temporary deployment. Despite the
command name this invokes no compiler. Plain flatpak run has no arbitrary
bind overlay for .tripviewer. Symlink trees also change scan behavior.
The build command permits development syscalls and normally exposes the host.
We explicitly reset filesystem access, use minimal launch metadata, and
omit --with-appdir. The runtime and app are read-only. Only a temporary
profile, scratch storage and a copy of the metadata are writable. A shell
inside that same sandbox checks device/inode identities, read-only mount flags
(including submounts outside the metadata overlay), writable private state,
an inaccessible host canary and non-root UID before exec. Failure stops launch.
See Flatpak 1.14.6 [build implementation](https://github.com/flatpak/flatpak/blob/1.14.6/app/flatpak-builtins-build.c)
and [context merge](https://github.com/flatpak/flatpak/blob/1.14.6/common/flatpak-context.c).

The binary is unchanged. The development sandbox, private profile and desktop
services can affect reproducibility compared with a regular installation.
Only use trusted bundles and a trusted desktop. Network, graphics, IPC, audio
and display access remain, as required for these tests. This is not a boundary
against hostile code running as the same user, a compromised runtime or root.
Do not change the media mount or run another Trip Viewer during measurement.
The optional AppImage still requires working direct bwrap. It is not a fallback.

No other process gets a new entitlement. A copied bwrap with an unconfined
profile could be invoked by other processes during the grant. KillMode and
ExecStopPost in a transient systemd unit would help cleanup but would not
prevent that access. No privileged unit or extra policy is justified here.

The playback launcher locks the local cache directory. A Linux child subreaper
monitors the controller and worker. If the controller dies it terminates and
reaps its own remaining descendants, including detached sessions, before
removing private scratch space. A short TERM grace precedes KILL. The kernel
releases namespace mounts with their last users. A hard kill of the supervisor
itself, power loss or uninterruptible I/O may leave private scratch files or
delay cleanup. No policy survives because none is added. Close surviving lab
windows, inspect your own processes with `ps -u "$USER" -o pid,ppid,comm`,
stop only verified lab processes and check `findmnt` before retrying. Do not
remove archive directories. Private leftovers under lab-cache/f12-* can be
inspected offline. Do not share them.

Before and after the supervised run compare `cat /proc/self/attr/current` and
`sysctl kernel.apparmor_restrict_unprivileged_userns kernel.unprivileged_userns_clone user.max_user_namespaces`
where available. The supervisor compares these readable values plus AppArmor
enablement at exit. An unexpected difference returns 78. Investigate with the
system owner before retrying. This check is not an audit of every loaded rule.

F05a is separate. The owner already confirmed Intel VA-API on ed46fd8,
Ubuntu 24.04.5, FFmpeg 6.1.1, render node 128, HEVC Main 1920×1080 at 30 fps,
62 frames in 2.066667 s, without CPU fallback. No new Intel test is needed.

## Repeatable window setup and failed attempts

Before each run, move Trip Viewer to the monitor showing the terminal.
Maximize it using the window manager and keep it visible, then press Enter in
the terminal. This uses regular maximization. The WebView reports available
screen size, device pixel ratio, outer size and viewport size. The lab rejects
hidden windows, DOM fullscreen, windows outside a 64 CSS pixel tolerance of
the available work area, and geometry that differs from the first accepted
setup. Monitor identity and compositor fullscreen state depend on the
operator's confirmation, especially on Wayland or with identical monitors.

The lab worker adopts and reaps its own orphaned children after each browser
session. It does not signal PIDs from a stale descendant snapshot. A failed
cleanup aborts the sequence and records the relevant process IDs and states.
The outer supervisor still owns final cleanup if the worker exits. The JSON
report records measurement and cleanup separately. Attempts use distinct
trace names. Only a completed measurement with successful cleanup is reused.
Earlier attempts are retained under previous_attempts. Driver errors may
leave a partial trace, and an abrupt system kill can leave the pending record.

The font-dirs warning can affect fonts and layout. The accessibility bus and
canberra warnings concern desktop integration and event sounds. Missing
session D-Bus can affect portals and services such as screen inhibition.
These messages are consistent with the isolated launch. They do not establish
a media fault. Keep the desktop awake and treat differences that correlate
with the launch environment as possible confounders.

## Optional comparison with 1958bf1

The two GitHub Actions runs for upstream
1958bf19a4409b70ca45fad5b601ab7d0622d02c had no downloadable artifact. Published
v0.10.0 predates that commit. If a separate build is justified, use a dedicated
clean checkout at that exact SHA. With Node, Rust, GNOME SDK 51 and Platform
51 already available, run `npm ci` and the existing
`bash flatpak/build.sh /path/to/private-build-output` in that checkout. This
creates a local release-profile Flatpak. Set F12_CANDIDATE_FLATPAK to its
absolute path and F12_CANDIDATE_SHA256 to the value from sha256sum before
launching. The launcher checks the digest and uses the same runtime and
sandbox. The operator supplies build provenance. The digest verifies the
file, while the verified checkout and build record establish the revision.
Keep the local build conditions with the reports. The additional results use
a separate label and report the full commit and bundle digest. An improvement
would show a change on the tested workload. The cause of the earlier stalls
would still require corroborating evidence.
