---
document_id: "01a2758b-f15f-7600-90c6-882ef8e3554c"
version: 1
title: "Architecture design — P0 programme definition"
project: "P0"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:39:44.538611+00:00"
---

# Architecture design

## Context and boundary

P0 owns the programme's definition, not an application component: its design boundary is the set of
published definition documents, the two approved contracts and the scope baseline. It must not
duplicate the architecture artefact standard (owned by the architecture service) or the delivery
contract of any later project.

## Aggregates, tables and actions

The record's own rows are the design: `project` (P0, closed), `baseline` (scope, approved),
`architecture_contract` (2: SoAW and delivery contract), `architecture_compliance_review` (1,
level `compliant`), `wbs_deliverable` (1 accepted), `register_item` (11: 1 issue, 10 changes) and
the published `document` rows for the 21 declared outputs. The actions that wrote them are the
programme record's own: `projects.programme_meta`, `projects.baseline`, `architecture.contracts_*`,
`compliance.reviews_create`, `registers.create`, `wbs.*` and `documents.compose|publish`.

## Decisions

- The definition set is delivered as published documents under P0, not as a separate microsite.
- The two contracts are the Phase A statement of architecture work and the Phase F delivery contract.
- The project closes on a green manifest (`acceptance/programme/P0.toml`) and a distinct approver.

## Acceptance

`acceptance/programme/P0.toml` green against the live record at the published SHA; the
compliance review records `compliant` against the delivery contract.

## Architecture artefacts

The 14 recorded artefacts for P0 (kinds recorded in `architecture.artifacts`) and the published
architecture-artifact index (`Architecture Artefact Index — P0`), plus the Phase A/F contracts they
trace to.
