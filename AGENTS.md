# Agent Instructions (Sudoku)

Project-specific rules and verification commands for this repository.

## Agent workflow and skills

`AGENTS.md` is the single source of truth for repository rules. Follow the proportional
rigor model in [`agents/README.md`](agents/README.md) and load skills from
`agents/skills/` as needed:

- Development: [agents/skills/project-dev/SKILL.md](agents/skills/project-dev/SKILL.md)
- Testing & verification: [agents/skills/project-testing/SKILL.md](agents/skills/project-testing/SKILL.md)
- Code review: [agents/skills/project-review/SKILL.md](agents/skills/project-review/SKILL.md)
- Multi-phase tasks: [agents/skills/project-task/SKILL.md](agents/skills/project-task/SKILL.md)
- Engineering records: [agents/skills/project-records/SKILL.md](agents/skills/project-records/SKILL.md)
- Releases: [agents/skills/project-release/SKILL.md](agents/skills/project-release/SKILL.md)
- Handoff & resume: [agents/skills/project-handoff/SKILL.md](agents/skills/project-handoff/SKILL.md)

## Project records, tasks & releases

Permanent engineering records live under `docs/`, living multi-phase task lists live
under `docs/tasks/`, and curated versioned release notes live under `docs/releases/`.
See [docs/README.md](docs/README.md) for the directory layout.

### Triggers
- **Task list** (`docs/tasks/`): when planning or tracking a multi-session, multi-PR initiative (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`). Update task statuses, handoff notes, and progress counts in place whenever a work log or PR advances, completes, or cancels tracked items.
- **Release notes** (`docs/releases/vX.Y.Z.md`): before cutting a Stable release (`vX.Y.Z`). Draft curated user-facing highlights following `project-release` and get user confirmation before tagging or publishing.
- **Plan** (`docs/plans/`): before cross-crate changes, new solver subsystems (e.g., generalized fish, grouped chains, training mode), or persisted-format changes.
- **Work log** (`docs/work-logs/`): after any request with substantive file changes. Exempt: pure typos, single-line formatting fixes, or trivial doc wording tweaks. Append follow-up iterations on the same task/branch to the existing log.
- **Code review** (`docs/code-reviews/`): after any code review.
- **PR record** (`docs/pull-requests/`): before opening a pull request.
- **ADR** (`docs/adr/`): for hard-to-reverse architectural, rating-model, or persistence-format decisions.
- **Investigation** (`docs/investigations/`): for non-obvious bugs, UI/focus/event quirks, or **any solver soundness bug** (always include the minimal 81-char puzzle/grid string and regression test path).
- **Benchmark** (`docs/benchmarks/`): after adding heavy solving techniques, optimizing solver/generator hot paths, or running large-scale `solver_validity` / generation benchmarks.

### Verification commands (use in Work logs, Reviews, PRs, Benchmarks)
- Unit & integration tests:
  ```sh
  cargo test --workspace
  ```
- Lint & formatting:
  ```sh
  cargo clippy --workspace --all-targets -- -D warnings
  cargo fmt --all --check
  ```
- Randomized solver soundness test (mandatory whenever touching `sudoku-core` or `sudoku-solver`):
  ```sh
  VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture
  ```
- Offscreen visual snapshot check (for `sudoku-app` UI changes):
  ```sh
  cargo build -p sudoku-app --features snapshot
  SUDOKU_SNAPSHOT="/tmp/shots;wait|select:20,hint|hint|panel:path,preview:3|lang:ja,sidepanel|theme" ./target/debug/sudoku
  ```

### Project-specific PR checklist additions
Include these items in every PR record's `## Checklist` (leave unticked if not applicable and note why):
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs`
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity`
- [ ] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly)
- [ ] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added
- [ ] AI disclosure: No / Yes (state which parts were AI-generated and how they were verified)

## Commits & releases
- **Commit and PR titles:** Prefer Conventional Commits in plain, user-outcome language (e.g., `feat(solver): ...`, `fix(app): ...`, `perf(generator): ...`, `docs: ...`, `ci: ...`) so Stable release highlights and uncovered `fix`/`perf` counts stay accurate.
- **Release channels (`.github/workflows/release.yml`):**
  - **Stable (`stable`):** Public `Latest` release from `main` only (push a `vX.Y.Z` tag or dispatch `channel=stable` on `main`). `[workspace.package] version` in `Cargo.toml` **must** match `X.Y.Z` (enforced by CI).
  - **Preview (`preview`):** Maintainer test build from any branch via `workflow_dispatch` (`channel=preview`). Always published as a **Draft** with a `[!WARNING]` banner; never publish a preview draft or push a test `vX.Y.Z` tag.
  - Nightly scheduled builds are intentionally disabled for this repository.
- **Release notes assembly:** Archive curated Stable notes at `docs/releases/vX.Y.Z.md` (header + up to 7 user-facing highlights + remaining `fix`/`perf` count). CI strips YAML frontmatter, inserts the `## Downloads` table (Windows `.zip`, macOS universal `.dmg`, and unsigned-app notice) after the curated notes, and wraps GitHub's generated changelog in `<details><summary>Full changelog</summary>`.

## Repository notes
- `HoDoKu/` is a separate reference Git repository; never modify or commit inside `HoDoKu/`.
- All new permanent records under `docs/` are written in **English** (quote user requests verbatim in their original language).
