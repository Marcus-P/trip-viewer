# Fork consolidation and upstream adoption

## Current consolidation register

@Marcus-P authorized a history-preserving integration. Codex assists
implementation and verification. The archived planning material below
retains its own scope, date and contributor attribution.

- Fork stable `da60b75237a0fa9796becbc0af7a6bf44a296d9e` (`v0.14.1`).
- Fork integration base `1d4f57a7321d47f1850e0282ebaa3550c20a1034`.
- Upstream `3ca204ef4ee0518aa3e27189874d779d3b6bbe09`; application tree
  equals `v0.7.0` (`2c3f4c9489c9c1b2b3aab7d96020243740f73ca9`).
  The extra commit concerns upstream macOS packaging.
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
| P01–P04 | Fork direct seek, stable sync clock, channel-local recovery and audio policy. Upstream PR26 lifecycle and decoder retirement. | Unresolved. Combine lifecycle and element/clock guarantees; exercise seek across clips, gaps, rapid toggles, fullscreen and audio. |
| P05–P06 | PR28 zoom adopted upstream. Fork camera visibility, visual primary and crop/mask overlays. | Retain overlays and evaluate zoom together with transforms and source resets; verify existing layout preferences. |
| G01–G02 | Fork VIOFO lineage, upstream selected adoption (PR21) and independently extended camera readers. | Prefer current upstream readers where parity is demonstrated; inspect parking, protected clips, A129 and new camera dispatch. |
| G03–G05 | Fork parser generation 8, provenance and checkpoints; upstream PR29, generation 2 and scaled per-clip cache. | Unresolved. Keep last good tracks and distinguish provenance. Test unavailable originals, stale writers, archive switching, resumed reads and progressive gaps. |
| G06–G08 | Fork route seek, timeline/chart and bookmarks; upstream speed units and adopted protected marker. | Retain fork interactions and settings; verify timebase and bookmark merges. |
| A01–A03 | Fork load/progress, metadata cache and media health; upstream new camera groups and I/O fixes. | Retain user feedback and health semantics. Review incomplete scan, renamed files and cache identity. |
| A04–A06 | Identical SQL migrations 1–13. Fork archive extras and known schema 14–17 conversion; upstream grouped Manage, verified SD import and post-PR29 merge behavior. | Mandatory data gate. Use synthetic/copy fixtures for legacy rollback, archive-only tracks, path storage, import/delete ordering and persisted extras. |
| A07 | 0.15 ancestry reuse, opened-folder chooser and saved views. | Deferred experimental functionality. Preserve history and separate read reuse from ownership, writes and relocation. |
| T01–T03 | Fork AMD/Intel/NVIDIA calibration, decoding and scaling; upstream GPU reserve and retry. | Unresolved. Preserve platform and fallback coverage; review shared host/GPU budgets and avoid redundant probes. |
| T04–T06 | Stable prepared sources, SSD budget, storage stop and ETA; 0.14.2 scope and recovery remain separate. | Retain completed outputs. Test cancellation, constrained storage, per-channel resume and clear status before considering candidate ready. |
| S01–S02 | Fork settings, manual same-fork stable updater and feedback. Upstream native settings and signed updater. | Retain fork update and feedback destinations, installer selection and existing preferences. Compare new settings individually. |
| I01–I03 | Stable fork identifiers and installers; upstream Flatpak/signing/macOS release choices differ. | Fork infrastructure remains the release baseline. Flatpak and changed Mac distribution are product decisions. Verify exact version/config and upgrade metadata before promotion. |

A merge-tree preview confirms direct conflicts in workflow/package files,
GPS/camera scan, the player, and timelapse. Automatically merged paths still
require subsystem review. Both ancestries must be checked on the actual merge
commit. The integration branch is not an acceptance build at this checkpoint.

