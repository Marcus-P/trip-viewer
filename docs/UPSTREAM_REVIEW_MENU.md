# Separated upstream contributions

Prepared for the Marcus-P fork of [chrisl8/trip-viewer](https://github.com/chrisl8/trip-viewer).
This index follows the [maintainer's requested order](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7682980367).
It is an optional menu of bounded contributions, not a request to review or test
them all. The camera branch remains the maintainer's work; original authorship
and MIT/dependency notices are preserved. Codex assists extraction and validation.

| Topic | What is offered | State / decision |
| --- | --- | --- |
| Linux startup | Host libva and WebKit DMABuf startup;3 files/+122 | [PR23](https://github.com/chrisl8/trip-viewer/pull/23) open; reviewed package/runtime gates pass |
| NVENC availability | Actual HEVC/CUDA pipeline probe and CPU fallback;3 files/+216/-24 | [PR24](https://github.com/chrisl8/trip-viewer/pull/24) open; independent of PR23; complete body/source/diff verified; focused CI/freshness pass |
| Playback reliability | Reuse existing fork audio/seek/fullscreen/recovery work in the existing player structure | [Scope proposal](handoff/PLAYBACK_REUSE_PROPOSAL.md); runtime echo fix and final extraction not established |
| Protected/event display | Trip count and persistent amber timeline outline;2 files/+10 | [Complete independent PR draft](handoff/PROTECTED_INDICATORS_PR.md); TypeScript/19 frontend tests and freshness pass |
| GPS persistence | Agree completed-track reuse versus optional incremental checkpoints, schema 13 | [Issue draft](handoff/GPS_CACHE_ISSUE.md); discuss first, no new implementation |
| VIOFO pairing | Separate, camera-specific handling of reported filename skew | [Issue draft](handoff/VIOFO_PAIRING_ISSUE.md); not a camera-merge blocker, matching rule not implemented |
| Parking-location wording | Distinguish a known representative clip location from a current-frame fix | [Optional later issue draft](handoff/PARKING_LOCATION_ISSUE.md); current one-point behavior remains accepted |

The [longer adoption plan](UPSTREAM_ADOPTION_PLAN.md) is a draft in this fork:
it separates stable features from the unfinished 0.15 archive architecture. It
does not expand the scope of PR23/PR24 or request adoption of the whole fork.

## Submission discipline

The owner has already posted camera test results, Linux PR23 and NVENC PR24.
No additional upstream issue, PR or reminder is published by this preparation. The integration
previously refused createPullRequest; the prepared web forms avoid repeated API
attempts or new credentials. Each handoff includes a whole copyable Markdown body.

The requested reliability sequence stays Linux→NVENC→playback. Independent code
can be prepared in parallel; a preceding merge is not a technical prerequisite
for the main-based NVENC or indicator branch. Refresh actual upstream ancestry
and review the exact diff before submitting. Submit only the next selected
contribution; keep the other texts here until useful. One optional index link in
the next PR is enough context. No extra overview comment or simultaneous issue
batch is needed. The maintainer retains scope, timing and merge decisions.

## What the protected indicator means

RO/event recognition already supplies the flag. The change only displays it:

```text
Trip row:     12 segments · 2 protected
Timeline:    [normal] [protected + selected] [normal]
                       amber outline remains visible
```

It does not protect, unlock, move or rewrite any file. The existing active and
selection fill colors remain; the outline carries the event indication.

## Playback reuse rather than replacement

The fork extends the existing HTML-video player, not a new decoding backend.
Its explicit mute/defaultMuted/volume handling is a plausible candidate for the
reported doubled audio, not runtime proof that this current case is solved.
The old combined source also imports progressive GPS preparation and durable
media-health APIs. Porting the whole fork blindly would restore the broad scope
that the maintainer asked to separate. Reuse the relevant transport/audio code,
retain upstream conventions and test it on the maintainer's current source.
Do not add settings, archive restructuring or the fork's non-1x audio policy
unless separately agreed. A coherent player PR may contain more code/tests than
a tiny indicator PR; the boundary is behavior/dependency scope, not an arbitrary
line cap. No ready player code PR is claimed here.
