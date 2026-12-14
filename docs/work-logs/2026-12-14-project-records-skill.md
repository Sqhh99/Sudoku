---
date: 2026-12-14
type: work-log
status: done
branch: ui-polish
scope: [agents, docs]
related:
  - ../README.md
---

# Work log: Generalize project-records skill and add repo documentation layout

- **Date:** 2026-12-14
- **Branch:** `ui-polish` (base: `95fe636`)
- **Commits:** committed on `ui-polish` (see git log for this file)
- **Related:** [docs/README.md](../README.md)

## 1. Request
> 这些都很不错，值得修改，我推荐方案B，继续统一 **英文**， research这个文档应该是不需要的，`agents/` 是我刻意放仓库根目录

Refactor the copied `agents/skills/project-records/SKILL.md` into a reusable,
project-agnostic English skill (Plan B), decoupling Sudoku-specific verification rules
into a repository-level `AGENTS.md`, expanding the record catalogue (without `research`),
and keeping `agents/` at the repository root.

## 2. Plan
1. Rewrite `agents/skills/project-records/SKILL.md` to remove FLiNG Downloader hardcoding,
   decouple project-specific overrides into `AGENTS.md` / `CLAUDE.md`, add YAML
   frontmatter and anti-noise/status improvements, and expand the catalogue to 7 record
   types (`plan`, `work-log`, `code-review`, `pull-request`, `adr`, `investigation`,
   `benchmark`).
2. Create `AGENTS.md` at the repository root with Sudoku-specific triggers, verification
   commands, PR checklist items, and repository guardrails.
3. Add `docs/README.md` documenting the `docs/` directory layout and naming conventions.
4. Remove stray `.DS_Store` files copied inside `agents/`.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `agents/skills/project-records/SKILL.md` | Replaced FLiNG-specific rules with a reusable, project-agnostic 7-record lifecycle skill in English; added YAML frontmatter, work-log anti-noise/grouping rules, review `Won't fix` / `Deferred` statuses, and `AGENTS.md` / `CLAUDE.md` override hooks. |
| `AGENTS.md` | Created Sudoku-specific agent configuration (verification commands, `solver_validity`, `--features snapshot`, 3-locale i18n & save-compatibility PR checks, and `HoDoKu/` read-only guardrail). |
| `docs/README.md` | Added a top-level index describing each `docs/` subdirectory, filename convention, and standalone reference docs. |
| `agents/.DS_Store`, `agents/skills/.DS_Store` | Deleted macOS Finder metadata files copied with `agents/`. |

## 4. Verification
- [ ] `cargo test --workspace` — not run (documentation and skill files only; no Rust code modified)
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` — not run (docs only)
- [ ] `cargo fmt --all --check` — not run (docs only)

Verified the resulting directory tree (`agents/`, `AGENTS.md`, `docs/`) and checked that
all relative links and YAML frontmatter blocks are well-formed.

## 5. Open items
- If Claude Code is also used in this repository, consider adding a thin `CLAUDE.md` that
  imports/points to `AGENTS.md` (or symlinking `CLAUDE.md -> AGENTS.md`) so both tools
  pick up the same project rules automatically.
- `docs/hodoku-migration-roadmap.md` remains slightly ahead/behind recent `ui-polish`
  implementations (UR 3/6, Avoidable Rectangle 1/2, Sue de Coq, ALS-XY-Chain, manual
  coloring, pairs filter, game history, Set All Singles, Solve to Next Technique) and can
  be refreshed when ready.
