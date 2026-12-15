# 0035 — CODING-DRILL: the live ladder probe decision record

**Status:** Accepted · Date: 2026-12-15
- **Project:** CODING-DRILL `01a266e5-f94a-7efa-ac45-bea03042b9b0` (active)
- **Scope:** the project's governing decision record (`project_decision_record:CODING-DRILL`) and
  its tranche placement (`project_in_unauthorised_tranche:CODING-DRILL`, #2487)
- **Owner decision:** 2026-12-15 — placed in tranche 14; one approved ADR per project

## Context

CODING-DRILL (`coding-drill`) is an active project of the conveyor buildout programme described
as "Live ladder proof: an agent provisions a repo in the coding tool. Throwaway probe." It had no
tranche declared and no approved decision row naming it, so the conformance audit reported
`project_in_unauthorised_tranche:CODING-DRILL` (P2) and
`project_decision_record:CODING-DRILL` (P2).

## Decision

CODING-DRILL is the live ladder-probe project for the coding tool: an agent provisions a
repository in the coding tool, as a throwaway probe. On 2026-12-15 the owner placed it in tranche
14 (`meta.tranche = 14`). It stays active in tranche 14 while the ladder proof runs and is
retired once the probe concludes. This ADR is the project's approved decision record and the row
carries its `project_id`.

## Alternatives considered

1. Archive or retire the project now — rejected: the ladder proof depends on a live probe row.
2. Place it in the closed tranche 13 — rejected: it is current work, not history, and the owner
   chose tranche 14.
3. Leave it unplaced — rejected: the register would keep reporting an active project outside an
   authorised tranche.

## Evidence

- Live project row `01a266e5-f94a-7efa-ac45-bea03042b9b0`: description, `meta.output_class = none`,
  status `active`.
- Owner decisions 2026-12-15: tranche 14 (placement); one approved ADR per project (#2487).

## Consequences

The two gaps close on the next audit of a fresh snapshot: `meta.tranche = 14` places the project
in the tranche whose review (continue) closes it as authorising, and this row names the project.
