# Portable archive views and safe trip separation

Status: 0.15 rc.7 source candidate after stable-main 0.14.1; no public stable release.
The rc.5 source extends the rc.3 implementation, which indexes persisted trips across existing owners,
including overlapping stores, and routes selected trips to their original owner.
Trips/Folders are collection views, not another database. Exact equivalent
memberships retain selectable references to every original saved version.
Scoped playback projections, unindexed-media reconciliation, copy-back conflict
handling and safe undo remain outstanding. See [project state](PROJECT_STATE.md)
for verification. No shared database schema change is proposed.
Requirements and workflow concepts are from @Marcus-P; Codex
assisted with source investigation and design wording. Existing upstream code,
authorship and MIT notices retain their own provenance.

## 0.15 scope after the 0.14.1 baseline

Integration baseline: main `da60b75` after checked PR31 promotion. Package
publication and targeted integration checks are recorded in project state.

The 0.15 archive candidate retains the complete stable application. The 0.14.1
source cache, continuous channel preparation, storage-stop UI and machine-local
cache settings belong to its baseline, not to new archive-management features.
The shared archive database remains schema 13. A normal merge of stable main
preserves both lines of work; no public history rewrite or upstream PR replacement
is part of this synchronization.

| Addition beyond 0.14.1 | Implemented state | Main boundary |
| --- | --- | --- |
| Discover existing archives above/below a selected folder | Discover owner boundaries without creating a replacement parent database | `archive/discovery.rs`, archive IPC and selection dialog |
| Combined saved-trip collection | Read existing owner stores in consistent snapshots; route selection back to its real owner and IDs | `archive/catalog.rs`, `archive/stored.rs` |
| Flat Trips / compressed Folders sidebar | Keep meaningful user groups, compress verified technical media containers and retain view/selection state | `CollectionTripList`, `TripFolderList`, archive-navigation state |
| Saved alternatives and manual-merge hierarchy | Retain equivalent saved versions; show component trips only with actual saved merge proof; surface conflicts | `archive/arrangements.rs`, catalog and collection sidebar |
| Saved-result summaries before selection | Display each saved owner's own timelapse/tag counts, preserving output provenance | Owner snapshot and collection sidebar |
| Scan and recording-container boundaries | Reject partial inventory replacement and keep independent VIOFO recording containers separate | `scan/scope.rs`, `scan/mod.rs` |

| Ancestor/descendant result reuse | Reuse completed equivalent renders at their original paths and current signed GPS payloads; do not copy video or result rows | `archive/reuse.rs` |
| Raw GPS reuse across different groupings | Match source fingerprints, parser, mode and health; revalidate raw observations against actual neighbours | `archive/checkpoint_reuse.rs`, GPS checkpoint worker |
| Merged-trip folder subsets | Project original owner clocks into the selected segments for renders, GPS and bookmarks; retain original IDs | `archive/view.rs`, `gps/scoped.rs`, playback curve mapping |
| Add previously unregistered recordings | Additive discovery on folder selection/restore and manual Refresh; owner-local commits and collision/unstable-source refusal | `archive/reconcile.rs` |
| Prioritized background GPS | Default-on setting, one background trip, selection promotion at segment boundaries and library-session cancellation | `gps/scheduler.rs`, `gps/session.rs`, background GPS state |
| Verified merge undo | Transactional affected-row receipts for unchanged new merges without render jobs | `trips/undo.rs` |
| Refresh after a copy-back | Re-read saved versions, restart analysis context and reopen the selected owner without scanning or overwriting another version | Archive navigation and collection Refresh |

These are implemented source/preview capabilities, not a declaration that all
archive-management requirements are finished. Original saved stores, contributor
authorship and release/version history remain authoritative.

### Validation and deliberate limits

The implementation still needs focused desktop acceptance on actual archives,
particularly partial playback, additive discovery and background selection priority.
Unknown legacy render curves are preserved and require the complete owner view.

Folder selection/restoration shows saved results first and automatically checks
for additional recordings. Known media are not re-probed; saved groups/results
are not regrouped. Trip selection and view switching do not repeat this work.
Queued metadata scans are serialized and superseded queued folders are skipped.
Completion updates the catalog without resetting active playback.

