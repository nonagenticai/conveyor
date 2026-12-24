---
document_id: "01a27596-e794-7024-8b75-b5e3e0c4b65f"
version: 1
title: "Statement of Architecture Work — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:40:55.926422+00:00"
---

# Statement of Architecture Work — S20 Eval hillclimb (retrospective, Phase G)

## Assignment

Assign S20 the hillclimb loop the eval surface must carry: one climb state per climb, six eval_climbs actions plus eval_runs.regrade, two events, the stall-triage round, the cost-search goal and the final report. The assignment is recorded retrospectively. The project row is already closed and measured built, so this statement supplies the Phase A contract the close gate reads; it does not attest that such a statement was agreed before the build.

## Scope

In scope are migrations/0029_s20_eval_climb_report.sql, crates/domain/src/eval/climb.rs, crates/store/src/eval/climb.rs and crates/actions/src/eval/climbs.rs, the eight suites the slice plan's gate names, the registry declaration and one parity sample per action. Out of scope are any UI, a second model runtime, a second McNemar, mid-climb edits to an eval or its cases, and any automatic application of a winning change to production code.

## Responsibilities

The programme architect authors the statement; the delivery team is accountable for the tree and its suites; the Architecture Board reviews the artefact set; the SRO accepts the closure at the tranche-9 review; the eval owner is consulted on the goal, the stopping condition and the split. The author is not the accepting role, so separation of duties holds even though one rework authored the whole record.

## Acceptance criteria

The gate names one schema check, two gate checks, the regrade suite, the compare suite, the domain rules suite, the stall suite, the cost suite, the final-report suite and the served lock check. The tree carries every named target at the 2026-11-28 snapshot and the record marks the project measured built. The gate's original text invokes a local build command the owner retired on 2026-11-20, so no line here claims that command ran.

## Contract

The contract commits to one eval_climb row per climb with spend summed over eval_case_result.usage at read time; to the split owned by the eval runner and not redrawable; to start and stop behind evals:approve while round needs only evals:write; and to a winner applied only by a person's ordinary procedure update. The contract is approved by the board decision the factory records, and tranche 9's authorisation is not this pack's to give.
