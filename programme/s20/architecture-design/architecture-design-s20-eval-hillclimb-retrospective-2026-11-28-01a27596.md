---
document_id: "01a27596-e158-737c-b048-c4a32e16ea54"
version: 1
title: "Architecture Design — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:40:53.361139+00:00"
---

# Architecture Design — S20 Eval hillclimb (retrospective, Phase G)

## Context and boundary

The design owns the climb state, the round protocol, comparison, stall triage, cost search and the final report; it must not duplicate the eval runner's tables, tick or split, the benchmark's exact test, or the screens slice's UI. The boundary is one eval_climb row per climb with spend summed at read time, and a winner applied only by a person's ordinary procedure update, never by the climb itself.

## Aggregates, tables and actions

eval_climb is the aggregate: goal jsonb, direction, reps, stopping, plateau_k, delta, cost_ceiling_cents, current_round, best_round, best_test_score, approve_each_round, off_limits and status. The only new DDL is eval_climb.narrative_md in migrations/0029_s20_eval_climb_report.sql. A round is an eval_runs row with variant v<N>, round, change_md, change_patch, prediction and summary.suspicious. The actions are eval_climbs.start, get, list, round, compare and stop plus eval_runs.regrade; the events are eval_climb.changed and eval_climb.round_completed; the one new job kind is eval.regrade.

## Decisions

A round returns to the caller. The split belongs to the eval runner's version and cannot be redrawn. Comparison calls the benchmark's exact McNemar. Stall triage is a round, not advice. Cost search is a goal, not a mode of the loop. start and stop need evals:approve while round needs only evals:write. Applying the winner is a person's action. Each decision has a refusal in the gate, stall, cost or compare suite, so none of them rests on prose alone.

## Acceptance

The acceptance set is the eight suites the tree carries — eval_climb_schema, eval_climb_rules, eval_climb_gate, eval_compare, eval_regrade, eval_stall, eval_cost_walk and eval_final — plus the served lock check. The schema suite proves one RLS-forced table and no spend column; the gate suite proves a climb cannot redraw the split and that no round runs before the plan is signed; the stall suite proves a fourth content round is refused.

## Architecture artefacts

The pack carries the seven Phase A–D artefacts: Stakeholder Map, Driver/Goal/Objective Catalog, Requirements Catalog and Solution Concept Diagram at phase a on the psa plateau; Business Capability Map at phase b; Data Entity/Data Component Catalog at phase c; and Technology Standards Catalog at phase d. The Architecture Artefact Index documents their titles and links. All are authored on 2026-11-28 for this retrospective phase-G record.
