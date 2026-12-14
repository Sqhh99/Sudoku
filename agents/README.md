# Agent Skills (`agents/`)

This directory holds **project-agnostic, reusable agent skills** kept at the repository
root so they are easy to inspect, version, and copy into other repositories.

Repository-specific rules, build/test commands, PR checklist additions, and skill
triggers live outside this directory in [AGENTS.md](../AGENTS.md) so the skills
themselves stay portable.

## Skills catalogue

| Skill | File | Purpose | Managed directory |
| --- | --- | --- | --- |
| **project-records** | [skills/project-records/SKILL.md](skills/project-records/SKILL.md) | Permanent full-lifecycle engineering records: plans before non-trivial changes, work logs after substantive edits, code-review archives, PR records, ADRs, bug/soundness investigations, and benchmark reports. | `docs/{plans,work-logs,code-reviews,pull-requests,adr,investigations,benchmarks}/` |
| **project-task** | [skills/project-task/SKILL.md](skills/project-task/SKILL.md) | Living, multi-phase task trackers for large initiatives spanning multiple sessions or PRs — with stable IDs, progress summary tables, cross-session handoff notes, and preserved cancellation rationales. | `docs/tasks/` |
| **project-release** | [skills/project-release/SKILL.md](skills/project-release/SKILL.md) | Versioned release preparation and curated release notes: Stable vs. Preview channels, version-manifest checks, user-facing highlights, accurate remaining fix/perf counts, and CI-folded full changelogs. | `docs/releases/` |

## How the skills work together

```text
project-task (living roadmap / epic tracker)
  docs/tasks/YYYY-MM-DD-<topic>.md
       │
       │  picks & tracks tasks across sessions/PRs
       ▼
project-records (immutable / milestone engineering records)
  Plan (docs/plans/) / ADR (docs/adr/)
       │
       ▼
  Work log (docs/work-logs/) ◀──▶ Code review (docs/code-reviews/)
       ▲                              ▲
       │                              └── Investigation / Benchmark (when applicable)
       ▼
  PR record (docs/pull-requests/) ──▶ updates task status in docs/tasks/
       │
       │  when cutting a Stable release
       ▼
project-release (versioned release & curated release notes)
  docs/releases/vX.Y.Z.md + tag / CI (.github/workflows/release.yml)
```

- Use **`project-task`** to plan and track a **multi-stage initiative** over time (what
  is done, partially done, pending, deferred, or cancelled).
- Use **`project-records`** to document **individual design plans, work sessions,
  reviews, decisions, investigations, benchmarks, and PRs**.
- Use **`project-release`** to prepare a **Stable release** (`docs/releases/vX.Y.Z.md`,
  version bump, verification gates, tag/CI release) or dispatch a **Preview** draft test
  build.
- When a work log, PR, or release completes or advances an item in `docs/tasks/`, update
  the task entry in place with its commit/PR/release link and refresh the summary table.

## Reusing `agents/` in another repository

1. Copy the `agents/` directory to the target repository root.
2. Create (or update) `AGENTS.md` / `CLAUDE.md` in the target repo with:
   - pointers to `agents/skills/project-records/SKILL.md`,
     `agents/skills/project-task/SKILL.md`, and `agents/skills/project-release/SKILL.md`,
   - your repository's build, test, lint, and visual/soundness verification commands,
   - your repository's enabled release channels, version manifest path(s), and PR checklist
     additions or exemptions.
3. Add a lightweight `docs/README.md` index describing the `docs/` subdirectories.
