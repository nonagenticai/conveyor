# 0037 — M2: the full capability design decision record

**Status:** Accepted · Date: 2026-12-15
- **Project:** M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused, tranche 14)
- **Scope:** the project's governing decision record (`project_decision_record:M2`, #2487)
- **Owner decision:** 2026-12-15 — one approved ADR per project

## Context

M2 is the "Full capability design — content workspace and fabric orchestration" project, paused
in tranche 14 with plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md` and ADM phase A.
It declares a typed dependency on M0 (`needs`). No approved decision row named the project, so
the conformance audit reported `project_decision_record:M2` (P2).

## Decision

M2 remains paused in tranche 14 pending M0's gate (the definition set published and adopted at
the tranche-14 review), and resumes under tranche 14 after M0. This ADR is the project's approved
decision record and the row carries its `project_id`.

## Alternatives considered

1. Resume M2 now — rejected: its design depends on M0's adopted definition set.
2. Move M2 to another tranche — rejected: the dependency on M0 fixes the ordering, not the
   tranche number.
3. Archive M2 — rejected: the capability design is paused, not retired.

## Evidence

- Live project row `01a260f9-567f-7bf9-a803-d62df315f434`: plan path, `meta.adm_phase = A`,
  `meta.depends_on = [{needs: M0}]`, `meta.tranche = 14`, status `paused`.
- Owner decision 2026-12-15: one approved ADR per project (#2487).

## Consequences

The `project_decision_record:M2` gap closes on the next audit of a fresh snapshot; the paused
project stays inside tranche 14.
