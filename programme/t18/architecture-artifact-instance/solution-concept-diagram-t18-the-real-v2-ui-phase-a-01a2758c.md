---
document_id: "01a2758c-c2e2-7408-a138-4c3b6cc68760"
version: 1
title: "Solution Concept Diagram — T18 The real V2 UI (Phase A)"
project: "T18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:10.343997+00:00"
---

# Solution Concept Diagram — T18 The real V2 UI (Phase A)

## Metadata

Type diagram; phase A; plateau psa; owner the T18 lane under the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b734-748a-b299-879ea19be681; tranche 4 id 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The diagram is a textual element/viewpoint set because the published artefact body is markdown; the live typed row enters through architecture.artifacts_create when the pack is published.

## Entries

Nine elements across the user, application, integration, service, data, reference, verification and measurement viewpoints. The client reaches one shell; the shell routes to screen modules; screens read by literal GET and write only through the action client into the registry; the registry owns the rows in Postgres. The design pack sits outside the production path as the reviewed reference, and two instruments close the loop: the Playwright specs are the browser gate and the coverage script measures the routes and specs the programme reports.

## Links

Derives from SPEC_V2 §10.5 (routes and shell), §10.4 (action registry) and §12 T18; docs/plans/T18-real-v2-ui.md §4 and §6; docs/plans/T18/architecture-design.md; docs/decisions/0013-real-v2-ui.md; and ADR 0009. Links apps/web/src/app.rs, apps/web/e2e, scripts/build-v2-coverage.py, acceptance/programme/T18.toml and issues #559, #562–#566, #629 and #630. The design pack is linked as reference only.

## Document

The document this diagram sits under is the T18 retrospective pack of 2026-11-24, published by scripts/rework-project.py. It is the Phase A concept for the delivery: one app, one shell, one registry, one browser gate and one measurement instrument, with the design pack deliberately outside the production path. The concept does not assert that every element is live: Tools and Architecture remain gates, and the T12 loop is not yet proved. Project id 01a20c80-b734-748a-b299-879ea19be681.