Manual Refresh reopens a selected owner after a subtree/database is returned,
then checks for new recordings; explicit reopening pauses playback and returns
to Original. Internal catalog refresh remains read-only. Separate saved versions keep their
own annotations and renders, and the UI explicitly says changes are not merged
or overwritten automatically. A three-way annotation merge between separately
edited copies is not implemented. Never replace or delete a store automatically
because another store appears newer, larger or has more tags.

Undo is deliberately conservative: only unchanged new merges without timelapse
jobs receive usable receipts. Historical/rendered merges and later edits remain
ineligible. Background work skips reversible merges and unconverted legacy fork
stores; opening such a store explicitly retains the existing verified migration
and backup policy. Reopening the library retries skipped/failed work, without
polling. Photos and Docker/NAS are deferred; displaying Photo containers does not
claim photo association or a photo viewer.

### Using the collection

1. Open a parent or child directory. Existing stores are discovered below it and
   along the direct ancestor chain; ancestor siblings are not enumerated.
2. Switch Trips/Folders freely. Selecting a saved trip opens its actual owner;
   a folder subset does not create another archive or duplicate a render.
3. New recordings are checked automatically when selecting/restoring a folder.
   The compact **Refresh** action also checks for additions and reloads a subtree
   returned from another application. Old saved groups are retained; new groups
   may be merged explicitly. Normal scans leave no large panel in the sidebar.
4. In Settings → Player, **Prepare GPS in background** is enabled by default.
   The selected trip takes priority; other saved trips run one at a time.
5. The trip menu offers **Undo trip merge** only while its receipt remains safe.
   A partial trip's menu excludes whole-trip destructive operations.

### Separable contribution order

1. Isolate inventory-scope protection and proven recording-container separation.
2. Offer read-only owner discovery and saved-result access, retaining existing
   store/ID boundaries.
3. Offer the combined saved-trip catalog and provenance-aware alternatives.
4. Add the Trips/Folders presentation and saved manual-merge hierarchy on that
   catalog; do not make a UI view authorize cross-owner database writes.
5. Implement writable reconciliation and safe undo only after their remaining
   data-preservation requirements have focused evidence.

These are dependency-aware options for review, not commitments or instructions
for @chrisl8. The upstream maintainer can choose scope and order. The existing
VIOFO contribution remains independent. Future contributions should use current
upstream code style and refresh upstream before preparing their actual diffs.

## Goal and 0.14 baseline

Opening a different folder depth should change the view, not discard existing
analysis or create competing ownership of the same recordings. Results must
travel with an external drive, including when a recording group is copied.
Existing upstream archives remain independently usable at their original roots.

In 0.14, `archive.rs::open_archive` opens the database under the selected root.
`db/mod.rs` uses `.tripviewer/tripviewer.db` and the fork's archive-local extension.
There is no discovery of other archive owners. Segment IDs depend on paths
relative to that root (`scan/grouping.rs`, `model.rs`), so changing roots can
produce different IDs. `scan/walker.rs` recursively finds MP4/MOV files; it does
not establish nested archive boundaries. PDF documents are not video inputs.
`db/segments.rs::persist_and_gc` performs archive-wide inventory reconciliation.
These are implementation constraints, not evidence that federation exists.

## Recognizing saved manual grouping

The collection reads the existing schema-8 `manual_trip_merges` directives with
its trip snapshot. A complete saved manual merge may contain component trips
from another owner only when all their assigned source paths belong to its
actual source set. Keep those component entries and their own data accessible
beneath the merged entry; never delete or remap them. Do not select a grouping
merely because it is larger, newer-looking or stored deeper in the tree.

Equivalent versions retain original owner references and separate saved render/
annotation counts. Prefer a recorded manual merge for equivalent membership;
otherwise the existing directory-specific presentation fallback does not claim
that one version is authoritative. Incomparable competing merges, unresolved
paths and tombstones cannot establish a unique grouping. Show those cases rather
than inventing an outcome. No cache or annotation is transferred between owners
by this view projection.

Never assume the selected archive is a test copy. Separate application identity
isolates settings, not archive contents; browsing must stay read-only and existing
owner-local persistence must retain all original user data.

## Ownership and views

