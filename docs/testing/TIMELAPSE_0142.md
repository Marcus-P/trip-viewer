# Timelapse0.14.2 acceptance

[Permanent test downloads](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.2-recovery-761175d)
are published for Ubuntu x86_64, Windows x64 and experimental macOS universal.
Version is0.14.2-rc.50617641927. The installers use the standard app identity and
machine settings; this is a local test upgrade, not a separate stable promotion.
Stable Latest remains0.14.1. No upstream PR or protected merge was made.

## Checked source and evidence

- Compiled application source: `761175d78dc8f448e519ed39ae205225477b4fcd`.
- [Desktop CI50617641927](https://github.com/Marcus-P/trip-viewer/actions/runs/50617641927)
  passes Linux checks, Windows/macOS native tests/builds and the combined gate.
- [Freshness50617644538](https://github.com/Marcus-P/trip-viewer/actions/runs/50617644538)
  passes against upstream main01e20d6a; the final local refresh agrees.
- [Collector50618741971](https://github.com/Marcus-P/trip-viewer/actions/runs/50618741971)
  reuses those installers, without another compilation. All three complete
  anonymous public downloads match SHA-256. Ubuntu native-window startup and
  system FFmpeg version/encoder listing/synthetic CPU encode pass from the
  downloaded package's actual environment, with isolated settings.
- Local170 targeted native timelapse tests pass (three existing ignored),
  including six legacy16x/60x outputs with MP4 bytes unchanged, JSON backfill,
  idempotence, job-row loss and preservation of mismatched media while other
  jobs continue. Interface/TypeScript checks pass. The final optional JSON
  provenance compatibility assertion is covered by the final native CI tests.
- Earlier RC1 sourcebef08f0 passed152 frontend tests,8 real WebKit DOM checks,
  164 targeted native timelapse tests and a separate real synthetic3CH/all-tier
  CPU encode. These remain evidence for unchanged UI/CPU-render behavior;
  RC1 downloads remain available. No NVIDIA GPU is present on the local runner.

Builds/software checks do not certify physical GPU behavior. The owner-verified
bounded software-decode/CUDA-upload/scaling/NVENC route motivates the targeted
correction below; full-length new-route acceptance is still pending. The separate
EGL playback freeze is not claimed fixed. macOS remains experimental.

## Ubuntu install and start

Close other Trip Viewer instances. This uses the native Debian installer, not
the earlier extracted AppImage. Dependencies are resolved by apt. X11 is selected
for this test invocation; this is not a new global rendering policy.

```bash
bash <<'BASH'
set -euo pipefail
cd -- "$HOME"
tripDir="$HOME/Downloads/TripViewer-0.14.2-761175d"
tripDeb="Trip.Viewer_0.14.2-rc.50617641927_test-761175d_Ubuntu-24.04_amd64.deb"
tripUrl="https://github.com/Marcus-P/trip-viewer/releases/download/test-0.14.2-recovery-761175d"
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

1. Keep the existing archive DB and completed MP4s, including restored legacy
   media. Open Timelapse and verify matching old16x/60x files acquire JSON records
   and completed rows without encoding. Choose a genuinely unfinished small trip
   and **New & unfinished** only when a GPU rendering test is needed.
   Use its row action. A completed Front/8x must remain done and must not encode
   again while the unfinished channel continues. Retry failed and Rebuild all
   must retain their explicitly selected scopes.
2. Run **Settings → Timelapse → Test** once after this probe revision. An affected
   source can show NVENC encoding, CPU decoding and GPU/CUDA scaling; CPU decoding
   alone is not CPU-only encoding. Full CUDA decoding remains eligible for other
   sources. Keep the first processing-failure reason if fallback occurs.
3. The top file-review notice leads to Maintenance filenames/reasons. Valid
   completion records belong with their videos; they are not orphan files.
   Unregistered or unknown files stay visible for review. Only confirmed orphan
   videos are eligible for the existing trash cleanup; no permanent deletion.
4. If CPU fallback reappears, retain the first `GPU job failed` or `hardware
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

## Follow-up: partial recovery in the owner's RC3 log

The package upgrade and archive scan succeed. The log reports three restored
outputs without encoding, but does not name them; three60x files remain protected
for review. Repeated GPS parsing is analysis, not video re-encoding. GPU encoding
acceptance is not established by the starting encoder line alone.

[Timing diagnostic](../../scripts/diagnose-timelapse-timing.py) reports only MP4
header duration/frame metadata and optional completion-curve summaries for one
trip's nine rendered outputs. It does not open originals or the database, encode,
change media or upload anything. Compare these numbers before weakening duration
validation or claiming a specific cause for the60x rejection.

Timing helper v2 corrects its initial snake_case assumption to the application's
actual camelCase CurveSegment JSON fields. Initial `invalid timing curve` reports
from that helper are not evidence of corrupted receipts. Media duration/frame
counts in those initial reports remain useful. Obtain v2 timing summaries before
changing recovery rules. The regression test includes an actual-shaped receipt
and verifies that both receipt and video bytes stay unchanged.

## RC4 visual recovery candidate

The pending candidate has a dedicated **Verify existing videos** action in the
trip's Run column when files need review. Use this action for recovery acceptance;
it never probes encoders, builds an encode queue or prepares concatenated sources.
It is independent of the selected encoding scope/tiers/channels. New & unfinished
also retains recovery before any genuine encoding work. A configured FFmpeg path
is sufficient for verification; GPU/encoder capability probes are not required. It decodes samples to RAM, compares original image
content, and requires coherent matches in every curve window and every source.
Static/ambiguous images remain unverified. It records the output hash and measured
window lengths in portable metadata; no original/rendered MP4 is rewritten.
Per-output frame decoding is cancellable and bounded to90seconds. The current
renderer emits video only; MapPanel instead loads trip/original GPS and maps
file time with the persisted curve. Full owner-footage acceptance remains open.
