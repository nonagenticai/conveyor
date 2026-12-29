---
document: ARCH-PRINCIPLES/definition-of-done
version: 1
status: prepared
project: ARCH-PRINCIPLES
category: definition-of-done
phase: G
plateau: capability
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Definition of Done

One row per scenario of `acceptance/programme/ARCH-PRINCIPLES.toml`, with the command and the
recorded result. The receipt `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` records all
four `status: passed`, `exit: 0` (its `source_sha` and `recorded_at` are the receipt's own
fields); the proof harness exits 0 at HEAD through ARCM.2/ARCP.2.

| Scenario (@verify) | Command | Result |
|---|---|---|
| ARCHPRINCIPLES.1 — PF-1 v5 catalogue agrees with snapshot and SPEC §3 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1` | passed, exit 0 |
| ARCHPRINCIPLES.2 — every AP-01…AP-33 entry derived and realized | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.2` | passed, exit 0 |
| ARCHPRINCIPLES.3 — distinct approver decides the artefact gate | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.3` | passed, exit 0 |
| ARCHPRINCIPLES.4 — validated trace link to the operational record | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.4` | passed, exit 0 |

## Manifest gate checks — re-probed at snapshot `5271e6eaa0…` (14 checks, 9 pass, 5 fail)

| Check | State |
|---|---|
| `ARCH-PRINCIPLES-project` | PASS — project row closed, version 6 (`projects.get`) |
| `ARCH-PRINCIPLES-baseline` | PASS — baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851`, snapshot frozen |
| `ARCH-PRINCIPLES-contract` | PASS — contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d`, approved by board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` |
| `ARCH-PRINCIPLES-review` | PASS — review `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (consistent) |
| `ARCH-PRINCIPLES-waivers` | PASS — 0 active waivers |
| `ARCH-PRINCIPLES-pi-cadence` | PASS — PI cadence and refinement recorded |
| `ARCH-PRINCIPLES-wsjf` | PASS — every WBS node carries the four WSJF inputs |
| `ARCH-PRINCIPLES-demo-credits` | PASS — 1 accepted deliverable, with a demo credit |
| `ARCH-PRINCIPLES-product` | FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-PRINCIPLES` |
| `ARCH-PRINCIPLES-artefact-standard` | FAIL — 6 mandatory artefact packages open |
| `ARCH-PRINCIPLES-rework` | FAIL — 6 unresolved P0/P1 packages |
| `ARCH-PRINCIPLES-scope-coverage` | PASS — 14 baseline items map to 4 scenarios, 4 passing keyed runs |
| `gate` | FAIL — product, artefact-standard and rework checks did not pass |
| `closed-on-red` | FAIL — the project is closed on a red manifest |

## Project-level DoD

The project closed on 2026-12-29 through the closure gate
`01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` (approved by the human approver) and `projects.close`
approval `01a2c0b2-96f3-749a-af9c-d8909a53a505`; status `closed`, version 6,
`measured_status: built`. The three work-package anchors #3873 (WP0), #3874 (WP1) and #3875
(WP2) were discharged (3 work packages accepted; deliverable `01a2c09e-3016-7a6e-9997-5e5af66c1107`
accepted with demo credit `01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa`). The re-probed receipt remains
red on the programme-wide standards-audit packages, which stay open as audit packages.

## Links

- Manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`
- Closure review: `docs/plans/ARCH-PRINCIPLES/closure-review.md`
