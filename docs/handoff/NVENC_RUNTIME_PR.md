# Verify usable NVENC before selecting the timelapse encoder

Source `contrib/nvenc-runtime-check` at `7455150e953fa6c924b992405d9e748eec23f3fa`.
Base `chrisl8/trip-viewer:main`, currently01e20d6a. Exactly3files/+216/-24:
`src-tauri/src/timelapse/ffmpeg.rs`, `commands.rs`, `types.rs`.
No Linux, camera, playback, cache or settings-menu changes. PR23 need not merge
first. The known GitHub integration cannot create upstream PRs; the web form
avoids another failed API attempt. No installer is needed to review this
backend-only change. The focused CI and upstream-freshness gates now pass; the PR is ready for submission.

**State:** owner submitted [upstream PR24](https://github.com/chrisl8/trip-viewer/pull/24); target, source SHA, complete body and three-file diff verified 2026-12-15. Do not submit a duplicate. The historical prefilled form and body below are retained for reference.

[Open the fully prefilled pull request form](https://github.com/chrisl8/trip-viewer/compare/main...Marcus-P:contrib/nvenc-runtime-check?expand=1&quick_pull=1&title=Verify+usable+NVENC+before+selecting+the+timelapse+encoder&body=FFmpeg+can+list+%60hevc_nvenc%60+without+a+usable+NVIDIA+device+or+driver%2C+causing+the+existing+encoder+selection+to+choose+a+pipeline+that+cannot+run.+Verify+a+short+synthetic+HEVC+encode+and+the+CUDA+decode%2Fscale+path+before+selecting+NVENC%2C+retain+the+CPU+fallback%2C+and+revalidate+machine+capabilities+before+a+batch.+The+runtime+probes+run+outside+the+async+command+thread+and+have+finite+encode%2Fdecode+deadlines.%0A%0AThis+extracts+the+existing+capability+check+from+my+fork+with+Codex%27s+assistance.+%2A%2A3+files%2C+%2B216%2F-24%2A%2A%2C+based+directly+on+current+upstream+main+at+%6001e20d6a%60.+It+is+independent+of+Linux+PR+%2323+and+the+%60viofo-support%60+branch.+Existing+capability+fields+and+shared+archive+schema+remain+unchanged.%0A%0AValidation%3A%0A-+%5BFocused+timelapse+tests+and+real+synthetic+CPU+encode%2Fdecode%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Factions%2Fruns%2F49423299462%29%3A+passed+on+the+exact+source+SHA.+The+focused+run+covers99+timelapse+tests%2F2+ignored+plus+the+separately+executed+real-FFmpeg+test.%0A-+%5BStrict+upstream+freshness%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Factions%2Fruns%2F49423069156%29+passes+for+%60origin%2Fcontrib%2Fnvenc-runtime-check%60+at+%607455150%60.%0A-+Existing+focused+evidence%3A99+timelapse+tests+pass%2F2+opt-in+ignored%2C+plus+the+opt-in+two-clip+CPU+8x+encode%2Fdecode.+No+physical+NVIDIA+hardware+acceptance+is+claimed.%0A%0ANo+existing+archive+or+recording+is+needed+by+these+synthetic+checks.+%5BOther+separated+follow-ups%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Fblob%2F8bea0059da1d7b77c8925845fa0eb27c6fe000bc%2Fdocs%2FUPSTREAM_REVIEW_MENU.md%29+remain+optional+reading+and+separate+contributions.%0A)

**Title:** Verify usable NVENC before selecting the timelapse encoder

```markdown
FFmpeg can list `hevc_nvenc` without a usable NVIDIA device or driver, causing the existing encoder selection to choose a pipeline that cannot run. Verify a short synthetic HEVC encode and the CUDA decode/scale path before selecting NVENC, retain the CPU fallback, and revalidate machine capabilities before a batch. The runtime probes run outside the async command thread and have finite encode/decode deadlines.

This extracts the existing capability check from my fork with Codex's assistance. **3 files, +216/-24**, based directly on current upstream main at `01e20d6a`. It is independent of Linux PR #23 and the `viofo-support` branch. Existing capability fields and shared archive schema remain unchanged.

Validation:
- [Focused timelapse tests and real synthetic CPU encode/decode](https://github.com/Marcus-P/trip-viewer/actions/runs/49423299462): passed on the exact source SHA. The focused run covers99 timelapse tests/2 ignored plus the separately executed real-FFmpeg test.
- [Strict upstream freshness](https://github.com/Marcus-P/trip-viewer/actions/runs/49423069156) passes for `origin/contrib/nvenc-runtime-check` at `7455150`.
- Existing focused evidence:99 timelapse tests pass/2 opt-in ignored, plus the opt-in two-clip CPU 8x encode/decode. No physical NVIDIA hardware acceptance is claimed.

No existing archive or recording is needed by these synthetic checks. [Other separated follow-ups](https://github.com/Marcus-P/trip-viewer/blob/8bea0059da1d7b77c8925845fa0eb27c6fe000bc/docs/UPSTREAM_REVIEW_MENU.md) remain optional reading and separate contributions.
```

## Optional local source test

This is not an installer and does not update the owner's existing app. The PR
can be submitted using the passing CI evidence above; no long conversion of
personal recordings is needed. The test makes two tiny synthetic HEVC clips in
a temporary directory, renders an 8x result, decodes it and probes NVENC. It reads
no archive, modifies no original media and uploads nothing. A printed
`usable_nvenc=false` is expected without a usable NVIDIA pipeline and is not a
failed CPU fallback test.

Prerequisites: Git, stable Rust/Cargo and the native build prerequisites from
[the pinned upstream development guide](https://github.com/chrisl8/trip-viewer/blob/01e20d6a7ba13b7b185083ca06c16f38d6f7542f/README.md#development).
Ubuntu needs build-essential, pkg-config, libssl-dev, libwebkit2gtk-4.1-dev,
libayatana-appindicator3-dev, librsvg2-dev and libxdo-dev. FFmpeg must be installed
and available in PATH with libx265. Source compilation requires the Rust/native
toolchain; skip this optional route if that setup is not already available.
Windows additionally requires the upstream MSVC/SDK prerequisites; its test
syntax is shown below. CI validation here was Ubuntu 24.04, not Windows/NVIDIA
hardware acceptance.

Ubuntu: run from any existing directory. The dedicated source directory is
created only if absent; an existing path stops the commands without overwriting
it. For a later Ubuntu run without cloning again, use the separate rerun block
below.

```bash
bash <<'BASH'
set -euo pipefail
cd "$HOME"
command -v cargo >/dev/null
command -v ffmpeg >/dev/null
tripNvencSource="$HOME/Downloads/TripViewer-NVENC-7455150"
if [[ -e "$tripNvencSource" ]]; then
    echo "Source directory already exists; no files were overwritten."
    exit 1
fi
git clone --single-branch --branch contrib/nvenc-runtime-check \
    https://github.com/Marcus-P/trip-viewer.git "$tripNvencSource"
cd "$tripNvencSource"
git checkout --detach 7455150e953fa6c924b992405d9e748eec23f3fa
TRIPVIEWER_TEST_FFMPEG="$(command -v ffmpeg)" \
    cargo test --locked --manifest-path src-tauri/Cargo.toml --lib \
    real_ffmpeg_renders_two_hevc_segments_at_8x -- --ignored --nocapture
BASH
```

Later Ubuntu run, after the initial clone:

```bash
cd "$HOME/Downloads/TripViewer-NVENC-7455150" && \
TRIPVIEWER_TEST_FFMPEG="$(command -v ffmpeg)" \
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib real_ffmpeg_renders_two_hevc_segments_at_8x -- --ignored --nocapture
```

Windows PowerShell, with Git/Rust/MSVC prerequisites and FFmpeg already installed:

```powershell
$ErrorActionPreference = 'Stop'
$tripNvencSource = Join-Path $HOME 'Downloads\TripViewer-NVENC-7455150'
if (Test-Path -LiteralPath $tripNvencSource) {
    throw 'Source directory already exists; no files were overwritten.'
}
$env:TRIPVIEWER_TEST_FFMPEG = (Get-Command ffmpeg -ErrorAction Stop).Source
git clone --single-branch --branch contrib/nvenc-runtime-check https://github.com/Marcus-P/trip-viewer.git $tripNvencSource
if ($LASTEXITCODE -ne 0) { throw 'Clone failed.' }
Set-Location -LiteralPath $tripNvencSource
git checkout --detach 7455150e953fa6c924b992405d9e748eec23f3fa
if ($LASTEXITCODE -ne 0) { throw 'Source checkout failed.' }
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib real_ffmpeg_renders_two_hevc_segments_at_8x -- --ignored --nocapture
if ($LASTEXITCODE -ne 0) { throw 'Synthetic FFmpeg test failed.' }
```

No local GPU result has been supplied yet. Keep platform/device results separate
from the already passing synthetic CPU and fake-FFmpeg error/timeout checks.
