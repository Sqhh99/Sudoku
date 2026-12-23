---
date: 2026-12-23
type: adr
status: accepted
branch: feat-solver-profile
scope: [sudoku-solver, sudoku-app]
related:
  - ../plans/2026-12-23-solver-profile.md
  - ../work-logs/2026-12-23-solver-profile.md
---

# ADR-0002: Store the solver profile as differences in settings.txt

- **Date:** 2026-12-23
- **Status:** Accepted

## Context
The player can change the use, order, level and score of 93 techniques, four level ceilings and
seven search limits. This must be saved, exported, and survive new versions that add techniques.

## Decision
- The profile is stored in `settings.txt` as `solver.*` lines, and only where it differs from the
  defaults:
  ```text
  solver.order=FullHouse,HiddenSingle,…
  solver.technique.NakedPair=solve+list,hard,120
  solver.max_scores=800,1000,1600,1800
  solver.limit.fins=4
  solver.limit.als_overlap=true
  ```
- Techniques are named by their `Technique` variant (`Technique::code`). Renaming a variant
  therefore needs a migration.
- Unknown names and unreadable values are ignored. A technique missing from `solver.order` goes
  behind its predecessor in the default order.
- An exported settings file is the same text.

## Alternatives considered
- **All values, always:** later changes of a default would never reach players who changed nothing.
- **HoDoKu's `.hcfg` as our own format:** it addresses techniques by position in a Java array and
  needs the Java class to be understood. It is only read.
- **A separate file or JSON:** a second format and, for JSON, a new dependency for no gain.

## Consequences
- Files from older versions load unchanged. Older versions skip the new lines, but drop them the
  next time they save.
- If a default score changes in a later version, unchanged techniques follow it, changed ones do
  not.
