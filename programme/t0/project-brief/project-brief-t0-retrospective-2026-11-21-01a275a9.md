---
document_id: "01a275a9-f13c-748d-99a0-ca855e39f55c"
version: 1
title: "Project Brief — T0 (retrospective, 2026-11-21)"
project: "T0"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:50:15.685470+00:00"
---

# Project brief — T0 model and contracts

## Outcome

The domain model and the action contracts every later slice builds on are defined: the entities, the invariants and the typed action surface. This brief records that outcome for T0: what the slice defines is the model and the contract surface itself — the entities, the invariants and the typed action surface on which every later slice builds — and nothing beyond that definition is claimed as delivered here.

## Boundary

The model and contracts only; the executor and the capability ladder belong to T2. The boundary of T0 is therefore drawn at the model and the contracts: the executor and the capability ladder are explicitly outside this project and are recorded as belonging to T2.

## Reuse sources

SPEC_V2 §3/§4/§12, `docs/plans/01-CONTRACT.md`, `crates/domain/src/`, `served-spec.lock.json`. These are the reuse sources named for T0: the specification sections, the contract plan, the domain crate source and the served-spec lock are the inputs this model and contract work draws on.

## Inception units

None — the model is the unit. No inception unit is recorded separately for T0 because the model is itself the unit of work this brief describes; the brief records this position explicitly rather than leaving the section silent.

## Dependencies

SPEC-V2. T0 depends on SPEC-V2: the specification precedes the model and contracts, and no other dependency is named in this brief for T0. No other dependency edge is recorded for T0 in this brief; SPEC-V2 is the sole dependency named.

## Acceptance

The A–D set is approved; the project re-closes through the one gate. Acceptance for T0 therefore rests on approval of the full A–D set and on the project re-closing through the single gate, with no separate acceptance path recorded in this brief.

## Capabilities

The domain entities, the invariants and the action contracts. These three capabilities are the content of the model T0 defines, and they correspond directly to the outcome statement above: entities, invariants and the typed action surface.

## Plan

Delivered 2026-11-14; reworked retrospectively 2026-11-21. This is the complete timeline recorded for T0: delivery took place on 2026-11-14 and the project was reworked retrospectively on 2026-11-21, with that retrospective rework as the last recorded action.
