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
`docs/evidence/rework/ARCH-DATA/scenario-runs.json` (recorded 2026-12-29T07:29:21Z; snapshot
`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`; source `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`).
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

## Project-level Definition of Done (closed 2026-12-29)

| Item | Status | Evidence |
|---|---|---|
| 5 behavioural scenarios pass at the snapshot | **MET** | receipt, 5/5 exit 0 at snapshot `5271e6eaa0…` |
| 4 mandatory/diagram architecture artefacts approved | **MET** | `architecture.artifacts_list`: 4 approved rows, incl. mandatory `data_entity_catalog` `01a2ab4b-8eed-7063-910e-c3a939ed7148` |
| Delivery contract approved | **MET** | `01a2bdce-8687-7886-86ef-08d6220d688d`, approved by board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f` |
| Scope baseline approved | **MET** | `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` (schedule `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd`), snapshot frozen |
| Phase-G compliance review recorded | **MET** | `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent) |
| WBS accepted | **MET** | 16 WBS nodes; 5 work packages accepted on 2026-12-29 |
| Five work packages accepted | **MET** | anchors #3863–#3867 discharged |
| Declared outputs published | **MET** | 4 mandatory documents published 2026-12-29 (project-brief `01a2c0a9-0b39-7775-8949-8bcec7fa3510`, project-wbs `01a2c0a9-20ce-77e6-8cb1-b5dc4d29af7b`, project-registers `01a2c0a9-35da-7777-a091-b34298fb0375`, closure-review `01a2c0a9-4aac-73b0-89f0-136ff45eb712`) |
| Closure gate | **MET** | closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved; `projects.close` approval `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`; live project row `closed`, version 6, `measured_status: built` |
| Programme-wide standards-audit packages | **NOT MET** | `ARCH-DATA-product`, `-artefact-standard` (13), `-rework` (8), `gate`, `closed-on-red` remain red in `docs/evidence/rework/ARCH-DATA.json` |

The scenario DoD and the project-level closure DoD are met; the re-probed receipt remains red on
the programme-wide standards-audit packages, which remain open audit packages.
