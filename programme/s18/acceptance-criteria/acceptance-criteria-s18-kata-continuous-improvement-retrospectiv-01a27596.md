---
document_id: "01a27596-a907-75b1-a4d8-436c46a80f04"
version: 1
title: "Acceptance criteria — S18 Kata continuous improvement (retrospective, 2026-11-28)"
project: "S18"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:40:39.493787+00:00"
---

# Acceptance criteria — S18 Kata continuous improvement (retrospective, Phase G)

## Scenarios

Six scenarios carry S18: the arm's pre-first-case refusal, the no_attempt classification, the exact McNemar between two versions of one subject, the refusal of a non-comparable run, the improvement job's start-wait-compare-record sequence, and the dead job that does not hold a run. Each maps to a requirement in the pack's Requirements Catalog and to one of the plan's §7 gate steps or §8 traps, so no scenario is asserted without an owning clause.

## Verify commands

The plan's gate is cargo test -p conveyor-api --test benchmark_arm, cargo test -p conveyor-api --test benchmark_trend, cargo test -p conveyor-server --test benchmark_improvement, the --print-openapi --check-lock command, the workspace test suite and clippy. The web contract verifies with npx playwright test apps/web/e2e/improvement.spec.ts. The plan records these in their pre-2026-11-20 local-compile form; the compile and lint verdict is the GitHub-hosted preflight's at the exact PR head.

## Results

Re-measured 2026-11-28: crates/api/tests/benchmark_arm.rs exists, crates/api/tests/benchmark_trend.rs exists, apps/server/tests/benchmark_improvement.rs exists, and apps/web/e2e/improvement.spec.ts exists; apps/server/tests/benchmark_arm.rs does not exist, which is why the arm's check is cargo test -p conveyor-api --test benchmark_arm and its state names the crates/api path. The pack claims no gate execution; the build lane owns the product result.

## Status

Open. The project row is active and measured built at the 2026-11-28 snapshot in tranche 9; the product gate has not been re-run for this pack and the live kata proof is issue #12's, which is open. The measured inventory is 3 P1 and 1 P2: this pack supplies the lifecycle record the P2 `wbs_absent` asks for, while project_in_unauthorised_tranche needs the tranche decision and unpublished_declared_output and mandatory_artefacts are answered here.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #12 — S18 — executor-backed producers and the real improvement loop
  - #30 — S18: the real improvement-loop proof at one deployed revision
  - #938 — benchmark: the baseline arm refuses 5 of 12 cases on a 64 KiB source cap
  - #954 — programme: tranche 9 — S18, S20, S21 packs, readiness and S20's closure review
  - #1151 — bug: a deploy roll's leaked claims spend the producer's attempt budget, so cases are written no_attempt
  - … and 1 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b23-be5c-77f6-88fd-cad60fb40f9b.html`.