An **archive owner** is an existing archive root with its authoritative shared
database and local extension. A **collection** indexes owners below a selected
folder. A **view** restricts displayed recordings to the selected subtree.
A **recording set** identifies related camera channels and modes using verified
camera information; an arbitrary user folder alone does not prove that identity.

```mermaid
flowchart TD
    R[Selected parent folder] --> C[Collection index: relative references]
    C --> A[Existing archive A]
    C --> B[Existing archive B]
    A --> AC[Shared database: schema 13]
    A --> AE[Local extension: additional results and provenance]
    B --> BC[Shared database: schema 13]
    B --> BE[Local extension: additional results and provenance]
    V[Selected subfolder view] --> A
```

The collection is not a replacement database for all child content. In
particular, **new analysis and other additional information for a discovered
upstream archive are stored in that archive's own `.tripviewer` directory**.
Use the existing versioned extension for fork-only data and shared tables only
where their established schema and meaning apply. The collection may retain a
rebuildable summary; it must not become the only copy of child results.

### Discovery and newly encountered recordings

1. Enumerate the requested subtree, finding conventional archive stores and
   supported media. Do not follow symbolic links or inspect arbitrary database
   files as archives. Ignore internal output/cache trees as media inputs.
2. Read supported stores consistently. Unknown schemas or inaccessible stores
   remain visible as unavailable boundaries; do not silently replace them.
3. Keep existing ownership and IDs. A collection reference combines an owner
   namespace with the owner's local ID, rather than rewriting shared IDs.
4. For unowned recordings, reuse the nearest unambiguous owning ancestor when
   it belongs to the same archive scope. If none exists, create one normal
   archive at the explicitly selected root. Do not create a database in every
   video folder. A nested owner remains a boundary even inside a new root.
5. On explicit refresh or reopening, discover newly created child archives and
   reconcile changed inventories before accepting affected writes. Filesystem
   notifications may invalidate observations but do not prove a scan complete.

For overlapping legacy parent/child inventories, retain both stores and their
user data. Show each confirmed physical recording once, preserving alternate
provenance and conflicting annotations. Prefer the most specific existing owner
for new local results only after identity and coverage are verified. Ambiguity
blocks consolidation, not unrelated playback. Do not delete parent records or
interpret different IDs as proof of different footage. This overlap resolver
must precede writable collection integration.

Collection paths are relative to the collection root; media paths remain relative
to their owner. Owner identity is persisted in the local extension without
changing upstream IDs. A copied owner can share provenance with its source:
equal identity alone is not proof of equal current contents. Never persist a
machine's home path or mount point as the portable locator. Do not bypass
`paths.rs` containment checks with unchecked parent traversal.

### Required for 0.15: reuse independent of selected folder depth

The selected directory is a view boundary, not a reason to create a competing
store or duplicate generated video. Existing databases, derived analysis and
rendered timelapses must remain reusable whether their owner is above, at or
below that selection. Parent collection summaries retain references to those
owners and outputs; they must not copy their durable data or video files merely
to populate a preview. This is a required 0.15 acceptance condition, not an
optional later storage optimization.

Search the canonical selected directory's direct ancestor chain through its
filesystem root. Do not impose an arbitrary one-, two- or three-level cutoff,
and do not recursively enumerate siblings or other branches of those ancestors.
There is a finite number of parents: each step removes a path component. Check
only the conventional store marker at each level, then inspect candidate stores
read-only for relevant saved membership. Finding one store is not a reason to
stop: it may have no relevant records or lack results present in a higher store.
Traversal of descendants remains restricted to the explicitly selected subtree.
Keep existing symlink, containment and unavailable-boundary safeguards. An access
error or interrupted discovery is not evidence that no reusable result exists.

A directory relationship or matching local trip ID alone does not authorize
reuse. Verify the selected recordings and their saved owner-local membership;
for a generated output also verify source order/coverage, channel, tier, timeline
or speed curve, relevant generation parameters and the referenced file's
availability. Reuse an established valid result through its original owner and
path. Do not assign new IDs, remap a different owner's timeline, or copy a
rendered video just to make a child view work. A result for a larger merged trip
requires a proven projection before it can stand in for the selected subset.
Equivalent saved alternatives retain their provenance; conflicting results are
not resolved by depth, modification time or a bare filename match.

