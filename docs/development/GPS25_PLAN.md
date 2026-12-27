# GPS25 contribution dependencies and acceptance plan

Owner basis @Marcus-P; source/structure analysis with Codex assistance. Decisions
remain with upstream maintainer @chrisl8. Discussion:
https://github.com/chrisl8/trip-viewer/issues/25#issuecomment-8110898947
Current upstream `fd8848895e2816e4f00d2cd6f81ca8becf12e99c`.

## Existing candidate, not a second implementation

PR1 is local `contrib/gps-track-cache-safety`, head
`daaaa6f26a62b8481f3324d69ede627c2368ec2b`, based directly on current main.
The previous local commits are retained on backup/gps25-audit-history-20261227;
review history was consolidated because all unpublished contribution authors
were the same verified owner. Upstream ancestry/authorship is unchanged.
Seven Rust files; no rule documents, versions, packaging, migrations or deps.
Errors and incomplete decoder reads cannot become completed archived tracks.
Missing sources retain existing tombstones and the previous route. The input
snapshot includes segment identity/order/timing/type and is checked with a
SQLite IMMEDIATE transaction before publication. Timelapse/backfill reuse it;
GPS failure doesn't prevent otherwise viable encode-context preparation.
Tolerant single-file Wolf Box/70mai behavior remains available; batches that
can be persisted use strict completion checks. New strict tests preserve the
existing tolerant decoder tests rather than weakening them.

