# Trip Viewer project state

Current hand-off for the Marcus-P fork of [chrisl8/trip-viewer](https://github.com/chrisl8/trip-viewer).
Preserve upstream authorship, logos/icons, MIT/dependency notices and original
media. The [documentation index](README.md) is the entry point; the
[prior development record](history/PROJECT_STATE-before-doc-refresh.md) retains
the debugging and earlier acceptance history.

## PR24 verified and optional adoption plan prepared (2026-12-15)

Owner submitted [upstream PR24](https://github.com/chrisl8/trip-viewer/pull/24).
Live verification confirms open, non-draft, base `chrisl8:main` at01e20d6a,
head `Marcus-P:contrib/nvenc-runtime-check` at7455150, exactly three timelapse
files/+216/-24 and the complete intended body with validation/menu links. It
remains independent of PR23 and the camera branch. Existing focused CI and
strict freshness evidence remain valid; no new NVIDIA acceptance is claimed.
Do not create a duplicate PR. Earlier preparation-only records below are historical.

The [optional adoption plan](UPSTREAM_ADOPTION_PLAN.md), linked from README and
the docs index, compares upstream main01e20d6a, Chris' camera branchc27cfa2c,
stable main/developda60b752 (0.14.1) and working53e51dbd (0.15.0-rc.9).
Stable is221 commits ahead, 230files/+24488/-2984; working is287ahead,
282files/+37463/-3192, including docs/tests/CI and cancelled relocation tooling.
These are not feature or prospective-PR counts. Exact isolated PR sizes are
separated from unmeasured extraction scopes.

Packages separate transport, prepared-source/cache/prefetch, GPU profiles,
progressive versus persistent GPS, metadata, optional UI and the larger 0.15
owner/view architecture. Chris' new explicit Viofo type must replace the fork's
older Generic-based dispatch when extracting contributions. Format compatibility,
old-writer ID/annotation cleanup, extension journal atomicity, unknown preference
field loss and unfinished strict path reconciliation remain explicit gates.
Historical schema17 claims in the architecture/version index were corrected;
0.14.1 is stable, 0.15 is not. Known legacy conversion unit tests are not proof
of every real old/new application round trip.

No application change, build, database repair, upstream message/issue, contribution
branch rewrite or main/develop merge is part of this documentation task. Keep the
owner-cancelled one-time relocation out of future adoption and 0.15 integration.
The already agreed reliability order remains Linux→NVENC→playback; prepared-source
reuse is the proposed first independent performance contribution afterwards.

## Independent NVENC/UI handoffs and a bounded review menu (2026-12-14/15)

Owner requested proceeding with NVENC before PR23 merges, reuse of the existing
player where sensible, an explanation of the protected indicator, and preparation
of the remaining PRs/issues without overwhelming the maintainer. Prepare texts
and code scopes; do not publish an upstream issue/PR batch or another reminder.

NVENC source remains7455150 on `contrib/nvenc-runtime-check`, directly based on
upstream main01e20d6a,3files/+216/-24. Exact file-set and lack of Linux PR23
ancestry are verified. No application edits were added. Public focused CI
49423299462 passes on that exact source: timelapse/capability tests and the
explicit real synthetic CPU8x encode/decode. Carrier9b08884 uses a test-only
read-permission workflow; no installer/artifact/updater was produced. Existing
99focused tests/2ignored evidence and opt-in CPU test remain valid; no physical
NVIDIA acceptance is inferred. Freshness dispatch49423069156 passes. The complete
[NVENC PR form/body](handoff/NVENC_RUNTIME_PR.md) is ready; optional pinned local
source-test instructions explain prerequisites and tiny synthetic data. No long
personal-footage encode or new binary is required for submitting this backend PR.
Known createPullRequest integration failure is not retried; owner can use the
fully prefilled web form, as with PR23. This preparation predates the owner-submitted
PR24 verified in the current entry above.

The protected indicator's old camera-base dependency was incidental branch
ancestry: its actual UI files are identical in the relevant base contexts. New
`contrib/protected-indicators-main` atfd6e992 cherry-picks originalad787a with
provenance/authorship retained, directly onto upstream main. Exactly2files/+10,
no Linux/camera ancestry, no rewritten/deleted published branch. TypeScript and
19existing main-based frontend tests pass; freshness dispatch49423520042 passes.
Complete [indicator handoff](handoff/PROTECTED_INDICATORS_PR.md) is ready when
wanted; visual acceptance remains pending. It displays the existing flag/count
and an amber timeline outline, never changes file protection.

The old player extends the same upstream VideoGrid/ChannelPanel/SyncEngine.
Source inspection confirms explicit mute/defaultMuted/volume enforcement, a
plausible audio candidate, and durable media-health/progressive-GPS imports that
prevent a blind whole-file port. Prior9ac9f4f Original1x playback/audio acceptance
is not proof that the current echo is fixed. The [playback scope proposal](handoff/PLAYBACK_REUSE_PROPOSAL.md)
compares narrow audio-first versus one coherent transport/recovery contribution,
retaining upstream architecture and excluding unagreed non-1x muting policy,
cache/DB/settings/overlays. No ready player extraction or runtime fix is claimed.

[One optional review menu](UPSTREAM_REVIEW_MENU.md) links NVENC/UI complete PR
forms, the player scope proposal, the requested GPS-persistence issue draft,
a separate non-blocking VIOFO pairing draft and optional parking-location wording.
Each has whole copyable Markdown and a prefilled form, with code-ready versus
design-only state explicit. The already agreed Linux→NVENC→playback sequence is
not re-asked. An optional menu link in the next PR supplies context without new
parallel issue notifications or assigning review/testing obligations. Original
media, archive schemas, production/develop, PR21 and PR23 remain untouched.

## Owner submitted Linux PR23; verified (2026-12-14)

[Upstream PR23](https://github.com/chrisl8/trip-viewer/pull/23) is now open,
not a draft and not merged. The owner submitted it through the web form after
the integration's createPullRequest refusal. Verified target
`chrisl8/trip-viewer:main`, source `Marcus-P:contrib/linux-media-env` at287b915,
exactly3files/+122/-0: lib.rs2, linux_media_env.rs118, main.rs2. The published
body matches the prepared Markdown completely. One commit retains @gubiq as
Git author, Claude co-author trailer and original cherry-pick provenance.
No API-created duplicate, PR21 modification or merge was performed. Earlier
submission-blocked/prefill instructions below are historical, not a request to
open another PR. Existing AppImage/native/freshness evidence remains valid.

## Linux contribution validated; GitHub submission blocked (2026-12-14)

Owner explicitly requested finishing the three-file Linux contribution, its
AppImage gate and a separate upstream PR, retaining upstream style/authorship.
Source branch remains `contrib/linux-media-env` at287b915, based on current
upstream main01e20d6a: exactly3files/+122/-0. No application edits were added;
new module hashb545483e1e3b6aa6fab7c8ce4d2ee07645fe62f8bf7046ff93396bf58d0738be
matches original8f83b2d byte-for-byte. GitHub resolves the original Git author
to @gubiq; Claude co-author trailer and cherry-pick provenance remain intact.

Reuse unchanged-SHA3native unit-test evidence. Newly completed gates:
- Default-main `Upstream freshness` dispatch49351077103 passes for explicit
  source_ref `origin/contrib/linux-media-env`; strict local check passes too.
  The workflow is available on remote main; older pending-CI notes are historical.
- Ubuntu AppImage/package/codecs run49350884616 succeeds, carrier7216287,
  version0.3.4-rc.49350884616. Main-based source has no VIOFO camera branch.
- Exact downloaded AppImage was executed under Xvfb in3cases: default preload,
  explicit preload opt-out plus explicit WebKit value, and explicit WebKit value
  while preloading remains enabled. Native-window events establish readiness;
  proc environment/maps prove re-exec marker, actual host-libva mappings,
  existing LD_PRELOAD preservation and explicit-variable behavior. Correct
  isolated profile exists and production profile is absent in all3cases.
-756extracted files pass configured private-address marker checks. No recordings
  or archives were opened; hardware GPU acceleration/performance is unverified.

Public prerelease [linux-media-287b915-ubuntu](https://github.com/Marcus-P/trip-viewer/releases/tag/linux-media-287b915-ubuntu)
contains tar168535728bytes,SHA256
`05764ea1d8b0cd279c2e4b81b0624553e28c9e964cc54c275248d5c0ad7c82f8`.
Anonymous tar URL returns200 and public/local checksums match. Separate test
identity/update configuration and GStreamer bundling are acceptance-tooling
only, outside the3source files. Latest remainsv0.14.1.

Attempted authorized upstream PR creation with exact base/head/title/body.
GitHub returned `Resource not accessible by integration (createPullRequest)`.
No upstream PR was created; verified empty head-filtered PR list. This is a
GitHub integration capability refusal, not automatic approval review or Chris
rejecting the code. Do not retry with another token/identity or substitute a
large fork PR. [Complete handoff](handoff/LINUX_MEDIA_PR.md) has the fully
prefilled compare/create form, exact3file review check and whole Markdown body.
Only remaining submission step is the owner's authenticated web-form click.
NVENC/UI/playback are separate and not automatically published by this task.

## Posted owner reply and measured contribution scopes (2026-12-14)

Verified the [owner-posted PR21 reply](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7697507157)
as the next normal Conversation comment after the maintainer's request. The
quoted test request, source/setup/build context, all5result bullets, complete
audio finding and follow-up/GPS-issue paragraph are present; no truncation or
accidental posting instructions. This verifies publication, not that anyone has
read it. The agent did not post/edit the message.

Fresh upstream main01e20d6a and camera branchc27cfa2 are unchanged. Git diff
against the same main baseline: PR21=63files/+8805/-543=9348changed lines;
maintainer camera branch=18files/+2714/-132=2846,about70percent fewer changed
lines. Direct old-PR-to-camera comparison=56files/+613/-6293; it includes the
maintainer's new parking boundaries and sparse-track work, so it is not just a
subtraction of identical code. Counts include tests/comments/docs, including
inline Rust tests; they are diff sizes, not a pure runtime-code metric.

Prepared independent scopes: Linux main-based3files/+122/-0; NVENC main-based
3files/+216/-24; protected indicators camera-based2files/+10/-0. GitHub cross-fork
comparison confirms the first two touch only their intended3files. The indicator
commit must stay on the camera base or be brought alone onto main after that
base merges; never bring the camera history again as unrelated PR diff.

Next preparation order follows the maintainer: finish the Linux contribution's
pending new-base AppImage gate, then NVENC, then coherent playback fixes. The
indicator is an independent small follow-up after the camera base is accepted.
Refresh the base before each handoff; preserve authorship and upstream style.
No whole-fork/0.15 merge, broad formatter run, GPS cache, settings or release
machinery in those source contributions. GPS persistence remains issue-first.

The full old frontend/playback/IPC cluster alone measures16files/+2115/-155;
this is not an acceptable automatic playback PR extraction. Inspect dependencies
and reproduce/isolate the audible issue before applying a fix. Existing audio
code explicitly enforces mute/defaultMuted/volume, but also contains speed/source
muting policy; the latter is a separate behavior decision, not an implicit part
of fixing doubled audio. Keep fullscreen, seeking/synchronization and recovery
separable when genuinely independent; retain necessary transport invariants in
one coherent change rather than splitting them only to hit a line target. No
small final playback size or echo fix is established yet. No application edits,
new PRs, external messages or package builds were performed in this review.

## First owner results for the maintainer's camera branch (2026-12-14)

Owner reports against the delivered upstream camera candidate c27cfa2,
version0.3.4-rc.49250135809 on Ubuntu: both parking recordings play and remain
visible. The parking position appears initially, then becomes grey and stays
fixed as expected. The precise freshness interval was not established in this
report. Ordinary two- and three-channel playback, timeline seeking and play/pause
work; after fullscreen play/pause, three-channel pictures appear synchronized.

Follow-up owner confirmation: new recordings including a parking clip were added
to the existing test archive. Opening the delivered candidate automatically
created separate driving and parking trips. The maintainer's new mode-boundary
rule is therefore confirmed with real footage in that startup/discovery case;
no manual split was required. This does not establish regrouping behavior for
all previously saved/merged archives or validate the other camera's footage.

Open finding: after seeking in the parking recordings, the owner hears the
parking announcement twice and interprets this as drift. Indicators and music
also sound doubled/reverberant during the other playback checks. Record that
audible result without treating it alone as proof of picture drift or dismissing
the owner's observation. Source inspection finds exactly one intended audible
panel: VideoGrid passes isMaster only to effectivePrimary; ChannelPanel renders
muted={!isMaster}. No code elsewhere writes muted/volume. This rules out a
deliberate all-camera-audio policy, not a runtime mute/decoder problem, embedded
source audio issue or another audible instance. Runtime cause remains unverified.

No playback correction, package rebuild or external message was performed for
this report. Keep it with the requested separate playback follow-up; do not
silently add changes to the baseline camera test. No complete synchronization/
audio acceptance is claimed. The owner additionally confirmed that the RO
recording plays successfully. This confirms RO playback, not acceptance of the
separate selected-segment/trip-level protected indicator. Drive/parking trip
separation is also confirmed as described above. The other contributor's
new-branch hardware result remains pending. The owner requested a reply draft
to the maintainer with these results and the open audio finding; no message
was posted by the agent.

## Owner stopped relocation work; upstream VIOFO review takes priority (2026-12-14)

The owner reported successful activation: schema13,4trips/40segments and all27
verified renders retained without recalculation, with source and displaced target
DB retained. The next native open exposed an unresolved external-source record
blocking additive discovery and hydration of unrelated valid trips. Inspection
identified strict `resolve_master` calls over whole saved inventories. No code
change for that post-activation failure was applied. The owner explicitly stopped
this one-time relocation work and intends to remove generated archive data and
recalculate instead. Local deletion is not confirmed or performed here. Do not
resume relocation repair, publish another relocation installer or delete recovery
data. Keep existing offline preparation/helper commits isolated on their current
branch and exclude that one-time CLI/helper from the next0.15 integration; retain
accepted generic folder-selection and archive-management features.

The maintainer's [13December PR21 comment](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7682980367)
is now the contribution handoff: test his `viofo-support` branch, not the complete
fork or PR21 compatibility branch. Source is
`c27cfa2c68968ccf45ff3ae558ee885d7db61d97`,6commits ahead of main01e20d6a,
18files/+2714/-132. It retains contributor commits/authorship and adds VIOFO-only
drive/parking trip boundaries. One file-level parking location and the remaining
3-second pairing window are explicitly not merge blockers. Protected indicators
belong in a small separate PR; Linux libva/DMABuf, NVENC verification and playback
are requested as separate contributions in that order. GPS cache persistence
must be discussed in an issue before further upstream-targeted implementation.
Chris plans to close PR21 after his branch merges; do not close/change it here.

Exact upstream camera source is mirrored as `test/chris-viofo-support`; source
checks:355Rust tests pass/1ignored,25frontend tests pass, TypeScript and frontend
build pass. A reused fork dependency directory initially lacked plugin-updater;
using the existing upstream-compatible dependency directory resolved that local
setup error without changing source. These are synthetic/source checks, not
physical-camera playback acceptance.

Separate `contrib/linux-media-env` starts from upstream main, preserving @gubiq's
original commit via cherry-pick:3files/+122,3focused native tests pass. No playback,
camera or DB change; a new upstream-base AppImage gate remains pending before
calling it ready. `contrib/protected-clip-indicators` starts from the camera branch:
2files/+10, amber event outline survives active/selection fill and a trip-level
count uses the existing flag;25frontend tests and TypeScript pass. It must not be
presented as an independent main-based PR before the camera base merges.

`contrib/nvenc-runtime-check` extracts existing f7bb990 onto upstream main:
3files/+216/-24, excluding unrelated formatting and camera/cache/playback code.
99focused timelapse tests pass/2ignored; the opt-in two-clip synthetic HEVC CPU
8x encode/decode also passes. Rust1.99 strict Clippy reports the unchanged main
baseline `drain_collect` at scan/grouping.rs152; only that existing lint is
allowed in the scoped check. No physical NVIDIA acceptance is claimed.

Verified public camera-branch acceptance download:
[viofo-support-c27cfa2-ubuntu](https://github.com/Marcus-P/trip-viewer/releases/tag/viofo-support-c27cfa2-ubuntu).
Source/tagc27cfa2,version0.3.4-rc.49250135809,carrier4adfd72,CI49250135809.
The first package build caught omitted media-framework bundling; the corrected
build explicitly includes GStreamer for this portable test, with no libva/DMABuf
startup fix. Build/test identity and update configuration are overlaid, not fork
playback/cache logic. H.264/H.265/GL codec checks and exact downloaded native-window
startup pass; production identity is absent in isolated XDG data.756extracted
files pass the configured private-address marker scan. Tar168556739bytes,SHA256
`0d79e0fffd408f46ab62d117c3637c57e167a0d580f2bc090724cf0de3d6abf7`.
Anonymous tar URL returns200 and the public checksum matches the verified local
artifact. Prerelease is published, source tag matches the exact application pin,
Latest remainsv0.14.1; no stable updater metadata. Actual A229/A129 acceptance
still requires the owner/contributor's footage. Do not claim synchronization
from the synthetic codec/startup tests.

See [upstream follow-ups](UPSTREAM_VIOFO_FOLLOWUPS.md) for scopes and handoff.
Stable main/develop,0.15 application source and PR20/21 remain unchanged.

## Reviewed duplicate target database; retained cutover (2026-12-14)

Owner diagnosis resolves the layout: both prepared and destination DB directories
exist, only prepared renders exist, source/snapshots/prepared DB hashes match,
apps are closed and no activation journal exists. Prepared: 4 trips/40 segments,
27 jobs,117 metadata,39 checkpoints,2 receipts. Destination: 4 trips/39 segments,
0 jobs/tags/places/bookmarks,117 metadata,0 checkpoints and no receipt table.
Its exact origin is not established; do not call it empty or safe to delete.
Test settings version 0 remember neither old nor new owner, which is valid.

Added explicit `--retain-existing-database` for this reviewed scan-only collision.
Before moving anything, validate known schemas/tables, zero target user/render/
scan results, represented grouping and full physical recording-path coverage.
Preserve any derived target GPS/metadata bytes in a private, journaled
`previous-target-database` directory. No content is merged by basename, time or
row-count similarity. Publish the verified prepared owner only after retaining
the entire old target directory. Original Home data and all renders remain
untouched. No schema change, video copy, encoding or GPS extraction.

35 focused Python tests passed: the earlier activation/diagnosis suite plus
retention without mutation in check-only mode, byte-exact backup and derived
GPS retention, permission restrictions, interrupted retention/publication,
recovery-copy changes, covered/uncovered recording references, unique user
annotations/bookmarks/render/grouping refusal and an actual open retained-DB
child process. End-to-end synthetic acceptance used a fresh exact rc.9-native
stage and reproduced destination 4/39/0 versus prepared 4/40/27 with117 metadata,
zero destination checkpoints and a missing older receipt table. Both source DBs
and displaced DB hashes were unchanged; new counts/renders/profile root and
idempotent retry passed. These checks are not owner cutover acceptance.

Verified public helper source: commit `731e2e5`; downloaded bytes match SHA256
`ad487053c76119189eac865b0a4e7208f1b7e61783be3aaec65a1d1735632eef`.
The extra retention flag is explicit; default activation remains conflict-safe.

No new app build or installer needed. Next: owner keeps all app/DB tools closed,
runs the pinned activation helper with --apply --retain-existing-database against
the existing stage, then uses the already downloaded rc.9 app to verify the
exact target view, existing playback and GPS. Return aggregate console JSON;
never upload private recovery manifests. Retain Home and both recovery versions
until acceptance. If a stricter local check finds additional target edits or
unknown data, stop and investigate rather than overriding the guard.

## Activation layout refusal; local diagnosis required (2026-12-14)

Owner's activation returned `activated:false`, `source_retained:true` and the
original generic conflicting/missing-directory error. Code inspection places
that error in the layout check before publication in that attempt; it does not
establish whether an earlier partial publication or another app created target
data. The owner's actual prepared/destination layout is not available here.
Do not delete, overwrite or silently adopt any destination based on this message.

Added `--diagnose` to the standalone activation helper, mutually exclusive with
`--apply`. It reports each database/render location, empty/nonempty inventory,
known DB counts/schema/checksum matches, source/snapshot status, journal and
remembered-root booleans. It does not write or read video contents. Header-only
source changes can be distinguished from SQL-content changes when a verified
snapshot exists; this is not automatic permission to activate a changed store.
Role-specific errors now distinguish both-present from both-absent directories.

24 focused Python tests passed: the prior activation suite plus empty/nonempty
collisions, missing preparation, completed publication, header-versus-row changes,
invalid recovery snapshots and an assertion that diagnosis never hashes videos.
No native application change or new build. Next: owner runs pinned --diagnose
with the existing stage/settings and returns only its aggregate JSON. Continue
cutover recovery from that evidence without guessing which copy is authoritative.

## Reviewed preparation and standalone activation (2026-12-13)

Owner's actual rc.9 preparation succeeded: all 4 trips/40 segments retained,
39 originals inside the subtree present, the single missing original belongs
to the external record, and all 27 renders verified (13,124,501,815 bytes).
Source was retained and activation had not occurred. Do not discard the
external record or pretend every stored trip belongs to the selected scope.

Prepared `scripts/activate-prepared-archive.py`, a Linux/Evidence Test profile
maintenance helper; no new native build. It validates existing native recovery
metadata and source/prepared hashes, original references/fingerprints, render
inventories and checksums, rejects changes/conflicts/open apps and publishes
existing prepared directories with atomic no-overwrite renames. No media copy,
encoding, GPS extraction or source edit/deletion. A private journal/lock makes
interruption resumable and retains exact old/new test settings. Test backend
last_archive/recent list and normalized-root marker point at the destination;
FFmpeg/cache/other preferences and stable-profile settings are preserved.
Frontend view scope remains independently selectable: verify the exact target
in the app's folder selector rather than claiming the journal edits WebKit
localStorage. Keep the original Home archive as fallback; no cleanup authorized.

19 focused synthetic tests passed, including check-only behavior, payload/
settings retention (native settings schema 0 or 1), interrupted directory moves/settings publication, duplicate
retry, changed source/prepared/original/render files, target conflicts, unsafe
paths/privacy, permission bits and an actual open-DB child process. An end-to-end check activated
the exact rc.9-native synthetic stage (4/40/27,117 metadata,39 checkpoints,2
receipts), retained original DB hashes and confirmed resolved renders/test-root
settings and idempotent retry. These are synthetic checks, not owner activation.

Verified public helper source: commit `f5e35c3` on the isolated relocation
branch; downloaded bytes match SHA256
`2b379286a84bd81d7acfb841bf068f8748f474a4abd68a4e24bd0bc7767d0323`.
The already downloaded rc.9 app is reused; no new installer, release or build.

Next: owner keeps all app instances closed and runs the pinned helper with the
existing stage and Evidence Test settings, then starts the already downloaded
rc.9 app and verifies the intended root, existing playback and GPS. Return only
the console JSON, never private PREPARED/ACTIVATION manifests. Any stale source
or conflict must be investigated without overwriting original or target data.

## Offline relocation preparation after owner inventory (2026-12-13)

Owner inventory: schema 13, four trips/40 segments; three trips/39 segments
inside the intended recording subtree, one trip/one segment outside it. One
original is missing, but the aggregate audit does not establish whether it is
the outside segment. All 27 render jobs are done and all 27 MP4s are present.
117 metadata entries are inside the subtree, with 39 GPS checkpoints, three
trip GPS/provenance rows, two merge receipts and three manual merge directives.
No unknown tables, existing target marker/render tree or extra archive files.
Do not claim everything belongs to the target or delete the outside record.

Isolated branch: `feat/archive-relocation-preparation`. Added an offline
`--prepare-archive-relocation SOURCE_ROOT TARGET_ROOT` entry, separate from normal
GUI startup. Preparation creates only a private hidden UUID stage below the
target; no activation, settings rewrite, source deletion, encoding or GPS/media
parsing. All four trips and every row/result are retained. External references
stay absolute to their old locations. Existing destination data, unknown shapes,
live journals/outstanding jobs, traversal/foreign paths, insufficient disk space
or an existing preparation cause refusal. The app must be closed before use.

Main/extension snapshots use SQLite backup. The private staged copy rebases
master/render paths, metadata/health keys, GPS signatures and checkpoint keys.
Existing Rust snapshot/hash functions preserve both available and invalidated
merge undo states. Validate path mappings, schema, identities and all non-path
payloads; copy and checksum all renders with modification times retained. Failed
handled attempts remove only their own new stage; abrupt interruption leaves
an inactive stage for inspection. Repeated preparation does not create duplicates.
A local manifest retains source/snapshot/prepared hashes and render checksums;
it contains private paths and must not be published. Console report is counts
and the relative staging directory, including missing-inside/outside counts.

Eight focused native tests passed: the observed 4/40/27 shape with outside
missing data, 117 actual metadata-cache hits, existing GPS cache reuse without
extraction, merge undo restoration/invalidity, conflicts, unknown schema, missing
renders, path rejection and low-space refusal before any source payload read.
Source databases remain byte-identical in the synthetic tests. No shared schema
change; no main/develop or PR21 change.

Verified Ubuntu rc.9 preparation download (isolated prerelease, not Latest):
https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.9-c73b2ca-ubuntu

Source `c73b2ca`, Ubuntu carrier `8da0174`, run `49171625722` succeeded with
bundled codec checks. Actual CI tar passed outer/inner/GitHub digest checks,
source/version/schema/identity checks, safe extraction, configured private
address marker checks of its extracted app and native X11 window startup.
Exact-package headless CLI acceptance used synthetic schema-13/extension-1 data:
4 trips/40 segments, 1 outside missing source, 27 verified render copies,
117 metadata entries, 39 GPS checkpoints and 2 retained receipts. Original DBs
and media remained byte-identical; render timestamps were retained and duplicate
retry was refused. This synthetic result does not resolve the owner's missing
file association; their own command report will supply that fact.
Anonymous direct download returned HTTP 200; tag/source matches the pin and
Latest remains `v0.14.1`.

Tar: `TripViewer-0.15.0-rc.9-c73b2ca-Ubuntu-x86_64.tar.gz`.
SHA256: `8d4a64035b4b56818374132c15614ad2cc476d1646308d2c7431695a370889c5`.
Launcher: `TripViewer-0.15-Test-c73b2ca/start.sh`, with explicit
`--prepare-archive-relocation SOURCE_ROOT TARGET_ROOT` arguments.
Actual owner preparation remains pending. Close all Trip Viewer instances;
prepare only and return the aggregate console JSON, not the private manifest.
Do not tell the owner to activate, rename or delete anything yet: the requested
step is preparation only. A real cutover still needs original-source staleness
checks and handling of remembered app roots. Keep the application closed until
the preparation is reviewed so the staged snapshot does not become stale.

## Ancestor-to-subtree relocation preflight (2026-12-13)

Owner requested inspection before moving ancestor-owned metadata and completed
renders into the recording subtree, leaving originals untouched. Their local
DB is not available in this workspace; no claim about additional owner trips
can be made until the local aggregate inventory is returned.

Prepared `scripts/audit-archive-relocation.py` and
[relocation requirements](ARCHIVE_RELOCATION.md). The script is read-only,
standard-library-only and emits aggregate counts without media paths, GPS or
annotations. Six synthetic tests cover outside/mixed/unknown membership,
existing destinations, auxiliary references, missing files, unreferenced/temp
outputs, foreign/escaping paths and no creation/modification of archive DBs.
No app code, schema, installer or user archive was changed. Do not rebuild
installers for this standalone preflight.

Next: owner closes the app and runs the pinned script against their existing
ancestor and target subtree. Review that report before implementing a cutover.
Rebase all path-bearing caches/provenance as well as main/render paths; preserve
merge receipts and hashes, UUIDs and annotations. Keep original data/recovery
snapshots until verified acceptance; do not retire an ancestor without handling
remembered app roots that might otherwise recreate its empty DB. The script
never certifies move readiness and does not perform a move.

## rc.8 explicit current-folder selection (2026-12-13)

Owner confirmed the previously space-constrained encoding batch finished and
its outputs play correctly. rc.7 download/start also succeeded. Separate local
read-only diagnostics established an existing ancestor archive owns the selected
recordings and generated outputs. Its original creation event is unknown; do
not claim that folder discovery created it or automatically relocate its data.

The native directory picker returns a selected child rather than independently
reporting the browsed directory. Archive selection now uses a small read-only
single-level folder browser. A highlighted child is not accepted implicitly:
double-click or Open subfolder navigates; Open this folder accepts only the
loaded, explicitly displayed canonical current path. Edited but unopened paths,
loading and errors disable acceptance. Parent/Home, typed paths, an optional
native Browse shortcut, cancellation and keyboard focus containment are included.
Browsing neither opens a database nor scans media or creates directories.

The chooser explains discovered current/ancestor store locations. A compact
sidebar disclosure exposes the active owner database and new-render location
when it differs from the viewing scope. Existing ancestor reuse, owner IDs,
main schema 13, original media and completed results are unchanged. Existing
ancestor selection can account for outputs outside a selected subtree; copying
only that subtree does not automatically include an ancestor owner's data.

Two native browser tests verify read-only enumeration/ancestor boundaries and
invalid inputs. 32 focused existing frontend tests and TypeScript pass.
A browser interaction test checks highlighted-child acceptance, navigation,
path preview, dirty/error/loading safeguards, storage explanation and cancel/
Escape using mocked read-only listings, including the final focus correction.

Verified Ubuntu rc.8 download (isolated prerelease, not Latest):
https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.8-2a46cb0-ubuntu

Source `2a46cb0`, carrier `7b798bb`, run `49162565735` succeeded, including
bundled codec checks. The actual CI tar passed GitHub/outer/inner checksums,
pinned source/version/schema/identity checks, safe extraction, configured private
address marker checks of its extracted app and native X11 window startup with
isolated settings. Anonymous direct asset access returned HTTP 200. Tag/source
matches the pin and Latest remains `v0.14.1`; main/develop and PR21 are unchanged.
Two earlier packaging attempts were cancelled during review before delivery;
the published package uses the final storage label and keyboard focus fix.

Tar: `TripViewer-0.15.0-rc.8-2a46cb0-Ubuntu-x86_64.tar.gz`.
SHA256: `af84e821e146a6a25576e0ff7dbda7efa298aaadd2739706e81a177c73fdf568`.
Launcher: `TripViewer-0.15-Test-2a46cb0/start.sh`.
Owner acceptance of the new chooser remains pending. Close the prior test app,
open the desired directory in the new chooser, highlight a child and confirm:
the displayed current directory must remain the viewing scope. Also check the
storage disclosure and existing playback. No new encoding is needed.

Code review found no unconditional archive database fallback to Home: ordinary
creation uses the explicit/remembered root; legacy startup migration may derive
a root only from its known structured media layout. Existing ancestor discovery
explains current reuse, not when/how that ancestor database was first created.

## rc.7 automatic discovery and compact navigation (2026-12-13)

Owner feedback: the second prepared source correctly stayed deferred while a
large encode was still running and cache space would not fit it. This confirms
that observed deferral only; the batch's final outcome is still pending. Do not
ask the owner to interrupt/restart that running test or consume its local cache
space with a download/extraction before encoding completes.

Selecting/restoring a saved library now shows its catalog immediately, then
automatically invokes the existing additive reconciliation. Known groups, IDs
and results are retained. The restored normal-root path also goes through saved
owner discovery rather than triggering a destructive inventory replacement.
Folders without any saved owners keep the original creation/scan path.

One session-keyed operation is shared by repeated requests. Native metadata
scans are serialized; superseded queued folders are skipped. Already running
work may complete at its original owner, while late reports/errors are discarded
for a newer library session, including reopening the same path. Trip/owner
selection, Trips/Folders switches and internal catalog refresh do not trigger
another source scan. Completion does not reopen/reset the selected player.
An explicit manual Refresh reopens copy-back state, then discovers additions.

The large scan panel is replaced by one compact count/Refresh row with queued/
running labels. Normal successful zero-addition scans leave no extra panel.
New-result details are collapsed; errors remain visible and retryable. The trip
list uses the remaining sidebar height. No timers, guessed percentages or
filename-gap changes were added. Native IPC and shared schema 13 are unchanged.

TypeScript and 51 focused frontend tests passed, including repeated-request
coalescing, obsolete queued roots, same-path reopen, late errors, playback-state
preservation, manual copy-back refresh, restored directories and sidebar states.
Native code is unchanged from rc.6; existing native reconciliation/compatibility
evidence is reused. Owner desktop acceptance remains pending.

Ubuntu rc.7 is published as an isolated prerelease (not Latest):
https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.7-21c2ba5-ubuntu

Application source `21c2ba5`, Ubuntu-only carrier `485e061`, run `49154602185`.
The actual CI package passed checksum verification, native window startup via
X11 event, isolated test identity and configured private-address marker checks.
Bundled codec checks passed in CI. Anonymous asset download returned HTTP 200;
the release tag points to the pinned source and Latest remains `v0.14.1`.
Main, develop and PR21 were not changed.

Tar: `TripViewer-0.15.0-rc.7-21c2ba5-Ubuntu-x86_64.tar.gz`.
SHA256: `097aa53acd35b6ceaecfd503ddad0adeae34f8e2b4e0d41063466ca94cf0c977`.
Extracted launcher: `TripViewer-0.15-Test-21c2ba5/start.sh`.
After the owner's current encode finishes, acceptance needs only opening saved
directories and checking automatic discovery and compact navigation; no repeat
timelapse encoding is required for this frontend change.

## Verified Ubuntu rc.6 acceptance download (2026-12-13)

Published isolated prerelease, application source `0bbd0a9`:
https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.6-0bbd0a9-ubuntu

Ubuntu-only carrier `8da6023`, run `49133796586`, succeeded. The actual CI tar
was downloaded and checked against GitHub's digest and both checksum inventories.
Its metadata confirms rc.6, the pinned source, Evidence Test identity and schema
13. The exact downloaded package mapped its native test window under Xvfb;
production identity paths remained absent. Configured private-address markers
were absent from the extracted CI app. Anonymous direct asset download returned
HTTP 200. Tag/source points to `0bbd0a9`; Latest remains stable `v0.14.1`.

Tar: `TripViewer-0.15.0-rc.6-0bbd0a9-Ubuntu-x86_64.tar.gz`.
SHA256: `929b6e144f7d69c92b34b6acedb945fddcbbefa6e36a3f63417979a01c094892`.
Extracted launcher: `TripViewer-0.15-Test-0bbd0a9/start.sh`.
Local evidence: 83 scan tests, three reconciliation tests, TypeScript and 21
focused navigation/settings tests passed. No main/develop or PR21 change.

This fixes the independently reproduced RO-under-renamed-parent case and the
inconspicuous discovery action. The owner's exact RO/channel layout is not yet
confirmed; do not extend the result to all event-file layouts. Existing saved
splits are retained and can be joined using existing same-owner Ctrl-click/Merge;
no automatic regrouping, source-file moves or whole-archive rebuild was added.
Actual owner desktop acceptance of rc.6 remains open.

## rc.6 discovery visibility and RO grouping correction (2026-12-13)

Owner testing confirmed Scan new recordings populates the empty saved view;
the action was too inconspicuous. It is now a full-width primary action with a
running label/status and an explicit empty-view instruction. Refresh remains a
separate read-only saved-state reload. No automatic inventory rewrite was added.

A native regression test reproduced three trips instead of one when a protected
VIOFO clip sits under RO in a renamed recording directory. The source-container
helper previously collapsed RO only below a directory literally named Movie.
It now treats a recognized VIOFO RO directory as part of its parent recording set
regardless of that parent's name. Explicit RO-root views remain scoped; unrelated
RO folders, ROAD and other-camera files keep their normal directory semantics.
Segment IDs, event flags, matching tolerance and the default trip-gap rule remain
unchanged. Independent recording groups retain their boundaries.

The new regression failed with 3 versus 1 on rc.5 and passes with the correction.
All 83 scan tests and all three additive-reconciliation tests passed; the latter
covers empty ancestor inventory, one trip/three segments/one protected segment,
no replacement child store and no re-probing on a repeated scan. TypeScript and
targeted navigation/settings tests passed. Native packaging/actual-desktop
acceptance of rc.6 is pending; do not claim the installed rc.5 already changed.

Persisted split trips are deliberately retained. Existing same-owner Ctrl-click
selection and Merge can join the three saved parts once, preserving the normal
merge assessment/strategy dialog. The fix governs discovery/grouping, not a
silent reorganization of already saved user data. The owner's exact RO layout
and whether all channel files are protected remain an open clarification.

## Durable Ubuntu rc.5 download repaired (2026-12-13)

The owner reported that the Cloud file link could not be downloaded and requested
console commands only. Direct GitHub asset upload again returned HTTP 401;
do not retry it or ask for personal credentials. The existing Ubuntu-only carrier
was repointed to the exact tested application source `036cb25` (carrier `9f0545f`).
Run `49121589868` succeeded, including bundled codecs, and staged release assets.
The actual CI tar was downloaded via API, checked against GitHub's digest and
both checksum inventories, and started with the X11 event-based native-window
check using isolated test paths. Production identity paths remained absent.
Configured private-address markers were absent from the actual extracted CI app.

Published prerelease, explicitly not Latest:
https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.5-036cb25-ubuntu

Tar: `TripViewer-0.15.0-rc.5-036cb25-Ubuntu-x86_64.tar.gz`.
SHA256: `527f5b67d6d6de294291606e71de547f863f0013626bf12e7af4476aaabbdd2d`.
Anonymous direct download returned HTTP 200. Tag/source is `036cb25`; Latest
remains stable `v0.14.1`. Main/develop and upstream PR21 were not changed.
This was a delivery repair, not another feature-development pass. Do not start
further feature work within the previously recorded pause. Owner archive and
hardware acceptance remain open. Final console commands must use this verified
GitHub download and the version-specific `TripViewer-0.15-Test-036cb25/start.sh`.
The older local tar differs bytewise; do not substitute its checksum.

## Verified local Ubuntu rc.5 candidate (2026-12-13)

Application source `036cb25` on `feat/archive-reuse-015` is packaged as an isolated
Ubuntu 24.04 x86_64 Evidence Test candidate. Native release compilation and the
frontend build passed. The ordinary Cloud linuxdeploy wrapper failed; the cached
official AppImage finalizer completed against the bundled AppDir with the final
native executable. The packaged executable hash matches that release build.
Actual-package bundled H.264/H.265 decoding and GL plugin checks passed. An X11
MapNotify event verified the native test window; isolated production identity
paths remained absent. These are synthetic/startup checks, not owner archive
or hardware playback acceptance. Configured private-address markers were checked
in package inputs; source commits use the configured GitHub no-reply identity.

The native suite passed 506 tests (four explicit integration tests ignored), and
40 focused frontend tests plus TypeScript passed. A final targeted native test
covers raw checkpoint reuse, no copied checkpoint rows, forced reanalysis and
source invalidation. The shared database remains 13. No public push/release,
protected merge or PR21 change occurred. Current source-only checkpoints below
are historical; see ARCHIVE_MANAGEMENT.md for the implemented scope and limits.

## Current 0.15 rc.5 implementation (2026-12-13)

This section supersedes earlier unfinished-source checkpoints below. Work remains
on isolated `feat/archive-reuse-015`, based on stable 0.14.1; no main/develop merge,
PR21 change, public push or release has occurred in this work block. Shared schema
13 and archive-local durable extensions remain the storage boundary.

Implemented: complete and partial owner views; original-path render read-through;
complete GPS payload provenance checks; raw GPS checkpoint reuse across different
saved groupings; additive new-recording discovery; unchanged-state no-render merge
undo; default-on prioritized background GPS; and explicit copy-back Refresh that
reopens the selected owner instead of retaining an obsolete SQLite connection.
Equivalent visible subsets are listed once, retaining original saved versions.
Separate versions retain their own annotations/results; the UI makes that explicit.

GPS requests are namespaced by owner, view and trip ID. Native work checks the
actual saved segment membership and source containment before preparation and
before final persistence. Library changes cancel queued work; selection promotes
or joins the same background request at segment boundaries through a condition
variable, without timed readiness guesses. Commands capture the native library
generation before entering worker queues; reopening the same path cannot admit
late work from the previous session. Background enable/disable transitions are
awaited in order before dispatch, and disabled native state rejects late jobs. Background owners never replace the
active playback slot. Existing decoder validation and a shared two-reader budget
remain in force. Raw foreign checkpoints stay at their owner; parser, source
fingerprint, recording mode and health must match. Boundary validation reruns on
raw observations; forced refresh bypasses foreign reuse.

Explicit Refresh pauses/reopens the selected saved trip without reindexing media.
Additive discovery is a separate command. Independent annotation edits are kept
as alternatives, not merged by timestamp. A three-way merge of edited copied
stores and photo association/viewing remain unimplemented; Docker/NAS is deferred.
Undo excludes historical/rendered merges and later changes. Background work skips
undo-eligible merges and legacy stores until explicitly opened for migration;
reopening the library retries skipped or failed work. Hardware acceptance and a
verified downloadable rc.5 package are not implied by this source checkpoint.

Current validation: 506 native tests passed, four explicitly ignored; TypeScript
and 40 focused GPS/navigation/settings tests passed. 69 IPC bindings resolve and
13 shared migrations remain registered. Final package checks follow separately.

## Additive new-recording discovery (2026-12-13)

The collection now exposes Scan new recordings separately from read-only Refresh.
It enumerates the selected subtree completely, reuses all discovered owner stores,
recognizes already represented segments before probing and probes only new groups.
New groups persist beside their nearest unambiguous owner; an unowned group
creates one normal selected-root owner only after successful stable metadata.
Existing groupings are not silently extended, split or re-IDed; explicitly merge
new groups if desired. Known sources and media files stay unchanged.

Each owner's additions commit independently in a write transaction with fresh
source/ID checks. Unknown or overlapping ownership and identity collisions retain
saved data and report issues. Input fingerprint changes during preparation abort
that owner's additions. Repeated discovery does not re-probe known recordings;
metadata reuse is saved beside its actual owner. PDFs and generated outputs are
not new camera inputs. Counts report committed work, including cache-write issues.

A full inventory scan now refuses nested saved stores rather than allowing global
GC to reconcile across their boundaries. Saved missing master names can seed the
existing grouper to recover an available sibling without inventing segment IDs.
Only the chosen subtree or the selected trip's known source directories are read;
no ancestor-sibling archive walk is introduced.

All 501 native tests passed (four explicit integration cases ignored), including
repeat discovery, retained IDs/tags, no extra child database, changing/invalid
media preflight, missing-master recovery and nested-inventory refusal. TypeScript
and 66 IPC bindings/13 shared migrations passed. Remaining copy-back annotation
visibility, prioritized background GPS and optional photos are still separate work.
No protected merge, release or desktop hardware acceptance is claimed.

## Verified merge receipts and bounded undo (2026-12-13)

New merges without any timelapse job rows can record affected trips, segments,
annotations, scan state, GPS and bookmarks in the existing archive-local
extension. No media or full database is copied. The shared database remains 13;
the extension adds only its own receipt table/index. Payload and post-state
hashes, a versioned receipt and a fresh transactional capability check protect
restoration. Unknown historical directives are not undo receipts.

The trip menu offers Undo trip merge only while the saved state is unchanged.
Later changes, including new analysis or encoding, conservatively disable it.
Rendered-output merges are intentionally ineligible because their original
files are not retained by this implementation. A no-render merge retains files
instead of pruning as part of the receipt operation. Undo restores all captured
rows and removes the consumed receipt in one cross-file transaction; a forced
restore error rolls everything back. No unrelated archive rows are restored.
The UI reloads persisted saved rows without a global scan/regrouping and ignores
late UI completion after another archive/selection is activated.

All 12 targeted trip/merge/undo tests passed, including original membership,
annotations, bookmarks and GPS, later-edit refusal, rollback on a synthetic SQL
failure, historical/no-receipt refusal and render-job exclusion. TypeScript,
65 IPC bindings/13 shared migrations and 18 archive-navigation tests passed.
All four extension/schema-conversion tests passed with this additive change,
including cross-file rollback and legacy 14–17 conversion back to shared 13.
No protected merge or public release is authorized by this source checkpoint.

## 0.15 partial owner-clock projections (2026-12-13)

The next cohesive source change adds runtime projections for saved merged trips
that cross a selected folder boundary. Original trip/segment IDs and owner stores
remain intact. Hydration shows only selected segments; their view clock maps to
the saved owner clock for GPS, bookmarks and existing renders. Render curves carry
runtime-only file offsets, including noncontiguous source ranges. Seeking and
camera synchronization use each channel's own positions in unchanged output
files; playback skips excluded ranges and stops at the selected end.

Partial GPS preparation reuses valid full payload spans or existing segment
checkpoints. When extraction is necessary it reads only the selected segments,
keeps proven nonadjacent ranges separate during boundary validation and does not
replace the complete trip GPS row. Later full-trip preparation reuses those same
segment checkpoints. Changes outside the view do not invalidate unchanged
selected GPS spans with matching source/payload provenance. Visible tag results
are filtered to the view, and bookmark writes map back to owner milliseconds.

Whole-trip deletion and merges are rejected from partial views, and the trip
menu hides those actions. Existing supported renders remain playable. Creating
or rebuilding a containing merged render requires explicitly opening its complete
archive; a visible link performs that scope change. Queue validation happens
before any completed row is reset. Unsupported legacy curves are preserved, not
misrepresented as safe subset renders.

Synthetic projection/GPS/checkpoint/unchanged-owner tests pass. The native suite
passed 493 tests (four explicit integration cases ignored); the subsequent shared
mapping change passed 26 engine/curve/media-position tests, including different
per-channel original-file offsets. This is source evidence, not hardware acceptance
or a published 0.15 installer. Remaining reconciliation, safe undo and prioritized
background-GPS work continues independently.

## 0.15 rc.5 implementation in progress (2026-12-13)

Local branch `feat/archive-reuse-015` incorporates the independently tested
cache-pressure correction through merge `9ea1835`, preserving `a943072` ancestry.
No protected merge, push or release is implied. Source metadata is 0.15.0-rc.5.
Docker/NAS remains explicitly deferred. The owner's request authorizes continued
implementation of the remaining documented 0.15 work, not only documentation.

Implemented in this checkpoint:
- Discovery retains all stores on the direct ancestor chain, with no arbitrary
  depth cutoff or ancestor-sibling enumeration.
- Complete trips within a child view open at their real owner with original IDs.
  Hydration and the encoding queue exclude sibling/out-of-scope trips. Opening
  a collection does not create a replacement database in that child.
- Saved views bypass the automatic full-owner pre-encoding rescan, avoiding
  regrouping or global GC solely because an existing trip was selected.
- A read-through resolver supplements missing completed render tuples from
  complete equivalent memberships, using original output paths without copying
  video files or timelapse rows. New & unfinished skips those tuples; explicit
  Rebuild all remains explicit regeneration. Read-only owner snapshots pair
  saved membership and job rows consistently. Local results remain preferred.
- GPS can read through a complete equivalent owner when parser, payload hash,
  ordered normalized source fingerprints and media-health ranges match. The
  foreign payload is not duplicated in the active owner's database.

Targeted synthetic tests cover an empty nearer store masking a higher owner,
complementary 8x/16x results across owners, colliding IDs, missing output files,
child hydration, scoped queuing and GPS provenance/fingerprint invalidation.
No original media, shared schema 13, output files or legacy stores are rewritten
by discovery or read-through. This is not a completed 0.15 release: general
partial-trip clock projections, unindexed media reconciliation, copy-back conflict
handling, safe merge undo and configurable prioritized background GPS still
need implementation/verification. Existing optional photo work remains separate.
Validation at this checkpoint: all 489 native library tests passed (four
explicit integration tests ignored), including schema-conversion/old-reader
compatibility and archive-only render preservation. The 39 focused frontend
checks, TypeScript, 63 IPC bindings/13 migrations and version consistency passed.
No new installer or hardware acceptance is claimed at this checkpoint.

## Required 0.15 folder-depth reuse (2026-12-13)

The archive-management acceptance scope now explicitly requires reuse of existing
saved data and rendered timelapses above, at and below the selected directory,
without duplicate parent preview stores or video copies. Search the finite direct
ancestor chain to the filesystem root; do not impose an arbitrary depth cutoff
or enumerate ancestor siblings. Verify actual recording membership and output
compatibility, retain owner-local IDs/paths and keep writes at the verified owner.
Unknown ownership, incomplete discovery and conflicting results must not cause
a silent replacement store, overwrite or redundant encode.

The detailed rules and regression matrix are in
[archive management](ARCHIVE_MANAGEMENT.md#required-for-015-reuse-independent-of-selected-folder-depth).
This is a required 0.15 outcome, not a new AGENTS.md policy or optional later idea.
Source inspection confirmed an existing nearest-ancestor discovery path, but it
stops at the first marker; saved counts/references are not complete output reuse.
Scoped ancestor/subset playback and writable reconciliation remain unfinished.
This checkpoint changes requirements documentation only; no runtime fix, new
package, version promotion or publication is claimed. The separately tested cache-pressure fix from `a943072` is now integrated
locally on `feat/archive-reuse-015`; no stable merge or publication is implied.

## 0.15 source synchronized with main 0.14.1 (2026-12-11)

`sync/archive-015-on-0141` starts at the existing `dec8aac` archive preview and
normally merges main `da60b75`, preserving contributor ancestry and all preview
features. Its proposed source version is 0.15.0-rc.4. No new 0.15 package or stable
archive-management release is claimed. Main and develop now share `da60b75`.

[PR31](https://github.com/Marcus-P/trip-viewer/pull/31) passed its final platform
checks in [run 48863035369](https://github.com/Marcus-P/trip-viewer/actions/runs/48863035369).
An initial macOS test exposed a pre-existing noisy calibration-test assumption;
its test-only correction is included. A separate queued ARM-Mac job was never
assigned a runner and succeeded after a failed-job retry, reusing successful
Linux/Windows checks. No protection was bypassed; explicit verified no-reply
merge identities were checked. [Stable 0.14.1](https://github.com/Marcus-P/trip-viewer/releases/tag/v0.14.1)
was published successfully in [run 48867875480](https://github.com/Marcus-P/trip-viewer/actions/runs/48867875480).
Windows NSIS, experimental universal macOS DMG, Ubuntu AppImage/DEB and portable
bundle downloads all returned anonymous HTTP 200. Downloaded Windows and DEB
checksums matched the release manifest/digests; the DEB reports version 0.14.1.
Latest and the release tag resolve to main `da60b75`, and develop has the same
head. Known private-address markers were absent from the checked packages and
extracted Ubuntu binary/notices. This is scoped verification, not a universal
hardware or exhaustive privacy claim.

The [0.15 scope inventory](ARCHIVE_MANAGEMENT.md#015-scope-after-the-0141-baseline)
separates implemented archive views/catalogs from partial-trip views, unindexed
media reconciliation, copy-back conflicts and safe undo. The 0.14.1 timelapse
improvements are inherited baseline behavior, not new 0.15 archive features.

Integration verification: all application changes merged automatically; manual
conflicts were limited to version files and documentation. TypeScript, 63 IPC
bindings/13 migrations, 24 targeted settings/storage/navigation/folder tests and
21 native archive tests plus two complete-scope protection tests passed.
Timelapse backend/frontend sources match main
exactly, so their accepted encoding tests and platform packages are reused rather
than repeated for this source-only archive checkpoint. No 0.15 installer was
built or published by this synchronization.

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

## Saved manual merges in collections (rc.3, 2026-12-06)

The `feat/archive-discovery-scope` candidate targets `0.15.0-rc.3`. A persisted
`manual_trip_merges` directive plus exact assigned source paths now identifies a
saved user merge in the read-only collection projection. Complete component
trips from other owners appear beneath it as **Saved component trips**, retaining
their original owner, IDs, annotations and rendered-output references. They are
not counted again as independent top-level trips. Equivalent memberships retain
links to every original saved version. No stored grouping is rewritten.

A larger trip, equal date, similar duration or directory depth is insufficient
proof of a user merge. Crossing/ambiguous merges remain visible with an explicit
overlap message; missing/tombstoned members do not authorize containment. Nested
compatible merges form a finite hierarchy by strict source-set containment, not
by an assumed version order or timer. Directory specificity remains only the
existing presentation fallback for equal memberships without a manual directive.

The catalog now reads merge directives, membership, saved completed-render counts
and annotation counts in one SQLite read snapshot per owner. The sidebar can show
stored timelapses/annotations before owner activation. Counts remain specific to
their saved owner; alternative annotations or outputs are not represented as
though they were copied to the preferred trip. Selecting a saved component or an
equivalent version retains the collection scope when that complete trip fits it.
Switching owners no longer triggers another whole-collection refresh merely
because runtime metadata or a loaded array changed.

Verification: 21 native archive tests passed, including compatible and crossing
merges, missing proof, incomplete membership, saved-result counts and byte-for-byte
unchanged source databases after collection reading. The 21 existing targeted
frontend tests passed. A synthetic browser check exercised one merged row with
two selectable components, preselection summaries, preserved collection scope,
view/playback state and no scan or redundant catalog-refresh calls. These do not
prove the contents of any private archive; actual owner data is not available in
this workspace.

[The rc.3 Ubuntu prerelease](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.3-ef5494a-ubuntu)
is published, not Latest. GitHub run
[47675282192](https://github.com/Marcus-P/trip-viewer/actions/runs/47675282192)
built exact source `ef5494ac12e4274ee383c7c301e15ca24e20f474` and passed bundled
H.264/H.265 synthetic decoding. The exact downloaded CI tar passed both checksum
sets and native startup through `start.sh` in the reused Ubuntu container. Its
separate Test data directory existed and the production directory was absent.
The tar SHA-256 is
`c106224034c19a87fd3a452ff0de3fc983d35a2155cf48333aa7eabda2d30827`,
matching GitHub's uploaded asset digest. Anonymous download returned HTTP200.
Source/dependency/native notices are included. Configured private-address checks
passed for new source/identities, release text, packaged notices and the actual
CI application binary without printing marker values. Latest remains `v0.14.0`.

For the remaining real-data check, close the previous test instance, run rc.3's
`start.sh`, reopen the same parent folder and inspect a saved manual merge with
its retained component trips. Check preselection render counts and both sidebar
views. No manual re-merge or new timelapse encoding is required for this check.
Later starts reuse the extraction. This validates private-archive behavior only
when the owner supplies that result; the synthetic tests do not establish it.

The owner uses actual archives. Do not assume a disposable copy exists. The
separate Test application identity protects application settings, not the selected
archive databases. Collection discovery/projection is read-only; opening playback
can still use the existing owner's local analysis/cache mechanisms. Shared schema
remains 13. Main, develop, stable 0.14.0 and upstream PR21 are unchanged.

Partial merged-trip projections, unindexed-media reconciliation, copy-back conflict
handling and safe undo remain separate unfinished parts of the overall design.
Do not call this corrective candidate the completed archive-management release.

## Combined existing-archive view (local rc.2, 2026-12-06)

The `feat/archive-discovery-scope` candidate now targets `0.15.0-rc.2`.
Selecting a parent containing existing stores reads their saved trips into one
catalog, with a Trips/Folders toggle. It does not create a parent database or run
`persist_and_gc`. The previous overlap-blocking dialog is no longer the picker
path. Missing/unsupported stores produce individual errors without replacing
them or preventing healthy owners from appearing.

References contain the original owner plus trip UUID. Equal UUIDs in independent
owners cannot collide. Exact equal source membership is shown once, preferring
the more specific owner, with links to the other saved versions. Those versions
and their annotations are not copied, combined or removed. Different memberships
remain separate, including manual merges. Unresolved old absolute paths stay
explicitly unavailable rather than being guessed or rewritten.

Opening a catalog trip reads the saved owner membership and reconstructs channels
through existing filename adapters. It preserves saved IDs, merges, tombstones
and durations. Metadata probing is limited to the selected trip and reuses the
owner's fingerprint cache. Cache additions remain beside that owner's database;
GPS, tags and timelapse commands continue using the active owner. Existing
same-owner trip menus and multi-selection remain available. No cross-owner merge
is introduced. The collection root is a local application preference, not an
absolute path persisted into a portable archive.

A child view reads only the ancestor's in-scope segment references. A trip whose
original owner is above that view requires an explicit **Open original archive**
action before playback/editing. Partial merged timelines need a proper clock and
annotation projection; this candidate does not silently widen that scope or
pretend that this part of the design is finished. New media not yet indexed by
existing owners, copy-back reconciliation, photo browsing, priority background
GPS and safe merge undo remain outstanding.

Verification: 14 native archive tests and 21 targeted frontend navigation/folder
tests passed. A headless browser exercised two owner stores with equal trip IDs,
both view modes, selection routing and retained playback state on a view toggle;
no scan or parent-creation call occurred. These are synthetic fixtures and mocked
browser IPC, not hands-on camera or packaged-app acceptance. The isolated native release compiled and started locally. GitHub run
[47657724881](https://github.com/Marcus-P/trip-viewer/actions/runs/47657724881)
built exact source `80ec6fbd5ac803503c866eb9a64aa52823dfc5ae`, passed bundled
H.264/H.265 synthetic decoding and staged a draft download. That exact downloaded
tar passed both checksum sets and native startup via `start.sh` in the Ubuntu
container. The separate test data directory existed; the production directory
did not. Configured private-address checks passed without printing values.

[The rc.2 Ubuntu prerelease](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.2-80ec6fb-ubuntu)
is published, not Latest. Its tar SHA-256 is
`11ce0769a9e1b93a008ccf4796d8111b867af3b596f9295abcc84ff6bb72e66a`,
matching GitHub's uploaded asset digest and the downloaded checksum file.
Anonymous direct download returned HTTP200. Stable Latest remains `v0.14.0`.
The package includes source/dependency/native notices. Close other test instances,
run its `start.sh` against the existing disposable archive tree and check the
previously blocked parent folder, owner selection and both sidebar modes. Later
starts reuse the extracted AppImage without downloading or installing it again. The previous
rc.1 download below remains an older single-owner preview. Main/develop, stable
0.14.0 and upstream PR21 are unchanged.

## Previous rc.1 archive-management UI candidate (2026-12-06)

`feat/archive-discovery-scope` now targets `0.15.0-rc.1` for isolated Ubuntu
acceptance, retaining the 0.14 application scope. It is an initial implementation
stage, not completion of the full collection design. Main, develop and upstream
PR21 remain unchanged.

The sidebar has a saved Trips/Folders switch. A runtime-only directory map uses
the existing VIOFO parser and known Movie/RO layout to suppress media-container
levels while preserving user groups. Unknown layouts retain actual folders.
Merged trips spanning directories appear once at their common ancestor; no
segment or trip identity is rewritten. Switching modes does not scan, decode
GPS or change playback state. Archive-only/unresolved trips stay visible.

A source-boundary correction accompanies the hierarchy: recognized VIOFO
containers are grouped independently before probing and during duration-based
regrouping. Matching filenames in different user groups no longer discard
channels or combine their trips. Movie/RO share their known container; other
formats keep their existing grouping policy. Existing single-container IDs and
protected-segment handling have targeted regression coverage.

Folder selection now runs read-only boundary discovery. When saved child
archives or an owning ancestor are found, a dialog offers existing archives
instead of silently creating another database. It opens one archive at a time.
Overlapping parent stores are not offered for ordinary broad reconciliation;
combined ownership and safe reconciliation still need implementation. This is
not the final multi-archive collection UI or a scoped playback projection.

The initial host had no GTK/WebKit development libraries. A reusable local
Ubuntu 24.04 Docker image now supplies the project's native dependencies, using
the existing Rust toolchain/cache. Reuse image `tripviewer-ubuntu-24.04-build`
rather than reinstalling the same dependencies. Slim build images also need
`xdg-utils`; retain trusted CA configuration for packaging downloads and readable
distribution permissions. Actual native compilation passed with eight
discovery and 80 scan tests. TypeScript, 19 targeted frontend tests, IPC/version/
documentation checks and headless browser checks passed. Browser checks use
synthetic data and mocked native calls: both modes, saved preference, selected
trip/playback position, compression, cancelled selection and existing-archive
selection were checked without creating a parent database. They do not replace
hands-on desktop or archive tests. The local portable package also passed bundled
H.264/H.265 synthetic decoding and startup under Xvfb with separate Test app data.
Direct release-asset upload from Cloud failed at the upload host despite working
repository/API access. Ubuntu-only staging run `47647437984` succeeded for exact
source `ab1a58d` through the separate `build/archive-sidebar-015-ubuntu` workflow
carrier. Two earlier attempts built and decoded successfully but did not satisfy
the runner's graphical-start directory assertion. The final job therefore staged
the package as a private draft, and that exact downloaded CI artifact was then
started and verified in the working local Ubuntu container before publication.
Its separate `com.tripviewer.evidencetest` data directory was confirmed and the
production identifier's data directory was absent. The codec and startup checks
cover different facts; neither is a real-footage acceptance claim. The carrier
does not merge workflow overrides into application branches or repeat the unit
suites.

[The immutable Ubuntu prerelease](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.15.0-rc.1-ab1a58d-ubuntu)
is now published, `prerelease=true`, and not Latest. Its archive SHA-256 is
`1fed55c8977d3252c4b9146a3c707c7b15ff0fa9d429a4025244e2612d02fc44`,
matching GitHub's uploaded asset digest and the downloaded checksum file. The
anonymous direct download returns HTTP200. The tag targets exact source
`ab1a58d99767db15c3f7930486e57c57c0a7f263`; later documentation/spacing-only
commits do not require another binary. All internal payload checksums pass and
the package includes source/dependency/native copyright material. Configured
private-email marker checks passed without printing their values. Latest remains
stable `v0.14.0`; main/develop and upstream PR21 were not changed by this work.

For acceptance, close other Trip Viewer instances, extract the download and run
its `start.sh` against the existing disposable test archive. It extracts the
AppImage only once, needs no FUSE or installation, and reuses that extraction on
later starts. Check both sidebar views and retained selection/playback position.
At a root already opened directly at Movie, there may be no meaningful group
folders to show. The pending cross-archive collection is not certified by this
single-owner UI preview.

The candidate uses the existing Evidence Test identifier/settings and a
prerelease-only download. Shared schema remains 13, with existing extension and
backup handling retained. Do not install over the stable app or claim that
separate settings make selected archive databases separate copies. Use the
owner's existing disposable acceptance archive for the focused UI test.

## Archive-management implementation started (2026-12-06)

Branch `feat/archive-discovery-scope` continues from the concept branch, which
is based on released main plus its documentation handoff. Upstream freshness
passed against `01e20d6` before application work. No permanent branch or upstream
PR was changed. Application version remains 0.14.0 during this initial local
development; this is not a new installer or release-ready PR.

The first implementation provides read-only archive-boundary discovery through
`archive/discovery.rs` and the `discover_archives` IPC. It finds the nearest
ancestor store and nested stores, preserves unavailable/incomplete boundaries,
ignores internal outputs and does not follow linked stores or recording folders.
It does not open SQLite, validate schemas, create extensions, choose write owners
or resolve overlapping inventories. A discovered database path is not a claim
that the database is valid. The sidebar is not yet connected to this inventory.

The scan command now rejects subfolder inventory replacement before metadata
probing or persistence. Existing navigation already scans the active archive
root, so normal loading is retained. Future folder views must use scoped reads
and explicit inventory completeness, not bypass this guard or feed a filtered
trip list into archive-wide `persist_and_gc`.

Verification: ten focused Rust tests compile the actual discovery/scope source
modules in an isolated harness with direct dependency versions pinned from the
project lockfile; twelve existing archive-navigation tests and TypeScript
checking pass. New Rust modules are formatted and the diff passes whitespace
checks. The current Cloud runtime lacks GTK/WebKit development packages, so this
does not establish native Tauri compilation or a validated desktop package.
Do not request a user archive/playback retest for this internal foundation.

Next integration work remains schema-aware read-only owner loading and overlap
resolution, scoped data/write routing, then both required sidebar views. Safe
merge undo and its operation receipts remain a separable implementation. Keep
the full design and acceptance gates in [the concept](ARCHIVE_MANAGEMENT.md);
do not describe discovery alone as completed archive management.

## Next-version archive-management concept (2026-12-06)

The owner requested completion of the
[portable archive-management concept](ARCHIVE_MANAGEMENT.md) before application
implementation. It specifies collection references to authoritative child
archives, additional results beside each discovered database, explicit scan
scope/completeness, overlap and copy-return handling, schema-13 compatibility
limits and safe merge-undo availability. Existing merge directives alone do
not establish a lossless undo. The required sidebar switch offers flat trips or
a directory hierarchy compressed at verified media-container boundaries, so
Movie/RO/Photo do not become unnecessary navigation levels. This is a scoped
projection of existing trips, not new grouping or recalculation. GPS scheduling and photo associations remain
separable contributions. The provisional next feature version is 0.15; this
documentation does not change application versions or implement those features.

Work is isolated on `design/portable-archive-views`, based on released main plus
the existing publication handoff. Main, develop and upstream PR21 are unchanged.
Upstream freshness checked against `01e20d6`: no missing upstream commits at
concept preparation. Documentation-only checks apply; no builds, archive
modifications, external comments or new release are required for this step.

## Stable0.14.0 published; main and develop synchronized (2026-12-05)

[Release v0.14.0](https://github.com/Marcus-P/trip-viewer/releases/tag/v0.14.0)
is published and Latest. Both permanent branches point to
`fa47849e5e0e593aa378a373d8c794ad68e3d01f` with version0.14.0.
PR28 integrated the full fork into develop as `e69afe1`; PR29 promoted the
finalized release to main as `fa47849`. Develop then fast-forwarded to that main
head without a new merge commit or rewritten history. Existing branches remain.

Required develop CI `47576128742`, main CI `47577613925` and stable publication
`47578616418` succeeded. Linux/native/frontend and Ubuntu install/codec/GL checks,
Windows installer validation and experimental universal macOS packaging passed.
The two GitHub merge commits use the verified owner no-reply author and public
GitHub Webflow committer; neither used a private account address. All source
contributor ancestry is retained. Upstream `01e20d6` is included; PR21 remains
separate and unchanged. No upstream comment was published during promotion.

All five published package/bundle checksums match GitHub asset digests. The
anonymous direct Ubuntu DEB URL returns HTTP200. Windows, Ubuntu AppImage/DEB/
bundle, experimental Mac DMG and license material are present. Temporary native
release transfers were removed by the successful release workflow. The scoped
owner Ubuntu acceptance and automated archive compatibility evidence above are
not a claim of manual production-schema17 conversion or every-camera testing.

Feedback routing and the retained actual run duration are now in the stable
packages. The source does not migrate shared archives above schema13; keep
archive-local extension data and recovery backups. Missing upstream VIOFO
recognition remains distinct from database readability. Do not promise that old
applications implement fork-only features or that future unknown schemas work.

The archive-safe staged upstream adoption proposal is prepared privately for
use after refreshing the actual PR21 merge/discussion. It separates the existing
GPS preview index, metadata reuse and GPU processing from optional UI and legacy
fork conversion. No further owner encoding test is requested. This handoff-only
documentation update is on the retained integration branch; it does not trigger
another stable release or modify main/develop after their verified publication.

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

This is the current status index; the detailed records below retain the evidence.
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

Upstream PR21 remains a separate, frozen contribution awaiting maintainer
assessment. Findings in this 0.14 fork candidate are not automatically evidence
of the same behavior in PR21. This index neither changes PR21 nor publishes a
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

- Await upstream review of PR #20; retain `contrib/viofo-playback-081` and address concrete review findings when requested. PR #16 is superseded/closed.
- Broader original-recording camera/firmware, codec and OS validation remains open; preserve existing support and test evidence.
- Maintenance: mixed static/dynamic `archive.ts` Vite import warning, large bundle, careful cargo-sweep setup, exact toolchain `NO_STRIP` effects, targeted dependency/audit review. Do not conflate these with a media regression or run blind audit fixes.
- Further feature proposals (unapproved): audio-source picker, mirror views, clip/snapshot/GPS exports; preserve historical design ideas without claiming implementation.
- Generally useful upstream contributions should branch from current upstream and isolate suitable changes from fork branding/release configuration. Preserve contributor authorship rather than submitting the entire fork history as a single patch.
