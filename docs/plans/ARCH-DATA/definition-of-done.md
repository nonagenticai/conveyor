---
document: ARCH-DATA/definition-of-done
version: 1
status: prepared
project: ARCH-DATA
category: definition-of-done
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Definition of Done

One row per canonical scenario, with the command and the result read from
`docs/evidence/rework/ARCH-DATA/scenario-runs.json` (recorded 2026-12-28T07:19:13Z; snapshot
`0233ef455da561b144e34d4ec137709d4d5d0cf8`; source `843619a91a910b3b93a50eab876e2c3a9826dd12`).
Every command is `bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`.

| Scenario | Command | Result | Exit | Receipt |
|---|---|---|---:|---|
| `ARCHDATA.1` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHDATA.1` | passed | 0 | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |
| `ARCHDATA.2` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHDATA.2` | passed | 0 | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |
| `ARCHDATA.3` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHDATA.3` | passed | 0 | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |
| `ARCHDATA.4` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHDATA.4` | passed | 0 | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |
| `ARCHDATA.5` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHDATA.5` | passed | 0 | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |

The receipt's `scenario_files` pins `acceptance/programme/ARCH-DATA.toml`
(`sha256:8f6900ea1fd48f7b94f94ea25d2de448c3f64c5dd96c5740238222c697357c8a`) and
`scripts/ci/tests/arch_projects_acceptance_proof.sh`
(`sha256:e3b82b06a0826d5f29ada54785961fb8f626ed0b496c31737e08e1a0758184b0`).

## Project-level Definition of Done

| Item | Status | Evidence |
|---|---|---|
| 5 behavioural scenarios pass at the snapshot | **MET** | receipt, 5/5 exit 0 |
| 4 mandatory/diagram architecture artefacts approved | **MET** | `architecture.artifacts_list`: 4 approved rows, incl. mandatory `data_entity_catalog` `01a2ab4b-8eed-7063-910e-c3a939ed7148` |
| SoAW contract approved | **NOT MET** | contract `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` is `draft`, `approval_id: null` |
| Live delivery contract exists | **NOT MET** | `architecture.contracts_list` has no `delivery_contract` row |
| Scope baseline approved | **NOT MET** | `pm.get` `baselines: []`, `gates: []`, `charter_asset_id: null` |
| Phase-G compliance review recorded | **NOT MET** | `architecture.reviews_list` `items: []` |
| WBS accepted | **NOT MET** | 16 live WBS nodes all `open`, WSJF inputs unscored |
| Five work packages accepted | **NOT MET** | anchors #3863–#3867 all OPEN |
| Declared outputs published | **NOT MET** | 18 outputs are draft/prepared in this pack; no live publication claimed |
| Closure gate | **NOT MET** | `pm.get` `gates: []`; live project row `active` |

The scenario DoD is met; the project-level DoD is not. A closure review may not claim the project
done on the five passing scenarios alone.
