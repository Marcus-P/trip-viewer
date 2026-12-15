# Discuss GPS cache persistence and invalidation before a separate PR

Explicit maintainer-requested discussion prerequisite. This draft proposes a
choice rather than presuming acceptance of the fork's existing sidecar design.
No additional upstream-targeted cache implementation has been started here.
Avoid turning it into the separate0.15 multi-owner archive project.

**State:** prepared issue; not submitted upstream. Do not publish the whole queue at once.

[Open the fully prefilled issue form](https://github.com/chrisl8/trip-viewer/issues/new?title=Discuss+GPS+cache+persistence+and+invalidation+before+a+separate+PR&body=Following+your+request+in+PR+%2321%2C+I%27d+like+to+agree+the+GPS-cache+scope+before+preparing+another+persistence+contribution.+My+fork+already+has+an+implementation%3B+this+issue+is+to+agree+a+smaller+upstream+scope.%0A%0AThe+goal+is+to+reuse+completed+GPS+work+and+make+partial+progress+reusable+without+raising+the+shared+archive+schema+above13+or+preventing+older+applications+from+reopening+an+archive.+Existing+annotations%2C+places%2C+merges+and+completed+tracks+must+be+preserved.%0A%0AUpstream+already+persists+complete+trip+tracks.+The+separate+question+is+per-segment+progress+and+invalidation+when+source+files%2C+grouping+or+decoder%2Fvalidation+rules+change.+A+camera-independent+implementation+should+preserve+sparse+tracks+and+should+not+treat+interrupted+extraction+as+a+completed+empty+result.%0A%0AWould+you+prefer+a+first+contribution+limited+to+reuse+of+existing+%60trip_gps%60+storage%2C+or+would+archive-local%2C+separately+versioned+segment+checkpoints+also+fit+your+intended+scope%3F+I+will+keep+the+persistence+design+separate+from+the+camera+and+playback+contributions+until+we+agree+this.+No+migration+to+the+fork%27s+older+schema+17+layout+is+proposed.+Codex+assists+the+technical+preparation%3B+this+is+a+design+proposal%2C+not+a+request+to+adopt+the+full+fork.%0A)

**Title:** Discuss GPS cache persistence and invalidation before a separate PR

```markdown
Following your request in PR #21, I'd like to agree the GPS-cache scope before preparing another persistence contribution. My fork already has an implementation; this issue is to agree a smaller upstream scope.

The goal is to reuse completed GPS work and make partial progress reusable without raising the shared archive schema above13 or preventing older applications from reopening an archive. Existing annotations, places, merges and completed tracks must be preserved.

Upstream already persists complete trip tracks. The separate question is per-segment progress and invalidation when source files, grouping or decoder/validation rules change. A camera-independent implementation should preserve sparse tracks and should not treat interrupted extraction as a completed empty result.

Would you prefer a first contribution limited to reuse of existing `trip_gps` storage, or would archive-local, separately versioned segment checkpoints also fit your intended scope? I will keep the persistence design separate from the camera and playback contributions until we agree this. No migration to the fork's older schema 17 layout is proposed. Codex assists the technical preparation; this is a design proposal, not a request to adopt the full fork.
```
