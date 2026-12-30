# Owner rule structure across projects

Working preference specified by @Marcus-P for contributions to other projects;
Codex assisted the wording and verification. Source basis:
Marcus-P/trip-viewer AGENTS.md at
`da60b75237a0fa9796becbc0af7a6bf44a296d9e` and the Clio instruction-loader
principle recorded in the [migration audit](RULES_MIGRATION.md). Preserve source
attribution when adapting these owner-derived requirements. This document does
not claim ownership of other contributors' rules or general technical knowledge.

## Permanent separation

- Preserve the target project's canonical instruction files and current
  development contract unchanged. Read them first and follow its architecture,
  conventions, tests and safety requirements.
- Keep additional owner rules in a separate tracked file. They govern work for
  this owner, not another maintainer's personal workflow or project authority.
- Use a supported instruction entry point to load the upstream contract, owner
  supplement and project state explicitly. In Trip Viewer this is AGENTS.md,
  CLAUDE.md, FORK_RULES.md and docs/PROJECT_STATE.md respectively. Do not assume
  another project uses the same names. If upstream already owns AGENTS.md,
  preserve it and use a supported local override/entry mechanism that explicitly
  loads the original; do not overwrite upstream's file to install this template.
- Keep current tasks, evidence, temporary scope and proposed work allocation in
  project state, not permanent rules. Cooperation with a maintainer does not
  make that maintainer responsible for this owner's fork or restrict their
  autonomy. The owner chooses fork work; upstream chooses upstream work.
- Keep fork-specific rule, status, release and branding changes out of upstream
  contributions. Discuss substantive same-scope conflicts before changing the
  owner's requirements or weakening the upstream contract.

## Standing cross-project principle

Carry @Marcus-P's [Safety–Production Trade-off](../../FORK_RULES.md#safetyproduction-trade-off-always-operate-at-the-sweet-spot)
into each project's owner-controlled rules and make it discoverable through its
agent entry point. Apply it when choosing safeguards, verification and
documentation for project decisions and agent assignments.

## Adoption procedure for a project

1. Read the actual current upstream instructions and all existing owner rules.
   Record source revisions and verify that no still-valid requirement is lost.
2. Adapt the entry point and owner supplement using the project's conventions.
   Retain privacy, provenance, approvals, compatibility, tests and protection
   rules; distinguish current requirements from historical records.
3. Check upstream instruction equality and local document links. Review the
   history and net diff separately from functional application changes.
4. After the owner's publication approval, publish the separate rule change to
   the owner's fork and use its ordinary protected review/integration process.
   A draft PR alone does not activate the rule in clean clones.
5. After integration, verify the remote default branch actually contains the
   entry point and linked files. Bring existing worktrees forward through the
   normal workflow. Do not bypass main protection or a release gate merely to
   activate a documentation change.
6. On future sessions, refresh the upstream contract before applicable work and
   use the repository's tracked entry point. Copying a project-specific example
   does not authorize applying its platform or release choices elsewhere.

This is a reusable repository procedure, not an installed account-wide setting.
Sessions in another repository only receive it when that project's accessible
instructions adopt it. No global instruction file, other repository, external
message or branch-protection setting is changed by this document.
