# Timelapse0.14.2 upstream slicing notes

The owner requests a fork bugfix candidate first. No upstream PR is authorized
by this work. Keep possible contributions separate and refresh upstream before
extracting them:

1. Per-trip action respects the selected scope, matching the batch action.
   Explicitly document that upstream currently forces NewOnly to RebuildAll for
   its rebuild action; this changes the row action to Continue/Retry/Rebuild.
   Do not present that change as an already agreed upstream design.
2. Portable render completion records and DB-loss recovery. These retain exact
   variable-rate timing without a shared-schema change. Existing variable-rate
   files with both DB and record gone need review, not guessed synchronization.
3. File review/cleanup safeguards, including known-but-unregistered trips.
4. Hardware failure backoff and renewed per-job GPU attempts. No hardware
   root-cause claim until actual FFmpeg evidence or owner testing establishes it.

Keep current upstream camera, Linux, NVENC, playback, protection and zoom PRs
unchanged. Source authorship and existing style remain intact. Requirements are
from @Marcus-P; Codex assists implementation and validation. A future storage
layout change must describe migration/rollback and keep archive safety explicit;
it is outside this candidate.
