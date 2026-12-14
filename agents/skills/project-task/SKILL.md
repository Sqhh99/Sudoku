---
name: project-task
description: Create, track, update, cancel, split, and audit long-running multi-phase task lists under `docs/tasks/` using a hybrid progress-table + grouped checkbox format with stable IDs and cross-session handoff notes. Project-agnostic; pairs with `project-records` and reads repo overrides from `AGENTS.md` / `CLAUDE.md`.
---

# Project Task

This skill manages **living, multi-phase task lists** under `docs/tasks/`. Use it when a
large initiative spans multiple sessions, branches, or pull requests and needs a single
source of truth for what is done, what remains, what is paused or blocked, and what was
intentionally cancelled.

## Relationship to `project-records`

Keep `docs/tasks/` and `docs/plans/` distinct so records never duplicate each other:

- **`docs/tasks/` (`project-task`)** — *Long-running tracker ("What & Status")*. Covers an
  epic, roadmap, or multi-PR initiative across weeks or sessions. Updated in place as
  work progresses.
- **`docs/plans/` (`project-records`)** — *Single-change technical design ("How")*. Covers
  the architecture, APIs, and verification steps for one specific task or PR before
  editing code, then freezes as `completed`.

```text
docs/tasks/YYYY-MM-DD-<topic>.md   (living tracker: status, IDs, handoff, cancellations)
  ├── P1-01 [done]        ──▶ ../work-logs/... · PR #3
  ├── P1-02 [in-progress] ──▶ ../plans/... · current branch & breakpoint note
  ├── P1-03 [todo]        ──▶ next candidate
  └── P1-04 [cancelled]   ──▶ kept with date & reason (never silently deleted)
```

## Project-specific configuration

This skill is intentionally **project-agnostic**. Before creating or updating a task
list, check `AGENTS.md` or `CLAUDE.md` in the repository root for:
- Default verification requirements before marking a task `done`.
- Any project-specific conventions for linking PRs, work logs, or docs.

---

## Naming, frontmatter & structure

- **Directory:** `docs/tasks/`
- **Filename:** `YYYY-MM-DD-<topic>.md`, using the **creation date** and a short
  kebab-case slug (e.g., `2026-12-12-hodoku-migration.md`). Keep the same filename over
  the lifetime of the initiative; update `updated` in the frontmatter whenever the file
  changes.
- **Language:** Write task lists in **English**. Quote user requests or cancellation
  notes verbatim when helpful.
- **Dates:** Always use absolute dates (`2026-12-14`, never "today" or "next week").
- **Format:** **Hybrid** — YAML frontmatter + top progress summary table + `Next up /
  Handoff notes` + phase-grouped checkbox lists.

### YAML frontmatter

```yaml
---
date: YYYY-MM-DD
updated: YYYY-MM-DD
type: task-list
status: active | paused | completed | archived
scope: [<module>, ...]
related:
  - ../work-logs/YYYY-MM-DD-<topic>.md
---
```

---

## Stable IDs & status vocabulary

### Stable IDs
Assign every task a short, stable ID (`T-01`, `T-02`, or phase-prefixed `P1-01`, `P1-02`).
- **Never renumber or reuse IDs** when tasks are reordered, completed, or cancelled.
- When splitting a large task into smaller pieces, append a letter suffix (`P1-05a`,
  `P1-05b`) and either replace the parent with sub-items or mark the parent as a
  grouping heading.

### Status values & Markdown syntax

Use checkboxes **only** for active/completed work so GitHub's native task progress
counter stays accurate, and use plain bullets with strikethrough for cancelled tasks:

| Status | Line syntax | Rules |
| --- | --- | --- |
| `todo` | `- [ ] **ID** Title — \`todo\`` | Not started. Optionally include priority (`P0`/`P1`/`P2`) and `depends: ID`. |
| `in-progress` | `- [ ] **ID** Title — \`in-progress\`` | Partially implemented or actively being worked on. **Must** include a short note stating what is done and what remains. |
| `blocked` | `- [ ] **ID** Title — \`blocked\`` | Cannot proceed until a dependency or decision resolves. **Must** state the blocker. |
| `deferred` | `- [ ] **ID** Title — \`deferred\`` | Intentionally postponed to a later milestone (not counted as active current-phase work). State why or when to revisit. |
| `done` | `- [x] **ID** Title — \`done\` (YYYY-MM-DD, <evidence>)` | Verified and complete. **Must** cite concrete evidence (PR `#N`, commit SHA, or work-log link). Never mark `done` if acceptance criteria are unmet. |
| `cancelled` | `- 🚫 ~~**ID** Title~~ — \`cancelled\` (YYYY-MM-DD): <reason>` | No longer planned. **Never delete the entry** — keep the date and reason so future sessions do not re-propose it. |

