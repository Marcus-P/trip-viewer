# Timelapse0.14.2 acceptance

[Permanent test downloads](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.2-bef08f0)
are published for Ubuntu x86_64, Windows x64 and experimental macOS universal.
Version is0.14.2-rc.50512699081. The installers use the standard app identity and
machine settings; this is a local test upgrade, not a separate stable promotion.
Stable Latest remains0.14.1. No upstream PR or protected merge was made.

## Checked source and evidence

- Compiled application source: `bef08f061fba92833563db75790708b26043d148`.
- [Desktop CI50512699081](https://github.com/Marcus-P/trip-viewer/actions/runs/50512699081)
  passes Linux checks, Windows/macOS native tests/builds and the combined gate.
- [Collector50514005030](https://github.com/Marcus-P/trip-viewer/actions/runs/50514005030)
  reuses those installers, without another compilation. All three complete
  anonymous public downloads match SHA-256. Ubuntu native-window startup and
  system FFmpeg version/encoder listing/synthetic CPU encode pass from the
  downloaded package's actual environment, with isolated settings.
- Local152 frontend tests and TypeScript/Vite,8 real WebKit DOM checks,
  164 targeted native timelapse tests and a separate real synthetic3CH/all-tier
  encode pass. The latter uses CPU; this machine has no NVIDIA GPU.
- Source follow-up06efe05 changes only formatting of new recovery helpers/tests;
  canonical rustfmt outputs of before/after are identical. Follow-up81a42fd
  fixes a history anchor. Neither justifies repeating native builds or accepted
  media tests. The download stays pinned tobef08f0.

Builds/software checks do not certify physical GPU behavior. The owner's
Ubuntu26.04 hybrid AMD/NVIDIA failure cause remains unproven; fresh per-job GPU
attempts and conservative serialized backoff do not guarantee hardware success.
The separate EGL playback freeze is not claimed fixed. macOS remains experimental.

## Ubuntu install and start

Close other Trip Viewer instances. This uses the native Debian installer, not
the earlier extracted AppImage. Dependencies are resolved by apt. X11 is selected
for this test invocation; this is not a new global rendering policy.

```bash
bash <<'BASH'
set -euo pipefail
cd -- "$HOME"
tripDir="$HOME/Downloads/TripViewer-0.14.2-bef08f0"
tripDeb="Trip.Viewer_0.14.2-rc.50512699081_test-bef08f0_Ubuntu-24.04_amd64.deb"
tripUrl="https://github.com/Marcus-P/trip-viewer/releases/download/test-0.14.2-bef08f0"
mkdir -p -- "$tripDir"
cd -- "$tripDir"
curl -fL --retry 2 "$tripUrl/SHA256SUMS.txt" -o SHA256SUMS.txt
curl -fL --retry 2 "$tripUrl/$tripDeb" -o "$tripDeb"
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo apt update
sudo apt install -y "./$tripDeb"
GDK_BACKEND=x11 /usr/bin/tripviewer 2>&1 | tee -a "$tripDir/TripViewer-0.14.2.log"
BASH
```

Later starts do not need another download or installation:

```bash
GDK_BACKEND=x11 /usr/bin/tripviewer
```

## Owner feedback on Ubuntu26.04.1

The owner confirms that existing Front/8x and Interior/8x outputs were recognized,
not encoded again and playable. This establishes that focused resume/reuse test.
The current Rear/8x screenshot reports NVIDIA/NVENC encoding with CPU decoding
and CPU scaling (2filter threads). Do not describe that screenshot as proof of
libx265 CPU encoding. It can still represent a CPU-bound pipeline; the selection
cause is unproven until the matching probe/calibration/fallback log is available.
The earlier separate CPU-fallback observation is not retracted by this screenshot.
The relevant machine has an AMD CPU/integrated GPU, an additional NVIDIA GPU
and16GiB RAM. Hostnames and screenshot identifiers are not part of this record.

## Confirmed processing-fallback log and bounded diagnosis

The owner supplied the current log. The safe baseline selects NVENC/CUDA GPU
processing. The real-input preflight of a full-range H.264 source (`yuvj420p`)
fails filter-format negotiation with `Impossible to convert between the formats`
and exit218. The app then retains NVENC but uses software decode/scale. The
synthetic probe uses HEVC, so its success does not certify this real H.264 route.
Memory exhaustion, a defective GPU and the second adapter are not established
by that message. The precise decoder/filter failure remains to be isolated.

[CUDA diagnostic helper](../../scripts/diagnose-cuda-processing.py) runs bounded,
sequential tests: CUDA decode alone, the current CUDA filter path with and
without input trimming, and if needed software decode with CUDA upload/scale.
Each has a4-output-frame ceiling and25-second timeout, uses only a null output,
and makes no recording/DB changes or uploads. Source names are redacted from
its report. Run after the current conversion finishes and close Trip Viewer to
avoid competing GPU contexts; this is diagnosis, not a throughput benchmark.
The helper's command bounds/log parsing are tested locally. A synthetic full-range
input smoke test runs here with expected CUDA-unavailable failures; no NVIDIA
hardware result is claimed. No speculative application pipeline change or new
installer was made for this helper. Existing accepted media do not need encoding
again.

## Focused acceptance

1. Keep the existing archive DB. Choose a small trip and **New & unfinished**.
   Use its row action. A completed Front/8x must remain done and must not encode
   again while the unfinished channel continues. Retry failed and Rebuild all
   must retain their explicitly selected scopes.
2. The top file-review notice leads to Maintenance filenames/reasons. Valid
   completion records belong with their videos; they are not orphan files.
   Unregistered or unknown files stay visible for review. Only confirmed orphan
   videos are eligible for the existing trash cleanup; no permanent deletion.
3. If CPU fallback reappears, retain the first `GPU job failed` or `hardware
   processing failed` message and its FFmpeg reason from the local log. Do not
   upload recordings or a full path/GPS log; the small relevant error is enough.

Automated fixtures already test loss of job rows, backfill, interrupted DB
completion, exact curve recovery and preservation of old media. No destructive
DB-deletion test is required on the owner's working archive. RC3 also recovers
legacy16x/60x without JSONs: use an existing DB curve first, otherwise derive
current timing from the unchanged originals/GPS and validate output duration.
The JSON marks the latter `reconstructed_from_originals`. Matching duration does
not prove historical event positions if the old analysis differed; retain this
qualification rather than calling reconstruction exact historical recovery.
Missing sources or mismatched durations preserve the MP4 and leave it listed
for review without blocking unrelated jobs. The synthetic all-channel fixture
checks all six16x/60x files unchanged, JSON backfill, idempotence and job-row loss.
Open an existing DB once in0.14.2 to create exact completion records before any
intentional DB removal.

See the [future upstream slices](../handoff/TIMELAPSE_0142.md), including the
explicit row-action semantic difference. Storage reorganization and nested
archive federation remain outside this candidate.
