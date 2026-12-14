---
name: project-records
description: Write and maintain permanent full-lifecycle project documentation records under `docs/` — plans before non-trivial work, work logs after substantive changes, code-review archives, PR records before opening pull requests, ADRs for architectural decisions, investigations for non-obvious bug/soundness analyses, and benchmark reports for performance or large-scale verification changes. Project-agnostic; reads repo-specific verification commands and checklists from `AGENTS.md` / `CLAUDE.md`.
---

# Project Records

This skill defines a project-agnostic, full-lifecycle documentation system under `docs/`.
Permanent records are mandatory when their trigger applies: decisions, trade-offs, and
verification results that live only in chat vanish when the session ends.

## Project-specific configuration

This skill intentionally contains **no project-specific build commands, file paths, or
release checklists** so it can be reused across repositories.

Before writing a record, check the repository root for:
1. **`AGENTS.md`** or **`CLAUDE.md`** — read the `Project records` / `Mandatory records`
   section (if present) for project-specific verification commands, PR checklist items,
   compatibility checks, and exemption rules.
2. **`.github/pull_request_template.md`** (if present) — match its sections and checklist
   items in PR records.
3. **`CONTRIBUTING.md`** (if present) — follow any AI-disclosure or issue-linking rules.

If none of those files define project-specific overrides, use the defaults below.

---

## Record catalogue

### Core records (mandatory on trigger)

| Record | Trigger | Path pattern | Default status flow |
| --- | --- | --- | --- |
| **Plan** | Before non-trivial, cross-module, architectural, or approval-gated changes | `docs/plans/YYYY-MM-DD-<topic>.md` | `draft` → `approved` → `completed` \| `superseded` |
| **Work log** | After any request that makes substantive file changes | `docs/work-logs/YYYY-MM-DD-<topic>.md` | `in-progress` → `done` |
| **Code review** | After reviewing code, whether or not fixes are applied | `docs/code-reviews/YYYY-MM-DD-<topic>.md` | `open` → `partially-resolved` → `resolved` |
| **PR record** | Before opening a pull request (also used as the PR body) | `docs/pull-requests/YYYY-MM-DD-<branch-topic>.md` | `draft` → `ready` → `merged` \| `closed` |

### Conditional records (mandatory when the condition applies)

| Record | Trigger | Path pattern | Default status flow |
| --- | --- | --- | --- |
| **ADR** | Hard-to-reverse architectural, data-format, or cross-cutting design decisions | `docs/adr/NNNN-<decision>.md` | `proposed` → `accepted` → `superseded` \| `deprecated` |
| **Investigation** | Non-obvious bug investigations, root-cause analyses, or correctness/soundness regressions | `docs/investigations/YYYY-MM-DD-<topic>.md` | `investigating` → `resolved` \| `mitigated` |
| **Benchmark** | Performance optimization, heavy algorithmic additions, or large-scale correctness runs | `docs/benchmarks/YYYY-MM-DD-<topic>.md` | `recorded` |

### Lifecycle flow

```text
Plan / ADR  ──▶  Work log  ◀──▶  Code review  ──▶  PR record
                    ▲
                    └── Investigation / Benchmark (when applicable)
```

---

## Universal rules

1. **Language.** Write all records in **English**. Quote the user's request **verbatim**
   in whatever language they wrote it — do not translate or paraphrase the quote.
2. **Naming & dates.**
   - Use `YYYY-MM-DD-<topic>.md` with a short kebab-case slug (except ADRs, which use
     zero-padded sequential numbering: `0001-<decision>.md`).
   - Always use the real current date and write dates **absolutely** (`2026-12-14`, never
     "today", "yesterday", or "last week").
