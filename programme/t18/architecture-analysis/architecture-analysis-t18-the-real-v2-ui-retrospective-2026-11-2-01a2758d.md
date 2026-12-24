---
document_id: "01a2758d-0190-7728-b2b5-f12835a1213e"
version: 1
title: "Architecture Analysis — T18 The real V2 UI (retrospective, 2026-11-28)"
project: "T18"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:37:28.560641+00:00"
---

# Architecture Analysis — T18 The real V2 UI (retrospective, 2026-11-28)

## Current state

Portfolio and delivery, programme and benefits, organisation and release, authoring and procedures, execution, improvement, operations, tools and architecture. The data the design owns is catalogued in the Data Entity/Data Component Catalog: api.rs, auth.rs, state.rs, sse.rs, components.rs, app.rs route registry and shell, apps/web/e2e/*.spec.ts and fixture.ts, apps/web/src/screens/*.rs, architecture artifact, contract, compliance review, waiver, card, board, list, comment, kata, lesson, incident, runbook, department, job_catalogue, job_release, job_binding, approval_policy, decision, laya_inference_config, procedure, process, capability, authoring asset and source, project, programme, tranche, run, run_step, tool, toolkit, tool_binding, tool_call, scripts/build-v2-coverage.py and docs/evidence/v2-coverage.json, wbs_node, project_baseline, project_register_item.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 Measure the application, never the pack; D2 Every §10.5 destination is a route in the one application; D3 The UI never reaches around the action registry; D4 Sequence the delivery units rather than parallelise them; D5 Honest gates, each asserted in a spec; D6 Drive the T12 organisation loop from the UI. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- T18-R1: The stale V2 coverage record cannot be regenerated before the tranche-4 review — docs/evidence/v2-coverage.json is stale: it reports seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1. The Phase-G review and the evidence Gap both record the stale record, so no acceptance claim may rest on it until it is regenerated from apps/web/src/app.rs and the present specs.
- T18-R2: Tools and the architecture destination remain honest gates with no destination spec — apps/web/src/app.rs registers /tools and /design/adm, but they render ToolsGate and AdmGate; there is no tools.spec.ts and admin.spec.ts covers /settings/admin rather than the ADM rail. R2 says a gate route is not a destination, so the SPEC_V2 section 12 gate cannot pass while those four coverage rows read extend.

## Dependency map

T0, T1, T2, T3, P0 → T18. T18 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board; Tenant operator. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T0', 'T1', 'T2', 'T3', 'P0'].
