# Archive relocation preflight

This concerns moving an archive's `.tripviewer` and `Timelapses` directories
from an ancestor into an existing recording subtree **without moving or
re-encoding the original recordings**. Ordinary whole-archive moves retaining
relative layout are a different operation. Main schema 13 stays unchanged.

## Inspect before changing anything

Close Trip Viewer, then run the standard-library Python inventory:

```bash
python3 scripts/audit-archive-relocation.py \
    --source-root /path/to/old/archive \
    --target-root /path/to/recording/subtree
```

The script opens SQLite with `mode=ro` and `query_only`, reads table counts and
registered paths, and checks file presence. It does not decode media, modify
recordings/databases, move/delete anything or upload results. Render-directory
enumeration reads names/metadata only. Run it with the application closed so
main and extension inventories describe the same quiescent archive state.
The report contains aggregate counts, schema and known table names; no actual
media paths/names, coordinates, recording timestamps, annotations or UUIDs.
Unknown tables are counted without exposing their names. Inspect before sharing.
`move_ready` is deliberately always false: this is not an executable move plan.

Interpretation:

- `segments.inside_target` / `outside_target` classify registered master paths
  against the canonical target. Missing files still retain their classification;
  empty or foreign-platform paths do not establish original membership.
- `trips` distinguishes inside-only, outside-only, mixed and incompletely known
  membership. Archive-only trips must not be discarded for lacking source paths.
- `auxiliary_media_references` also checks metadata/health references outside the
  intended subtree. Those counts can include historical cached observations;
  they are not by themselves proof of an additional current trip.
- Timelapse counts distinguish job status, available/missing outputs and MP4s
  not referenced by job rows. Temporary files remain untouched.
- Existing target markers/results, unknown tables and extra archive files need
  deliberate handling rather than overwrite or silent omission.

## Offline prepared copy

A candidate app can now prepare a copy using its normal portable launcher:

```bash
./start.sh --prepare-archive-relocation /path/to/old/archive /path/to/recording/subtree
```

Close the app first. This command does not start the GUI or change its settings.
It supports the verified native schema 13 plus extension schema 1 layout; other
layouts are refused. The target must be an existing descendant with no active
archive marker/render directory and no previous preparation. Source directories
must contain only the known regular database files and no live journals.

The command retains every trip, including unrelated or missing-source records,
and all user data. Outside-original references remain absolute to the old
location. It creates `.tripviewer-relocation-<UUID>` below the target, private to
the current account on Unix. This hidden directory is ignored by normal archive
scanning. Space is checked before any render payload is read. It contains:

- `original-snapshots/`: SQLite-consistent main and extension recovery copies.
- `prepared/.tripviewer/`: rebased databases retaining identities and cached
  payloads, with schema, row/payload and reference validation.
- `prepared/Timelapses/`: verified render copies, without encoding. All files
  are retained, including unreferenced/temp files if any; none are classified
  as disposable. Modification times are preserved.
- `PREPARED.json`: local source/snapshot/prepared database hashes, render
  checksums, old/new roots and an aggregate report. This file contains private
  paths and must not be uploaded. It appears only after preparation succeeds.

GPS/checkpoint provenance and metadata keys are rebased, preserving fingerprints
and data payloads. Merge receipts use the original typed Rust serialization and
hashing: available undo stays available and invalidated undo is not reenabled.
No annotation strings are guessed to be paths or globally replaced.

Handled errors remove only that attempt's newly created stage. An abrupt crash
can leave an inactive `INCOMPLETE` stage, which needs inspection before retrying.
Existing data is never overwritten. The old archive and original recordings are
unchanged. The command intentionally reports `activated: false`: do not open the
stage as an archive, rename it into place, delete the source or publish its local
manifest. Preparation is not a cutover. The older read-only inventory remains
available without a new app build; the preparation command requires a candidate
that includes it.

## Safe cutover requirements (not implemented by the inventory)

