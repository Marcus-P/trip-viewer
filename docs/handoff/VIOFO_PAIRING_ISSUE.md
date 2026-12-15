# Handle the separate VIOFO filename-skew pairing cases

Deferred, non-blocking camera follow-up explicitly identified by the maintainer.
This is a scoped issue draft, not an implemented matcher. Do not globally widen
all camera thresholds or silently combine conflicting recording modes.

**State:** prepared issue; not submitted upstream. Do not publish the whole queue at once.

[Open the fully prefilled issue form](https://github.com/chrisl8/trip-viewer/issues/new?title=Handle+the+separate+VIOFO+filename-skew+pairing+cases&body=In+PR+%2321+you+noted+that+VIOFO+filename+times+up+to+five+seconds+apart+are+not+a+camera-merge+blocker+and+should+be+handled+separately.+The+current+camera+branch+retains+the+three-second+window.%0A%0AI+suggest+keeping+a+follow-up+limited+to+VIOFO+channel+pairing%3A+allow+the+confirmed+skew+cases+while+retaining+unique+channel+membership%2C+compatible+recording+context+and+separate+driving%2Fparking+modes.+Ambiguous+candidates+should+remain+separate+rather+than+guessing+a+match.+Other+camera+models%27+thresholds+and+behavior+should+remain+unchanged.%0A%0AThe+exact+matching+rule+still+needs+verification+against+the+grouping+code+and+synthetic+ambiguous%2Fnearby+recording+cases+before+a+code+PR.+This+draft+does+not+claim+that+a+universal+five-second+window+is+safe%2C+or+change+GPS+timestamps+to+force+alignment.+Codex+assists+preparation.+I+am+keeping+this+outside+the+current+camera+and+Linux%2FNVENC+contributions+as+requested.%0A)

**Title:** Handle the separate VIOFO filename-skew pairing cases

```markdown
In PR #21 you noted that VIOFO filename times up to five seconds apart are not a camera-merge blocker and should be handled separately. The current camera branch retains the three-second window.

I suggest keeping a follow-up limited to VIOFO channel pairing: allow the confirmed skew cases while retaining unique channel membership, compatible recording context and separate driving/parking modes. Ambiguous candidates should remain separate rather than guessing a match. Other camera models' thresholds and behavior should remain unchanged.

The exact matching rule still needs verification against the grouping code and synthetic ambiguous/nearby recording cases before a code PR. This draft does not claim that a universal five-second window is safe, or change GPS timestamps to force alignment. Codex assists preparation. I am keeping this outside the current camera and Linux/NVENC contributions as requested.
```
