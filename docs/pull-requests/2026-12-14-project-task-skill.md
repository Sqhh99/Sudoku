---
date: 2026-12-14
type: pull-request
status: ready
branch: project-task-skill
scope: [agents, docs]
related:
  - ../work-logs/2026-12-14-project-task-skill.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# PR: Add project-task skill, agents overview, synced HoDoKu task list, and ignore HoDoKu

- **Date:** 2026-12-14
- **Branch:** `project-task-skill` → `main` (base: `aae30a8`)
- **Related records:** [work log: project-task skill](../work-logs/2026-12-14-project-task-skill.md),
  [task list: HoDoKu migration](../tasks/2026-12-12-hodoku-migration.md)

## Related
Add a structured, reusable skill for tracking long-running multi-phase initiatives under
`docs/tasks/`, document all skills in `agents/README.md`, migrate and sync the HoDoKu
migration roadmap against `main`, and ignore the local `HoDoKu/` reference checkout.

## What changed
- **New reusable `project-task` skill (`agents/skills/project-task/SKILL.md`):**
  - Project-agnostic English skill for living task trackers under
    `docs/tasks/YYYY-MM-DD-<topic>.md`.
  - Hybrid format combining YAML frontmatter, a top progress summary table,
    cross-session `Next up / Handoff notes`, and phase-grouped checkbox lists with
    stable IDs, explicit statuses (`todo`, `in-progress`, `blocked`, `deferred`,
    `done`, `cancelled`), acceptance criteria, and preserved cancellation rationales.
- **Skills overview (`agents/README.md`):**
  - Explains `project-records` and `project-task`, how they fit together across the
    engineering lifecycle, and how to reuse `agents/` in other repositories.
- **Migrated & synced HoDoKu task list (`docs/tasks/2026-12-12-hodoku-migration.md`):**
  - Replaced `docs/hodoku-migration-roadmap.md` with the new hybrid task-list format.
  - Audited `origin/main` (`PR #3`–`PR #6`) and marked all 11 completed items `done`
    with commit/PR evidence (UR 3/6, Avoidable Rectangle 1/2, Sue de Coq, ALS-XY-Chain,
    manual coloring, pairs filter, Set All Singles / Solve to Next Technique, puzzle
    history browser, minimalist mode, animations, and cross-platform app icons), leaving
    26 remaining `todo` items across Phases 1–5.
- **Repo config & ignore updates:**
  - Updated `AGENTS.md`, `docs/README.md`, and `README.md` to register `project-task`,
    link `agents/README.md`, and point roadmap references to
    `docs/tasks/2026-12-12-hodoku-migration.md`.
  - Added `/HoDoKu/` to `.gitignore` so the local reference checkout stays untracked.

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [x] Docs, CI, or build only

## Risks & Compatibility
- `docs/hodoku-migration-roadmap.md` is removed in favor of
  `docs/tasks/2026-12-12-hodoku-migration.md`; all active references in `README.md`,
  `AGENTS.md`, and `docs/README.md` are updated (historical PR/work-log archives are
  intentionally left untouched).
- Adding `/HoDoKu/` to `.gitignore` only ignores an untracked local reference checkout;
  no tracked files are affected.

## How it was tested
- [x] Audited completed task items directly against `origin/main` history (`PR #3`–`PR #6`) and `crates/sudoku-solver/src/technique.rs`, and verified summary table counts (`11 done + 26 todo = 37 total`)
- [x] Verified `git check-ignore -v HoDoKu`, `git diff --check`, and all relative Markdown paths
- [ ] `cargo test --workspace` — not run (docs, skills, and `.gitignore` only; no Rust code or Cargo files changed)
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` — not run (docs only; PR CI builds/tests will still run automatically)

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (docs/skills only)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [ ] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots) — N/A (no UI changes)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A (no persistence changes)
- [x] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated
- [x] AI disclosure: Yes — the `project-task` skill, `agents/README.md`, migrated task list, `.gitignore` entry, and records were authored with AI assistance; verified against `origin/main` commit history, `technique.rs`, `git check-ignore`, and `git diff --check`.
