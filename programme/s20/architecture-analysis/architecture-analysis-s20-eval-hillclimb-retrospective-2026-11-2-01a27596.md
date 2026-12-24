---
document_id: "01a27596-df7c-70cd-9dd4-da8584dd03be"
version: 1
title: "Architecture Analysis — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:40:52.843333+00:00"
---

# Architecture Analysis — S20 Eval hillclimb (retrospective, Phase G)

## Current state

The eval runner already ships eval, eval_version, eval_case, eval_metric, eval_runs with variant, round, change_md, change_patch, summary and narrative_md, the case runner, four grader kinds, the report with mean, CI, noise floor and cost, and a split drawn once with a digest. It has no notion of a proposed change and no keep or revert rule. S20 adds exactly that layer: one climb state, a round protocol on the existing tick, comparison, stall triage, a cost goal and a final report.

## Options considered

Three options were weighed. A conveyor-hosted model loop that proposes and applies changes was rejected: the slice plan fixes that a round returns to the caller, and the analyzer is an agent over /mcp or a person writing change_md. One round as an eval_run row under the existing tick was chosen, so the climb inherits the runner's reaper and adds no second driver. Redrawing the split per climb was rejected, because a climb that can move the split has no held-out number to report.

## Risks

The four named traps are the score-chosen split, analyzer access to test transcripts, a change below the noise floor and a maintained spend counter; a fifth is comparing a regraded run against an old one without regrading every variant. The schema, gate, stall and compare suites carry the checks. On the record, the P0 project_in_unauthorised_tranche:S20 clears only on tranche authorisation, so this pack can resolve the P1 closure packages but cannot make the tranche decision.

## Dependency map

The climb depends inward on the eval runner for its tables, tick and split, and on the benchmark slice for the exact McNemar, called not copied; it depends outward on the screens slice, which owns the hillclimb screen's read model. The record's only linked issue #14 is closed. Inside the pack the order is climb state, actions, round, compare, stall triage, cost goal and final report, which is the order the eight suites exercise.
