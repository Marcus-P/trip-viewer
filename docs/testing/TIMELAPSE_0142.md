# Timelapse0.14.2 acceptance

[Permanent RC4 test downloads](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.2-verify-2832c8a)
provide Ubuntu x86_64, Windows x64 and experimental macOS universal installers.
Version is0.14.2-rc.50670104428, compiled from
`2832c8a35a051754bdb7040ca4aeb0af426001dc`. This uses the standard app identity
and machine settings; close earlier instances before upgrading. Stable Latest
remains0.14.1. No protected merge or upstream PR is part of this test release.

## Checked source and evidence

- [Desktop CI50670104428](https://github.com/Marcus-P/trip-viewer/actions/runs/50670104428)
  covers native tests and all three desktop packages, including the required
  Ubuntu AppImage codec and installer checks.
- [Freshness50670107026](https://github.com/Marcus-P/trip-viewer/actions/runs/50670107026)
  compares the source with upstream main01e20d6a.
- Full native suites pass462 tests each (three existing ignored), with FFmpeg7
  and official Ubuntu24.04 FFmpeg6 respectively on a Debian13 host. Actual moving
  synthetic footage exercises image matches, wrong content/appended tail rejection,
  unchanged rendered bytes, JSON creation, DB registration, legacy curve-reader
  compatibility and completed-job recovery after row loss.
- Frontend154 tests, TypeScript/interfaces and12 real WebKit DOM checks pass.
  The UI checks cover the unchanged Verify existing videos action independently
  of Rebuild all, tier/channel selections and absent GPU capability results.
- [Collector50672079504](https://github.com/Marcus-P/trip-viewer/actions/runs/50672079504)
  reuses the successful CI installers without another build. All three complete
  anonymous public downloads match SHA-256. The downloaded Ubuntu package opens
  its native window with isolated settings on the Debian13 host, and its actual
  process environment runs system FFmpeg version/encoder listing/tiny CPU encode.
- Matched content starts distinguish extra boundary frames from moving footage.
  Longer padding requires additional image comparisons near its middle/end.
  The player holds GPS at the boundary rather than stretching the moving content.
  Optional curve-envelope fields preserve nominal old-reader fields and schema13.

Synthetic/package checks do not certify the owner's private60x recordings or
physical GPU behavior. Full-length software-decode/CUDA-upload/scaling/NVENC
acceptance remains pending. The separate Ubuntu26.04/NVIDIA EGL playback freeze
is not claimed fixed. macOS remains experimental.

## Ubuntu install and start

Close other Trip Viewer instances. Keep existing databases, MP4s and completion
JSONs. This installs the native Debian package; it does not run the old AppImage.
X11 applies only to this launch and is not a new global GPU/rendering policy.

```bash
bash <<'BASH'
set -euo pipefail
cd -- "$HOME"
tripDir="$HOME/Downloads/TripViewer-0.14.2-2832c8a"
tripDeb="Trip.Viewer_0.14.2-rc.50670104428_test-2832c8a_Ubuntu-24.04_amd64.deb"
tripUrl="https://github.com/Marcus-P/trip-viewer/releases/download/test-0.14.2-verify-2832c8a"
mkdir -p -- "$tripDir"
cd -- "$tripDir"
curl -fL --retry 2 "$tripUrl/SHA256SUMS.txt" -o SHA256SUMS.txt
curl -fL --retry 2 "$tripUrl/$tripDeb" -o "$tripDeb"
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo apt update
sudo apt install -y "./$tripDeb"
cd -- "$HOME"
GDK_BACKEND=x11 /usr/bin/tripviewer 2>&1 | tee -a "$tripDir/TripViewer-0.14.2.log"
BASH
```

Restart without another download or installation:

```bash
cd -- "$HOME"
GDK_BACKEND=x11 /usr/bin/tripviewer
```

## Focused existing-video acceptance

Open the existing archive and select **Timelapse → Verify existing videos** in
the affected trip's Run column. This action appears where files need review.
It only verifies/registers existing videos and adds completion JSONs/DB entries;
it never probes encoders, constructs an encode queue or prepares concatenated
sources. GPU/encoder checks are not a prerequisite; a configured FFmpeg decoder
path is sufficient. Original and rendered videos are never overwritten here.
Normal Start/Continue may encode unfinished jobs; do not use those actions for
this verification-only test, and do not select Rebuild all.

Check whether the existing60x Front/Interior/Rear outputs become playable and
whether the GPS map follows their playback. Existing accepted8x/16x results must
remain available. Unclear/ambiguous files stay unchanged for review. Verification
reads local original/rendered samples in RAM and uploads no recordings or GPS.

## Earlier RC3 evidence and owner feedback

[RC3 downloads](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.2-recovery-761175d)
remain immutable. Its CI50617641927 and collector50618741971 passed and all three
complete anonymous public downloads matched SHA-256. Source761175d recovered the
owner's16x results; the60x discrepancy motivated RC4 image-content verification.
The first RC4 attempt96db339 was not published because its Linux integration test
failed on FFmpeg6. Candidate2832c8a corrects that version-dependent failure.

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
