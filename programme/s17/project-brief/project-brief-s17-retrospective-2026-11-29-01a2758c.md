---
document_id: "01a2758c-2148-705c-bda5-b106d79f39cc"
version: 1
title: "Project Brief — S17 (retrospective, 2026-11-29)"
project: "S17"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:34:44.541601+00:00"
---

# Project brief — S17 Native Benchmark Harness (retrospective, 2026-11-27)

## Outcome

S17 delivers one measurement loop: seed the SWE-bench subset, produce a patch per instance for an arm, run the graded test in a sandbox, parse the log with a ported swebench parser, resolve it, store the verdict and compare runs. The outcome the record closes on is the acceptance manifest at a fresh snapshot plus the recorded live compute-1 lifecycle, not the built status alone.

## Boundary

In scope are the four benchmark tables, the hashed seed artifact and image lock, the standalone seed generator, the pure grader and 12 parsers, the exact McNemar, the k8s Job sandbox, the gold/empty/baseline arms, the eight actions, two scopes, two events and the declared S12 screens. Out of scope are the conveyor arm (S18), model hosting, HF calls, the old CLI, a second service and Python. The boundary is the slice plan's §3, restated so a later reader can see the exclusions are deliberate.

## Reuse sources

S17 reuses S02's job, event and audit_event tables for the poll chain and reaper; S03's tenant RLS spine and document row; S04's ActionSpec registry, scopes and parity projection; and S09's document and object store for the eval log. It ships no duplicate of those surfaces: the benchmark tables are S17's, the log sink is S09's.

## Inception units

The build units are the slice plan's 12 steps: the seed artifact and its Rust specgen; the migration and ledger; the arm derivation; the exact McNemar; the 12 parsers and the verdict ladder; the banked parity test; the store and its RLS; the eight actions and scopes; the sandbox adapter; the poll chain and reaper; the served-spec lock; and the gate. The live sandbox test is the deployment-gated P1 proof, not a unit of the offline gate.

## Dependencies

S17 depends on S02 (job/event/audit), S03 (RLS spine, document), S04 (registry, scopes) and S09 (object store). It is a tranche-5 member; the S18 conveyor arm is an out-of-scope successor, and the two declared S12 screens are declarations, not builds.

## Acceptance

The acceptance is `acceptance/programme/S17.toml` with 15 checks, backed by the banked parity oracle (555/555), the gold/empty controls (50/50, 0/50), the golden eval scripts (50/50), the exact McNemar vectors, RLS on the four tables, the fail-closed sandbox, the deterministic Job name, the no-answers-to-producers rule, the no-benchmark-action-in-AGENT_TOOLS rule and the live compute-1 lifecycle.

## Capabilities

The built capability set is sixfold: suite identity (the hashed seed and image lock), run orchestration (start/get/list/cancel plus the poll chain), sandbox execution (the k8s Job adapter and the 1 MiB ConfigMap cap), grading (the verdict ladder and 12 parsers), comparison and controls (exact McNemar, the control gates and baseline promotion), and the live proof (the ignored lifecycle test and its recorded compute-1 run).

## Plan

The plan is the slice plan's 12-step build order, completed and measured on 2026-11-09, with the live sandbox proof added and recorded on 2026-11-22. This rework does not rebuild it: it supplies the lifecycle record the build did not leave behind, re-runs the acceptance at a fresh snapshot and keeps S17 active. The remaining work is S18's conveyor arm and a re-run of the live proof if the grading node or image changes.
