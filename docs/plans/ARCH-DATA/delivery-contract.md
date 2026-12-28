---
document: ARCH-DATA/delivery-contract
version: 1
status: prepared
project: ARCH-DATA
category: delivery-contract
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: F
plateau: HLD
---

# ARCH-DATA — Delivery contract

> **Prepared, not approved.** No live `architecture_contract` row of kind `delivery_contract`
> exists for ARCH-DATA; `architecture.contracts_list` returns only the draft
> `statement_of_architecture_work` `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb`. The Board decision,
> distinct-approver approval and Phase-G review are **to record**. This document asserts no live
> contract, verdict or approval.

## 1. Record and assignment

**Live project.** `development_projects` row `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — `ARCH-DATA`,
`active`, version 4, tranche 0, ADM phase c, `measured_status: proposed`. Its 18 declared outputs
are catalogued in `docs/plans/ARCH-DATA/artifact-register.md`.

**Assignment.** This contract derives from the Statement of Architecture Work
(`docs/plans/ARCH-DATA/statement-of-architecture-work.md`) and the A3 plan
(`docs/plans/architecture/a3-remediation-plan.json`). It commits the delivery to the C-22
capability and requirements CON-05, CON-07, RQ-10, RQ-14, and to the acceptance manifest
`acceptance/programme/ARCH-DATA.toml`.

## 2. Delivery commitments

### 2.1 The project gate

The acceptance manifest's gate sentence: "the data architecture review and governance cover every
governed table, tenant provisioning creates the tenant, first user and licence token once, and a
new tenant table carries RLS ENABLE+FORCE with a tenant_isolation policy."

### 2.2 The five behavioural scenarios

Each scenario is proved by a committed offline harness, run by
`bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`:

| Scenario | Proves | Harness |
|---|---|---|
| `ARCHDATA.1` | the full-scope data architecture review names the measured landscape | `data_architecture_review.sh DATA-REV.1` |
| `ARCHDATA.2` | every governed catalogued table carries owner, classification and retention; gaps are named | `data_governance.sh DATA-GOV.1` |
| `ARCHDATA.3` | the capability catalogue maps every legacy capability domain to its corrected new domain | `arch_capability_catalogue.sh CU1.2` |
| `ARCHDATA.4` | an approved request provisions the tenant, the first user and the one-time licence token once | `tenant_rollup.sh RUP-TENANT.4` |
| `ARCHDATA.5` | a new tenant table carries RLS ENABLE+FORCE and a `tenant_isolation` policy | `c1_baseline_model_decision.sh C1BL.1` |

### 2.3 Requirement coverage (scope map)

From `acceptance/programme/ARCH-DATA.toml`:

| Requirement | Scenarios |
|---|---|
| `CON-05` Tenant provisioning outside conveyor | ARCHDATA.4 |
| `CON-07` One service = one database = one database user | ARCHDATA.3, ARCHDATA.4 |
| `RQ-10` Tenant policy rows over code | ARCHDATA.2 |
| `RQ-14` Tenant isolation structural | ARCHDATA.1, ARCHDATA.5 |

The declared deliverable `13af8357-c5cb-5701-b0c5-b7235a466da5` and all 18 declared outputs map to
the five scenarios in the manifest's `[[scope]]` rows.

### 2.4 Manifest checks

`acceptance/programme/ARCH-DATA.toml` declares 12 checks (`ARCH-DATA-project`, `-baseline`,
`-contract`, `-review`, `-waivers`, `-pi-cadence`, `-wsjf`, `-demo-credits`, `-product`,
`-artefact-standard`, `-rework`, `-scope-coverage`). The baseline, contract and review checks read
live rows that do not yet exist; they are met only when the live record carries them.

## 3. Evidence status

The executed receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` records all five
scenarios `passed`, exit 0, at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` and source
`843619a91a910b3b93a50eab876e2c3a9826dd12`, `recorded_at` 2026-12-28T07:19:13Z. Scenario evidence
does not substitute for the live contract, baseline and review rows; those remain open.
