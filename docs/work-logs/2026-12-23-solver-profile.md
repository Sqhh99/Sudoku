---
date: 2026-12-23
type: work-log
status: done
branch: feat-solver-profile
scope: [sudoku-solver, sudoku-formats, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-solver-profile.md
  - ../adr/0002-solver-profile-format.md
  - ../pull-requests/2026-12-23-solver-profile.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Solver profile, search limits and settings files (P3-02, P3-03, P3-05)

- **Date:** 2026-12-23
- **Branch:** `feat-solver-profile`, on top of `feat-expert-techniques`
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-solver-profile.md), [plan](../plans/2026-12-23-solver-profile.md), [ADR-0002](../adr/0002-solver-profile-format.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> I have merged all the PRs. Please go ahead and complete the remaining tasks—you can submit the
> changes in multiple batches if a single submission would be too large. From now on, there's no
> need to check with me again after finishing each part.

This is the second batch: the configurable solver.

## 2. Plan
As in the [plan](../plans/2026-12-23-solver-profile.md).

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/src/config.rs` | New: `SolverConfig` with rules, level ceilings and limits, and its text format. |
| `crates/sudoku-solver/src/solver.rs`, `techniques/` | Levels, scores and limits come from the profile. |
| `crates/sudoku-formats/` | New crate: reads the solver options of `.hcfg` files. |
| `crates/sudoku-generator/src/lib.rs` | `GeneratorOptions::solver`. |
| `crates/sudoku-app/src/settings.rs` | The profile in `settings.txt`; `import` and `export`. |
| `crates/sudoku-app/src/ui/app.rs` | Everything uses the profile; a change drops ratings, analysis and prepared puzzles. A generator that gives up is now reported instead of leaving the player waiting. |
| `crates/sudoku-app/src/ui/solver_settings.rs` | New: the Solver page. |
| `crates/sudoku-app/src/ui/overlays.rs` | Navigation entry; import and export under General. |
| `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` | New strings. |
| `crates/sudoku-app/src/snapshot.rs` | Commands `wheel`, `importsettings` and `technique`. |
| `crates/sudoku-generator/tests/solver_validity.rs` | One state in 16 is searched with every limit at its highest and overlapping ALS. |

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass
- [x] The `.hcfg` reader is tested with a file that HoDoKu itself wrote
- [x] Offscreen snapshots: the page in three languages, dragging a technique, a check box, importing a `.hcfg` file

Not verified: the system's file dialogs, which the snapshot tool cannot operate. The Japanese and
Chinese texts have not been checked by a native speaker.

## 5. Open items
- `.hcfg` files are read, not written; HoDoKu's colours and progress options are ignored.
- Changing the profile rates the current game again. Games in the history keep their old rating.
