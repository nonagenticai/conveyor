---
document_id: "01a2662d-1c5c-763b-b3d9-cc40600332f2"
version: 1
title: "B7 — cross-department sitting: agenda, position sheet and record template"
project: "PLATFORM"
unit: ""
category: "evidence"
published_at: "2026-12-11T18:09:02.293518+00:00"
---

# B7 — the cross-department sitting: agenda, position sheet and record template

## Claim

B7's post-transition measurement is one real cross-department sitting that records a position for
every required department; this document is its agenda, its position sheet and the shape of the
meeting record the post is measured from.

## Evidence

- The profile: B7 `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` — target: every tranche-4 cross-department
  decision has a meeting record with a position per required department; quorum-miss and
  commitment slippage are reported at the review.
- The transition `01a22618-9415-7b47-9945-fec119a57b23`: baseline 0 qualifying meetings
  (2026-11-24T23:59:59Z, the T19 live-gate drill excluded), enacted 2026-11-25 by the T19F live gate
  (12/12 at `2329d06fa`), post-measurement not yet taken.
- The instrument reads `meeting`, `meeting_agenda_item`, `meeting_attendance`, `meeting_position`,
  `approval_decision` and `project_dependency`; a metric reads rows and writes nothing.

### The agenda

1. The tranche-4 cross-department decisions still open on the programme register — one agenda item
   per decision, in register order.
2. For each item: the decision asked, the departments it binds, and the commitment sought.
3. Quorum check: every required department's seat present; a missing seat is a recorded
   quorum-miss, reported at the tranche review, never silently absorbed.

### The position sheet (one row per required department)

| Department (seat) | Position: support / oppose / abstain | Conditions or commitment | Named delegate |
|---|---|---|---|
| _filled at the sitting_ | | | |

The required departments are the ones each decision's dependency set names; the sheet is filled
from `project_dependency` for the agenda items and completed at the sitting, never before.

### The meeting record

- One `meeting` row with its date and the programme;
- one `meeting_agenda_item` per decision;
- one `meeting_attendance` per seat;
- one `meeting_position` per required department per item — the row the post counts.

## Verification

Hold the sitting; record the meeting, the agenda items, the attendance and one position per
required department per item. Then take the post: `benefits.measure` with
`kind: post`, `actual_value` = the number of qualifying meetings, and
`benefits.transition_upsert` with `post_measured_at`; read both back with `benefits.get` and
`benefits.transition_list`. Realisation follows only where the post meets the target.

## Links

- B7 profile: `01a20c80-c0c3-7788-9cc2-bb18a102a2f7`.
- Transition: `01a22618-9415-7b47-9945-fec119a57b23`.
- The T19F live gate: `docs/evidence/t19f/live-gate-check.txt` (12/12, `2329d06fa`).
- The transition evidence: `docs/evidence/benefits/u6-transition.md`.

## Gap

The sitting has no date: the owner's 2026-12-04 decision is that progress determines it. Until it
is held, the post stays unmeasured and B7 is not realised; the agenda and the sheet above are the
preparation, not the evidence.
