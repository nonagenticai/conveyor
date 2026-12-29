---
document: ARCH-BIZ/closure-review
version: 1
status: draft
project: ARCH-BIZ
category: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: closure-review
phase: G
plateau: hld
---

# ARCH-BIZ — Closure review

> **Live state and evidence (read 2026-12-28, after this review was prepared).** The live record carries the approved charter (asset `01a2bbb2-a707-7947-bf35-5502973ef2c1`, gate `01a2bbb2-a811-7ca0-8ae4-04b502daa8ba`), the approved scope, schedule and cost baselines (`01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, `01a2bbb3-2216-7086-b11d-a9407d33d2a3`, `01a2bbb3-4567-7de8-aecd-10f9d61191f4`), the Architecture Board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` on the live delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` (v2, declaring `architecture.*` enacting actions) and its Phase-G compliance review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (level consistent). The scenario-run receipt `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` records every declared scenario passed (exit 0); its `source_sha`, `recorded_at` and `snapshot.git_sha` are the receipt's own fields. Re-probed against a fresh live snapshot at `01b1dd7993fc49a4d125b12f2fc19f737469fded` (manifest generated 2026-12-28T11:13:06Z): `docs/evidence/rework/ARCH-BIZ.json` now records `ARCH-BIZ-baseline`, `ARCH-BIZ-contract` and `ARCH-BIZ-review` as PASS and 6 failures remain (wsjf, demo-credits, artefact-standard, rework, scope-coverage, gate); scope-coverage also reports the scenario-run receipt recorded at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` as stale for this snapshot. The receipt is regenerated once at the final head. The WBS work packages stay open until PR #4338 merges: work-package acceptance needs the merged PR number and merge SHA. The closure gate stays closed: tranche 0 is planned and the tranche exit gate requires every tranche-0 member receipt green at the head sha. Recommendation unchanged: do not close. Evidence: `docs/evidence/architecture-buildout/arch-closure-2026-12-28/`.


Completed from the live record read on 2026-12-28 and the committed acceptance receipt. No gate,
approval or verdict is asserted that the record does not carry.

## Project state (as read before the live acts; superseded by the live state note above)

| Fact | Value |
|---|---|
| Live project record | `development_projects` `01a29282-a9f9-7212-8798-0311e8be4fc7` — key `ARCH-BIZ`, status `active`, version 4, ADM phase b, tranche 0, `measured_status` proposed |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; re-baseline `docs/plans/architecture/a3-remediation-plan.json` |
| Architecture contract | draft `statement_of_architecture_work` `01a2b65a-76f8-77e2-9f3b-baf83ce988de`, phase b, v1, unapproved |
| Typed artefacts | 5 approved (business_capability_map `01a2ac6a-f663-793b-9315-e2577f130dbf` and four others), all `model_binding: unbacked` |
| Compliance reviews | 0 (`architecture.reviews_list`) |
| Baselines | 0 (`baselines.list`; `pm.get` `baselines: []`) |
| WBS | 18 nodes (9 phase, 7 work_package, 2 milestone), all open, acceptance `met: false` |
| Gate | `python3 scripts/verify-project.py --project ARCH-BIZ`: 13 checks, 9 failures |

## Gates met and not met (as read before the live acts; superseded by the live state note above)

| Gate | State | Evidence |
|---|---|---|
| Project row active | **met** | `ARCH-BIZ-project` PASS |
| Acceptance scenarios | **met (receipt)** | ARCHBIZ.1–4 passed, exit 0, `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` (the committed receipt records every declared scenario passed; the proof harness exits 0 through ARCM.2/ARCP.2) |
| Acceptance manifest | **met** | `acceptance/programme/ARCH-BIZ.toml` (12 checks, 4 scenarios, scope map) |
| Waivers, PI cadence, product findings | **met** | `ARCH-BIZ-waivers`, `ARCH-BIZ-pi-cadence`, `ARCH-BIZ-product` PASS |
| Approved scope baseline | **NOT met** | `ARCH-BIZ-baseline` FAIL — no project baseline |
| Approved delivery contract | **NOT met** | `ARCH-BIZ-contract` FAIL — only the draft SoAW exists |
| Phase-G compliance review | **NOT met** | `ARCH-BIZ-review` FAIL — 0 reviews |
| WBS accepted | **NOT met** | 18 open nodes; every acceptance criterion `met: false` |
| Closure gate | **NOT met** | `pm.get` `gates: []`; no close gate recorded |
| WSJF inputs | **NOT met** | `ARCH-BIZ-wsjf` FAIL — 9 nodes with zero value inputs |
| Artefact standard | **NOT met** | `ARCH-BIZ-artefact-standard` FAIL — 8 mandatory artefact packages open |
| Rework resolved | **NOT met** | `ARCH-BIZ-rework` FAIL — 8 unresolved P0/P1 packages |
| Scope coverage | **NOT met** | `ARCH-BIZ-scope-coverage` FAIL — no approved baseline; the committed verify-project receipt predates the approved baseline; see the live state note |
| Demo credit | **NOT met** | `ARCH-BIZ-demo-credits` FAIL — no accepted deliverable |

## Open items

- **#3861** — WP0 architecture contract and scope baseline (`wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c`), OPEN.
- **#3862** — WP1 Typed ADM artefacts and phase gates (D63) (`wp:e2e77d57-d61a-5f8a-be49-a5b4089644d4`), OPEN.
- Live WBS work packages still open: P5.M1.1 (#3111), P5.M1.2 (#3115), P5.M1.3 (#3116), P5.M1.4
  (#3119), P5.M1.5 (#3121), P5.M2.1 (#3137), P5.M2.2 (#3067).

## Recommendation

**Do not close.** The live project row stays `active`. The first acts are #3861 (approve the
scope baseline and the architecture contract) and #3862 (deliver the typed ADM artefacts and the
phase gate), then the Phase-G compliance review and a fresh scenario-run receipt.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Reference |
|---|---|---|---|
| programme-manager (preparer) | prepared this review; does not approve | 2026-12-28 | this document |
| Architecture Board (reviewer) | not recorded | — | board `01a29282-aab7-7f01-a613-44711e60bc69` |
| SRO | not recorded | — | — |

## Links

- Artefact register: `docs/plans/ARCH-BIZ/artifact-register.md`
- Evidence: `docs/plans/ARCH-BIZ/evidence.md`; receipt `docs/evidence/rework/ARCH-BIZ/scenario-runs.json`
- Acceptance manifest: `acceptance/programme/ARCH-BIZ.toml`
- Plan: `docs/plans/architecture/a3-remediation-plan.json`
