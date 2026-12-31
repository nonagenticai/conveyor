---
document: ARCH-BIZ/architecture-design
version: 1
status: draft
project: ARCH-BIZ
category: architecture-design
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: matrix-or-diagram
phase: A–F
plateau: hld
---

# ARCH-BIZ — Architecture design (HLD)

## Context and boundary

ARCH-BIZ designs the Phase B business layer and the live ADM gate for capability C-02 at ADM phase
b / plateau hld. It adds no application-service, component, interface or data subject; its scope is
the capability-level delivery recorded in the draft architecture contract
`01a2b65a-76f8-77e2-9f3b-baf83ce988de`. The mandatory artefact is `business_capability_map`
(approved row `01a2ac6a-f663-793b-9315-e2577f130dbf`); the requirement is RQ-02.

## Design decisions

1. **Phase B business layer (P-BA-01/02/03/04/08, #3111).** 21 active canonical capabilities
   C-01…C-10 and C-12…C-22 over 7 domains (C-11 Sales deferred), value streams VS-01…VS-03, stages
   ST-01…ST-14 (ST-14 deferred), business services BS-01…BS-22, new programme roles BR-39/BR-40 and
   the 21-capability RACI (`docs/architecture/programme/models/business_layer_raci.json`).
2. **Profile extension (Table B #7, #3115).** Plateau kind plus transition / Implementation &
   Migration elements in the profile (WBS P5.M1.2, scenarios PLAT.1–2).
3. **Strategy artefacts (Table C, #3116).** BMC, three-horizon, SWOT/Balanced Scorecard, workshop
   sequence, Enterprise Continuum and industry templates (P5.M1.3, scenarios TABC.1–4).
4. **OUT catalogue (#3119).** Keep both OUT-04 goal edges and run the source-grounded edge pass
   (GAP-06/GAP-08) (P5.M1.4, scenarios OUTG.1–3).
5. **KPI and views (#3121).** Architecture KPI set, capability heat-map criteria and the
   Goal/Objective/Service view (P-BA-05) (P5.M1.5, scenarios KPI.1–3).
6. **Live ADM phase gate (#3137).** The programme's architecture-governed projects walk the ADM
   phase gate and Preliminary approval by the same rule `advance_phase_tx` and `adopt_profile_tx`
   enforce (P5.M2.1, scenarios ADMP1.1–ADMP3.2).
7. **T9 closure findings (#3067).** T9 board and contracts owns the four P1 findings v1-p81-4,
   v1-p81-5, v1-w2a-3 and v1-w2a-4 (P5.M2.2, scenarios CLOWN.T9.1–4).

## Typed artefacts and model binding

The companion manifest `docs/architecture/arch-biz/manifest.json` binds one model
`models/business_hld.archimate.json` to five artefact files: `business_capability_map.json`,
`business_footprint.json`, `actor_role_process.json`, `functional_decomposition.json`,
`value_stream_stages.json`. On the live record five approved artefacts exist (the capability map,
business footprint, functional decomposition, value stream stages, and the Phase F implementation
and migration plan `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8`), each version 2 with `model_binding:
unbacked` and `contract_id: null`.

## Invariants

- Typed ADM artefacts are catalog/matrix/diagram rows with phase, plateau, entries and links; the
  mandatory set refuses a phase advance (RQ-02, D63).
- A draft or stale model binding on a typed ADM artefact is refused and writes no row (ARCHBIZ.2).
- The capability catalogue and domain vocabulary are served from the database (ARCHBIZ.3).
- ADM phase coverage carries the Phase D technology baseline/target and the `technology_standards`
  catalogue (ARCHBIZ.4).

## Acceptance

| Scenario | Command | Proof |
|---|---|---|
| ARCHBIZ.1 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.1` | `business_layer_extension.sh BA1.1` |
| ARCHBIZ.2 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.2` | `arch_model_artefacts.sh CU3.2` |
| ARCHBIZ.3 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.3` | `arch_capability_catalogue.sh CU1.1` |
| ARCHBIZ.4 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.4` | `adm_phase_coverage.sh ADMC.1` |
