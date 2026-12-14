---
date: 2026-12-14
type: work-log
status: done
branch: project-task-skill
scope: [agents, docs]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
  - ../pull-requests/2026-12-14-project-task-skill.md
  - ../README.md
---

# Work log: Add project-task skill, agents overview, and HoDoKu migration task list

- **Date:** 2026-12-14
- **Branch:** `project-task-skill` (base: `aae30a8`)
- **Commits:** committed on `project-task-skill` (see git log for this file)
- **Related:** [docs/tasks/2026-12-12-hodoku-migration.md](../tasks/2026-12-12-hodoku-migration.md),
  [PR record](../pull-requests/2026-12-14-project-task-skill.md),
  [docs/README.md](../README.md)

## 1. Request
> 用复数、统一带创建日期、推荐混合式、顺手把现有的 hodoku-migration-roadmap.md 按新格式整理进任务目录，并把 `main` 上已经完成的项（如 UR 3/6、Avoidable Rectangle、Sue de Coq、ALS-XY-Chain、手动染色、Pairs 筛选、历史记录、Set All Singles、Solve to Next Technique、极简模式等）同步标为 `done`，最好在agents目录下，添加一个对应的文档，这样可以解释各个skill

Add a reusable, project-agnostic `project-task` skill (`docs/tasks/YYYY-MM-DD-<topic>.md`,
hybrid summary-table + grouped checkbox format), add `agents/README.md` explaining all
skills, migrate `docs/hodoku-migration-roadmap.md` into `docs/tasks/` while syncing
items already shipped on `main`, and update repo docs/pointers accordingly.

## 2. Plan
1. Audit `origin/main` history (`PR #3`–`PR #6`) and `crates/sudoku-solver/src/technique.rs`
   to verify every completed HoDoKu migration item with exact commit/PR evidence.
2. Create `agents/skills/project-task/SKILL.md` (project-agnostic, English, hybrid format
   with stable IDs, status vocabulary, handoff notes, and preserved cancellations).
3. Create `agents/README.md` documenting `project-records`, `project-task`, their
   combined lifecycle, and how to reuse `agents/` in other repositories.
4. Migrate `docs/hodoku-migration-roadmap.md` to `docs/tasks/2026-12-12-hodoku-migration.md`,
   marking all 11 items verified on `main` as `done` (8 HoDoKu parity items + 3 desktop
   modernization items) and removing the superseded root file.
5. Update `AGENTS.md`, `docs/README.md`, and `README.md` to wire `project-task` and
   update references from `docs/hodoku-migration-roadmap.md` to
   `docs/tasks/2026-12-12-hodoku-migration.md`.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `agents/skills/project-task/SKILL.md` | New reusable skill for living multi-phase task lists under `docs/tasks/YYYY-MM-DD-<topic>.md`. |
| `agents/README.md` | New overview explaining each skill in `agents/`, how `project-task` and `project-records` work together, and how to copy `agents/` into another repo. |
| `docs/tasks/2026-12-12-hodoku-migration.md` | Migrated and synced HoDoKu migration roadmap into hybrid task-list format (11/37 tasks verified `done` on `main`, 26 `todo`). |
| `docs/hodoku-migration-roadmap.md` | Removed via `git rm` to avoid duplicate diverging copies after migrating its contents to `docs/tasks/2026-12-12-hodoku-migration.md`. |
| `AGENTS.md` | Registered `project-task` trigger, `agents/README.md` link, and updated PR checklist to reference `docs/tasks/`. |
| `docs/README.md` | Added `docs/tasks/` to the directory table and linked the active HoDoKu migration task list. |
| `README.md` | Updated the roadmap pointer in the "Not (yet) ported from HoDoKu" section to `docs/tasks/2026-12-12-hodoku-migration.md`. |

## 4. Verification
- [ ] `cargo test --workspace` — not run (documentation and skill files only; no Rust code modified)
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` — not run (docs only)
- [ ] `cargo fmt --all --check` — not run (docs only)

Verified completed task statuses directly against `origin/main` commits (`85db5cb` / PR #3,
`2669ae2` & `bb85cd3` & `95fe636` / PR #4, `2354495` / PR #5, `aae30a8` / PR #6) and
`crates/sudoku-solver/src/technique.rs`, checked task summary arithmetic (11 done + 26
todo = 37 total), and verified relative links and `git diff --check`.

## 5. Open items
- None for this PR; future feature PRs should update `docs/tasks/2026-12-12-hodoku-migration.md` in place as items advance or get cancelled.

## Follow-up (2026-12-14)
> [HoDoKu](./HoDoKu) ，将这个目录添加到 [.gitignore](./.gitignore)

- Added `/HoDoKu/` to `.gitignore` so the local reference checkout no longer appears as untracked in `git status`.
- Verified with `git status --short`.
