---
document_id: "01a2758a-eea5-747a-8a41-47872d4db875"
version: 1
title: "Solution Concept Diagram — S07 Requirements and search (Phase A)"
project: "S07"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:45.807684+00:00"
---

# Solution Concept Diagram — S07 Requirements and search (Phase A)

## Metadata

Type diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d2c-7322-b2f9-4dd041153894; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Eleven elements. The write path runs action, store, asset plus revision, then outbox in one transaction; quality scoring hangs off commit as a job and writes only its evaluation rows; search reads three GIN-backed arms; trace_links and project_requests use the same action surface. The eval harness sits beside the search module and measures it against baselines rather than against itself.

## Links

Derives from the slice plan §5 and the deliverable list in the plan header; realizes the Phase A solution concept; reuses S03's schema, S04's registry and S02's migrate, event and job rather than adding parallel machinery.

## Document

The artefact sits under the slice plan and the delivery contract; the components are the files listed in the plan's deliverable block, and the project's published evidence page is 01a1e687-4d95-70a0-8cf9-a624a30dcb36.
