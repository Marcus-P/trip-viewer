# Upstream VIOFO handoff

The [maintainer's current request](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7682980367)
supersedes earlier speculation about preferred scope. His camera branch is the
test target; this is separate from ongoing fork0.15 development.

| Work | Base and scope | State |
| --- | --- | --- |
| Camera acceptance | [chrisl8/viofo-support](https://github.com/chrisl8/trip-viewer/tree/c27cfa2c68968ccf45ff3ae558ee885d7db61d97); parser, GPS/parking/RO, sparse non-VIOFO tracks and VIOFO parking trip boundaries | Source checks pass; A2292CH/3CH playback/parking-GPS, RO playback and new-recording drive/parking trip separation confirmed; audible echo open; new-branch A129 checks pending |
| Linux media startup | [contrib/linux-media-env](https://github.com/Marcus-P/trip-viewer/tree/contrib/linux-media-env), upstream main base;3files/+122 | Original @gubiq implementation/authorship retained;3unit tests, AppImage/codecs,3actual-image startup cases and freshness pass; [PR23 open](https://github.com/chrisl8/trip-viewer/pull/23), source/scope/body/authorship verified |
| NVENC verification | [contrib/nvenc-runtime-check](https://github.com/Marcus-P/trip-viewer/tree/contrib/nvenc-runtime-check), upstream main base;3source files/+216/-24 | [Ready PR handoff](handoff/NVENC_RUNTIME_PR.md); independent source, focused public CI and freshness pass; no physical NVIDIA certification |
| Protected indicators | [contrib/protected-indicators-main](https://github.com/Marcus-P/trip-viewer/tree/contrib/protected-indicators-main), independent main base;2files/+10 | [Complete handoff](handoff/PROTECTED_INDICATORS_PR.md); TypeScript/19main-based frontend tests and freshness pass; visual acceptance pending |
| Playback | Re-extract only required synchronization/audio/recovery fixes after the first two reliability contributions | Not prepared as a new PR yet; keep database work separate |
| Camera pairing | Separate change after the accepted3-second baseline | Five-second offsets are not a blocker; no change in this handoff |
| GPS cache | Discuss persistence, invalidation and schema13 compatibility in an issue first | Draft only; no new cache implementation for upstream |

No PR is opened or closed, comment posted, stable merge performed or shared
archive schema changed by this preparation. Chris retains scope and merge
decisions. Original contributor commits, MIT notices and source licenses remain.

## Measured review size and next handoffs

Against upstream main01e20d6a, current PR21 changes9348lines in63files
(+8805/-543). The maintainer's extracted camera branchc27cfa2 changes2846lines
in18files (+2714/-132), approximately70percent less. These figures include
comments, documentation and tests, including inline tests. The direct transition
between PR21 and that branch removes6293lines and adds613; new maintainer changes
mean this is not a simple subset calculation.

The [owner's test reply](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7697507157)
is verified complete in the normal PR conversation immediately after the
maintainer's comment, quoting the relevant request. Publication does not prove
that the maintainer has read it.

1. [Linux-only PR23](https://github.com/chrisl8/trip-viewer/pull/23) was submitted
   by the owner and verified complete:3files/+122/-0. AppImage/runtime/source-review
   gates pass. Keep this PR independent and avoid duplicate submissions or merges
   without the relevant maintainer's decision.
2. Prepare NVENC against current main after the first contribution: three-file
   +216/-24diff, with existing focused tests/real-FFmpeg evidence retained.
3. Extract playback by concrete fault, starting with isolating the reported audio
   issue. The old combined frontend/playback/IPC cluster is +2115/-155 across
   sixteen files; do not import it wholesale. Existing mute enforcement is a
   candidate, not a proven fix for the owner's current echo. Speed/timelapse audio
   policy, cache, settings and unrelated UI are outside that initial fix.
4. The +10protected-indicator commit is now also extracted directly onto main
   as `contrib/protected-indicators-main`; its old camera-base dependency was
   branch ancestry, not a feature requirement. It can be offered independently
   when wanted, without importing camera history or rewriting the old branch.
5. Discuss GPS-cache persistence in an issue before preparing that contribution.

The [single optional review menu](UPSTREAM_REVIEW_MENU.md) links all prepared
PR/issue scopes. No batch of new upstream issues or reminders is posted.

Each PR contains one coherent behavior correction and relevant tests/docs;
refresh upstream ancestry and check the actual diff before handoff. Preserve
upstream layout/comments and original contributor authorship. Playback fixes may
share essential transport invariants: verify that split rather than promising
an arbitrary size or introducing another framework. No new PR has been opened.

## Focused real-recording acceptance

Test the exact camera source above, with a separate application identity and
disabled updater endpoints. Do not substitute fork0.15 or add the Linux/NVENC/UI
follow-ups before reporting a baseline result. An [Ubuntu acceptance download](https://github.com/Marcus-P/trip-viewer/releases/tag/viofo-support-c27cfa2-ubuntu)
is available separately as version0.3.4-rc.49250135809. It changes build/test identity
and updater configuration and bundles GStreamer for portability; it adds no
libva/DMABuf startup workaround or fork playback/cache logic. Bundled H.264/H.265/GL
checks and native-window startup of the exact downloaded file pass. These are
not hardware playback acceptance. The [pinned build recipe](https://github.com/Marcus-P/trip-viewer/blob/4adfd72774ba90a50c82df680f002014453f965f/.github/workflows/ci.yml)
records all overlays. For a self-build, use the [upstream prerequisites and build
guide](https://github.com/chrisl8/trip-viewer/blob/c27cfa2c68968ccf45ff3ae558ee885d7db61d97/README.md#development)
with the pinned source; the acceptance recipe documents isolated configuration.

Use a small existing recording set, including ordinary, RO and parking clips
where available. Check Original x1 playback/audio, play/pause, seeking, fullscreen,
GPS and transitions between driving and parking trips. One parking point and
its upstream stale/grey-marker presentation are expected. Selected protected
segments may still use the old selection color until the separate indicator PR.
No long timelapse re-encoding or new recordings are requested. Report exact
source/package, OS, camera and observed results; automated tests do not establish
hardware synchronization or validate the other contributor's camera.

Owner's first Ubuntu results confirm two-/three-channel playback, seeking,
play/pause and visually synchronized three-channel playback after fullscreen
play/pause. Parking locations show the expected initial fix then a fixed grey
marker. Doubled parking announcements after seeking and echo in indicators/music
remain open. The source intends only the primary panel to be audible; runtime
cause and picture drift are not established by the audio observation alone.
This is partial acceptance, not a clean synchronization/audio sign-off. The
owner also confirmed successful RO playback; the separate protected-indicator
UI is not covered by that statement. The owner subsequently confirmed
that adding new recordings including a parking clip and opening the application
creates separate driving and parking trips automatically. That startup/discovery
case is accepted; previously saved/manual groupings are not covered by this
specific confirmation.

## GPS-cache issue draft — not posted

**Title:** Discuss GPS cache persistence and invalidation before a separate PR

Following your request in PR21, I'd like to agree the scope before preparing
another GPS-cache contribution. My goal is to reuse completed GPS work and make
partial progress reusable without raising the shared archive schema above13 or
preventing older applications from reopening an archive.

Upstream already persists complete trip tracks. The separate question is how to
handle per-segment progress and invalidate results when source files, grouping or
decoding rules change. A camera-independent implementation should preserve sparse
tracks and should not treat an interrupted extraction as a completed empty result.

Would you prefer a first contribution limited to reuse of the existing trip GPS
storage, or would archive-local, separately versioned segment checkpoints also
fit your intended scope? I will keep the persistence design separate from the
camera and playback contributions until we agree this.

This is a proposal, not a claim that upstream has accepted a sidecar design or
agreed to adopt the fork's current implementation. No issue is posted yet.