---

## Core workflows

### 1. Create / Breakdown
When the user proposes a large multi-step initiative (or converts an existing roadmap):
1. Break the work into clear phases/groups and assign stable IDs.
2. Add brief **acceptance criteria** under non-trivial tasks so "done" is unambiguous.
3. Mark dependencies (`depends: ...`) and rough priority where helpful.
4. Populate the top **Progress summary** table and **Next up / Handoff notes**.

### 2. Pick / Resume
When starting a session on an existing task list:
1. Read `## Progress summary` and `## Next up / Handoff notes` first.
2. Identify any `in-progress` tasks before starting new `todo` items.
3. Recommend the highest-priority unblocked task(s) unless the user specifies an ID.

### 3. Update progress (including partial completion)
Whenever work finishes — **or stops partway through a task**:
- If completely finished and verified: mark `- [x] ... — \`done\` (YYYY-MM-DD, PR/commit/work-log)`.
- If only partially finished: mark `` `in-progress` `` and record exact remaining work in
  nested bullets and in `## Next up / Handoff notes` so the next session can resume cold.
- Always refresh `updated:` in frontmatter and recalculate the counts in `## Progress summary`.

### 4. Cancel / Defer / Split
- **Cancel:** Convert the checkbox to `- 🚫 ~~**ID** Title~~ — \`cancelled\` (YYYY-MM-DD): <reason>`. Keep it in place (or move to a collapsed/bottom Cancelled note only if requested, preserving its ID).
- **Defer:** Set status to `` `deferred` `` with a short rationale.
- **Split:** Break `P1-05` into `P1-05a`, `P1-05b`, ... and update the summary totals.
- **Absorb:** If another PR already satisfied a task, mark it `done` with `(YYYY-MM-DD, covered by PR #N / <sha>)`.

### 5. Audit / Sync
When asked to sync a task list against the repository (or after several PRs):
1. Inspect git history (`git log`) and actual source files — **never mark a task `done`
   from memory alone**.
2. Update every newly completed item with verified commit/PR evidence and file paths.
3. Refresh counts, `updated`, and `## Next up / Handoff notes`.

### 6. Close
When every task in the file is either `done`, `cancelled`, or `deferred` (and none remain
`todo` / `in-progress` / `blocked`), set frontmatter `status: completed` (or `archived`).

---

## Template — `docs/tasks/YYYY-MM-DD-<topic>.md`

```markdown
---
date: YYYY-MM-DD
updated: YYYY-MM-DD
type: task-list
status: active
scope: [<module>]
related: []
---

# Task List: <Initiative Title>

- **Created:** YYYY-MM-DD · **Last updated:** YYYY-MM-DD
- **Goal:** One or two sentences describing the overall outcome.
- **Scope / Non-goals:** Brief boundaries (optional).

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — <Name> | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **0** | **0** | **0** | **0** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** `<ID>` — brief summary of current state or next recommended pick.
- **Resume context:** Key branch, open question, or exact next step for the next session.

---

## Phase 1 — <Name>

- [x] **P1-01** Example completed task — `done` (YYYY-MM-DD, PR #1 / `abc1234`)
  - Implemented in `path/to/file`; linked record: [work log](../work-logs/YYYY-MM-DD-example.md).
- [ ] **P1-02** Example partial task — `in-progress`
  - **Done so far:** Core algorithm implemented.
  - **Remaining:** Wire UI controls and add localization.
  - **Acceptance:** Unit tests pass and UI verified.
- [ ] **P1-03** Example pending task — `todo` · `depends: P1-02`
  - **Acceptance:** ...
- 🚫 ~~**P1-04** Example dropped task~~ — `cancelled` (YYYY-MM-DD): Superseded by simpler approach.
```

---

## Rules

1. **Never fabricate completion.** Only mark a task `done` after checking the code, test
   results, or git commit that actually implements it.
2. **Never delete cancelled tasks.** Preserve their ID, date, and reason.
3. **Keep counts honest.** Whenever any task status changes, update `updated:` and the
   `## Progress summary` table in the same edit.
4. **Stay concise.** Put deep design analysis in `docs/plans/` or `docs/adr/` and
   execution details in `docs/work-logs/`; keep `docs/tasks/` scannable and link out.