If a reusable result is absent, compute only the missing or invalid work and
persist it with the verified owning archive. Additional fork data stays beside
that owner's shared database in its versioned extension. If ownership is
ambiguous or unavailable, preserve the stores and report the limitation instead
of silently creating another database or encoding the same work again. New
recordings without a verified owner retain the discovery/reconciliation rules
above. Do not delete, relocate or consolidate existing stores or outputs as part
of discovery; such cleanup needs separate authorization and recovery evidence.
The shared baseline remains schema 13, and existing upstream archives stay usable.

Required regression cases before claiming this complete:

| Scenario | Required evidence |
| --- | --- |
| Open a child without a local store; its ancestor has the complete trip and outputs | Retain original owner/IDs, display only the chosen scope and reuse output files without new database creation or encoding. |
| A nearer store lacks results that exist in a higher direct ancestor | Discover both; retain and validate the higher result without scanning sibling directories. |
| Open a parent containing already computed child archives | Reference and display saved results without duplicating database contents or videos at the parent. |
| Equivalent or conflicting records exist at several levels | Present one proven recording membership with retained alternatives; no silent overwrite, deletion or incompatible output reuse. |
| A selected scope contains only part of a merged trip | Preserve all source stores and require a correct timeline projection; never pass a full-trip output off as the subset. |
| Referenced output is missing, stale or unavailable | Distinguish invalidity from inaccessible storage; recompute only proven missing/invalid work, with no automatic cleanup. |

Current implementation: discovery now retains all direct ancestor stores.
Complete in-scope saved trips can activate their actual owner without broadening
the collection. `archive/reuse.rs` provides read-through render references and
GPS reuse with matching payload/source provenance; the encoding queue skips
completed equivalent tuples without inserting alias rows or copying files.
Saved merged-trip subsets now use runtime clock projections for GPS, bookmarks
and supported render curves, retaining original per-channel file positions.
Partial GPS extraction writes independent segment checkpoints, not a partial
replacement of the owner's complete trip row. Whole-trip destructive operations
and regeneration require the complete owner scope. Hardware validation and the
remaining reconciliation/undo work are still required before declaring the 0.15
archive goal complete.

### Scope, updates and compatibility

| Situation | Required behavior |
| --- | --- |
| Open parent containing existing archives | Discover owners, reuse their results and show their union within the selected scope. |
| Open a child | Display only that subtree; read its owning ancestor or child store without assigning new recording IDs. |
| Upstream creates a new child archive later | Discover on refresh; preserve its database and store additional local results beside it. Reconcile any overlap explicitly. |
| Upstream modifies an existing archive | Inspect actual relevant database state and source signatures; do not trust our extension revision or modification time alone. |
| Open an empty archive hierarchy for the first time | Create the normal selected-root archive; later child views reuse it in this application. |
| Owner is offline or unreadable | Mark unavailable; do not treat its recordings or references as deleted. |
| Cancel a partial scan or select a smaller scope | Preserve out-of-scope records and completed work. Never pass a partial inventory to global garbage collection as complete. |

Inventory results carry explicit owner, observed scope and completion status.
Only a completed scan of an owner's authoritative scope may authorize its
ordinary inventory reconciliation. Browsing is never such authorization.

The shared baseline remains schema 13. Extensions are durable user/analysis data,
not disposable caches. Existing verified legacy conversion and backups remain
unchanged. An unmodified upstream binary can use a supported shared database at
its real root; it cannot discover our collections, extension-only features or
ancestor ownership automatically. If it opens another folder and creates a new
archive, our next discovery must accommodate that store without changing it
merely to add it to the collection. This is not universal old-version support.

### Copying a subtree and returning it

If the owning `.tripviewer` travels with the copied subtree, reuse its portable
records after checking source availability. If ownership stayed above the copy,
recover only information actually present locally. Recompute missing derived
data as necessary; do not invent lost bookmarks or manual decisions. An explicit
future export can package dependent metadata for a self-contained subset, but
ordinary filesystem copying cannot copy metadata it did not include.

On return, compare provenance and changed records. Reuse unchanged results,
invalidate only affected analyses, retain independent user changes and surface
real conflicts. Do not use blanket newest-file-wins or overwrite a newer store
with the returning copy. Missing referenced folders are not deletion requests.
Potential redundant stores may be reported only after verifying that all user
data and references are retained elsewhere. Deletion or relocation requires a
separate explicit action and recoverable plan; it is not part of discovery.

