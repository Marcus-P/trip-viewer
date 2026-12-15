# Scope the separate playback reliability contribution

Scope proposal, not a ready code PR. The owner asks whether the existing fork
player can be reused. Yes: the same upstream components are extended, but source
inspection identifies persistence/GPS coupling that prevents a blind file copy.
Reference implementation: work/viofo-upstream-compatibility at9ac9f4f. Its complete
frontend/playback/IPC cluster is +2115/-155 across16files; that is a reference,
not an accepted extraction size. Preserve the maintainer's current camera work.
Do not claim the current echo is fixed without targeted runtime evidence.
The already agreed Linux→NVENC→playback order is not being re-negotiated.

**State:** prepared issue; not submitted upstream. Do not publish the whole queue at once.

[Open the fully prefilled issue form](https://github.com/chrisl8/trip-viewer/issues/new?title=Scope+the+separate+playback+reliability+contribution&body=Following+your+request+to+separate+the+playback+changes+from+PR+%2321%2C+I+propose+reusing+the+existing+reliability+work+from+my+fork+rather+than+introducing+a+different+playback+framework.%0A%0AI+tested+your+camera+branch+at+%60c27cfa2%60+on+Ubuntu+24.04+with+A229+Pro+2CH%2F3CH+recordings.+Playback%2C+seeking%2C+RO+playback%2C+parking+GPS+and+the+new+driving%2Fparking+trip+split+work.+Doubled+parking+announcements+after+seeking+and+echo+in+indicators%2Fmusic+remain+open.+After+fullscreen+pause%2Fplay+the+three+pictures+appeared+aligned%3B+the+audio+observation+alone+does+not+establish+picture+drift.%0A%0AThe+fork+already+extends+the+same+%60VideoGrid%60%2C+%60ChannelPanel%60+and+%60SyncEngine%60+structure.+In+the+previously+tested+compatibility+candidate%2C+Original+1x+audio%2C+seeking+and+fullscreen+synchronization+worked+on+my+setup.+Its+explicit+media-element+mute%2FdefaultMuted%2Fvolume+handling+is+a+candidate+for+the+current+echo%2C+not+a+confirmed+fix+for+it.%0A%0AA+playback-only+contribution+could+reuse+that+work+for%3A%0A-+Single+audible-channel+ownership+and+cleanup+across+source%2Fview+changes.%0A-+Deterministic+seek%2Fplay%2Fpause+handling+and+stable+fullscreen+transport.%0A-+Healthy-camera+continuation+and+bounded+recovery+when+one+camera+fails.%0A%0AThe+existing+implementation+also+calls+persistent+media-health+and+progressive+GPS+APIs.+Those+need+separating+from+the+transport+work%3B+I+would+keep+the+GPS-cache%2Fdatabase+design+in+its+own+issue.+Existing+upstream+audio-selection+behavior+should+remain+unless+a+change+is+agreed.+The+fork%27s+additional+muting+outside+Original+1x+should+not+slip+into+an+unrelated+echo+fix.%0A%0AWould+you+prefer+a+narrowly+verified+audio+fix+first%2C+or+one+coherent+playback-only+PR+covering+these+related+transport%2Flifecycle+changes%3F+I+can+retain+the+existing+upstream+patterns+and+exclude+settings%2C+overlays+and+archive-management+features.+Codex+assists+extraction+and+tests%3B+current+audio+reproduction+and+final+scope+remain+to+be+verified.%0A)

**Title:** Scope the separate playback reliability contribution

```markdown
Following your request to separate the playback changes from PR #21, I propose reusing the existing reliability work from my fork rather than introducing a different playback framework.

I tested your camera branch at `c27cfa2` on Ubuntu 24.04 with A229 Pro 2CH/3CH recordings. Playback, seeking, RO playback, parking GPS and the new driving/parking trip split work. Doubled parking announcements after seeking and echo in indicators/music remain open. After fullscreen pause/play the three pictures appeared aligned; the audio observation alone does not establish picture drift.

The fork already extends the same `VideoGrid`, `ChannelPanel` and `SyncEngine` structure. In the previously tested compatibility candidate, Original 1x audio, seeking and fullscreen synchronization worked on my setup. Its explicit media-element mute/defaultMuted/volume handling is a candidate for the current echo, not a confirmed fix for it.

A playback-only contribution could reuse that work for:
- Single audible-channel ownership and cleanup across source/view changes.
- Deterministic seek/play/pause handling and stable fullscreen transport.
- Healthy-camera continuation and bounded recovery when one camera fails.

The existing implementation also calls persistent media-health and progressive GPS APIs. Those need separating from the transport work; I would keep the GPS-cache/database design in its own issue. Existing upstream audio-selection behavior should remain unless a change is agreed. The fork's additional muting outside Original 1x should not slip into an unrelated echo fix.

Would you prefer a narrowly verified audio fix first, or one coherent playback-only PR covering these related transport/lifecycle changes? I can retain the existing upstream patterns and exclude settings, overlays and archive-management features. Codex assists extraction and tests; current audio reproduction and final scope remain to be verified.
```
