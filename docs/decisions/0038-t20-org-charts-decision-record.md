# 0038 — T20: the org charts and chain-of-command decision record

**Status:** Accepted · Date: 2026-12-15
- **Project:** T20 `01a249bc-6380-7de8-bf09-8367397aa880` (active, tranche 10)
- **Scope:** the project's governing decision record (`project_decision_record:T20`, #2487)
- **Owner decision:** 2026-12-15 — one approved ADR per project

## Context

T20 is the SPEC_V2 slice "org charts, the chain of command and the RACI" (SPEC_V2 §12), active
in tranche 10 (closed) with plan `docs/plans/T20-org-charts-and-chain-of-command.md`. Its
recorded gate fixes how a chart renders from the one position graph, how a seat resolves `accept`
to the lowest ancestor holding it, and the refusal codes (`no_authority_in_chain`,
`accountable_exists`, `dual_control_same_holder`). No approved decision row named the project, so
the conformance audit reported `project_decision_record:T20` (P2).

## Decision

T20 delivers the org-chart and chain-of-command slice of SPEC_V2 §12 under its recorded plan and
gate, in tranche 10. Its declared gate stands unchanged. This ADR is the project's approved
decision record and the row carries its `project_id`.

## Alternatives considered

1. Fold T20 into the T9/T10 governance slices — rejected: T20 has its own plan, gate and
   declared dependency set.
2. Re-scope or relax the gate — rejected: no owner direction changes it and the gate is the
   slice's acceptance.
3. Leave the decision record absent — rejected: the owner chose an approved ADR per project.

## Evidence

- Live project row `01a249bc-6380-7de8-bf09-8367397aa880`: description, `meta.adm_phase = G`,
  `meta.gate`, `meta.depends_on` (T0, T1, T2, T9, T10, T19, P0), `meta.expected_outputs`.
- `docs/SPEC_V2.md` §12; `docs/plans/T20-org-charts-and-chain-of-command.md`.
- Owner decision 2026-12-15: one approved ADR per project (#2487).

## Consequences

The `project_decision_record:T20` gap closes on the next audit of a fresh snapshot.
