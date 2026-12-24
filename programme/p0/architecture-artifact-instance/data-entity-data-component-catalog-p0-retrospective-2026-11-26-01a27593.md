---
document_id: "01a27593-df81-720c-9769-f35712184bff"
version: 1
title: "Data Entity / Data Component Catalog — P0 (retrospective, 2026-11-26)"
project: "P0"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:15.584492+00:00"
---

## Metadata

Retrospective catalog artefact for P0, authored 2026-11-26 from the P0 facts brief and docs/plans/P0-programme-definition.md. Phase c, plateau hld, kind catalog. The owner is the programme architect; the Architecture Board reviews. Every key in the catalog is one the brief actually carries, so the entity set is read from the record rather than inferred from a data-model convention.

## Entries

The catalog carries seven entities. Document is a published definition page with its category and time. Project is the P0 row, with 21 expected outputs and an empty closure_outputs array. Project_baseline is the approved scope baseline. Programme_contract is the pair of live contracts with their approvals. Tranche is the tranche-1 record with its entry and exit criteria. Benefit_profile is B1 Auditable decisions with five further profiles. Artefact is the seven approved Phase A–D rows, each with a document id.

## Links

The artefact carries two typed edges: Business Capability Map — P0 (retrospective, 2026-11-26) and Solution Concept Diagram — P0 (retrospective, 2026-11-26), both as derivation. The first records which capability each entity evidences and the second which component owns it, so the entity view is anchored on both sides and the pack keeps a connected graph.

## Document

Purpose: name the record entities the definition set is proved from. Scope: documents, projects, baselines, contracts, tranches, benefits and artefact rows. It is retrospective and dated 2026-11-26. The catalog includes the empty closure_outputs array because the live row carries it; a reader can see that P0 closed without a closure output and compare that with the plan's acceptance set, which does not name one.