## Safe separation of manually merged trips

Both implementations already persist directives in `manual_trip_merges`
(`0008_manual_trip_merges.sql`). `db/manual_trip_merges.rs::delete_merge` can
remove a directive, but merge chains are flattened. The merge operation also
rebases bookmarks, reassigns segments/tags/jobs and can remove superseded output
files (`trips/merge.rs`). The helper alone is not a safe full undo operation.

The current source records receipts only for new merges without timelapse job
rows. The trip menu exposes undo only while affected rows remain unchanged;
new analysis, annotations or encoding conservatively disable it. Rendered-output
merges and historical directives are ineligible. Restoration is transactional,
including GPS/bookmarks, and leaves original media untouched. Receipt hashes
are checked again inside the write transaction; failed restoration rolls back.
This bounded implementation does not promise to undo every historical merge.

Expose **Undo trip merge** only when a read-only capability check proves it can
restore the affected grouping and associated user data without loss. Recheck
that capability inside the write operation. Hide the action when unavailable.
Do not present a partial reconstruction as an exact undo.

For future merges, record a small operation receipt in the owning extension:
affected member IDs, previous merge directives, segment membership and clock
mapping, affected annotation before-images and output references. Record only
the affected data, not full database or video copies. Preserve subsequent edits;
if their safe mapping cannot be established, undo is unavailable. Already deleted
media cannot be restored by a receipt. Do not promise to undo every historical
merge: reconstructed natural groups are useful only if all related data can
also be mapped safely. Existing recordings must not be re-encoded merely to
make an undo button available.

Apply the change transactionally with the existing cross-file integrity
requirements and rollback on failure. Cross-owner merges are excluded from the
first implementation: a collection view does not authorize rewriting several
independent archives as one. Existing older readers remain usable, but do not
gain our new UI or operation receipts.

## Sidebar: directory hierarchy or flat trips

Both presentations are required for the planned archive-management feature.
Provide a visible switch between **Folders** and **Trips** in the sidebar.
These are two views of the same selected scope and existing trip identities,
not different scans, archive layouts or grouping algorithms. Switching views
preserves the selected trip, playback position and available analysis. Remember
the presentation preference without modifying the shared archive schema.

**Trips** shows the flat list of recognized trips within the opened scope.
**Folders** retains meaningful user-created hierarchy, then shows recognized
trips directly at the recording-group level. It is not a raw filesystem browser:
technical media subfolders, individual video files and internal `.tripviewer`
directories are not additional navigation levels.

For example, this hypothetical source layout:

```text
Archive/
  Camera-A/
    Recording-group-1/
      Movie/
        front.mp4
        RO/
          protected.mp4
      Photo/
        snapshot.jpg
    Recording-group-2/
      Movie/
        front.mp4
```

is presented as:

```text
Folders                         Trips (same opened Archive scope)
Camera-A/                       Trip A
  Recording-group-1/            Trip B
    Trip A                      Trip C
    Trip B
  Recording-group-2/
    Trip C
```

The letters are illustrative labels for already recognized trips, not a rule
that each file, folder or channel becomes a trip. In particular, Movie, RO and
Photo do not appear as extra branches below Recording-group-1. Photos may later
be accessible through their separate association/viewer feature. Suppressing
their directory level does not assert an unverified photo-to-trip relationship.

Determine the boundary from the discovered hierarchy and recording inventory:

- Retain branches that distinguish independent recording groups or archive
  owners. At a node whose remaining children are only media containers and
  their technical descendants, display its recognized trips directly. The
  number of child folders is not the criterion; two folders do not necessarily
  mean Movie and Photo.
- Use verified camera profiles, existing ownership and explicit user scope to
  distinguish media containers from meaningful grouping folders. Do not rely
  only on hardcoded names, depth, time proximity or the fact that both folders
  contain videos. With unresolved independent groups, retain the meaningful
  branches rather than combining them speculatively.
- For a mixed node containing direct recordings and additional recording groups,
  show its own trips alongside the retained child groups. Ignore PDFs and other
  unrelated documents in this media navigation; they do not prevent compression
  of an otherwise recognized media-container structure.
