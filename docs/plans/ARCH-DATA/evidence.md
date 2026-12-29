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
through `conveyor-ctl` on 2026-12-28 and from committed repository files that were read; it
claims no approval, review or baseline that the live record does not carry. Three status words:
**recorded** (exists in the tree or live record), **passed** (executed with a receipt), **NOT MET**
(absent from the live record).

## Live record read-back

| Fact | Value | Source |
|---|---|---|
| Project row | `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, `ARCH-DATA`, status `active`, version 4 | `projects.get`, `pm.get` |
| Tranche / phase | tranche 0; `adm_phase: c`; `measured_status: proposed` | `projects.get` |
| Baselines | `[]` | `pm.get` |
| Charter asset / gates | `charter_asset_id: null`, `gates: []` | `pm.get` |
| Contract | `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb`, `statement_of_architecture_work`, `draft`, `approval_id: null`, `phase_code: c`, version 1, `review_date: 2027-01-15` | `architecture.contracts_list` |
| Approved artefacts | 4 rows, all `approved`, `artifact_version: 1`, c/hld, reviewed 2026-12-25 | `architecture.artifacts_list` |
| Phase-G reviews | `items: []` | `architecture.reviews_list` |
| WBS | 16 nodes (9 phase, 2 milestone, 5 work_package), all `open` | `wbs.list` |

The four approved artefact ids: `01a2ab4b-8eed-7063-910e-c3a939ed7148` (data_entity_catalog),
`01a2ab4b-27c4-7afa-960a-12ba0952b854` (logical data), `01a2ab4a-be73-7b34-a93d-b22f40e467ea`
(data dissemination), `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` (conceptual data). Reviewer
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`; `contract_id: null`; `model_binding: unbacked`.

## Executed acceptance evidence

Receipt: `docs/evidence/rework/ARCH-DATA/scenario-runs.json` — `schema: scenario-runs/v1`,
`recorded_at: 2026-12-28T07:19:13Z`, snapshot `git_sha: 0233ef455da561b144e34d4ec137709d4d5d0cf8`,
source `843619a91a910b3b93a50eab876e2c3a9826dd12`.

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

## NOT MET

No approved scope baseline; no approved contract; no live delivery contract; no Phase-G review;
WBS not accepted; no closure gate. The five tracked work-package anchors #3863–#3867 are open.
