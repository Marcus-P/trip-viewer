# Fork consolidation and upstream adoption

See the [current project handoff](PROJECT_STATE.md#handoff-for-december-31-2026)
for verified upstream and PR status, priorities and next steps. This plan
retains the original pinned integration and acceptance records.

## Current consolidation register

@Marcus-P authorized a history-preserving integration. Codex assists
implementation and verification. The archived planning material below
retains its own scope, date and contributor attribution.

- Fork stable `da60b75237a0fa9796becbc0af7a6bf44a296d9e` (`v0.14.1`).
- Fork integration base `1d4f57a7321d47f1850e0282ebaa3550c20a1034`.
- Upstream `409bb3770900eacc0fcab1c556d430cc3b610ef6` is the verified
  default-branch head and the peeled `v0.8.0` tag. The incremental merge
  incorporates 14 commits after `3ca204ef4ee0518aa3e27189874d779d3b6bbe09`,
  the first integration's baseline.
- Merge base `01e20d6a7ba13b7b185083ca06c16f38d6f7542f`.
- Separate 0.14.2 RC5 source `7e3365f8e7ba97797bde95ce97ce29b12915e44f`,
  branch head `640345083b617a9e2401b0c0dfe378baf8990fdb`; compare after
  the core integration. Separate 0.15 RC9 source
  `c73b2ca542486148458ac0719a38a7575187502e`; staged read-only discovery
  before any writes. Relocation stays deferred.
- Fork Rules are a separate policy change, also inherited by the integration
  branch. Use `develop` and protected `main` only through separately approved
  promotion. Preserve the fork updater, package identity and release triggers.

| Audit IDs | Fork behavior and upstream baseline | Decision and verification gate |
| --- | --- | --- |
| P01–P04 | Fork direct seek, stable sync clock, channel-local recovery and audio policy. Upstream PR26 lifecycle and decoder retirement. | Combined in the first merge. Reuse its automation and test seek across clips, gaps, rapid toggles, fullscreen and audio on the updated Ubuntu candidate. |
| P05–P06 | PR28 zoom adopted upstream. Fork camera visibility, visual primary and crop/mask overlays. | Retain overlays and evaluate zoom together with transforms and source resets; verify existing layout preferences. |
| G01–G02 | Fork VIOFO lineage, upstream selected adoption (PR21) and independently extended camera readers. | Prefer current upstream readers where parity is demonstrated; inspect parking, protected clips, A129 and new camera dispatch. |
| G03–G05 | Fork parser generation 8, provenance and checkpoints; upstream PR29, generation 2 and scaled per-clip cache. | Retain the last good track and fork provenance. The v0.8.0 A410 correction invalidates affected parser results without deleting those tracks. Verify unavailable originals and progressive gaps. |
| G06–G08 | Fork route seek, timeline/chart and bookmarks; upstream speed units and adopted protected marker. | Retain fork interactions and settings; verify timebase and bookmark merges. |
| A01–A03 | Fork load/progress, metadata cache and media health; upstream new camera groups and I/O fixes. | Retain user feedback and health semantics. Review incomplete scan, renamed files and cache identity. |
| A04–A06 | Identical SQL migrations 1–13. Fork archive extras and known schema 14–17 conversion; upstream grouped Manage, verified SD import and post-PR29 merge behavior. | Mandatory data gate. Use synthetic/copy fixtures for legacy rollback, archive-only tracks, path storage, import/delete ordering and persisted extras. |
| A07 | 0.15 ancestry reuse, opened-folder chooser and saved views. | Deferred experimental functionality. Preserve history and separate read reuse from ownership, writes and relocation. |
| T01–T03 | Fork AMD/Intel/NVIDIA calibration, decoding and scaling; upstream GPU reserve and retry. | Share prepared input and decode for eligible NVIDIA pairs. Keep independently calibrated AMD, Intel, NVIDIA software-processing and CPU paths. Gate keyframe-only decode on measured source cadence. |
| T04–T06 | Stable prepared sources, SSD budget, storage stop and ETA; 0.14.2 scope and recovery remain separate. | Stage outputs separately and keep the previous completed result during rebuild. Retain cache, prefetch, and storage checks. Verify cancellation, finished-output preservation and retry scope. |
| S01–S02 | Fork settings, manual same-fork stable updater and feedback. Upstream native settings and signed updater. | Retain fork update and feedback destinations, installer selection and existing preferences. Compare new settings individually. |
| I01–I03 | Stable fork identifiers and installers; upstream Flatpak/signing/macOS release choices differ. | Fork infrastructure remains the release baseline. Flatpak and changed Mac distribution are product decisions. Verify exact version/config and upgrade metadata before promotion. |

The pinned merge covers the 54 direct conflicts found by the initial
merge-tree preview. The release workflow, package identity and npm version
metadata retain their fork values. Actual runtime behavior remains subject
to the acceptance gates below.

Upstream PR29 is merged. The [December 28 A229 Pro USB-HDD acceptance](
https://github.com/chrisl8/trip-viewer/issues/25#issuecomment-8147878102) is complete
for instrumented `2c3f4c9`. It covers progressive results, recovery and restart
reuse. Reuse the evidence until implementation changes require targeted retests.
Keep the temporary line between available sections as a separate presentation
case. The earlier 76-file benchmark remains distinct from this application test.

### Contribution order agreed in Issue #30

Original order at the first consolidation checkpoint. The [current work
register](PROJECT_STATE.md#prioritized-tasks) includes the later F02 request
and submitted or merged contributions.

1. Route click to seek through `seekTripTime`, including when the original
   files have been removed.
2. Metadata cache in a disposable file under `.tripviewer`. Keep upstream's
   primary database, attachment model and journaling unchanged.
3. AMD/Intel encoders, capability probing and fallback, including upstream's
   shared processing path. PR #31 is merged and Chris lifted his hold. Keep
   calibration, prefetch, working storage and prepared-source reuse out of
   this contribution.
4. Simple PiP with one inset and a selectable corner. The fork's layouts,
   menus and fullscreen controls stay out of this scope.
5. Discuss bookmarks in a design issue before implementation, including
   names/notes, persistence and deletion semantics.

Treat playback recovery as individual bug reports with a reproduction.
Propose other topics in short issues first. Fork-only processing optimizations
can be discussed separately when measurements justify the review. This
consolidation has no separate contribution branches or publications.

- [Chris's review priorities](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8155722266)
- [Chris's follow-up after the timelapse merge](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8157894324)
- [Marcus's confirmation](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8170027289)

## First merged integration candidate

- P01–P06 retain the fork's transport, canonical clock, health-aware camera
  recovery and layouts. Upstream lifecycle tests now run alongside the fork
  suite. The Linux native fullscreen route and paused controls still need
  hardware acceptance.
- G01–G05 use one strict per-clip decoder/cache for archival writes and retain
  tolerant playback reads. The fork's sibling choice and checkpoint resume
  remain. The generation-9 refresh rejects failed extracts and preserves
  saved tracks for missing originals. Membership is rechecked in the
  transaction that writes a track and its provenance.
- G06–G08 retain fork route seeking, timeline controls and bookmarks.
  Upstream route continuity participates in rendering; seek extrapolation
  is still limited to valid short edges.
- A01–A06 retain metadata caching and archive-scoped checks, bring in
  upstream Manage and deletion safeguards, and require the current path-ID
  rebuild before persisting a scan. Legacy conversion and archive-only
  scenarios are exercised by the native suite. Cross-version upgrade
  behavior on a copied real archive remains an acceptance gate.
- T01–T06 keep the fork's FFmpeg profiles and prepared sources. The upstream
  NVIDIA headroom gate wraps encoder launches and preserves the existing
  fallback, cleanup and progress handling. No GPU hardware retest was run.
- S01–I03 preserve the fork settings and app/update/install identity. The
  fork player settings expose upstream Linux renderer controls. No Flatpak,
  installer, macOS distribution change or release is activated.
- A07, expanded 0.14.2 timelapse recovery and RC9 archive functionality
  remain separately pinned. An installed stable application should keep
  using its original data and updater until a promotion is approved.

### Local verification of the merge

The tested application tree is merge `ca58e1eda6bfe2d990008926de1dd041cdf4ffc8`.
Its parents are the fork preparation at `0bcc817` and upstream `3ca204e`;
fork `develop` at `1d4f57a` is an ancestor. The freshness check reported
zero upstream commits missing.

- Linux x86_64 on Debian 13: locked strict Clippy, 643 Rust tests passed,
  three tests initially ignored. The separately run synthetic VIOFO FFmpeg
  test passed for all three channels and all three timelapse tiers (nine
  outputs). That is media-path evidence with generated input on this host.
- All 231 frontend tests passed, TypeScript/Vite built, and the IPC
  contract check found 69 matching calls and all 13 migrations.
- The native executable built with bundled frontend assets and opened a
  window under Xvfb with fresh XDG paths. The Cloud environment used its
  existing WebKit child-process path shim, since WebKit was unpacked into
  a local sysroot. No original archive was opened in the smoke check.
- No installer was generated and no GitHub job ran on the integration push.
  The fork updater, package configuration and main workflow compare equal
  to the pinned fork baseline. Ubuntu playback and existing-installation
  promotion remain separate checks.

## Incremental v0.8.0 integration

Only the 14 new upstream commits were reviewed for this update. The previous
consolidation and both histories remain ancestors. The fork release workflow,
updater and application identity, package lockfiles and migrations 1–13 retain
their fork contents. The earlier real Ubuntu acceptance for `ca58e1e` was
never run. It is superseded by acceptance of this candidate.

| Audit IDs | New upstream change and consolidation decision |
| --- | --- |
| G01–G05, A01–A03 | Adopt A410 SD-card detection and log-to-video alignment. Use the existing GPS invalidation path and keep archived GPS through incomplete reads. |
| A04–A06, T04 | Adopt the mixed-framerate merge remux to a common MP4 track timescale. Publish the result after success. This makes timestamp units compatible while retaining variable frame cadence. |
| T01–T03 | Reuse the fork's prepared source for an eligible same-channel 8×/16× pair. One decode feeds bounded, per-output timing/filter branches. Limit the combined path to NVENC with CUDA decode and GPU scaling and account for two encoder sessions. An ordinary shared failure returns to the existing per-tier processing and encoder fallbacks. AMD/Intel and CPU-safe processing keep their existing independent paths. |
| T04–T06 | Use keyframe-only decoding when probed cadence and span support it on the compatible decoder. Cap output timing and preserve per-window durations during concatenation. Keep calibration, memory and disk guards, cache, prefetch, cancellation, and staged output writes. Keep the existing completed render visible during rebuild. Exclude unsupported jobs from retry. |
| S01–I03 | Keep the original installer, updater and release flows. The canonical upstream CLAUDE file is retained byte for byte. The opt-in sidecar is independent of normal launches. |

Chris's throughput figures describe his setup. The synthetic timing and
mixed-framerate tests verify output properties using FFmpeg on Linux. They
do not establish a speedup or validate the hardware paths. Different audio
and video durations in a damaged source remain a separate playback case.

- [Upstream v0.8.0](https://github.com/chrisl8/trip-viewer/releases/tag/v0.8.0)
- [Upstream timelapse change](https://github.com/chrisl8/trip-viewer/pull/31)
- [Upstream mixed-framerate merge](https://github.com/chrisl8/trip-viewer/pull/32)

### Verification of the v0.8.0 candidate

Application merge `f8f123267bc2fc5e356f61de43a2f54a1205f60b` passed
locked strict Clippy and the default native suite (649 passed, five ignored).
Four of the ignored media tests were run separately using synthetic inputs:
calibration, the shared dual-output speed curves, mixed-framerate merge and
the three-camera, three-tier run (nine output files on the software path).
The shared encode failure fixture verifies that the prior output is preserved.

All 231 frontend tests and 39 CI policy tests passed. TypeScript/Vite and the
native Debug executable built successfully. IPC, documentation, release
version consistency and upstream freshness passed. The executable opened under
Xvfb with a fresh XDG profile on the Cloud Linux host. The sidecar gathered a
local JSON report from that session. A second fixture exercised the numeric
GPS/encode parsing, process sampling and exclusion of private log text.

These checks used no personal footage and generated no installers. Physical
GPU, Ubuntu archive acceptance, macOS and Windows runtime, and installed
package upgrades remain unverified for this candidate. Only dedicated branch
checkpoints are in scope. The workflow triggers do not dispatch a build or
release on those pushes.

### Ubuntu acceptance on a disposable copy

**Completed for `f8f1232`.** See the [acceptance results and deferred findings](
PROJECT_STATE.md#ubuntu-acceptance-completed). The launcher and scenarios below
record the baseline used for that run.

Use Ubuntu 24.04 with the [Linux development prerequisites](../LINUX_DEV_SETUP.md),
system FFmpeg and Python 3. Run the exact integration commit supplied with the
handoff using fresh XDG paths. The same paths are reused for restart. Select the
disposable archive copy in the app. Include one short VIOFO trip, existing
timelapses and saved GPS/bookmarks if available. Keep an untouched copy.

Run this from a normal terminal in the Ubuntu desktop session. Rerunning the
block reuses the built executable and isolated app profile. Use the same
archive copy to measure reopening and restart reuse.

```bash
bash <<'BASH'
set -euo pipefail
umask 077

tripCommit=f8f123267bc2fc5e356f61de43a2f54a1205f60b
tripRoot="$HOME/Downloads/TripViewer-acceptance-${tripCommit:0:7}"
tripSrc="$tripRoot/source"
tripProfile="$tripRoot/profile"

read -erp "Absoluter Pfad zur Archivkopie: " tripArchive </dev/tty
[[ "$tripArchive" = /* && -d "$tripArchive" ]] || {
    echo 'Bitte den absoluten Pfad zu einer vorhandenen Archivkopie angeben.'
    exit 1
}
command -v ffmpeg >/dev/null
command -v python3 >/dev/null
mkdir -p -- "$tripProfile" "$tripSrc"
if [[ ! -d "$tripSrc/.git" ]] ||
   ! git -C "$tripSrc" rev-parse --verify HEAD >/dev/null 2>&1; then
    git init -q "$tripSrc"
    git -C "$tripSrc" fetch --no-tags --depth=1 \
        https://github.com/Marcus-P/trip-viewer.git "$tripCommit"
    git -C "$tripSrc" checkout --detach FETCH_HEAD
fi
[[ "$(git -C "$tripSrc" rev-parse HEAD)" = "$tripCommit" ]]
[[ -z "$(git -C "$tripSrc" status --porcelain --untracked-files=no)" ]]
cd -- "$tripSrc"

export CARGO_TARGET_DIR="$tripRoot/target"
if [[ ! -x "$CARGO_TARGET_DIR/debug/tripviewer" ]]; then
    npm ci
    npm run build
    cargo build --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
fi

export XDG_CONFIG_HOME="$tripProfile/config"
export XDG_DATA_HOME="$tripProfile/data"
export XDG_CACHE_HOME="$tripProfile/cache"
export XDG_STATE_HOME="$tripProfile/state"
mkdir -p -- "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$XDG_STATE_HOME"
exec python3 scripts/measure-acceptance.py --commit "$tripCommit" \
    --archive "$tripArchive" --reports "$tripRoot/reports" \
    "$CARGO_TARGET_DIR/debug/tripviewer"
BASH
```

This source build uses the Debug profile. Its timings can be compared across
equivalent Debug runs. For GPU tests, set up the app to use the system FFmpeg
shown in the report.

1. Open the copy, play with multiple cameras, seek across a segment, pause
   and resume, and test fullscreen and audio. Confirm valid GPS reappears
   after restart and that a missing original in a copy retains the saved route.
2. From New & unfinished, select both 8× and 16× for one camera on a short trip
   with missing outputs. Play both results and verify end-of-trip positioning
   and GPS. If testing hardware acceleration, use automatic processing in
   FFmpeg settings and check which profiles actually ran.
3. Run an unfinished 60× output and check playback through any GPS slowdown
   and the end. Cancel a separate unfinished job and resume it. Check that
   completed files remain available and an unfinished-only retry leaves them
   unchanged. An optional explicit rebuild test belongs on the disposable copy.
4. If matching footage is available, import a copied A410 card or merge two
   clips with different frame rates. Check route alignment or playback across
   the merge boundary, respectively.
5. Close the app normally to save the JSON report and text summary. Run the
   same launcher again to check restart and collect a separate report.

The [acceptance sidecar](../scripts/measure-acceptance.py) extends the previous
opt-in GPS event protocol. It records numeric backend milestones, GPS cache/read
events, encoder and fallback events, archive phases, sampled process-group
CPU/RSS/disk I/O and GPU counters where the driver exposes them. The first
validated GPS clip time is a backend milestone. Playback visual smoothness and
synchronization remain hands-on observations. Each run also inventories the
archive copy's immediate `Timelapses` outputs by size and modification time
and probes the headers of up to 18 changed videos after closing. A matching
inventory stamp is a filesystem check, and the header probe is a format check.
The measurements do not hash or decode every output.

Sampling is every two seconds for processes and approximately every six seconds
for whole-system GPU peaks. Short-lived processes can be missed, RSS can include
shared pages, and GPU totals can include other apps. The cache state is recorded
as uncontrolled. Compare the same build profile, driver, footage, settings and
storage. The sidecar writes only local summaries and emits no recording paths,
coordinates or raw application log. It has no upload step.

## Upstream synchronization after v0.8.0

The integration merge `46317f1` incorporates the two subsequent commits
on `0f1ca1f`. Filename collisions are recognized as separate copies and
Manage adds operation confirmations. Existing renders and archived GPS
remain available if equal-time ordering changes the live trip's anchor.
The benchmark and physical acceptance remain pinned to their historical
revisions. See the [synchronization verification and freshness handoff](
PROJECT_STATE.md#follow-up-upstream-synchronization).

## Independent upstream comparison and first contribution

The stock comparison is pinned to v0.8.0,
`409bb3770900eacc0fcab1c556d430cc3b610ef6`. The external collector and
launcher are on the fork's dedicated acceptance-tools checkpoint
`7d6438ec0e1e76bfaf17d0941da27d07f8e029e2`. Its private mount namespace
exposes the existing resettable originals read-only, with benchmark DB
and outputs on the same volume under sibling scratch directories. It
runs the application as the desktop user with an independent XDG profile.
The launcher preserves the original fork DB, renders and preferences.

Use the acceptance notebook, drive and system FFmpeg from the fork run.
Select the same four-clip and 26-clip trips, wait for their GPS results, and
revisit both. Generate all three channels at 8× and 16× together and then
at 60×, without deliberate cancellation or a rebuild of existing outputs.
Play the results and check route alignment and speed changes. Close and
restart once to confirm reuse; use the same local measurement workspace.
No manual stopwatch is needed. The OS cache remains uncontrolled.

Upstream has no equivalent structured GPS cache-hit log. The collector
reports SQLite clip-cache row counts and visible progress intervals where
AT-SPI exposes the label. Those intervals, sampled process/GPU counters,
numeric FFmpeg arguments and media headers each describe a different layer.
An empty accessibility observation or an unsampled command leaves that
metric unknown. Fast GPS cache returns can fall below the polling interval.
A sampled hardware argument describes the selected FFmpeg path, and the
driver counters may be unavailable. The Intel VA-API fork run and an
upstream CPU run can be compared as end-to-end configurations. Their
difference cannot isolate the effect of shared decoding or another
individual optimization. A shared multi-output FFmpeg process, when
observed, counts once.

The private route-click candidate is
`415491f7ff06256c57c27e231c381acc27fb4102` based on that same upstream main.
The nearest drawn route edge can be clicked up to 12 screen pixels away.
The paint width stays 3 pixels. Tied crossings prefer the current
traversal. The existing timeline callback handles both source modes, using
the saved speed curve when an archived trip has no original segments.
The candidate contains six frontend files and no benchmark tooling. Its
109 frontend tests and native Linux startup smoke passed. A headless
Leaflet click harness dispatched synthetic screen clicks at 10 and 20 pixels.
It verified the hit, miss and seek targets for Original, tiered and
archive-only modes. The owner completed the original-recording checks and
approved the click tolerance. The targeted Ubuntu follow-up passed route
seeking in 8×, 16× and 60×, both with originals and in the archive-only view.
Each run reused all nine finished outputs. The identical patch is prepared on
current upstream main as `e4af3d2`. F08, the missing archive-only position
marker, also reproduces without the patch. See the [acceptance and final
verification results](PROJECT_STATE.md#upstream-v080-comparison-and-route-click-acceptance).

## After PR #33 and upstream v0.8.1

Route-click was accepted and merged into upstream. Consolidation
`2363d3b` reuses that implementation and the subsequent upstream
archive-only GPS display fix. The owner and maintainer later moved F02 ahead of
the independent disposable MP4 scan cache. See the [v0.8.1 handoff](
PROJECT_STATE.md#pr-33-merged-and-independent-metadata-cache-handoff) for the
original evidence and the updated order below.

## Issue #30 follow-up after v0.8.1

The history-preserving merge `b35f0eb` joins the fork checkpoint with upstream
`b5550fdc65b87fc51f3885ea0300d88b76c88bdc`. The updated contribution order and
test provenance are recorded in the [project state](
PROJECT_STATE.md#issue-30-follow-up-after-upstream-v081).

| Upstream change | Consolidation |
| --- | --- |
| F03 within-job progress | Reuse upstream batch progress and ETA from the fork's existing FFmpeg progress reporter. A shared decode updates both jobs as a fraction of its common output clock. Fallback resets that estimate before the independent encodes. The existing GPU labels, cache, storage guard, cancellation and staging behavior still apply. |
| F04 per-trip actions | Adopt Create, Create missing, Retry failed and Rebuild. For the fork, an already-complete selection under New & unfinished has no action. Rebuild requires explicit selection and existing output protection remains in the worker. |
| F06 archive opening | Use the upstream named opening splash. Drive it from the fork's existing serialized archive selection, which preserves detailed scan phases and rejects late results. |
| Wolf Box interrupted clips | Carry over the repair action and the default-off option for trashing an unfinished clip after a verified SD import. The existing import checks and archive schema remain in place. |

### Targeted Ubuntu commands

Use Node.js 22.12+ LTS, stable Rust, Git, curl, the Ubuntu native development
dependencies in [Linux development setup](../LINUX_DEV_SETUP.md), and ffmpeg
for the playback sidecar. Close any running test instance before relaunching.
F02 passed the [owner Ubuntu acceptance](
PROJECT_STATE.md#issue-30-follow-up-after-upstream-v081). Its command is retained
for reproducing the check. A test archive containing originals alone is
sufficient.

#### F02 playback, including restart

Keep `.tripviewer` and Timelapses in the selected original test archive. The
launcher opens an isolated view and creates separate test state.

```bash
bash <<'BASH'
set -euo pipefail
tripRev=33452d94fbe98df3b1d150196b668b565684d6b3
tripTools=c0432bf869ab61a55627d9f9ff0e34b955718b59
tripSource="$HOME/Downloads/TripViewer-F02-${tripRev:0:7}-source"
tripRepo=https://github.com/Marcus-P/trip-viewer.git
mkdir -p -- "$tripSource"
if [[ ! -d "$tripSource/.git" ]]; then
    git -C "$tripSource" init -q
    git -C "$tripSource" fetch --no-tags --depth=1 "$tripRepo" "$tripRev"
    git -C "$tripSource" switch --detach "$tripRev"
fi
test "$(git -C "$tripSource" rev-parse HEAD)" = "$tripRev"
for tripFile in start-upstream-acceptance.sh measure-acceptance.py; do
    curl -fsSL --retry 2 "https://raw.githubusercontent.com/Marcus-P/trip-viewer/$tripTools/scripts/$tripFile" -o "$tripSource/$tripFile"
done
read -r -p "Absoluter Pfad zum Testarchiv mit Originalaufnahmen: " tripArchive </dev/tty
bash "$tripSource/start-upstream-acceptance.sh" "$tripRev" "$tripSource" "$tripArchive" seek
BASH
```

Open the archive view printed by the launcher. In Original mode, pick a GPS trip
with at least two clips and multiple cameras. While paused, use the timeline
and route to seek forward and backward into the middle of other clips. Repeat
during playback with the map zoomed in. The playhead, map marker and cameras
should go directly to the target, with no brief picture or marker at the
destination clip's start. Playback should resume only if it was playing.
Try two quick seeks and an ordinary automatic segment advance. Report any
wrong frame, marker movement, change of play state or camera falling behind.
Close the app to finalize the local report. The sidecar collects operating
context and playback diagnostics; the visible frame/map check is observational.
Run the same block again to reuse the compiled binary and isolated profile.
The launcher mounts the originals read-only and uses separate scratch state.
It does not import, regenerate timelapses or need the maintainer's footage.

#### Metadata-cache benchmark

Keep `.tripviewer` and Timelapses in both original test archives on NVMe and
USB HDD. The benchmark excludes them from its test views and deletes only its
own derived metadata cache for the recreation check.

```bash
bash <<'BASH'
set -euo pipefail
tripBase=b5550fdc65b87fc51f3885ea0300d88b76c88bdc
tripCandidate=ea240f7c2dfcbad085da5c1adb75e58f66c63935
tripTools=0e3bdec7c31c0af88f90f2b262f156a65c54cfa6
tripDir="$HOME/Downloads/TripViewer-Metadata-${tripCandidate:0:7}"
tripRepo=https://github.com/Marcus-P/trip-viewer.git
mkdir -p -- "$tripDir"
git -C "$tripDir" init -q
if ! git -C "$tripDir" cat-file -e "$tripCandidate^{commit}" 2>/dev/null ||
   ! git -C "$tripDir" cat-file -e "$tripBase^{commit}" 2>/dev/null; then
    git -C "$tripDir" fetch --no-tags --depth=2 "$tripRepo" "$tripCandidate"
fi
git -C "$tripDir" merge-base --is-ancestor "$tripBase" "$tripCandidate"
for tripFile in measure-metadata-cache.py metadata_benchmark_fixture.rs; do
    curl -fsSL --retry 2 "https://raw.githubusercontent.com/Marcus-P/trip-viewer/$tripTools/scripts/$tripFile" -o "$tripDir/$tripFile"
done
read -r -p "Absoluter Pfad zum NVMe-Testarchiv: " tripNvme </dev/tty
read -r -p "Absoluter Pfad zum identischen USB-HDD-Testarchiv: " tripUsb </dev/tty
python3 "$tripDir/measure-metadata-cache.py" --repo "$tripDir" \
    --base "$tripBase" --candidate "$tripCandidate" --nvme "$tripNvme" --usb "$tripUsb"
BASH
```

Both archives are read-only to the small scanner executables. The stock and
candidate builds share a Cargo target and each scan uses an isolated cache.
No application session or timelapse generation is required. The report
distinguishes initial extraction, immediate repeat, restart and cache deletion
with actual hit/probe counts, unchanged metadata and resource measurements.
Filesystem cache state is uncontrolled. The report stays local.

## Combined upstream timelapse acceptance before F05

Baseline `b5550fdc65b87fc51f3885ea0300d88b76c88bdc` is unmodified upstream
main. Commit `ac35ff5a1ee7d312149990452d7e4f341b16ea58` implements F03, F04
and F06. Neither [PR #34](https://github.com/chrisl8/trip-viewer/pull/34)
nor [PR #35](https://github.com/chrisl8/trip-viewer/pull/35) is in this
revision. Source review compares upstream `TimelapseView.tsx`,
`utils/timelapseRun.ts` and `timelapse/{worker,ffmpeg}.rs` against the
consolidated fork `2822681`. UI descriptions below are source-verified.
The Ubuntu observations are pending.

| F03 item | Upstream | Consolidated fork |
| --- | --- | --- |
| Overall progress | UI bar and % count partial work from active jobs, with a separate completed-job count. | Same aggregate with the fork's encoder reporter. |
| Per job and long jobs | A running job contributes a fraction through FFmpeg progress. There is no separate per-job bar. A heartbeat covers library scanning. Preparation or a stream-copy step may leave the percentage unchanged. | Dedicated current-step bar when duration is measurable, with waiting/stale messages. Batch progress stays separate. |
| ETA | UI estimate from elapsed time divided by total fractional jobs processed. It displays “calculating…” during the initial threshold. | Same batch estimate plus current-step ETA when measurable. |
| Current camera and tier | UI shows the last-started job's channel and tier. A shared group may display its first job. | Same plus the camera and tier associated with the latest detailed phase event. |
| Processing phases | UI exposes library scanning, active progress and completion. Preparation and finalization have no dedicated UI states. | UI distinguishes preparing source, encoding and finalizing file when those events occur. |
| Decoder | Internal FFmpeg flags and selected pipeline only. No live decoder label. | UI shows the reported decoder profile during Encoding. |
| Scaler | Internal filter choice only. No live scaler or thread count. | UI shows reported scale backend and filter threads during Encoding. |
| Encoder | Config dialog shows NVENC capability. Worker records the completed encoder internally. No active encoder label in the progress panel. | UI shows the encoder in the current-step line. |
| Software vs. hardware / effective profile | Config and fallback diagnostics give partial information. No complete active decode/scale/encode profile in the UI. | The current-step line shows the reported decode/scale/encode combination. Runtime hardware use still requires evidence. |
| Hardware fallback | UI can show CPU fallback when a previously available GPU fails the start check, and a distinct GPU-memory wait. Shared-encode fallback is logged. | UI reports profile changes and calibration status after hardware fallback. Logs distinguish processing and encoder fallback. |
| Cancellation | Cancel remains available during the run, then a cancelled result appears. No explicit in-flight acknowledgement is shown by the Cancel button. | Same Cancel/result flow. The detailed processing line is separate from cancellation acknowledgement. |

Preparation, encoding and finalization are phases. Decoding, scaling and
encoding can work concurrently within one FFmpeg pipeline. Percentages and
step labels do not measure each of those stages separately. The fork's
per-job bar, phase-specific ETA and active profile line are candidates for
discussion after this test. None is added here.

### F04 expected scope and outputs

| Selection or action | Upstream expectation |
| --- | --- |
| Per-trip **Create** | New & unfinished and none of the applicable selected outputs is done. Runs that trip and the selected tiers/cameras only. |
| Per-trip **Create missing** | New & unfinished and only some selected outputs are done. Keeps completed outputs and runs unfinished combinations. |
| Per-trip **Rebuild** | Explicit Rebuild all, or the row action when *all* applicable selected outputs are already done even with New & unfinished selected. The row label makes replacement explicit. The fork disables the latter row action until Rebuild all is selected. |
| **Retry failed** | Only failed rows qualify. No failed row in the selection means the row action is disabled. A cancelled row returns to pending and qualifies for New & unfinished. |
| Global **Start encoding** | Applies the chosen tiers, cameras and scope across the library. Global New & unfinished still skips done rows. The test uses only the target trip's row action. |

With Rebuild, the unselected camera and other-tier controls should remain
unchanged. A successful replacement updates the selected output. A failed
upstream rebuild can remove a stale output from the isolated view. Rebuilds
therefore use writable copies only.

### Ubuntu procedure and evidence

Use an existing Ubuntu source-build toolchain (Node 22.12+, Rust, Git, curl,
Python 3, FFmpeg and [native dependencies](../LINUX_DEV_SETUP.md)).
Close all Trip Viewer instances using either original archive before starting.
Keep both original archives' `.tripviewer` and `Timelapses` folders. The
test uses the USB HDD for originals and stores the view, copied database,
selected output copies and build under Downloads on NVMe. The launcher
requires 12 GiB free on the first build and 6 GiB when the binary exists.
It copies at most three existing renders (60× Front, 60× Rear, and the
smallest eligible other-tier output when available). Interior 60× is
intentionally missing in the view. If the seed cannot find the compatible
four-clip trip with all three originals' 60× renders, the launcher stops.
The two completed jobs are both Interior 60×. Allow roughly 5–10 minutes
for encoding and observation on the test notebook, plus the first build.
Actual time depends on FFmpeg and hardware.

1. Choose **Open archive** and select the printed isolated archive. After
   confirming the picker, look for **Opening…** before the library is ready.
   The indicator may be too brief to see on a responsive run.
2. In **Timelapse**, configure `/usr/bin/ffmpeg` and select **60× only** with
   **New & unfinished**. On the four-clip test row, verify **Create** with
   Interior only, then **Create missing** with Front + Interior. Start the
   row action for **Front + Interior**. Watch whether percent moves while
   `0 / 1` is still displayed, and whether the ETA and tier/channel appear.
   Only 60× Interior should be produced, with all controls unchanged.
3. For the optional cancellation check, cancel once after progress is visible
   during that first run. Wait for the cancelled summary. Resume from the
   same row with New & unfinished. No completed output should be regenerated.
4. With Front + Interior now complete, observe **Rebuild** on that row under
   New & unfinished. Then choose **Rebuild all** and **Interior only** and
   click the row's **Rebuild**. Only 60× Interior should change. Under
   **Retry failed**, verify the row is disabled when it has no failed job.
   Do not start a global run.
5. Close the app to finalize the report. Send the JSON and a brief note about
   the opening indicator, progress before the first completion, and any
   unexpected labels, cancellation behavior or output changes.

The report is in
`~/Downloads/TripViewer-timelapse-check-b5550fd/reports/acceptance-*.json`
with a same-stem TXT summary. Jobs completed and shared fallbacks come from
allowlisted application logs. FFmpeg sampling reports command arguments and
driver counters where available, with no raw paths or command lines.
The sidecar stores initial, changed and final output snapshots with anonymous
identity, size and modification time. Short-lived changes may fall between
2 s samples. Ubuntu AT-SPI can supply periodic batch, opening, cancellation
and fallback labels when exposed, at roughly 1 s sampling plus tree traversal.
A label can be missed. These samples do not certify visual behavior or per-stage
hardware execution. Report the observations separately.

## F05 encoding and modular Ubuntu benchmark

See the [current F05 checkpoint](PROJECT_STATE.md#f05-candidate-and-benchmark-handoff)
for exact code revisions and test provenance. F05a is the independent
application candidate. The two optional experiments transform only commands
from the isolated benchmark and do not enter the application candidate.

| Profile | Decoder | Scale | Encoder | Comparison boundary |
| --- | --- | --- | --- | --- |
| A | Software | CPU | Stock libx265 CRF 26, medium | Upstream primary reference |
| B | Software | CPU, then NV12 upload | Verified AMD/Intel VA-API | Hardware encoding including upload overhead |
| C | VA-API | VA-API frame download, then CPU scale and NV12 re-upload | Same VA-API encoder | Decoding with the needed frame transfers |
| D | VA-API | `scale_vaapi` in hardware frames | Same VA-API encoder | GPU scaling and avoiding round trips |

Linux VA-API is the hardware comparison implemented by this benchmark.
Windows AMF/QSV has a production test-encode and fallback path but is
outside the Ubuntu matrix. Driver-specific format or filter failures are
recorded. The benchmark never silently runs a different profile for a
failed case, even though F05a can retry a real job on the CPU.

### Workload and quality

The same four-clip trip supplies 8× Front, 16× Interior and 60× Rear full jobs
for each profile. The Front 8×/16× shared-vs-separate check uses a short
matched-input pair. It reports separately from the isolated job timings.
The worker keeps upstream keyframe-only selection for eligible 60× windows.
Reports count FFmpeg requests for this optimization. They do not prove
decoder compliance independently. The planner uses actual source files,
GPS-derived events and speed curves. Application startup and the UI are
outside the timed workload.

Calibration uses two deterministic excerpts per camera from early and late
clips. Stream copies retain source formats, but the excerpts have not been
classified by scene motion or lighting. QP 20, 26 and 32 are tested where
the QP 26 capability trial succeeds. Up to two interpolated QPs may refine
the targets. The selected short workloads run again in forward and reverse
order. The full representative workload runs once per profile and selected
QP. One setting can serve both match series. If the short trials yield no
comparable hardware profile, the suite saves the short evidence and skips
the expensive full comparison.

The common reference uses the same software scale and timing graph with
lossless HEVC. The normal upstream libx265 output is compared against that
reference alongside every hardware output. FFprobe verifies codec, audio
absence, color descriptors, resolution, aspect ratio, frame rate, frame
count, frame timestamps and duration before scoring. The output PTS check
uses 1 ms frame tolerance and 2 ms duration tolerance. The metrics are VMAF
with model v0.6.1 when available, SSIM and PSNR. A missing VMAF uses SSIM as
an explicitly marked proxy. Per-job results show differences behind the
aggregate. The provisional targets are a frame-weighted VMAF difference of
at most one point (or an SSIM proxy difference of at most 0.005), and
aggregate size within ±5%. The final report checks these targets again on
full outputs. VMAF, SSIM and PSNR do not replace a visual review.

Matched comparisons disclose QP differences. Separate short B→C and C→D
comparisons hold QP at 26 and show quality change where measurable.
Decoding and scaling results include the frame transfers inherent in the
selected path. Command flags record attempted pipeline configuration.
System GPU busy/VRAM and per-process DRM-engine counters are supplemental
evidence when available. They do not certify every FFmpeg stage. Linux
thermal counters are sampled when exposed. The filesystem cache remains
uncontrolled. All comparable runs use one source storage configuration.

### Execution and outputs

Retain `.tripviewer` and `Timelapses` in **both** original test archives.
No manual deletion is required. Close any application using the source
database before the run. The launcher bind-mounts the selected archive
read-only in a private namespace, checks that mount, and drops privileges.
It copies only the database and any WAL into temporary planning state. It
creates short calibration excerpts and output files outside both archives.

Use the pinned launcher on Ubuntu with Git, stable Rust/Cargo, the
[Linux native build dependencies](../LINUX_DEV_SETUP.md), FFmpeg, FFprobe
and Python 3. No system packages or drivers are installed. Allow at least
24 GiB free for a new build and workload (8 GiB for restart), roughly
1–4 hours when hardware profiles are available, plus the first build.
Actual time and space depend heavily on the footage, driver and lossless
reference. Rerunning the same command reuses valid jobs and metric reports.
A new input fingerprint creates a new run directory. Each case records
status, attempts, duration, resource samples and sanitized diagnostics.

Find `report.json`, `comparison.csv`, and `report.md` under the printed
result directory. The private plans contain paths and should stay local.
Only synthetic software and shared processing have been exercised in the
development environment. Actual AMD/Intel performance and quality still
need the owner hardware run.

### Overnight follow-up

Use the original measurement build `3f59ebe` with the overnight launcher
`scripts/f05/night-launch.sh`. Keep the refreshed F05a contribution and its
verification separate. The launcher mounts both source roots read-only
and retains the original results, source recordings, database and timelapses.
New results and build files live on the NVMe. The USB-target sample writes
only to its own sibling directory on the USB filesystem.

The runner inventories earlier job, metric and encoder results, validates
workload/output receipts, then fills gaps with short calibrations. Existing
comparable outputs can be rescored without an encode. It tests a shared
8×/16× pair and, if selected by FFmpeg, compares 60× keyframe-only against
full decoding. The storage comparison uses one byte-identical clip and a
fixed pipeline for NVMe→NVMe, USB→NVMe and USB→USB. Hash validation and earlier
stages may warm the OS cache. Full new jobs run only for qualified short
settings with time remaining. Fixed-QP and matched-size/quality evidence
answer different questions. CPU↔GPU transfers and driver overhead are part of
the measured paths, with no isolated timing for transfers alone.

Allow 24 GiB free on the NVMe for a new build, 16 GiB with a verified test
binary, and 4 GiB on USB. Target a few hours with receipt reuse and allow
up to eight hours for the monitored session. Use the same command after an
interruption. The runner retains completed artifacts and writes a new
report directory per invocation. Sudo is requested at initial preparation
for the private mount namespace and optional Intel counters. Only the
optional `intel-gpu-tools` package may be installed. An inhibitor blocks
idle sleep for the duration.

Keep `private-visuals/`, plans and raw prior logs local. The shareable
outputs are `report.json`, `comparison.csv`, `report.md`, `decision.md`, and
numeric GPU/system JSONL data where available. Engine counters can be
shared by decode and encode. Missing counters or a mismatched output limit
the conclusions. Reported profiles reflect verified output and the requested
FFmpeg processing configuration, with software retry disabled in the benchmark.

## USB HDD metadata-cache reconnect

This responds to [Chris's PR #35 test request](
https://github.com/chrisl8/trip-viewer/pull/35#issuecomment-8229282966) and
adds a baseline without the cache. Use
`2370047fe01257ebb53fd40bdabaf070b53a9e77` (first parent of his merge)
and current upstream `1954156b51d96f60253d9d17f90bf076527716a8`. The
latter includes the reconnect, corrupt-cache and symlink fixes. Code diffs
between revisions are limited to the cache and scanner integration.
The feature implementations and shared database are unchanged for this test.

1. Prepare both binaries and their synthetic checks on NVMe before the
   first eject. Create the empty test view and mount targets in a new
   sibling scratch directory on the USB partition. No recordings are
   copied or read for these preparations.
2. With the drive safely ejected and physically disconnected, reconnect,
   open the drive in Ubuntu's file manager, close the file manager and
   confirm in the terminal. The benchmark checks the filesystem UUID,
   mount characteristics and the Linux disk instance when available.
3. Run the old first and immediate control scans, then build the new
   isolated cache and verify its immediate reuse. All four scans use the
   same isolated view and independent scanner processes.
4. Release the entire mount namespace and repeat the manual reconnect.
   Run the new first and immediate control scans using the cache from step 3.
   Stop if the volume, mount, view or cache is unexpected.
5. Use the English summary and JSON/CSV reports from NVMe for collaboration.
   Compare the two first scans and report the new first scan's actual
   metadata probes, cache hits and misses.

Keep `.tripviewer` and `Timelapses` in **both original archives**. The NVMe
copy of the recordings is outside this test. Source recordings are mounted
read-only and the original metadata and renders are excluded. The small
test-only cache remains in its USB sibling directory. No full cache rebuild
or deletion of existing archive data is required. Close any running Trip
Viewer and enter the command from NVMe.

Filesystem caching is uncontrolled. The file manager and the bind-mount
setup may warm metadata. UUID and disk-instance checks do not prove a
fully cold OS cache. Wall time covers the scanner call. Per-process CPU time
includes test-harness overhead. The benchmark runs the scanner without the
application UI, startup, GPS or timelapse generation. JSON, CSV, and the
Markdown summary omit private paths, hostnames, volume UUIDs and the
internal result digests. Plan roughly 8 GiB for the first local build.
Reuse verified binaries on repeated runs. Build time is separate from the
six measurements and two manual reconnect pauses.

## Historical adoption plan

**Working draft, reviewed 2026-12-15.** This is a planning document in the
Marcus-P fork, not an upstream roadmap, submitted issue or request to adopt the
whole fork. @chrisl8 chooses scope, architecture, sequence and timing. Selecting
one package does not commit anyone to the remaining packages. Requirements,
footage and hands-on acceptance come from @Marcus-P; Codex assisted source
comparison and this plan. Upstream and other contributors retain their authorship.

## Decision at a glance

| Desired result | Smallest useful route | What it does not require |
| --- | --- | --- |
| Reliable Linux startup and encoder selection | Existing PR23 and PR24 | Fork settings, extra databases or the 0.15 library |
| Better playback | Extract one coherent transport fix after diagnosing the reported audio duplication | Replacing the WebView decoder, GPS persistence or a new player framework |
| Faster repeated timelapse generation | Reuse a prepared source across tiers, then add optional local cache and bounded prefetch | Archive schema migration or the multi-archive library |
| Faster GPS preparation | First agree the requested GPS issue; separate scheduling from persistent reuse | Taking every checkpoint, bookmark and storage feature together |
| A particular UI improvement | Choose units, map controls, inspection tools or a settings change separately | All fork defaults, branding or release workflows |
| Reuse results across folder levels | A separate 0.15 design and implementation series | Adopting it to obtain the earlier performance/player fixes |

The recommended first performance contribution after the agreed reliability
sequence is prepared-source reuse. It has a concrete user benefit and can retain
the existing archive format. The most consequential architectural proposal is
the 0.15 archive collection; it belongs last and needs its own design agreement.

## Compared source and version boundaries

These are point-in-time comparisons, not promises about later upstream heads.

| Source | Pinned revision | Meaning |
| --- | --- | --- |
| Upstream `main` | `01e20d6a7ba13b7b185083ca06c16f38d6f7542f` | Application 0.3.3, shared database schema 13 |
| Chris' `viofo-support` | `c27cfa2c68968ccf45ff3ae558ee885d7db61d97` | His camera integration; 6 commits above that main |
| Fork `main` and `develop` | `da60b75237a0fa9796becbc0af7a6bf44a296d9e` | Published stable 0.14.1; shared schema 13 plus archive-local extensions |
| Fork 0.15 working source | `53e51dbd760a33e5e252bc0c18cfbacce15fcb78` | 0.15.0-rc.9, incomplete archive-management work; not stable |
| Legacy fork 0.13 | See [version scope index](../RELEASE_NOTES.md#version-scope-index) | Shared schema 17; requires a verified conversion for an upstream schema-13 reader |

Against the pinned upstream main, stable is **0 behind / 221 ahead**, with
230 changed files and +24,488/-2,984 lines. The 0.15 working source is
**0 behind / 287 ahead**, 282 files and +37,463/-3,192 lines. These totals include
documentation, tests, CI, packaging, version changes and merges. They are neither
221/287 independent features nor the amount of runtime code upstream needs.
The 0.15 total also contains the cancelled one-time relocation tooling, which is
excluded from this proposal. Recount each actual extraction against its then-current base.

The [release notes](../RELEASE_NOTES.md) retain feature origins by version;
the [project state](PROJECT_STATE.md) retains acceptance evidence. The package
numbers below identify proposed review scopes, not new release numbers or a
second implementation-status tracker.

## Architecture: retained foundation and proposed boundaries

Both projects use Tauri 2, Rust, React 19, TypeScript, Zustand and HTML video in
the system WebView. FFmpeg generates timelapses; it does not replace playback
decoding. The loopback video server, archive-relative paths, trips/segments,
manual merges, places and timelapse speed curves already exist upstream.
70mai support and another contributor's combined-channel export are not fork
inventions. PR22 remains its author's separate contribution.

```mermaid
flowchart TB
    BASE["Existing upstream: UI, WebView player, camera adapters, schema 13"]
    LIVE["Optional runtime fixes: synchronization, audio, recovery"]
    FAST["Optional generation: prepared-source reuse, cache, prefetch"]
    GPS["Optional GPS scheduling and validated reuse"]
    EXTRA["Agreed persistence for extra features"]
    LIB["Separate 0.15 proposal: owners, collection, scoped views"]
    BASE --> LIVE
    BASE --> FAST
    BASE --> GPS
    GPS -. "persistent checkpoints only" .-> EXTRA
    BASE --> LIB
    EXTRA -. "extra annotations / merge receipts" .-> LIB
```

The stable fork has substantial changes *inside* the existing player and worker
modules. Modular files alone do not prove independent cherry-picks: its player
currently imports persistent media-health and progressive-GPS APIs. Extraction
must remove those incidental dependencies without breaking the transport contract.

An important camera integration difference is already visible in
`src-tauri/src/scan/naming.rs`: the fork represents VIOFO as `Generic`, whereas
Chris' camera branch introduces explicit `Viofo` / `"viofo"`. Future packages
must extend **his** adapter and handle existing generic VIOFO records deliberately.
They must not restore the fork's older dispatch or force all cameras to VIOFO.
The current upstream database reader falls back to `Generic` for an unknown
camera-kind string; that avoids an immediate parse failure but does not preserve
new camera-specific behavior on an older application.

## Packages and dependencies

Exact sizes are supplied only for existing isolated contributions. Other scopes
are proposals; extraction, coupling and review size must be measured before a
ready-for-review claim. Keep a coherent behavioral fix together when splitting it
would create a broken intermediate state.

| Package | Benefit and source | State / dependency / review boundary |
| --- | --- | --- |
| R1 Linux startup | Host libva / WebKit DMABuf handling | [PR23](https://github.com/chrisl8/trip-viewer/pull/23), 3 files/+122; original @gubiq authorship retained. AppImage/runtime evidence already recorded. |
| R2 Usable NVENC | Real encode/decode probe, deadlines, CPU fallback | [PR24](https://github.com/chrisl8/trip-viewer/pull/24), 3 files/+216/-24; independent of R1. Focused CI and freshness passed; no physical NVIDIA certification. |
| R3 Protected indication | Existing RO/event flag visible in trip count and timeline | Main-based draft, 2 files/+10; no file protection mutation or new persistence. [Handoff](https://github.com/Marcus-P/trip-viewer/blob/706e67a9d4c47034241cd4f1b59c7e70c673d909/docs/handoff/PROTECTED_INDICATORS_PR.md). |
| R4 Playback reliability | Single audible channel, shared clock, seeks, stable fullscreen, channel-local recovery | Stable-fork source: `src/engine/SyncEngine.ts`, `VideoGrid`, `ChannelPanel`, `PlayerShell`. [Extraction proposal](https://github.com/Marcus-P/trip-viewer/blob/706e67a9d4c47034241cd4f1b59c7e70c673d909/docs/handoff/PLAYBACK_REUSE_PROPOSAL.md); not yet a ready patch or a proven fix for the latest echo. Diagnose first; keep persistence and optional audio-rate policy out. |
| T1 Prepared-source reuse | Read/prepare a camera source once for 8×/16×/60× and encoder retries | Stable 0.14.1: `timelapse/prepared_source.rs`, worker orchestration. First performance package, after agreeing its scope. Preserve job/output/curve formats. |
| T2 Local working cache | Move temporary preparation away from the archive drive; release owned temporary files | Stable 0.14.1: prepared-source/storage modules and cache setting. Depends on T1; separate minimal configuration from the full settings redesign. RAM is used through the OS file cache, not a full-video RAM allocation. |
| T3 Bounded prefetch | Prepare the next camera while encoding the current one | Stable 0.14.1: `timelapse/prefetch.rs`, storage/concurrency. Depends on T1/T2; cap workers and account for disk space before overlapping work. |
| T4 Low-space sequential fallback | Defer insufficient-space prefetch, complete current tiers, release source, then continue | 0.15 candidate refinement; do not describe it as already shipped in 0.14.1. Depends on T3; distinguish cache exhaustion from output-volume exhaustion and real I/O failures. |
| T5 Additional GPU paths | AMF, QSV, VA-API and separately experimental VideoToolbox; independently verified decode/scale profiles | Stable-fork `timelapse/ffmpeg.rs`, types and probes. Offer one backend/profile at a time on the R2 capability contract. Availability and successful encoding are distinct from playback acceleration. |
| T6 Bounded calibration | Select useful concurrency/profile using measured local capabilities | Stable 0.13 onward, retained in 0.14.1: `timelapse/calibration.rs`, `concurrency.rs`. Depends on verified profiles, not on 0.15. Opt-in/default and benchmark cost need an explicit decision. |
| T7 Progress and elapsed time | Clear phase/completion information and retained run duration | Stable-fork progress/events/UI; candidate low-space messages where applicable. Independent UI/event scope; do not claim a file-count percentage predicts remaining time. |
| G1 Progressive GPS | Selected-trip priority, bounded work, cancellation and stale-response guards | Stable-fork `gps/session.rs`, frontend state and IPC. [Discuss the requested issue first](https://github.com/Marcus-P/trip-viewer/blob/706e67a9d4c47034241cd4f1b59c7e70c673d909/docs/handoff/GPS_CACHE_ISSUE.md). Separate runtime scheduling from G2 persistence. |
| G2 Persistent GPS reuse | Rejoin valid work and reuse versioned raw segment checkpoints/provenance | Stable-fork GPS/DB modules. Requires an agreed persistence design (D1 or Chris' alternative), parser/source validation and camera fixtures; raw candidates are not automatically valid displayed points. |
| G3 Metadata reuse | Avoid probing unchanged files repeatedly | Stable-fork `metadata/cache.rs`; depends on agreed persistent storage if retained across runs. Size/mtime/version signatures can miss after copies/changes; cache is not proof of unchanged content. |
| D1 Extra-feature storage | Keep shared schema 13 while adding archive-local data | Stable 0.14 foundation: `db/extensions.rs`. A design decision, not a mandatory prerequisite for T1–T7 or R1–R4. Introduce only tables required by the selected feature. See compatibility gates below. |
| D2 Media-health persistence | Reuse fingerprinted channel-local failure evidence | Stable-fork media-health/DB modules; depends on D1 or an agreed alternative. Separate from live recovery; stale evidence must not permanently suppress playable media. |
| D3 Persistent bookmarks | Store trip-clock annotations and rebase them on merge | Stable-fork bookmarks/DB/UI; depends on agreed durable storage and old-writer policy. User data, not disposable cache. |
| U1 Units and map controls | km/h or mph, follow behavior, map seeking | Stable fork, separate UI/settings choices; retain SI internals. Changing the default from upstream mph is an explicit product decision. |
| U2 Inspection and layout | Paused zoom/pan, camera visibility, fullscreen timeline and optional overlays | Stable fork; split inspection tools from layout/editor features. Transport-sensitive changes depend on R4 invariants. |
| U3 Settings consolidation | One tabbed settings surface and immediate application | Stable fork; optional redesign. Keep FFmpeg-path validation before persistence; do not attach it to a performance fix merely to reuse the whole dialog. |
| A1 Explicit folder selection | Show and confirm the exact current folder used as archive root | 0.15 candidate chooser work; can be extracted without multi-archive storage. Check native dialogs on each platform. |
| A2 Folder navigation | Trips versus logical folder grouping | 0.15 candidate UI; a smaller single-owner view could be offered first. Full collection UI currently depends on A3; no isolated size is claimed. |
| A3 Archive collection | Discover existing child/ancestor stores and reuse their records/results without new identities | 0.15 `archive/discovery.rs`, `catalog.rs`, `stored.rs`, `reconcile.rs`, `reuse.rs`; separate design agreement. Original owners remain authoritative; writes route there. No global migration/GC merely for opening a different folder level. |
| A4 Partial-trip views | Show only members within a selected subtree, retaining owner/trip identity | 0.15 `archive/view.rs`; depends on A3. Remap GPS, bookmarks and timelapse curves correctly; forbid whole-trip edits through an incomplete view. |
| A5 Verifiable merge undo | Expose undo only where a valid receipt and unchanged post-merge state exist | 0.15 `archive/arrangements.rs`, extension receipts. Depends on durable storage/identity rules. Does not reconstruct historical merges; additive receipt-table/version handling needs review. |
| A6 Background GPS | Default-on preparation for remaining trips, current selection first | 0.15 scheduler/scoped work; builds on G1 and must cancel/isolate archive switches. Independent of an obligation to adopt A4/A5. |

VIOFO filename skew and parking-position wording remain separate optional topics
in the [bounded review menu](https://github.com/Marcus-P/trip-viewer/blob/706e67a9d4c47034241cd4f1b59c7e70c673d909/docs/UPSTREAM_REVIEW_MENU.md). Chris already accepted
representative parking locations as non-blocking; a parking marker alone does
not prove standstill or forbid realistic towing movement.

## Compatibility and breaking-change assessment

“Schema 13” addresses one format boundary. It does not certify every old-writer
round trip, semantic interpretation or camera. No intentional new incompatible
shared-schema change is proposed here.

| Boundary | Actual difference / risk | Required decision or evidence |
| --- | --- | --- |
| Legacy shared schema 17 | A real incompatibility: upstream's schema-13 reader rejects it. Stable 0.14 converts only verified legacy layouts, with a SQLite-consistent backup and retained extra data. | Keep that bridge separate from new features. Tests cover known layouts, rollback and reopening; they do not certify every released binary. Never just lower `user_version`. Already released 0.13 binaries can still apply their own migrations. |
| Archive-local extension | New archive artifact with both cache and durable user data. Stable attaches it to main, using DELETE journaling/FULL sync for cross-file integrity rather than upstream's WAL mode. | Review locking/atomicity tradeoff and extension version policy. Preserve the file when copying/backing up. Unknown future layouts must be refused safely. No simultaneous old/new-writer guarantee. |
| Older programs writing | Older readers ignore extra tables and do not run the new TEMP triggers. On reopening, extension cleanup can remove orphaned trip-bound data after IDs disappear. | Distinguish an intentional deletion from re-identification/regrouping. Test old scans, merges, edits and deletes with bookmarks/places/GPS/jobs, not merely opening the same DB. Schema readability alone is insufficient. |
| Camera representation and grouping | Generic VIOFO in the fork versus explicit Viofo in Chris' branch; parking splits and pairing can affect grouping, IDs and cache keys. | Preserve Chris' adapter, existing model dispatch and manual groups. Test legacy generic records and new explicit VIOFO records. No broad regrouping migration by default. |
| GPS filtering and timing | Changed shared validation/stitching can alter legitimate tracks without changing their serialized field format. Existing non-VIOFO decoder files are unchanged in the stable comparison, but their shared pipeline can still behave differently. | Model-specific fixtures, sparse/no-fix/parking/time-compression cases and a real-camera sample where available. Do not equate time-conflict discards with geographic outliers. |
| Player behavior | New seek/recovery/audio ownership affects all channels/models. The fork's muting outside Original/1× is a separate behavior choice. | Validate seeks, pause, fullscreen, source/rate switches, missing cameras and audio ownership. The latest doubled audio is unresolved; visual synchronization does not diagnose its cause. |
| Machine preferences | Extra JSON/localStorage fields are additive for reading, but an older writer can drop unknown fields. Stable applications currently share the Tauri identifier. | Test preference round trips and isolate optional trials. Do not casually change application identity or promise that new settings survive an old writer. |
| GPU/output compatibility | Driver/API/codec limits differ across machines; a working encoder does not establish a working decoder or scale path. | Positive hardware tests where available plus bounded negative/fallback tests. Retain output/job/curve contracts. No universal cross-platform acceleration promise. |
| 0.15 ownership and views | One selected archive becomes a collection of separately owned stores and partial views. Path checks are stricter; write targets and view clocks become explicit. | Resolve path/ownership blockers before promotion; test nested/overlapping stores, removable drives and read-only views. This is the largest conceptual change and optional. |
| Frontend/native IPC | Progressive GPS, collection views and progress events change internal APIs. | Deliver matching frontend/native code together; do not mix binaries/UI from different revisions. Internal API change is not automatically an archive format break. |
| Fork distribution | Versions, updater destinations/trust, feedback routing, statistics and release workflows differ. | Keep fork release/branding/agent policy out of upstream feature patches. Chris retains upstream release decisions. |

**Known 0.15 limitation:** a retained external/missing source reference currently
triggers strict owner-path reconciliation checks and can block otherwise valid
work. The latest relocation attempt did not establish a clean full-library
round trip. Fix the general policy and verify it before calling A3 ready; do not
restart the cancelled one-time relocation merely to complete this plan.

Cross-drive copy-back reconciliation, arbitrary conflicting edits and photo
association/browsing are not established finished capabilities. Docker/NAS is
parked. None is included as a prerequisite or an implemented upstream offering.

## Validation and contribution workflow

1. **Agree one outcome.** Continue the requested Linux → NVENC → playback
   reliability order. R3 can remain a tiny independent offer. Afterwards offer
   T1 first if encoding performance is wanted. Discuss GPS persistence before
   implementing a new upstream storage choice. No batch of unsolicited issues.
2. **Extract from current upstream.** Refresh main and Chris' camera integration;
   branch `contrib/<one-scope>` from the resulting upstream base. Preserve original
   authorship and notices; use upstream layout/comments/module patterns. Never
   merge 221 fork commits wholesale or replace his camera implementation.
   Keep stable fork features available while extracting; no destructive pruning.
3. **Record the actual review contract.** Each PR explains trigger, resulting
   behavior, files/line count, dependencies, persistence/default changes and
   bounded evidence. One coherent worker/transport change may need several files;
   a nominal line budget must not create broken intermediate commits. Measure
   before promising a size or schedule. Do not include fork-only CI to make a
   feature appear independent.
4. **Use representative checks.** Camera fixtures cover Wolf Box, Thinkware
   (current GPS support remains absent), Miltona, 70mai, Generic and VIOFO;
   include normal/RO/parking, missing channels, sparse timestamps and supported
   filename shapes. Shared player changes need 1/2/3/4-channel synthetic cases,
   source/rate/seek/fullscreen transitions and selected real-device acceptance.
   Actual A229 Pro Ubuntu/Windows evidence is not certification of every model;
   A129 acceptance on an earlier branch is not fresh acceptance of Chris' branch.
5. **Prove persistence separately.** Use disposable fixtures for old reader →
   candidate → old reader and old-writer edits, including places, tags, manual
   grouping, GPS, output jobs and extension annotations. Test known legacy
   conversion/backups, missing/unknown layouts and interruption safety. Original
   media stays unchanged. A missing/invalid cache can require lazy recalculation;
   no universal zero-recalculation promise.
6. **Measure performance proportionately.** Compare cold/warm opens, source
   preparation across tiers, bytes read/written, elapsed time, peak memory and
   cache capacity on the same small representative input. Separate CPU fallback
   from real GPU acceptance. Reuse accepted tests when relevant code is unchanged.
   Linux bundling/playback changes require the AppImage gate; documentation does not.
7. **Keep integration reversible.** Fork `develop` remains integration, `main`
   remains owner-approved stable releases. Upstream chooses any subset and its
   own version numbers. Rebase future extractions deliberately after upstream
   moves; do not force-push/rewrite current PR23/PR24 or send more reminders as a
   side effect of this plan. Document each accepted feature in release notes.

This document adds no application code, new database migration, release or
upstream notification. For a first selection, choose one row from the decision
table; the corresponding package defines the next bounded extraction.
