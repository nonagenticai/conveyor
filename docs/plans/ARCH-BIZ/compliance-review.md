---
document: ARCH-BIZ/compliance-review
version: 1
status: draft
project: ARCH-BIZ
category: compliance-review
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: compliance-review
phase: G
plateau: hld
---

# ARCH-BIZ — Phase-G compliance review

> **Status: recorded (2026-12-29).** The live record carries the Phase-G compliance review
> `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` against the approved delivery contract
> `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` (level consistent). The re-probed receipt
> `docs/evidence/rework/ARCH-BIZ.json` at snapshot `5271e6eaa0…` records `ARCH-BIZ-contract` and
> `ARCH-BIZ-review` PASS. The project is closed (2026-12-29, version 6, `measured_status: built`).

## 1. Subject

The subject is the **live ARCH-BIZ delivery contract**, the approved
`delivery_contract` row `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` (v2, declaring `architecture.*`
enacting actions), approved by the Architecture Board decision
`01a2bdd3-0d2a-7f88-97b3-78c534df8801`. The earlier draft `statement_of_architecture_work`
`01a2b65a-76f8-77e2-9f3b-baf83ce988de` (phase_code b, v1) is not the live contract.

## 2. Evidence assembled

| Evidence | Live id / path | State |
|---|---|---|
| Project row | `01a29282-a9f9-7212-8798-0311e8be4fc7` | closed, version 6, ADM phase b, tranche 0, `measured_status: built` |
| Architecture contract | `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` | approved by Board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` |
| Typed artefacts (5) | `01a2ac6a-f663-793b-9315-e2577f130dbf` (business_capability_map), `01a2ac6b-3c66-7bcf-b920-7f5e6453b8a9` (business_footprint), `01a2ac6b-822e-7e03-bdd1-5b394368086c` (functional_decomposition), `01a2ac6b-cb23-70cb-af8d-105dd2f4e7d1` (value_stream_stages), `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8` (implementation_migration_plan) | approved, v2, model_binding unbacked, contract_id null |
| Compliance reviews | `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` | level consistent |
| Baselines | scope `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, schedule `01a2bbb3-2216-7086-b11d-a9407d33d2a3`, cost `01a2bbb3-4567-7de8-aecd-10f9d61191f4` | approved, snapshot frozen |
| Scenario receipt | `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` | ARCHBIZ.1–4 passed, snapshot `5271e6eaa0…` |
| Gate measurement | `python3 scripts/verify-project.py --project ARCH-BIZ` | 14 checks, 9 pass, 5 standards-audit residuals red |

## 3. Evidence table — declared outputs

The four mandatory documents were published on 2026-12-29: project-brief
`01a2c0a8-b571-71fc-bd81-507b87bd83ef`, project-wbs `01a2c0a8-c969-77fc-b44d-73e6a6263316`,
project-registers `01a2c0a8-dd7d-77cb-9489-125efe3d450b` and closure-review
`01a2c0a8-f406-725a-a427-503d66bbafee`. The 18 declared outputs are carried in
`docs/plans/ARCH-BIZ/` (see `artifact-register.md`); the five typed artefacts above are the live
approved architecture rows read back for the project.

## 4. Level determination

**Level consistent.** The Phase-G compliance review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72`
records one level against the live contract; the gate checks `ARCH-BIZ-contract` and
`ARCH-BIZ-review` both pass. The remaining red checks are the programme-wide standards-audit
packages (product, artefact-standard, rework, gate, closed-on-red), not the compliance level.

## 5. What this document does not decide

It records the compliance level read back from the live record; the human approver closed the
project through the closure gate. The reviewer is distinct from the contract requester.

## 6. Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Reference |
|---|---|---|---|
| programme-architect (preparer) | prepared this review; does not approve | 2026-12-29 | this document |
| Architecture Board (reviewer) | contract approved; compliance review recorded | 2026-12-29 | board `01a29282-aab7-7f01-a613-44711e60bc69` |
| Human approver | closure gate approved; `projects.close` approved | 2026-12-29 | `01a2c0b0-15e6-7b8d-b8fa-241c895d5405`; `01a2c0b0-454c-7395-9221-2226e241f4b0` |

## 7. Open items

None. The programme-wide standards-audit packages (product, artefact-standard, rework, gate,
closed-on-red) remain open as audit packages in `docs/evidence/rework/ARCH-BIZ.json`.
