# VIOFO playback and GPS checks

This guide tests the VIOFO contribution in PR #21, including its playback and
GPS reliability changes. It does not test the complete Marcus-P fork or its
additional settings, overlay, bookmark and encoder features.

The main archive database remains at schema **13**. Extra analysis and restart
checkpoints are stored beside it in `.tripviewer/analysis-cache-v1.sqlite`.
This file is persistent and reusable on another computer with the archive;
it is not an OS temporary cache. An older application can ignore it. No
migration beyond 13 or modification of original videos is required.

## Source and isolation

Install Git, Node.js 22 LTS and stable Rust. The native prerequisites below
must be installed before building. In a terminal:

```sh
git clone --single-branch --branch contrib/viofo-camera-only https://github.com/Marcus-P/trip-viewer.git trip-viewer-pr21
cd trip-viewer-pr21
git rev-parse HEAD
npm ci
npm run tauri -- build --no-bundle --config src-tauri/tauri.pr21-test.conf.json
```

Keep the printed commit hash with the result: the PR branch may change later.
The override uses the separate application ID `com.tripviewer.pr21check`,
separate application settings, a test window title and disabled updater
endpoints. It does not install over an existing Trip Viewer. Building without
an installer avoids release signing requirements.

Use a **separate test archive** containing copies of a few complete camera sets.
Keep ordinary and protected `RO` subdirectories in their original relative
layout. Do not copy a production `.tripviewer` directory into the test archive:
a full-fork schema newer than 13 is deliberately not opened by this build.
Do not select a production archive just to check playback.

### Ubuntu 24.04 x86_64

Install the native build and playback dependencies:

```sh
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev patchelf gstreamer1.0-libav gstreamer1.0-gl gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly
```

Run the build command above, then launch:

```sh
./src-tauri/target/release/tripviewer
```

The GL plugin is required by WebKit's accelerated rendering path. The AppImage
build includes the GStreamer framework and plugins from its build host. Hardware
VA-API decoding still needs a matching driver on the computer running it.
The existing host-libva compatibility handling is retained. Dependency presence
is not a claim that every GPU, codec or driver has been physically validated.

For a local AppImage rather than a native executable:

```sh
npm run tauri -- build --bundles appimage --config src-tauri/tauri.pr21-test.conf.json
```

The output is under `src-tauri/target/release/bundle/appimage/`. The separate
manually published Ubuntu acceptance packages also provide `start-test.sh` and
an explicit build manifest. They are prereleases without stable updater
metadata; their packaged application ID is `com.tripviewer.pr21test`. Follow
the README included with the selected package, rather than installing the full
fork's Latest Release as a substitute for this contribution.

### Windows 10/11 x64

Install Visual Studio 2022 Build Tools with **Desktop development with C++**,
the MSVC x64/x86 tools and a Windows SDK. Install Microsoft Edge WebView2 Runtime
if it is not already available. Install stable Rust with the MSVC host toolchain,
Node.js 22 LTS and Git, then reopen PowerShell so their PATH changes are loaded.
Run the common clone/build commands above in PowerShell, then:

```powershell
.\src-tauri\target\release\tripviewer.exe
```

WebView2 must be able to decode the recording's codec. HEVC availability depends
on the Windows setup; a successful build alone does not establish HEVC playback.
Do not install extra codecs unless the recording/setup actually needs them.

## Small optional real-recording check

A couple of complete camera sets are useful; a large archive is not required.
Use **Original** at **x1** for the audio test. Check:

1. Play, pause and seek. Camera positions should agree after each action.
2. Double-click the enlarged camera to enter viewer fullscreen. Pause/play
   there, exit by double-click or Escape, and check alignment again. All media
   elements should remain mounted and the shared transport should control them.
3. Select a trip and leave video paused while GPS prepares. The map and speed
   data should appear progressively; completed extraction with no usable points
   and actual failures must not remain labelled as endless loading.
4. If protected recordings are available, check `RO` event highlighting. Parking
   recordings are optional; do not create them solely for this check.

A short result can contain the commit/package, OS, camera model, codec if known,
and which steps worked or failed. No raw videos, GPS coordinates or route data
need to be shared. Local logs may contain private paths; do not post them without
checking their contents. Reports for one camera/setup do not validate others.

