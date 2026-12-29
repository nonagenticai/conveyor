---
document: ARCH-BIZ/architecture-analysis
version: 1
status: draft
project: ARCH-BIZ
category: architecture-analysis
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: A–B
plateau: hld
---

# ARCH-BIZ — Architecture analysis

## Context and boundary

ARCH-BIZ is the Phase B (Business Architecture) slice of the programme's C-02 Enterprise
architecture design (ADM) capability, at ADM phase b and plateau hld (draft contract
`01a2b65a-76f8-77e2-9f3b-baf83ce988de`, body `adm_phase: b`, `plateau: hld`). It owns no
application-service, component, interface or data subject. Its mandatory artefact is
`business_capability_map`; its requirement is RQ-02 (Typed ADM artefacts and phase gates, D63).

## Source architecture

The Phase B content is the owner-decided 2026-12-19 baseline in
`docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md`: 21 active canonical
capabilities C-01…C-10 and C-12…C-22 over 7 domains (C-11 Sales deferred), value streams VS-01…03,
stages ST-01…14 (ST-14 deferred), business services BS-01…22, functions, processes, objects,
contracts and measures; the RACI baseline is `docs/architecture/programme/models/business_layer_raci.json`
(`business-layer-raci/v1`). The offline model and its views live in
`docs/architecture/conveyor-strategy/` and are checked by `scripts/model-artefacts.py --check
--project CONVEYOR-STRATEGY`.

## Typed artefacts on the live record (read 2026-12-28)

`architecture.artifacts_list` returns 5 approved `architecture_artifact` rows, all version 2, all
`model_binding: unbacked`, all `contract_id: null`, authored by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`
and reviewed by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-25:

| id | type | phase | title |
|---|---|---|---|
| `01a2ac6a-f663-793b-9315-e2577f130dbf` | business_capability_map (diagram) | b | Conveyor — Business Capability Map (Phase B, HLD) |
| `01a2ac6b-3c66-7bcf-b920-7f5e6453b8a9` | business_footprint (diagram) | b | Conveyor — Business Footprint (Phase B, HLD) |
| `01a2ac6b-822e-7e03-bdd1-5b394368086c` | functional_decomposition (diagram) | b | Conveyor — Functional Decomposition (Phase B, HLD) |
| `01a2ac6b-cb23-70cb-af8d-105dd2f4e7d1` | value_stream_stages (diagram) | b | Conveyor — Value Stream Stages (Phase B, HLD) |
| `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8` | implementation_migration_plan (catalog) | f | Conveyor — Implementation and Migration Plan (Phase F, HLD) |

Each row carries a composed document id (for example `01a2ac6a-e5a9-7107-b2e8-b129fd09abca` for
the capability map) and `change_initiative` "T17 — Architecture buildout (conveyor#3151); ADM phase
content live act".

## Typed artefact package

`docs/architecture/arch-biz/manifest.json` (`model-artefacts/v1`, `project_key` ARCH-BIZ,
`project_id` `01a29282-a9f9-7212-8798-0311e8be4fc7`, order 60) binds one model
(`models/business_hld.archimate.json`) to five artefact files: `business_capability_map.json`,
`business_footprint.json`, `actor_role_process.json`, `functional_decomposition.json`,
`value_stream_stages.json`. The manifest declares no UML or BPMN requirement.

## Analysis

- The mandatory `business_capability_map` is approved on the live record as
  `01a2ac6a-f663-793b-9315-e2577f130dbf`; its scope names 21 active capability entries.
- The Phase B diagram rows exist as live approved artefacts, but every row is `unbacked` (no
  published model binding) and references no contract; the Phase-G compliance review
  `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` is recorded (level consistent) against the approved
  delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`.
- The re-probed receipt `docs/evidence/rework/ARCH-BIZ.json` at snapshot
  `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` reports 14 checks, 9 pass and 5 fail: the
  programme-wide standards-audit residuals (product, artefact-standard 13 packages, rework 10
  packages, gate, closed-on-red). The project is closed (version 6, `measured_status: built`).

## Acceptance analysis

The acceptance manifest `acceptance/programme/ARCH-BIZ.toml` binds 4 behavioural scenarios to
`scripts/ci/tests/arch_projects_acceptance_proof.sh`: ARCHBIZ.1 (business layer catalogue and
matrix agree with the Phase B model), ARCHBIZ.2 (a draft or stale model binding is refused and
writes no row), ARCHBIZ.3 (capability catalogue and domain vocabulary served from the database),
ARCHBIZ.4 (ADM phase coverage: Phase D technology baseline/target and technology_standards).
