---
document_id: "01a27596-af0e-70b9-a84b-ba2f12c6fd09"
version: 1
title: "Definition of done — S18 Kata continuous improvement (retrospective, 2026-11-28)"
project: "S18"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:40:41.174929+00:00"
---

# Definition of done — S18 Kata continuous improvement (retrospective, Phase G)

## Acceptance criteria

The plan's §7 gate is the acceptance: cargo test -p conveyor-api --test benchmark_arm for the producer and its three failure classes, cargo test -p conveyor-api --test benchmark_trend for the exact McNemar between two versions of one subject, cargo test -p conveyor-server --test benchmark_improvement for the job's person-equivalent calls, the OpenAPI lock, the workspace suite and clippy. A green product gate is the build lane's to report.

## Evidence at completion

The evidence is the record of this pack at the pinned 2026-11-28 snapshot: nine document categories, the seven Phase A–D artefacts, the registers, the delivery contract, the WBS row with its four typed WSJF inputs 9, 6, 9 and 13, and the corrected Requirements Catalog states. The four named suites — crates/api/tests/benchmark_arm.rs, crates/api/tests/benchmark_trend.rs, apps/server/tests/benchmark_improvement.rs and apps/web/e2e/improvement.spec.ts — are the tree evidence; no product receipt is claimed.

## Repo gate

The change is docs-only inside one worktree: the content checker at the pinned snapshot must pass, the JSON must stay parseable with nine unique document categories, and the repository's own preflight and CI are the compile and lint verdict at the exact head. No compiling cargo command is run locally under the 2026-11-20 owner direction, and no other pack or issue is touched.

## Merge and closure

The unit is one branch and one pull request against the issue's lane; this pack does not merge or close it. The project stays active, the tranche-9 question stays with the sponsoring group, and the live kata proof stays with issue #12. Closure is claimed only when the receipt is green and the tranche review accepts it, neither of which this pack performs.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #12 — S18 — executor-backed producers and the real improvement loop
  - #30 — S18: the real improvement-loop proof at one deployed revision
  - #938 — benchmark: the baseline arm refuses 5 of 12 cases on a 64 KiB source cap
  - #954 — programme: tranche 9 — S18, S20, S21 packs, readiness and S20's closure review
  - #1151 — bug: a deploy roll's leaked claims spend the producer's attempt budget, so cases are written no_attempt
  - … and 1 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b24-0fd2-7322-b8a1-2711dde7b51a.html`.
