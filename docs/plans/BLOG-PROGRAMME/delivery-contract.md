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

The acceptance manifest, proof harness, receipt and closure package for the four BLOG-PROGRAMME work
packages (issue #4339; anchors #3879, #3880, #3881, #3882). The manifest, the harness, the fixtures and these documents reached `main` on 2026-12-29 in PR #4338
(`5271e6eaa0`). The project's own PR #4341 (issue #4339) was closed without a merge. Follow-up
corrections are part of issue #4451.

As read on 2026-12-30: the GitHub anchor issues are closed, and the work packages are open in the A3 plan
and on the live record.

## Work packages and their open scope

What this delivery wrote is one document for each work package. No work package is accepted, and no
scenario tests the whole subject of its requirement, so CON-01, RQ-08 and RQ-13 are not delivered here.

| Work package | Requirement in the A3 plan | State of the requirement | Document written | Anchor |
|---|---|---|---|---|
| `14dd8deb-0164-57fe-9386-81ba4cd792a3` | CON-01 | not mapped | `BLOG-PROGRAMME:architecture-design` | #3879 |
| `e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f` | CON-01 | not mapped | `BLOG-PROGRAMME:project-brief` | #3880 |
| `f1c8094c-a9c8-5220-86ba-12cfd4d057eb` | RQ-08 | not mapped | `BLOG-PROGRAMME:evidence` | #3881 |
| `15a7ec2d-ac73-5925-bc0b-34ef82b96281` | RQ-13 | not mapped | `BLOG-PROGRAMME:inception-analysis` | #3882 |

Deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26` carries the 18 declared outputs of the A3 plan. It is
open and not mapped.

## Acceptance

- `acceptance/programme/BLOG-PROGRAMME.toml`: evidence_class `behavioural`; 15 gate checks
  including `BLOG-PROGRAMME-capability-gate` and `BLOG-PROGRAMME-scope-coverage`; 7 scenarios bound
  to `scripts/ci/tests/blog_content_projects_acceptance_proof.sh`; no `[[scope]]` row,
  because no scenario tests the whole subject of a scope item. Requirements CON-01, RQ-08, RQ-13, deliverable
  `a84b6841-10c7-5f67-81c2-cefe3840fe26` and the 18 declared outputs are open gaps, named with
  their reasons in the manifest.
- `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json`: scenario-runs/v1 receipt. On 2026-12-30 at `7a5d97c6b1`
  it was recorded at the design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`, 7 of 7 passed. The
  manifest and the proof harness had changed after the recording, so BCPC.2 exited 1 at that commit.
- `docs/plans/BLOG-PROGRAMME/`: 16 documents covering the 18 declared outputs.
- Gate check `BLOG-PROGRAMME-capability-gate` runs `python3 -I scripts/check-blog-programme-gate.py
  --self-test`: `scripts/ci/check-blog-plans.py` and `scripts/model-artefacts.py --check
  --project BLOG-PROGRAMME` both exit 0, the ten area plans and register records exist, and six sha256-pinned
  non-ignored production-seam tests are bound.
- Gate check `BLOG-PROGRAMME-ci-evidence-pin` requires the CI run in which the 7 Rust tests of svc-32.1
  to .4 passed (run 52526366282 at `bded11bbf2`).
- The pin file of the capability gate,
  `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json`, was refreshed for `blog_seam_variable.rs` after
  #4275 changed it.

## Definition of done

Every scenario in `docs/plans/BLOG-PROGRAMME/definition-of-done.md` passes at the PR head; the proof harness, the
manifest-coverage fixture (BCMC.1–3) and the closure-package fixture (BCPC.1–2) exit 0. Not met on
2026-12-30 at `7a5d97c6b1`: BCPC.2 exited 1, because the receipts were older than the manifest and the
harness.

## Exclusions

The live-record acts — WBS acceptance, the closure gate and the project close — are owner or
delegated-approver acts recorded through the operator path, not by this delivery. The baselines, the
delivery contract and the Phase-G review were recorded there on 2026-12-29. The P2 output commit
provenance gap stays OPEN.