1. Review the real inventory first. A whole-store move is inappropriate if it
   includes unrelated/mixed/unknown trip membership. Prepare a scoped export or
   retain the original store rather than dropping those rows/results.
2. With the app closed and no worker active, create SQLite-consistent snapshots
   of the main database and **all** durable sidecars, retaining recovery copies.
   Do not copy only a main DB while ignoring WAL or live extension writes.
3. Prepare the destination in a separate hidden staging location. Check free
   space and destination conflicts first. Copy and verify completed outputs;
   never overwrite an existing destination or delete unreferenced/temp files
   merely because this inventory cannot associate them.
4. Rebase verified full source paths to the new root, retaining UUIDs, merge
   directives, tags, places, bookmarks and data payloads. Updating only
   `segments.master_path` or matching filenames is insufficient: include render
   paths, metadata/health keys, GPS source signatures/provenance and checkpoint
   signatures. Preserve fingerprint values because the originals have not moved.
   Merge receipts include row snapshots and hashes; their path-dependent state
   and hashes need a verified transformation, not silent invalidation/deletion.
5. Validate staged database consistency, referential relationships, original
   identities/counts and every transformed reference. Confirm that completed
   GPS/metadata results remain reusable and render paths resolve without encoding.
   Known legacy schemas and unknown extension formats require explicit support;
   never merely lower a schema number or silently discard unknown data.
6. Cutover needs a recoverable journal spanning main/sidecars, render location
   and remembered application roots. A filesystem rename of two directories is
   not one atomic transaction. Keep the original data until acceptance; prevent
   an old remembered ancestor root from recreating an empty archive after its
   marker is retired. Other installed versions have their own remembered roots.
7. Accept existing original/timelapse playback, GPS reuse and user annotations
   in the new owner before retiring the old store. Keep recoverable backups;
   deletion/cleanup is a separate action. A failed/interrupted preparation must
   leave the original archive usable and permit retry without duplication.

The read-only inventory performs no relocation. Offline preparation now supplies
a checked copy, but deliberately does not activate or retire either archive.
A complete cutover must still satisfy the requirements above. Development assistance: Codex; archive
workflow requirements and hands-on acceptance: @Marcus-P. Existing upstream and
contributor authorship/licenses remain unchanged.

## Activate a reviewed prepared copy on Ubuntu

`scripts/activate-prepared-archive.py` activates an existing rc.9 preparation.
It is a standalone standard-library Python maintenance helper; the rc.9 app is
reused and no installer rebuild is needed. The preparation step above must have
completed first. Keep every Trip Viewer instance and archive database tool closed.

```bash
python3 scripts/activate-prepared-archive.py \
    --stage /path/to/recording/subtree/.tripviewer-relocation-UUID \
    --settings /path/to/app-data/com.tripviewer.evidencetest/settings.json \
    --apply
```

Without `--apply`, it validates without publishing directories or updating
settings. The helper is deliberately limited to Linux and the Evidence Test
profile. Stable `com.tripviewer.app` settings are not modified. The preparation
must be private to the current account; local recovery metadata contains paths
and an exact copy of machine settings and must not be uploaded.

Before publication it checks source/snapshot/prepared database hashes, schema,
segment identities and physical original-file references, cached source sizes/
modification times, complete render inventories and both source/copy render
checksums. This reads the existing rendered files; it never encodes, extracts
GPS, reparses original video contents or copies the render payload again.
Changes, target conflicts or open archive handles cause refusal rather than an
overwrite. For a large render set, checksum validation can take time.

A private activation journal retains the exact original and intended test
settings. A lock prevents competing helper runs. Atomic no-overwrite directory
renames publish the prepared render tree first, then the complete database
folder; source permission bits are not loosened by publication, and original
source folders stay in place as the fallback. The helper then
atomically updates only the test profile's remembered archive root, recent list
and known-normalized-root marker, preserving FFmpeg/cache/other settings and
the original settings version (native profiles can validly use version 0 or 1). The
marker avoids legacy startup ID rebuilding; preparation already verified the
normalized paths and preserved IDs.

