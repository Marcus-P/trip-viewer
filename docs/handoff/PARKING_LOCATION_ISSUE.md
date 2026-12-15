# Clarify representative parking locations versus current-frame GPS

Optional later design question. The maintainer already accepted one point per
clip for now; do not reopen it as a blocker or remove freshness checks globally.
This is separate from the ten-line protected/event indicator contribution.

**State:** prepared issue; not submitted upstream. Do not publish the whole queue at once.

[Open the fully prefilled issue form](https://github.com/chrisl8/trip-viewer/issues/new?title=Clarify+representative+parking+locations+versus+current-frame+GPS&body=The+current+one-location-per-parking-clip+behavior+was+accepted+in+PR+%2321.+My+A229+Pro+recordings+show+the+initial+marker+becoming+grey+while+retaining+its+location%2C+which+is+expected+with+the+existing+freshness+rule.%0A%0AFor+a+later+UI+follow-up%2C+could+we+distinguish+a+representative+observed+location+for+a+known+parking+clip+from+a+GPS+fix+associated+with+the+current+video+frame%3F+That+would+clarify+cases+where+a+marker+is+visible+while+the+interface+says+no+current+GPS+location+is+available.%0A%0AA+change+should+apply+only+to+explicitly+recognized+VIOFO+parking+clips+with+a+known+valid+location.+Driving+clips%2C+other+cameras+and+genuinely+missing+GPS+must+keep+their+existing+behavior.+A+parking+filename+alone+does+not+prove+that+the+vehicle+stayed+stationary%2C+for+example+if+it+was+moved+or+towed%3B+the+label+should+not+invent+that+guarantee+or+a+frame-time+mapping.%0A%0AThis+is+a+product-presentation+question+for+your+decision%2C+not+a+camera-merge+blocker.+No+UI+change+is+implemented+in+this+draft.+Codex+assists+technical+preparation.%0A)

**Title:** Clarify representative parking locations versus current-frame GPS

```markdown
The current one-location-per-parking-clip behavior was accepted in PR #21. My A229 Pro recordings show the initial marker becoming grey while retaining its location, which is expected with the existing freshness rule.

For a later UI follow-up, could we distinguish a representative observed location for a known parking clip from a GPS fix associated with the current video frame? That would clarify cases where a marker is visible while the interface says no current GPS location is available.

A change should apply only to explicitly recognized VIOFO parking clips with a known valid location. Driving clips, other cameras and genuinely missing GPS must keep their existing behavior. A parking filename alone does not prove that the vehicle stayed stationary, for example if it was moved or towed; the label should not invent that guarantee or a frame-time mapping.

This is a product-presentation question for your decision, not a camera-merge blocker. No UI change is implemented in this draft. Codex assists technical preparation.
```
