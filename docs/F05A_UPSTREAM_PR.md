# Verify AMD and Intel timelapse encoders with software fallback

Fork preparation record for [upstream PR #46](https://github.com/chrisl8/trip-viewer/pull/46).
For the published review description use GitHub. The
[physical Intel acceptance](PROJECT_STATE.md#physical-intel-acceptance-of-f05a)
and [current review status](PROJECT_STATE.md#verified-repository-and-contribution-status)
are recorded in the project handoff.

## Motivation

Trip Viewer already tests and uses NVIDIA NVENC for timelapses. Systems with
a supported AMD or Intel GPU can also encode HEVC in hardware. This PR adds
that option and keeps the existing software path available when a device,
driver, FFmpeg build, or particular encode cannot use it.

## Selection and implementation

- Keep the existing verified NVENC choice first, including its CUDA flags,
  scheduling and fallback behavior. On Linux, try FFmpeg's `hevc_vaapi` on
  AMD and Intel DRM render nodes in numeric order. On Windows, try listed
  `hevc_amf` (AMD) and then `hevc_qsv` (Intel), with the QSV command
  initializing an Intel D3D11 device. Use `libx265` if no supported hardware
  encoder passes its check. Other platforms keep their previous selection.
- An FFmpeg encoder listing is only a prerequisite. Each candidate must
  complete a short 1080p synthetic FFmpeg encode using the intended filter
  and encoder options. Each additional encoder check has a ten-second
  deadline. The FFmpeg dialog displays the verified encoder. Settings store
  the display label, and each new batch probes FFmpeg again.
- The new encoders use software decoding and scaling. VA-API gets the final
  frames via NV12 upload. The default recommendation for these encoders is
  one concurrent job. Existing NVENC shared processing remains NVENC-only.
- If one of the new encoders fails a real job, the worker retries that job
  once using `libx265` with a one-thread encoder pool. Cancellation stops
  the retry. A failed software attempt goes through the existing failure
  path. A successful retry records the encoder that produced the output.
  The existing per-job scratch and publish-on-success path protects the
  previous output from a failed or cancelled encode.
- The contribution reuses the existing worker, timing, per-channel coverage,
  and file handling. It adds no archive schema, dependency, or media probe
  requirement. Upstream's GM Surround Vision, four-channel coverage, AVI
  handling, playback, and import code remain in the base.

Implementation adapted from Marcus-P's VA-API, AMF and Quick Sync work
(`296b484`, `705d35a`). Review base
`1680fbef9f349ceea5fa55868ed395cb26f83772`. Candidate
`e1b80db41e7864845b51ac9d24fe4b139d229856`.

## Historical Ubuntu benchmark

Marcus ran the benchmark on an Intel Ubuntu system using measurement
revision `3f59ebe`. It ran equivalent selected timelapse work through the
worker using explicit encoding profiles. The short comparison used a common
lossless reference, media alignment checks and a 0.005 SSIM tolerance.
These measurements are evidence about the historical workload and system.
Final candidate verification is listed below.

| Profile | Decoder / scaler / encoder | Focused processing time | CPU time | Full legacy processing time |
| --- | --- | ---: | ---: | ---: |
| A | Software / software / libx265 | 98.199 s | 703.51 s | 1,497.440 s |
| B | Software / software / VA-API | 43.191 s | 209.61 s | 691.594 s |
| C | VA-API / software / VA-API | 56.642 s | 135.27 s | 850.083 s |

On the focused workload, B was 2.27× as fast as A, with 56% lower processing
time and 70.2% lower CPU time. CPU time is accumulated across threads. B and
C were within the specified SSIM tolerance and produced files roughly
28.44% larger than the software comparison. The reported SSIM delta between
B and C was −0.001706. VMAF was not measured. The QP 32 comparison produced
a 20.85% smaller file with an SSIM delta of −0.02348, outside the quality
tolerance. The full legacy series had no confirmed quality or size match.
Accordingly, the focused timing describes the tested output trade-off.
It does not establish a speedup at equal file size or across machines.

The three targeted storage trials were 8.152 s for NVMe→NVMe,
8.092 s for USB→NVMe, and 8.073 s for USB→USB. OS cache state was
uncontrolled. These observations provide no general storage ranking.
The captured telemetry window spanned about 6 min 12 s with 367 GPU and
94 system samples. It did not cover complete jobs. Video-engine
utilization reached 100% in a sample. Sustained saturation and separate
decode and encode loads were not established. Thermal throttling was
reported and its magnitude is unknown.

The full legacy timings agree with the rounded figures published in
[Issue #30](https://github.com/chrisl8/trip-viewer/issues/30#issuecomment-8238116194).
The detailed figures above come from Marcus's supplied summary. The raw
night-run reports, media, and telemetry were unavailable for independent
recalculation.

## Separate experiments

- Hardware decoding (C) used less CPU time than B and took longer on this
  workload. C includes the transfers required to scale on the CPU.
- The all-hardware scaling path (D) hit a filter error and yielded no usable
  comparison. The underlying filter failure could not be diagnosed from
  the available report summary.
- Experimental Shared Decode took 39.624 s versus 49.173 s for B run
  separately. The 16× output differed, so the pair does not establish
  an equivalent speedup.
- Experimental keyframe-only 60× took 2.549 s versus 17.074 s for B, with
  different frame counts and duration. It does not establish that the outputs
  are interchangeable.

## Validation

- Linux (Debian 13 Cloud): TypeScript/Vite build succeeded and all 141
  frontend tests passed.
- The full Rust suite passed 619 tests with eight ignored in the default
  run. This covered command construction for VA-API, AMF, QSV and NVENC,
  simulated FFmpeg acceptance and rejection, CPU retry and cancellation,
  GM Surround Vision naming, four-channel grouping, and coverage that
  protects recordings with missing timelapses.
- Separately ran the ignored synthetic media test with system FFmpeg
  7.1.5. The worker rendered two generated HEVC clips into an 8× timelapse
  using libx265, validated its duration, and decoded the finished output.
- Clippy passed with `clippy::all` and warnings denied.
- The strict local freshness comparison and the fork's
  [GitHub freshness job](https://github.com/Marcus-P/trip-viewer/actions/runs/52980670962)
  passed. The GitHub comparison reported one contribution commit, zero
  behind, and eight changed files.


The Cloud Linux checks used synthetic footage without a DRM render device.
Windows AMF/QSV selection and arguments were reviewed in source and via
Linux command-construction tests. The owner's later Intel hardware pass
and remaining platform limits are in the [acceptance record](
PROJECT_STATE.md#physical-intel-acceptance-of-f05a). Real GM footage remains
outside the recorded acceptance.

For a focused hardware follow-up, use a small disposable archive. Check the
encoder reported in FFmpeg settings, complete one short job per available
GPU, and verify that the finished file decodes and plays. Exercise device
failure and cancellation separately to check software retry and retention
of an existing output.

## Scope

This PR adds encoder selection, test encoding, settings visibility for the
selected encoder, and job-local software retry. Hardware decoding, GPU
scaling, Shared Decode changes, Keyframe60 changes, configurable output
quality, new processing feedback, playback changes, and fork-specific
configuration are outside this contribution.