The owner confirmed GPS tracks, merged-trip tracks and the moving marker in the
isolated Ubuntu GPS candidate. That earlier test still had playback stutter and
fullscreen/synchronization failures; it is not playback acceptance of subsequent
revisions. The A129 result must be reported separately by its tester.

## Existing timelapse generation

Timelapse uses a separately installed FFmpeg. Configure its executable in this
isolated instance and press Test (typically `/usr/bin/ffmpeg` on Ubuntu).
The test now exercises NVENC encode/decode/scaling rather than trusting its
presence in `ffmpeg -encoders`. The same check runs before a batch so an old
incorrectly cached NVENC flag cannot make all camera jobs fail. Unsupported
NVENC falls back to the existing CPU/libx265 path, without an archive migration.
The full fork's additional AMD/Intel/VA-API encoders and calibration remain
separate; CPU generation can therefore be slower than the full fork.

A synthetic integration check creates two small HEVC clips, generates an 8x
output through the actual encoder and decodes the finished output. It uses no
owner media or archive. To run it explicitly on Ubuntu with FFmpeg installed:

```sh
TRIPVIEWER_TEST_FFMPEG=/usr/bin/ffmpeg cargo test --manifest-path src-tauri/Cargo.toml --lib real_ffmpeg_renders_two_hevc_segments_at_8x -- --ignored
```

This proves that synthetic CPU case, not real-camera batch success or NVIDIA
hardware support. A physical camera test remains separate evidence.

## Automated checks

```sh
npm test
npx tsc --noEmit
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --lib --tests --locked -- -D warnings
```

These checks cover code-level behavior and archive compatibility. They do not
replace real WebKit/WebView2 playback or camera/GPU tests. Codex assists with
preparation; hands-on tests and contributor findings retain their attribution.

## Existing upstream workflows retained by the compatibility candidate

This candidate retains durable partial-trip GPS checkpoints. The experimental
variant without restart resume is not used. The shared archive schema remains13.

| Workflow | Scope and evidence |
| --- | --- |
| Import verification, staging, cancellation and source wipe | Core staging/hash/wipe/cleanup sources are unchanged from upstream. The distribution adapter preserves VIOFO RO context; existing camera destinations remain covered. |
| Scan, tags and review | Existing scan/places views and native tag/places data operations are retained. Archive navigation has stale-response and fresh-after-import checks. |
| Save as place and Original-mode GPS | Reuse the existing half-open segment helper so the next segment's first GPS fix cannot become this segment's position. The final trip endpoint remains included. |
| Existing camera routes | Sparse valid Wolf Box, 70mai, Miltona, Thinkware and Generic routes do not inherit the VIOFO two-second cadence policy. Invalid-fix and coordinate safeguards remain. This is a synthetic display-policy regression check, not new camera certification. |
| Timelapse and archive-only playback | Existing encoder, cancellation, trip merging and timelapse rows remain. With no accessible originals, the current shared GPS row takes precedence over an obsolete analysis sidecar; a sidecar-only track remains a fallback. |
| Playback failure/recovery | Reuse the full fork's runtime/content distinction: missing codecs, aborted loads and transport faults are not persisted as recording damage or used to exclude GPS. Actual content-decode failure recovery remains. Old runtime-only rows are ignored, not deleted. |
| Existing Miltona diagnostic | Register the already implemented GPS debug command, reusing the full fork's prior one-line fix. This is an inherited upstream wiring issue, not a newly introduced camera decoder. |
| Places, merges and data compatibility | Existing native place/trip operations and migration files remain unchanged. No schema upgrade or original-media rewrite is introduced. |

Local source checks:394Rust tests passed,2opt-in tests ignored;81frontend tests,
TypeScript and zero-warning Clippy passed. The archive-sidecar and sparse-route
regression fixtures reproduced their failures before correction. These checks
are not a claim of complete hardware, package or every-UI-workflow acceptance.
The local isolated AppImage for runtime658b3a7 built successfully and passed
synthetic H.264/HEVC decoding using its bundled plugins. This is package evidence,
not a new real-camera or operating-system certification. Do not repeat old encoding tests
merely because this source/documentation review was performed.
