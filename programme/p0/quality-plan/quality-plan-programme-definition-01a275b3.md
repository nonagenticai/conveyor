---
document_id: "01a275b3-9834-7455-afe8-366614192585"
version: 1
title: "Quality plan — programme definition"
project: "P0"
unit: ""
category: "quality-plan"
published_at: "2026-12-14T18:01:13.848024+00:00"
---

# Quality plan — programme definition

The schedule and assignments that make the quality and assurance strategy operational. Recorded retrospectively from the 2026-12-09 approved plan texts.

The plan is derived from `document` `01a25c33-715a-72ea-87f7-f5330bbae5bc` recorded in its metadata.

## Schedule

The design-pack gate (fixtures and data checks) runs on every pull request and merge; the daily acceptance harness runs the required contexts, the deployed probes and the freshness check; the strict conformance audit runs with the publish; the tranche review is the end-of-stage assurance. The plan was recorded retrospectively from the 2026-12-09 approved plan texts, and the schedule is the one those texts set: the design-pack gate runs on every pull request and merge, the daily acceptance harness runs the required contexts, the deployed probes and the freshness check, the strict conformance audit runs with the publish, and the tranche review is the end-of-stage assurance.

## Assigned activities

Each role skill owns its reviews — the quality manager the standards fixpoint, the programme architect the Phase-G compliance, the release manager the deployed identity and the live probe; CI carries the mechanical checks. The assignment follows the role skills named by the plan: the quality manager owns the standards fixpoint, the programme architect owns the Phase-G compliance, and the release manager owns the deployed identity and the live probe, while CI carries the mechanical checks.

## Audits and health checks

The audits and health checks named by the plan are the four-group register gate, the evidence ratchet, the conformance audit's self-test, and an independent validator's verdict on each unit. These four checks are the plan's assurance instruments: each tests a different part of the quality and assurance strategy, from the register gate and the evidence ratchet to the conformance audit's self-test and the independent verdict on every unit.

## Monitoring and cost

CI runs are the measurement; a red gate is the trigger; the cost is the existing runner budget. Monitoring therefore reads the CI runs themselves, a red gate triggers action, and the cost stays inside the existing runner budget recorded by the plan.

## Links

The strategy this plan implements: **Programme Strategies — conveyor buildout (retrospective, 2026-11-22)** (`01a21a15-98f9-708c-8b5c-cb8a937f5956`), Quality strategy.
