---
document_id: "01a27597-d1f6-7372-a8d8-73e204cd1242"
version: 1
title: "Acceptance Criteria — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:41:57.878020+00:00"
---

# Acceptance criteria

## Scenarios

```gherkin
@verify=s12-a1
Scenario: the 22 declared screens exist as routes with their screen modules and spec files
  Given the S12 plan's §5 table of 22 screen rows
  When the web app is built
  Then every row has a route and a screen module, and 22 distinct screen specs cover the rows (screen 16 has its own eval-run.spec.ts)

@verify=s12-a2
Scenario: every screen spec asserts its empty, error and happy state
  Given the 22 screen specs at 9ef678e0f
  When each spec is read for assertions
  Then it asserts an empty state, an error or rendered refusal, and its happy path

@verify=s12-a3
Scenario: the coverage table has no orphan
  Given the parity contract and its native map
  When `check-parity.py --require-native` runs
  Then the contract is signed and every parity row has a native owner

@verify=s12-a4
Scenario: writes go through the action invocation path
  Given the app's action client
  When a screen writes
  Then the write is an action invocation and no screen calls the API directly

@verify=s12-a5
Scenario: the suite runs on the real binary against a seeded database
  Given the Playwright configuration and the seeded database
  When the suite runs
  Then it drives the real binary and no test is skipped to make the gate green
```
## Verify commands

A1: the plan's §5 table and `ls apps/web/e2e/*.spec.ts` (52 files at `9ef678e0f`; 22 screen specs). A2: the per-spec table read from the test bodies at `9ef678e0f` (the audit begun in #965). A3: `python3 scripts/check-parity.py --require-native`. A4: `apps/web/src/api.rs` and the specs' request assertions. A5: `apps/web/playwright.config.ts`.
## Results

| Criterion | Result at `9ef678e0f` | Date | Commit | Status |
|---|---|---|---|---|
| A1 | 22 routes; 52 spec files, 22 distinct screen specs, screen 16's `eval-run.spec.ts` included | 2026-11-28 | `9ef678e0f` | met |
| A2 | every previously deficient spec asserts its empty, error or refusal and happy states; screen 16 has its dedicated spec | 2026-11-28 | `9ef678e0f` | met |
| A3 | `parity: OK: 2d7b93c56a07 signed, 1300 rows (used 218, rare 295, unused 543, dropped 244); native map present` | 2026-11-28 | `ea03b188a` | met |
| A4 | the action client in `apps/web/src/api.rs` is the only write path | 2026-11-28 | `ea03b188a` | met |
| A5 | `apps/web/playwright.config.ts` drives the real binary against a seeded database; the four dev-auth-gated empty tests run in the gate's own mode | 2026-11-28 | `9ef678e0f` | met |
## Status

Met: A1–A5. A2, the gate, is met at `9ef678e0f` by #965 (PR #973); the project's gate is therefore met, and this pack carries the closure and its review. The record's two closure packages clear at the factory's steps 3, 8 and 11.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #6 — S12 — finish the UI: remaining screens and measurement
  - #26 — S12: measurement UI — eval report, paging, benchmark arms
  - #27 — S12: eval report and sign-off screens with their specs
  - #28 — S12: hillclimb and inference-usage screens with their specs
  - #32 — publish the SPEC_V2 studio design pack at conveyor.nonagentic.ai/design
  - … and 13 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b59-6812-77ee-bcb6-8bd0bb69d0e7.html`.
