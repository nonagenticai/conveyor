---
document: CONTENT/delivery-contract
version: 1
status: draft
project: CONTENT
category: delivery-contract
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: delivery-contract
phase: a
plateau: psa
---

# CONTENT — Content production — Delivery contract

## Delivery unit

The acceptance manifest, proof harness, receipt and closure package for the three CONTENT work
packages (issue #4339; anchors #3896, #3897, #3898). The manifest, the harness, the fixtures and these documents reached `main` on 2026-12-29 in PR #4338
(`5271e6eaa0`). The project's own PR #4341 (issue #4339) was closed without a merge. Follow-up
corrections are part of issue #4451.

As read on 2026-12-30: the GitHub anchor issues are closed, and the work packages are open in the A3 plan
and on the live record.

## Work packages and their open scope

What this delivery wrote is one document for each work package. No work package is accepted, and no
scenario tests the whole subject of its requirement, so CON-01 and RQ-08 are not delivered here.

| Work package | Requirement in the A3 plan | State of the requirement | Document written | Anchor |
|---|---|---|---|---|
| `95abe964-c573-5ab7-82dc-0ce7861ac834` | CON-01 | not mapped; CONTENT.10 tests a part | `CONTENT:architecture-design` | #3896 |
| `ca41a0f6-a36f-5175-b795-5b0462f8a493` | CON-01 | not mapped; CONTENT.10 tests a part | `CONTENT:project-brief` | #3897 |
| `0fffd312-8f43-57a7-803b-d28da9d4a8e7` | RQ-08 | not mapped | `CONTENT:inception-analysis` | #3898 |

Deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f` carries the 18 declared outputs of the A3 plan. It is
open and not mapped.

## Earlier claimed slices

- #3896 (`issue/3896-content-wp0-contract-baseline` @ `c9491467ab`) named CONTENT in the tranche-15 exit
  text. That change is not on `main`: `seed/programme-definition.json` names CONTENT in the tranche-0
  projects instead, and CONTENT.12 checks that.
- #3897 (`issue/3897-content-wp1-video-render-deferred` @ `a235281a9c`) bound CONTENT.10 to the offline
  harness `content_wp4.sh contentwp4.10`. The binding is in the manifest and in the proof harness; the
  check now also requires the CI evidence pin.

## Acceptance

- `acceptance/programme/CONTENT.toml`: evidence_class `behavioural`; 29 checks, 27 of them gate checks,
  including `CONTENT-scope-coverage`; 13 scenarios bound to
  `scripts/ci/tests/blog_content_projects_acceptance_proof.sh`; no `[[scope]]` row,
  because no scenario tests the whole subject of a scope item. Requirements CON-01, RQ-08, deliverable
  `724327ce-b3e2-56ed-83fc-be2c8f937d8f` and the 18 declared outputs are open gaps, named with
  their reasons in the manifest.
- CONTENT.4–11 and CONTENT.13 run the committed offline harnesses `content_wp2.sh`, `content_wp3.sh`,
  `content_wp4.sh` and `content_wp5.sh`. CONTENT.12 runs `check-content-plan.py --continuity`. No
  CONTENT.1–13 check only tests that a file exists.
- CONTENT.1–11 and CONTENT.13 also require the CI evidence pin
  `docs/evidence/rework/CONTENT/ci-evidence.json`: their 26 Rust tests passed in merge_group run
  52672690626 at `ccadabac0b`.
- `docs/evidence/rework/CONTENT/scenario-runs.json`: scenario-runs/v1 receipt. On 2026-12-30 at `7a5d97c6b1`
  it was recorded at the design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`, 13 of 13 passed. The
  manifest and the proof harness had changed after the recording, so BCPC.2 exited 1 at that commit.
- `docs/plans/CONTENT/`: 16 documents covering the 18 declared outputs.

## Definition of done

Every scenario in `docs/plans/CONTENT/definition-of-done.md` passes at the PR head; the proof harness, the
manifest-coverage fixture (BCMC.1–3) and the closure-package fixture (BCPC.1–2) exit 0. Not met on
2026-12-30 at `7a5d97c6b1`: BCPC.2 exited 1, because the receipts were older than the manifest and the
harness.

## Exclusions

The live-record acts — WBS acceptance, the closure gate and the project close — are owner or
delegated-approver acts recorded through the operator path, not by this delivery. The baselines, the
delivery contract and the Phase-G review were recorded there on 2026-12-29.
