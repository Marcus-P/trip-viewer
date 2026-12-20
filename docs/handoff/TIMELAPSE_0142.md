# Timelapse0.14.2 upstream slicing notes

The owner requests a fork bugfix candidate first. No upstream PR is authorized
by this work. Keep possible contributions separate and refresh upstream before
extracting them:

1. Per-trip action respects the selected scope, matching the batch action.
   Explicitly document that upstream currently forces NewOnly to RebuildAll for
   its rebuild action; this changes the row action to Continue/Retry/Rebuild.
   Do not present that change as an already agreed upstream design.
2. Portable render completion records and DB-loss recovery. These retain exact
   variable-rate timing without a shared-schema change. Legacy variable-rate
   files can reconstruct timing from unchanged originals/GPS with duration
   validation and explicit reconstructed provenance; historical event positions
   are not proved by matching duration alone. Incompatible files stay for review
   without blocking other jobs.
3. File review/cleanup safeguards, including known-but-unregistered trips.
4. Hardware failure backoff and renewed per-job GPU attempts. No hardware
   root-cause claim until actual FFmpeg evidence or owner testing establishes it.

Keep current upstream camera, Linux, NVENC, playback, protection and zoom PRs
unchanged. Source authorship and existing style remain intact. Requirements are
from @Marcus-P; Codex assists implementation and validation. A future storage
layout change must describe migration/rollback and keep archive safety explicit;
it is outside this candidate.

## RC2 source-specific NVDEC failure

Owner hardware evidence establishes native CUDA decoding failure for the tested
H.264 source, with successful software decode/CUDA upload/scale/NVENC. This is a
separate small processing-fallback correction, not a global driver workaround.
Keep it separable from the per-trip scope UI, output receipts and maintenance UI.
No NVIDIA hardware support claim extends beyond that bounded owner test; full
render/playback acceptance follows separately. Do not treat FFmpeg exit0 with a
final software pixel format as proof of hardware decode. Keep successful Front
GPU paths eligible and completed output rows intact.
