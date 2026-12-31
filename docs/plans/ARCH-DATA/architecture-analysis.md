---
document: ARCH-DATA/architecture-analysis
version: 1
status: draft
project: ARCH-DATA
category: architecture-analysis
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Architecture analysis

## Capability and requirements

The A2 trace matrix (`docs/plans/architecture/a2-trace-matrix.json`) records C-22:

| Fact | Value |
|---|---|
| Capability | `C-22` Data architecture and ownership (state `active`, domain `measurement_data`) |
| Canonical owner | `C2`; model delivered by `C2, T11, T9`; primary projects `ARCH-DATA, C2, S03` |
| All delivering projects | `ARCH-DATA, C2, S03, T11, T9` |
| Objectives | `GO-02`, `GO-12`, `GO-01` |
| Owner seat | `R-H05/R-H12` |
| Requirements | `CON-05`, `CON-07`, `RQ-10`, `RQ-14` |

| Requirement | Name | Type | Source status | Capabilities |
|---|---|---|---|---|
| `CON-05` | Tenant provisioning outside conveyor | constraint | CLAIMED | C-22 |
| `CON-07` | One service = one database = one database user | constraint | CLAIMED | C-22, C-09, C-08 |
| `RQ-10` | Tenant policy rows over code | constraint | BUILT | C-07, C-22 |
| `RQ-14` | Tenant isolation structural | constraint | BUILT | C-22, C-17 |

The capability model (`docs/plans/architecture/capability-model.md`) defines C-22 as holding the
canonical data entity catalogue, ownership, classification, retention, lineage, master-data
identity and quality rules as one governed Phase-C model (maturity 4 — managed).

## Architecture contract profile (A3)

`docs/plans/architecture/a3-remediation-plan.json` (measured 2026-12-27) records the ARCH-DATA
architecture contract profile:

- `adm_phase: c`, `adm_phase_source: "seed/snapshot meta.adm_phase"`, `plateau: hld`;
- `mandatory_artefacts: ["data_entity_catalog"]`;
- `compliance_gate: {artefact: compliance_review, gate: null, phase: g, status: "pending-baseline (A4)"}`;
- `boundary: "capability-level delivery of C-22 (Data architecture and ownership); owns no application-service, component, interface or data subject"`;
- `disposition: re-baselined`, tranche 0 (`tranche_before: 17`), 18 declared outputs, 5 WBS work
  packages, 1 deliverable (`13af8357-c5cb-5701-b0c5-b7235a466da5`).

The mandatory artefact taxonomy row (`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`)
places `data_entity_catalog` at c/hld, mandatory, owned by `enterprise_architect` under
`PR-ARCH-03`; a mandatory key blocks `architecture.phases_advance` and is approved by a distinct
approver through `architecture.artifacts_approve`.

## Live record read-back (closed 2026-12-29)

- **Project**: `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, `ARCH-DATA`, status `closed`, version 6,
  tranche 0, `measured_status: built`.
- **Contract**: the approved delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d`, approved by
  board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f`. The `statement_of_architecture_work`
  `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` remains a draft row.
- **Approved architecture artefacts (4)**:
  - `01a2ab4b-8eed-7063-910e-c3a939ed7148` — Data Entity/Data Component Catalog (catalog, c/hld);
  - `01a2ab4b-27c4-7afa-960a-12ba0952b854` — Logical Data Diagram (diagram, c/hld);
  - `01a2ab4a-be73-7b34-a93d-b22f40e467ea` — Data Dissemination Diagram (diagram, c/hld);
  - `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` — Conceptual Data Diagram (diagram, c/hld).
  All four are `approved`, `artifact_version: 1`, `model_binding: unbacked`, `contract_id: null`,
  reviewed 2026-12-25 by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; 5 profile artefacts were approved
  in the closure chain.
- **Reviews**: `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent).
- **Baselines**: scope `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`, schedule
  `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd` — approved,
  snapshot frozen; closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved.

## Analysis findings

1. The measured landscape is fully named in the committed review; `DATA-REV.1` proves the review
   names the measured counts and the commands that produced them.
2. Every catalogued table carries owner, classification and retention class in
   `data-entities.json` (0 missing of 419); the governance coverage read model proves the count
   and names missing fields in a fixture (`DATA-GOV.1`).
3. The capability domain vocabulary has a corrected 9→7 mapping (`CU1.2`); the 21 active
   capabilities are database rows (`CU1.8`).
4. Tenant provisioning binds tenant, first user and the one-time licence token once
   (`RUP-TENANT.4`).
5. A new tenant table carries `ENABLE`+`FORCE ROW LEVEL SECURITY` and a `tenant_isolation` policy
   (`C1BL.1`, migration `0250_improvement_baseline.sql`).

Governance closure is recorded (contract, baseline, Phase-G review, accepted WBS and closure
gate, 2026-12-29). The remaining red checks are the programme-wide standards-audit packages
(product, artefact-standard, rework, gate, closed-on-red), which remain open audit packages.
