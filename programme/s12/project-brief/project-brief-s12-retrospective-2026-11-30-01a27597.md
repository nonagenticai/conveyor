---
document_id: "01a27597-ec6d-7537-ab7b-c11c081e8594"
version: 1
title: "Project Brief — S12 (retrospective, 2026-11-30)"
project: "S12"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:42:07.513144+00:00"
---

# Project brief

## Outcome

One web app over the conveyor's served actions: 22 declared screens with honest states, a single action client and a suite that runs the real binary. The outcome is true of the shipped app, and the gate's state half is met at `9ef678e0f` by #965's repair.
## Boundary

In scope: the shell, the 22 screens, the action client, the SSE subscriptions and the suite. Out of scope: the workflow editor (S13), the V2 destinations (T18), the cutover (S14) and the read models (their declaring slices). The app owns no table, action or event.
## Reuse sources

The served action registry, the read models of S05–S20, the approval primitive, the signed parity contract and the OIDC helper. Each is named in the requirements and data catalogs; the app reuses them rather than forking a read or write path.
## Inception units

The S12 slice plan with its screen table and gate. No separate inception directory exists for S12, so the project brief and inception analysis are authored from the plan's sections and the record, and this output is the brief the close gate reads.
## Dependencies

S12 needs S01, S02, S04, S05–S11, S17 and S18; every one is built. The cutover is S14's and reuses the suite. No dependency is open construction, and the gate work depends on no other unit.
## Acceptance

The plan's gate: every spec asserts empty, error and happy, and the coverage table has no orphan. Both halves are met — the coverage half by the signed parity contract, the state half at `9ef678e0f` — and the closure review is authored in this pack.
## Capabilities

The web app capability covers boards and work, authoring, operations and measurement, with one app and one cutover. No other capability may fork the screen set or the action client.
## Plan

`docs/plans/slices/S12-ui-buildout.md` with its 22-row screen table, its build order and its gate. The tranche plan places S12 in tranche 10 with T5; the authorisation is the tranche review's act.
