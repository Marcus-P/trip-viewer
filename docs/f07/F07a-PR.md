# F07a: Configurable Map Following and Recenter Control

This optional follow-up depends on F07. The review range starts at the F07
commit and contains only F07a changes.

> I prepared this optional extension as a stacked pull request to reduce coordination overhead while keeping the previously agreed F07 scope independently reviewable and mergeable.
>
> F07a reflects some additional ideas based on my practical experience with map following. I wanted to provide a working implementation for consideration rather than introduce another round of discussion beforehand.
>
> Please feel free to merge F07 independently and accept, postpone, or decline F07a based on your own preferences for Trip Viewer. There is no expectation that both pull requests need to be accepted.

Manual movement suspends viewport following while the marker and playback
continue. The lower-left recenter button restores following at the user's
zoom. Map settings offer Close, Medium and Far, with Medium matching F07.
Automatic resume offers Never (default), 10, 20 and 30 seconds. The delay
starts when the last gesture finishes. Another gesture cancels the previous
delay. Recenter, trip changes and unmounts clear pending timers. Recenter
waits for the next usable fix if GPS is absent or stale.

The two preferences are persisted in the existing application settings.
The suspended state applies to the current trip and is not stored.

## Verification

- Frontend build and 222 frontend tests passed, including timer and
  gesture checks with a mocked Leaflet map.
- Strict Clippy passed. Rust tests passed with 718 passing and 9 ignored,
  including settings defaults and persistence.
- Actual Ubuntu gestures, rendering and settings across app restart are pending.

Once F07 lands, compare its actual upstream diff with the F07 base of this
branch. If they differ, replay just the F07a commit on refreshed upstream main
and verify the resulting diff and affected behavior before retargeting the PR.
