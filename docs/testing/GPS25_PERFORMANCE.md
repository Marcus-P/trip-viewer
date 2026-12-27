# GPS25 application measurement protocol

Prepared for @Marcus-P with Codex assistance. This is the acceptance protocol
for the agreed future save/reuse and progressive slices, not evidence that they
are implemented or measured. Upstream decides the instrumentation contract.

Use the same copied selection on the owner's NVMe/USB-HDD and record source SHA,
actual Rayon pool size, sequence and any normal unmount/reconnect. Keep caches
uncontrolled unless independently verified; perform no system-wide flush.
The standalone76-file batch spans7natural trips and is not one selected app trip.
Compare the same selected trip and same source state for app-specific numbers.

| Scenario | Evidence to record | Required behavior |
| --- | --- | --- |
| First uncached app track | UI request-to-first-finalized-data event; complete extraction event; actual decoder entries/outcomes | Prioritize displayed clip subject to settled VIOFO boundary evidence; never label provisional points final |
| Reopen same trip | Duration, decoder read count, complete-cache presence including successful empty | No GPS source reads for current complete cache; metadata stats/probes are distinct |
| Restart app | Same measures in new process | Complete track reused from trip_gps; no dependence on old in-memory results |
| Mid-read trip switch | Request/archive/trip generation, queued/started/completed/cancelled reads, applied events | Old job stops queuing and late results/events never alter new trip/archive |
| A->B->A and identical IDs in distinct archives | Same data plus selected scope | Per-request generation, not ID equality alone, prevents late application |
| Added/missing/restored source | Input signature/invalidation event; whether row replaced | PR1 safety remains; no stale or partial completed row |
| Interrupted first read | Successfully finalized count and subsequent restart reads | No persistent segment checkpoint claim; quantify repeated work before later design |

A minimal local diagnostic can log aggregate JSONL events from existing command/
progress boundaries using monotonic clocks. Fields: build, medium label,
request generation, ordinal trip/segment, workers, stage, elapsed_ms,
reads_started/succeeded/failed/cancelled, finalized_clips/total, cache_presence,
complete_track_published. No source paths, footage timestamps, GPS coordinates,
content hashes or automatic uploads. Native and frontend clocks need a defined
request-relative origin; do not subtract unrelated process clocks.

Define first-display evidence as validated data committed to the active map/
marker state for the matching request, with the actual rendering event if
available. A queued IPC message or fixed delay is not readiness. Final completion
means all required reads/neighbor validation succeeded and the current input set
was atomically published. Count real GPS decoder work, not bytes of source file
sizes or successful stat calls. Any block-I/O counters are separately labelled.

Do not start a new measurement series before the corresponding code exists.
Hosted builds, unit tests and owner hardware acceptance remain separate. Use
results after PR2/PR3 to assess how much interruption/restart work persistent
checkpoints would save; progress and durable resumption benefits remain distinct.
