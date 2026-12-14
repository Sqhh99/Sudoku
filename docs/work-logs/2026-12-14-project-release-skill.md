---
date: 2026-12-14
type: work-log
status: done
branch: project-release-skill
scope: [agents, docs, ci]
related:
  - ../pull-requests/2026-12-14-project-release-skill.md
  - ../README.md
---

# Work log: Add project-release skill and upgrade release workflow (Stable + Preview)

- **Date:** 2026-12-14
- **Branch:** `project-release-skill` (base: `2fde9bc`)
- **Commits:** committed on `project-release-skill` (see git log for this file)
- **Related:** [PR record](../pull-requests/2026-12-14-project-release-skill.md),
  [agents/skills/project-release/SKILL.md](../../agents/skills/project-release/SKILL.md),
  [agents/README.md](../../agents/README.md),
  [docs/README.md](../README.md),
  [.github/workflows/release.yml](../../.github/workflows/release.yml)

## 1. Request
> 1、Preview 的定位：**方案 A（t3code 原版，推荐）**：Preview **永远是 Draft（草稿）**，只有你自己能看到、下载测试 `.dmg` / `.zip`，测完可直接删掉草稿；避免未验证的构建流出去，也保证 Releases 页面绝对干净。
> 2、Stable 的 Release Notes 怎么流转到 GitHub Release？：方式 1：仓库存档 + CI 自动注入（推荐）......
> 3、Stable 发版强校验 `Cargo.toml` 版本一致性
> 4、原有的 `Downloads` 下载说明表放在新版排版的什么位置：**位置 A（推荐）**：放在 **亮点 + `Plus N more ...` 之后、`<details>Full changelog</details>` 之前**（用户先看更新了什么，紧接着就能看到该下哪个包、macOS 怎么绕过未签名弹窗，最后才是折叠的完整 commit 列表）；

Adopt a t3code-inspired release process tailored for Sudoku: add a portable
`project-release` skill, configure repository-specific commit and release conventions in
`AGENTS.md`, and upgrade `.github/workflows/release.yml` to enforce Stable vs. Preview
channels, `Cargo.toml` version matching, curated `docs/releases/vX.Y.Z.md` injection,
Position-A `Downloads` placement, and folded GitHub changelogs.

## 2. Plan
1. Create `agents/skills/project-release/SKILL.md` (project-agnostic, English) defining
   Stable and Preview channels (with optional Nightly/Beta extension guidance), strict
   t3code-style release note editorial standards, `docs/releases/vX.Y.Z.md` archive
   structure, and end-to-end Stable/Preview workflows.
2. Update `AGENTS.md`, `agents/README.md`, and `docs/README.md` to register
   `project-release`, document Sudoku's Conventional Commit & Stable/Preview release rules,
   and add `docs/releases/` to the docs index.
3. Add `.github/scripts/release.py` (with unit tests in `.github/scripts/test_release.py`)
   and upgrade `.github/workflows/release.yml` to add a `preflight` validation job and
   channel-aware release notes assembly.
4. Validate `.github/scripts/release.py` with unit tests and `.github/workflows/release.yml`
   with YAML parsing.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `agents/skills/project-release/SKILL.md` | New portable skill covering Stable/Preview channels, t3code-style curated release note rules, `docs/releases/vX.Y.Z.md` archiving, and pre-release checklists. |
| `AGENTS.md` | Registered `project-release` trigger and added `## Commits & releases` specifying Conventional Commits, Stable (`main` + `Cargo.toml` check) vs. Preview (always Draft), and `docs/releases/` assembly. |
| `agents/README.md` | Added `project-release` to the skills catalogue, lifecycle diagram, and cross-repo reuse instructions. |
| `docs/README.md` | Added `docs/releases/` to the documentation directory layout table. |
| `.github/scripts/release.py` | Stdlib-only Python helper implementing `preflight` (channel validation, `main` check, `Cargo.toml` version match, previous Stable tag resolution, auto-preview tag generation) and `assemble-notes` (Preview `[!WARNING]` banner; Stable frontmatter strip + Position-A `Downloads` + folded `<details>` changelog + fallback). |
| `.github/scripts/test_release.py` | Unit tests covering tag comparison, frontmatter stripping, Position-A assembly, missing-file fallback, preview warning notes, and CLI preflight validation. |
| `.github/workflows/release.yml` | Added `preflight` job, Stable vs. Preview `workflow_dispatch` inputs and concurrency isolation, `bundle_version` support for macOS `Info.plist`, GitHub `releases/generate-notes` folded changelog, and Draft-only Preview publishing. |

## 4. Verification
- [x] `python3 -m unittest discover -s .github/scripts -v` — 6/6 tests passed (Python 3.9.6 fallback parser verified locally; `tomllib` path used on Python 3.11+ / `ubuntu-latest`)
- [x] `ruby -ryaml -e 'YAML.load_file(".github/workflows/release.yml")'` — YAML OK
- [x] `git diff --check` — clean (no whitespace errors)
- [ ] `cargo test --workspace` — not run (no Rust source or Cargo files modified)
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` — not run (no Rust code modified)
- [ ] `cargo fmt --all --check` — not run (no Rust code modified)
- [ ] Live GitHub Actions `workflow_dispatch(channel=preview)` run — not yet triggered (awaits push/PR)

## 5. Open items
- Trigger a live `workflow_dispatch` with `channel=preview` after pushing/merging to verify end-to-end Draft release creation and artifact downloads on GitHub Actions.
