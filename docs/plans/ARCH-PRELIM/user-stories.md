---
document: ARCH-PRELIM/user-stories
version: 1
status: draft
project: ARCH-PRELIM
category: user-stories
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — user stories

The canonical acceptance scenarios of ARCH-PRELIM are the four manifest scenarios ARCHPRELIM.1–4
in `acceptance/programme/ARCH-PRELIM.toml`, bound to the offline proof harness
`scripts/ci/tests/arch_projects_acceptance_proof.sh`. The 31 prior ARCH-CU scenario ids recorded
in the A3 plan are dropped from the manifest by the recorded decision (conveyor#4299, P2.1) and
no test in the repository binds them.

## Stories

### US-1 — Typed ADM artefacts are model-backed

As a programme architect, I want typed ADM artefacts to bind a published model revision and be
verified from committed source and tests, so that an artefact cannot claim a model binding that
is draft, foreign or stale.

- Scenario: `ARCHPRELIM.1` — harness `arch_model_artefacts.sh CU3.1`.
- Story source: draft contract `01a2b65a-bcfe-75d6-95a9-64e409ee9872` (`mandatory_artefacts`,
  `capability: C-02`, `requirements: ["RQ-02"]`).

### US-2 — The ADM phase gate requires mandatory approved artefacts

As an Architecture Board reviewer, I want the ADM phase gate to require the mandatory approved
artefacts before a phase advances, so that a phase cannot be marked evidenced without its
artefacts.

- Scenario: `ARCHPRELIM.2` — harness `t9_adm_phase_gate.sh ADMP1.1`.
- Story source: live delivery contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e`
  (`compliance_method.phase_g_gate`).

### US-3 — A stale model-bound artefact is not-evidenced

As a programme manager, I want a model-bound stale mandatory artefact reported not-evidenced in
phase progress, so that republishing a model invalidates the evidence until the artefact is
re-bound.

- Scenario: `ARCHPRELIM.3` — harness `arch_phase_model_stale.sh PGST.1`.
- Story source: `docs/plans/architecture/preliminary/governance-baseline.md` §5.

### US-4 — The governance baseline is prepared

As a programme owner, I want the Design Board charter, the PR-ARCH procedures and the waiver
review calendar prepared and evidenced, so that the governance baseline the contract chain reads
exists.

- Scenario: `ARCHPRELIM.4` — harness `governance_followup.sh GOVP.1`.
- Story source: `docs/plans/architecture/preliminary/governance-baseline.md` §1–§4; procedures
  `docs/plans/procedures/architecture-and-pm-procedures.md`.

## Delivery items in the live WBS

The six live WBS work packages (`wbs.list`, 2026-12-28) name their own verify scenarios:

| Work package | Issue | Verify scenarios |
|---|---|---|
| P1.M1.1 — architecture governance baseline | #3153 | GOVP.1, GOVP.2, GOVP.3 |
| P1.M1.2 — maturity and skills assessment surface | #3154 | MSH.1, MSH.2 |
| P1.M1.3 — RCDA procedure drafts and runway backlog | #3155 | RCDAP.1, RCDAP.2 |
| P1.M1.4 — harness skills and runtime agent-layer wiring | #3156 | PREAG.1, PREAG.2 |
| P1.M2.1 — mandatory artefact metadata | #3152 | METAENF.1, METAENF.2 |
| P1.M2.2 — ADM phase coverage gaps | #3157 | ADMC.1, ADMC.2, ADMC.3 |

All six were accepted on 2026-12-29. The two work-package anchors #3871 (WP0 — architecture
contract and scope baseline) and #3872 (WP1 — Typed ADM artefacts and phase gates (D63) (RQ-02))
were discharged; the project closed on 2026-12-29 (version 6, `measured_status: built`).

## Verify

`bash scripts/ci/tests/arch_projects_acceptance_proof.sh <scenario-id>`;
`python3 scripts/verify-project.py --project ARCH-PRELIM --snapshot <snap>/data`.
Receipt: `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`.
