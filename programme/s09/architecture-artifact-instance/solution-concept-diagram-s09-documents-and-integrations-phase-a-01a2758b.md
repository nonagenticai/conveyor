---
document_id: "01a2758b-62af-7137-8369-c2c527a00ec7"
version: 1
title: "Solution Concept Diagram — S09 Documents and integrations (Phase A)"
project: "S09"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:23.876249+00:00"
---

# Solution Concept Diagram — S09 Documents and integrations (Phase A)

## Metadata

Type diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d2d-71f1-a403-c9abe52c1888; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Fourteen rows: seven components (migration 0013, the store modules, the served surfaces, the integrations module, MinIO, strata_ingest and the declared externals) and seven edges (row to object key, the authorized byte stream, the KEK to secret row, ArtifactRef to trace_link, the guarded purge, the outbox row and the S03/S04 primitives).

## Links

Derives from the slice plan sections 5.1 to 5.7 and the build order in section 6; realizes the Phase A solution concept; reuses the S03 schema and the S04 registry. The strata_rag base-URL contract and the /query versus /api/query discrepancy remain stated risks rather than silent assumptions.

## Document

The artefact sits under the slice plan. Its executable counterparts are documents_roundtrip, documents_limits, secrets_never_revealed, externals_declared, reports_match_sql, repositories_crud and the served-spec lock; the plan gate in section 7 is its acceptance.