3. **YAML frontmatter.** Start every record with a short frontmatter block so files are
   easy to filter and grep by type, status, branch, or module scope:
   ```yaml
   ---
   date: YYYY-MM-DD
   type: plan | work-log | code-review | pull-request | adr | investigation | benchmark
   status: <status from table above>
   branch: <git-branch>
   scope: [<crate-or-module>, ...]
   related:
     - ../plans/YYYY-MM-DD-<topic>.md
   ---
   ```
   Omit empty `related` entries or leave `related: []`. Keep frontmatter concise.
4. **Cross-linking.** Link all records belonging to the same piece of work using
   repo-relative links (`../work-logs/...`, `../adr/...`) so links resolve both locally
   and on GitHub.
5. **Honest verification (non-negotiable).**
   - **Never tick a verification checkbox for a command you did not run.** Leave it
     unchecked and state plainly why (environment limitation, not applicable, pending
     maintainer run, etc.).
   - Always state verification status explicitly, including `"not built, not tested"`
     when nothing was executed.
6. **Record scope boundaries.** State what was **not** done, **not** tested, or
   **deliberately left out** as carefully as what was done. Future readers can inspect
   the git diff for what changed, but cannot reconstruct omitted scope.
7. **Update in place when state changes.** When a plan completes, a review finding is
   fixed, or an ADR is superseded, update the existing record's status/table in place
   rather than creating duplicate files for the same artifact.
8. **AI disclosure.** When required by `AGENTS.md`, `CLAUDE.md`, or `CONTRIBUTING.md`,
   fill in AI-assistance disclosure honestly (which parts were AI-generated and how they
   were verified).

---

## 1. Plan — `docs/plans/YYYY-MM-DD-<topic>.md`

Written **before** implementing a non-trivial feature, cross-module refactor, new data
structure, or any task that benefits from alignment before editing code. Skip for small,
self-contained fixes that go straight into a work log.

```markdown
---
date: YYYY-MM-DD
type: plan
status: draft
branch: <branch>
scope: [<module>]
related: []
---

# Plan: <concise title>

## 1. Context & Goal
Why this change is needed and what success looks like.

## 2. Non-goals
What is explicitly out of scope for this task.

## 3. Approach & Alternatives
Chosen design, key data structures / API changes, and why alternatives were rejected.
(If this introduces a long-lived architectural commitment, also write an ADR.)

## 4. Implementation steps
1. Step one (files/modules affected)
2. Step two
3. ...

## 5. Risks & Compatibility
Migrations, persisted-file/schema compatibility, performance impact, or rollback notes.

## 6. Verification plan
Exact commands, tests, or manual checks required before marking complete.
```

---

## 2. Work log — `docs/work-logs/YYYY-MM-DD-<topic>.md`

Written after any request that makes **substantive** file changes, capturing the
request → plan → change → verification cycle.

### Anti-noise & grouping rules
- **Exemptions:** Pure typo fixes, single-line formatting tweaks, or trivial comment
  edits do **not** require a standalone work log unless the user asks for one (or
  project rules override this).
- **Same-task appending:** When follow-up requests continue the same feature or branch
  topic, **append a new `## Follow-up (YYYY-MM-DD)` section** to the existing work log
  instead of creating fragmented files for every small iteration. Start a new file only
  when switching to a distinct topic.

```markdown
---
date: YYYY-MM-DD
type: work-log
status: done
branch: <branch>
scope: [<module>]
related:
  - ../plans/YYYY-MM-DD-<topic>.md
---

# Work log: <one-line topic>

- **Date:** YYYY-MM-DD
- **Branch:** `<branch>` (base: `<base-sha>`)
- **Commits:** `<sha1>`, `<sha2>` *(or `uncommitted` if not yet committed)*
- **Related:** links to plan / ADR / review / investigation / benchmark / PR, if any

## 1. Request
> <The user's request, quoted verbatim in its original language>

Brief 1–2 sentence summary of what was asked for and any assumptions made.

## 2. Plan
Ordered steps actually carried out (or link to `../plans/...` and note any deviations).

## 3. Files changed
| File | Change & Rationale | Addresses |
| --- | --- | --- |
| `path/to/file` | Why it changed, not only what changed | Plan step / review finding # / bug |

*(The `Addresses` column may be omitted for simple single-purpose changes.)*

## 4. Verification
- [ ] `<command 1>` — pass / fail / not run (reason)
- [ ] `<command 2>` — pass / fail / not run (reason)

Plain prose summary of what was verified and what was not.

## 5. Open items
Unfinished work, known limitations, or follow-ups deliberately deferred.
```

