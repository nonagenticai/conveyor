---
document_id: "01a2758c-cdd6-724a-a615-8696bc6d6e2e"
version: 1
title: "Business Capability Map — T18 The real V2 UI (Phase B)"
project: "T18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:11.733680+00:00"
---

# Business Capability Map — T18 The real V2 UI (Phase B)

## Metadata

Type diagram; phase B; plateau hld; owner the T18 lane under the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b734-748a-b299-879ea19be681; tranche 4 id 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The map is reconstructed from the route table, the e2e directory and the destination rows of docs/evidence/v2-coverage.json; its states are measured, and a stale coverage record is called out rather than smoothed.

## Entries

Nine capabilities. Portfolio and delivery, programme and benefits, organisation and release, procedures and authoring, improve and operations each have a real route and a present spec and are marked exists, with the caveat that the published coverage record predates some of those merges and still reports extend for Improve and Operations. Execution is partial because the run read model does not expose the executor kind, binding pin or tool ledger. Tools and Architecture are gates, not destinations. The T12 organisation loop is absent; it is the final acceptance and remains acceptance-blocked-by T12.

## Links

Derives from SPEC_V2 §10.5 and §12 T18, docs/plans/T18-real-v2-ui.md §§4–6 and 9, and docs/plans/T18/architecture-design.md. Measures apps/web/src/app.rs, apps/web/e2e/*.spec.ts and docs/evidence/v2-coverage.json. Links the owning issues #562–#566, #629 and #630 and the tranche-4 authorisation 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; the design pack remains the reviewed reference and is not a capability source.

## Document

The document this map sits under is the T18 retrospective pack of 2026-11-24, published by scripts/rework-project.py with acceptance/programme/T18.toml as the manifest. The map is the Phase B bridge from the Phase A requirements to the Phase C data and the Phase D standards: each capability names the destination, the owning slice and the evidence that exists or is missing, so the Phase-G review can judge the gap without re-measuring it. Project id 01a20c80-b734-748a-b299-879ea19be681.
