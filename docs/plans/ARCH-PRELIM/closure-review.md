---
document: ARCH-PRELIM/closure-review
version: 1
status: prepared
project: ARCH-PRELIM
category: closure-review
artifact_kind: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: G
plateau: hld
---

# ARCH-PRELIM — closure review

> **Live state and evidence (read 2026-12-28, after this review was prepared).** The live record carries the approved charter (asset `01a2bbb6-8bf9-78ee-9164-062582658c78`, gate `01a2bbb6-8d08-7357-b646-b3a65732c16d`), the approved scope, schedule and cost baselines (`01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd`, `01a2bbb6-d9e0-7d52-8f8e-3b3610c63e05`, `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88`), the Architecture Board decision `01a2b151-ce88-7987-b7f9-120a99927ae0` on the live delivery contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (v2, declaring `architecture.*` enacting actions) and its Phase-G compliance review `01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent). The scenario-run receipt `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` records every declared scenario passed (exit 0); its `source_sha`, `recorded_at` and `snapshot.git_sha` are the receipt's own fields. Re-probed against a fresh live snapshot at `01b1dd7993fc49a4d125b12f2fc19f737469fded` (manifest generated 2026-12-28T11:13:06Z): `docs/evidence/rework/ARCH-PRELIM.json` now records `ARCH-PRELIM-baseline` and `ARCH-PRELIM-review` as PASS and 6 failures remain (wsjf, demo-credits, artefact-standard, rework, scope-coverage, gate); scope-coverage also reports the scenario-run receipt recorded at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` as stale for this snapshot. The receipt is regenerated once at the final head. The WBS work packages stay open until PR #4338 merges: work-package acceptance needs the merged PR number and merge SHA. The closure gate stays closed: tranche 0 is planned and the tranche exit gate requires every tranche-0 member receipt green at the head sha. Recommendation unchanged: do not close. Evidence: `docs/evidence/architecture-buildout/arch-closure-2026-12-28/`.


Prepared 2026-12-28 from the live record read back with `conveyor-ctl` and from the committed
acceptance receipt. Every id, status and result below is read back; no approval, baseline, review
level or closure decision is manufactured here.

## Project state (as read before the live acts; superseded by the live state note above)

