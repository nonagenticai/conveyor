---
document: ARCH-PRELIM/closure-review
version: 1
status: published
project: ARCH-PRELIM
category: closure-review
artifact_kind: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: G
plateau: hld
---

# ARCH-PRELIM — Closure review (closed 2026-12-29)

> **Live state and evidence (2026-12-29).** The project is **closed**. Tranche 0 was authorised
> on 2026-12-29T06:45:07Z (tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`, approval
> `01a2be9d-0570-7037-8742-6b108f65d81e`). The live closure chain then ran on 2026-12-29:
> four registers created (risk, issue, assumption, dependency); change request
> `01a2c08e-5055-7fdd-8f73-eb5eb350ed6a` requested and approved; WSJF inputs updated on the WBS
> (17 updates); 6 work packages accepted and deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9`
> accepted; demo credit `01a2c09e-b1eb-7fbc-94e7-6192739b2fff`; 0 profile artefacts created in
> this chain; 7 cards archived; 4 mandatory documents published (project-brief
> `01a2c0a9-b427-7702-8082-368893b28867` 07:22:46Z, project-wbs
> `01a2c0a9-c9ef-760c-9bc1-07454692f3a0` 07:22:59Z, project-registers
> `01a2c0a9-de76-7357-a037-621922d168d5` 07:23:12Z, closure-review
> `01a2c0a9-f3ba-70f7-9130-4fce7a505ce2` 07:23:25Z); the closure gate
> `01a2c0b2-0a47-725c-8c38-21c14ad281fe` (closure asset
> `01a2c0b2-0933-722e-a5c7-3cc22bddadbd`) approved by the human approver; `projects.close`
> approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b`; the project closed at version 6 with
> `measured_status: built`. The re-probed acceptance receipt
> `docs/evidence/rework/ARCH-PRELIM.json` at snapshot
> `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` (generated 2026-12-29T07:24:36Z) is **red**: 14
> checks, 9 pass (project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits,
> scope-coverage) and 5 fail on the programme-wide standards-audit packages —
> `ARCH-PRELIM-product` (1 open P0 package `wbs_accepted_without_verified_dod:ARCH-PRELIM`),
> `ARCH-PRELIM-artefact-standard` (24 mandatory artefact packages open), `ARCH-PRELIM-rework`
> (9 unresolved P0/P1 packages), `gate`, `closed-on-red`. The scenario-run receipt
> `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` was re-recorded at the same snapshot
> (4/4 scenarios passed, exit 0). Those five residuals are the programme-wide standards-audit
> findings and remain open audit packages; they are recorded here honestly, not as nothing open.
> Recommendation: **closed**. Evidence:
> `docs/evidence/architecture-buildout/arch-closure-2026-12-29/` (`SUMMARY.json`, `ARCH-PRELIM/`).

## Project state (closed 2026-12-29)

| Fact | Value |
|---|---|
| Live project record | `development_projects` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` — key `ARCH-PRELIM`, status `closed`, version 6, tranche 0, ADM phase `preliminary`, `measured_status: built` |
| Programme / portfolio | `01a1d039-0d24-7d16-ae52-4841e96ccfac` / `01a2377d-6a8b-7035-a6e1-2ffd1524c337` |
| Contracts | 5 rows: 4 `live` approved + 1 `draft` (`01a2b65a-bcfe-75d6-95a9-64e409ee9872`, the separate preliminary SoAW draft) |
| Approved architecture artefacts | 20 rows, all `approved`, `model_binding: unbacked` |
| Compliance review | `01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent) |
| Baselines | scope `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd`, schedule `01a2bbb6-d9e0-7d52-8f8e-3b3610c63e05`, cost `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88` — approved, snapshot frozen |
| Charter asset / gate | `01a2bbb6-8bf9-78ee-9164-062582658c78` / `01a2bbb6-8d08-7357-b646-b3a65732c16d` |
| WBS | 17 nodes (9 phase, 2 milestone, 6 work_package); 6 work packages accepted |
| Deliverable | `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` — accepted, demo credit `01a2c09e-b1eb-7fbc-94e7-6192739b2fff` |
| Closure | closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved; `projects.close` approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b`; closed 2026-12-29 |
| Acceptance receipt | `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` — 4/4 passed, exit 0, snapshot `5271e6eaa0…` |
| Plan | A3 entry `docs/plans/architecture/a3-remediation-plan.json` (disposition `re-baselined`, tranche 17 → 0); `meta.plan` `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` |

## Closure statement — what is met and what is not (measured 2026-12-29)

**Met (recorded live or executed):**

1. **The four live approved contracts exist**: `request_for_architecture`
   `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` (phase h), `statement_of_architecture_work`
   `01a2ab51-01d4-7076-9b2f-655f40470ccb` (phase a), `delivery_contract`
   `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (phase f), `statement_of_intent`
   `01a2b151-f44d-7651-89b1-40d4f87680e6` (phase g); all requested by
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`.
   The delivery contract is approved by Board decision `01a2b151-ce88-7987-b7f9-120a99927ae0`.
2. **Twenty approved architecture artefacts** are recorded, across phases preliminary 2, a 4,
   d 7, e 4, g 1, h 2 (catalog 10, diagram 6, matrix 4; psa 6, hld 14); ids in
   `docs/plans/ARCH-PRELIM/artifact-register.md` §2.
3. **The behavioural acceptance passes**: ARCHPRELIM.1–4, all four `passed`, exit 0, in the
   committed receipt at snapshot `5271e6eaa0…`; the proof harness exits 0 at HEAD through
   ARCM.2/ARCP.2.
4. **The acceptance manifest and scope map exist**: `acceptance/programme/ARCH-PRELIM.toml`, 12
   gate checks, RQ-02, deliverable `c3c6071f-3f90-567e-9303-8a8883898d5c`, 18 declared outputs.
5. **The companion model manifest exists**: `docs/architecture/arch-prelim/manifest.json`
   (`model-artefacts/v1`, order 61; 3 models, 6 artefacts).
6. **The governance closure is recorded**: approved scope baseline, Phase-G compliance review,
   accepted WBS (6 work packages), closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` and the
   executed `projects.close` approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b`.

**Not met (programme-wide standards-audit residuals at the snapshot):**

1. **Product findings** — `ARCH-PRELIM-product` FAIL: 1 open P0 package
   `wbs_accepted_without_verified_dod:ARCH-PRELIM`.
2. **Artefact standard** — `ARCH-PRELIM-artefact-standard` FAIL: 24 mandatory artefact packages
   open.
3. **Rework resolved** — `ARCH-PRELIM-rework` FAIL: 9 unresolved P0/P1 packages.
4. **Manifest gate** — `gate` FAIL: product, artefact-standard and rework checks did not pass.
5. **Closed on green** — `closed-on-red` FAIL: the project is closed on a red manifest.

## Outcome vs acceptance

| Item | Gate | Result |
|---|---|---|
| ARCHPRELIM.1 | typed ADM artefacts are model-backed | PASS — harness `arch_model_artefacts.sh CU3.1`, exit 0 |
| ARCHPRELIM.2 | the ADM phase gate requires the mandatory approved artefacts | PASS — harness `t9_adm_phase_gate.sh ADMP1.1`, exit 0 |
| ARCHPRELIM.3 | a stale model-bound mandatory artefact is reported not-evidenced | PASS — harness `arch_phase_model_stale.sh PGST.1`, exit 0 |
| ARCHPRELIM.4 | the governance baseline is prepared | PASS — harness `governance_followup.sh GOVP.1`, exit 0 |
| Twelve manifest gate checks | `verify-project.py --project ARCH-PRELIM --snapshot <snap>/data` | 9 of 14 checks pass; 5 standards-audit residuals red |
| Project closure | closure gate by a distinct approver | MET — closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved; `measured_status: built` |

## Outputs

All 18 declared outputs are carried by this pack; live ids are cited only where the live record
returned them. Full mapping: `docs/plans/ARCH-PRELIM/artifact-register.md` §1.

| Output | Pack document | Live record |
|---|---|---|
| project-brief | `docs/plans/ARCH-PRELIM/project-brief.md` | published `01a2c0a9-b427-7702-8082-368893b28867` |
| inception-analysis | `docs/plans/ARCH-PRELIM/inception-analysis.md` | pack document |
| architecture-analysis | `docs/plans/ARCH-PRELIM/architecture-analysis.md` | pack document |
| architecture-design | `docs/plans/ARCH-PRELIM/architecture-design.md` | pack document |
| architecture-artifact | `docs/plans/ARCH-PRELIM/artifact-register.md` | 20 approved rows |
| statement-of-architecture-work | `docs/plans/ARCH-PRELIM/statement-of-architecture-work.md` | live `01a2ab51-01d4-7076-9b2f-655f40470ccb` |
| delivery-contract | `docs/plans/ARCH-PRELIM/delivery-contract.md` | live `01a2b151-c138-75b7-8c96-fa0fee57ac8e` |
| compliance-review | `docs/plans/ARCH-PRELIM/compliance-review.md` | review `01a2bbb7-8237-7d5c-8594-82248cb1e536` |
| project-wbs / project-baseline / project-registers | `docs/plans/ARCH-PRELIM/project-wbs-baseline-registers.md` | published `01a2c0a9-c9ef-760c-9bc1-07454692f3a0` / `01a2c0a9-de76-7357-a037-621922d168d5`; baseline `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` |
| change-control | `docs/plans/ARCH-PRELIM/change-control.md` | change `01a2c08e-5055-7fdd-8f73-eb5eb350ed6a` approved |
| user-stories / acceptance-criteria / definition-of-ready / definition-of-done | `docs/plans/ARCH-PRELIM/user-stories.md`, `acceptance-criteria.md`, `definition-of-ready.md`, `definition-of-done.md` | manifest + receipt |
| evidence | `docs/plans/ARCH-PRELIM/evidence.md` | receipt |
| closure-review | `docs/plans/ARCH-PRELIM/closure-review.md` | this document; published `01a2c0a9-f3ba-70f7-9130-4fce7a505ce2` |

## Open items

None.

## Recommendation

**Closed.** The project was closed on 2026-12-29 after the tranche-0 authorisation and the live
closure chain (closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved by the human
approver; `projects.close` approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b`). The closure
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard,
rework, gate, closed-on-red), which stay open as audit packages.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Act | Decision | Date |
|---|---|---|---|
| programme-manager (preparer) | prepared this review from the live record and the receipt | prepared | 2026-12-29 |
| programme-architect | contract chain and artefact set recorded live | recorded | 2026-12-25 / 2026-12-26 |
| Architecture Board (reviewer) | contract approved; compliance review recorded | recorded | 2026-12-29 |
| Owner / SRO | closure gate approved; `projects.close` approved | approved | 2026-12-29 |

## Links

- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Evidence: `docs/plans/ARCH-PRELIM/evidence.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
- Compliance review: `docs/plans/ARCH-PRELIM/compliance-review.md`
- Acceptance: `acceptance/programme/ARCH-PRELIM.toml`
- Receipt: `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRELIM/`
