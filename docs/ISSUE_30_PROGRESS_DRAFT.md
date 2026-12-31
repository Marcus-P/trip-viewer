Hi Chris,

Thanks for the collaboration so far. Here is a compact update on the contributions we agreed on and the findings from the Ubuntu testing. The release column gives the first upstream release containing a change, or the version where an open finding was observed. Practical verification applies to the specific behavior and test setup described.

**Status key** · ✅ Merged / resolved · 🟢 Practically verified · 🟡 Submitted / partially resolved · 🔵 Planned / under discussion · 🔴 Open issue · ⚪ Deferred

### Agreed contributions

| ID / Topic | Status | PR / Commit | Release | Validation / Remaining work |
| --- | --- | --- | --- | --- |
| GPS route-click and archive-only seeking | ✅ 🟢 | [PR #33][pr33], [`6075568`][merge33] | [v0.8.1][v081] | Verified on Linux with VIOFO and Wolf Box recordings, including Original, all three timelapse tiers, and seeking on trips without originals. The separate marker fix is F08 below. |
| F02 · Cross-segment seeking | ✅ 🟢 | [PR #34][pr34], [`3f57177`][merge34] | [v0.9.0][v090] | All 11 Ubuntu checks passed on candidate `33452d9`, including timeline and route seeks in both directions, paused and playing. [Test report][f02test] |
| Disposable metadata cache | ✅ 🟢 | [PR #35][pr35], [`b6abf3c`][merge35] | [v0.9.0][v090] | Verified on NVMe and USB HDD. After physical USB reconnect, the cache reused all 191 entries with zero MP4 reprobes. Compared scan results matched. [Reconnect report][reconnect] |
| F05a · AMD/Intel hardware encoding | 🟡 🟢 | [PR #46][pr46], [`e1b80db`][f05commit] | Unreleased | Open for review, with three passing CI checks. The final candidate automatically selected Intel VA-API and produced a fully decodable 8× timelapse without CPU fallback on physical Ubuntu hardware. Physical AMD/NVIDIA and native Windows/macOS acceptance remain unverified. |
| F07 · Map following with a margin | 🔵 | [Scope agreed in Issue #30][scope] | — | Agreed as a separate small contribution. Manual dragging and zooming take precedence. |
| Picture-in-picture | 🔵 | [Scope agreed in Issue #30][initial] | — | Start with one inset camera and a choice of corner. |
| Bookmarks | 🔵 | [Design discussion agreed in Issue #30][initial] | — | Design first, including names or notes and what happens when clips are deleted. |

### Findings and follow-up

| ID / Topic | Status | PR / Commit | Release | Validation / Remaining work |
| --- | --- | --- | --- | --- |
| F01 · Silent initial playback | 🔴 | [Audio observations][f01test] | Observed on a v0.8.0 source build | The media volume control showed zero. Raising it restored sound. Audio worked on the next F02 test. The cause and Ubuntu's per-app volume at the time remain unknown. |
| F02 · Brief jump to the start of the destination clip | ✅ 🟢 | [PR #34][pr34] | [v0.9.0][v090] | Direct positioning across Original clip boundaries passed the Ubuntu acceptance above. |
| F03 · Progress during the first encode | ✅ 🟢 | [`ac35ff5`][progress] | [v0.9.0][v090] | Percentage and ETA updated during the first job while the completed count was still 0/1. [Test report][f0346test] |
| F04 · Per-trip Create, Create missing and Rebuild | ✅ 🟢 | [`ac35ff5`][progress] | [v0.9.0][v090] | Create missing generated only the missing output and preserved the three existing files. Labels and selection were checked. Actual replacement on Rebuild and cancellation were outside that run. [Test report][f0346test] |
| F05 · Slow software encoding on the Intel test system | 🟡 🟢 | [PR #46][pr46] | Encoder contribution unreleased | The candidate's Intel functional check passed. The earlier speed, size and quality comparisons remain evidence from the historical benchmark and its tested settings. |
| F06 · Archive opening feedback | ✅ 🟢 🟡 | [`ac35ff5`][progress] | [v0.9.0][v090] | Loading feedback was visible during preparation and when switching archives. Immediate feedback after confirming the folder picker was not checked separately. One v0.9.1 AppImage startup still had a delay. [Test reports][f0346test] · [v0.9.1 observations][v091test] |
| F07 · Map following near viewport edges | 🔵 | [Agreed follow-up][scope] | — | Margin-based following remains a separate proposal. |
| F08 · Missing position, speed and heading on archive-only trips | ✅ | [`8a05d01`][f08], [maintainer confirmation][scope] | [v0.8.1][v081] | Fixed upstream. The earlier practical route-click tests confirmed seeking and recorded the missing marker before this fix. |
| F09 · Multiple folder picker windows | ✅ 🟢 | [PR #38][pr38], [`8d91a82`][f09] | [v0.9.1][v091] | One picker at a time was confirmed on Ubuntu. [Test report][v091test] |
| F10 · Window growth across two monitors | ✅ 🟢 | [PR #38][pr38], [`b45bc09`][f10] | [v0.9.1][v091] | The main window kept its size across restarts and the picker opened on the app's monitor in the Ubuntu test. [Test report][v091test] |
| F11 · Interruption on natural clip changes | ✅ 🟡 | [PR #38][pr38], [`e3a46ae`][f11] | [v0.9.1][v091] | Last-frame hold improved the transition. A brief black or frozen interval still occurred on the tested Ubuntu Flatpak. [Test report][v091test] |
| F12 · Playback stalls and synchronization | 🔴 | [Issue #45][architecture] | Observed on [v0.9.1][v091] | Reproduced on Ubuntu AppImage and Flatpak. The Flatpak showed intermittent Front stalls, synchronization problems at 8× and 16×, and GPS marker jumps at 8×. The cause remains unconfirmed. [Test report][v091test] |
| Detailed processing feedback | 🔵 | [Issue #30 follow-up][f0346test] | — | Ideas discussed include the active hardware path, clearer fallback events, and more detailed progress or history. |
| Further timelapse experiments | ⚪ | [Experimental results in PR #46][pr46] | — | Hardware decoding, GPU scaling, AMD/Intel shared decode and Keyframe60 comparisons remain separate experiments. Configurable output quality is a separate idea. |
| Calibration, working cache, prefetch and archive reuse | ⚪ | [Original scope discussion][initial] | — | Kept outside the agreed upstream contributions. |

This records where the work stands. Existing test reports carry the setup details and the limits of each result.

[pr33]: https://github.com/chrisl8/trip-viewer/pull/33
[merge33]: https://github.com/chrisl8/trip-viewer/commit/607556896ce97bc1aeb95a92ff1bac1f0a488a50
[pr34]: https://github.com/chrisl8/trip-viewer/pull/34
[merge34]: https://github.com/chrisl8/trip-viewer/commit/3f571775d21e1614e088c454306b6b6cc150eb51
[pr35]: https://github.com/chrisl8/trip-viewer/pull/35
[merge35]: https://github.com/chrisl8/trip-viewer/commit/b6abf3c8f1effb93b8abd32efef66e235a449cfc
[pr38]: https://github.com/chrisl8/trip-viewer/pull/38
[pr46]: https://github.com/chrisl8/trip-viewer/pull/46
[f05commit]: https://github.com/Marcus-P/trip-viewer/commit/e1b80db41e7864845b51ac9d24fe4b139d229856
[progress]: https://github.com/chrisl8/trip-viewer/commit/ac35ff5a1ee7d312149990452d7e4f341b16ea58
[f08]: https://github.com/chrisl8/trip-viewer/commit/8a05d011199fbaa19e4dcc0ca0015205c22d4b84
[f09]: https://github.com/chrisl8/trip-viewer/commit/8d91a82f496f33ee13a3beca9573d8d42517a964
[f10]: https://github.com/chrisl8/trip-viewer/commit/b45bc09195c71ed772273c573cf5c4b3a2d418ad
[f11]: https://github.com/chrisl8/trip-viewer/commit/e3a46aec06eb35a390d863ab3f7173a4d238d801
[v081]: https://github.com/chrisl8/trip-viewer/releases/tag/v0.8.1
[v090]: https://github.com/chrisl8/trip-viewer/releases/tag/v0.9.0
[v091]: https://github.com/chrisl8/trip-viewer/releases/tag/v0.9.1
[initial]: https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8155722266
[scope]: https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8206649318
[f01test]: https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8217888941
[f02test]: https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8219065551
[f0346test]: https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8227607694
[v091test]: https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8256504552
[reconnect]: https://github.com/chrisl8/trip-viewer/pull/35#issuecomment-8238392021
[architecture]: https://github.com/chrisl8/trip-viewer/issues/45
