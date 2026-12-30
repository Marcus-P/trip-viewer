# Codex entry point — Trip Viewer fork

Before repository work, read in full:

1. [CLAUDE.md](CLAUDE.md): the unchanged upstream development contract.
2. [FORK_RULES.md](FORK_RULES.md): @Marcus-P's supplementary fork rules.
3. [docs/PROJECT_STATE.md](docs/PROJECT_STATE.md): current evidence and scope.
4. Architecture/development documents referenced by CLAUDE.md for the change.

Respect upstream architecture, naming, formatting, comments, errors, models,
dependencies, helper functions and tests. Prefer existing structures; do not
introduce general frameworks/refactors or unrelated changes. Refresh upstream
main before application changes and final handoff, recording the actual SHA.
Verify CLAUDE.md byte-for-byte against that upstream revision; refresh it only
from upstream, never rewrite its instructions to fit the fork. Apply fork-only
rules to fork permissions and existing fork products; do not relax upstream
rules. Present material same-scope conflicts to the owner while continuing
independent work.

Apply the owner's standing [Safety–Production Trade-off](FORK_RULES.md#safetyproduction-trade-off-always-operate-at-the-sweet-spot)
when choosing the level of safeguards, verification and documentation.

This loader and FORK_RULES.md are fork-only and must never enter an upstream
PR. Keep policy changes on a separate branch from application contributions.
Review both commit history and net diff before any publication. No comment,
PR, merge, release or other external publication without express owner approval.

Structural principle: @Marcus-P's Marcus-P/clio-audiobook-player fork loader,
AGENTS.override.md blob3aba88a0b17b73c6047696b9f1acd24bb8eaa1aa;
adapted for Trip Viewer's upstream CLAUDE.md with Codex assistance. Detailed
Trip Viewer source/provenance and all retained rules are in FORK_RULES.md.
