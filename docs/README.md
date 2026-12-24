# Project Documentation

Permanent engineering records follow
[agents/skills/project-records/SKILL.md](../agents/skills/project-records/SKILL.md),
living multi-phase task lists follow
[agents/skills/project-task/SKILL.md](../agents/skills/project-task/SKILL.md), and
curated release notes follow
[agents/skills/project-release/SKILL.md](../agents/skills/project-release/SKILL.md), with
repository-specific rules in [AGENTS.md](../AGENTS.md). See
[agents/README.md](../agents/README.md) for how the skills work together.

## Directory layout

| Directory | Record type | Filename convention | Purpose |
| --- | --- | --- | --- |
| `docs/tasks/` | Living task list | `YYYY-MM-DD-<topic>.md` | Multi-session / multi-PR progress tracker with stable IDs, handoff notes, and cancellation reasons |
| `docs/releases/` | Release notes | `vX.Y.Z.md` | Curated user-facing release notes for Stable releases (injected into GitHub Releases by CI) |
| `docs/plans/` | Implementation plan | `YYYY-MM-DD-<topic>.md` | Design, scope, and verification plan before non-trivial work |
| `docs/work-logs/` | Work log | `YYYY-MM-DD-<topic>.md` | Request → plan → files changed → verification trail |
| `docs/code-reviews/` | Code review archive | `YYYY-MM-DD-<topic>.md` | Findings, reachability, resolution status, and "verified correct" notes |
| `docs/pull-requests/` | PR record | `YYYY-MM-DD-<branch-topic>.md` | Permanent archive of PR descriptions and checklists |
| `docs/adr/` | Architecture Decision Record | `NNNN-<decision>.md` | Long-lived technical and data-format decisions |
| `docs/investigations/` | Bug / soundness investigation | `YYYY-MM-DD-<topic>.md` | Minimal reproductions, diagnostic trails, and root causes |
| `docs/benchmarks/` | Benchmark / verification report | `YYYY-MM-DD-<topic>.md` | Before/after performance metrics and large-scale soundness runs |

## Active task lists
- [2026-12-12-hodoku-migration.md](tasks/2026-12-12-hodoku-migration.md) — HoDoKu → Rust/GPUI feature parity & desktop polish tracker.
- [2026-12-14-test-coverage.md](tasks/2026-12-14-test-coverage.md) — High-ROI test coverage & solver technique regression suite.
- [2026-12-14-windows-titlebar.md](tasks/2026-12-14-windows-titlebar.md) — Windows-only symmetric custom title bar (Layout 1) & native window controls.
- [2026-12-23-about-page.md](tasks/2026-12-23-about-page.md) — Dedicated `Settings → About` page with app version, license, project links, and `About Sudoku` menu entry.
- [2026-12-23-github-release-updater.md](tasks/2026-12-23-github-release-updater.md) — In-app updater backed by GitHub Releases (check, release notes, SHA-256 download, macOS/Windows install).

## Completed task lists
- [2026-12-14-settings-split-layout.md](tasks/2026-12-14-settings-split-layout.md) — Settings modal left-right split-pane layout redesign (`Appearance`, `Gameplay`, `Shortcuts`, `General`).
- [2026-12-14-sidebar-redesign.md](tasks/2026-12-14-sidebar-redesign.md) — Sidebar four-tab (`Hint`, `Steps`, `Path`, `Stats`) layout redesign & action pruning.
