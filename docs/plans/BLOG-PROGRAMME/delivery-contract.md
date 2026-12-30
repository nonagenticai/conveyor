---
document: BLOG-PROGRAMME/delivery-contract
version: 1
status: draft
project: BLOG-PROGRAMME
category: delivery-contract
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: delivery-contract
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Delivery contract

## Delivery unit

T0 delivery of the BLOG-PROGRAMME work packages in one carrier PR (issue #4339), absorbing the two claimed
CONTENT slices (#3896, #3897) and closing the four BLOG-PROGRAMME work-package anchors #3879, #3880, #3881, #3882.

## Scope delivered

| Work package | Requirement | Output | Anchor |
|---|---|---|---|
| `14dd8deb-0164-57fe-9386-81ba4cd792a3` | CON-01 | `BLOG-PROGRAMME:architecture-design` | #3879 |
| `e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f` | CON-01 | `BLOG-PROGRAMME:project-brief` | #3880 |
| `f1c8094c-a9c8-5220-86ba-12cfd4d057eb` | RQ-08 | `BLOG-PROGRAMME:evidence` | #3881 |
| `15a7ec2d-ac73-5925-bc0b-34ef82b96281` | RQ-13 | `BLOG-PROGRAMME:inception-analysis` | #3882 |

Deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26` carries the 18 declared outputs of the A3 plan.

## Acceptance

- `acceptance/programme/BLOG-PROGRAMME.toml`: evidence_class `behavioural`; 13 gate checks
  including `BLOG-PROGRAMME-capability-gate` and `BLOG-PROGRAMME-scope-coverage`; 7 scenarios bound
  to `scripts/ci/tests/blog_content_projects_acceptance_proof.sh`; no `[[scope]]` row,
  because no scenario tests the whole subject of a scope item. Requirements CON-01, RQ-08, RQ-13, deliverable
  `a84b6841-10c7-5f67-81c2-cefe3840fe26` and the 18 declared outputs are open gaps, named with
  their reasons in the manifest.
- `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json`: scenario-runs/v1 receipt at the design-pack
  snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` with every scenario passing.
- `docs/plans/BLOG-PROGRAMME/`: 16 documents covering the 18 declared outputs.
- Gate check `BLOG-PROGRAMME-capability-gate` runs `python3 -I scripts/check-blog-programme-gate.py
  --self-test`: `scripts/ci/check-blog-plans.py` and `scripts/model-artefacts.py --check
  --project BLOG-PROGRAMME` both exit 0, the ten area plans and register records exist, and six sha256-pinned
  non-ignored production-seam tests are bound. The pin file
  `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json` was refreshed for `blog_seam_variable.rs` after
  #4275 changed it.

## Definition of done

Every scenario in `docs/plans/BLOG-PROGRAMME/definition-of-done.md` passes at the PR head; the proof
harness, the manifest-coverage fixture (BCMC.1–3) and the closure-package fixture (BCPC.1–2)
exit 0.

## Exclusions

The live-record closure acts — approved scope baseline, contract approval, Phase-G compliance
review, WBS acceptance, closure gate and project close — are owner or delegated-approver acts
recorded through the operator path, not by this delivery. The P2 output commit provenance gap
(#2918) stays OPEN.
