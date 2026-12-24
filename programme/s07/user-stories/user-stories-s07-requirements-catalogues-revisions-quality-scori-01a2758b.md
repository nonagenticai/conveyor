---
document_id: "01a2758b-15f4-75b3-9763-5d0dbeffbf1f"
version: 1
title: "User stories — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:34:49.825272+00:00"
---

# User stories — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation and the retrospective re-close decision (engagement: decide); SRO — accountable for S07's delivery outcome and its record (engagement: accountable); Programme architect (conveyor-e2e) — authors the plan, the artefacts, the contract and this retrospective pack (engagement: responsible); Architecture Board — approves the artefact set, the delivery contract and the Phase-G review (engagement: approve); S03 owner — owns governed_asset, revision, catalogue_entry, trace_link and the fixed kind vocabulary S07 builds on (engagement: consulted). The live row is `closed` at version 7; the instrument each story is proved through is `acceptance/programme/S07.toml`.

## Stories

- As the Sponsoring group, I want one governed_asset lifecycle for requirements, principles and decisions, removing the driver: rM's 57 domain tables fragment one requirement lifecycle.
- As the SRO, I want one revision per mutation with a working compare, removing the driver: no usable revision history or diff exists.
- As the Programme architect (conveyor-e2e), I want an advisory rubric scored on an immutable revision, removing the driver: requirement quality is unmeasured.
- As the Architecture Board, I want ranked full-text plus trigram search measured against a baseline, removing the driver: requirements are not searchable across asset kinds.
- As the S03 owner, I want an idempotent catalogue import and a governed project-request intake, removing the driver: catalogue data and project intake live only in RM.
- As the S04 owner, I want trace_links.* is the single writer and reads work both ways, removing the driver: traceability is implicit and single-directional.

## Scenarios

S1 Sponsoring tranche-4 authorisation and the retrospective re-close decision — acceptance: the gate check.
S2 SRO accountable for S07's delivery outcome and its record — acceptance: the gate check.
S3 Programme authors the plan, the artefacts, the contract and this retrospective pack — acceptance: the gate check.
S4 Architecture approves the artefact set, the delivery contract and the Phase-G review — acceptance: the gate check.
S5 S03 owns governed_asset, revision, catalogue_entry, trace_link and the fixed kind vocabulary S07 builds on — acceptance: the gate check.
S6 S04 owns the action registry, the ActionSpec derive and the OpenAPI and MCP projection every S07 action ships through — acceptance: the gate check.
S7 S08 consumes requirement-to-model_element trace links and the dropped outline tables' history — acceptance: the gate check.
S8 S12 builds the requirements editor, the revision diff and ranked search results declared for S12 — acceptance: the gate check.
S9 Tenants use the lifecycle, the quality score and search results in their own tenant — acceptance: the gate check.
 The plan of record is `docs/plans/slices/S07-requirements-search.md`; the gate sentence is: the relevance eval set beats the agreed baseline — 3 revisions with a dense sequence, an idempotent seed, both GIN indexes used, relevance targets met, traceability in both directions with 0 cross-tenant rows, quality read-only, and no orphan

## Verify

`python3 scripts/verify-project.py --project S07 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/S07.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project S07`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a223eb-f2a5-76d8-aa5f-3a937b5f2aa3.html`.

## Notes

- Scope: the stories of S07 — Requirements, catalogues, revisions, quality scoring, search; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
