---
document: ARCH-MODEL/compliance-review
version: 1
status: prepared
project: ARCH-MODEL
category: compliance-review
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Phase-G compliance review (prepared, not recorded)

> **No live compliance review exists.** `architecture.reviews_list` for
> `01a29282-86e1-788b-8aaf-0b0dae1aa37d` returns `items: []` (read 2026-12-28). This document is
> the prepared review; it records no level, no reviewer and no approval. The level is determined
> only when a live review row is recorded against a live, approved delivery contract.

## 1. Subject

The Phase-G compliance review's subject is a **live delivery contract** for the project. None
exists: `architecture.contracts_list` returns one contract, the draft
`statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61` (`approval_id: null`,
`approved_at: null`, `approved_by: null`). The contract body names the compliance gate:
`artefact: compliance_review`, `phase: g`, `gate: null`, `status: pending-baseline (A4)`.

- **Not the subject:** the Statement of Architecture Work
  (`docs/plans/ARCH-MODEL/statement-of-architecture-work.md`).
- **Live project:** `01a29282-86e1-788b-8aaf-0b0dae1aa37d` — ARCH-MODEL, active, version 4,
  tranche 0, ADM phase `a`, plateau `psa`, `measured_status: proposed`.
- **Precondition:** a live, approved delivery contract and an approved scope baseline. Both are
  absent (`baselines.list` → `items: []`).

## 2. Evidence to assemble

| Evidence | State (read 2026-12-28) |
|---|---|
| Acceptance manifest `acceptance/programme/ARCH-MODEL.toml` | present: 12 gate checks, 6 scenarios ARCHMODEL.1–6, scope map |
| Scenario receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json` | present: six runs passed, exit 0, source_sha `843619a91a910b3b93a50eab876e2c3a9826dd12`; ARCP.2 digests match HEAD |
| Proof harness `scripts/ci/tests/arch_projects_acceptance_proof.sh` | present; ARCHMODEL.1–6 bound to six canonical harnesses |
| Programme model mirror `docs/architecture/programme/manifest.json` | present: `status: published`, `content_hash: 2bceed08…f4308` |
| Approved scope baseline | absent — `baselines.list` → `items: []` |
| Approved delivery contract | absent — only the draft SoAW `01a2b65a-…` |
| Approved `architecture_artifact` rows (4 mandatory types) | absent — `architecture.artifacts_list` → `items: []` |
| Phase-G review row | absent — `architecture.reviews_list` → `items: []` |
| Waivers | absent — `architecture.waivers_list` → `items: []` |

## 3. Evidence table

| Artefact | Live id | Status | Evidence ref |
|---|---|---|---|
| ARCH-MODEL-A0 project-brief | not recorded | draft | `docs/plans/ARCH-MODEL/project-brief.md` |
| ARCH-MODEL-A1 evidence | not recorded | prepared | `docs/plans/ARCH-MODEL/evidence.md` |
| ARCH-MODEL-A2 inception-analysis | not recorded | draft | `docs/plans/ARCH-MODEL/inception-analysis.md` |
| ARCH-MODEL-A3 architecture-analysis | not recorded | draft | `docs/plans/ARCH-MODEL/architecture-analysis.md` |
| ARCH-MODEL-A4 architecture-design | not recorded | draft | `docs/plans/ARCH-MODEL/architecture-design.md` |
| ARCH-MODEL-A5 architecture-artifact | not recorded | draft | `docs/plans/ARCH-MODEL/artifact-register.md` |
| ARCH-MODEL-A6 statement-of-architecture-work | `01a2b65a-a979-74f9-9901-3c96b2186b61` (draft) | draft | `docs/plans/ARCH-MODEL/statement-of-architecture-work.md` |
| ARCH-MODEL-A7 delivery-contract | not recorded | draft | `docs/plans/ARCH-MODEL/delivery-contract.md` |
| ARCH-MODEL-A8 compliance-review | not recorded | prepared | this file |
| ARCH-MODEL-A9 project-wbs | not recorded | draft | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` |
| ARCH-MODEL-A10 project-baseline | not recorded | draft | same file (baseline) |
| ARCH-MODEL-A11 project-registers | not recorded | draft | same file + `artifact-register.md` |
| ARCH-MODEL-A12 change-control | not recorded | draft | `docs/plans/ARCH-MODEL/change-control.md` |
| ARCH-MODEL-A13–A16 user-stories … definition-of-done | not recorded | draft / prepared | `docs/plans/ARCH-MODEL/user-stories.md`, `acceptance-criteria.md`, `definition-of-ready.md`, `definition-of-done.md` |
| ARCH-MODEL-A17 closure-review | not recorded | prepared | `docs/plans/ARCH-MODEL/closure-review.md` |

## 4. Review method — not executed

The review cannot be executed until a live delivery contract and an approved scope baseline
exist. What is measurable now: the six acceptance scenarios pass offline at HEAD and the receipt
binds the manifest and harness digests (ARCP.2 passes). What is not measurable: the live-record
checks of the manifest (project_baseline, contract, review, pi_cadence, wsjf, demo_credits,
product_findings, artefact_standard, rework_resolution).

## 5. Level determination

**None determined.** No `architecture_compliance_review` row exists. No level from the closed set
(`irrelevant`, `consistent`, `compliant`, `conformant`, `fully_conformant`, `non_conformant`) is
claimed here.

## 6. What this document does not decide

- No waiver is requested or accepted.
- No owner, SRO or Board signature is claimed.
- No closure: this review informs `closure-review.md`, which records the open anchors #3868,
  #3869, #3870.

## 7. Sign-off

| Role | Act | Decision | Date | Live reference |
|---|---|---|---|---|
| programme-architect (preparer) | prepared this review and the evidence list | prepared | not recorded | none — review row absent |
| Board (reviewer) | reviewed the artefact set and determined a level | not recorded | not recorded | `architecture.reviews_list` → `items: []` |

## 8. Links

- Register: `docs/plans/ARCH-MODEL/artifact-register.md`
- Delivery contract: `docs/plans/ARCH-MODEL/delivery-contract.md`
- Evidence: `docs/plans/ARCH-MODEL/evidence.md`
- Closure review: `docs/plans/ARCH-MODEL/closure-review.md`
- Anchors: #3868, #3869, #3870
