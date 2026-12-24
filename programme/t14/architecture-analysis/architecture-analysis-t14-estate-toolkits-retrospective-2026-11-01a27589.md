---
document_id: "01a27589-16e8-73bc-8953-bb85ab823cc5"
version: 1
title: "Architecture Analysis — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:32:20.829800+00:00"
---

# Architecture Analysis — T14 Estate toolkits (retrospective, 2026-11-28)

## Current state

T14 owns no second architecture: it binds estate services to T13's tool platform through `toolkit`, `tool`, `tool_binding` and `tool_call` rows and the single broker path. The seven A–D artefacts in this pack (stakeholder map, driver/goal/objective catalog, requirements catalog, solution concept, business capability map, data entity catalog, technology standards catalog) record the design the live gate executed. The live closure measured four published toolkits and five published tools; the scientific toolkit is absent, and the four draft toolkits are intake, not delivery.

## Options considered

(a) Direct per-service calls from jobs: rejected — it escapes the broker, leaves no `tool_call` row and gives each job a credential; the retirement loop would then have no ledger to read. (b) A second per-service registry: rejected — it duplicates T13's tool family and creates two places to change an effect class. (c) The T13 broker with one toolkit per service, a published status gated by a probe and a live call, and an effect and credential profile per binding: chosen — the live records show every published call through `tools.call` and the outage path refuses before the network. (d) A separate scientific-compute path: rejected — `scientific_processor` is a toolkit binding over host compute, not a second platform; its absence from the live catalogue is a delivery gap, not a design alternative.

## Risks

The credential surface: sealed credential aliases (`licence.token`, `strata.token`) are held by the dispatcher, not the job; a leaked job credential would bypass the effect ceiling. The outage semantics: a probe failure must disable the binding before a call and an in-flight run must finish — the tests and the 32/33 receipts pin both. The catalogue drift: the seed toolkits and the live catalogue diverge (`retrieval` is published in the seed and draft live; the scientific toolkit is in neither live), so every standards document reads the live closure rather than the seed. The retirement dependency: the zero-use report is the input to #558's provenance gate; a missing report would strand unused toolkits.

## Dependency map

T13 → T14: the tool family, the broker, the effect classes, the credential profiles and the schema-valid-input refusal. T14 → jobs and the retirement loop: governed calls and the zero-use report. P0 → T14: the standing delegation and the accepted exception. T15 is related (tool authoring and BYO) and not a blocker. The w2v absorption (`05-W2V-ABSORPTION.md`) is inherited, not rebuilt.