Evidence:503 Rust tests pass (2 existing ignored),73 frontend tests, TypeScript/
Vite build, upstream Clippy plus tests-as-errors, shared schema13 unchanged.
The owner downloaded/tested c3d6b47, but no detailed acceptance outcomes were
provided; that package predates this audit. No physical test ofdaaaa6f is claimed.
The owner published [Draft PR29](https://github.com/chrisl8/trip-viewer/pull/29)
from the reviewed branch after the integration lacked upstream write permission.
The [Issue25 reply](https://github.com/chrisl8/trip-viewer/issues/25#issuecomment-8116924295)
was verified against the complete draft. No merge or release is authorized.
Initial hosted frontend/Linux/Windows Rust checks passed; pending macOS checks
are not recorded as successful. Refresh live checks before review/merge decisions.

The actual manual merge writer previously deleted saved GPS rows. PR1 now
checks this path too: where stored positions exist, it computes a complete
merged track outside the write transaction, verifies sources again before
committing, and publishes replacement GPS with the merge atomically. Missing
or unreadable sources block that data-loss case before side effects. An empty
stored result alone does not impose that guard, but is invalidated on merge.
No stored coordinates are discarded while a failed rebuild remains pending.

## Proposed work allocation and actual dependencies

PR1 -> PR2 save/reuse -> PR3 progressive processing -> repeat app measurements
-> reassess persistent checkpoints. Chris listed the same two follow-ups; the
owner prefers reuse before progress. Offer that order and ask which parts Chris
wants to own. Do not assign him tasks or implement competing large follow-ups.
Preparation does not require waiting for PR1 merge; review/merge bases must
explicitly follow this dependency. PR2/PR3 are not independent merge-order PRs.

Separate local worktrees/branches `contrib/gps-save-reuse-prep` and
`contrib/gps-progressive-prep` start at the reviewed PR1 head. No follow-up runtime
code is implemented; their deltas against PR1 are zero. This preserves current
architecture without prematurely publishing or duplicating Chris' work.

## PR2 save/reuse: concrete integration boundary

Current call path: TripList.onSelectTrip loads trip_gps, then unconditionally
extractGpsBatch again for Original gpsByFile. loadTripGps returns [] both for
missing and successfully empty rows. MapPanel Original consumes segment-local
points, while tiered playback consumes concatenated trip-time points.

Reuse existing DB CRUD and PR1 load_or_extract_trip_gps; add no store. A focused
command result must distinguish missing from completed-empty. After successful
complete reads, persist atomically through PR1 validation and reuse the stored
track even without timelapses. Keep failure/absence separate from []. Original
presentation needs known segment durations/concat offsets, not wall-clock guesses.

Existing fork pieces worth adapting, not copying wholesale:
- src/utils/segmentGps.ts: local-window projection, half-open intervals and final
  endpoint handling; tests cover bounds/invalid timing.
- src/state/gpsPreviewIndex.ts: partition once, avoiding repeated whole-track
  filtering. Introduced bed7a86; current source includes18f1128 ancestry.
- ensure_trip_gps and ensure_trip_gps_checked in gps/mod.rs: existing complete
  persistence and stale-write checks, but coupled to archive collections,
  fingerprints/extension data. Reuse the contract and tests, not that framework.

Likely touched upstream boundaries: gps/mod.rs, existing GPS IPC type, TripList
and MapPanel/current state. Keep interfaces explicit and tests colocated upstream.
Do not change sync engine, decoder physics, schema, existing speed curves or
camera grouping. A flat archived track loses explicit clip ownership at equal
boundary timestamps: half-open windows and gap-aware interpolation must be
validated; ambiguous old endpoints must not be used to invent cross-clip fixes.
That is a follow-up acceptance/design point, not claimed solved by PR1.

Tests required before PR2: missing versus completed-empty cache; cached Original
uses no GPS source reads; correct local/concat conversion; invalid durations;
first/last/exact boundaries and gaps; originals missing; restart; errors retain
saved route; input changes invalidate; stale archive/trip replies ignored.

## PR3 progressive processing: concrete integration boundary

Use existing Tauri IPC channels/events and store fields, one request identity
bound to the actual ArchiveSlot DbHandle, trip and generation. Prioritize current
clip and required neighbors while retaining canonical input indices and boundary
validation. Use an in-memory completed-result map to skip loaded clips only when
source and neighborhood contexts still match. No checkpoint persistence.

Reuse contracts/tests from fork gpsPreparation.ts (session identity, in-flight
request reuse, baseline restore on error) and GPS progress event code. Do not
port its collection scheduler, media-health extensions or checkpoint store.
The fork extract_trip_gps_segments_ordered emits a segment then revises boundary
results when its next neighbor arrives. That is not sufficient to satisfy the
new requirement that displayed results be final validated, not provisional.
Current upstream validate_boundary mutates edges and returns early for fewer
than2points; finality can depend on previous boundary decisions. Arbitrary
current-first validation order therefore requires focused equivalence tests;
three raw neighboring reads alone must not be asserted universally sufficient.

Count actual finalized clips (including successfully empty), not elapsed time.
Stop queuing old work on trip/archive switch; check cancellation between reads
and before events/commit. A started blocking File read may finish; discard its
obsolete result. Never publish partial GPS as a complete trip. Preserve prior
valid archived route until a full successful batch commits through PR1.

Tests required before PR3: current-first scheduling; neighbor dependency and
canonical-boundary equivalence (including short clips); progress monotonicity;
empty versus failure; cache reuse; cancel; A->B->A; same trip ID in different
archives; late success/error/event; complete atomic publication only.

## App performance protocol after implemented follow-ups

Use the same76-file copied selections; preserve run order/cache labels. Record
build SHA and actual pool size. UI readiness must be an event that visible
validated data were applied, not a guessed delay. Count actual decoder entry/
completion, not metadata stat calls. Separate total extraction, first visible
validated clip, reopen and process-restart measurements. Then switch trips while
extracting and verify zero cross-trip/archive writes or UI updates. Do not call
cached opens faster because of storage without measuring source-read counts.
No implementation or new measurements of these follow-ups is claimed yet.

See the concrete [app measurement protocol](../testing/GPS25_PERFORMANCE.md).

## Checkpoints remain separate

Durable per-clip progress and avoiding repeated source reads after interruption
are valid functional benefits even without an uninterrupted-run speedup. Current
measurements do not quantify restart savings. After PR2/PR3, measure interrupted
first reads and recovery before deciding whether a separate disposable cache
adds sufficient benefit. Existing fork extension data includes user bookmarks
and must never be treated as that disposable cache. No new store without a
separate design decision and publication approval.
