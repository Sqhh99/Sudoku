---
name: project-release
description: Prepare, draft, verify, and publish versioned releases using Stable and Preview channels, t3code-style curated release notes archived under `docs/releases/vX.Y.Z.md`, version-manifest validation, and folded full changelogs. Project-agnostic; pairs with `project-records` and `project-task` and reads repo overrides from `AGENTS.md` / `CLAUDE.md`.
---

# Project Release

This skill standardizes **how releases are cut and how release notes are written**. It
separates **Stable** user-facing releases from **Preview** maintainer test builds, keeps
curated release notes archived in the repository under `docs/releases/`, and pairs with CI
to assemble consistent GitHub Releases with folded full changelogs.

## Relationship to `project-task` and `project-records`

- **`docs/tasks/` (`project-task`)** — Long-running initiative tracker across sessions and PRs.
- **`docs/plans/`, `docs/work-logs/`, `docs/pull-requests/`, ... (`project-records`)** —
  Engineering records for individual changes and pull requests.
- **`docs/releases/` (`project-release`)** — Curated user-facing release notes for each
  shipped Stable version (`vX.Y.Z`), summarizing the range since the previous Stable tag.

## Project-specific configuration

This skill is intentionally **project-agnostic**. Before preparing a release, inspect
`AGENTS.md` (or `CLAUDE.md`) and `.github/workflows/release.yml` in the repository root for:
- Enabled release channels (default: `stable` + `preview`; larger repos may also configure
  `nightly` or public `beta`/`rc` prereleases).
- Version manifest file(s) that must match `vX.Y.Z` on Stable releases (e.g., `Cargo.toml`,
  `package.json`, `pyproject.toml`).
- Mandatory verification commands to run before cutting a Stable release.
- Any CI-injected sections (such as a `## Downloads` table or install instructions) and
  where they sit relative to `<details><summary>Full changelog</summary>`.

---

## Release channels

### 1. Stable (`stable`)
- **Audience:** End users.
- **Source:** Default branch (`main`) only.
- **Tag format:** Strict semantic version `vX.Y.Z` (e.g., `v0.2.0`).
- **Version check:** The repository's version manifest(s) **must** match `X.Y.Z` before
  tagging or dispatching Stable.
- **GitHub state:** Public release marked `Latest`.
- **Comparison range:** Previous Stable tag `vA.B.C` strictly lower than `vX.Y.Z` (ignores
  all preview/prerelease tags).
- **Notes source:** `docs/releases/vX.Y.Z.md` (YAML frontmatter stripped by CI), followed
  by any CI-injected Downloads section and a folded `<details><summary>Full changelog</summary>`
  block. If `docs/releases/vX.Y.Z.md` is missing, CI falls back gracefully to GitHub's
  generated notes rather than blocking an urgent release.

### 2. Preview (`preview`)
- **Audience:** Maintainers verifying packaging, installers, icons, signing, or smoke tests.
- **Source:** Any branch via manual `workflow_dispatch` (`channel=preview`).
- **Tag / version format:** Auto-generated prerelease identifier (e.g.,
  `v<next>-preview.<YYYYMMDD>.<run_number>`). Does **not** require bumping the version
  manifest on the branch.
- **GitHub state:** **Always a Draft release** (`draft: true`). Never publish a preview
  draft, never mark it `Latest`, and never push a test `vX.Y.Z` tag.
- **Notes source:** Fixed `[!WARNING]` maintainer-only banner plus branch, commit SHA, and
  workflow run link. Never generates a branch changelog.
- **Cleanup:** Delete the draft release once verification is complete.

### Optional channel extensions
If a repository later adds an in-app auto-updater or high-frequency CI, `AGENTS.md` may
opt into additional channels (such as scheduled `nightly` builds promoted into `stable`, or
public `vX.Y.Z-rc.N` prereleases). Do not add them unless the repository explicitly enables
them.

---

## Release notes editorial standard (Stable)

Write user-facing release notes in **English** (unless `AGENTS.md` specifies otherwise).
Keep the curated file (`docs/releases/vX.Y.Z.md`) focused on parts 1–3 below; CI injects
the Downloads block (if configured) and the folded Full Changelog.

### Structure

```markdown
---
date: YYYY-MM-DD
version: vX.Y.Z
channel: stable
previous_tag: vA.B.C
status: draft
related: []
---

**vX.Y.Z** · <N> changes from <M> contributors

- **Short feature name.** One sentence of at most 20 words describing what the user can do.
- **Another capability (beta).** One sentence focused on the shipped user outcome.

### Plus <K> more bug fixes and performance improvements.
```

### Section-by-section rules

1. **Header line**
   - Format: `**vX.Y.Z** · <N> changes from <M> contributors` (singularize `1 change`,
     `1 contributor` accurately).
   - **No date in the header:** GitHub Releases and in-app update popovers already display
     the publication timestamp.
   - **Count mechanically from git history** over `<previous_tag>..HEAD` (excluding bots and
     deduplicating authors across git names / GitHub logins). Never estimate.

