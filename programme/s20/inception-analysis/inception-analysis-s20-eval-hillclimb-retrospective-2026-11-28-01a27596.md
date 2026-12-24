---
document_id: "01a27596-dcd5-72ab-92e1-345d4e7d40b3"
version: 1
title: "Inception Analysis — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:40:52.618869+00:00"
---

# Inception Analysis — S20 Eval hillclimb (retrospective, Phase G)

## Current state

Before S20 the hillclimb was a person editing an eval, rerunning it and reading a number with no held-out discipline: nothing proposed a change, nothing kept or reverted it, and a stall produced another pass rather than a diagnosis. At the 2026-11-28 snapshot the project row 01a1d039-0d31-7d0f-ab1f-16240952e223 is closed and measured built, and the tree carries the migration, the three modules and the eight suites; this analysis is authored retrospectively for phase G, not as a contemporaneous inception.

## Reuse sources

The slice plan's §4 names what the climb reuses: the eval-hillclimb method for the wall, the stopping rules, the bucket vocabulary and the revert rules verbatim; the cost-hillclimb method for the search order and the rule that adoption gates are registered before round 1; the audit method's arithmetic for the noise floor against the headroom; the benchmark slice's exact McNemar, called rather than copied; and the eval runner's tables, case runner, four grader kinds, report and fixed split with its digest.

## Build vs reuse

Reuse the eval runner's tick, split, report and usage rows, and the benchmark's exact test; build only one climb state, six climb actions, one regrade action, two events and one job kind. Refused: a conveyor-hosted model loop, a second McNemar, any UI, automatic application of a winning change, and a maintained spend column. The build therefore adds one DDL statement — eval_climb.narrative_md in migrations/0029_s20_eval_climb_report.sql — to tables the eval runner already owns.

## Risks

Four traps shape the design. A split chosen by score destroys the held-out signal, so the climb cannot redraw it. An analyzer that reads test transcripts overfits the number it reports, so the round records the transcript ids it was handed. A change inside the noise floor makes keep or revert a coin flip, so delta is set from the measured floor. A maintained spend counter drifts from the rows it counts, so spend is summed at read time. Each has a named suite, and the record's 5 open packages are named rather than waived.
