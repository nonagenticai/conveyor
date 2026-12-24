---
document_id: "01a2758a-b7cb-7413-8726-e0d1e32d9360"
version: 1
title: "Inception Analysis — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:34:27.819370+00:00"
---

# Inception Analysis — S05 Board (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `closed` at version 7, track `v1`, ADM phase `G`, plateau `delivery`, tranche 4. Board delivery, the comment and membership stores, custom fields, webhooks, SSE, matrix moves, the export CLI and cursor projections. The v4 audit derives 13 open packages: closed_without_closure_review, std-delivery-acceptance-criteria-s05, std-delivery-definition-of-done-s05, std-delivery-definition-of-ready-s05, std-delivery-user-stories-s05, std-pmp-change-control-s05, std-pmp-project-baseline-s05, std-pmp-project-registers-s05, std-pmp-project-wbs-s05, std-togaf-architecture-artifact-s05, std-togaf-compliance-review-s05, std-togaf-delivery-contract-s05, std-togaf-phase-g-s05-g.

## Reuse sources

- `kanban/docs/openapi.json` 2.0.0-rc.4 (67 paths): Card, List, Board, Label, Comment, Task*, CustomField*, BoardMembership and Webhook field shapes.
- The live `kanban` schema inventory (33 tables): columns, FKs and indexes; never row data as evidence.
- `30-rm-planka-mcp-n8n.md` §2: the identity correction and the `{event,data,prevData,user}` envelope; event names and comma-separated `events`.
- `20-fr.md` cards, kanban, decompositions and projects: the board surface and the comment/member consolidation.
- `40-live-state.md`: 4 boards, 12 lists, 5 cards, 3 webhooks and 0 tasks; the live DB is a test-data warning, not evidence.
- S03 (the nine-base tables and `may_move`), S04 (ActionSpec derive, registry and served spec) and S02 (event, job, audit_event and SSE replay).

## Build vs reuse

Out of scope: attachments and card-level memberships (never a table, route or action), claims, assignee and stopwatch writes (S06), webhook delivery rows as actions (they are jobs), and the UI (S12). S05 must not create a second comment store, a second membership model or a second write path; the plan's traps fix the refusals. The Phase-G review records the level `compliant` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- S05-R1: The six gate properties have no recorded run, so the built claim is unproven — The Phase-G review, the delivery contract and the evidence Gap all record that at the 2026-11-24 snapshot no review records a run of the six plan section 7 properties: replay fidelity, one winner, 1k load, webhook shape, SSE and no second store. The project row is closed with meta.measured_status built, but built is a record claim, not a gate pass, and acceptance/programme/S05.toml has 17 checks whose closed-on-red state is the reason this rework exists. Until the properties run at a rework head, the re-close rests on the record set and the accepted P0 exception that carries the out-of-sequence close.
- S05-R2: The plan frontmatter says planned while the project meta says built — The project brief's Plan section and the evidence Gap both record that the slice plan frontmatter still reads status: planned and the project meta echoes meta.plan_status: planned although meta.measured_status is built. The Phase-G review judges the record set and does not reconcile the two, so a reader can take an unaccepted plan for an accepted one; the re-close rests on the acceptance record, not on the plan.
