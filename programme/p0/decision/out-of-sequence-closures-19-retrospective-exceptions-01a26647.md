---
document_id: "01a26647-ed52-7442-8dc3-9ba0b1b6610a"
version: 1
title: "Out-of-sequence closures — 19 retrospective exceptions"
project: "P0"
unit: "#511"
category: "decision"
published_at: "2026-12-11T18:15:53.430376+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Out-of-sequence closures — 19 retrospective exceptions

## Context

Nineteen projects were recorded `closed` in tranches 1–8 while every one of those tranches still reads `planned` and holds no authorisation. The tranche-0 review authorised tranche 1 in its decision, but the live tranche row was never updated, so the whole sequence from tranche 1 onward lacks the authorisation its projects were delivered under. The closure dates are not separately recorded; the table names the last recorded update at snapshot `a33e656` and does not invent a closure date.

## Decision

The delegate accepts the 19 closures as **retrospective exceptions**, not as conformant history:

- the projects stay in their tranches; no row is moved and no closure is rewritten;
- each is reworked in its tranche's batch and re-closed through the gates when its acceptance is green;
- the tranche is authorised from the existing tranche-0 `continue` review as a repair, and tranches 2–13 are authorised only by their own end-of-tranche reviews;
- the exception carries no waiver: it records what happened and the control that prevents recurrence.

| Project | Tranche | Last recorded update | Benefit impact |
|---|---:|---|---|
| S03 | 2 | 2026-11-16 | none linked |
| S05 | 4 | 2026-11-16 | none linked |
| S06b | 6 | 2026-11-16 | none linked |
| S06c | 7 | 2026-11-16 | none linked |
| S06d | 8 | 2026-11-16 | none linked |
| S07 | 4 | 2026-11-16 | none linked |
| S08 | 5 | 2026-11-16 | none linked |
| S09 | 4 | 2026-11-18 | none linked |
| S10 | 6 | 2026-11-16 | none linked |
| S11 | 6 | 2026-11-16 | none linked |
| S16 | 7 | 2026-11-19 | none linked |
| T1 | 1 | 2026-11-17 | none linked |
| T10 | 4 | 2026-11-19 | none linked |
| T13 | 3 | 2026-11-19 | B2 |
| T14 | 4 | 2026-11-20 | none linked |
| T2 | 2 | 2026-11-18 | none linked |
| T3 | 3 | 2026-11-18 | none linked |
| T4 | 4 | 2026-11-19 | none linked |
| T9 | 4 | 2026-11-19 | none linked |

## Consequences

- `project_in_unauthorised_tranche` remains a P0 in the register until each project's rework batch removes it by fixing the record; it is never cleared by moving rows or lowering the rule.
- The control is the tranche gate: from U4 a project cannot close outside an authorised tranche, the close gate requires the declared closure outputs and an approved closure review, and the conformance audit runs strict at every batch.
- The 19 are the first entries in the burn-down ledger's rework disposition; none is waived.

## Evidence

- `docs/design/data/programme.json` at `a33e656` (status, tranche, last update).
- `msp.json`: 14 tranches, tranche 0 `closed`, tranches 1–13 `planned`, one `continue` review.
- `docs/evidence/conformance-gap-register.json`: `project_in_unauthorised_tranche` entries.
