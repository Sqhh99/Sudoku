# Project Documentation

Permanent project records follow the lifecycle and templates defined in
[agents/skills/project-records/SKILL.md](../agents/skills/project-records/SKILL.md), with
repository-specific verification rules in [AGENTS.md](../AGENTS.md).

## Directory layout

| Directory | Record type | Filename convention | Purpose |
| --- | --- | --- | --- |
| `docs/plans/` | Implementation plan | `YYYY-MM-DD-<topic>.md` | Design, scope, and verification plan before non-trivial work |
| `docs/work-logs/` | Work log | `YYYY-MM-DD-<topic>.md` | Request → plan → files changed → verification trail |
| `docs/code-reviews/` | Code review archive | `YYYY-MM-DD-<topic>.md` | Findings, reachability, resolution status, and "verified correct" notes |
| `docs/pull-requests/` | PR record | `YYYY-MM-DD-<branch-topic>.md` | Permanent archive of PR descriptions and checklists |
| `docs/adr/` | Architecture Decision Record | `NNNN-<decision>.md` | Long-lived technical and data-format decisions |
| `docs/investigations/` | Bug / soundness investigation | `YYYY-MM-DD-<topic>.md` | Minimal reproductions, diagnostic trails, and root causes |
| `docs/benchmarks/` | Benchmark / verification report | `YYYY-MM-DD-<topic>.md` | Before/after performance metrics and large-scale soundness runs |

## Standalone reference documents
- [hodoku-migration-roadmap.md](hodoku-migration-roadmap.md) — Current HoDoKu feature parity status and phased migration roadmap.