| Fact | Value |
|---|---|
| Live project record | `development_projects` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` — key `ARCH-PRELIM`, status `active`, version 4, tranche 0, ADM phase `preliminary`, `measured_status: proposed` |
| Programme / portfolio | `01a1d039-0d24-7d16-ae52-4841e96ccfac` / `01a2377d-6a8b-7035-a6e1-2ffd1524c337` |
| Contracts | 5 rows: 4 `live` approved + 1 `draft` (`01a2b65a-bcfe-75d6-95a9-64e409ee9872`) |
| Approved architecture artefacts | 20 rows, all `approved`, `model_binding: unbacked` |
| Compliance reviews | 0 (`architecture.reviews_list` `items: []`) |
| Baselines | 0 (`baselines.list` `items: []`; `pm.get.baselines: []`) |
| Charter asset / gates | `charter_asset_id: null`, `gates: []` |
| WBS | 17 nodes (9 phase, 2 milestone, 6 work_package), all `open` |
| Acceptance receipt | `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` — 4/4 passed, exit 0 |
| Plan | A3 entry `docs/plans/architecture/a3-remediation-plan.json` (disposition `re-baselined`, tranche 17 → 0); `meta.plan` `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` |

## Closure statement — what is met and what is not (as read before the live acts; superseded by the live state note above)

**Met (recorded live or executed):**

1. **The four live approved contracts exist**: `request_for_architecture`
   `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` (phase h), `statement_of_architecture_work`
   `01a2ab51-01d4-7076-9b2f-655f40470ccb` (phase a), `delivery_contract`
   `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (phase f), `statement_of_intent`
   `01a2b151-f44d-7651-89b1-40d4f87680e6` (phase g); all requested by
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`.
2. **Twenty approved architecture artefacts** are recorded, across phases preliminary 2, a 4,
   d 7, e 4, g 1, h 2 (catalog 10, diagram 6, matrix 4; psa 6, hld 14); ids in
   `docs/plans/ARCH-PRELIM/artifact-register.md` §2.
3. **The behavioural acceptance passes**: ARCHPRELIM.1–4, all four `passed`, exit 0, in the
   committed receipt (its `snapshot.git_sha` and `source_sha` are the receipt's own fields);
   the proof harness exits 0 at HEAD through ARCM.2/ARCP.2.
4. **The acceptance manifest and scope map exist**: `acceptance/programme/ARCH-PRELIM.toml`, 12
   gate checks, RQ-02, deliverable `c3c6071f-3f90-567e-9303-8a8883898d5c`, 18 declared outputs.
5. **The companion model manifest exists**: `docs/architecture/arch-prelim/manifest.json`
   (`model-artefacts/v1`, order 61; 3 models, 6 artefacts).

**Not met (measured against the live record):**

1. **No approved scope baseline** — `baselines.list` `items: []`; `pm.get.baselines: []`;
   `ARCH-PRELIM-baseline` unmet.
2. **No Phase-G compliance review recorded** — `architecture.reviews_list` `items: []`;
   `ARCH-PRELIM-review` unmet; no compliance level exists to cite.
3. **WBS not accepted** — all 17 live WBS nodes `open`, every acceptance criterion `met: false`,
   WSJF inputs 0.0.
4. **No closure gate** — `pm.get.gates: []`; `charter_asset_id: null`.
5. **The draft preliminary SoAW is unapproved** — `01a2b65a-bcfe-75d6-95a9-64e409ee9872`
   `draft`, version 1, `compliance_gate.status: pending-baseline (A4)`.
6. **Governance charter live-pending** — `docs/plans/architecture/preliminary/design-board-charter.md`
   `prepared`; no live Design Board row claimed.

## Outcome vs acceptance

| Item | Gate | Result |
|---|---|---|
| ARCHPRELIM.1 | typed ADM artefacts are model-backed | PASS — harness `arch_model_artefacts.sh CU3.1`, exit 0 |
| ARCHPRELIM.2 | the ADM phase gate requires the mandatory approved artefacts | PASS — harness `t9_adm_phase_gate.sh ADMP1.1`, exit 0 |
| ARCHPRELIM.3 | a stale model-bound mandatory artefact is reported not-evidenced | PASS — harness `arch_phase_model_stale.sh PGST.1`, exit 0 |
| ARCHPRELIM.4 | the governance baseline is prepared | PASS — harness `governance_followup.sh GOVP.1`, exit 0 |
| Twelve manifest gate checks | `verify-project.py --project ARCH-PRELIM --snapshot <snap>/data` | NOT-RUN in this session; baseline and review unmet on the live record |
| Project closure | closure gate by a distinct approver | NOT MET — no gate recorded, `measured_status: proposed` |

## Outputs

All 18 declared outputs are carried by this pack; live ids are cited only where the live record
returned them. Full mapping: `docs/plans/ARCH-PRELIM/artifact-register.md` §1.

| Output | Pack document | Live record |
|---|---|---|
| project-brief | `docs/plans/ARCH-PRELIM/project-brief.md` | draft |
| inception-analysis | `docs/plans/ARCH-PRELIM/inception-analysis.md` | draft |
| architecture-analysis | `docs/plans/ARCH-PRELIM/architecture-analysis.md` | draft |
| architecture-design | `docs/plans/ARCH-PRELIM/architecture-design.md` | draft |
| architecture-artifact | `docs/plans/ARCH-PRELIM/artifact-register.md` | 20 approved rows |
| statement-of-architecture-work | `docs/plans/ARCH-PRELIM/statement-of-architecture-work.md` | live `01a2ab51-01d4-7076-9b2f-655f40470ccb` |
| delivery-contract | `docs/plans/ARCH-PRELIM/delivery-contract.md` | live `01a2b151-c138-75b7-8c96-fa0fee57ac8e` |
| compliance-review | `docs/plans/ARCH-PRELIM/compliance-review.md` | no review recorded |
| project-wbs / project-baseline / project-registers | `docs/plans/ARCH-PRELIM/project-wbs-baseline-registers.md` | 17 WBS nodes open; no baseline |
| change-control | `docs/plans/ARCH-PRELIM/change-control.md` | CR-A4-01 prepared, unsigned |
| user-stories / acceptance-criteria / definition-of-ready / definition-of-done | `docs/plans/ARCH-PRELIM/user-stories.md`, `acceptance-criteria.md`, `definition-of-ready.md`, `definition-of-done.md` | manifest + receipt |
| evidence | `docs/plans/ARCH-PRELIM/evidence.md` | receipt |
| closure-review | `docs/plans/ARCH-PRELIM/closure-review.md` | this document |

## Open items — tracked work-package anchors

The work is tracked by two OPEN GitHub work-package anchors:

- **#3871** — WP0 — architecture contract and scope baseline (`wp:7198601b-2eda-5630-ad9d-634b193e073e`).
- **#3872** — WP1 — Typed ADM artefacts and phase gates (D63) (RQ-02) (`wp:cfdd6ef2-6ddf-57d0-8a4f-beb5d610b7ff`).

Both are OPEN; neither is discharged by this pack.

## Recommendation

**Do not close ARCH-PRELIM in this session.** Keep the live row `active`. The behavioural
acceptance is green (4/4) and the four live contracts and 20 approved artefacts are recorded, but
the gates that closure reads are not met: no approved scope baseline, no Phase-G compliance
review, WBS not accepted, no closure gate. The closure decision route is the owner/SRO through
the tracked anchors #3871 and #3872 and the tranche 0 roll-up.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Act | Decision | Date |
|---|---|---|---|
| programme-manager (preparer) | prepared this review from the live record and the receipt | prepared | 2026-12-28 |
| programme-architect | contract chain and artefact set recorded live | recorded | 2026-12-25 / 2026-12-26 |
| Architecture Board (reviewer) | no Phase-G review row recorded | not recorded | — |
| Owner / SRO | closure not recommended on current evidence | not recorded | — |

## Links

- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Evidence: `docs/plans/ARCH-PRELIM/evidence.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
- Compliance review: `docs/plans/ARCH-PRELIM/compliance-review.md`
- Acceptance: `acceptance/programme/ARCH-PRELIM.toml`
- Receipt: `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`
- Anchors: #3871, #3872
