# Versioning and merging

The stable branch is `main`. Every pull request merged into `main` must increase
its version once relative to the current target branch, including documentation-only
PRs. Release notes are mandatory for every merge. A PR uses the highest
applicable change category:

| Change | Increment | Example |
| --- | --- | --- |
| Bug fix, performance improvement with unchanged behaviour, maintenance | PATCH | 0.5.0 → 0.5.1 |
| New backwards-compatible capability | MINOR; reset PATCH | 0.5.1 → 0.6.0 |
| Intentional incompatible change to supported behaviour or compatibility | MAJOR; reset MINOR and PATCH | 0.6.2 → 1.0.0 |

These rules also apply while MAJOR is zero. Version numbers identify merged
application changes; the GPS parser version and database schema version have
separate purposes and must not be bumped merely to match the app version.

`develop` is the permanent integration branch. Feature/bugfix PRs first target
`develop`; after acceptance an owner-controlled promotion PR targets `main`.
The increment rule above applies once to the stable promotion relative to `main`.
An integration merge and its later stable promotion share the same proposed
version; they do not consume two PATCH numbers. Further related commits in that
release preparation keep the proposed version. CI checks PRs to both branches;
only pushes to `main` publish installers. Preserve `develop` after promotion.
See [branch inventory and workflow](BRANCH_WORKFLOW.md).

Choose and commit the new version before merging, so CI tests and packages the
exact version users will receive. Further commits to the same PR keep that
version; they do not increment it repeatedly. If another PR merges first,
reconcile the version with the updated `main` before merging. Do not merge PRs
concurrently against the same release version. Keep a merge commit to preserve
contributor authorship. Require green CI and relevant manual validation.

Keep these files synchronized:

- `package.json` (Tauri reads this through `tauri.conf.json`)
- both root version entries in `package-lock.json`
- the application package in `src-tauri/Cargo.toml` and `src-tauri/Cargo.lock`
- `RELEASE_VERSION`

Update `RELEASE_NOTES.md` to describe the resulting release.
Maintain its version scope index for every version transition: distinguish new
capabilities, fixes/performance work and compatibility changes, identify retained
scope and keep source/candidate/accepted/published states separate. Link existing
evidence rather than duplicating feature specifications. Do not assign planned
upstream adoption to a fork release or describe a later port as a new invention.
Run
`node scripts/check-version.mjs`; PR CI additionally checks the version against
its target commit. GitHub branch protection must require this CI check to prevent
merging a failed version check through the UI. Only the repository owner may merge through a PR under the active
[branch rules](BRANCH_PROTECTION.md). Direct pushes, force pushes and admin
bypasses are not the merge procedure.

Every push to `main` triggers the desktop release workflow for Windows, macOS
and Ubuntu. A normal merged PR changes `RELEASE_VERSION` and publishes a stable
version. A further main commit that leaves the app version unchanged receives a
separate immutable `main-<full commit SHA>` prerelease instead of overwriting
stable downloads. A multi-commit push builds its final head. Main publication
builds/validates packages without repeating protected PR unit suites.
A merge is recorded separately from release-build completion: only link users
to a release after its workflow succeeds. Feature-branch CI artifacts include
commit IDs and do not represent a stable release by themselves.

PR #3 released 0.5.0 with progressive/resumable GPS and playback recovery.
PR #4 released 0.6.0 with new playback capabilities and GPS performance work.
Adding an Ubuntu GUI installer and release-update awareness is a MINOR change
(0.6.0 → 0.7.0). A later documentation-only correction increments PATCH, for
example 0.7.0 → 0.7.1, and must describe that correction in its release notes.

The merge-version rule is deliberately stricter than the usual release-based
practice, where several PRs share one release and pure docs edits need no app
version. It is retained by the owner's explicit preference. It does not require
irrelevant runtime tests: docs plus version-only metadata get light PR checks.
The subsequent release still builds packages once to embed the new version.
A source version is not a publication claim; use Latest Release for downloads.

Adding Windows installers, experimental universal Mac packages and compiled-target
update downloads is a MINOR change (0.7.2 → 0.8.0). Platform build success and
real-recording acceptance remain separate evidence.

## Acceptance builds and stable installation order

Never distribute an acceptance installer with the upcoming stable version.
Develop/feature source uses `X.Y.Z-rc.1` for the next planned release.
Acceptance CI stamps all app version files with `X.Y.Z-rc.<GITHUB_RUN_ID>`
using `node scripts/preview-version.mjs`. The globally unique numeric run ID
identifies the exact build across workflows. A rerun of the same run retains
its version; use a new workflow run for a new acceptance installer.

Before preparing develop → main, run `node scripts/preview-version.mjs --stable`
and commit the finalized metadata and release notes. Main PR validation rejects
prerelease versions. Acceptance packages for that promotion PR are still stamped
as release candidates; the main release build embeds the committed stable version.
All candidates sort below the matching stable version, even with large run IDs.
Do not use build metadata (`+sha`) as a substitute for installer version ordering.

The app's stable-release check accepts an installed controlled release candidate
and offers the corresponding final stable release. An older published stable
release never triggers a downgrade from a newer-core candidate. Debian package
control versions map `X.Y.Z-rc.N` to `X.Y.Z~rc.N` because Debian's plain `-rc`
would sort after stable. Windows NSIS uses its SemVer comparison for the full
DisplayVersion, and the Mac bundle retains the app version; drag-and-replace
installation remains manual. Keep source, app display and artifact identity
aligned; the Debian control spelling is the intentional equivalent exception.

Test upgrades from an acceptance build to its final stable version when changing
packaging/updater logic. Keep artifacts short-lived; published stable installers
remain durable Release assets.