- Selecting a folder filters to its subtree. If a previously merged trip spans
  several branches, show its in-scope segment projection under the same trip
  identity. Never display out-of-scope footage or persist that projection as a
  split, a new merge or a complete archive inventory. A flat view deduplicates
  the trip; tree branches may reference that same trip with different scopes.
- Opening a media subfolder explicitly still respects that exact scope even
  when the broader view normally suppresses that folder level. Reuse its resolved
  archive owner and existing results. Compression never moves media or storage.

Discovery supplies stable ownership, hierarchy and inventory facts to a small
sidebar projection layer. That layer implements compression, scoped trip
references and the view toggle using existing UI patterns. It must not perform
GPS decoding or create archives while expanding a tree. Use completed inventory
and actual discovery progress; do not infer missing branches from a timeout.

## Related modules, kept separable

| Module / proposed contribution | Responsibility and dependency |
| --- | --- |
| Discovery and ownership resolver | Read supported owners, scopes, overlaps and portable references. First establish this without relocation or deletion. |
| Collection views and scoped persistence | Route writes to the resolved owner; protect partial/offline inventories from global GC. Depends on the resolver. |
| Merge capability and receipts | Safe single-owner undo, independently reviewable; no dependency on a folder-tree UI. |
| GPS scheduling | Prioritize selected segment, then selected trip, then missing work in permitted scope. Background preparation defaults on, is configurable and bounded; selection/cancellation/completion events control work. Existing signatures and GPS validation remain authoritative. |
| Photo associations and viewer | Separate optional feature using verified camera/time evidence. Do not guess links from nearest timestamps or treat every photo as a protected-video event. |
| Sidebar views | Required switch between flat trips and a hierarchy compressed at media-container boundaries. Separately reviewable presentation over the same owner/scope model; no storage migration solely for presentation. |

Movie/RO and adjacent Photo folders may belong to one recording set, but the
names are profile evidence, not a universal camera rule. Preserve manufacturer
adapters, allow explicit scope correction and keep unknown associations unknown.
GPS scheduling must neither infer standstill nor change parking validation.

Implement through existing archive, database, scan and GPS boundaries, extracting
small cohesive helpers where needed. Do not introduce a parallel storage
framework. Refresh then-current upstream before each implementation contribution.
These are fork design decisions and proposed separable contributions; upstream
architecture, order and acceptance remain the upstream maintainer's decision.

## Acceptance and delivery gates

Use small synthetic trees/databases first. Reuse accepted playback evidence for
unchanged behavior; no full archive re-encoding or new hardware test is required
to review this design.

| Check | Required evidence before the relevant implementation is accepted |
| --- | --- |
| Parent first / child first / new upstream child | Same recordings and retained annotations/results; additions beside each resolved owner. |
| Overlapping IDs, duplicate filenames and independent cameras | No false channel grouping or discarded annotations; conflicts surfaced. |
| Partial scan, cancellation, offline owner and read-only media | No out-of-scope GC, destructive fallback or lost completed work; precise unavailable state. |
| Mount change, copy-only subset and copy back with edits | Portable references resolved where possible; minimal missing work; independent changes retained. |
| Old reader → new reader → old reader | Shared schema 13 and existing supported upstream data readable; extension and recovery data retained. Test at actual owner roots. |
| Undo with complete receipt / historical insufficient data / later edits | Action shown only when safe; transaction failure rolls back; no annotation or output loss. |
| Selection changes during background GPS | Selected work takes priority at bounded cancellation points; results cannot leak into another archive/session. |
| Folder/flat toggle and compressed media containers | Meaningful groups retained; Movie/RO/Photo levels suppressed where verified; same trip identities, selection and playback position without new analysis. |
| Mixed folders, arbitrary names and trips spanning branches | No guessed group merge or lost content; subtree projections remain scoped, flat trips deduplicated and unrelated documents ignored. |

First deliver discovery/resolution evidence, then writable scoped views and
single-owner undo as separable changes. The required sidebar views can be
developed independently once the owner/scope contract is established, and must
be included before calling this archive-management feature complete. Optional
photo UI can follow without blocking storage correctness. Implementation still needs
format details, focused tests and a locally testable prerelease before release.
Version metadata and release notes are updated in the implementation/promotion
PR according to the existing versioning policy, not by calling this concept a
finished 0.15 release.
