---
date: 2026-12-14
type: pull-request
status: ready
branch: project-release-skill
scope: [agents, docs, ci]
related:
  - ../work-logs/2026-12-14-project-release-skill.md
  - ../README.md
---

# PR: Add project-release skill and Stable/Preview release workflow

- **Date:** 2026-12-14
- **Branch:** `project-release-skill` → `main` (base: `2fde9bc`)
- **Related records:** [work log: project-release skill](../work-logs/2026-12-14-project-release-skill.md),
  [docs/README.md](../README.md)

## Related
Adopt a t3code-inspired release process tailored for Sudoku: add a portable
`project-release` skill, configure repository commit/release rules in `AGENTS.md`, and
upgrade `.github/workflows/release.yml` to support Stable vs. Preview channels, strict
`Cargo.toml` version validation, archived release notes under `docs/releases/`, Position-A
`Downloads` injection, and folded full changelogs.

## What changed
- **New reusable `project-release` skill (`agents/skills/project-release/SKILL.md`):**
  - Project-agnostic English skill defining Stable (`main` only, `vX.Y.Z`, public `Latest`)
    and Preview (any branch, always Draft with `[!WARNING]`) release channels, with optional
    guidance for `nightly`/`beta` in larger repositories.
  - Captures t3code-style release note editorial standards: dateless header with exact
    change/contributor counts, 0–7 user-outcome highlights (≤20 words each, no internal
    jargon or PR numbers), accurate uncovered `fix`/`perf` remainder count, and CI-folded
    `<details><summary>Full changelog</summary>`.
- **Repo configuration & documentation indexes (`AGENTS.md`, `agents/README.md`, `docs/README.md`):**
  - Added `## Commits & releases` in `AGENTS.md` establishing Conventional Commit titles,
    Stable vs. Preview channel rules, `Cargo.toml` version matching, and `docs/releases/`
    assembly.
  - Registered `project-release` across `agents/README.md` (including the 3-skill
    lifecycle diagram) and `docs/README.md`.
- **Upgraded release workflow & tested helper (`.github/workflows/release.yml`, `.github/scripts/release.py`, `.github/scripts/test_release.py`):**
  - Added a fast-fail `preflight` job before Windows/macOS builds:
    - On **Stable**: requires `main`, strict `vX.Y.Z` tag, exact match with
      `Cargo.toml` `[workspace.package].version`, and resolves the highest prior Stable
      tag (ignoring preview/prerelease tags).
    - On **Preview**: allowed from any branch, generates
      `v<next>-preview.<YYYYMMDD>.<run_number>` + valid macOS `CFBundleVersion`, and always
      publishes as a **Draft** release with a `[!WARNING]` banner (no branch changelog).
  - On **Stable**, assembles notes in Position-A order: curated `docs/releases/$TAG.md`
    (YAML frontmatter stripped, with graceful fallback when absent) → `## Downloads` table
    with concrete `$TAG` filenames and unsigned-app instructions → GitHub-generated
    changelog wrapped in `<details><summary>Full changelog</summary>`.
  - Added stdlib-only Python unit tests in `.github/scripts/test_release.py` (compatible
    with both Python 3.9+ locally and Python 3.11+ `tomllib` on `ubuntu-latest`).

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [x] Docs, CI, or build only

## Risks & Compatibility
- Pushing a non-semver or prerelease tag (e.g. `v0.2.0-test`) no longer triggers a Stable
  release due to tag filters (`!v*-*`) and `preflight` validation.
- Existing Stable releases require `Cargo.toml` `[workspace.package].version` to match the
  `vX.Y.Z` tag; if `docs/releases/vX.Y.Z.md` is omitted on an urgent release, CI emits a
  warning and falls back to a minimal header + Downloads + folded GitHub changelog rather
  than failing.
- Live end-to-end GitHub Actions execution (`workflow_dispatch` with `channel=preview`)
  cannot run before this workflow exists on a pushed branch/default branch.

## How it was tested
- [x] `python3 -m unittest discover -s .github/scripts -v` — 6/6 unit tests passed
- [x] `ruby -ryaml -e 'YAML.load_file(".github/workflows/release.yml")'` — YAML syntax valid
- [x] `git diff --check` — clean
- [ ] `cargo test --workspace` — not run (no Rust source or Cargo files changed)
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` — not run (no Rust code changed; PR CI still runs the full workspace checks)
- [ ] Live GitHub Actions `workflow_dispatch(channel=preview)` run — pending merge/dispatch

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (docs, skills, and CI workflow only)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [ ] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots) — N/A (no UI changes)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated — N/A (not a HoDoKu solver/UI feature)
- [x] AI disclosure: Yes — the `project-release` skill, `AGENTS.md` / index updates, `.github/workflows/release.yml`, `.github/scripts/release.py`, tests, and records were authored with AI assistance; verified via unit tests (`6/6` passed), YAML validation, and `git diff --check`.