The journal makes an interrupted command resumable even if a directory rename
completed before its state update. Rerunning the same command validates the
published/prepared locations and finishes the remaining steps. Unexpected
settings changes during an incomplete cutover cause refusal. A completed retry
never overwrites later user preference edits. There is no source cleanup or
history/schema rewrite. Old/new directory renames and profile update are not
claimed to be one filesystem transaction; original data and recovery state
remain available across interruption.

After `activated: true`, start the existing rc.9 app and explicitly verify the
intended subtree in the folder selector. View scope and owner location remain
separate concepts; a previously saved broader view can still be selected.
Check existing timelapse playback and GPS, without re-encoding. Keep the old
owner as the fallback until acceptance. It is not a second live editing copy:
subsequent edits should use the activated target. Any retirement/deletion of the
old owner remains a separate reviewed action, especially with external records.
Return only the aggregate console report; do not share `PREPARED.json` or
`ACTIVATION.json`.

## Diagnose a stopped directory publication

A directory conflict must be inspected before retrying or changing files:

```bash
python3 scripts/activate-prepared-archive.py \
    --stage /path/to/recording/subtree/.tripviewer-relocation-UUID \
    --settings /path/to/app-data/com.tripviewer.evidencetest/settings.json \
    --diagnose
```

This mode does not activate, move, create a lock/journal, edit settings or read
video payloads. Its aggregate report distinguishes both directories existing,
both absent, prepared-only and destination-only for the database and renders.
It describes empty/nonempty destinations, known database row counts/schema,
prepared DB checksum matches, render inventory/size and journal/profile state.
It also distinguishes changed source-file bytes from unchanged SQL contents
when a valid recovery snapshot allows that comparison. That distinction is
information only: no changed source or destination is automatically accepted.
The report contains no actual paths, media names, annotations or coordinates.
Do not upload the recovery manifests to diagnose this error.

The original generic conflict error occurred before this failed attempt's
publication steps, but cannot rule out a pre-existing partial activation or
another application's destination files. Existing targets and all source data
must be preserved until the actual layout is known. A stopped `--apply` can
leave its private lock file; diagnosis itself creates nothing.

## Retain an additional scan-only destination database

The owner reviewed a concrete collision: the target already contained schema-13
main/extension data with four trips/39 segments and metadata for the same
recordings, but no timelapse jobs, annotations, places, bookmarks or raw GPS
checkpoints. The prepared owner retained four trips/40 segments (including the
external record), all 27 rendered jobs, 117 metadata entries and 39 checkpoints.
These are distinct saved versions; matching row counts alone never authorize
replacement or merging.

For this reviewed case, add `--retain-existing-database` to `--apply` (or to a
check-only invocation). The helper requires known table layouts, no live
journals, zero target render jobs/annotations/scan results/bookmarks/merge
receipts, and original recording references covered by the prepared owner's
full-path inventory. Additional manual grouping must already be represented
by the prepared grouping. Unknown tables, new recordings or unique user data
cause refusal. Existing derived GPS/metadata is retained in the exact backup;
it is not guessed into the prepared owner's clocks or trip groups.

After verifying the source, prepared data and renders, an activation journal
records the existing target's checksums and original root context. The entire
old `.tripviewer` directory is atomically renamed, without replacement, into
`previous-target-database` inside the private stage. This preserves both database
files byte-for-byte; nothing is deleted. Only then are the already prepared
renders and database directory published. Permission restrictions from both
source and retained target are respected. Settings are updated last.

A stopped run can resume even if the old directory rename completed before its
journal-state update. Retained hashes are checked, and open handles to the
retained/staged databases also block publication. New target collisions or
changes to the backup cause refusal rather than an overwrite. A completed retry
reports `previous_target_database_retained: true` when the saved checksum set
still matches. Keep the private recovery directory and the original Home owner
until real playback/GPS acceptance; no source or backup cleanup is performed.
The old target is a recovery version, not an automatically merged second live
owner. Its recorded root context must be respected when restoring it.
