# 0036 — M0: the merqi programme-registration decision record

**Status:** Accepted · Date: 2026-12-15
- **Project:** M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active, tranche 14)
- **Scope:** the project's governing decision record (`project_decision_record:M0`) and its
  tranche authorisation (`project_in_unauthorised_tranche:M0`, #2487)
- **Owner decision:** 2026-12-15 — tranche 14 review decision continue; one approved ADR per project

## Context

M0 is the "Programme registration — merqi consolidation increment" project, active in tranche 14
with plan `docs/plans/merqi/M0-programme-registration.md`. Its recorded gate is that the
definition set is published and adopted at the tranche-14 review, and that no M1–M7 unit is
claimed before it. Tranche 14 was `planned` (never reviewed or authorised) and the project had
no approved decision row, so the conformance audit reported `project_in_unauthorised_tranche:M0`
(P1) and `project_decision_record:M0` (P2).

## Decision

M0 is the merqi consolidation increment's programme-registration project and remains active in
tranche 14; its definition set gates every M1–M7 unit. On 2026-12-15 the owner decided the
tranche-14 end-of-tranche review is **continue**: the review closes tranche 14 with a recorded
review and authorises tranche 15. This ADR is the project's approved decision record and the row
carries its `project_id`.

## Alternatives considered

1. Pause M0 until its definition set is adopted — rejected: the tranche review records the
   authorising decision now and M0's own gate still holds M1–M7.
2. Withdraw or archive M0 — rejected: the merqi increment depends on its registration.
3. Place M0 in an already-closed tranche — rejected as history rather than a decision.

## Evidence

- Live project row `01a249bc-6ac5-7a1d-afc3-1dca46207ebf`: plan path, `meta.adm_phase =
  Preliminary`, `meta.gate`, `meta.expected_outputs`, `meta.tranche = 14`, status `active`.
- Owner decisions 2026-12-15: tranche 14 review continue; one approved ADR per project (#2487).

## Consequences

The tranche-14 review closes the P1 `project_in_unauthorised_tranche:M0` gap (tranche 14 is
closed, an authorising state) and this row closes the decision-record gap; the tranche-15 state
becomes authorised with the review as its authorisation link.
