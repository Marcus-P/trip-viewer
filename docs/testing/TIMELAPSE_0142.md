# Timelapse0.14.2 acceptance

[Permanent RC5 test downloads](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.2-trash-7e3365f)
provide Ubuntu x86_64, Windows x64 and experimental macOS universal installers.
Version is0.14.2-rc.50841948227, compiled from
`7e3365f8e7ba97797bde95ce97ce29b12915e44f`. This uses the standard app identity
and machine settings; close earlier instances before upgrading. Stable Latest
remains0.14.1. No protected merge or upstream PR is part of this test release.

## Checked source and evidence

- Compiled source7e3365f8e7ba97797bde95ce97ce29b12915e44f.
- [Desktop CI50841948227](https://github.com/Marcus-P/trip-viewer/actions/runs/50841948227)
  covers native tests and all three desktop packages, including required Ubuntu
  AppImage codec and native Debian installer checks.
- [Freshness50841955328](https://github.com/Marcus-P/trip-viewer/actions/runs/50841955328)
  checks against upstream main01e20d6a.
- Local native timelapse integration passes180 tests (three existing ignored),
  including8 new focused trash/failure/isolation tests. Frontend154 tests and
  TypeScript/interfaces pass.22 actual WebKit DOM checks cover confirmation,
  file/archive scope, failed/cancelled operations, no automatic encoding/recovery,
  capability independence and exact recalculation despite global Rebuild all.
- [Collector50844178365](https://github.com/Marcus-P/trip-viewer/actions/runs/50844178365)
  reuses successful CI installers without another build. All three full anonymous
  public downloads match SHA-256. The downloaded Ubuntu package opens its native
  window with isolated settings on the Debian13 host; its actual process
  environment runs system FFmpeg version/encoder listing/tiny CPU encode.
- A separate real Linux OS-trash smoke test creates recoverable entries with
  unchanged synthetic MP4/JSON bytes in an isolated task-owned trash directory.
  It is not physical Windows/macOS trash acceptance.

Synthetic/package checks do not certify full-length NVIDIA behavior. The separate
Ubuntu26/NVIDIA EGL playback issue remains open; macOS remains experimental.

## Ubuntu install and start

Close other Trip Viewer instances. Keep the existing databases, original videos
and all results you want to retain; do not reset the archive by deleting the DB. This installs the native Debian package; it does not run the old AppImage.
X11 applies only to this launch and is not a new global GPU/rendering policy.

```bash
bash <<'BASH'
set -euo pipefail
cd -- "$HOME"
tripDir="$HOME/Downloads/TripViewer-0.14.2-7e3365f"
tripDeb="Trip.Viewer_0.14.2-rc.50841948227_test-7e3365f_Ubuntu-24.04_amd64.deb"
tripUrl="https://github.com/Marcus-P/trip-viewer/releases/download/test-0.14.2-trash-7e3365f"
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

## Focused single-video trash and recalculation acceptance

1. Open the existing archive and select **Timelapse → Maintenance**.
2. Use **Move to trash…** beside the affected Front/60x file. The same action is
   available for completed variants under **Manage existing timelapse videos**.
3. Check the exact filename/archive in the confirmation. Confirm only the desired
   camera/speed. Its MP4 goes to the OS trash; its completion JSON goes too if
   present. Only that job is cleared. A missing legacy JSON is not an error.
4. Check that Interior/60x and accepted8x/16x results remain available. No encode
   starts from the trash action. Failed video trash leaves the file/job intact;
   a partial sidecar failure is shown explicitly.
5. Choose the separate **Recalculate this video** action if desired. It targets
   only the removed trip/tier/camera using New & unfinished, independent of global
   pickers/Rebuild all. Other completed videos must not be re-encoded. After it
   finishes, check playback/GPS. Repeat for Rear/60x only when wanted.

Normal Start/Continue no longer runs image comparisons. These are optional via
Verify existing videos; unregistered60x without receipts stays protected without
repeated original/GPS preparation. Inventory/trash UI updates never perform those
expensive checks. No new automatic media cleanup or shared-schema migration.

## Earlier RC4 evidence and owner feedback

[RC4 downloads](https://github.com/Marcus-P/trip-viewer/releases/tag/test-0.14.2-verify-2832c8a)
remain immutable. The owner's actual footage test identified Interior/60x from13
original-frame matches without encoding. Front/Rear were not registered; the
rejection detail was not logged. Subsequent ExifTool -ee3 checks recognized no
GPS/location fields in any of the three60x MP4s. The owner chose an explicit
trash/recalculation alternative to further expensive image recovery.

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