---

## 3. Code review — `docs/code-reviews/YYYY-MM-DD-<topic>.md`

Written after reviewing code, whether or not any findings are fixed immediately.

### Severity & status conventions
- **Severity:** `Critical` (correctness/soundness/data loss/security) · `High` (likely
  bug or major regression) · `Medium` (edge-case bug, maintainability, or notable perf
  issue) · `Low` (minor polish) · `Nit` (style/naming suggestion).
- **Status values:**
  - `❌ No — open`
  - `✅ Yes — YYYY-MM-DD` (include commit SHA if committed)
  - `⏭️ Won't fix — <brief reason>`
  - `⏳ Deferred — <link or reason>`

```markdown
---
date: YYYY-MM-DD
type: code-review
status: open
branch: <branch>
scope: [<module>]
related:
  - ../work-logs/YYYY-MM-DD-<topic>.md
---

# <Title> Code Review

- **Date:** YYYY-MM-DD
- **Reviewed at commit:** `<sha>` (`<branch>`)
- **Scope:** What was inspected and how (source reading, call-path tracing, running tests/app)
- **Not covered:** Areas deliberately skipped or unverifiable

## Status summary
One concise paragraph summarizing overall risk and resolution status, followed by the table.

| # | Finding | Category | Severity | Status |
| --- | --- | --- | --- | --- |
| 1 | ... | Correctness / Perf / UX / Maintainability | High | ❌ No — open |

## 1. <Finding title>
**Location:** `path/to/file:line` · **Severity:** High · **Status:** ❌ No — open

What is wrong, the concrete execution path that reaches it, and how reachable it really
is (state reachability honestly rather than inflating severity).

**Fix.** *(Added in place once resolved: describe what actually changed and which
regression test covers it.)*

## Verified correct — do not "fix" these
Subtle invariants or code paths that look suspicious at first glance but are actually
correct, documented here so future contributors do not break them.
```

Keep line numbers as they were at the reviewed commit (recorded in the header). Update
finding statuses and `**Fix.**` paragraphs **in place** as issues are resolved — do not
create a second archive for the same review.

---

## 4. PR record — `docs/pull-requests/YYYY-MM-DD-<branch-topic>.md`

Written **before** opening a pull request and used verbatim as the PR body.

If the repository has `.github/pull_request_template.md`, follow its sections and
checklists exactly. Otherwise, use the template below and merge in any project-specific
checklist items from `AGENTS.md` / `CLAUDE.md`.

```markdown
---
date: YYYY-MM-DD
type: pull-request
status: ready
branch: <branch>
scope: [<module>]
related:
  - ../work-logs/YYYY-MM-DD-<topic>.md
---

# PR: <title>

- **Date:** YYYY-MM-DD
- **Branch:** `<branch>` → `<target-branch>` (base: `<base-sha>`)
- **Related records:** links to plan / work log / code review / ADR / benchmark

## Related
Issue/Discussion reference (e.g., `Related to #123` — follow repo rules on auto-closing
keywords) or a concise description of the problem solved.

## What changed
User-visible and developer-visible behavior changes. Do not just paste a file list.

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
Breaking changes, persisted data/config migrations, or rollback notes (or `None`).

## How it was tested
- [ ] <project test command>
- [ ] <project lint/format command>
- [ ] <manual or visual verification of affected flows>

Leave any unrun box unchecked and state why, and who needs to run it before merge.

