# Keep protected indicators visible in selected segments and trip rows

New independent source `contrib/protected-indicators-main` at
`fd6e992671636cbbdd9111096baf4873b2adcf8a`, based on upstream main01e20d6a.
Original10-line commitad787a is cherry-picked with author/provenance retained;
no published history was rewritten. This supersedes the older camera-based
branch for upstream submission. Exactly TripList.tsx+6 and Timeline.tsx+4.
Keep this staged until wanted; it does not require the camera merge anymore.

**State:** prepared pull request; not submitted upstream. Do not publish the whole queue at once.

[Open the fully prefilled pull request form](https://github.com/chrisl8/trip-viewer/compare/main...Marcus-P:contrib/protected-indicators-main?expand=1&quick_pull=1&title=Keep+protected+indicators+visible+in+selected+segments+and+trip+rows&body=Active+and+selection+fills+hide+the+existing+amber+event+color+in+the+timeline.+Retain+an+amber+outline+using+the+existing+%60isEvent%60+flag+and+show+the+protected-segment+count+in+the+trip+row%2C+including+when+that+row+is+selected.%0A%0AThis+is+the+separate+indicator+contribution+requested+in+PR+%2321.+%2A%2A2+files%2C+%2B10%2F-0%2A%2A%2C+based+directly+on+current+upstream+main.+It+does+not+depend+on+Linux+PR+%2323%2C+NVENC+or+the+camera+branch.+Existing+event+flags+also+work+for+already+supported+cameras%3B+VIOFO+RO+supplies+the+same+flag+after+camera+support+merges.%0A%0AThe+change+displays+existing+status.+It+does+not+lock%2Funlock+files%2C+change+RO+detection%2C+modify+recordings+or+introduce+a+database+migration.+Codex+assisted+preparation.%0A%0AValidation%3A+TypeScript+and19+existing+frontend+tests+pass+on+%60fd6e992%60%3B+%5Bupstream+freshness%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Factions%2Fruns%2F49423520042%29+passes+for+%60origin%2Fcontrib%2Fprotected-indicators-main%60.+Visual+acceptance+remains+separate.%0A)

**Title:** Keep protected indicators visible in selected segments and trip rows

```markdown
Active and selection fills hide the existing amber event color in the timeline. Retain an amber outline using the existing `isEvent` flag and show the protected-segment count in the trip row, including when that row is selected.

This is the separate indicator contribution requested in PR #21. **2 files, +10/-0**, based directly on current upstream main. It does not depend on Linux PR #23, NVENC or the camera branch. Existing event flags also work for already supported cameras; VIOFO RO supplies the same flag after camera support merges.

The change displays existing status. It does not lock/unlock files, change RO detection, modify recordings or introduce a database migration. Codex assisted preparation.

Validation: TypeScript and19 existing frontend tests pass on `fd6e992`; [upstream freshness](https://github.com/Marcus-P/trip-viewer/actions/runs/49423520042) passes for `origin/contrib/protected-indicators-main`. Visual acceptance remains separate.
```
