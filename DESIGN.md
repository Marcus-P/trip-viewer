# Trip Viewer architecture

This is the current architecture of the [Marcus-P fork](https://github.com/Marcus-P/trip-viewer)
of [chrisl8/trip-viewer](https://github.com/chrisl8/trip-viewer). The original
Tauri/React player, import pipeline, camera support, scans and timelapse work
remain upstream contributions. The [inherited design document](docs/history/inherited-DESIGN.md)
is preserved, including its original rationale and observations; its packaging,
updater and roadmap statements do not describe this fork automatically.

## Version boundaries and structural overview

Reviewed 2026-12-15. Published stable `main` and `develop` are 0.14.1
(`da60b752`), including upstream main `01e20d6a`. They retain shared archive
schema 13 and store fork additions in an archive-local extension. Legacy 0.13
used shared schema 17. The separate 0.15.0-rc.9 working source adds archive
collections and scoped views; it is not the stable release and has unresolved
ownership/path cases. The [current status index](docs/PROJECT_STATE.md) separates
source, package and owner acceptance. The [optional adoption plan](docs/UPSTREAM_ADOPTION_PLAN.md)
identifies independent upstream contributions and their compatibility boundaries.

```mermaid
flowchart TB
    UI["React interface: Player, Scan, Review, Timelapse, Places"]
    STATE["Zustand application state and frontend settings"]
    CLOCK["Shared playback clock and channel synchronization"]
    IPC["Typed frontend IPC wrappers / Tauri commands and progress events"]
    RUST["Rust: archives, imports, metadata, GPS, analysis, timelapse"]
    WEB["System WebView: video and audio decoding"]
    FFMPEG["User-configured FFmpeg: generated timelapses"]
    FILES["Archive: recordings, SQLite data, generated outputs"]
    UI <--> STATE
    UI --> CLOCK
    CLOCK --> WEB
    STATE <--> IPC
    IPC <--> RUST
    RUST <--> FILES
    RUST --> FFMPEG
    FFMPEG --> FILES
    FILES --> WEB
```

Playback and generation have different acceleration paths: the platform WebView
plays videos; the optional FFmpeg executable creates timelapses. A working GPU
encoder does not establish accelerated WebView playback. The video server serves
media locally on Linux/macOS; Windows uses Tauri's asset protocol. It is not a
remote footage-upload service. Map tiles and GitHub update checks are separate
network uses.

| Location | Responsibility |
| --- | --- |
| `src/components/` | Views, video grid, map, timeline, dialogs and settings UI |
| `src/engine/` | Playback synchronization, media positioning and interpolation |
| `src/state/` | Current archive/trip/view, progressive work and stale-response guards |
| `src/ipc/` | Frontend/native command and event interfaces |
| `src/settings/`, `src/utils/` | Local preferences/layout and shared time/curve helpers |
| `src-tauri/src/scan/`, `metadata/` | Filename adapters, grouping, MP4 probing and evidence |
| `src-tauri/src/gps/` | Camera-specific decoding, validation and shared preparation |
| `src-tauri/src/db/` | Archive persistence, migrations and versioned extensions |
| `src-tauri/src/import/` | Staged copying, verification and guarded source removal |
| `src-tauri/src/timelapse/` | FFmpeg commands, curves, capability checks, calibration and workers |
| `scripts/`, `.github/workflows/` | Focused checks, privacy/upstream safeguards, builds and releases |
| `docs/`, root Markdown | Working rules, architecture, usage, evidence and release history |

### Recordings, segments and trips

A channel file is one camera's recording. A segment groups related channel files;
a trip is an ordered set of segments. Manual trip merging changes that archive
organization rather than rewriting the original MP4s. Protected/RO status and
parking mode are different properties. Current channel association still contains
a nearby-time heuristic: it is not proof from matching telemetry.

```mermaid
flowchart LR
    FILE["Channel files: Front / Interior / Rear"] --> SEG["Segment: associated channel files"]
    SEG --> TRIP["Trip: ordered segments"]
    TRIP --> PLAY["Playback: shared trip clock"]
    TRIP --> GPS["GPS: candidate extraction, validation, stitching"]
    TRIP --> TL["Timelapse: per-channel output and time curves"]
    GPS --> MAP["Map and speed timeline"]
    GPS --> SAVE["Archive-local reuse"]
```

The shared trip clock connects seek requests from transport, timeline, map and
bookmarks. Individual files have segment-local time; generated timelapses use
known per-channel curves. File-level parking positions do not establish a
frame-timed moving track. No filename marker alone proves the car stayed still.

### Persistent data in stable 0.14

```mermaid
flowchart TB
    ROOT["Archive folder, including external drives"]
    ROOT --> MEDIA["Original recordings: preserved"]
    ROOT --> TV[".tripviewer"]
    TV --> MAIN["tripviewer.db: shared schema 13"]
    TV --> EXTRA["archive-extras-v1.sqlite: fork additions"]
    TV --> BACKUP["Retained SQLite backup before known legacy conversion"]
    MAIN --> SHARED["Trips, segments, places, manual merges, GPS, timelapse records"]
    EXTRA --> ADDED["Bookmarks, media-health evidence, GPS checkpoints/provenance, metadata cache"]
    LOCAL["Computer-local settings and WebView preferences"]
```

Archive databases and generated media belong with the archive; machine-local
settings do not automatically travel to another computer. Another application
must understand an extension to use its extra features. Schema-13 readability is
not identical feature support. Do not delete the extension as a disposable cache:
it also contains user bookmarks. Existing released 0.13 binaries can still apply
their own schema-17 migrations; a newer application cannot change those binaries.
Known legacy layouts are backed up and converted deliberately, never by merely
lowering the version field. See the detailed compatibility record in project state.

### Documentation and development boundaries

`AGENTS.md` is the binding agent entry point. `docs/PROJECT_STATE.md` is the
current evidence/status handoff, including the feature/version index and deferred
ideas. This file describes architecture; `docs/USER_GUIDE.md` describes use;
`RELEASE_NOTES.md` records versioned changes. `docs/README.md` links the documents.
Historical records preserve earlier observations rather than overriding the
current status. This division avoids a second parallel rule or idea catalogue.

Develop features as separable modules/commits, integrate through `develop`, then
promote an accepted version to protected `main`. Upstream contributions are
separate branches with their own scope; an accepted fork feature is not an
upstream merge. Current main publication produces platform packages and durable
release downloads. A test package has a unique RC identity and must not become
a stable updater offer.

## Components

| Area | Current implementation |
| --- | --- |
| Desktop host | Tauri v2 / Rust; system WebView2, WKWebView or WebKitGTK by platform |
| UI and state | React 19, TypeScript, Zustand, Tailwind CSS |
| Playback | Stable HTML video elements, canonical channel clock, channel-local failover |
| Metadata | Pure Rust MP4 probing; no required ffprobe subprocess |
| GPS | Camera adapters include Wolf Box ShenShu, Miltona `gps0`, VIOFO descriptors and inherited upstream 70mai support; Thinkware GPS not implemented |
| Map | Leaflet/react-leaflet with OpenStreetMap tiles and gesture-aware following |
| Persistence | Stable 0.14.1: shared SQLite schema 13 plus archive-local extension v1; legacy 0.13 used schema 17; machine-local settings remain separate |
| Imports | Upstream staging, SHA-256 verification and guarded source-wipe pipeline |
| Analysis | Tag scans, places, Symphonia audio analysis, review and issues views |
| Timelapse | Optional user-provided ffmpeg; per-channel speed curves and coverage |
| Fork packaging | Ubuntu 24.04 x86_64 AppImage and Debian packages; published-release hints, user-confirmed installs |

Hardware acceleration is provided by the available platform media stack, not a
universal guarantee. This fork’s hands-on camera validation covers VIOFO A229
Pro 3CH on Ubuntu 24.04 LTS and Windows 11 x64. Windows 11 worked on the tested
computer without installing another codec/plugin. Windows 10 Front-only 8x generation and finished-output playback were owner-confirmed
after installing the required HEVC codec, for all segments of two trips in the
full fork. This does not certify every Windows 10 workflow. Mac real-footage
playback remains untested; see the
[compatibility record](docs/COMPATIBILITY.md).

The stable fork represents VIOFO as `CameraKind::Generic`. Chris' separate
`viofo-support` branch uses explicit `CameraKind::Viofo`; future upstream
extractions must follow his adapter rather than overwrite it with fork dispatch.

## 0.15 archive-management boundary

The candidate discovers separately owned stores and presents a selected folder
as a scope over their records. Owner databases and generated results remain the
write/reuse targets; changing the viewing level should not create new trip
identities. Partial trips need explicit time projections and guarded mutations.
This changes the one-active-archive model and requires separate compatibility
validation. Strict path reconciliation currently has unresolved external/missing
reference cases. Cross-drive conflicting-edit reconciliation and photo browsing
are not established completed features. See the [archive concept](docs/ARCHIVE_MANAGEMENT.md)
and [adoption/compatibility gates](docs/UPSTREAM_ADOPTION_PLAN.md).

## Player and clocks

`PlayerShell` owns source/trip mapping and the sync engine. `VideoGrid` retains
channel DOM order and changes CSS placement/visibility. Visual primary selection
and camera checkboxes do not replace video elements or choose a new sync clock.
The promoted master remains stable within a source when another camera recovers.

Original playback maps segment-local file time to concatenated trip time.
Timelapse uses `speedCurve.ts` to map file/concat time and identify channel gaps.
Timeline, map and bookmark seeks share the trip-time seek path. Avoid repeated
fine-grained currentTime assignments: on WebKitGTK these can flush pipelines.

Fullscreen uses one player root with logical dashboard/video views; the timeline
can collapse in dashboard mode. Zoom transforms are applied only to paused media
and reset on playback/source changes. Hidden channels retain their media elements.

## GPS preparation and recovery

Camera-specific extraction dispatch preserves the existing camera kinds; VIOFO
is distinguished by its A229 filename within the persisted Generic kind. Segment
candidates retain canonical tie-breaking. A shared pool caps candidate/batch reads
at two workers; ordered boundary validation follows extraction. Descriptor reads
are buffered. GPS parser version is 8, independent of the application/schema version.

Progressive updates publish completed segments and corrections to their left
neighbour. Raw per-segment checkpoints are persisted before stitching so boundary
corrections do not accumulate after restart. Cache checks include source and
health signatures; parsing runs outside long SQLite lock sections. Concurrent
trip selections can rejoin existing work. GPS absence does not stop playback.

Media-health records fingerprint source files. Failed cameras are removed from
the active sync group, with independent recovery probes and bounded backoff.
Healthy channels continue; recovered cameras rejoin as slaves during the source.
The Linux libva/DMABuf work from contributor `gubiq` remains in place.

## Storage and data integrity

An `ArchiveSlot` selects the current `DbHandle`; background workers retain their
own handle so switching archives does not redirect an existing worker’s writes.
Archive-relative paths are resolved through `paths.rs`. Unknown newer schemas are rejected. Stable 0.14 explicitly recognizes
known legacy fork layouts and preserves a SQLite-consistent backup and extension
data before restoring the supported shared schema; this is not a generic downgrade.

Bookmarks store integer milliseconds on the trip clock, scoped to the archive.
Archive-root checks and frontend response generations prevent stale UI updates;
writes are serialized. ID changes cascade; trip merges rebase bookmarked moments
transactionally. Original footage is not modified to store bookmarks or display preferences.

Import safety invariants are in [AGENTS.md](AGENTS.md) and
[CLAUDE.md](CLAUDE.md). Preserve upstream verify-before-wipe and cancellation
behaviour. User-facing scan/import/deletion scopes are documented in the
[user guide](docs/USER_GUIDE.md).

## Timelapse and distribution boundaries

The current persisted curve envelope is **v1**; see
[timelapse alignment status](TIMELAPSE_ALIGNMENT_REDESIGN.md). An inherited v2
proposal is not a claim that this checkout writes explicit v2 fileStart/fileEnd.

Every push to protected `main` triggers native platform package builds and
publication. `RELEASE_VERSION` and the synchronized version files identify the
release; unchanged-version pushes use immutable prereleases rather than replacing
a stable asset.
The upstream updater endpoint/key is not used by this fork. A bounded frontend
check reads the fork’s latest published GitHub release and offers a same-repository
installer download for the compiled target (Windows x64, universal Mac or Ubuntu
x64), with a release-page fallback for unsupported architectures. It does not
install packages automatically or offer
downgrades. The navigation hint and Settings share a cache; network failure does
not affect the playback state. Native CI checks Windows NSIS installation and
basic launch, and the experimental Mac DMG/universal app/signature/basic launch.
These checks do not establish original-footage playback/GPS acceptance. Mac
remains experimental pending a tester. The required ubuntu status waits for all
relevant platform checks; documentation-only work skips native builds/artifacts.
Flatpak is not an implemented delivery channel. See [releasing](RELEASING.md).

## Future work

The next archive-management design is specified in
[portable archive views and safe trip separation](docs/ARCHIVE_MANAGEMENT.md).
It defines owner-local persistence, nested discovery, partial-scan safety and
conditional merge undo. This is a design target, not implemented 0.14 behavior.

Unimplemented ideas remain proposals: alternative audio source, mirrored video,
clip/snapshot/GPX exports and broader hardware/platform validation. Camera
visibility, bookmarks and route seeking were released in 0.6.0;
they are no longer roadmap-only items. Consult [project state](docs/PROJECT_STATE.md)
for active work rather than treating historical design aspirations as commitments.
