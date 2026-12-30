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

T0 delivery of the CONTENT work packages in one carrier PR (issue #4339), absorbing the two claimed
CONTENT slices (#3896, #3897) and closing the three CONTENT work-package anchors
#3896, #3897, #3898.

## Scope delivered

| Work package | Requirement | Output | Anchor |
|---|---|---|---|
| `95abe964-c573-5ab7-82dc-0ce7861ac834` | CON-01 | `CONTENT:architecture-design` | #3896 |
| `ca41a0f6-a36f-5175-b795-5b0462f8a493` | CON-01 | `CONTENT:project-brief` | #3897 |
| `0fffd312-8f43-57a7-803b-d28da9d4a8e7` | RQ-08 | `CONTENT:inception-analysis` | #3898 |

Deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f` carries the 18 declared outputs of the A3 plan.

## Absorbed claimed slices

- #3896 (`issue/3896-content-wp0-contract-baseline` @ `c9491467ab`): `seed/programme-definition.json`
  tranche-15 exit text now names CONTENT, closing the CONTENT.12 continuity gap.
- #3897 (`issue/3897-content-wp1-video-render-deferred` @ `a235281a9c`): CONTENT.10 bound to the
  behavioural offline harness `content_wp4.sh contentwp4.10`; the binding is kept in the
  manifest's CONTENT.10 check and in the proof harness.

## Acceptance

- `acceptance/programme/CONTENT.toml`: evidence_class `behavioural`; 29 gate checks
  including `CONTENT-scope-coverage`; 13 scenarios bound to
  `scripts/ci/tests/blog_content_projects_acceptance_proof.sh`; no `[[scope]]` row,
  because no scenario tests the whole subject of a scope item. Requirements CON-01, RQ-08, deliverable
  `724327ce-b3e2-56ed-83fc-be2c8f937d8f` and the 18 declared outputs are open gaps, named with
  their reasons in the manifest.
- CONTENT.4–13 check commands bind the committed offline harnesses `content_wp2.sh`,
  `content_wp3.sh`, `content_wp4.sh`, `content_wp5.sh` and `check-content-plan.py --continuity`;
  the file-existence paperwork checks are gone.
- CONTENT.1–3 keep the CI-evidence-pin check path (no pin is recorded at the design-pack snapshot
  SHA, so those checks stay honestly red); their scenarios are proved offline by the proof
  harness and the receipt.
- `docs/evidence/rework/CONTENT/scenario-runs.json`: scenario-runs/v1 receipt at the design-pack
  snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` with every scenario passing.
- `docs/plans/CONTENT/`: 16 documents covering the 18 declared outputs.

## Definition of done

Every scenario in `docs/plans/CONTENT/definition-of-done.md` passes at the PR head; the proof
harness, the manifest-coverage fixture (BCMC.1–3) and the closure-package fixture (BCPC.1–2)
exit 0.

## Exclusions

The live-record closure acts — approved scope baseline, contract approval, Phase-G compliance
review, WBS acceptance, closure gate and project close — are owner or delegated-approver acts
recorded through the operator path, not by this delivery.
