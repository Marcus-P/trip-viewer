# Trip Viewer project state

Current hand-off for the Marcus-P fork of [chrisl8/trip-viewer](https://github.com/chrisl8/trip-viewer).
Preserve upstream authorship, logos/icons, MIT/dependency notices and original
media. The [documentation index](README.md) is the entry point; the
[prior development record](history/PROJECT_STATE-before-doc-refresh.md) retains
the debugging and earlier acceptance history.

## Handoff for December 31, 2026

This is the active work register for the fork. The priorities follow the
owner's A139 task summary. Dated records below retain their own revision,
observations and acceptance scope.

### Verified repository and contribution status

- Upstream's published release **v0.9.1** resolves to `16f9aaadc5a7581d90b35fb7521d484e0e24f1ae`.
  Upstream `main` is `1680fbef9f349ceea5fa55868ed395cb26f83772`. [Releases](https://github.com/chrisl8/trip-viewer/releases/tag/v0.9.1)
- The fork's published release is **v0.14.1**. Its `main` is `da60b75`,
  `develop` is `1d4f57a`, and the consolidation checkpoint is
  `adc06cb`. The last integrated upstream ancestor is `b5550fd`.
  Upstream has 28 subsequent commits outside that ancestry. This
  documentation branch records the drift and leaves the runtime integration
  as a follow-up. The canonical upstream instructions have advanced and
  should be refreshed with the next runtime integration.
- **Merged upstream:** [PR #33](https://github.com/chrisl8/trip-viewer/pull/33)
  route-click seeking, [PR #34](https://github.com/chrisl8/trip-viewer/pull/34)
  F02 cross-segment seeking, and [PR #35](https://github.com/chrisl8/trip-viewer/pull/35)
  metadata cache. The F08 archive-only GPS fix is already in the consolidation
  history via upstream `8a05d01`.
- **Contribution submitted:** F05a is [PR #46](https://github.com/chrisl8/trip-viewer/pull/46),
  open for review on `e1b80db41e7864845b51ac9d24fe4b139d229856`.
  The frontend, Windows Rust and Ubuntu Rust checks are green. Its
  [physical Intel functional acceptance](#physical-intel-acceptance-of-f05a)
  is complete.
- **Feedback published:** the owner reported v0.9.1 playback findings in
  [Issue #30](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8256504552)
  and the USB reconnect evidence in
  [PR #35](https://github.com/chrisl8/trip-viewer/pull/35#issuecomment-8238392021).
  Both messages are already posted. [Issue #45](https://github.com/chrisl8/trip-viewer/issues/45)
  is open for architecture discussion, with no maintainer response recorded
  at this checkpoint.
- **Older contributions reconciled:** PRs #16, #20 and #21 are closed.
  The VIOFO camera subset of #21 was adopted as `525ed0b`. Earlier requests
  to wait for #20 or #21 review are historical. The related targeted
  #26 (playback starts), #28 (paused zoom) and #29 (archived GPS) merged
  separately. [PR #20 closure](https://github.com/chrisl8/trip-viewer/pull/20#issuecomment-8041601014)
  · [PR #21 closure and adoption](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-8041600096)

### Prioritized tasks

| Priority | Task | Current status and next evidence |
| --- | --- | --- |
| 1 | F12 Ubuntu playback and synchronization | Compare upstream v0.9.1 and the fork using the published observations. On the owner system the Flatpak showed intermittent Front stalls and 8×/16× synchronization and GPS-clock problems. Its 60× mode was untested. The AppImage also logged GLib/GIO compatibility errors. Establish a controlled reproduction and regression boundary with Chris. The introducing commit and cause remain unknown. [Issue #30 evidence](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8256504552) |
| 1 | Playback transport architecture | Follow Issue #45. Trace competing seek, pause, recovery and clock updates against the fork's transport intent, generation tracking and barriers. Interacting operations are a hypothesis. A coordinator or separate backend remains a design decision. [Issue #45](https://github.com/chrisl8/trip-viewer/issues/45) |
| 1 | Fork consolidation | Integrate the current upstream runtime separately with history and fork behavior preserved. Keep archive compatibility, stored tracks, completed timelapses, settings, release identity and camera support as acceptance gates. [Preservation register](UPSTREAM_ADOPTION_PLAN.md#current-consolidation-register) |
| 1 | F01 initial audio | If it recurs, capture the app's initial volume and mute state before changing it. The accepted F02 build had audible audio on first play. The earlier cause remains unknown. |
| 1 | F02 integrated fork acceptance | Verify direct seeks across boundaries after runtime integration. The standalone F02 candidate passed all 11 owner steps and merged upstream. Reuse that evidence for the standalone candidate. |
| 2 | F05a review and remaining hardware | Respond to concrete PR #46 feedback. Seek physical AMD, NVIDIA and native Windows acceptance when available. Keep the existing Intel pass and successful Windows CI distinct from those pending checks. |
| 2 | F07, picture-in-picture and bookmarks | Prepare F07 map following independently with manual dragging and zoom respected. Keep simple one-inset picture-in-picture separate. Discuss bookmark naming, persistence and deletion semantics with Chris before implementation. [Contribution discussion](https://github.com/chrisl8/trip-viewer/issues/30) |
| 3 | F03a and F03b | Keep detailed progress and processing history as separate proposals. Existing percentage progress was observed. [Proposal details](#separate-f03-progress-proposals) |
| 3 | F05b and F05c | Keep hardware decoding and GPU scaling experimental. F05b reduced CPU time and increased wall time versus B in the focused trial. F05c hit an unresolved filter error. |
| 3 | AMD/Intel Shared Decode and Keyframe60 | Verify equivalent frames, timing and duration before evaluating speed. The Shared Decode trial differed at 16×, and Keyframe60 differed in frame count and duration. [Historical measurements](F05A_UPSTREAM_PR.md#separate-experiments) |
| 3 | Output quality controls | Design understandable quality choices and file-size consequences. Keep them separate from encoder enablement and the unmatched performance trials. |
| 4 | F04 rebuild and cancellation | Create missing and scope selection passed in the prior test. Actual replacement on rebuild and retention of an existing output on cancel still need targeted acceptance. |
| 4 | F06 opening feedback | Archive-switch feedback was seen in v0.9.1. Immediate feedback after folder confirmation has no separate confirmation, and one AppImage startup had a delay. Keep startup and archive switching distinct. |
| 4 | F09 and F10 | Closed for the reported Ubuntu v0.9.1 scenario. The owner confirmed a single folder picker, retained main-window size and the folder picker opening on the app's monitor. Retain the evidence for integration checks. |
| 4 | F11 natural segment transitions | Improved upstream with last-frame hold. The owner still observed a brief black or frozen interval on the v0.9.1 Flatpak. Track this symptom alongside F12 and preserve its separate acceptance criterion. |
| 4 | Technical and compatibility maintenance | Review the mixed static/dynamic `archive.ts` warning, Vite bundle size, Cargo artifacts and safe `cargo-sweep` setup, `NO_STRIP` release behavior, targeted dependency review, and camera/codec/OS coverage as affected work is prepared. |
| 4 | Deferred product ideas | Keep audio-source selection, mirror views and clip/snapshot/GPS exports as ideas. Archive relocation and 0.15 ancestry reuse remain separate deferred decisions. [Preservation register](UPSTREAM_ADOPTION_PLAN.md#current-consolidation-register) |

### Additional evidence gaps and decisions

- **Archive migration and retained fork features.** The schema-13 conversion
  has automated rollback and data-retention evidence. A practical archive
  round trip with the integrated fork, including bookmarks and extras, remains
  unconfirmed. Keep old warm-open, settings and parking/RO observations as
  targeted checks when the relevant code changes or a symptom recurs. The
  USB reconnect benchmark covered scanner behavior and cannot close the
  full-app warm-open question. [Schema compatibility](#schema-compatibility-included-in-014-test-candidate)
- **Camera tracking.** The upstream camera requests that remain open are
  compatibility references. They do not establish new commitments for the
  fork. Retain the distinct published evidence for 70mai A410 even though
  its [tracking issue](https://github.com/chrisl8/trip-viewer/issues/11)
  remains open. [Upstream issues](https://github.com/chrisl8/trip-viewer/issues)
- **Approval and priority.** The transport diagnosis precedes a coordinator
  or backend decision. Release, merge, distribution and design choices remain
  separate from this work register. Additional evidence gaps inherit their
  related task's priority.

### Recommended next action

Start F12 with a source and evidence comparison of the exact tested upstream
and fork versions. Use the existing fork diagnostics to map transport
initiators and shared-clock changes on one reproducible Original-to-8×
transition. Keep the Flatpak comparison and AppImage compatibility symptoms
separate. Use the trace to prepare the smallest diagnostic or follow-up for
Chris in Issue #45, subject to owner approval before publication.

## Current consolidation

The sections that follow record successive integration checkpoints. The
[December 31 handoff](#handoff-for-december-31-2026) carries current status.

The owner selected a history-preserving integration from fork `develop`
`1d4f57a7321d47f1850e0282ebaa3550c20a1034` and Upstream `main`
`3ca204ef4ee0518aa3e27189874d779d3b6bbe09`. The [consolidation register](
UPSTREAM_ADOPTION_PLAN.md#current-consolidation-register) pins sources, carry-over
requirements and verification gates. See its current section before following
historical implementation directions below.

WP0 pins the baseline and separates permanent rule changes from application
work. The policy branch retains canonical upstream CLAUDE content byte for byte
and adds owner-defined portability and GitHub Actions rules. Dedicated branch
pushes preserve checkpoints. Existing workflows only publish on a push to
`main`; branch checkpoints do not dispatch tests or packages. No version
or stable promotion is proposed at this checkpoint.

WP1 resolves the pinned merge on the integration working branch.
The merge keeps fork distribution identity and release workflows. It adopts
upstream camera formats, progressive per-clip reads, Manage/delete coverage
and Linux renderer configuration, with fork layout, direct seek and archive
extensions on top. See the [integration notes](
UPSTREAM_ADOPTION_PLAN.md#first-merged-integration-candidate).

The consolidation uses GPS parser generation 9, which leaves both previous
generations readable while requiring a fresh complete decode before they
count as current. Failed reads leave the previous trip GPS untouched. A
mixed trip can preview newly read sections while its persisted route stays
intact until every source is available. The archive data format is still
schema 13 plus the existing fork extensions.

The dedicated integration branch now also integrates upstream v0.8.0 at
`409bb3770900eacc0fcab1c556d430cc3b610ef6`. See the [incremental register](
UPSTREAM_ADOPTION_PLAN.md#incremental-v080-integration) for the shared
timelapse decode, guarded keyframe-only path, mixed-framerate merge, A410 and
preservation decisions. The [contribution order](
UPSTREAM_ADOPTION_PLAN.md#contribution-order-agreed-in-issue-30) follows Issue #30.
None of those separate contributions was started in this update.

### Issue #30 follow-up after upstream v0.8.1

The maintainer put **F02 first**, then the disposable metadata cache, AMD/Intel
encoding, picture-in-picture and a bookmarks design discussion. F07 is accepted
as a separate small contribution whenever convenient. The map must respect
manual dragging and zooming. AMD/Intel must cover shared-decode fallback and
compare output quality and file size alongside speed. The earlier approximately
2.03 GB versus 986 MB was across different encoding configurations. It does not
establish a quality or encoder efficiency result. See the [priority decision](
https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8206649318) and the
[correction about per-trip actions and shipped fixes](
https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8206899617).

Integration merge `b35f0eb` incorporates `ac35ff5`, `9b938e8` and `b5550fd`.
[F03, F04, F06 and preservation decisions](UPSTREAM_ADOPTION_PLAN.md#issue-30-follow-up-after-v081)
are in the existing register. The fork's earlier live acceptance and comparison
remain attributed to their original revisions. The refreshed tree passed
240 frontend tests, TypeScript/Vite, 672 Rust tests (seven ignored), strict
Clippy, 72 IPC contracts, 13 registered migrations and documentation checks.
The owner policy commit carries the existing Safety–Production Trade-off
wording into the consolidation branch. Upstream CLAUDE is byte-identical to
`b5550fd`.

F02 candidate `33452d94fbe98df3b1d150196b668b565684d6b3` is based directly on
upstream `b5550fdc65b87fc51f3885ea0300d88b76c88bdc`. It adapts the fork's
`1c952b7` metadata-ready positioning to Original playback across a segment
boundary. The destination clock and segment are published together. Each
available channel seeks when its new metadata is ready, and is revealed only
after the requested frame is ready. Initial segment positioning runs before
the sync clock and autoplay start. Tiered-file seeks are outside this change.
119 frontend tests, TypeScript/Vite and the Linux desktop build passed. A
Chromium harness verified that both synthetic channels initialized at 1.36
seconds without an intervening clock update. The maintainer's footage fixture
was unavailable in this workspace, and the cloud WebKit smoke was inconclusive.

**Owner Ubuntu acceptance passed all eleven steps on the exact candidate.**
Trip Viewer 0.8.1 ran on Ubuntu 24.04.5 LTS (kernel 6.8.0-163-generic) with an
Intel Core i5-10210U, eight logical CPUs and integrated Intel graphics. The
two-segment, three-camera Original trip ran for 5:21 with a boundary at 3:00.
Timeline seeks in either direction (F02.1–F02.4), route seeks in either
direction (F02.5–F02.8), and consecutive cross-segment seeks (F02.9–F02.10)
passed paused and playing. The owner observed that the three cameras and GPS
marker went directly to the target, kept their alignment and preserved play
state. Automatic advance worked (F02.11), with the separate F11 observation
below. No repeated Ubuntu acceptance is required for the unchanged candidate.

The owner supplied a summary of the local sidecar reports. It records the
tested SHA, exit status 0, session duration 1,075.49 s, peak process-tree RSS
1,092,988,928 bytes, two GPS clip-cache rows at the end, and zero completed
encodes, new or changed timelapses, or missing outputs. The original reports
were not available in this checkout. ext4/NVMe identifies the isolated view
and app state. The original recordings came from the mechanical USB HDD
through read-only mounts. Visual seek and GPS observations were manual. The
sidecar did not independently verify them.

The pre-test inventories for the two original archives agreed on directory
structure, names and file sizes (9 directories, 205 files, 85,553,114,853 bytes,
zero differing entries). File contents were not compared byte for byte. Both
archives already contained Trip Viewer state and three rendered camera outputs
for a merged four-segment trip. No changes were intended during the isolated
test. No post-test inventory was independently checked. Retain the original
archives and use scratch state for benchmark cache deletion.

Metadata-cache candidate `ea240f7c2dfcbad085da5c1adb75e58f66c63935` is based
directly on the same upstream revision and remains separate from F02. Git
range-diff confirms an identical cache patch. The scanner still classifies
failed probes and detects upstream's repairable unfinished clips; the cache
stores only successful probes. Strict Clippy and 97 metadata, scanner and
repair tests passed (two upstream repair tests ignored). The existing harness
`0e3bdec7c31c0af88f90f2b262f156a65c54cfa6` built both refreshed revisions and
verified identical synthetic outputs, changed-source replacement, a reused
probe in-process and after restart, and a fresh probe after cache deletion.
The physical NVMe and USB measurements are recorded in the later section below.

**Separate observations from the F02 checkpoint.** The [current task register](#prioritized-tasks) records the later Ubuntu v0.9.1 results.

- **F01 — initial audio.** In the earlier isolated Ubuntu source build, the
  owner recovered sound via Toggle Media Controls. On the first playback of
  the accepted F02 build audio was immediately audible without adjustment.
  The original control level, mute state and cause remain unknown. Quick
  Settings displayed general volume only. That leaves the per-app reading in
  the full Sound settings unverified. Keep the zero-volume stream from a
  different build and session separate.
- **F09 — overlapping folder pickers.** Repeated Open archive activation
  opened at least four dialogs that had to be dismissed individually. A
  single physical click was not isolated from potential button bounce.
  Upstream `TripLoader.tsx` awaits `pickFolder()` before entering the loading
  state and has no picker-active guard. F02 does not change this path.
- **F10 — window geometry.** The owner repeatedly had to resize and move a
  window spanning two monitors. Upstream already restores saved window state
  and fits the window at startup. F02 changes neither. Persistence with the
  same profile and the cause on that monitor setup remain unverified.
- **F11 — natural clip advance.** All three panels briefly went black before
  natural playback resumed. The F02 visibility mask is scoped to a pending
  Original seek. Upstream already replaces clip sources during auto-advance.
  Source inspection alone does not establish whether the same blackout
  occurs on the unchanged upstream build.

Strict local freshness passed for consolidation and both candidates. The fork's
manual checks passed for [F02](https://github.com/Marcus-P/trip-viewer/actions/runs/52731302821)
and the [metadata cache](https://github.com/Marcus-P/trip-viewer/actions/runs/52730965185).
These compared ancestry only and generated no packages or test artifacts.
GitHub exposes the successful workflow step. Its downloadable log is blocked
in this workspace, so the exact tested SHAs are backed separately by the local
strict check and the verified fork branch heads.

On acceptance handoff, upstream was still `b5550fd`. The two exact remote
candidate heads were unchanged, so their successful manual CI checks remain
applicable. F02 is prepared for owner approval before submission. The
[metadata-cache measurement](UPSTREAM_ADOPTION_PLAN.md#metadata-cache-benchmark)
uses the same pinned upstream and candidate. No upstream submission, protected
merge or release follows from this checkpoint.

### Upstream merged PR #34 and #35 and requested a USB reconnect test

[F02 PR #34](https://github.com/chrisl8/trip-viewer/pull/34) merged as
`3f571775d21e1614e088c454306b6b6cc150eb51`. The
[metadata-cache PR #35](https://github.com/chrisl8/trip-viewer/pull/35)
merged as `b6abf3c8f1effb93b8abd32efef66e235a449cfc`.
Chris followed it with `e17af533ec0deb8e97d4f3ad60d532c28e30fd59`
(drive reconnection and damaged cache recovery) and
`1954156b51d96f60253d9d17f90bf076527716a8` (symbolic archive paths).
The latter is the verified upstream main for this checkpoint. Chris asked
to time the first USB-HDD scan after reconnect with an existing cache.
See the [request](https://github.com/chrisl8/trip-viewer/pull/35#issuecomment-8229282966).

The new benchmark adds a no-cache control at
`2370047fe01257ebb53fd40bdabaf070b53a9e77`, the first parent of the
PR #35 merge. The tree comparison with `1954156` is limited to the metadata
cache, its scanner integration and upstream documentation. Four scans run
under the first mount and two under the second. Both versions use the
same USB test view. Only the new version writes its disposable state into
a separate scratch directory on the USB filesystem. Original recordings,
archive databases and completed timelapses stay protected. See the
[benchmark protocol](UPSTREAM_ADOPTION_PLAN.md#usb-hdd-metadata-cache-reconnect).

Tooling `abba385ca4215a3f059b7c20440cf3bfd8b5199f` builds and instruments both
pinned scanners in disposable snapshots. Synthetic runs passed all six
scanner processes, including cache counters and full scan-result equality.
Upstream corruption and symbolic-path tests passed. Mocked mounts verified
read-only checks and protection of authoritative paths. Unit checks also
covered filesystem identity mismatch, kernel disk-instance changes and
report redaction. The owner subsequently completed both physical USB-HDD
reconnections. The first uncached scan took 6,396.013 ms and the first scan
with a populated metadata cache took 787.981 ms (8.12× observed and 91.9%
less CPU time). The cached scan recorded 191/191 hits and zero MP4 metadata
probes. All six scan results matched in the tested scope with zero errors.
NTFS used `ntfs3`. Filesystem identity and changed kernel device instances
confirmed both reconnections. The OS cache was uncontrolled. The raw local
reports are retained by the owner. No additional reconnect run is needed.
The consolidation runtime and F05 work were outside this
tooling-and-documentation checkpoint. Upstream code and instructions were
read at the pinned revision without changing the existing fork runtime.

### PR #34 and #35 submission and the upstream timelapse acceptance

Historical status before the merges above.


[F02 PR #34](https://github.com/chrisl8/trip-viewer/pull/34), head `33452d9`,
and [metadata-cache PR #35](https://github.com/chrisl8/trip-viewer/pull/35),
head `ea240f7`, are open, out of draft, and unmerged. F02 remains first in
the agreed merge order. The owner posted the
[F01 follow-up](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8217888941)
and the [F02 result and separate findings](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8219065551).
The F01 follow-up clarified that the original volume control showed zero,
with no mute indication noticed. Ubuntu's full per-app Sound settings were
not checked in that session.

The owner completed the [metadata benchmark](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8219469102)
on 7 trips, 76 segments and 191 uncached metadata probes. The scanner
comparison used upstream `b5550fdc65b87fc51f3885ea0300d88b76c88bdc` and
the candidate `ea240f7c2dfcbad085da5c1adb75e58f66c63935`.

| Storage | Repeated scan, upstream vs. cache | Restart, upstream vs. cache | CPU time reduction after restart |
| --- | --- | --- | --- |
| NVMe | 42.816446 ms vs. 7.801167 ms | 46.061467 ms vs. 7.900062 ms | 94.5% |
| USB HDD | 63.651196 ms vs. 17.514462 ms | 66.891356 ms vs. 7.435317 ms | 96.2% |

Both drives recorded 191/191 hits and zero repeated probes on the repeated
scan and after process restart. Deleting the isolated cache returned the
probe count to 191. The compared metadata, trip and segment counts matched
with zero scan errors. The cache occupied 60–64 KiB. The synthetic source
replacement check passed. The OS file cache was uncontrolled, so the initial
USB HDD result (5.71 s vs. 0.26 s) cannot be attributed to the metadata
cache. These are isolated scanner timings. Application startup was outside
the timed workload.

The [combined upstream F03/F04/F06 acceptance](
UPSTREAM_ADOPTION_PLAN.md#combined-upstream-timelapse-acceptance-before-f05)
ran on unchanged upstream `b5550fdc65b87fc51f3885ea0300d88b76c88bdc`.
F03 advanced through 14%, 54%, 86% and 96% while the counter remained at
0/1. ETA improved during processing. F04 Create missing produced only
60× Interior, with the three existing controls retaining their sizes and
mtimes. The owner checked Rebuild selection and labels. Actual replacement
and the optional cancellation were outside the completed run. F06 showed
archive preparation and library loading. Immediate Opening feedback just
after folder confirmation was not independently verified.

The 60× Interior libx265 job took 117.8 s. The output was 20,934,770 bytes,
14.3 s and 432 frames. Source recordings were on USB HDD, writable output on
NVMe, and the session exited with status 0. See the [published Issue #30
follow-up](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8227607694).

### F05 candidate and benchmark handoff

The maintainer's [encoding scope](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8157894324)
covers test encoding and fallback, including shared 8×/16×. The
[follow-up](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8206649318)
also asks for output quality and size. This F05 checkpoint is based on
`b5550fd`; the later PR #34 and #35 merges are recorded above. F05 does not
depend on either contribution.

- **F05a** `3f59ebe3a60054ecbec368c83fd175a2fb7febfc` adapts Marcus-P's
  `296b484` VA-API/AMF and `705d35a` Intel Quick Sync work. Linux VA-API
  encodes on verified AMD/Intel render nodes. Windows candidates use AMF
  or QSV after a finite test encode. New paths use software decode and
  scaling. Existing NVIDIA preference and its decode/scale path stay intact.
  Shared 8×/16× can use the new encoders. When a shared run fails, upstream's
  individual path retries each job, and a failed new hardware encode retries
  that job with libx265. Cancellation skips retry. Completion records the
  actual successful encoder. The defaults use one worker on new GPU paths.
- **F05b** `c3c449854cd8e3e76032e99bf820405b982b3a46` offers experimental
  Linux VA-API decoding as a benchmark-only FFmpeg command transformation
  with an explicit download for CPU scale.
- **F05c** `60efde7fdd56d22408cd12fd27c7057a99e9eef3` builds on F05b and
  keeps eligible frames on VA-API surfaces through GPU scale and encode.
  Both experiments are reviewable outside the F05a source diff and await
  measurements and agreement on upstream scope.
- **Tooling** `4e9fb1d49e0e2bf6d19bbedb750181a3d7dc783c` invokes the actual
  production timelapse planner and FFmpeg functions through a disposable
  Rust test build. Calibration, metrics, and optional experiments live
  entirely in the benchmark. See the [F05 benchmark procedure](
  UPSTREAM_ADOPTION_PLAN.md#f05-encoding-and-modular-ubuntu-benchmark).

F05a passed 147 focused Rust tests (four ignored), strict Clippy and 117
frontend tests plus TypeScript/Vite. The mocked encoder test verified
job-level libx265 retry and cancellation. The synthetic benchmark used real
FFmpeg to verify three-camera job planning, software/lossless comparison,
SSIM/PSNR, successful-result reuse, and the shared two-output pipeline.
A/B/C/D command transformations and matching logic also passed static and
focused checks. No accessible AMD/Intel render device was available for
practical verification in the development environment. The owner benchmark
and Windows hardware checks remain open. No upstream submission is proposed.

The owner measured 1497.440 s (A), 691.594 s (B), and 850.083 s (C) in the
full quality-series runs using `3f59ebe`. D did not complete successfully.
Quality and size equivalence were not established. The times are preliminary
processing measurements. See the [Issue #30 interim report](
https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8238116194).

F05a was independently refreshed as
`745b2d6d286c7b84255cd3a5a3adaf731646ef62` on upstream
`1954156b51d96f60253d9d17f90bf076527716a8`. Git range-diff verified the
same source patch, including the test encode and software retry.
The freshness script reported zero upstream drift. This candidate passed
147 focused Rust tests (four ignored), strict Clippy, 121 frontend tests,
and the TypeScript/Vite build. F05b and F05c remain outside the candidate.

The [overnight protocol](UPSTREAM_ADOPTION_PLAN.md#overnight-follow-up)
is pinned to tooling `d5faccea1b14cafa768df9a5ea166ddaab5339b9` and measures
the original `3f59ebe` workload. It reuses provable local results and records
which measurements are new. Receipt and privacy tests, Bash syntax and a
real FFmpeg synthetic media/visual/report test passed. The owner run is
still required for Intel telemetry, storage effects and practical quality
and size evidence. No private diagnostic data was retrieved or committed.

### F05a handoff on upstream 0.9.1

`work/upstream-hardware-encode-final` contains the focused candidate
`e1b80db41e7864845b51ac9d24fe4b139d229856` on
`1680fbef9f349ceea5fa55868ed395cb26f83772`. This replaces the earlier
`745b2d6` handoff. The base includes upstream's GM Surround Vision
import and four-camera coverage, safer unreadable-file import handling
and playback changes. The contribution's eight-file diff introduces
verified AMD/Intel encoders and job-local software retry. It leaves
Shared Decode scheduling NVIDIA-only and retains upstream timing and
coverage policy. The strict local freshness comparison reports zero
drift. The fork's [Upstream freshness workflow](
https://github.com/Marcus-P/trip-viewer/actions/runs/52980670962) succeeded.

The [complete English PR draft](F05A_UPSTREAM_PR.md) preserves the
sanitized owner benchmark summary and the scope and verification record.
The old Intel Ubuntu trial measured 98.199 s for A, 43.191 s for B and
56.642 s for C. B took 56% less processing time and 70.2% less CPU
time than A on those inputs. B and C remained within the SSIM tolerance
and had approximately 28.44% greater output size. The full timings
remain unmatched for both quality and size. The raw night-run reports
were unavailable here and earlier hardware measurements keep their
`3f59ebe` attribution. No benchmark was repeated for this handoff.

Keep F05b (hardware decoding) and F05c (GPU scaling) experimental.
Hardware decode reduced CPU time in the focused comparison and increased
wall time. The hardware scaling experiment hit a filter error. Carry
Shared Decode and Keyframe60 separately. Both faster experimental
comparisons changed outputs and need alignment and quality review before
a performance claim. Output quality controls remain a separate Settings
idea. F03a and F03b below remain separate proposals for progress and
processing-event feedback.

### Physical Intel acceptance of F05a

On December 31, 2026, the owner tested the final production candidate
`e1b80db41e7864845b51ac9d24fe4b139d229856` on Ubuntu 24.04.5 LTS with an
Intel Core i5-10210U, integrated Intel graphics, render device
`/dev/dri/renderD128` (vendor `0x8086`), and FFmpeg 6.1.1. Compilation
took 2 min 13 s. NVIDIA probing failed as expected without usable CUDA.
Automatic selection and the actual encode both used `hevc_vaapi`, with no
software fallback.

A fixture in a separate local worktree fed two eight-second, 1080p,
30 fps synthetic H.264 clips to the production path. The resulting 8×
timelapse was HEVC at 1920 × 1080, 2.066667 s and 62 frames. Full FFmpeg
decoding completed without errors. One test passed and zero failed.
The fixture left production code and existing archive media untouched.

This was a functional test. The historical benchmark still belongs to
`3f59ebe` and was not repeated. Physical AMD and NVIDIA, native Windows
and macOS, and a physically induced device failure or cancellation remain
untested on the final candidate. The successful Windows Rust CI is
automated validation. [Published PR #46 evidence](https://github.com/chrisl8/trip-viewer/pull/46#physical-intel-hardware-acceptance)

### Separate F03 progress proposals

- **F03a — compact two-level progress.** Three lines each for overall
  progress and current job: heading, bar and a compact status line. The
  overall line can show jobs completed and ETA. The current line can show
  tier, camera, segment, decoder, scaler, encoder and ETA. Model shared
  and concurrent work explicitly. Decoding, scaling and encoding can be
  concurrent operations within one job.
- **F03b — processing event history.** A compact newest-first history with
  timestamp, processing unit, event and hardware profile. Distinguish
  requested, attempted and successful profiles. Identify the scope of any
  fallback by trip, camera, tier and segment when available.

Both proposals require separate maintainer discussion before upstream work.
Neither was implemented.


### PR #33 merged and independent metadata-cache handoff

The maintainer independently accepted route seeking on Linux with Wolf Box
footage, including Original, all timelapse tiers, paused/playing and
archive-only modes. [PR #33](https://github.com/chrisl8/trip-viewer/pull/33)
merged at `607556896ce97bc1aeb95a92ff1bac1f0a488a50`. All three Actions jobs
passed after the Ubuntu npm network failure. The owner's benchmark and
acceptance report remains at its original revisions and was posted in
[Issue #30](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8198009707).

Consolidation merge `2363d3b7f7bc8e2ec06f09238ba0b69df1044ca1` incorporates
the eight commits through upstream `7c94685d1957fa9611bbdb16a06324908b42f1f3`,
including release v0.8.1. Use the merged route-hit and seek logic. The fork
keeps its existing isolated GPS points, route stroke, map-following margin,
speed preferences, camera selection, cache/progress, archive safeguards,
versions and release identity. Upstream `8a05d01` supplies F08's fix for
position, speed and heading on archive-only trips. The A410 preview filter
and upstream contributor credits carry over. No migrations or release
workflows changed.

235 frontend tests, TypeScript/Vite, strict Clippy, 283 selected Rust tests,
the three archived-GPS component render checks, IPC and docs checks passed.
The real-FFmpeg timelapse fixture remained ignored. Older Ubuntu acceptance
and benchmarks keep their originally tested commit IDs.

The maintainer explicitly invited a separate disposable metadata cache in
[PR #33](https://github.com/chrisl8/trip-viewer/pull/33#issuecomment-8201364437).
Independent candidate `ecbceb58a62ef04487a5ba8782fa8c6c47702a3c` is based
directly on `7c94685`. It adapts the fork's `0e06344` cache to
`.tripviewer/metadata_cache.db` without changes to the archive DB, its
schema, attached databases, journal settings, dependencies or UI. It caches
successful MP4 scan probes, checks archive-relative paths and source file
stamps, and transactionally stores derived metadata. A missing, locked,
corrupt or incompatible cache falls back to normal reads. The file can
be deleted when the app is closed and is recreated on scan. Fingerprints
lead from size and filesystem timestamps, with inode/device/change time
on Unix. Rewrites indistinguishable to the filesystem are a limitation.

Strict Clippy and 150 focused Rust tests passed for the contribution. Its
[manual upstream freshness check](https://github.com/Marcus-P/trip-viewer/actions/runs/52639385940)
passed for the actual fork contribution branch. Measurement tooling
`0e3bdec7c31c0af88f90f2b262f156a65c54cfa6` lives on its own fork branch
and builds small scanner test runners for stock and candidate in a shared
Cargo target. The two instrumented revisions agreed on synthetic MP4
metadata. Repeated reads and restart reused the cache; a replacement was
detected, corruption fell back, and deletion forced a new probe. The
read-only mount plan was checked with mocked mount commands. The physical
NVMe and USB measurements remain pending. No performance claim, upstream
submission, protected merge or release follows from this checkpoint.

### Follow-up upstream synchronization

Merge `46317f1c18e6a5be2196ae4e65da82de055366a6` incorporates
`c00bb0d` and `0f1ca1f`, the two commits after upstream v0.8.0. The fork
keeps its installation instructions, VIOFO path context, database migrations,
app identity, version and release workflows. The changes report renamed
imports, keep collision copies associated with the correct channels, order
equal-time clips consistently and make selection and confirmation clearer in
Manage. A specific compatibility test verifies that a prior completed
timelapse and saved GPS remain available under the old trip ID as an
archive-only entry if a different equal-time clip anchors the live trip.

Verification passed with 188 focused Rust tests, strict Clippy, 234 frontend
tests, TypeScript/Vite, 69 IPC contracts and 13 registered migrations.
One media-encoding fixture in the selected Rust suites was left ignored.
Earlier acceptance and benchmark evidence retains its original commit IDs.
No hardware acceptance or rendering was repeated for this merge.

The independent route-click checkpoint
`e4af3d2f57d5f48ff699bb2056c4c5ef28afe73b` directly descends from
`0f1ca1f7dd70b5c4ab360ed0aad41195d860add7`. Strict local freshness passed
for both branches with zero upstream commits missing. The
[manual fork freshness workflow](
https://github.com/Marcus-P/trip-viewer/actions/runs/52596662836) passed
against `origin/work/upstream-route-click-current`. The run and comparison
step are green. Its downloadable log was unavailable from this workspace,
so the checked SHAs are independently recorded by the strict local check.
The route-click patch and the separate F08 finding are unchanged.

### Ubuntu acceptance completed

Marcus-P accepted the tested playback and archive behavior at
`f8f123267bc2fc5e356f61de43a2f54a1205f60b` on Ubuntu 24.04 with VIOFO
recordings. Original playback, exact cross-segment seeks, audio, fullscreen
and camera synchronization worked. Nine 8×/16×/60× renders played with aligned
GPS and survived restart. Three bookmarks were reusable in every mode.
The sidecar inventoried all nine renders as unchanged on restart. The two
owner reports remain private.

The first complete four-clip GPS read took 52.9 s. After restart the cache
supplied all four clips in 156 ms. The 26-clip trace completed with 8 cache
hits and 18 media reads after earlier interrupted requests. Subsequent
complete requests used all 26 cached results in 49–100 ms. That evidence
covers backend events, not when each route part was painted. These are
Debug measurements with an uncontrolled OS cache. The operator observed
Intel VA-API for decode, scale and encode. This test did not exercise the
NVIDIA-only shared path.

Deferred fork-specific findings:

- The per-trip Rebuild action forces rebuilding under New & unfinished.
  The two completed 60× Front jobs confirm the duplicate encode. A scoped
  resume action and a visible cancelling state remain open.
- In the first 8×/16× playback attempt, one or more channels needed a
  second play or seek operation. Playback was synchronized once started.
- Upstream Settings and the fork settings dialog are both exposed.
- Progressive route display drew connecting lines while data was still
  being loaded. No complete 26-clip cache read was followed by a reported
  media reread.
- The npm audit flagged build tooling (including Vite). A current
  runtime-only audit found zero npm findings. Dependency changes are deferred.

The earlier Ubuntu test for `ca58e1e` was superseded by this acceptance.
Unavailable-original, GPU variants and installed-package upgrade behavior
retain their previous evidence limits. Collaboration is the current priority.
The independent comparison uses stock upstream v0.8.0 with isolated writable
state and the same original files. The first contribution was prepared independently and subsequently merged as PR #33. Fork and release work remains deferred.

### Upstream v0.8.0 comparison and route-click acceptance

The four structured reports and their four summaries were reviewed. On Ubuntu
24.04 with the same Intel notebook and system FFmpeg, stock v0.8.0
(`409bb37`) successfully read and reused GPS according to the owner, encoded
all nine outputs, played all three tiers through the end with aligned GPS, and
reused all nine on restart without encoding. The accessibility observer was
unavailable. The cache went from 46 to 54 rows on restart, so this evidence
does not measure cache-hit timings or show that every clip was already cached.

Summed upstream job times were 2411.2 s at 8×, 1561.2 s at 16×, and
619.5 s at 60×. The 4591.9 s sum is distinct from the 14,015.21 s whole
session and from the fork's UI batch times (11:07 for 8×/16× and 4:35 for
the final 60× batch). Upstream used libx265 and software processing. Its worker
only groups shared outputs for NVIDIA encoding. The observer saw 33 single-output
encoder processes, 15 requesting keyframe-only decode, and the detector
recognizes the upstream shared command's paired output maps. The final video
durations and frame counts matched the fork's nine header probes on this
workload. Upstream produced roughly 986 MB versus roughly 2.03 GB in the fork.
The fork's Intel VA-API, different output sizes and uncontrolled OS cache keep
this a configuration comparison. Whole-session CPU/I/O totals are not
per-encode comparisons.

On `415491f`, the owner passed B2.1–B2.7 and B3.1–B3.7 and explicitly approved
the 12-pixel input tolerance. The original B4 and C attempts had all nine
files on disk while the UI lacked playable channels. In unchanged upstream,
manually opening an archive does not refresh the frontend timelapse jobs.
Startup and entering Timelapse do. That was a plausible cause shared by
stock and candidate. The earlier reports did not establish the exact cause.

The targeted Ubuntu rechecks completed B4.1–B4.6 and C1/C2.1–C2.6 for
playback and seeking. The owner verified route clicks in all three timelapse
tiers with originals present and in the archive-only view. In B4, the
video, timeline and map marker stayed aligned, including variable-speed
sections and seeks near the beginning and end. Earlier acceptance stands.

The two JSON reports and their text summaries identify the same application
revision and clean exits. Each run retained one complete set of nine ready
outputs, with all nine files unchanged by the report's inventory check and
zero completed encode jobs. B4 retained 76 live segment rows and 54 GPS
clip-cache entries. The isolated C view finished with zero live segment
rows and zero clip-cache entries, while all nine renders remained linked
and the owner could still seek on the archived route. The clip cache and
persisted trip route serve different purposes.

The read-only launcher at `e83e69c98103673359e569cabc9c1aea58d6e7e9` used fresh
test profiles and DB snapshots, checked all nine associations and made the
archive available at application startup. The candidate itself stayed
unchanged for the hardware acceptance, which remains pinned to `415491f`.

**F08 was an existing upstream defect at the original acceptance base.** Archive-only playback has no real
active segment. The map receives stitched trip GPS, but `VehicleMarker`
requires an active segment before computing an interpolated position. A
temporary component-render test showed the route and no marker at 8×, 16×
and 60× on untouched upstream and both route-click revisions. A control
with a segment rendered the red marker at each speed. F08 stays separate
from route-click seeking and does not invalidate its acceptance.

Local PR candidate `e4af3d2f57d5f48ff699bb2056c4c5ef28afe73b` is based on
verified upstream main `0f1ca1f7dd70b5c4ab360ed0aad41195d860add7`.
The two upstream commits since the original base did not touch any of the
six contribution files. The unchanged patch reapplied cleanly, all six
files match the accepted revision byte for byte, and 112 frontend tests
and the TypeScript/Vite build passed. This candidate subsequently merged as PR #33.
The refreshed commit was checked automatically. Real footage evidence
continues to refer to `415491f`.

Other upstream observations, tracked outside the route-click contribution:

1. Audio initially silent until volume was restored with Toggle Media Controls.
2. On stock and candidate, a cross-segment seek briefly displays the new clip
   start before the target, making a zoomed-in map jump.
3. The 0/9, 0%, ETA-calculating display persisted for about 18 minutes before
   the first completed output. More-granular progress would help.
4. The active acceleration configuration is hard to identify from the UI.
5. Opening an archive gives little immediate loading feedback.
6. The map recenters once the marker leaves the viewport. Prefer a following
   margin just inside the map edge, as in the fork.

## Current upstream/GPS25 work (2026-12-27)

This section supersedes historical pending-PR instructions below. Owner requirements
come from @Marcus-P; Codex assists implementation/analysis, with historical ChatGPT
assistance retained in its actual context. Read [AGENTS.md](../AGENTS.md), upstream
[CLAUDE.md](../CLAUDE.md) and [FORK_RULES.md](../FORK_RULES.md) first.

- Actual upstream main: fd8848895e2816e4f00d2cd6f81ca8becf12e99c. Recent changes
  add Thinkware/Wolfcam recognition and safer sibling/coverage checks. VIOFO core
  decoder, timing/parking/validation and MP4 probe remain byte-identical to73ad02b.
- Prior upstream contributions23,24,26,27,28 are merged. Issue25 now offers three
  small contributions and Chris explicitly offered to implement parts himself.
  No new scope/allocation has been posted on the owner's behalf.
- First GPS candidate is local contrib/gps-track-cache-safety atdaaaa6f, current
  upstream ancestor, seven Rust files, schema13/no new DB/sidecar/checkpoints/deps.
  503 native tests pass (2 existing ignored),73frontend, typecheck/Vite and strict
  Clippy. Exact case/limitations and dependencies: [GPS25 plan](development/GPS25_PLAN.md).
- c3d6b47 Ubuntu24 package was downloaded/tested by the owner; detailed outcomes
  were not provided. It predates the new audit. No newer hardware/package acceptance
  is inferred. No redundant app installer build was requested or performed.
- Owner measurements:76Front files,10,741points;7natural trips[9,2,2,26,26,10,1],
  real-duration regrouping/0header errors;13,028.533331video seconds. No manual
  merge count is inferred. One-worker NVMe7.344529/0.373471s, USB116.904664/0.301797s.
  Rayon-default actually8workers: NVMe0.313057/0.083056s, USB0.077246/0.077496s.
  Historic2workers: NVMe3.823686/0.166013s, USB342.033677/0.217820s. First/repeat
  with uncontrolled caches, not controlled cold/warm or isolated worker speedups.
  Owner's local comparison of8new passes confirms same selection and identical
  validated GPS across1and8workers, all complete. Old2has counts, not full digests.
- Owner also measured8workers after normal USB unmount/reconnect: NVMe0.080229/
  0.079557s, USB314.675815/44.869155s. All76reads complete/0failed,10,741points,
  identical validated GPS within that comparison, same selected metadata and
  natural trip inventory. This is a labelled reconnect observation, not a
  controlled cold cache. It supports I/O/concurrency investigation, not a
  proved seek cause, global worker-policy change or checkpoint implementation.
- New read-only standalone measurement tool extends the existing harness and
  uses actual upstream grouping after timing. It changes no footage or DB,
  uploads nothing and shares only aggregate counts/equality, not coordinates.
- Follow-up worktrees gps-save-reuse-prep / gps-progressive-prep are prepared on
  PR1. Production implementation awaits agreed work allocation; no competing
  large implementation, migration or checkpoint framework is being started.
  This coordination gate applies to the proposed overlapping upstream work,
  not to maintaining the owner's fork or its permanent rule structure. Chris
  is offered choices, not assigned tasks; the owner retains the fork roadmap.
- New rule structure on docs/upstream-rule-loader is separate documentation-only
  work. Upstream CLAUDE is byte-identical; all old AGENTS rule bytes remain in
  FORK_RULES. See [migration audit](development/RULES_MIGRATION.md). Local ignored
  overrides activate the loader for existing worktrees; normal protected fork
  version/release-note/merge gates still precede default-branch promotion.
  The owner clarified that this separation is a general working preference for
  future projects, independent of GPS collaboration. The portable adaptation
  procedure is [owner rule structure](development/OWNER_RULE_STRUCTURE.md).
  Current GPS constraints remain here and in the GPS25 plan: schema13, existing
  trip_gps/segment metadata, no new DB, sidecar or persistent checkpoints.
  The rule branch and Draft PR32 are published, but not merged. A fresh clone
  of main therefore does not yet load the proposed structure. Protected
  integration needs separate authorization; a Draft PR does not imply adoption.
- The owner explicitly authorized three publications: the GPS Draft PR, the
  Issue25 reply and the separate rule Draft PR in this fork. No merge or release
  is authorized. GPS branch contrib/gps-track-cache-safety is published atdaaaa6f.
  The integration rejected upstream PR/comment creation with HTTP403; the owner
  subsequently submitted both through GitHub. Verified publication:
  [GPS Draft PR29](https://github.com/chrisl8/trip-viewer/pull/29) targets upstream
  main atdaaaa6f, one commit/seven Rust files, full body identical to the draft.
  The [Issue25 reply](https://github.com/chrisl8/trip-viewer/issues/25#issuecomment-8116924295)
  is complete and identical to the reviewed text, including all seven trip counts.
  Initial hosted frontend and Linux/Windows Rust checks passed; macOS checks were
  still pending at verification. No newer Chris reply/review or main commit was
  found then. This does not claim that pending checks or physical acceptance passed.
  The separate [rule Draft PR32](https://github.com/Marcus-P/trip-viewer/pull/32)
  is published against develop using the ordinary fork review path. Its initial
  docs/version/upstream checks passed; unrelated native/build jobs were skipped
  by documentation scope. Later documentation pushes still need their own
  current CI result. A published Draft PR is not default-branch adoption.
  Work-allocation decisions
  remain with Chris. Actual app performance after PR2/PR3 and checkpoint benefit
  measurements remain pending their implementations.

## Historical records below

Historical versions, accepted tests and preservation requirements retain their
original scope; old unmerged/pending PR instructions are not current directions.

## 0.14.1 stable promotion authorized (2026-12-11)

The owner accepted the Ubuntu `c8b64ea` candidate for encoding and output playback
on two tested clips, reporting roughly 23 minutes for one approximately 11-GB
three-channel workload with all three tiers. Treat this as a scoped observation,
not a reproducible benchmark or a universal speedup claim. One attempt failed
with insufficient storage, motivating the correction below. Windows acceptance
of the earlier shared-source candidate remains recorded separately.

The owner authorized normal integration through develop, stable main promotion
and all desktop packages. Stable metadata is finalized as 0.14.1 relative to the
published 0.14.0; the 0.15 archive features are not included. Retain protected PR
checks, explicit no-reply server merge identities and source/contributor notices.
Publication is established only by the actual successful release workflow.

Preparation now continues through remaining selected channels after the first
actual encoder-start event. It stays serial, shares completed cache sources and
joins before cleanup. It no longer waits for the next channel to encode before
preparing another channel. Disk capacity still bounds work; encoding concurrency
is unchanged.

A run-wide guard checks the cache and output volumes at FFmpeg progress events,
including background preparation. Dropping below the 4-GiB safety reserve stops
all active work. Known disk-full errors and insufficient source-cache capacity
also stop the batch without pointless GPU/CPU retries. The closing event carries
a visible reason and retry instructions. Interrupted jobs return to pending,
partial files are cleaned, and previously completed outputs are retained.
The shared archive schema stays 13; no original footage is changed.

Local validation: targeted UI/result-state checks, TypeScript/interfaces, 155
native timelapse tests and the nine-output real FFmpeg test passed. The normal
[PR30 CI run](https://github.com/Marcus-P/trip-viewer/actions/runs/48858522814)
passed Linux checks, Ubuntu packages/codecs, Windows tests/installer and universal
macOS tests/package verification. Upstream freshness passed in run 48858523325.
[PR30](https://github.com/Marcus-P/trip-viewer/pull/30) merged into develop as
`fbc3df4`. Its author used the verified owner no-reply address; the committer is
GitHub Webflow. The promotion branch adds only this record and the version index
correction to the checked runtime. Owner acceptance of the earlier pipeline does
not claim a new hardware disk-full test. During main PR31 CI, an existing
calibration cache test assumed that noisy wall-clock measurements must select
one thread. macOS validly retained the baseline. The test now checks the actual
cache/reuse contract and uses the existing bounded calibration budget; pure
selection tests retain deterministic threshold coverage. Production calibration
code is unchanged. Next, synchronize the separate 0.15 archive
branch from the released main and inventory implemented versus unfinished work.

## 0.14.1 channel-preparation overlap (2026-12-10)

The owner confirmed that the Windows `7689841` cache candidate encoded and played
successfully. This confirms that candidate on the tested machine, not every
hardware/codec combination. The next candidate is `0.14.1-rc.2` on the same
`perf/reuse-timelapse-source` branch.

A single per-trip prefetch worker now prepares the next requested camera channel
when the current channel emits its first actual encoding-start progress event.
Repeated tier/window/fallback events do not advance it again. It uses the same
completed-source cache, writer lock, cancellation and free-space checks. Consumers
still wait for completion when preparation is not finished; no timer predicts
readiness. The worker joins before cache cleanup. Unselected channels and later
trips are not prefetched. Missing channels are skipped, so a two-channel camera
can prepare Rear even if Interior was included in the requested selection. Failed speculative work leaves no successful job record;
the normal job retries and reports its own outcome. Background preparation does
not overwrite the current job's progress display.

This policy is identical on Windows and Linux and adds no encoding concurrency.
One stream-copy preparation may overlap existing encoding; actual speed depends
on source/cache/output drive contention. Final outputs retain their existing
archive-local atomic replacement, avoiding a new cross-volume commit/recovery
protocol. Shared schema 13 and source media are unchanged.

Validation: five focused event/ordering/cancellation tests and the relevant native
timelapse set passed (150 passed, three existing ignored cases). The real small
FFmpeg test passed all nine channel/tier outputs, preparing Interior and Rear
while the preceding encoder's progress reader remained open. Each was prepared
once and reused for all tiers. The final missing-channel case passed its focused
test without repeating the unchanged real-media encode. All five focused tests
also passed on Windows; [run 48498926777](https://github.com/Marcus-P/trip-viewer/actions/runs/48498926777)
built and silently installed the updated installer. [Run 48499061498](https://github.com/Marcus-P/trip-viewer/actions/runs/48499061498)
built Ubuntu, passed its codec gate and staged both packages at source `c8b64ea`.
Both downloaded packages passed checksums; the exact Ubuntu package started with
separate Test data. The [acceptance prerelease](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.1-prefetch-c8b64ea)
is published and both direct links returned anonymous HTTP 200. Stable Latest
remains `v0.14.0`; main/develop remain `fa47849`. Owner acceptance of the new
pipeline is pending. The initial package runs were cancelled for the final
missing-channel adjustment rather than finishing superseded installers.

## 0.14.1 local timelapse source reuse (2026-12-09)

`perf/reuse-timelapse-source` starts at stable 0.14.0 (`fa47849`), independently
of the 0.15 archive-collection branch. The candidate is `0.14.1-rc.1`.
The 0.14 source was verified to remux and delete a full video-sized input for
every tier/channel job, including separate single- and multi-window paths.

A trip-lifetime `PreparedSources` cache now shares ordered, fingerprinted source
sets across tiers and CPU fallback. A per-key mutex exposes only completed
sources; a separate preparation mutex prevents competing large writes. The worker
uses the configured machine-local folder or Tauri's per-user app cache directory.
Final-output atomic replacement remains on the original archive volume. Shared
schema 13, GPS interpretation, event curves and channel coverage stay unchanged.
The settings panel explains source size, ownership and current-run lifetime.

The implementation is identical in function on Windows/Linux: seekable temporary
files with OS-managed page caching. There is no full-video heap allocation,
forced swapping, Windows-only RAM-disk driver or Linux-only tmpfs dependency.
Existing live-memory concurrency guards remain. Space checks retain 4 GiB plus
10% mux overhead. Unique private work directories carry an OS-held file lock;
cleanup reclaims only marked unlocked caches after actual process termination,
not after a guessed delay. Other files and active caches are preserved.

Validation: the relevant pre-lease native timelapse set passed 142 tests with
three existing ignored integration cases. Targeted source-cache tests then passed
with OS-lock cleanup. The real synthetic FFmpeg test generated F/I/R at all three
tiers, verified playable outputs and asserted preparing only for the first tier
per channel. Settings rendering, TypeScript and interface checks passed. Focused
Windows source-cache tests passed (seven cases), with a built and verified
installer in [run 48390420626](https://github.com/Marcus-P/trip-viewer/actions/runs/48390420626).
[Run 48390936343](https://github.com/Marcus-P/trip-viewer/actions/runs/48390936343)
built the Ubuntu package, passed its codec gate and staged both packages at
source `7689841`. The downloaded Ubuntu tar passed external/internal checksums
and started with separate Test application data. Settings UI checks cover folder
selection, reset and failed-write handling. Owner real-data acceptance remains
pending. A workflow filter permits the new Windows cache tests without
re-running unrelated cases.
The [downloadable acceptance prerelease](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.1-cache-7689841)
is published with separate Test installation/settings. Both direct asset links
returned HTTP 200 without authentication. Stable Latest remains `v0.14.0`; main
and develop remain `fa47849`. Upstream freshness passed against `01e20d6`.
No installed 0.14 application has been updated and no stable merge is authorized
by these check results alone. A later source-preparation cache across separate
runs would require an explicit bounded-retention policy; it is not implemented.

## Develop integrated; stable main promotion prepared (2026-12-05)

[PR28](https://github.com/Marcus-P/trip-viewer/pull/28) merged as `e69afe1` after
all CI checks passed: Linux/native/frontend tests and Ubuntu packages/installed
codec gate, Windows package/install and universal macOS package checks. Run
`47576128742`; upstream freshness `47576128774` passed against `01e20d6`.
The superseded initial CI run was cancelled before compilation for the regular
package gate correction. Preserve the existing contributor commits.
The merge author is the verified owner no-reply address and committer is GitHub
Webflow (`noreply@github.com`); no account private address was used.

The `release/0.14.0` branch starts from that actual develop merge, finalizes all
version files to stable0.14.0 and adds the explicit Debian GL plugin dependency
with package validation. No runtime application code changes after develop
acceptance. Main still requires its checked PR and successful release workflow;
installer publication is not inferred from source metadata. After main promotion,
fast-forward develop to the resulting main head so the permanent branches share
both code and stable metadata. No branch deletion or history rewrite is needed.

## Authorized develop and main promotion (2026-12-05)

The owner explicitly authorized integration through develop, then main, subject
to successful required checks and retained functionality. The focused Ubuntu
acceptance covers the complete-fork package core; later feedback/duration source
changes have targeted frontend/build evidence, not a new hardware test.
Use normal merge commits through PRs, preserve all contributor ancestry, refresh
upstream and require CI. No force pushes, history rewrites or upstream PR21 changes.
Explicitly select the verified no-reply address for server-created merge commits;
local Git configuration alone cannot control those identities. Stable0.14.0
metadata is finalized before main promotion; publication is a separate verified
release result, not inferred from a merge.

## Feedback routing and run-duration source changes (2026-12-05)

The owner authorized repository-aware feedback and a retained actual completion
duration. These source changes follow the accepted `a7bcee4` full-fork package;
they are not present in the installed `0.14.0-rc.47558717325` download.
`75c4ca1` resolves both Report a bug and Leave feedback from build configuration
`VITE_FEEDBACK_REPOSITORY`, then `GITHUB_REPOSITORY`, then a GitHub origin.
Explicit empty disables the controls; unidentified source archives omit them.
No source branch is queried at application runtime, and no feedback is uploaded.
Release update and download-statistics targets are outside this change.

`466e1ac` freezes total run duration on the existing completion event, including
cancelled/partially failed runs, and clears it on a new run. It remains in runtime
memory like the existing last-result summary, never in settings or archive DB.
Missing start events do not produce invented durations. Three build-routing
tests, four completion/reset tests, existing progress/download-statistics tests,
TypeScript and the frontend production build passed. No native build or real
timelapse encoding is required for these frontend changes; do not ask the owner
to repeat accepted workload tests just to see a duration label.

The owner tentatively reported slowing in all tiers, then clarified that fixed
8x might not have been affected. Keep this unconfirmed. Existing GPS-derived
braking/acceleration/turn/stop/traffic windows slow 16x to1x and60x to8x; these
are distinct from orange protected/RO recordings. Fixed8x has no event slowdown.
Do not change those curves or introduce an FFmpeg playback engine on this report.

## Prepared post-PR21 performance contribution (2026-12-05)

PR21 remains open at `775c05f`; current upstream main is still `01e20d6`.
The latest owner comment already offers the compatibility follow-up branch:
[posted update](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7441918865).
Do not post another feature invitation now or assume the maintainer read it.
Any post-merge proposal must first refresh the actual merge result and discussion.

A local, independently scoped first performance change is prepared on
`perf/upstream-gps-preview`, commit `b7d2e25`, based on frozen PR21. It reuses
the existing fork index from `bed7a86`, adapting only its preparation call site
and multiline formatting. Three files change, +76/-13 including tests. Fourteen
index/preparation tests and TypeScript pass; no backend, decoder, database,
application version or packaging changes are involved. It is not yet a public
PR or a branch rebased onto a future upstream merge. No native build was needed.

Proposed performance boundaries, subject to the upstream maintainer's priorities:
first the independent GPS-preview index; metadata reuse/loading progress can
follow using the analysis storage already accepted upstream, if any; verified
GPU encoding/decoding/scaling can be offered independently of optional fork UI,
with calibration and detailed progress separable where dependencies allow.
Resolve or account for compatibility-branch corrections before porting new work.

Parallel GPS extraction and restart checkpoints are already in PR21, not new
post-merge improvements. Preview indexing reduces repeated frontend work;
metadata caching reduces MP4 probing, not GPS parsing itself. Existing GPU
hardware results are successful workloads/owner time estimates, not controlled
cross-version speedups. No new owner encoding test is requested. Existing shared
schema13 archives do not need the legacy fork14..17 conversion for these
performance proposals. Do not copy the full fork's storage framework, branding,
agent rules, release configuration or optional UI into a performance PR.

## Complete-fork Ubuntu acceptance download (2026-12-05)

[0.14 integration a7bcee4](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.0-a7bcee4-ubuntu)
is the current complete-fork acceptance package, version
`0.14.0-rc.47558717325`, source
`a7bcee4217df64f5c3ca024385e10596b8e17c2b`. Integration commits through `4796a7b`
change documentation/rules only; later feedback/duration source work above is
not included in this package.
Run `47558717325` passed packaging, actual bundled H.264/HEVC decoding and the
explicit GL plugin check. The anonymous direct AppImage URL returns HTTP200;
downloaded BUILD_INFO/checksum agree with source/version and GitHub asset digest.
SHA256: `fd8e64a874ca5dca18e56aa3afdb3c81ce69763c43368a92bde0b2ddd1338170`.

Separate `com.tripviewer.evidencetest` identity, disabled updater endpoints,
non-latest prerelease; stable Latest remains v0.13.0. Use a fresh XDG config/data/
cache profile with this package so an earlier Evidence Test selection cannot
automatically open a production archive. Select the existing separate test
archive, not production data. App identity alone does not isolate archive writes.
Keep archive-local extension data and recovery backups. No original media is
modified and no new timelapse generation is requested.

This package includes the complete source-audited 0.13 feature set and the
authorized 0.14 changes, including `c796473` Save as place and the settings style
correction. It supersedes `3572655` for new full-fork acceptance. The successful
PR21 compatibility checks below remain separate. On 2026-12-05 the owner
confirmed the requested central-settings check, unchanged-file metadata reuse
on archive reopen, and short playback/GPS check. Do not infer bookmark
persistence, schema-17 archive conversion or an existing-timelapse transition
test from that summary; those were not explicitly confirmed.

The owner also reported fewer sidebar locations in the archive chooser. The
supplied views show the Files application and a GTK file chooser, whose sidebar
features differ. In addition, the isolated XDG_CONFIG_HOME omits desktop
`user-dirs.dirs`/`user-dirs.locale` and GTK bookmarks unless copied explicitly.
Provide a local-only copy of those files into the existing test profile, retaining
separate application settings/data/cache. Do not copy all production app settings,
change global desktop configuration, upload bookmark contents or rebuild the app.
The reported sidebar difference is not evidence that archive contents were lost.
The owner subsequently confirmed that the desktop locations are visible again
after copying those selected configuration files into the isolated profile.

Main stays `b7d5fd6`, develop `aaaeb92`, and PR21 remains unchanged. This test
release does not authorize merging or deleting any branches. The package workflow
is kept only on `test/0.14-ubuntu-download`, not in runtime integration.

## Complete-fork integration audit (2026-12-05)

The release target is the complete 0.13 functionality plus the authorized 0.14
changes, first through develop and then an owner-approved main promotion.
The smaller upstream contribution and its accepted compatibility package are
separate work: their acceptance does not validate this complete-fork candidate.
No feature is to be dropped and later reintroduced to make this transition.

The strict upstream check at this audit passed against `01e20d6`, zero commits
behind. Stable `b7d5fd6` is an ancestor of integration. Source comparison against
that exact stable commit confirms the existing encoder/decoder and calibration
implementations, overlay editing/storage, preference storage, release downloads,
route-click seeking and bookmark navigation remain present. The native timelapse
diff is limited to 70mai dispatch and segment-progress plumbing in cleanup/worker;
the actual FFmpeg/calibration pipeline is unchanged. Shared migration files 1..13
are identical to upstream. Legacy 14..17 SQL is retained for verified conversion,
not registered as active migrations.

The changed boundaries were reviewed: central settings retain speed units,
camera choice, map/channel visibility, Classic/Overlay selection, update/download
information and existing FFmpeg actions through the same preference/IPC paths.
Immediate application replaces Save/Cancel as requested. Archive extensions keep
bookmarks, media health, checkpoints and GPS provenance; existing synthetic
conversion/rollback/older-writer evidence remains applicable. This is source and
regression evidence, not proof of every UI interaction or a hardware test.

The new settings components had inconsistent indentation and compact layouts.
`1b0d831` restores the surrounding multiline style without new abstractions.
TypeScript-emitted runtime syntax/literals/JSX were compared before/after,
ignoring only formatting, trailing commas and redundant parentheses: equivalent.
The two existing settings checks, TypeScript, 58-IPC/13-migration registry and
documentation/version checks passed. No native build or encoding was repeated
for formatting. Previously accepted source checks remain 429 Rust/3 opt-in
ignored and 147 frontend; the last published full-fork package is still
`3572655` and does not include the later Save as place correction `c796473`.

Release scope now has one chronological index in
[release notes](../RELEASE_NOTES.md#version-scope-index), maintained under
[versioning](VERSIONING.md). 0.14 remains unreleased. The current source and its
older full-fork acceptance package must not be conflated with accepted PR21
package `9ac9f4f`. Full-fork settings, warm archive reuse and archive conversion
still need the already scoped owner acceptance before recommending promotion.
Do not repeat the successful PR21 checks or launch a new timelapse batch for this.

The owner reports posting the optional follow-up-branch notice to PR21; this
supersedes the older no-message checkpoint below without changing the PR head.
No protected branch merge, PR replacement or branch cleanup has been performed.

## Published Ubuntu PR21 compatibility acceptance (confirmed 2026-12-05)

The full-function candidate (including durable GPS restart checkpoints) is now
available as an isolated Ubuntu24.04 x86_64 acceptance download:
[PR21 compatibility 9ac9f4f](https://github.com/Marcus-P/trip-viewer/releases/tag/pr21-compatibility-9ac9f4f).
Source9ac9f4f (runtime658b3a7 plus documentation), version0.3.4-rc.46252229579,
separate identifiercom.tripviewer.pr21compat, updater endpoints disabled. This is
the upstream-based candidate, not the full0.14fork with its additional features.

Run46252229579 passed native packaging, bundled H.264/HEVC decoding and the
explicit GL plugin gate, then published the non-latest prerelease. AppImage
asset `TripViewer-PR21-Compatibility-Ubuntu-x86_64.AppImage` SHA256
`e2e9a705c0caacf65daa4cd0e82bfb09aba8e9476afa29c11fe9e72965f4edfa`.
Downloaded checksum/build-info match GitHub asset digest and source/version/ID;
the anonymous direct AppImage URL returnsHTTP200. License material is included.
Local source checks remain394Rust/2opt-in ignored,81frontend, TypeScript, strict
Clippy and54IPC/13migrations; those suites were not repeated for publication.
An initial preparatory run was stopped before compilation to make GL explicit.

Stablev0.13.0 remainsLatest. Main/develop and upstreamPR21 remain unchanged;
PR21 is open at775c05f. No replacement PR or upstream message was created.
Against the same upstream01e20d6, PR21 is63files,+8805/-543; candidate65files,
+9013/-547. Incremental difference:16files,+293/-89, including tests/docs.
The candidate is about2.4%larger in added lines, not a reduced replacement.
Unreviewed earlier PR21 content still needs maintainer assessment; the incremental
count does not prove the maintainer has already reviewed the rest.

On 2026-12-05, the owner confirmed the existing isolated package on Ubuntu
24.04 LTS with existing A229 Pro recordings: Original-mode x1 picture/audio,
channel synchronization, play/pause, seeking and fullscreen transitions passed.
The GPS track and moving marker were visible, and the Save as place dialog
offered a GPS position. This does not establish saved-place persistence, new
timelapse encoding, other cameras or other operating systems. Do not repeat
these accepted checks without a relevant change or regression.

The extracted package can be restarted through its existing
`squashfs-root/AppRun`; no download or installation is required. Keep its separate
schema13 PR21 test archive. Never select the full-fork schema17 production
archive for this test: this candidate does not convert it. This acceptance does
not update public PR21 or authorize branch deletion, replacement or merging.

## Active upstream-function preservation audit (2026-11-28)

Use the full-function branch `work/viofo-upstream-compatibility`, runtime
source `658b3a7`, based on `2448a8c`/frozenPR21. The owner rejected losing MVP
or accepted resilience to reduce line counts. Do not promote the experimental
checkpoint-free `work/viofo-mvp-scope`; it remains only a scoped comparison.
Durable GPS checkpoints/restart reuse and the existing upstream workflows are
retained. Public PR21 remains775c05f and must not be closed, replaced or have
its branch deleted without a new explicit owner confirmation.

Targeted findings and local corrections:
- Original-mode map and Save as place used inclusive segment ends, admitting the
  next segment's first fix. Reuse the already implemented half-open segment
  helper; retain the final trip endpoint and legacy per-file fallback.
- Archive-only preparation could prefer an obsolete sidecar over a shared GPS
  row updated by the encoder/older application. A regression fixture reproduced
  stale longitude1 instead of2. When originals are unavailable, prefer the
  actual shared row, including an explicit empty row; retain sidecar-only GPS
  if no shared row exists. Live-source checkpoints/provenance remain intact.
- A two-second display cadence introduced for VIOFO also split sparse routes
  from other upstream cameras. A synthetic regression reproduced that behavior.
  Preserve sparse valid non-VIOFO routes while retaining VIOFO continuity and
  invalid-coordinate/fix safeguards. No new hardware certification follows.
- Reuse the full fork's runtime/content error distinction (`5eff721`) instead of
  treating missing codecs, transport faults or aborted loads as recording damage
  or GPS exclusions. Retain real decode-failure recovery and old rows; never
  delete user data to clear the runtime fault.
- The IPC checker found the inherited missing Miltona diagnostic registration.
  Reuse the prior one-line fork correction as a separate commit; it is an
  upstream baseline wiring defect, not a newly introduced decoder regression.

394Rust tests/2opt-in ignored,81frontend tests, TypeScript, zero-warning Clippy,
54IPC/13migration registration and documentation checks pass locally. Import
staging/hash/wipe/cleanup, native places/tags/trip operations and migration files
are unchanged from upstream. Existing relevant import/merge/timelapse tests are
retained; this is not full manual UI or camera/platform certification. The isolated
Linux AppImage build and synthetic bundled H.264/HEVC decoder gate passed for
runtime658b3a7. The first local bundle omitted libav because linuxdeploy selected
host plugins instead of the native sysroot; rebundling the existing binary with
explicit plugin/helper directories corrected that environment issue without
another compilation. Local test version0.3.4-rc.20261128231044, isolated identifier
com.tripviewer.pr21check, empty updater endpoints; SHA256
`524a8c46a2a6c62368f2542eadade94fb934a197d0ab2c0e0ef53931eec75bac`.
This is a local package check, not a public download, Ubuntu hardware acceptance
or permission to update the frozen PR. Do not offer the earlier rejected bundle.

The complete 0.14 fork also receives the Save as place GPS-pool/boundary fix in
`c796473`, with147frontend tests and TypeScript passed. Its prior3572655 acceptance
package does not include that later frontend fix. Other corrections are either
already in that fork or specific to PR21's sidecar architecture; do not blindly
cherry-pick the PR's storage implementation into the fork's extension database.

## Measured reduced VIOFO candidate (2026-11-28)

Local branch `work/viofo-mvp-scope`, commit `73cfe72`, is an exploratory reduction
of frozen PR21, not its replacement or an owner-accepted installer. Against the
same upstream `01e20d6`, additions fall from8805 to8433 (372 fewer, about4.2%);
62files change instead of63. Approximate added-line classification separates
4806application lines,3395test lines and232documentation/build/config lines.
The original contains4965application,3551test and289other added lines. These are
review counts, not a formal minimum or complexity/quality measure.

The candidate reuses upstream GPS CRUD, defers durable partial-trip checkpoints
and preserves upstream JSON line endings to avoid whole-file churn. It keeps
complete-trip persistence/provenance, progressive preparation, bounded parsing,
validation, P/RO grouping, sibling selection, audio/sync/fullscreen, channel-local
recovery and archive/session isolation. Interrupted unfinished GPS work starts
again; completed tracks remain reusable after reopening. Existing partial-cache
tables are not dropped from real archives. Three tests specific to the deferred
feature are removed, while boundary/health-change tests are adapted and a new
reopen/cache-versus-fresh-output test is added. Core behavior tests remain.

389Rust tests pass,2opt-in tests ignored; TypeScript passes, frontend sources are
unchanged from PR21. No new package or real-camera acceptance has been performed.
The reduced source retains main schema13 and all original camera dispatch tests.
The saving is modest and does not justify treating the prior review vehicle as
obsolete. Further large cuts require explicit tradeoffs or additional redesign;
do not promise a2–3k-line equally usable replacement from this evidence. Never
close/replace PR21 or delete its branch without asking the owner first.

## Upstream review-cost checkpoint (2026-11-28)

PR21 remains open and unchanged at `775c05f`. Closing/replacing it or deleting its
branch requires a new explicit owner confirmation. Minimizing total development,
review, coordination and acceptance effort takes precedence over preserving the
PR number, but a smaller line count alone does not prove a cheaper path.

A local checked alternative `work/viofo-review-simplification` at `2448a8c`
reuses upstream GPS load/delete/version functions in the analysis sidecar rather
than duplicating them. It preserves sidecar-specific provenance invalidation,
all existing tests and runtime features. One file changes, +3/-39, net36 lines
removed; 391 Rust tests pass, 2 opt-in tests ignored. No frontend/package behavior
changes are involved. It has not updated or replaced the public PR.

This small reduction does not justify restarting the review. A full-fork
replacement is broader:135 application-source/test files differ from PR21.
Removing durable checkpoints or stored media-health reuse offers a larger scope
boundary but changes validated restart/recovery behavior and needs coordinated
changes and focused checks; it is not a proven equivalent lean replacement.
Retain the existing review vehicle unless an actual maintainer scope decision or
further demonstrated saving justifies replacing it. No new upstream request or
repeated full-fork acceptance is assigned by this local investigation.

## Active integration branch: complete fork with safe archive transitions

`feat/0.14-compatible-integration` starts from the documented 0.14 candidate and
retains the complete fork functionality. Current upstream `01e20d6` is included;
main remains `b7d5fd6` and develop `aaaeb924` at this checkpoint. Integration is
prepared for develop first, focused owner acceptance, then a separate stable
main promotion. Neither protected branch nor upstream PR21 has been updated.

The fork is a working implementation of the owner's functional and modular
architecture proposals, open to contributions under the retained MIT license.
Useful upstream adoption is preferred but not required for continued development.
An optional maintainer trial is an invitation, not a test/coordination obligation.
Prepare that invitation only with a verified download, clear package/platform
limits and archive-safe trial instructions; do not post it without authorization.

Existing independently extractable modules include schema compatibility,
central settings, GPS preview indexing, direct media positioning, recording
metadata evidence and metadata reuse/loading progress. Do not replace them with
a new generic plugin framework without a concrete requirement. The shared core
still has real dependencies; separate commits are not a promise of zero-effort
cherry-picking or universal camera support.

The pending recording-context correction ports the PR21 solution into the full
fork: explicit P/normal/RO modes remain separate, imported RO path context is
retained, and sibling lookup uses the same mode. It retains the existing bounded
three-second association heuristic rather than claiming telemetry-proven identity.
Active protected timeline segments retain orange. Original-segment GPS lookup
excludes the next segment's first fix, avoiding interpolation into a different
recording. No standstill or submode is guessed, and no driving filter is weakened.

Local integration checks: 429 Rust tests passed, 3 opt-in tests ignored; 147
frontend tests and TypeScript passed. These include known legacy schema14..17
conversion, retained user data, older-writer reopening, rollback and cross-file
journal tests. No owner archive was opened. Ubuntu run `46175565971` built runtime `3572655`, passed the bundled H.264/HEVC
decode gate and published the isolated non-latest package
[0.14 acceptance download](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.0-3572655-ubuntu).
Version `0.14.0-rc.46175565971`, SHA256
`8e51adb1d7c9b28b20cca276f12d6d1c1a63d7c5c2edda633bf37397b2ee8a14`.
Build-info source/version and the checksum match published asset metadata. Owner
hardware acceptance remains pending; the previous `31dde0d` download lacks these
new fixes.
Do not repeat completed whole-suite checks for the documentation below.

Before a maintainer trial, use a separate app identity and a separate scratch
archive containing a small copy of recordings. This establishes an easy reversible
trial without requiring a large archive conversion. It does not substitute for
actual compatibility acceptance. Keep original archive backups and extension
files; never claim every old application understands fork-only data or prevents
its own existing migrations. Use actual completion/error events for readiness.

## Current findings, features and ideas at a glance (2026-11-28)

This November snapshot retains the evidence for that checkpoint. See the [current task register](#prioritized-tasks) for active work.
Dates identify the recorded implementation/observation, not an inferred date of
conception. Release versions identify the first documented release containing a
feature; inherited upstream functionality is not claimed as a fork invention.
A source implementation, a downloadable candidate and owner acceptance are
separate milestones. Maintain this index when those milestones change.

### Open findings in the current Ubuntu 0.14 test

Current downloadable candidate: `0.14.0-rc.47558717325`, source `a7bcee4`
(2026-12-05). The earlier reported findings concern `31dde0d`; they remain pending
owner acceptance of this new package. Source placeholder `0.14.0-rc.1` is not a unique package identity.

| Finding / function | Observed | Status and next evidence |
| --- | --- | --- |
| GPS route differs from the road, including driving-only sequences | Report 2026-11-27; comparison clarified 2026-11-28 | Owner rechecked the same track in 0.13 and 0.14: equally misaligned at the compared locations. No demonstrated 0.14 regression there. Source error or shared processing remains possible; temperature is unverified. No further differential test is required for this observation. Do not snap to roads or weaken filtering. |
| Parking GPS marker wanders / displays speed while stationary | Owner report, 2026-11-27 | Open acceptance. The full fork omitted recording-mode-aware channel grouping already implemented in PR21. Local port prevents mixing normal/P/RO contexts; this is a code-derived possible contributor, not proof of the entire observed cause. P alone does not prove standstill. |
| Protected RO recordings lose their orange timeline marking | Owner report, 2026-11-27 | Local correction pending package acceptance: preserve RO context during grouping and retain orange for the active protected segment. Selection highlighting remains separate. |
| Archive opening repeats work / progress is hard to interpret | Reported before corrected candidate; 2026-11-27 screenshot | Metadata reuse and actual phase/file counters are in `319796e`. A cold run showing zero reused files is expected; warm-open reuse/perceived responsiveness is not yet owner-confirmed. GPS 1/4 is a segment-completion counter, not elapsed-time progress. |

Changes carried into `feat/0.14-compatible-integration` also use half-open
segment GPS boundaries to avoid borrowing the next segment's first fix. They
are included in the new `3572655` downloadable candidate, but not develop, main
or the frozen PR21.
A synthetic bounded-reader comparison is not validation of the owner's real
route differences. The later owner comparison supersedes the initial suspected
0.14 route regression at the checked locations. The integration checks and remaining package acceptance are recorded above.

### Additions after stable 0.13.0: separately portable modules

All rows below are implementation records from 2026-11-27. Their inclusion in
the corrected Ubuntu candidate does not establish successful owner acceptance.
The existing detailed sections describe storage boundaries and validation limits.

| Function / improvement | Source milestone | Current delivery / validation boundary |
| --- | --- | --- |
| Integrate upstream 70mai support | Upstream `01e20d6` included in candidate ancestry | Retains upstream authorship; no new real-70mai certification. |
| Explicit P-file parking GPS profile | `f3248b8` in fork; upstream contribution `e104405` | In candidate and PR21. Representative file location, not inferred frame timing or a universal parking submode. |
| Metadata evidence for timing/sample tables | `8829b0a` | In candidate; diagnostic findings and zero-timescale guard, not automatic park-submode inference. |
| Shared schema-13 compatibility with archive-local extensions | `0c6e3a3`, atomicity hardening `3a1a8f7`, migration separation `38b476a` | In candidate. Known fork layouts backed up/converted; bookmarks and other extras retained. Unknown layouts refused. Owner archive round trip not yet certified. |
| Central settings, immediate ordinary preference changes, shared FFmpeg setup | `581b470` | In candidate; UI acceptance pending. FFmpeg validation remains explicit. |
| Index GPS preview once per preparation request | `bed7a86` | In candidate; reduces repeated frontend scans without changing GPS validation. No measured real-hardware speedup claimed. |
| Position media directly when metadata is ready | `1c952b7` | In candidate; event-based seek/readiness, not a fixed wait. Focused owner playback acceptance pending. |
| Separate runtime codec/load faults from durable recording damage | `5eff721` | In candidate; previous runtime-only rows ignored without deleting user data. |
| Reuse unchanged video metadata and expose actual loading progress | `0e06344`, `319796e` | In candidate; cache fingerprints and session isolation, warm-open acceptance pending. |
| Include and verify Ubuntu H.264/HEVC bundle codecs | `31dde0d` | Published corrected test package; synthetic bundled decode gate passed. This does not certify all owner media or hardware. |
| Preserve P/normal/RO grouping and protected timeline display | Integration source `3572655` (packaged; owner acceptance pending) | Existing PR21 solution ported into the published full-fork candidate; not yet owner-accepted. |
| Keep original-segment GPS interpolation within its own boundary | Integration source `3572655` (packaged; owner acceptance pending) | Local frontend change; no claim that it fixes driving-only route offsets. |

### Already present by stable 0.13.0

The release notes and historical sections below contain the finer-grained
acceptance records. These version milestones are not newly implemented work.

| Feature family | First documented release milestone | Scope |
| --- | --- | --- |
| Stable synchronized playback, channel recovery and progressive/resumable GPS | 0.5.0 | Builds on upstream player/GPS and the retained Linux media contribution. |
| Route-click seeking, paused zoom/pan, extended fullscreen, persistent bookmarks | 0.6.0 | Navigation and display tools; retained per-archive bookmark data. |
| Camera visibility and map-only display | 0.6.0, settings refinement 0.8.0 | Saved layout choices without removing sync/audio ownership. |
| Ubuntu installation/update handling and help | 0.7.0 | Fork distribution work, separate from camera support. |
| General settings and Windows / experimental macOS distribution | By 0.8.0 | Existing preferences are distinct from the new 0.14 central settings flow. macOS media remains unvalidated. |
| Archive refresh and remembered picker locations | 0.8.2 | Archive/source selection and reload behavior. |
| Optional overlay layout and crop/move/resize editor | 0.9.0 | Display composition, not combined-video export. |
| On-demand release download statistics | 0.10.0 | GitHub download counts, not unique users or app telemetry. |
| Runtime encoder verification and VIOFO timelapse recovery | 0.10.2 | Existing generation and safe fallback behavior. |
| Counter-free older-firmware VIOFO filenames | 0.10.3 | Mixed filename formats supported per file. |
| AMD AMF, Intel QSV and Linux VA-API encoding | 0.11.0 | Hardware paths selected only when supported; no universal hardware certification. |
| Hardware decoding/scaling and bounded memory/fallback | 0.12.0 | Supported platform paths and conservative recovery. |
| Automatic local performance calibration | 0.13.0 (stable merge 2026-11-19, `b7d5fd6`) | Bounded representative measurement, cached profiles and backoff; throughput rather than a promised utilization percentage. |

### On hold: discussed ideas without an implementation claim

| Idea | Current boundary |
| --- | --- |
| Richer metadata-based recording/mode validation, including driving clips | Portable evidence module exists; authoritative manufacturer fields/submode mapping are not yet established. Keep unknowns explicit and independent of PR21. |
| Dedicated known-parking-location presentation | Proposed upstream product decision; distinguish a file-level anchor from a fix for the current frame. No universal GPS freshness exception. |
| Represent real movement while a P recording is towed | Idea only. P does not prove standstill; require trustworthy position/time evidence, not a forced stationary cluster. |
| Reliable channel association beyond nearby filename times | Open research/design question. Compare independently supported metadata/telemetry; do not treat a wider time window as proven recording identity. |
| Additional hardware throughput tuning | No new implementation commitment; use measured bottlenecks and retain conservative memory/fallback rules. |
| Audio-source picker, mirror views, additional clip/snapshot/GPS exports | Historical proposals; no new implementation authorization from listing them here. |

At this historical checkpoint PR21 was still awaiting maintainer assessment.
The [December handoff](#verified-repository-and-contribution-status) records its
later partial adoption and closure. Findings in this 0.14 fork candidate apply
to the tested fork revisions. This index neither changes PR21 nor publishes a
comment, installer, protected-branch update or new release.

## Ubuntu playback recovery and archive-load work

The owner reported all channels unavailable in the isolated Ubuntu package from
run46046620878. Inspection of the actual downloaded AppImage confirmed absent
`libgstlibav.so` and `libgstvideoparsersbad.so`. Its packaging-only workflow had
omitted the GStreamer packages used by normal Ubuntu builds. Its AppRun hook
restricts plugin discovery to the bundle, so host codecs are not a reliable fix.
Do not ask the owner to delete archive databases or re-encode recordings.

`fix/ubuntu-playback-and-archive-load` separates:
- Runtime load/codec/abort errors from durable decode-failure intervals. Existing
  runtime-only rows are retained but ignored for playback and GPS provenance;
  supported content-decode failures retain channel-local recovery/failover.
- Historical fork conversion SQL from the 13 actual active migrations.
- An optional `metadata_cache_v1` table in the extension database, not main.
  It reuses successful MP4 metadata by archive-relative path, size, nanosecond
  mtime and probe-policy version; unavailable fingerprints, failed probes,
  changed-during-read files, invalid payloads and stale policies fall back to a
  fresh probe. Cache failure is nonfatal and never establishes file absence.
- Blocking archive-open/scan work moved off the async IPC executor. Folder
  inventory errors abort before saved-row cleanup. Enumeration/grouping remain
  real work; no provisional trips or guessed completeness is introduced.
- Request-scoped progress reports phases and actual completed metadata files,
  including cache hits. Unknown totals remain indeterminate. Old-archive events
  and backwards counters are ignored. GPS startup backfill also reports actual
  completed segments within each explicitly labelled trip, using its existing
  decoder/validation pipeline instead of waiting for the whole trip to finish.
- A bundle-specific H.264/H.265 synthetic decode smoke check. It rejects the
  previous incomplete package before running and must pass on the next Ubuntu
  acceptance package before publication. It is not a hardware/playback test.

Shared schema remains13. The metadata table is optional/additive at extension
version1 so prior compatible builds can ignore it. Existing settings, media,
trip merges, bookmarks and camera naming/decoding policies are retained.
Final checks passed423 Rust/3 ignored and145 frontend tests, TypeScript,
interface registry, documentation and version checks. Corrected Ubuntu run
`46068067156` built source `31dde0d`, verified actual bundled H.264/HEVC decoding
with synthetic frames, and published a non-latest isolated prerelease:
https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.0-31dde0d-ubuntu
App version `0.14.0-rc.46068067156`, asset SHA256
`354055bcb053cf0e2d21bffc8ae892be854c1d46b5e86c3d458fee2844196b63`.
Real owner playback/warm-open acceptance remains pending. No new encoding is
needed; close old test instances, play an existing source, then reopen the same
archive once and observe reported metadata reuse. Do not rebuild for this note.
PR21/main/develop and previous acceptance assets remain unchanged; the earlier
incomplete package is marked superseded in its release description.

The latest @alinnastac PR21 reply reports one prepared GPS point from a parking
clip and no previous temporal warnings; it does not explicitly confirm the map
presentation, playback or exact tested commit. No reply was posted by Codex.

## Integration candidate

`feat/0.14-integration` combines the independently extractable changes below,
with proposed source version `0.14.0-rc.1`. Final combined checks passed:
418 Rust tests (3 opt-in ignored), 142 frontend tests, TypeScript, synchronized
version metadata and diff whitespace. Owner commit identities were inspected
for the verified no-reply alias. Protected branches and upstream PR21 remain
unchanged. The original isolated acceptance package was subsequently published;
its missing bundled codec failure and corrected download are recorded above.
The earlier local AppImage build from `183a723` was packaging-only evidence,
not proof of working video decoding. The separate test identity/updater configuration remains in use.
Unknown older applications may ignore fork-only extras: shared-schema access
is not a promise of feature parity with those applications. New unknown manufacturer timing
rules, dedicated parking-location UI and towing-track reconstruction remain
outside the implemented scope. Do not claim those are solved by this candidate.

## Direct media positioning (included in 0.14 test candidate)

`fix/direct-media-position` positions each channel once metadata is available,
before waiting for current data. It uses the shared source target and existing
per-channel timelapse curves, not GPS/filename clock guesses or a fixed delay.
Seek completion/current data gates engine creation; matching positions do not
trigger a second seek/decoder flush. New source transitions publish their real
file/local target instead of a temporary zero. Seeks while loading update the
pending target. Initial frames remain hidden until positioning completes.

TypeScript and 20 targeted transport/recovery/position tests passed. The three
new checks cover metadata readiness without a first frame, no repeated matching
seek, duration bounds, invalid target rejection and individual channel curves.
This does not change a codec, infer timing for unknown cameras, or prove a
hardware performance improvement. Require Ubuntu AppImage packaging plus focused
real playback acceptance before calling it ready. Keep this frontend commit
separable from DB compatibility, settings and GPS-preview indexing.

## GPS preview efficiency (included in 0.14 test candidate)

`perf/gps-preview-index` partitions previously cached points once by the known
concatenated segment durations. Progress messages reuse those buckets instead
of filtering the complete cached track for every unprocessed segment on every
message. Point order, half-open boundaries, partial results and archive/session
isolation are retained. This is camera-independent frontend preparation, not a
new GPS decoder/filter, mode inference or measured hardware throughput claim.
TypeScript and 14 targeted preview/preparation tests passed. The pure helper
checks exact boundaries, zero-duration segments, unsorted input, invalid timing
and one timestamp read per point. The commit has no database or settings code
dependency and can be extracted independently despite the stacked work branch.

## Central settings (included in 0.14 test candidate)

`feat/central-settings` adds an independent frontend commit on the compatibility
branch. One settings dialog routes General, Player, Scan, Review, Timelapse and
Places through a navigation-only store. General/Player sections retain their
existing preference storage and apply changes immediately. FFmpeg reuses the
existing configuration component in the Timelapse section, persisting only a
successfully checked path; Browse/Test/Clear remain explicit actions. The
separate configured-state Timelapse gear is removed; missing-FFmpeg actions open
the central section. Scan/Review/Places currently have no additional global
preferences; their existing per-task/archive controls remain in their views.
No settings schema, archive schema, camera decoder or release feed change is
part of this UI commit. TypeScript and the existing frontend suite passed.

## Schema compatibility (included in 0.14 test candidate)

Owner-authorized work on `feat/archive-schema-compatibility` restores the shared
archive database to upstream schema 13. Known fork schemas 14..17 are checked
against their actual layout, backed up using SQLite (including committed WAL),
and copied into `archive-extras-v1.sqlite` before removing only the known fork
extensions in a transaction. The extra file retains media health, GPS segment
checkpoints/provenance and bookmarks. Places, trips, merges, timelapse records
and archived GPS remain in the schema-13 database. Unknown schemas fail closed.
Do not delete the extra file as a disposable cache; it contains user bookmarks.
Cross-file user-data transactions use DELETE journals with FULL synchronization
for SQLite super-journal atomicity; WAL does not provide that cross-file crash
atomicity. The old application may select WAL again, and compatible open restores
the required journal modes. The archive mutex remains the connection owner.
Do not claim compatibility with applications predating schema 13 or protection
against migrations performed by already published older fork builds themselves.

Validation: 417 Rust tests passed, 3 opt-in tests ignored; the final targeted
conversion checks passed after lock/backup hardening. Conversion fixtures cover
schemas 14..17, retained data, old-writer provenance invalidation, repeated
17-to-13 conversion, unknown layouts and transactional rollback. No owner
archive was opened or modified during these local checks. The later combined
acceptance package is recorded above; that publication does not establish an
owner-validated archive round trip.

The upstream comparison is current at `01e20d6`; protected branches and PR #21
remain unchanged. The following separate commits now implement central settings,
GPS preview indexing and metadata-ready direct positioning. Unknown camera
metadata still does not justify inventing timing profiles or park submodes.

## Commit privacy safeguards

Current feature branch integrates upstream main `01e20d6` before runtime work,
including 70mai support with original ancestry preserved. The isolated parking
GPS correction is now in upstream PR #21 at `775c05f`: explicit P marker,
validated representative file location, no guessed capture/time scaling, no
main-schema change (PR schema 13). Only parking analysis signatures refresh.
Filename/channel offsets up to five seconds and parking trip-boundary policy
remain separate open questions. Do not claim those are fixed or that a parking
file location is a frame-timed route or proof of standstill.

The earlier `feat/media-evidence-validation` base keeps schema 17 and adds the independent
`metadata/evidence.rs` module in commit `8829b0a`. It reuses parsed headers,
reports timing/sample-table findings, skips unsupported fragmented sample
checks and guards zero video timescale before arithmetic. It does not decode
frames or infer a park submode. A clean separate upstream candidate can take
this one commit after the parking contribution; the module passes strict
Clippy on the isolated PR base. The fork retains older Clippy findings in
unchanged timelapse code and existing GPS test borrows; no suppression or
unrelated cleanup is included here.

Validation: isolated PR 391 Rust tests passed (2 opt-in tests ignored), 78
frontend tests, TypeScript and strict Clippy pass. Full fork 414 Rust tests
passed (3 ignored), 134 frontend tests and TypeScript pass. Windows-only
acceptance run `45994068697`, source `81c8cf5`, built, installed and launched
successfully. Artifact `15194514977` uses the separate Evidence Test identity,
settings and empty updater endpoints; no stable release/update was published.
Owner parking playback/location acceptance of this revision is still pending.
Do not rebuild the unchanged runtime for this documentation update.

Owner development sessions use `node scripts/commit-privacy.mjs setup` to set a
repository-local verified no-reply identity and install shared local commit,
message and push guards. Private-address markers stay in local Git configuration.
Other contributors' author identities are retained; existing unrelated hooks are
not overwritten. New clones need setup. This is a prevention measure with a
scoped check of new material, not a full historical-data removal or anonymity
guarantee. AGENTS.md remains the binding entry point. Tooling checks cover this
change without rebuilding the unchanged application or producing installers.

## Upstream-first contribution policy and stability sequence

The owner wants upstream changes incorporated before further application work,
with small contributions eventually making continued fork maintenance optional.
AGENTS.md is binding; `scripts/check-upstream.mjs` and the `Upstream freshness`
PR workflow compare the source head with freshly fetched upstream main. Code
changes require current ancestry; documentation/policy maintenance reports drift
without forcing an application integration. No automatic merge is performed.
For upstream-targeted PRs, the fork workflow needs a manual `source_ref` check of
the contribution branch; their upstream PR event does not run fork CI. Dispatch
availability depends on ordinary default-branch policy promotion. Until then,
use strict local comparison and report the missing CI handoff explicitly.
This policy-only change uses that explicit exception: upstream main01e20d6a
includes70mai support absent from stable fork0.13.0/mainb7d5fd6. A separate
reviewed integration is needed before the next application change. Do not
overwrite newer upstream camera support when extracting fork patches.

VIOFO remains in upstream PR #21 first. Once merged, refresh the remaining
inventory and prepare a short functionality menu for @chrisl8 to select, reorder
or combine. A full-fork demo can be offered optionally, not as a required test.
Do not publish messages or close PR20/21 under this policy-change task.

Reliability follow-ups should come before optional bookmarks/overlays. The
recorded owner acceptance sequence was Linux libva/DMABuf playback workarounds,
then0.5.0 channel-local recovery, stable synchronization during analysis,
health-aware GPS caching and progressive/restartable GPS preparation. Navigation,
bookmarks and layout features were accepted later. Candidate slices are:
archive-switch/session isolation; synchronization/audio/recovery and Linux
compatibility; GPS preparation/invalidation/checkpoints with separately reviewed
migrations. These are source/history-supported priorities, not proof every
VIOFO user suffers the same faults or a new full-app certification.

PR21 adds decoder/timing/validation and map continuity, but does not include the
fork's broader SyncEngine/channel-recovery implementation. Explain that scope
before a merge recommendation. The A129 comparison proves matching reported
positions at common offsets in12 files;15 omitted points remain unexplained,
and full application synchronization was not tested by that diagnostic. Do not
declare the whole camera integration safe solely from the diagnostic result.

## Current checkpoint: stable 0.13.0 and communication-policy maintenance

Stable v0.13.0 was published after the owner merged promotion PR #24 on
2026-11-19. At this review, main and permanent develop both point to `b7d5fd6`.
Older publication/pending-work entries below are historical checkpoints, not
claims that 0.12.0 is still Latest or 0.13.0 remains unpublished.

Branch `docs/contributor-communication` prepares documentation-only 0.13.1-rc.1
for integration into develop. AGENTS.md remains the single binding policy entry
point, now covering current external context, verified references, roles and
upstream decision authority, voluntary cooperation, complete actionable Markdown
handoffs, contributor credit and mandatory draft review. Existing media/privacy,
Codex attribution, author/license, cost cadence, authorization and protected
branch/release safeguards remain in force. CLAUDE.md already directs agents to
AGENTS.md; no parallel communication rulebook is introduced.

The owner's follow-up explicitly adds origin/reuse attribution and efficiency
rules to this same PR/version. AGENTS.md labels @Marcus-P's original basis,
permits adaptations with retained source/revision attribution and identifiable
changes, and separates owner-specific preferences from general project rules.
The same source-credit requirement covers prompts, custom instructions, Skills,
templates and reusable instructions actually derived from the owner's
requirements or concepts, including reuse outside this file. Knowledge
documents and retrieval/RAG sources are expressly excluded from that owner
attribution rule. Supplying a document is not authorship; preserve actual
source rights and verified authorship, and keep unknown authorship unknown.
Non-public knowledge content and identifying metadata stay private; task-use
permission does not authorize publication, public indexing or third-party upload. Private-source attribution does
not authorize publishing private prompts/chat or inventing public source links.
Inherited/independent contributions remain distinct. The MIT license and other
contributors' notices are unchanged. Verification
must have a risk/question, minimum useful evidence and stopping condition;
mandatory checks remain required. Reuse valid evidence and known owner context,
and optimize machine time together with owner effort. No personality profile
or private discussion is copied into the policy.

Privacy clarification: the owner permits relevant media basenames, but technical
findings must not add real-world identification, location/routine links or
private device/account metadata, including through combined disclosures.
Review/minimize result fields and new-commit author/committer metadata. Use the
verified public handle/no-reply identity for new owner commits unless otherwise
authorized, retain contributor/license attribution, and never rewrite published
history without explicit approval. A marker-based review of this PR's current
13 changed files and local diagnostic-package copies found no known private
coordinate/path/host markers; it is not a full-history or reidentification audit.

Public upstream PR12/17/20/21 descriptions, discussion/review channels and the
owner's two referenced coordination comments were checked on 2026-11-24. Those
comments demonstrate optional coordination/support and recognition of the
upstream maintainer's choice. General rules retain those principles without
copying discussion or private chat content. Preparing this policy is not
permission to post or edit upstream comments or to merge either project.

Windows 10 evidence is also updated: the owner installed the required HEVC
codec, encoded Front-only 8x for all segments of two recognized trips in the
full fork, and confirmed finished-output playback. The screenshot shows Intel/
QSV encoding, D3D11VA decoding and CPU scaling with two threads; completion is
confirmed by the owner's report, not inferred from the in-progress image. Exact
GPU model and codec edition/purchase route are unknown. Do not generalize to
all channels, tiers or Windows 10 devices. This does not validate isolated
upstream PR21 or the standalone VIOFO diagnostic on Windows 10. The owner can
test Windows 10, Windows 11 and Ubuntu 24.04 LTS; physical macOS testing remains
unavailable. Historical untested-at-the-time notes below are superseded for
this specific workload, not rewritten as broader acceptance.

Only documentation/link/format, version consistency and CI scope checks apply.
No runtime code, dependencies, schema, workflows or architecture change; no
frontend/Rust suites, installer builds or new acceptance tests are needed.
The owner retains merge authority. After integration acceptance, prepare a
separate stable 0.13.1 promotion under VERSIONING.md; a main merge triggers the
existing installer publication workflow. No release or merge is authorized by
this documentation request alone.

## Published 0.12.0 and the remaining performance scope

The owner merged promotion PR #22 as `6fd867e` on 2026-11-18. Release run
44365307354 succeeded. Stable v0.12.0 is Latest Release, with thirteen nonempty
durable assets. Five package checksums match GitHub's SHA-256 metadata; the
Ubuntu DEB, Windows setup and experimental universal Mac DMG were downloaded
and verified. The DEB embeds stable 0.12.0, and the live updater recognizes it as
newer than the accepted RC on all three targets. Original license/provenance
notices match the previous release. At that publication checkpoint, main and permanent develop both pointed to
`6fd867e` on GitHub and were synchronized without a force push.

The owner's Linux VA-API and Windows D3D11VA + AMF Front/16x tests and finished
playback are accepted. Other hardware remains separately unverified; Mac is
experimental. No further manual encoding is needed for this published release.
Old acceptance artifacts from known superseded runs can be removed after the
verified publication; keep durable release assets and useful check history.

### 0.13.0 acceptance complete; stable promotion prepared

The owner merged PR #23 into permanent develop as `ff8f64f` on 2026-11-19,
from `feat/automatic-performance-calibration`.
Accepted application head is `78e53f0`; CI run 44380011070 passed scope, Linux,
Windows, universal macOS and the required ubuntu gate. Acceptance packages use
0.13.0-rc.44380011070. The local AppImage/DEB build also completed and installer
validation passed. See the [performance plan](PERFORMANCE_PLAN.md) for bounded
measurement, local cache and conservative memory/backoff limits.

The owner accepted Windows 11 x64 / Radeon 780M Front/8x encoding and finished
playback. The running screenshots show D3D11VA decoding, AMF GPU scaling and
AMF encoding, about 100% Video Codec utilization and about 3–4% CPU use.
No exact final Windows elapsed time or controlled same-workload speedup was
reported. Ubuntu 24.04 LTS / Intel UHD CML GT2 Interior/16x also completed:
the owner reported about five to six minutes and correct finished playback;
the running screenshot shows VA-API decoding/encoding. That report does not
separately establish cache reuse, selected scaler, increased concurrency or
absence of transient fallback. No additional owner encoding run is required.
macOS universal packaging and basic launch passed CI; physical Mac/GPU
acceptance remains unavailable, so macOS remains experimental.

The `release/0.13.0` branch includes that develop integration merge and finalizes
stable version metadata plus these acceptance notes. Application code remains
identical to accepted head `78e53f0`. Its promotion PR targets main; only the
owner merges to main. Stable 0.13.0 is not published until the subsequent main
release workflow succeeds. The protected promotion PR runs its normal required
CI once; no extra owner encoding or standalone documentation build is needed.

Local validation included 134 frontend tests/build, Rust tests and explicit
real-FFmpeg sample/all-channel/all-tier integration checks. After the final
backoff guard, all 139 targeted timelapse tests passed; the final hosted CI also
passed every platform. Source-version placeholders were restored after unique RC
packaging. Preserve current test downloads until stable publication is verified.

## Stable 0.12.0 promotion: Linux and Windows accepted

The owner merged feature PR #21 into permanent develop as `9aabc9d` on
2026-11-18. Main remains published 0.11.0 at `fc0fbe8`. Release branch
`release/0.12.0` starts at that develop merge, preserves the Linux acceptance
records and finalizes synchronized version entries/release notes as 0.12.0.
Application/decoder/encoder code still matches accepted feature head `52c3fc9`.

The owner accepted the revised Ubuntu Intel UHD/CML GT2 Front/16x workload:
the log shows VA-API decoding/scaling/encoding, successful completion in 850.6s
without processing fallback, and correct finished-output playback was confirmed.

Windows 11 x64 / Radeon 780M acceptance is now also confirmed. The FFmpeg Test
reported AMD / AMF encoding and GPU / D3D11VA decoding. The running Front/16x
screenshot showed those same profiles; the owner then confirmed completion and
problem-free playback. The trip was reported as 23m54s / approximately 11 GB;
Front conversion took an estimated two to three minutes. The size is a trip
report, not a verified Front-only file-size measurement. No saved Windows run
log or controlled benchmark was collected; do not claim exact stage times or
log-proven absence of transient fallback. No further owner encoding is needed.
Other GPUs, Windows Intel/QSV and macOS hardware remain separately unverified.

Prepare the main promotion PR from release/0.12.0, with one required integration
CI run. The Windows test installer 0.12.0-rc.44263923946 and the release branch
have identical application code. Only acceptance docs, release notes and version
metadata changed after the accepted build. Do not repeat owner playback/GPU
tests for those changes. The final main release automatically builds/publishes
all three platform installers after the owner's merge. RC → stable installation
ordering is documented and tested. Keep develop permanent and synchronize it
after stable promotion. Do not merge main without explicit owner authorization.

### On hold: further Windows throughput tuning

The owner asked about a snapshot of roughly 51% video-codec utilization with
12% aggregate CPU use. CPU scaling/filtering is currently limited to two threads
on the hardware-decode path; individual core saturation, transfer/scheduling and
codec-engine utilization need measurement before identifying a bottleneck.
GPU scaling, thread tuning or additional concurrency are possible follow-ups,
not part of this accepted release. Do not raise memory/queue/concurrency limits
or promise a speedup without comparable timed tests and stability evidence.

## GPU decoding follow-up (0.12.0 acceptance preparation)

Published v0.11.0/main and permanent develop match at `fc0fbe8`.
The owner confirmed completion and correct playback of all nine Windows AMF
outputs; no further Windows encoding acceptance is requested at this checkpoint.
The authorized follow-up is isolated on `feat/gpu-decode-pipeline` from develop.
It probes decoder APIs rather than model names: D3D11VA on Windows, VA-API on
Linux, CUDA for NVENC and experimental VideoToolbox. Linux VA-API first tries
hardware frames through scaling/encoding; host-filter variants retain native
8/10-bit frame download formats. Processing errors retry software processing
with the same encoder, then retain the established CPU encoder fallback.
Probe revision 6 invalidates prior results while preserving the FFmpeg path.

On 2026-11-18 the owner installed 0.12.0-rc.44180688812 on the Intel UHD/CML
GT2 Ubuntu 24.04 LTS notebook. Checksum verification and upgrade from 0.11.0
succeeded; Debian used 0.12.0~rc.44180688812. The synthetic probe reports VA-API
for encoding and decoding. All three real 8x channel jobs completed and the
owner confirmed correct 8x playback. However, the long run logged a hardware
processing failure in the filter graph: "Cannot allocate memory". The same-GPU-
encoder/software-processing fallback activated and remains active for subsequent
jobs in that batch. Therefore this confirms working recovery/output playback,
not sustained GPU decoding on this memory-constrained notebook. The failure does
not establish whether host RAM, driver/surface allocation or filtering caused it.
Front/Interior/Rear elapsed times were approximately 69m20s / 21m44s / 36m50s;
these include retry work and are not a controlled performance comparison.
Investigate bounded decoder/filter surface allocation before claiming the long
GPU-decoding path accepted. The expected NVENC rejection on an Intel-only system
is separate from the memory error. No new encoding is requested from the owner
at this checkpoint. Windows D3D11VA decoding remains untested on owner hardware.
Prior encoding/playback acceptance remains valid;
no GPU speedup or universal hardware certification is claimed. Settings and
progress name the selected/requested decode profile, not measured GPU activity.
Source preview is 0.12.0-rc.2; acceptance CI stamps a unique numeric run ID.
Stable promotion will be 0.12.0 after acceptance. Debian uses ~rc.N and the
updater handles RC → stable; these are permanent versioning rules. No main
merge, upstream update or stable publication of this follow-up is authorized yet.

Local checks: 378 Rust unit tests pass (two opt-in tests ignored), 134 frontend
tests and the production build pass. Twenty-eight CI/version-policy tests and
twelve native-packaging helper tests pass, including real Debian RC/stable ordering.
Native CI run 44180688812 passed Ubuntu AppImage/DEB build and installation,
Windows installation/version/basic launch, universal Mac package/signature/basic
launch and the required ubuntu gate. Preserve these test downloads until a
replacement is verified. The remaining decoding issue above is hardware runtime
acceptance, not a failed package build. PR #21 targets develop; no merge or
stable publication is authorized by the playback confirmation alone.

### Memory follow-up implementation (new acceptance pending)

The owner authorized fixing the runtime memory failure on 2026-11-18. FFmpeg
6.1 VA-API VPP uses a fixed ten-surface pool by default; exhaustion returns an
allocation failure without proving that host RAM is exhausted. Equal input and
output size/format bypasses VPP, which the original Full-HD → Full-HD probe
could do. Sources and limits are documented in the decoding test guide.

The follow-up explicitly reserves 4 + 16 VA-API scaler surfaces, sets encoder
async depth to one, and uses one hardware decoder thread, eight extra decoder
surfaces and two complex-filter threads. These are API-based settings, not GPU
model rules. The finite Full-HD/NV12 source is retained; the processing test now
loops eight times, resizes to 720p and accelerates 8x with CFR output. Real
hardware-decoding jobs first test up to eight seconds of their actual first
source at production scaling under a twenty-second wall deadline. Fallback
therefore occurs before a full source copy/encode when that sample fails.
Preflight checks actual hardware decoder selection; bounded stderr capture
retains the last format-selection evidence even with verbose per-frame output.
Cancellation preserves its sentinel and existing accepted output is untouched.
Each attempt logs encoder, decoder and software-scaling state.

382 Rust unit tests pass (two opt-in tests ignored), including probe coverage,
real-input limits, cancellation/output preservation and bounded decoder evidence.
The real synthetic FFmpeg regression also passes all nine channel/tier outputs
in about two minutes. New native package CI is pending for this follow-up; no
claim of a physical GPU fix follows from cloud tests. Keep
main/develop and upstream PR unchanged. Next owner checkpoint is one short
Front/8x trip on the Ubuntu notebook, not the whole 76-minute three-channel trip.

### Revised Ubuntu RC: real 16x Front completion (2026-11-18)

After installing the revised acceptance build 0.12.0-rc.44263923946, the owner
ran one Front/16x job on the Intel UHD/CML GT2 Ubuntu notebook. The supplied log
records `encoder=hevc_vaapi decoder=vaapi software-scale=false`, followed by
successful job completion after 850.6 seconds (14m10.6s). No hardware-processing
failure, real-input preflight failure, memory error or CPU-processing retry is
present in this log. This is positive real-workload evidence for the VA-API
path after the memory follow-up, not just a synthetic probe result. The logged
`segments=9` denotes speed-curve windows (`curve.len()`), not nine camera files.
Subsequent HTTP/range requests opened the generated 16x Front output. The owner
then explicitly confirmed that the finished 16x video plays without problems.
The revised Linux Front/16x workload and playback are accepted. Windows D3D11VA acceptance remains pending. This is
not a controlled speed comparison with the earlier 8x fallback run.

CI run 44263923946 passed every native package job and the required ubuntu gate.
No additional encoding, build or stable merge is needed to review this log.
Next: the owner can merge the green feature PR #21 into permanent develop.
Then prepare the finalized 0.12.0 stable promotion for owner review. Preserve
main until explicit promotion authorization; no new encoding test is required
for this accepted Linux workload. Windows D3D11VA remains separately untested.

## GPU timelapse production release (0.11.0)

The owner authorized completing and publishing the next stable release on
2026-11-17 after the Windows acceptance checkpoint. Use **0.11.0**, one MINOR
increment from published 0.10.3/main `62d014e`, with no extra increment when
integrating into permanent develop. Feature PR #19 targets develop; after full
CI, integrate and prepare develop → owner-protected main. Do not bypass main
protection. That main push automatically builds/publishes durable Ubuntu
AppImage/DEB, Windows x64 and experimental universal Mac installers.

Selection is capability-based, not a GPU-model allowlist: verified NVENC, AMF,
Windows Intel Quick Sync, Linux VA-API, finally CPU/libx265. Every GPU uses a
finite one-second Full-HD NV12 source and drains both probe stages to EOF, with
a ten-second deadline per stage. If CUDA processing or VA-API GPU scaling fails
the probe, a second profile checks CPU processing with the same GPU encoder.
The verified render device/profile is persisted and used for real jobs; probe
revision 4 invalidates older flags without losing the configured path. AMF
production uses NV12. QSV derives a hardware Intel D3D11 session. AMF/QSV/VA-API
default to one job. Hardware failure in a real job retries once on CPU and later
jobs stay on CPU; cancellation skips retry. English labels name the actual API.
There is no NPU integration, new dependency, archive migration or media rewrite.

Owner-reported hardware evidence:

- Intel UHD Graphics (Comet Lake / CML GT2), Ubuntu 24.04 LTS, FFmpeg 6.1.1:
  completed real encoding and playable 8x output confirmed. Installing Ubuntu's
  `intel-media-va-driver-non-free` resolved an initial `scale_vaapi` failure.
  CPU load 75–85% and some swapping were observed, without a clear speed gain.
- AMD Radeon 780M (Ryzen 9 8945HS), Windows 11 x64, driver 32.0.12033.1030:
  finite 30-frame Full-HD NV12 diagnostic passed after the tiny two-frame probe
  stalled. The updated app's AMF probe passes and a real Front/8x job is observed
  progressing. The owner subsequently confirmed all nine jobs completed and
  their outputs play correctly. No controlled speed comparison was performed.
- NVIDIA/NVENC and Windows Intel/QSV are implemented with automated checks; no
  owner hardware acceptance for these paths is claimed. No controlled speed
  comparison, universal GPU support or Mac GPU certification follows.

373 local Rust tests pass (two ignored), TypeScript/production build and the
relevant CI policy/interface/version/docs checks pass. Earlier frontend 132-test
and real synthetic CPU FFmpeg nine-output checks remain established. The
Windows-only acceptance run 44137617845 passed build and silent install validation
for functional commit `884713e`. It intentionally did not emit the required full
CI gate. After owner release authorization, run the normal complete CI on the
final head, then preserve develop and main's normal checked merge sequence.

[GPU compatibility and reports](GPU_COMPATIBILITY.md) and a GitHub hardware-test
issue form document evidence levels and invite other setups. Replies may take
days. Users run follow-up tests locally; no automatic remote access or issue-
monitoring service is introduced. Keep user recordings/paths out of public logs.
Carry shared functional commit `884713e` into upstream PR #20, preserving Chris'
version, dependencies, updater and release configuration. The optional Windows-
only manual workflow remains available for future acceptance checkpoints, while
normal CI/releases keep all platform packages and the required aggregate gate.

### On hold: further GPU throughput work

Measure comparable CPU/GPU runs before promising faster conversion. GPU decoding
and additional transfer/filter optimizations are separate follow-ups; the current
change establishes verified encoding compatibility and preserves accepted output.

## Counter-free VIOFO filename compatibility (0.10.3 preparation)

The owner supplied A229 Pro archive filenames without the sequence counter;
0.10.2 rejected them because its VIOFO recognizer required nonempty digits before
the F/I/R channel. `fix/viofo-legacy-filenames` starts from current published
0.10.2/main `b5bd724`. The recognizer now parses the known timestamp/channel
shape with an optional counter and independent parking marker, per file rather
than selecting one pattern for an entire folder or guessing a firmware version.
Numbered/unnumbered recordings may coexist, with the same stable timestamp/mode
group keys. Mixed MP4/channel/parking case is accepted; invalid dates, channels,
markers and Unicode suffixes are safely rejected. Other camera parsers remain.

The centralized recognition already serves Auto/manual VIOFO scan, GPS dispatch,
GPS filename/UTC alignment and timelapse sibling lookup. Tests exercise these
paths, normal/parking separation and missing siblings. 357 Rust tests pass (two
ignored), plus the explicit real-FFmpeg integration test produces all nine valid
HEVC F/I/R × 8x/16x/60x outputs from mixed filename generations, with live progress
and multiple encoding windows. These are synthetic/structural checks, not a new
real-camera firmware certification. Encoder logic, ETA, archive schema and GPS
byte parser are unchanged; media need not be renamed or rewritten.

The owner also requested a historical A229 Pro firmware-changelog review. Keep
vendor release-note evidence separate from owner-observed filenames: recording
dates do not identify firmware releases, and a missing changelog entry is not
proof of incompatibility. Do not claim that every historical firmware version
was tested. [Filename compatibility](VIOFO_FILENAMES.md) records the supported
structure and evidence limits; attach the firmware-history review to the PR.
Prepare this PATCH through permanent develop, then owner-controlled main, with
one proposed 0.10.3 version and mandatory release notes.

## Timelapse recovery and develop integration (0.10.2 preparation)

The owner confirmed installed 0.10.1 and supplied timelapse logs showing
all F/I/R jobs skipped as "no files" before encoding. The scanner recognized
VIOFO through a separate entry point, while timelapse's sibling lookup used the
legacy naming registry. Auto-detection now recognizes VIOFO centrally, retaining
per-channel sequence differences and separating parking/normal siblings.

The shared fix also runs bounded synthetic GPU encode/decode/scale tests and a
CPU encoder test when GPU use is unavailable, instead of trusting `-encoders`.
An optional machine-settings probe revision invalidates older list-only flags;
configured paths are retained. Every batch rechecks runtime availability. A GPU
job may retry once on CPU; subsequent batch jobs stay on CPU, with capped pools.
Cancellation skips fallback, and completion metadata records the actual encoder.
The Timelapse table exposes saved per-job errors. No original footage, archive
migration, GPS parser, updater or release dependency changes are introduced.

Local validation: 349 Rust tests pass (two pre-existing/opt-in tests ignored),
plus the opt-in real FFmpeg synthetic test produces nine valid MP4s spanning
F/I/R and 8x/16x/60x across two source segments. The cloud has no working NVIDIA
GPU: this exercises rejection of list-only NVENC and working CPU encoding, not
positive GPU hardware certification. TypeScript/production build and IPC checks
pass. The owner accepted that VIOFO encoding now runs on Ubuntu and authorized stable
promotion after adding live ETA, without a further manual acceptance gate.
The earlier ETA used only whole-job counts (two completed attempts), leaving
long CPU jobs at 0% / calculating. FFmpeg stdout now reports bounded, incremental
phase progress while stderr retains its bounded diagnostic tail. The UI shows
per-phase video duration/progress, CPU/GPU choice, elapsed time and approximate
current-step ETA; stale updates suppress that ETA. Multi-window offsets share
one encoding-phase clock. Batch estimates become available after one finished
attempt. Encoding quality/preset, playback and GPS remain unchanged.
Four ETA tests, two native progress-parser tests, a Chromium check of the actual
Timelapse view, and a real FFmpeg test across fixed and multi-window tiers pass.
The component check covers zero finished jobs, live ETA updates, stale-update
handling and stage resets. Native package CI for this follow-up is required.
See [the focused test](testing/TIMELAPSE_0102.md) for optional later checks.

`develop` was created from current stable `01252b1` (0.10.1); work is isolated on
`fix/viofo-timelapse`. Preserve develop permanently. Prepare bugfix → develop,
then owner-controlled develop → main with one proposed PATCH increment, 0.10.2.
See [branch inventory](BRANCH_WORKFLOW.md) for merged branches and upstream work.
The existing upstream PR is #20 (not the historical closed #16). Carry the shared
functional fix there while retaining Chris' version, dependencies and release
configuration. Separate optional installation telemetry remains on hold.

## Windows release download recovery (0.10.1 preparation)

The owner merged download-statistics PR #13 as `a0eae9b`. Release run
42582001678 failed twice on the NSIS 3.11 archive URL with HTTP 504 after
successful Windows compilation; macOS packaging succeeded, and Ubuntu publication
was skipped because it depends on the desktop jobs. This is not evidence that
0.10.0 was published. Latest Release remains the source of published downloads.

The recovery prefetches the exact Tauri CLI 2.10.1 NSIS archive/plugin through
GitHub's Release API, verifies pinned SHA-256 hashes, and prepares the existing
Windows-local Tauri tool directory before compilation. Only download transport
failures retry (at most three attempts per asset); a checksum mismatch fails
immediately. Future CLI upgrades require reviewing the tool pins/required files.
No persistent cache, duplicate tool artifact, app dependency or media change is
introduced. Native failure annotations now retain the last 8,000 characters in
eight entries so the cause is visible within GitHub's first ten annotations.
Packaging tooling explicitly selects installer validation and CI policy checks,
without repeating unchanged application unit suites or dependency audits. Unknown
workflow changes still fail closed. Offline helper/diagnostic tests and real
upstream tool download/preparation are relevant checks; only native CI can confirm Windows packaging. Main publication
still builds all three platforms after the owner merges. Keep current release
transfers until publication succeeds or a verified replacement supersedes them.

## Download statistics (0.10.0 preparation)

The owner authorized an English Settings information panel using GitHub's public
release counters. This replaces no updater and adds no installation telemetry.
Load statistics is on demand, with bounded pagination, a fifteen-minute cache,
explicit refresh/error handling and retained figures on failed refresh. The UI
shows platform totals, release totals and individual filenames/formats/counts.
Drafts/prereleases and non-package assets are excluded. Package OS targets are
not detected user operating systems; repeated/own/automated downloads count too.
A feedback invitation opens a new GitHub issue for the user to submit themselves.
No app/installation identifiers, media, GPS or usage reports are sent. The broader
opt-in installation/update telemetry idea remains on hold, not implemented.
Only frontend, documentation and version checks are relevant; native code,
updater, archive schema and accepted playback remain unchanged.

## Development tooling attribution (0.9.1 documentation follow-up)

The README's fork-development acknowledgement now names **Codex, OpenAI's coding
agent**, replacing the imprecise ChatGPT tool label. It separately records the
maintainer's requirements, sample footage, hands-on testing and final acceptance.
The provenance paragraph in THIRD_PARTY_NOTICES.md uses the same wording; original
upstream/contributor credit, logos/icons and copyright/license terms are retained.
Historical records remain historical rather than receiving a global word replacement.

This is documentation plus a synchronized PATCH version only, under the owner's
every-merge increment rule, with mandatory release notes. Run documentation/link,
format and version/scope checks; no frontend/Rust suite, installer build or test
artifact is needed for this PR. The existing main publication policy still builds
all platform packages once after an owner merge to embed the new version.
Previously accepted 0.9.0 playback/overlay behaviour remains established.

## Overlay layout preparation (0.9.0)

Work is isolated on `feat/overlay-camera-layout`, based on main `e476f64`
(owner-merged PR #10, published stable 0.8.2). At the start of this work GitHub
had `main` and the active upstream contribution branch; no `develop` existed.
Do not create/reset a development branch or change stable on that assumption.
0.9.0 is the backwards-compatible feature candidate; a possible 1.0 decision is
deferred until acceptance. The owner authorized preparing the next stable PR
after the final Reset crop adjustment; the stable merge remains owner-only.

Classic remains the default and retains saved grid proportions. Overlay uses
Front as the background, Rear in a transparent-corner mirror mask and Interior
as an independently movable/resizable layer. Unknown labels are supported;
without visible Front the first visible camera is the background. Visibility,
map, media-health recovery, audio ownership and SyncEngine are retained.

The editor separates frame position/size from cover-fit, aspect-preserving video
crop. Each layer has normalized placement/crop, shape and stacking. Save commits
the draft to existing machine-local layout storage; Cancel discards it and reset
is a draft until saved. Switching layouts changes CSS on the same keyed video
elements, without reloading sources or changing the sync master. Single-camera
fullscreen temporarily removes the crop/mask and restores it on exit. Dashboard
fullscreen retains the composition. Database schema 17/parser 8 and media files
are unchanged; no new native dependency or video export is introduced.

The initial 120 frontend tests, TypeScript/production build, IPC registration checks and
documentation/version checks pass locally. Focused geometry/storage tests and
local Chromium harnesses (including the full PlayerShell) with synthetic
H.264 footage verify mask clipping, frame/crop independence, stable video nodes
and SyncEngine with zero source reloads, Save/Cancel, mode restoration, Play/Pause,
seeking, automatic segment advance, Settings Save/Cancel, fullscreen and
hidden-camera fallback. These checks
do not establish real VIOFO/HEVC or WebKitGTK/macOS compatibility for the new mask.
The owner's initial overlay test was positive, with a specific follow-up that
Rear's visible vertical area was not readily adjustable. Explicit horizontal and
vertical crop-position sliders now select the visible region (Bottom / road
aligns the lower part of Rear). Changing zoom or a position slider also selects
crop-drag mode automatically, avoiding the prior Move frame default when zooming.
The follow-up passes ten focused geometry/storage tests and the frontend build.
A synthetic Chromium pixel check confirms Top selects blue sky, Bottom selects
gray road and additional zoom retains that lower region; frame/Front remain
unchanged, crop dragging works after zoom, saved positions restore and no video
source reload occurs. No additional native or CI package build was run.
The owner confirmed the crop-position follow-up works. Preserve that acceptance.
Their next screenshot shows the rear video escaping the rounded mirror and
covering its border. The fix explicitly clips both the frame surface and the
oversized video itself (in video-local coordinates), adds the prefixed WebKit
clip/alpha-surface mask, and draws the border as a separate layer above video.
It does not change saved positions/crops or the decoder/sync configuration.
Twelve focused tests and the frontend build pass. A Chromium pixel check verifies
Front at corners/outside, Rear only inside and the gray frame above Rear; the
video's own mask still passes with ancestor clipping deliberately disabled and
at 1x/4x/8x with extreme crop offsets. Video elements/sources are retained.
WebKitGTK is not installed in this cloud image. The owner subsequently confirmed
the mirror mask holds after zooming/panning, both paused and playing, on the
requested Ubuntu test. Treat that result and the earlier crop acceptance as
established. The final Reset crop follow-up uses the same complete crop update
path as zoom/position controls: zoom returns to 100%, both offsets return to
center and direct crop dragging remains selected. The UI labels centered axes
explicitly. Frame placement/size and other cameras remain unchanged. Reset overlay
still restores all layer defaults as a draft; Cancel preserves the saved layout.
The final Reset crop browser check confirms both sliders return to Center/50%,
zoom returns to 100% and the rendered video's center aligns with its stationary
frame. It also checks other-camera isolation, Cancel restoring old offsets,
Save/reload persistence, and Reset overlay clearing every layer's crop. The
production build and documentation/version checks pass. Prepare one PR to main;
allow its normal required checks to run once and record their actual result.
Do not repeat accepted crop, Classic/Overlay, GPS or bookmark workflows.
Existing accepted playback/GPS tests remain valid; do not request their full repetition.

Respect the owner's work cadence: at most two hours active work followed, if
unfinished, by five hours with no builds/CI/background work. Finish earlier when
complete. Keep this frontend change's checks targeted and avoid generating all
platform acceptance packages simply to share a source branch. User test commands
are in [the overlay acceptance guide](testing/OVERLAY_LAYOUT.md).

## Releases and documentation status

[Latest Release](https://github.com/Marcus-P/trip-viewer/releases/latest) is the
authority for the currently published stable download. A checkout's version in
`RELEASE_VERSION`, an open PR or a CI artifact is not proof of publication.
Keep current-download links and installation commands independent of a manually
maintained "latest version" number; resolve one published tag before downloading.

Release record: the owner accepted the final 0.6.0 integration test and merged
[PR #4](https://github.com/Marcus-P/trip-viewer/pull/4) as
`865bfcd841cfd7e1be6a54799943ac06f7b1f80a`. The final PR CI and
[merged-tree release run 39664733283](https://github.com/Marcus-P/trip-viewer/actions/runs/39664733283)
passed. [Stable 0.6.0](https://github.com/Marcus-P/trip-viewer/releases/tag/v0.6.0)
was published with ten assets; its tag points to that merge commit. The downloaded
checksum manifest matched GitHub asset digests for both AppImage and bundle.
The [acceptance record](FINAL_060_CHECK.md) is complete, not a pending test or merge.

The owner merged [PR #5](https://github.com/Marcus-P/trip-viewer/pull/5) as
`9b9ce06edc1ce51eab97e4b8cf19f8659d84d25d` after the successful
[final PR CI](https://github.com/Marcus-P/trip-viewer/actions/runs/39676647941).
The [merged-tree release run](https://github.com/Marcus-P/trip-viewer/actions/runs/39680040761)
also passed. [Stable 0.7.0](https://github.com/Marcus-P/trip-viewer/releases/tag/v0.7.0)
was published with eleven assets, including the Ubuntu Debian installer; its tag
points to the merge commit. It combines the documentation correction with GUI
installation, published-release awareness, relevant CI selection and the
consistency fixes in [the review](CONSISTENCY_REVIEW.md). No 0.6.1 release was
published.

The owner then merged [PR #6](https://github.com/Marcus-P/trip-viewer/pull/6) as
`e14cb67f36b210defaf884b88aca840a8ea9bf3c`. Its lightweight documentation/version
CI passed, and the [release workflow](https://github.com/Marcus-P/trip-viewer/actions/runs/39681561876)
successfully published [0.7.1](https://github.com/Marcus-P/trip-viewer/releases/tag/v0.7.1).
It records the storage policy and handoff without changing application behaviour.

Current download/install guidance must stay version-neutral and link to Latest
Release. Old release/merge narratives belong in release notes and project records;
they confused the owner when placed under the README's Download and install heading.
The documentation follow-up removes those distractions from installation guidance
while preserving authorship, license material and useful compatibility warnings.

The owner explicitly retained an increment and mandatory release notes for every
merge, including pure documentation. PR checks must still be relevant: docs plus
version-only metadata use lightweight checks and no test package. Their merged
release builds packages once to embed the new version. Do not repeat accepted
playback tests for a docs edit. Preserve this preference in subsequent work.

## Main publication and storage follow-up

The owner merged [PR #8](https://github.com/Marcus-P/trip-viewer/pull/8) as
`51695488f810301e7206764765bc85af87ecd814` after its final PR CI passed. The
[merged release workflow](https://github.com/Marcus-P/trip-viewer/actions/runs/39987838679)
successfully published 0.8.0 for all three platforms. Its tag points to that
merge; the thirteen expected assets and all five package checksums were verified.
Ubuntu was not omitted: Windows/Mac native packages finish before the Ubuntu
job builds the Debian installer, AppImage and bundle, then publishes all platforms.

The owner requested durable downloads for every main push, plus obsolete Actions
storage cleanup. The 0.8.1 follow-up removes the version-file path filter and
adds lightweight immutable-release planning before native builds. Version-changing
merges publish stable vX.Y.Z; additional unchanged-version main commits publish
main-<full SHA> prereleases. A push builds its final head. Snapshots retain the
app version and exact commit identity, never overwrite published assets and do
not enter Latest Release or stable update hints. Existing tags stop the pipeline
before expensive builds. Keep original media, package licenses and accepted
Windows 11/Ubuntu playback evidence unchanged.

Permanent installers belong in Releases. Temporary Windows/Mac handoffs remain
one day and are removed after publication; large Ubuntu packages stay within the
publishing job. Remove obsolete own PR artifacts after verified publication,
preserving active release transfers and useful CI history; no build cache is added.
The first cleanup removed three obsolete acceptance artifacts (20,637,195 bytes).
After publication was verified, the obsolete PR #8 and completed PR #9 test
packages and a leftover transfer were removed. The final API inventory at that
handoff reported zero Actions artifacts and zero caches; active later acceptance
downloads must still be retained until no longer needed.

## Archive selection and remembered folders (0.8.2 follow-up)

The owner merged PR #9 as `97e1858262b6c255ad637c1116455358f4312d63`.
Its [release run](https://github.com/Marcus-P/trip-viewer/actions/runs/40010611521)
succeeded and published 0.8.1. The next PATCH fixes archive switching/reloading
and remembered folder choices in both the fork and prepared upstream contribution.

The old scan path set status to loading then immediately reset it to idle when
clearing errors. It retained the previous library/player/cache state, gated
startup scanning on idle, and accepted delayed replies without archive identity.
The shared navigation service now serializes native opens, scans every new
archive session (including reselecting one path), restores startup state without
overwriting a newer choice, and discards obsolete replies. Scan errors finish
loading visibly. Import completion requests a fresh scan after any older one.
The active archive is cleared from playback/cache state before displaying its
new library. GPS and archive-only/metadata results are scoped to their session.

The existing backend last_archive setting is preserved and tested across reloads.
The native slot switches only after settings save succeeds; failed saves retain
the old in-memory settings. A native scan-root check prevents queued old scans
from persisting/garbage-collecting an unrelated newly selected archive.
Picker locations are persisted separately for archive and import source; an
explicit active archive path takes precedence, and Cancel changes neither.
No original recordings, database schema, GPS parser or upstream updater change.

Before the owner merges the fork fix or publishes the refreshed upstream PR,
request the small real-world test: open A, then B without Reload, verify B's
recordings, restart into B and confirm the picker starts there. Keep the upstream
handoff paused until this acceptance. Preserve PR #16 while its replacement is
unpublished; upstream metadata edits remain HTTP 403 for the integration.

## Windows/Mac distribution implementation record

Published 0.7.2 followed the owner's merge of
[PR #7](https://github.com/Marcus-P/trip-viewer/pull/7). Current work branches from
that main tree and prepares **0.8.0** for Windows 10/11 x64 and experimental macOS
11+ Intel/Apple Silicon, retaining the Ubuntu packages. This is an authorized
platform-distribution change, not a new claim of camera compatibility.

- On 2026-10-23 the owner confirmed Trip Viewer works on Windows 11 x64 without
  installing another codec/plugin. Treat that result as accepted; do not request
  a repeat for documentation changes or infer an exhaustive per-feature matrix.
  Windows 11 is the recommended Windows platform. On Windows 10 the linked OEM
  HEVC Store extension was unavailable; the general paid extension was offered
  for €0.99. Playback after purchase is untested and must remain labeled as such.
  Use the Store’s displayed price rather than promising a fixed amount. The
  owner chose documentation of this limit instead of a VLC/player rewrite.
- No Mac tester is available. The universal DMG is explicitly experimental and
  ad-hoc signed without Apple notarization. Native compilation, architecture,
  package notices/signature/contents and basic launch checks are automated;
  inspect actual PR job results before claiming success. No new Mac video/GPS
  functional validation is established. SD-card auto-detection remains absent on
  Mac; use manual folder selection. Original-recording/media behaviour is kept.
- Windows NSIS installs for the current account, bootstraps missing WebView2 and
  blocks installer downgrades. HEVC support remains a host codec/driver requirement,
  separate from WebView2. No publisher-signing key is configured.
- The native get_install_target command selects exact release assets for the
  compiled target. Unsupported architectures retain a release-page fallback.
  Raw API response caching is shared without mixing platform-specific selections.
- The owner requested moving the existing camera checkboxes from the player
  header into Settings alongside the map. Settings → Display layout now groups
  Front/Interior/Rear, additional archive channel labels and Show map behind the
  existing Save/Cancel controls. The existing layout storage key and saved camera
  choices are retained; a layout notification updates the mounted player after
  Save. Playback/GPS/sync algorithms and native code are unchanged. This remains
  part of the same 0.8.0 PR, with no additional version increment.
- The reused Windows/Mac packaging workflow runs native Rust tests only when
  backend checks are selected. PR artifacts contain one installer per platform
  for seven days. Publishing rebuilds the merged native packages once, transfers
  only the small installers for at most one day and deletes transfers on success;
  large Ubuntu assets stay in the publishing job. No Actions cache is added.
- The existing required ubuntu status becomes the final aggregate gate over all
  relevant platforms. Docs/version metadata still skip native jobs and artifacts.
  Do not weaken or bypass the active owner/history rulesets.
- These distribution/update changes are fork-specific; do not copy them into the
  separate upstream contribution that retains Chris' own updater/release setup.

Local candidate checks pass: thirteen release/client tests, TypeScript typecheck,
thirteen policy tests, 58 frontend IPC calls/all 17 migrations, configuration
schemas and actionlint. Native Linux 0.8.0 confirms get_install_target returns
linux-x64, the update UI renders/selects its installer, offline errors do not
replace existing video nodes and no downgrade is offered. The headless check
does not activate an OS browser. The final native CI run
[39693022945](https://github.com/Marcus-P/trip-viewer/actions/runs/39693022945)
passed Linux, Windows and universal Mac package checks plus the required ubuntu
aggregate. The owner subsequently confirmed Windows 11 operation; Mac footage
and Windows 10 with the paid HEVC extension remain untested.

Initial native tests exposed noncanonical temporary roots in checkpoint fixtures
(Mac aliases / Windows short-name paths), not a parser change. The same three
failures were reproduced locally using a symlinked TMPDIR. Fixtures now derive
requests and media-health keys from db.archive_root(), matching production's
canonical archive scan contract. Decoded checkpoint JSON must contain front.mp4
rather than an absolute path. All four checkpoint tests pass under that alias;
none were skipped and production GPS/cache code is unchanged. Native failures
are emitted as compact check annotations as well as console logs so full error
context remains reviewable. Package build/validation errors use the same reporting.

## Integrated upstream work and cleanup

Upstream commits 2534f65 and a9617fc are ancestors of the 0.6.0 merge, preserving
their authorship. They add bulk trip selection/deletion, archive-only merge safety
and scoped orphan timelapse cleanup. The fork's stronger seek/audio/cancellation
safeguards and single reconciler remain; bookmark rebasing stays transactional.
The fork was zero commits behind upstream a9617fc after integration. Check live
upstream history before treating that observation as a permanent ahead/behind count.

The obsolete feat/route-seek-fullscreen-tools, feature/viofo-a229-pro,
fix/webkit-sync-stability and perf/gps-extraction branches were verified as
ancestors of main and deleted. All temporary CI artifacts were removed after
0.6.0 release verification. Keep published release/license history. Keep active
PR branches until they are merged or closed, including the upstream contribution.
CI runs once per PR update and cancels superseded work. It selects frontend,
backend, packaging, dependency and documentation checks from the diff. Packaging
changes upload one small installer per relevant platform for seven days; docs/metadata-only work
creates none. Main builds the actual release packages once without repeating the
protected PR’s unit suites.

Conservative Actions storage use is a standing owner requirement. Keep only
small artifacts needed for an active acceptance test, for at most seven days;
avoid duplicate uploads, build/dependency directories and unneeded caches.
With authorization, remove obsolete artifacts/caches after use, preserving
published releases/license material and useful CI history. Do not add a scheduled
cleanup workflow or delete another repository's storage without a concrete need
and authorization. After PR #5 merged, its 5,572,061-byte test artifact was deleted;
the repository API then reported zero Actions artifacts and zero caches.

## Scope and accepted functional tests

**The fork maintainer’s hands-on camera testing covers VIOFO A229 Pro 3CH on
Ubuntu 24.04 LTS and Windows 11 x64.** Windows 11 worked on the tested computer
without an additional codec/plugin installation. Windows 10 Front-only 8x
generation and finished-output playback were later confirmed after installing
the required HEVC codec; that is not validation of all Windows 10 workflows.
Mac real-footage playback remains unconfirmed. Other camera support
remains implemented; this limited test scope is not a report of other-camera breakage.

The user confirmed successful Linux playback after contributor `gubiq`’s PR #2
libva/DMABuf changes; keep those workarounds. PR #3 added channel-local error
recovery, health-aware GPS caching and progressive/durable GPS preparation.
The user accepted Play/Pause during analysis, segment transitions, switching
A→B→A mid-analysis and restart/resume. Version 0.5.0 was confirmed installed.

For 0.6.0, the user accepted route-click seeking across segment boundaries,
fullscreen timeline/speed graph collapse, paused zoom/pan, the final transport
visibility, bookmarks including persistence after restart, and channel checkboxes.
GPS preparation may be a few seconds faster than the earlier ~20-second segment
baseline on an external USB SSD; it was not precisely measured. Do not claim a
controlled speedup factor or exhaustively tested encoding/import/platform matrix.

## Historical implementation checkpoint (through schema 17)

The active 0.14 schema-13 integration is described at the top of this record.
The following implementation/validation notes retain their original scope.

- Stable video elements; canonical sync clock is separate from visual primary/visibility. Failed cameras leave healthy ones running; recovered cameras rejoin as slaves during a source. Preserve validated media-health fingerprinting, probe/backoff and promoted-clock behaviour.
- GPS parser **v8**, archive schema **17**. Shared candidate/batch pool caps reads at two; ordered selection/boundary checks and raw per-segment checkpoints preserve deterministic results. Source/health fingerprints invalidate stale caches. Parsing stays outside long DB locks; trip selections rejoin in-flight work.
- Settings → Display layout groups camera visibility with the map switch and saves hidden labels in the existing layout preferences. Visible cameras determine CSS placement, including full-height two-camera and full-grid single-camera views; all-hidden mode expands the available map. Videos and sync/audio master stay mounted/selected.
- Fullscreen uses one player root and logical dashboard/video navigation. Dashboard has the lower transport/timeline toggle; single-camera keeps upper Play/Pause. Paused zoom/pan resets on resume/source change.
- Timeline/map/bookmarks reuse trip-time seeking. Bookmarks are integer milliseconds in the archive DB, independently of GPS. Right-click graph adds; marker left-click seeks/right-click removes; arrow-bar buttons navigate without wrapping. Writes serialize; archive checks/stale-response guards protect switching. ID changes cascade and merges rebase positions transactionally.
- Update awareness reads only published stable fork releases through an eight-second bounded request, shares a fifteen-minute raw-response cache and offers a validated same-repository package for the compiled target. Unknown targets or absent matching installers use the release page. It does not install silently, upload media or suggest downgrades. No upstream private signing key/plugin is used.
- Ubuntu Debian packages include playback dependencies, original icons and complete license material. The normalized desktop ID remains com.tripviewer.app. Package upgrades do not alter archive/user data; old AppImage launchers may need user-level migration as documented in the installation guide.
- Report a bug targets the fork; empty-folder guidance is camera-neutral. The existing Miltona GPS export is registered in Tauri, matching the UI invocation. This is not additional real-Miltona validation.
- Timelapse persisted speed-curve envelope remains **v1**. The inherited v2 proposal and old reported spike are historical, not an assertion that this checkout writes all proposed fields. See the corrected [alignment note](../TIMELAPSE_ALIGNMENT_REDESIGN.md).

## Validation evidence

- Local 0.7.0 checks: 92 frontend tests, frontend typecheck/build, 339 Rust tests (one existing ignored), thirteen CI/version-policy tests, 56 IPC calls and 17 DB migrations checked. The Debian package built and its identity, declared dependencies, desktop entry, icon and six notice files were validated. Final PR CI passed, including Ubuntu package installation/dependency resolution and AppImage integration; the merged release workflow also succeeded.
- Native 0.7.0 WebKit checked update availability with synthetic GitHub responses, the download button, offline non-blocking behaviour, no downgrade and unchanged video elements. The native diagnostic IPC command responds. A live GitHub check returned the actual published 0.6.0 and correctly classified the installed 0.7.0 build as newer, without offering a downgrade. Camera visibility 3→2→1→0, map-only, saved choices, dashboard controls and hidden-master Play/Pause passed. GUI installation through Ubuntu App Center still needs the small owner acceptance check; these are not new hardware-camera certifications.

- The accepted 0.6.0 tree and the separate upstream contribution each passed 85 frontend tests, typecheck/build and 339 Rust tests (one existing ignored). Final PR CI and the merged-main Ubuntu release succeeded. Documentation-only corrections do not invalidate the accepted playback test.
- Native WebKit verified cross-segment bookmarks/seeking, camera visibility 3→2→1→0 and restoration, saved preferences, dashboard controls, advancing Play/Pause with a hidden canonical master, and unchanged video nodes without media reloads. Bulk-selection delete/merge dialogs were cancelled with all scratch files retained.
- Native synthetic H.264 scans/playback passed Wolf Box 3, Thinkware 2, Miltona 1 and Generic 4 channels. Their naming/grouping and Wolf Box/Miltona decoder files were unchanged from the shared upstream base. These fixtures contain no proprietary legacy GPS; no real-camera certification follows. Details: [compatibility](COMPATIBILITY.md).
- Original/current logos/icons, LICENSE and existing third-party notice text remain intact. Archive schema is 17 and GPS parser version is 8.

## Branch protection: active and verified

Both rulesets now apply to `refs/heads/main` with `enforcement: active`:

- `25574527`: deletion/non-fast-forward prohibited; PR, resolved threads and strict successful `ubuntu` check required; **no bypass actors**.
- `25574534`: branch updates restricted; only repository admin role 5 may bypass **via PR only**. This personal repository’s only administrator listed by GitHub is the owner.

Verified via ruleset detail, effective branch rules and collaborators endpoints on
2026-10-21. Earlier integration 403/setup-blocked notes are historical. The owner
activated the rules; do not report main as unprotected or attempt force/admin
bypasses. [Branch protection](BRANCH_PROTECTION.md) explains checks and the
owner-run setup/recovery helper. No destructive push/merge was used to test it.

## Contributor/upstream communication

The approved follow-up to gubiq was posted in
[fork PR #2](https://github.com/Marcus-P/trip-viewer/pull/2#issuecomment-6315937674).

The owner created [upstream PR #16](https://github.com/chrisl8/trip-viewer/pull/16)
after the cloud integration's create-PR request returned HTTP 403. It offers
Marcus-P:contrib/viofo-playback-tools at 8b634af, based on upstream a9617fc. The
message exactly matches the approved text, including exclusive VIOFO A229 Pro
3CH / Ubuntu 24.04 LTS hands-on testing and the limits of synthetic legacy checks.
Do not create a duplicate PR or issue notification. Preserve the contribution
branch while the upstream PR is open; use its page for current review/CI status.
Its first Verify updater dry-run awaited maintainer approval, not a failed test.
Do not approve or bypass the upstream maintainer gate.

After the 0.7.0 merge, the owner authorized suitable updates to that same PR.
Follow-up commit `757556226bf0bdfc3993f4d23e2e3292754192d0` adds camera-neutral
empty-library guidance and registers the existing Miltona diagnostic IPC command.
TypeScript typecheck, locked native compilation and static checks for 56 IPC calls
and 17 migrations pass. No new real-camera test is claimed. Upstream versions,
dependencies, updater/signing, release workflows and original notices remain
unchanged. The contribution branch push updated PR #16 successfully. Updating
its description through the GitHub App returned HTTP 403 (resource not accessible
by integration); the existing approved description remains and the follow-up is
documented in the commit and contribution compatibility note. Do not create a
duplicate notification or attempt to bypass upstream permissions.

The contribution preserves gubiq's commits/co-author notices and upstream's
updater, application versions, signing and release workflows. It excludes the
fork's release policy and large documentation refresh. Coordinate with A129
[PR #12](https://github.com/chrisl8/trip-viewer/pull/12); neither it nor issue #8
proves this fork was tested with A129 recordings.

## Remaining work / deferred ideas

- Historical PRs #16, #20 and #21 are superseded or closed. See the [verified contribution status](#verified-repository-and-contribution-status) for the adoption record.
- Broader original-recording camera/firmware, codec and OS validation remains open; preserve existing support and test evidence.
- Maintenance: mixed static/dynamic `archive.ts` Vite import warning, large bundle, careful cargo-sweep setup, exact toolchain `NO_STRIP` effects, targeted dependency/audit review. Do not conflate these with a media regression or run blind audit fixes.
- Further feature proposals (unapproved): audio-source picker, mirror views, clip/snapshot/GPS exports; preserve historical design ideas without claiming implementation.
- Generally useful upstream contributions should branch from current upstream and isolate suitable changes from fork branding/release configuration. Preserve contributor authorship rather than submitting the entire fork history as a single patch.
