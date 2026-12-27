# Fork instruction-loader migration

Owner basis: @Marcus-P, Marcus-P/trip-viewer AGENTS.md at
`da60b75237a0fa9796becbc0af7a6bf44a296d9e`. Structural reference:
Marcus-P/clio-audiobook-player AGENTS.override.md blob
`3aba88a0b17b73c6047696b9f1acd24bb8eaa1aa` and FORK_RULES.md blob
`89b0632f4b51b527b951a913334eef7c79a695cf`. Codex assisted adaptation;
no Android/product/GPL requirements were imported.

| Source requirement | Destination/evidence |
| --- | --- |
| Complete previous297-line AGENTS.md | Verbatim suffix of FORK_RULES.md; SHA256 `961c92249306c650a02f74c4fe9c8e89272ebc74c774fc4525fecd7934949306` |
| Privacy and source/provenance rules | Same verbatim suffix, no deletions |
| Communication, autonomy and approval rules | Same verbatim suffix, no deletions |
| Archive schema13, source safety and real-evidence distinction | Same verbatim suffix plus current GPS scope |
| Branch/release protection and cost cadence | Same verbatim suffix, scoped to this fork |
| Previous fork CLAUDE.md | Exact source retained in history .txt; active safeguards explicitly retained in FORK_RULES.md |
| Upstream development instructions | CLAUDE.md byte-identical to upstream `fd8848895e2816e4f00d2cd6f81ca8becf12e99c` |
| Future Codex entry | AGENTS.md explicitly loads current upstream CLAUDE, owner supplement, state and architecture docs |

Scope resolves different release procedures: upstream instructions govern upstream
contributions; existing protected fork publication/packaging stays fork-only.
Neither instruction file authorizes external publication. Existing fork .deb and
experimental Mac products are preserved, not proposed as upstream architectural
changes. A same-scope material conflict must be presented to the owner rather
than silently relaxing upstream rules. No general refactor/version/release change
is part of this instruction-only branch. Before merge/promotion follow the
existing fork version/release-note process; no merge is authorized here.

The snapshot must be refreshed against actual upstream/main before future code
work. Byte equality is point-in-time evidence, not proof future upstream is
unchanged. This policy branch intentionally does not merge new runtime code;
its upstream drift uses the existing docs-only exception, while GPS candidate
ancestry is refreshed separately. These files must never be in an upstream PR.

The permanent structure is an owner working preference independent of GPS work
allocation or upstream adoption. Current GPS constraints are recorded in project
state and the GPS plan, not the general rule preamble. The portable
[adaptation procedure](OWNER_RULE_STRUCTURE.md) explains how future projects can
adopt the principle without importing Trip Viewer-specific requirements. It is
not an account-wide setting: activation in clean clones requires approved remote
integration, and another project needs its own supported entry point.