Upstream PR29 is merged. The [December 28 A229 Pro USB-HDD acceptance](
https://github.com/chrisl8/trip-viewer/issues/25#issuecomment-8147878102) is complete
for instrumented `2c3f4c9`. It covers progressive results, recovery and restart
reuse. Reuse the evidence until implementation changes require targeted retests.
Keep the temporary line between available sections as a separate presentation
case. The earlier 76-file benchmark remains distinct from this application test.

Candidate contribution order after comparison with current upstream: direct
segment seeking, route click seeking, archive load feedback, progressive route
gaps, RO grouping/media health, then narrowly scoped timelapse pieces. Prefer
existing upstream reader/cache work and check for maintained alternatives before
preparing any candidate. No contribution is assigned or published here.

## WP1 resolution checkpoint

This dedicated checkpoint saves resolved index entries from the pending merge
of the pinned baselines. It is a recovery branch for those paths, with no
integrated ancestry or build claim. Never promote it directly. Resume the
pending merge from the pinned checkpoint parent and restore these exact paths
from the resolution checkpoint after verifying the same upstream head. Then
finish the open paths and review automatically merged code before committing
the real two-parent merge.

Preserved fork workflow, Tauri configuration and npm manifests match the
fork baseline byte for byte. The checkpoint uses the fork package version and
manual updater. Upstream-only signed updater and Flatpak workflow entry points
remain in upstream history, outside the fork workflow set. Upstream Linux
display initialization retains the libva preload and incorporates the
settings-controlled renderer defaults. The selected VIOFO timing file has
the same runtime logic. The naming resolution keeps both Thinkware forms.

The map resolution reuses upstream camera-aware route drawing while allowing
a seek only on validated, short edges or a known point. It also retains
upstream progressive GPS status and the fork timeline's seek handler.
Paused zoom uses the upstream implementation including its focused tests.
The branch also records the merged IPC declarations and resource gating module
registration, which still rely on unresolved integrated application paths.

Later resolutions also retain the upstream VIOFO camera kind, parking and
per-folder sibling discovery. The reader keeps fork decode/validation timing
and the bounded-reader regression test. The scan retains its progress,
metadata cache, manual camera selection and archive-root guard, and requires
the upstream cross-platform ID rebuild before persisting a scan. Cache pruning
needs separate scope review when scanning a subtree or an incomplete inventory.

The app shell retains fork feedback and preferences alongside upstream Manage.
The unified segment tag bar preserves the fork's saved-track source for place
creation while using upstream's delete confirmation. The channel panel frees
decoders on unmount and retains the fork's audio policy and recovery guards.
Native fullscreen integration and the shared seek/clock lifecycle remain open.

Verification was performed on the pending merge tree on Linux x86_64.
Targeted Vitest runs passed 22 map, zoom and speed-unit tests, 15 zoom,
audio-policy and video-lifecycle tests (zoom overlaps the prior run), and eight
delete-plan and segment-GPS tests. Locked offline Cargo metadata and parser-only
syntax checks for the selected Rust scan/VIOFO files passed. These checks do
not represent a full compile or validate archive writes or playback hardware.
No installer or Actions dispatch was performed.

### Index entries to restore

- `.github/workflows/ci.yml`
- `.github/workflows/flatpak.yml`
- `.github/workflows/release.yml`
- `.github/workflows/verify-dry-run.yml`
- `.gitignore`
- `DESIGN.md`
- `LINUX_DEV_SETUP.md`
- `README.md`
- `RELEASING.md`
- `package-lock.json`
- `package.json`
- `scripts/mac-release.sh`
- `scripts/verify-updater.sh`
- `src-tauri/Cargo.lock`
- `src-tauri/Cargo.toml`
- `src-tauri/capabilities/default.json`
- `src-tauri/src/gps/viofo.rs`
- `src-tauri/src/gps/viofo/parking.rs`
- `src-tauri/src/gps/viofo_timing.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/linux_media_env.rs`
- `src-tauri/src/scan/grouping.rs`
- `src-tauri/src/scan/mod.rs`
- `src-tauri/src/scan/naming.rs`
- `src-tauri/src/scan/viofo.rs`
- `src-tauri/src/timelapse/mod.rs`
- `src-tauri/tauri.conf.json`
- `src/App.tsx`
- `src/components/MainNavTabs.tsx`
- `src/components/UpdateChecker.tsx`
- `src/components/hud/SpeedReadout.tsx`
- `src/components/issues/IssuesView.tsx`
- `src/components/loader/TripList.tsx`
- `src/components/manage/SegmentTagBar.tsx`
- `src/components/map/MapPanel.tsx`
- `src/components/map/TrackPolyline.tsx`
- `src/components/map/routeContinuity.test.ts`
- `src/components/map/routeContinuity.ts`
- `src/components/map/routeSeek.test.ts`
- `src/components/map/routeSeek.ts`
- `src/components/review/SegmentTagBar.tsx`
- `src/components/timelapse/FfmpegConfig.tsx`
- `src/components/timeline/Timeline.tsx`
- `src/components/video/ChannelPanel.tsx`
- `src/components/video/pausedZoom.test.ts`
- `src/components/video/pausedZoom.ts`
- `src/components/video/usePausedZoom.ts`
- `src/index.css`
- `src/ipc/gps.ts`
- `src/ipc/timelapse.ts`

### Conflicts still open

- `src-tauri/src/gps/mod.rs`
- `src-tauri/src/timelapse/cleanup.rs`
- `src-tauri/src/timelapse/commands.rs`
- `src-tauri/src/timelapse/concurrency.rs`
- `src-tauri/src/timelapse/ffmpeg.rs`
- `src-tauri/src/timelapse/types.rs`
- `src-tauri/src/timelapse/worker.rs`
- `src/components/video/PlayerShell.tsx`
- `src/components/video/VideoGrid.tsx`
- `src/engine/SyncEngine.test.ts`
- `src/engine/SyncEngine.ts`

GPS/camera scan still needs a single freshness and runtime dispatch contract.
The merged database module currently retains the fork's rollback journal and
FULL sync, which protect archive-local attached writes. The current GPS readers
cannot treat persisted fork generation 8 as an upstream generation 2 result.
Keep old tracks readable and use source/completion provenance for reuse before
any new write path is enabled. Reconcile this with upstream's transactional
input recheck, stale/backfill markers and preservation of archive-only GPS.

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
| R3 Protected indication | Existing RO/event flag visible in trip count and timeline | Main-based draft, 2 files/+10; no file protection mutation or new persistence. [Handoff](handoff/PROTECTED_INDICATORS_PR.md). |
| R4 Playback reliability | Single audible channel, shared clock, seeks, stable fullscreen, channel-local recovery | Stable-fork source: `src/engine/SyncEngine.ts`, `VideoGrid`, `ChannelPanel`, `PlayerShell`. [Extraction proposal](handoff/PLAYBACK_REUSE_PROPOSAL.md); not yet a ready patch or a proven fix for the latest echo. Diagnose first; keep persistence and optional audio-rate policy out. |
| T1 Prepared-source reuse | Read/prepare a camera source once for 8×/16×/60× and encoder retries | Stable 0.14.1: `timelapse/prepared_source.rs`, worker orchestration. First performance package, after agreeing its scope. Preserve job/output/curve formats. |
| T2 Local working cache | Move temporary preparation away from the archive drive; release owned temporary files | Stable 0.14.1: prepared-source/storage modules and cache setting. Depends on T1; separate minimal configuration from the full settings redesign. RAM is used through the OS file cache, not a full-video RAM allocation. |
| T3 Bounded prefetch | Prepare the next camera while encoding the current one | Stable 0.14.1: `timelapse/prefetch.rs`, storage/concurrency. Depends on T1/T2; cap workers and account for disk space before overlapping work. |
| T4 Low-space sequential fallback | Defer insufficient-space prefetch, complete current tiers, release source, then continue | 0.15 candidate refinement; do not describe it as already shipped in 0.14.1. Depends on T3; distinguish cache exhaustion from output-volume exhaustion and real I/O failures. |
| T5 Additional GPU paths | AMF, QSV, VA-API and separately experimental VideoToolbox; independently verified decode/scale profiles | Stable-fork `timelapse/ffmpeg.rs`, types and probes. Offer one backend/profile at a time on the R2 capability contract. Availability and successful encoding are distinct from playback acceleration. |
| T6 Bounded calibration | Select useful concurrency/profile using measured local capabilities | Stable 0.13 onward, retained in 0.14.1: `timelapse/calibration.rs`, `concurrency.rs`. Depends on verified profiles, not on 0.15. Opt-in/default and benchmark cost need an explicit decision. |
| T7 Progress and elapsed time | Clear phase/completion information and retained run duration | Stable-fork progress/events/UI; candidate low-space messages where applicable. Independent UI/event scope; do not claim a file-count percentage predicts remaining time. |
| G1 Progressive GPS | Selected-trip priority, bounded work, cancellation and stale-response guards | Stable-fork `gps/session.rs`, frontend state and IPC. [Discuss the requested issue first](handoff/GPS_CACHE_ISSUE.md). Separate runtime scheduling from G2 persistence. |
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
in the [bounded review menu](UPSTREAM_REVIEW_MENU.md). Chris already accepted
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
