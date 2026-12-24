---
document_id: "01a2757b-e8ee-73dd-aca9-637027469c7a"
version: 1
title: "T12 — One organisation loop"
project: "T12"
unit: "T12"
category: "project-brief"
published_at: "2026-12-14T17:02:12.518549+00:00"
---

# T12 — One organisation loop (retrospective projection, 2026-11-28)

## Outcome

One tenant runs request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson, audited and within budget.

## Boundary

In scope: the end-to-end acceptance harness, one test-crate family under `apps/server/tests/` that drives the registered actions through every loop stage and asserts the audit row, the budget refusal and the benefit attribution. Out of scope: any production table, action, module or migration; a loop aggregate; a second audit writer; an implementation of any stage inside the test; an HTTP client that bypasses the action registry.

## Reuse sources

`crates/store/src/audit.rs:177` (the one audit writer); `migrations/0044_plan_spine.sql:28` and `crates/actions/src/spine/mod.rs:1889` (WBS, baselines, benefits); `migrations/0046_decision_ladder.sql:17` (the decision shape); `crates/actions/src/pm/mod.rs:256` (the PM family); `crates/actions/src/board/pull.rs:149` (coach wiring); `migrations/0041_runner.sql:21` (run evidence); `migrations/0024_s16_inference_audit.sql:10` (the call ledger); `crates/store/src/eval/runs.rs:2` and `migrations/0034_s18_kata_arm.sql:17` (held-out instruments); `apps/server/tests/organisation_gate.rs:1` (the fixture pattern).

## Inception units

`docs/plans/inception/T12/01-inception-analysis.md` (live `01a1ee5f-b75b-76ee-93f3-62903c1661ba`, published 2026-11-21) and `02-architecture-design.md` (live `01a1ee5f-c33a-70bd-8cb2-a8ca3b379634`, published 2026-11-21). Both are published; the inception gate is met.

## Dependencies

Every T slice (T0–T11, T13–T17) and P0, all closed. The live halves of P6 and P7 wait on the deployment slice #8 (S14), not #18. The tranche-13 authorisation is #755's; promotion is #852's.

## Acceptance

The gate: one tenant runs the whole loop audited and within budget, with one benefit baselined before its transition and measured after. Verify: `apps/server/tests/organisation_loop.rs` (12 scenarios) and the deployment probe at tag `sha-64f3d6e`. The acceptance is open on four items, all stated in the evidence and the closure review.

## Capabilities

`program_management` — owns the loop's acceptance; no slice may fork the harness. Enabling for B1 (auditable decisions) and B6 (predictable delivery).

## Plan

`docs/SPEC_V2.md` §12 row T12 and §9.4. Delivery unit #88 (closed); harness merged as PR #670. Target tranche 13 — planned; authorised only by the tranche-12 review that #755 records.
