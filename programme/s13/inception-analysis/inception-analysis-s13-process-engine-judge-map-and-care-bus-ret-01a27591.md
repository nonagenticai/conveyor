---
document_id: "01a27591-c49c-7715-9cc8-15f361f38434"
version: 1
title: "Inception Analysis — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-29)"
project: "S13"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:38:38.021882+00:00"
---

# Inception Analysis — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-29)
## Current state

The architecture work assigns S13 the execution model of the conveyor: define how a process of ordered steps replaces the n8n graph as the executor, how each step's output is judged against its SOP, how a run tree lets a coach or capability child start under one live root, how the care-bus carries step work while Postgres remains the record, and how the retained workflow engine serves as the tool-sequence executor without becoming a second process engine. The statement governs the retrospective…

The record's own issue register: S13-I1 — The record closed the project without a closure review or the lifecycle set; S13-I2 — v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built; S13-I3 — The judge's live call and the map's live-status source remain open questions.

## Reuse sources

The member is reworked from its authored pack: the SoAW, seven Phase A–D artefacts, charter, delivery contract, registers and Phase-G review already on this lane. Its product claims rest on the suites the review names (This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The packages it answers are named here. `closed_without_closure_review:S13` is resolved by the closure and closure-review outputs this pack…).

## Build vs reuse

Build nothing new: the retrospective records the capability the member already delivered and the governance rows it lacked (Steps are `agent`, `computed`, `gate` or `call`; there are no predicates, loop nodes or expression language, and a typed outcome is `continue`, `fail` or `retry`. One live root exists per card and one live child per (parent, step), with depth at most 3 and cascade cancel. The reject budget is the SO…). Reuse the slice plan, the acceptance manifest and the existing product tests; the rework writes the record, not a second implementation.

## Risks

- S13-R1 — The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path
- S13-R2 — The bus delivery proof is CI-only in this environment, so a local green cannot carry it
- S13-R3 — The laya request shape is unpinned until the first live call
