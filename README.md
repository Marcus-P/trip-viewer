<img src="icon/icon-128.png" align="left" width="96" alt="Trip Viewer icon"/>

# Trip Viewer

Synchronized dashcam video, GPS maps and trip review. This is the
[Marcus-P fork](https://github.com/Marcus-P/trip-viewer) of
[chrisl8/trip-viewer](https://github.com/chrisl8/trip-viewer), built on the
original authors’ work. The upstream icon, copyright and license notices are retained.

**The fork maintainer’s hands-on camera testing covers VIOFO A229 Pro 3CH
on Ubuntu 24.04 LTS and Windows 11 x64.** Windows 11 worked on the tested
computer without installing an additional codec or plugin. Existing Wolf Box, Thinkware, Miltona MNCD60 and generic
camera support remains in the code. Other cameras/platforms are not newly
certified by this fork; lack of confirmation does not mean they stopped working.
See the [compatibility evidence](docs/COMPATIBILITY.md).

<br clear="left"/>

## Download and install

Download the latest published stable version from
[Latest Release](https://github.com/Marcus-P/trip-viewer/releases/latest).

### Install and update without a terminal

Choose the asset for your computer (available after the matching release is
published):

| Platform | Installer | Installation |
| --- | --- | --- |
| Windows 11 x64 (recommended); Windows 10 x64 (HEVC caveat below) | `Trip.Viewer_<version>_Windows_x64_setup.exe` | Run the installer, then launch Trip Viewer from Start |
| macOS 11+ Intel / Apple Silicon | `Trip.Viewer_<version>_macOS_universal_experimental.dmg` | Open the disk image and drag Trip Viewer into Applications |
| Ubuntu 24.04 LTS x86_64 | `Trip.Viewer_<version>_Ubuntu-24.04_amd64.deb` | Double-click and choose Install/Update |

Windows 11 playback was confirmed without an additional codec installation on
the tested computer; other systems can have different codec/driver requirements.
On Windows 10, if HEVC support is missing, Microsoft’s **HEVC Video Extensions**
may need to be purchased from the Store at the displayed price (reported as
€0.99 during earlier testing). **The owner confirmed Front/8x timelapse encoding
and output playback on Windows 10 after installing the required HEVC codec.**
This result covers the tested computer, not all Windows 10 configurations.

Windows installers are not publisher-signed. Mac packages are ad-hoc signed,
not Apple-notarized, and **experimental until real-device testing**. Native
build/package/start checks do not certify camera playback or GPS. See the
[installation guide](docs/INSTALLATION.md) for first-launch prompts, Windows
WebView2/HEVC requirements, updates and the exact validation limits.

Published Ubuntu 24.04 LTS x86_64 releases include a `.deb`
installer. Open [Latest Release](https://github.com/Marcus-P/trip-viewer/releases/latest),
expand **Assets**, download `Trip.Viewer_<version>_Ubuntu-24.04_amd64.deb`, close
Trip Viewer and double-click the package. Choose **Install** (or **Update**) in
Ubuntu's App Center/Software Install, then launch **Trip Viewer** from Applications.
No GitHub account or command line is needed for a public release download.

The app checks published stable releases and shows an update hint in the navigation
bar. **Settings → Application updates** also has **Check for updates** and a download
button. Download the new package, close the app and double-click it to upgrade.
The download matches the compiled platform; installation/update is confirmed by the user.
Only releases built from merged `main` are offered, not every source commit or PR.

If your release has no `.deb` asset, use the AppImage option below.
Existing AppImage users should follow the
[migration instructions](docs/INSTALLATION.md#switching-from-an-appimage)
to avoid an older user shortcut masking the installed package.

### AppImage and command-line installation

Ubuntu 24.04 LTS x86_64 command-line installation of the latest release
(requires the [GitHub CLI](https://cli.github.com/), `gh`). Close the running app
first. The command resolves one release tag and downloads its bundle, including
the original license and dependency notices:

```bash
TRIPVIEWER_TAG="$(gh api repos/Marcus-P/trip-viewer/releases/latest --jq .tag_name)" &&
TRIPVIEWER_VERSION="${TRIPVIEWER_TAG#v}" &&
mkdir -p "$HOME/Downloads/TripViewer-$TRIPVIEWER_VERSION" &&
cd "$HOME/Downloads/TripViewer-$TRIPVIEWER_VERSION" &&
gh release download "$TRIPVIEWER_TAG" --repo Marcus-P/trip-viewer \
  --pattern "Trip.Viewer_${TRIPVIEWER_VERSION}_Ubuntu-24.04_bundle.tar.gz" \
  --pattern SHA256SUMS.txt --clobber &&
sha256sum --ignore-missing -c SHA256SUMS.txt &&
tar -xzf "Trip.Viewer_${TRIPVIEWER_VERSION}_Ubuntu-24.04_bundle.tar.gz" &&
bash install-trip-viewer-ubuntu.sh \
  "./Trip.Viewer_${TRIPVIEWER_VERSION}_Ubuntu-24.04_amd64.AppImage"
```

The helper installs the AppImage under `~/.local/opt/trip-viewer/`, retaining
the existing icon and `com.tripviewer.app` desktop identifier. Start it from
the application overview, then add it to GNOME Favorites if desired.
For direct execution, `chmod +x` the downloaded AppImage and run it.
Source builds do not automatically replace an already installed app.
Without `gh`, download the Ubuntu bundle and `SHA256SUMS.txt` from Latest Release,
verify the bundle checksum, extract it, then run the included installer.

Archive databases use schema 17. Older builds that only support schema 16
cannot open an upgraded archive. Use a compatible stable release rather than
downgrading that archive.

## What is available

Trip Viewer includes synchronized multi-camera playback, VIOFO embedded GPS,
a speed graph, map follow, resizable views, per-camera error recovery,
progressive/resumable GPS preparation, imports, scans/tags, review, places and
optional ffmpeg timelapses. Some features originate upstream; this is not a
claim that every workflow has been manually retested by the fork maintainer.

The import summary reports recordings saved under a new name after a filename
collision. In Manage, the top checkbox selects all visible rows and the app
asks for confirmation before applying tags or deleting footage.

Playback tools include route-click seeking, collapsible fullscreen timeline,
paused zoom/pan, persistent bookmarks, saved camera-visibility checkboxes and
bounded GPS reads. See [release notes](RELEASE_NOTES.md) and the
[user guide](docs/USER_GUIDE.md) for controls and storage behaviour.

## Run and build on Linux

Ubuntu media playback uses WebKitGTK/GStreamer and depends on available codecs:

```bash
sudo apt update
sudo apt install -y gstreamer1.0-libav gstreamer1.0-plugins-good \
  gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly
```

See [Linux development setup](LINUX_DEV_SETUP.md) for build dependencies, FUSE,
other distributions, and troubleshooting. Optional timelapse encoding needs a
separately installed ffmpeg binary configured in the app.

```bash
npm ci
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
NO_STRIP=true npm run tauri -- build --bundles appimage
```

Use Node.js 22.12+ LTS or a newer supported LTS and stable Rust. The build output is
`src-tauri/target/release/bundle/appimage/Trip Viewer_<version>_amd64.AppImage`.
For release/version/protection rules, see [RELEASING.md](RELEASING.md).

The Issues view can repair recognized interrupted Wolf Box clips. The option to
move an unfinished clip to Trash after a verified SD import is off by default.

## Contributing and upstream collaboration

Contributions to this fork are welcome. It develops and tests extensions to the
original project while keeping upstream changes integrated. Prefer focused
changes with clear module boundaries, archive-compatibility implications and
relevant evidence; camera-specific adapters should preserve shared behavior.
See [architecture](DESIGN.md), [current work and ideas](docs/PROJECT_STATE.md)
and the [working rules](AGENTS.md) before preparing a change.

Suitable improvements may be offered upstream independently. Upstream maintainers
choose what to adopt; contributing or trying this fork does not imply a commitment
to maintain its features. The existing MIT license, contributor authorship and
third-party notices remain in force.

## Documentation

The [documentation index](docs/README.md) links user, compatibility, architecture,
release and maintenance guides. Historical upstream design notes remain available
and are explicitly separated from the current implementation.

## License, origins and attribution

Trip Viewer remains [MIT licensed](LICENSE), with the original copyright and
permission notice intact. The original project is
[chrisl8/trip-viewer](https://github.com/chrisl8/trip-viewer); its authors and
contributors retain credit. Contributor [gubiq](https://github.com/gubiq)
supplied the Linux libva/DMABuf fixes incorporated via fork PR #2.

The existing Trip Viewer icon is retained from upstream; no separate icon
license file is present. Third-party licenses, including React Leaflet’s
Hippocratic-2.1 terms, remain applicable: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
and release license inventories. No VIOFO logo, firmware or proprietary app code
is included. VIOFO/A229 Pro are descriptive compatibility names, with no affiliation
or endorsement implied.

VIOFO-specific and related changes in this fork were developed with assistance
from [Codex](https://openai.com/codex/), OpenAI's coding agent. @Marcus-P supplied
the requirements, sample footage, hands-on testing and final acceptance.
Upstream and third-party authorship, copyright and license notices remain intact.

GPU encoding reports distinguish [owner-tested setups and unconfirmed hardware](docs/GPU_COMPATIBILITY.md).
Other compatible GPUs are welcome for community testing through the linked GitHub issue form.

## Contributors

Trip Viewer is better because of the people who have given their time and code to it. Thank you!

- **[@Marcus-P](https://github.com/Marcus-P)** — VIOFO camera support, clicking the route to jump there, zooming in on paused video, more reliable playback, safer saved GPS routes, clearer event clips, and checking that an NVIDIA card can really encode before using it
- **[@Gbilato](https://github.com/Gbilato)** — exporting a clip as one video with all its cameras, and 70mai T800 support, including GPS
- **[@gubiq](https://github.com/gubiq)** — smoother video in the Linux AppImage, by using the computer's own video drivers
- **[@alinnastac](https://github.com/alinnastac)** — the first version of VIOFO support, and testing it with an A129 Duo

GitHub has [the full list of code contributions](https://github.com/chrisl8/trip-viewer/graphs/contributors). If you'd like to join in, see [Contributing and upstream collaboration](#contributing-and-upstream-collaboration).

### Samples, testing and ideas

Camera support depends on people sharing their clips, testing and explaining what went wrong:

- **[@handras1](https://github.com/handras1)** — clips, GPS logs and repeated testing for the 70mai A410, plus ideas like full screen for all cameras and clicking the map
- **[@kredden](https://github.com/kredden)** — asked for two-camera and Thinkware F200 Pro support, explained how that camera stores files, and tested the early Windows and Mac versions
- **[@Adam368aol](https://github.com/Adam368aol)** — clips and testing for the Thinkware U3000 Pro and its GPS
- **[@Volkor3-16](https://github.com/Volkor3-16)** — the first 70mai T800 sample and file details
- **[@megrog2](https://github.com/megrog2)** — file details for the Wolfcam X5
- **[@snipeTR](https://github.com/snipeTR)** — research into the 70mai A810's files and GPS log
- **[@alex-noname](https://github.com/alex-noname)** — file details and early testing for the VIOFO A229 Pro
- **[@supett](https://github.com/supett)**, **[@KillerOfPie](https://github.com/KillerOfPie)** and **[@yotiko](https://github.com/yotiko)** — details, and some samples, for cameras we hope to support: the GM Surround Vision Recorder, Rexing R4 and Garmin Tandem
