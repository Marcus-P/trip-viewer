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

No destructive relocation or automatic repair is currently supplied by this
preflight. The actual local inventory is the next required input. No native app
or installer rebuild is needed to run it. Development assistance: Codex; archive
workflow requirements and hands-on acceptance: @Marcus-P. Existing upstream and
contributor authorship/licenses remain unchanged.
