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

> **Approved (2026-12-29).** The live contract is the delivery contract
> `01a2bdce-8687-7886-86ef-08d6220d688d` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f` and
> reviewed in the Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level
> consistent).

## 1. Record and assignment

**Live project.** `development_projects` row `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — `ARCH-DATA`,
`closed`, version 6, tranche 0, ADM phase c, `measured_status: built`. Its 18 declared outputs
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
`-artefact-standard`, `-rework`, `-scope-coverage`). The re-probed receipt
`docs/evidence/rework/ARCH-DATA.json` adds `gate` and `closed-on-red`: 14 checks, 9 pass and 5
fail on the programme-wide standards-audit packages (product, artefact-standard, rework, gate,
closed-on-red).

## 3. Evidence status

The executed receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` records all five
scenarios `passed`, exit 0, at snapshot `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` and source
`1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, `recorded_at` 2026-12-29T07:29:21Z. The live
contract, baseline and review rows exist; the project closed on 2026-12-29 (version 6,
`measured_status: built`).