2. **Highlights (0 to 7 bullets)**
   - **Strict inclusion bar:** Give a change its own bullet **only** when it lets users do
     something they could not do before, removes a real limitation hit in normal use, or
     cuts meaningful steps or wait time from a common task. Judge the user outcome, not the
     commit prefix or diff size.
   - **Lead with new capabilities.** Give a bug fix its own bullet only when it fixes lost
     work or unblocks a core user workflow. Leave routine fixes, cosmetic polish, internal
     refactors, docs, tests, CI, and dependency bumps out of the highlight bullets.
   - **Ceiling, not a quota:** Seven bullets is the hard maximum. Stop as soon as qualifying
     changes run out — 0 to 4 bullets is completely normal for a focused release.
   - **Formatting:** `- **Short feature name.** One sentence of at most 20 words.`
     - Plain text label ending with a period inside `**...**`.
     - Say what the user can do or what now works in the final shipped state of the range.
     - Use product terms people see in the app; omit protocol, crate, file, or
       implementation details.
     - Mark experimental / opt-in beta features with `(beta)` in the label.
     - Group multiple commits that deliver the same user outcome into a single bullet.
     - **Forbidden in highlights:** extra headings, intro prose, hype words, PR numbers,
       example prompts, or em dashes (`—`).

3. **Remaining fixes & performance count**
   - Count commits in `<previous_tag>..HEAD` that were **not covered** by any highlight
     bullet and whose subject indicates a bug fix (`fix`) or performance improvement (`perf`).
   - Format:
     - Both `fix` and `perf` present: `### Plus <K> more bug fixes and performance improvements.`
     - Only `fix` present: `### Plus <K> more bug fix.` / `### Plus <K> more bug fixes.`
     - Only `perf` present: `### Plus <K> more performance improvement.` / `### Plus <K> more performance improvements.`
     - If there are **0 highlights** and `<K> > 0`, use bold instead of a heading:
       `**<K> bug fixes and performance improvements.**` (with matching singular/plural).
     - Omit this line if `<K> == 0`.

4. **CI-injected sections (do not hand-write into `docs/releases/vX.Y.Z.md`)**
   - **Downloads / Install section** (when configured in `release.yml`): placed after the
     curated notes and before `<details>`, so users see what changed, then how to download
     and run it, then the optional raw changelog.
   - **Full changelog:** generated by GitHub (`releases/generate-notes` from `previous_tag`
     to `HEAD`) and wrapped inside:
     ```markdown
     <details>
     <summary>Full changelog</summary>

     ...

     </details>
     ```

---

## Upstream commit & PR discipline

Good release notes depend on clean commit subjects:
- Prefer **Conventional Commit** titles in plain language describing the user outcome:
  `feat(scope): ...`, `fix(scope): ...`, `perf(scope): ...`, `refactor(scope): ...`,
  `docs: ...`, `test: ...`, `chore: ...`, `ci: ...`.
- Even when historical commits omit prefixes, inspect the actual commits and PR descriptions
  over `<previous_tag>..HEAD` before classifying highlights vs. remaining fixes.

---

## Core workflows

### 1. Prepare a Stable release
1. **Check workspace state:** Verify you are on the default branch (`main`), synced with
   `origin`, with no unintended local changes.
2. **Determine range:** Find the highest previous Stable tag `vA.B.C` (`git tag --list`)
   and inspect every commit in `<previous_tag>..HEAD`:
   ```sh
   git log --reverse --format="%h%x09%an%x09%s" <previous_tag>..HEAD
   ```
   Inspect PR descriptions or diffs when commit titles are ambiguous.
3. **Run verification gates:** Execute the mandatory test, lint, format, and domain checks
   defined in `AGENTS.md`. Do not skip or fake any check.
4. **Bump version:** Update the version manifest(s) named in `AGENTS.md` (and lockfile if
   affected) to `X.Y.Z`.
5. **Draft `docs/releases/vX.Y.Z.md`:**
   - Compute exact commit and contributor counts from `<previous_tag>..HEAD`.
   - Select 0–7 qualifying highlights following the editorial standard above.
   - Compute the exact uncovered `fix`/`perf` remainder count.
   - Set frontmatter `status: draft` until published (or `published` in the release prep
     commit right before tagging).
6. **Sync task lists (if applicable):** Update any matching entries in `docs/tasks/` that
   ship in this release.
7. **Review with the user:** Show the version bump diff, exact commit/contributor counts,
   and drafted `docs/releases/vX.Y.Z.md`. **Wait for explicit user approval** before
   committing, tagging, or pushing.
8. **Publish:**
   - Commit the release prep (`chore(release): prepare vX.Y.Z`) and push to `main` (or merge
     via PR if branch protection requires it).
   - Create and push an annotated tag (`git tag -a vX.Y.Z -m "Release vX.Y.Z" && git push origin vX.Y.Z`)
     or trigger `workflow_dispatch` with `channel=stable` on `main`.
   - Confirm the CI workflow succeeds and the published GitHub Release renders cleanly.

### 2. Trigger a Preview build
1. Ensure the branch being tested is pushed to `origin`.
2. Dispatch the release workflow on that branch with `channel=preview` (GitHub Actions UI
   or `gh workflow run release.yml --ref <branch> -f channel=preview`).
3. Once CI finishes, inspect the resulting **Draft** release, download and verify the
   artifacts, and delete the draft when done.

---

## Rules

1. **Never fabricate counts or checks.** Commit counts, contributor counts, remaining
   fix/perf counts, and verification results must come from real git history and real
   command runs.
2. **Never publish a Preview draft or push a test `vX.Y.Z` tag.** Preview builds exist only
   as drafts and must never pollute the public release timeline or changelog ranges.
3. **Never tag a Stable release with a mismatched version manifest.** The version manifest
   and `vX.Y.Z` tag must agree before CI runs.
4. **Always get explicit user confirmation** before pushing tags or publishing a public
   Stable release.
5. **Keep `docs/releases/vX.Y.Z.md` concise.** Put deep engineering history in
   `docs/work-logs/` and `docs/pull-requests/`; keep release notes strictly user-facing.
