---
document_id: "01a2759d-86e6-7405-b155-b4ddd5d29374"
version: 1
title: "Project WBS — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "project-wbs"
published_at: "2026-12-14T17:49:05.246761+00:00"
---

# Project WBS — BLOG-PROGRAMME the conveyor-native blog programme

## Work packages

The plan set defines the work packages. Phase 1: B01 programme and delivery model, B02
commissioning and claim, B03 research and evidence, B04 dossier data model, B05 divergent
authoring, B06 review and validation, B07 publish and retrieval, B08 engine enablers, B09 content
contract, B10 programme governance. Phase 2: R01 render, R02 figures, R03 ingestion, R04 defects,
R05 integration (unit #1941). Phase 3: R06 framings fan-out, R07 research fan-out, R08 review
convergence, R09 typed evidence, R10 defects, R11 integration (unit #1979). Each article project
adds exactly one work-package card. The project template phases are `commission → research →
draft → review → publish → verify`, and each work package carries its own scenario set.

## Acceptance

Acceptance is scenario-based per work package: B01.1–B01.7, B02.1–B02.6, B03.1–B03.8,
B04.1–B04.7 and the R-plan scenarios, each with a `Verify:` line. The plan-set gate is
`python3 -I scripts/ci/check-blog-plans.py --plan B0N`; action work also runs
`bash scripts/ci/gate-affected.sh`. In the live record every WBS node's `acceptance` array is empty,
so no work-package acceptance has been attached to a WBS row.

## Status

The live record holds 9 WBS nodes (Phase preliminary and Phase a–h), all `status: open`,
`kind: phase`, `job_size: 1`, with empty `acceptance` and `evidence` arrays and no card links. There
is no `work_package`-kind node in this project's WBS. The three project cards are the project-start
analysis and two coach cards, not plan work packages. The determination is that the WBS is a phase
skeleton only: the ten delivery units are specified in `docs/plans/blog/` but not decomposed into
WBS work-package rows, and no WBS node has yet accepted or closed.
The phase skeleton is therefore the only live decomposition; the plan files are the authoritative work-package list until WBS rows are created.
