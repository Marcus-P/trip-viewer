# User guide

This guide covers playback controls, installation and updates.
Download the latest published stable build from
[Latest Release](https://github.com/Marcus-P/trip-viewer/releases/latest).
The fork’s hands-on camera test scope is [VIOFO A229 Pro 3CH on Ubuntu 24.04 LTS,
Windows 11 x64 and a scoped Windows 10 Front/8x test](COMPATIBILITY.md).
The Windows 10 result covers generation and finished-output playback after
installing the required HEVC codec, not every playback workflow or Store edition.

## Version scope and the 0.14 candidate

Stable 0.13 remains the published baseline. The
[version scope index](../RELEASE_NOTES.md#version-scope-index) identifies when
features and corrections entered the fork. The unreleased 0.14 candidate keeps
those features while adding upstream-compatible archive storage and central
settings; it is separate from the narrower PR21 test application.

In the 0.14 candidate, open **Settings → General** for camera detection,
application updates and download statistics, **Settings → Player** for speed
units and camera/map layout, and **Settings → Timelapse** for FFmpeg. Ordinary
preferences apply immediately without Save/Cancel. FFmpeg paths are checked
before use; Browse, Test and Clear retain their existing actions. The sections
for Scan, Review and Places explain where their existing task-specific controls
remain; they do not add new options. The stable-version instructions below still
describe the older settings layout where applicable.

## Install and update

The [installation guide](INSTALLATION.md) explains Windows installers, experimental Mac disk images, the Ubuntu `.deb` installer,
AppImage migration and upgrades without a terminal. The navigation bar shows
new published releases; **Settings → Application updates** can check again and
open the download. Offline checks do not interrupt playback. A test build newer
than the current stable release is not offered a downgrade. The app opens the
installer download; Ubuntu asks you to confirm installation after you close the app.

## Open an archive and select a trip

Use the archive switcher and choose a footage/archive folder. Filename recognition
and metadata probing group channels into segments and segments into trips.
Choosing an archive automatically reloads its files, including when selecting
that same folder again. Switching clears the previous archive's video selection
and cached display data. The app reopens the last reachable archive on startup;
the archive picker starts there. Import-source and archive picker locations are
remembered separately, and Cancel leaves the previous location unchanged.

Choosing a trip starts GPS preparation in the background. The progress counter
advances per segment; playback can continue ahead of analysed GPS. Returning to
a trip or restarting the app reuses completed checkpoints and resumes unfinished
work. Footage without usable GPS can still play.

The **Scan** tab performs tag/analysis scans, a separate operation from opening a
footage folder. “New segments only” can complete immediately when nothing is new.

## Download statistics and feedback

Open **Settings → Download statistics → Load statistics** to read the public
GitHub package counters. Totals cover all published stable releases by package
platform. Expand a release for every package filename, format and download count,
including separate Ubuntu DEB, AppImage and bundle figures. Drafts, prereleases,
source archives and license downloads are excluded. **Refresh statistics** reads
fresh figures; ordinary loads share a fifteen-minute cache. The retrieval time is
shown. Offline/rate-limit errors retain any figures already displayed.

These are package downloads, including repeated, own and automated downloads;
they do not count unique people, installations or successful updates. The platform
is the package target, not the downloader's detected OS or version. Statistics
load only on request and send no installation identifier, media or GPS data.
**Leave feedback on GitHub** opens the project's new-issue page in your browser;
please leave a comment or share your experience there. Posting requires a GitHub
account and your own submission; the app does not post automatically.

## Video views

- **Settings → Display layout** groups the Front, Interior, Rear and map
  checkboxes. Additional camera labels found in the archive are listed too.
  Select the views you want, then choose **Save**; **Cancel** discards changes.
  These settings persist across restarts, including the existing camera choices.
  They save a display preference, not a recording or deletion setting. Visible
  cameras reclaim hidden tiles; a single camera fills the video grid. If every
  camera is hidden, the map fills the viewing area when available. Re-enable a
  checkbox to restore video. Camera hiding does not select a new audio/sync master.
- In **Classic** layout, click a secondary camera to make it visually primary. Double-click the main
  camera for single-camera fullscreen.
- **F/I/R + GPS fullscreen** opens the dashboard. Its timeline/speed graph can be
  collapsed/expanded. Play/Pause is in the lower bar; single-camera fullscreen
  retains its own upper transport. Back/exit navigation restores the prior view.
- While paused, use the wheel or `+`/`−` to zoom, then drag to pan. The percentage
  control resets zoom. Playback resume or source change restores the normal view.

### Overlay layout

Choose **Camera layout → Overlay** above the videos, or choose the default under
**Settings → Display layout**. **Classic** restores the existing tiled view and
its saved proportions. Both layouts reuse the same videos and playback clock.

In Overlay, Front is the background; Rear starts in a rear-view mirror mask and
Interior in a separate rounded overlay. If Front is hidden or absent, the first
visible camera becomes the background. Other visible channel labels receive
their own overlays. Camera visibility and map settings apply in both modes.

Choose **Edit overlay**:

1. With **Drag to → Move frame**, drag an overlay to position it. Drag its
   lower-right handle to resize it. Positions/sizes are relative to the video
   area and remain inside it when resizing the application or entering fullscreen.
2. Select a **Camera** and choose **Drag to → Adjust video crop**. Set **Crop zoom**
   and drag that camera's video inside its fixed frame. The background and frame
   do not move. Cropping fills the mask without stretching the image or exposing
   empty edges. At 100%, some directions may already have no extra image to pan;
   increase Crop zoom to reveal movement in those directions.
   **Horizontal crop** and **Vertical crop** also select the visible part directly.
   Move Vertical crop toward **Bottom / road** to show the lower part of Rear
   instead of the sky. Adjusting zoom or either position slider automatically
   enables Adjust video crop; dragging then moves the video inside the fixed
   frame. The saved crop position also applies when changing zoom.
   **Reset crop** restores 100% zoom and centers both horizontal and vertical
   crop positions (the position sliders show Center). It leaves that frame's
   position/size and all other cameras unchanged; Save retains the reset.
3. **Shape** selects a rounded rectangle or rear-view mirror. Outside the mirror's
   curved outline the layer is transparent, revealing the background. The mirror
   shape does not horizontally flip the recording. **Bring to front** changes
   the selected overlay's stacking order.
4. **Save layout** retains positions, shapes, stacking and crops after restarting.
   **Cancel** discards this edit session. **Reset overlay** previews the default
   overlays; Save applies the reset, Cancel restores the saved arrangement.

The move/crop area and resize handle also accept arrow keys; hold Shift for
larger steps. These keys adjust the editor rather than seeking the video.
Saving/switching modes does not reload the media. Persistent overlay crops remain
through Play/Pause and segment changes; the ordinary temporary paused zoom remains
available in Classic and in single-camera fullscreen. Double-click an overlay or
the background for an uncropped single-camera fullscreen view; exiting restores
the overlay arrangement. Dashboard fullscreen retains the overlay composition.
Layout editing affects display only; it does not alter or export recordings.

## Seeking and bookmarks

Click or drag the timeline; dragging previews locally and seeks on release.
Click the recorded blue map route to seek to its GPS time. Projection between
valid samples follows the displayed route; missing fixes are not bridged.
Repeated locations prefer the traversal closest to the current playhead.

Right-click the graph/timeline to add an amber numbered bookmark. `+ Bookmark`
saves the current position. Left-click a marker to seek, right-click the marker
to remove it. Arrow-and-bar buttons jump to the previous/next mark without
wrapping. Bookmarks use trip time, work without GPS, survive trip changes and
app restart, and are rebased when trips are merged. Selection mode disables
bookmark editing/navigation so segment selection remains unambiguous.

| Key | Action |
| --- | --- |
| Space | Play/Pause |
| Left / Right | Seek backward/forward 5 seconds |
| Shift + Left / Right | Seek backward/forward 30 seconds |
| `[` / `]` | Decrease/increase playback speed (0.5×, 1×, 2×, 4×) |
| D | Toggle drift display |

Arrow seeks use the existing engine path; use the trip timeline, bookmarks or
route for a specific position across segment boundaries. There is no current
`M` shortcut to enable secondary cameras; use their checkboxes.

## Audio, GPS and media errors

On Linux, audio is enabled only in Original / 1× mode; other speeds/timelapse
are muted to avoid validated WebKitGTK/GStreamer audio corruption. A channel-local
video failure leaves healthy cameras running. Recovered channels rejoin without
changing the promoted clock mid-segment. Persistent health records are checked
against the file fingerprint so repaired/replaced media can be re-evaluated.
A segment transition may still briefly initialize the next media pipeline.

A missing GPS log is not evidence of a broken video. Thinkware GPS is not decoded
by the existing implementation; see the compatibility table before reporting it
as a regression. GPS extraction performance depends on footage and storage;
the few seconds estimated improvement on the test SSD was not a controlled benchmark.

## Import, review and timelapse

Folder import preserves the source. The SD-card import workflow includes a
source-wipe phase after verification; review its confirmation and source selection
before using it. Hashing/verification and cancellation safeguards originate in
the upstream import pipeline. Opening/scanning a folder is separate from importing it.

In the trip sidebar, Ctrl/Cmd-click toggles selection and Shift-click adds the
visible range from the anchor. The selection toolbar offers Merge, Delete
originals and Delete trips with explicit scope/confirmation. Cancel leaves files
unchanged. A merge is blocked if it would discard an archive-only trip's only
timelapse copy; redundant merge outputs are cleaned only within that merge's scope.

Review and Scan provide tags, filters and segment selection. Places stores named
positions and radii for matching during analysis. Deleting original footage can
retain completed timelapses; **Delete trip** has a broader scope, so inspect its
confirmation. Deletions use the existing OS-trash workflow where supported.

Timelapse is optional and needs a user-installed ffmpeg configured in the app.
Choose completed 8×/16×/60× tiers through the source picker. Source/tier speed and
player speed combine; the bar displays the effective rate. Archive-only trips
can play their retained timelapses and GPS without original files.

## Where preferences and bookmarks live

Archive data is stored under `<archive>/.tripviewer/tripviewer.db`, including GPS,
health information, tags and bookmarks. Keep that metadata when copying/backing
up an archive. Machine settings use the Tauri app-data directory; layout/camera
preferences use webview local storage. Clearing application storage can reset
those display preferences but does not remove bookmarks from the archive DB.
Schema 17 archives cannot be opened by an older schema-16-only build.

## Timelapse GPU encoding

Open **Settings → Timelapse**, select your FFmpeg binary and choose **Test**. The
verified encoder is shown by name. Automatic selection prefers **NVIDIA / NVENC**,
then **AMD / AMF**, **Intel / QSV** on Windows, **GPU / VA-API** on Linux,
and finally **CPU / HEVC**. This chooses one verified backend, not all GPUs
simultaneously. The Test button verifies compatibility; the 0.13.0 preview
additionally calibrates short real-source samples when a batch starts. It can
compare compiled GPU-processing paths, filter threads and safe concurrency,
then reuse the local result. See [performance calibration](PERFORMANCE_PLAN.md)
for the 45-second budget, cache and measurement limits.

AMF requires an FFmpeg build with `hevc_amf` and a compatible AMD driver/runtime;
QSV requires `hevc_qsv`, compatible Intel graphics and working D3D11/Quick Sync
support in FFmpeg and the driver. Use a current FFmpeg build for Intel-adapter
selection on mixed-vendor Windows systems. VA-API requires `hevc_vaapi`, a working Linux driver and permission to access a
render device under `/dev/dri`. Availability is checked by real short encoding
and processing tests, again before each batch. Installing FFmpeg alone does not
guarantee GPU support. The NPU is not involved. CPU processing can still contribute
load even when GPU encoding is active. The preview tests native GPU scaling
when the installed FFmpeg and driver support it.
High CPU usage alone does not indicate a CPU-encoding fallback. Compare the
same source/tier/settings and total elapsed time to measure a speed difference.

Start with one short trip, Front and 8x. Live progress names the encoder actually
running. A hardware failure retries once on CPU and keeps the rest of that batch
on CPU. Calibration raises concurrency only after repeatable measured gains
and live-memory checks; low-RAM machines remain sequential. Existing playable outputs are
not rebuilt merely because a new encoder is available; select a rebuild only
when intended. [The focused test](testing/AMD_TIMELAPSE_0110.md) explains acceptance
and diagnosis without rechecking already accepted playback features.

On Ubuntu with Intel UHD graphics, a driver build may omit processing/encoding
features. If the probe fails at `scale_vaapi` with an unsupported VAProfile,
the distro's complete Intel media driver can help:

```bash
sudo apt update
sudo apt install intel-media-va-driver-non-free
```

This is a licensing distinction, not a paid extension. The package requires the
appropriate Ubuntu repositories and replaces its free counterpart. Restart Trip
Viewer and repeat **Test**. This resolved the owner's Intel Comet Lake test;
it is not a requirement or guarantee for every Intel generation/distribution.

See [GPU compatibility and community reports](GPU_COMPATIBILITY.md) for the
owner-tested setups and the GitHub channel for other hardware. Replies are
asynchronous; full real-footage success and synthetic probe success are recorded
separately. No remote test is run on your computer automatically.


## Local timelapse working cache

In **Settings → Timelapse → Local working cache**, choose a writable folder on
your computer’s internal storage if your originals are on a USB drive. Keeping temporary files
on a separate physical drive can reduce competing reads and writes; the benefit
depends on the drives and connection. Changes are saved immediately
and apply to new runs. **Use system default** selects the application's per-user
local cache directory. The preference stays on this computer; it does not change
the archive layout or move finished timelapses.

**Preparing source** remuxes the actual compressed video into one seekable MP4
per channel without re-encoding it. It is not just GPS or metadata extraction.
8×, 16× and 60× reuse that completed file within the same trip/run, including a
hardware-to-CPU retry. Different source files/order or changed input fingerprints
require a new preparation. Each tier still performs its own encoding.

When a channel starts encoding, one background worker prepares remaining
selected channels in sequence, without waiting for each to start encoding. When
space permits, it does not wait for all current outputs to finish. At most one
preparation writes at a time; the existing encoder limits still apply.
Background preparation does not replace the current encoding progress display.
If the next source is not yet ready, its consumer waits for actual completion.
The benefit depends on drive contention; an internal cache avoids putting both
source reads and cache writes on the external archive disk.

Temporary storage is bounded by available space. Before starting each preparation,
the application checks whether the next source fits alongside current work. If
it does not fit, background preparation is deferred without failing the active
channel. After all selected tiers for a channel finish, its source is removed;
the next channel can then prepare using the freed space. With ample room,
background preparation still overlaps encoding. Preparation requires the estimated
source size plus 10% overhead and 4 GiB remaining free. The OS can use free RAM for the file cache and
reclaim it as needed; the application does not allocate another video-sized RAM
buffer. Swap is not treated as guaranteed fast storage. Windows and Linux use
the same cache policy and controls. A user-configured RAM-backed folder works as
a normal seekable filesystem, but the application does not install a RAM-disk
driver or promise that its whole cache remains physically in RAM.

If space drops below the 4-GiB safety reserve, the application first cancels
only speculative preparation, waits for its partial file to be removed and
reclaims unused prefetched sources. It checks free space again before deciding
to stop the run. If even one essential camera source cannot fit, or output
storage remains insufficient, encoding stops and the Timelapse view keeps the
reason visible. Actual output disk-full errors also stop the run. Free space or
change the cache folder, then choose **New & unfinished** to retry interrupted jobs. Completed outputs
remain available; an interrupted output restarts rather than resuming mid-video.

Each prepared source is removed after its channel’s selected jobs have finished;
remaining work files are removed when the active trip completes or is cancelled.
Following a process crash, the next cache use reclaims only marked, unlocked work directories;
active work and unrelated user data are retained. Completed prepared sources are
not kept for separate later runs. Original recordings and existing final outputs
are not repurposed as work files.
