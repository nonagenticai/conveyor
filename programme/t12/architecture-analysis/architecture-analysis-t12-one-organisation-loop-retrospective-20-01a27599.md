---
document_id: "01a27599-95cb-753d-a56b-de5c9eafaaf0"
version: 1
title: "Architecture Analysis — T12 One organisation loop (retrospective, 2026-11-28)"
project: "T12"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:44:00.042471+00:00"
---

# Architecture Analysis — T12 One organisation loop (retrospective, 2026-11-28)

## Current state

The loop's seams are built at row level: the plan spine, PM family, organisation and decision rows, core domain, audit writer, runner evidence, call ledger and architecture capability all exist. Coaching, kata, development and lessons are partial: the seeded processes and some read halves exist, while the action families are the owning slices' work. The budget refusal is absent on the conveyor side; the observed refusal is the inference router's. The acceptance harness exists with twelve scenarios, merged as PR #670 (`64f3d6e`), and no new table, action, module or migration was introduced.

## Options considered

Four options were settled at inception. D1: drive the action registry through `conveyor_actions::invoke` rather than a black-box HTTP suite, accepting that the UI is not proved. D2: one ordered scenario per part on one seeded tenant with no loop table, so every transition is observable and a missing join is a finding. D3: derive budget at call grain from the ledger with a pinned price version rather than storing cost, which exposes the absent refusal instead of masking it. D4: keep the live halves as separate, visibly blocked tests that are not-run with #8, never skipped.

## Risks

The five analysis risks remain the architecture's risks: a blocker unmerged stops the harness compiling; the audit primitive is mistaken for coverage; the budget refusal is absent conveyor-side; the live halves wait on #8; and benefit attribution degrades to prose. Each has a named check in the acceptance criteria, and the closure review carries the four that are still open as open items rather than resolving them by assertion.

## Dependency map

T12 depends on every T slice (T0–T11, T13–T17) and P0, all of which are closed. Its P6/P7 live halves depend on the deployment slice #8 (S14), not #18. The tranche-13 authorisation belongs to #755's tranche-12 review, and production promotion belongs to #852. The benefit clause depends on the BCM's operational-area field and the two measurements in one row.
