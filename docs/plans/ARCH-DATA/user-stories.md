---
document: ARCH-DATA/user-stories
version: 1
status: draft
project: ARCH-DATA
category: user-stories
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — User stories

One story per canonical acceptance scenario in `acceptance/programme/ARCH-DATA.toml`
(`ARCHDATA.1`–`ARCHDATA.5`). The stories are cut from the manifest's gate sentence and scenario
descriptions; no scenario invents a behaviour the manifest does not state. The manifest and its
scope map are the source of record.

## Story ARCHDATA.1 — The full-scope data architecture review names the measured landscape

As a **programme architect**, I want the full-scope data architecture review to name the measured
landscape (record DB, external service stores, `strata`, MinIO, served record, execution
surfaces) with the commands that produced each count, so that the Phase-C data architecture is
written against facts rather than intent.

**Requirement:** RQ-14 (Tenant isolation structural). **Scenario:** `ARCHDATA.1`.

## Story ARCHDATA.2 — Every governed table carries owner, classification and retention

As a **data owner**, I want the governance coverage read model to count every governed catalogued
table and name every table or field that is missing an owner, classification or retention class,
so that no catalogued table is ungoverned and every gap is visible.

**Requirement:** RQ-10 (Tenant policy rows over code). **Scenario:** `ARCHDATA.2`.

## Story ARCHDATA.3 — The capability catalogue maps legacy domains to the corrected new domain

As a **programme manager**, I want the capability catalogue to serve the seven default capability
domains from the database and map every legacy domain to its corrected new domain, so that the
catalogue is the authoritative tenant-scoped planning and reporting surface.

**Requirement:** CON-07 (One service = one database = one database user). **Scenario:** `ARCHDATA.3`.

## Story ARCHDATA.4 — An approved request provisions the tenant once

As a **tenant operator**, I want an approved provisioning request to create the tenant, the first
user and the one-time licence token exactly once, so that a new tenant is provisioned through one
governed act and cannot be provisioned twice.

**Requirement:** CON-05 (Tenant provisioning outside conveyor). **Scenario:** `ARCHDATA.4`.

## Story ARCHDATA.5 — A new tenant table carries structural tenant isolation

As a **platform engineer**, I want every new tenant table to carry `ENABLE`+`FORCE ROW LEVEL
SECURITY` and a `tenant_isolation` policy, so that tenant isolation is structural rather than a
code convention.

**Requirement:** RQ-14 (Tenant isolation structural). **Scenario:** `ARCHDATA.5`.

## Traceability

| Story | Scenario | Requirement | Proof harness |
|---|---|---|---|
| ARCHDATA.1 | `ARCHDATA.1` | RQ-14 | `data_architecture_review.sh DATA-REV.1` |
| ARCHDATA.2 | `ARCHDATA.2` | RQ-10 | `data_governance.sh DATA-GOV.1` |
| ARCHDATA.3 | `ARCHDATA.3` | CON-07 | `arch_capability_catalogue.sh CU1.2` |
| ARCHDATA.4 | `ARCHDATA.4` | CON-05 | `tenant_rollup.sh RUP-TENANT.4` |
| ARCHDATA.5 | `ARCHDATA.5` | RQ-14 | `c1_baseline_model_decision.sh C1BL.1` |

The tracked work-package anchors for the delivery are #3863 (contract and scope baseline), #3864
(CON-05), #3865 (CON-07), #3866 (RQ-10) and #3867 (RQ-14); all five were discharged and the
project closed on 2026-12-29.