## Checklist
- [ ] Verified scope boundaries and open items are documented
- [ ] Project-specific checks from `AGENTS.md` / `CLAUDE.md` (i18n, UI snapshots, etc.)
- [ ] AI disclosure: No / Yes (state which parts and how they were verified)
```

Keep the PR body and this file aligned.

---

## 5. ADR — `docs/adr/NNNN-<decision>.md`

Written when making an architectural, data-format, dependency, or cross-cutting design
decision that will be costly to reverse or non-obvious to future readers.

Number sequentially (`0001-...`, `0002-...`). Never delete an accepted ADR; if a decision
changes later, write a new ADR that sets `Supersedes: NNNN` and update the old ADR's
status to `superseded`.

```markdown
---
date: YYYY-MM-DD
type: adr
status: accepted
branch: <branch>
scope: [<module>]
related: []
---

# ADR-NNNN: <Short decision title>

- **Date:** YYYY-MM-DD
- **Status:** Proposed | Accepted | Superseded by [ADR-MMMM](./MMMM-....md) | Deprecated

## Context
The technical or product forces, constraints, and requirements motivating this decision.

## Decision
The choice made, stated clearly and concretely.

## Alternatives considered
Brief summary of rejected options and why they were not chosen.

## Consequences
Positive outcomes, trade-offs, and maintenance obligations introduced by this decision.
```

---

## 6. Investigation — `docs/investigations/YYYY-MM-DD-<topic>.md`

Written when diagnosing a non-obvious bug, race condition, platform quirk, or
correctness/soundness failure where the root cause was not immediately clear.

```markdown
---
date: YYYY-MM-DD
type: investigation
status: resolved
branch: <branch>
scope: [<module>]
related:
  - ../work-logs/YYYY-MM-DD-<topic>.md
---

# Investigation: <concise symptom or bug title>

- **Date:** YYYY-MM-DD
- **Observed at commit:** `<sha>`
- **Fixed in commit:** `<sha>` *(or `open`)*

## 1. Symptom & Minimal Reproduction
Exact inputs, environment, and steps (or fixture/seed) that reproduce the issue.

## 2. Diagnostic trail
Hypotheses tested, evidence gathered, and dead ends ruled out (so nobody repeats them).

## 3. Root cause
The exact mechanism causing the failure, citing `file:line`.

## 4. Resolution & Prevention
What fixed it, the regression test added to prevent recurrence, and any invariant or
guardrail introduced.
```

---

## 7. Benchmark / Verification Report — `docs/benchmarks/YYYY-MM-DD-<topic>.md`

Written when adding expensive algorithms, optimizing hot paths, or running large-scale
correctness/fuzz/validity suites whose numbers matter for future comparison.

```markdown
---
date: YYYY-MM-DD
type: benchmark
status: recorded
branch: <branch>
scope: [<module>]
related:
  - ../work-logs/YYYY-MM-DD-<topic>.md
---

# Benchmark: <concise topic>

- **Date:** YYYY-MM-DD
- **Commit:** `<sha>` (`<branch>`) vs. baseline `<base-sha>`
- **Environment:** OS, CPU, toolchain version, build profile (`--release` / `--debug`)

## 1. Goal & Methodology
What was measured, exact commands run, sample size / dataset, and any caveats.

## 2. Results
| Metric | Baseline | After | Delta |
| --- | ---: | ---: | ---: |
| ... | ... | ... | ... |

## 3. Analysis & Takeaways
What improved, what regressed, and whether the trade-off is acceptable.
```

---

## Extending this skill

To add a new record type:
1. Define its **trigger**, **`docs/<dir>/` path pattern**, and **status flow** in the
   catalogue table above.
2. Add a numbered section with a concise template (including YAML frontmatter).
3. Register the trigger in the repository's `AGENTS.md` / `CLAUDE.md` if it should be
   discovered without loading this skill first.
