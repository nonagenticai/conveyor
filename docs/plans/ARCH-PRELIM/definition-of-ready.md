---
document: ARCH-PRELIM/definition-of-ready
version: 1
status: draft
project: ARCH-PRELIM
category: definition-of-ready
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — definition of ready (INVEST)

The delivery-item standard of `docs/SPEC_V2.md` §5.8, applied to the four manifest scenarios
ARCHPRELIM.1–4 and the six live WBS work packages.

## INVEST rows

| Criterion | Evidence |
|---|---|
| Independent | The four scenarios run offline through `scripts/ci/tests/arch_projects_acceptance_proof.sh`; each delegates to a committed harness (`arch_model_artefacts.sh CU3.1`, `t9_adm_phase_gate.sh ADMP1.1`, `arch_phase_model_stale.sh PGST.1`, `governance_followup.sh GOVP.1`) and touches no network, clock, database or compile. |
| Negotiable | The outcome is fixed by the manifest gate sentence and the twelve gate checks; the pack prose and document split are drafts. |
| Valuable | The gate sentence in `acceptance/programme/ARCH-PRELIM.toml` names the measured gap: typed ADM artefacts are model-backed, the ADM phase gate requires the mandatory approved artefacts before a phase advances, a stale model-bound artefact is reported not-evidenced, and the governance baseline is prepared. |
| Estimable | Baseline is the committed tree at `source_sha` `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`; the manifest, harness and receipt already exist (`acceptance/programme/ARCH-PRELIM.toml`, `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`). |
| Small | One project, four behavioural scenarios, one acceptance manifest and one pack folder `docs/plans/ARCH-PRELIM/`. |
| Testable | Every scenario has a unique `@verify` id (`ARCHPRELIM.1`–`ARCHPRELIM.4`) and a command; the twelve gate checks are executable by `verify-project.py --project ARCH-PRELIM`. |

## Dependencies

- `RQ-02` and capability C-02 Enterprise architecture design (ADM) — the requirement and capability
  the project delivers (A3 plan entry; draft contract `01a2b65a-bcfe-75d6-95a9-64e409ee9872`).
- Tranche 0 placement confirmed by owner decision OD-27 (2026-12-27).
- Governance baseline `docs/plans/architecture/preliminary/governance-baseline.md` (adopted
  2026-12-19, P-BA-06) and RCDA practice `docs/plans/architecture/preliminary/rcda-practice.md`
  (adopted 2026-12-19, P-BA-07).
- Live contracts: `01a2ab51-01d4-7076-9b2f-655f40470ccb` (SoAW), `01a2b151-c138-75b7-8c96-fa0fee57ac8e`
  (delivery contract), `01a2b151-f44d-7651-89b1-40d4f87680e6` (SoI), `01a2ab51-3d24-73b6-9fc9-53b2367a08f4`
  (RfA).

## Work packages (live WBS, closed 2026-12-29)

| Work package | Issue | Verify scenarios | Acceptance |
|---|---|---|---|
| P1.M1.1 | #3153 | GOVP.1–3 | accepted 2026-12-29 |
| P1.M1.2 | #3154 | MSH.1–2 | accepted 2026-12-29 |
| P1.M1.3 | #3155 | RCDAP.1–2 | accepted 2026-12-29 |
| P1.M1.4 | #3156 | PREAG.1–2 | accepted 2026-12-29 |
| P1.M2.1 | #3152 | METAENF.1–2 | accepted 2026-12-29 |
| P1.M2.2 | #3157 | ADMC.1–3 | accepted 2026-12-29 |

All six were accepted on 2026-12-29. The two work-package anchors #3871 and #3872 were
discharged.

## Closure evidence (2026-12-29)

- Scope baseline `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` approved (snapshot frozen); closure gate
  `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved.
- The four WSJF inputs were recorded on all 17 live WBS nodes (17 WSJF updates).
- Phase-G compliance review `01a2bbb7-8237-7d5c-8594-82248cb1e536` recorded (level consistent).
- The project closed on 2026-12-29 (version 6, `measured_status: built`). The programme-wide
  standards-audit packages (product, artefact-standard 24, rework 9, gate, closed-on-red) remain
  open audit packages.
