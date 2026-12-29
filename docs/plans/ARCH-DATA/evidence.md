---
document: ARCH-DATA/evidence
version: 1
status: prepared
project: ARCH-DATA
category: evidence
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: evidence
phase: G
plateau: capability
---

# ARCH-DATA — Implementation evidence

## Claim

This is the evidence register for ARCH-DATA. It records only what was read from the live record
through `conveyor-ctl` on 2026-12-29 and from committed repository files that were read; it
claims no approval, review or baseline that the live record does not carry. Three status words:
**recorded** (exists in the tree or live record), **passed** (executed with a receipt), **NOT MET**
(absent from the live record).

## Live record read-back

| Fact | Value | Source |
|---|---|---|
| Project row | `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, `ARCH-DATA`, status `closed`, version 6 | `projects.get`, `pm.get` |
| Tranche / phase | tranche 0; `adm_phase: c`; `measured_status: built` | `projects.get` |
| Baselines | scope `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`, schedule `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd` — approved | `pm.get` |
| Charter asset / gates | charter asset `01a2bbb4-cb86-7d8a-b0c0-78854340dc06`; closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved | `pm.get` |
| Contract | delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d` approved by board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f`; the `statement_of_architecture_work` `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` remains a draft row | `architecture.contracts_list` |
| Approved artefacts | 4 rows, all `approved`, `artifact_version: 1`, c/hld, reviewed 2026-12-25; plus 5 profile artefacts approved in the closure chain | `architecture.artifacts_list` |
| Phase-G reviews | `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent) | `architecture.reviews_list` |
| WBS | 16 nodes (9 phase, 2 milestone, 5 work_package); 5 work packages accepted | `wbs.list` |
| Closure | closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved; `projects.close` approval `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`; deliverable `01a2c09b-7ef4-761c-8ab0-9acbc552bcac` accepted; demo credit `01a2c09e-84d2-7bc4-ace4-4249ca77cc32` | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-DATA/` |

The four approved artefact ids: `01a2ab4b-8eed-7063-910e-c3a939ed7148` (data_entity_catalog),
`01a2ab4b-27c4-7afa-960a-12ba0952b854` (logical data), `01a2ab4a-be73-7b34-a93d-b22f40e467ea`
(data dissemination), `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` (conceptual data). Reviewer
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`; `contract_id: null`; `model_binding: unbacked`.

## Executed acceptance evidence

Receipt: `docs/evidence/rework/ARCH-DATA/scenario-runs.json` — `schema: scenario-runs/v1`,
`recorded_at: 2026-12-29T07:29:21Z`, snapshot `git_sha: 5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`,
source `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`.

| Scenario | Harness / scenario | Result |
|---|---|---|
| `ARCHDATA.1` | `data_architecture_review.sh DATA-REV.1` | passed, exit 0 |
| `ARCHDATA.2` | `data_governance.sh DATA-GOV.1` | passed, exit 0 |
| `ARCHDATA.3` | `arch_capability_catalogue.sh CU1.2` | passed, exit 0 |
| `ARCHDATA.4` | `tenant_rollup.sh RUP-TENANT.4` | passed, exit 0 |
| `ARCHDATA.5` | `c1_baseline_model_decision.sh C1BL.1` | passed, exit 0 |

Manifest: `acceptance/programme/ARCH-DATA.toml` (5 scenarios, 12 checks, scope map for the four
requirements, the deliverable `13af8357-c5cb-5701-b0c5-b7235a466da5` and 18 declared outputs).

## Measured repository facts

- `docs/design/architecture/data-entities.json`: 419 entities, 13 contexts, 13 allowlist tables,
  7 external stores, 28 core, 0 entities missing owner/classification/retention; lifecycle 262
  mutable / 146 append-only / 11 configuration; tenancy 406 force / 13 none.
- `docs/design/architecture/data-governance.json`: 4 classifications, 5 retention classes, 16
  ownership scopes, 5 classification assignments, 12 retention policies.
- `docs/design/architecture/master-data.json`: 19 entities, 11 source-of-truth rows, 3 crosswalk
  rows. `data-lineage-gaps.json`: 4 gaps.
- Review baseline counts: 419 tables, 13 bounded contexts, 326 migration files, 28 core; external
  stores 24 migration files and 88 `CREATE TABLE` statements; 2000 glossary terms; notes on 59.
- Migrations: `0210_data_governance.sql`, `0250_improvement_baseline.sql`,
  `0288_capability_domain_vocabulary.sql`.

## Closed state and residual audit packages

The closure chain completed the baseline, contract, Phase-G review, WBS acceptance (5 work
packages), deliverable acceptance, demo credit and closure gate; the project closed on 2026-12-29
at version 6 with `measured_status: built`. The re-probed receipt
`docs/evidence/rework/ARCH-DATA.json` at snapshot `5271e6eaa0…` is red on the programme-wide
standards-audit packages: `ARCH-DATA-product` (1 open P0 package
`wbs_accepted_without_verified_dod:ARCH-DATA`), `ARCH-DATA-artefact-standard` (13 mandatory
artefact packages open), `ARCH-DATA-rework` (8 unresolved P0/P1 packages), `gate`, and
`closed-on-red`. Those remain open audit packages.
