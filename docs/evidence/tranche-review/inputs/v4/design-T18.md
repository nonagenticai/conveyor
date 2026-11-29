# Architecture Design — T18 The real V2 UI (retrospective, 2026-11-28)

## Context and boundary

The shell, route registry and navigation; the ten V2 destinations of SPEC_V2 §10.5 and the execution room; the L1–L4 delivery view; one Playwright spec per destination; the V2 coverage instrument measured from apps/web/src/app.rs and the named specs; and the T12 organisation loop as the final acceptance. Out of scope: new tables, actions, events or ports; SSR, a second router or frontend, or a mobile app; retiring or rebuilding the design pack; the V1 routes, which are linked rather than re-implemented; and any production fixture or live tenant write inside the retrospective.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: api.rs, auth.rs, state.rs, sse.rs, components.rs, app.rs route registry and shell, apps/web/e2e/*.spec.ts and fixture.ts, apps/web/src/screens/*.rs, architecture artifact, contract, compliance review, waiver, card, board, list, comment, kata, lesson, incident, runbook, department, job_catalogue, job_release, job_binding, approval_policy, decision, laya_inference_config, procedure, process, capability, authoring asset and source, project, programme, tranche, run, run_step, tool, toolkit, tool_binding, tool_call, scripts/build-v2-coverage.py and docs/evidence/v2-coverage.json, wbs_node, project_baseline, project_register_item. The actions and read projections are the ones the Requirements Catalog scores (R1 One shell: a single Router, sidebar and top bar; seven nav groups trimmed to destinations that exist and gated by has_action., R2 Every SPEC_V2 §10.5 destination has a real V2 route and screen module; a gate route is not a destination., R3 Each destination names its read path and write path from the existing action families; T18 adds no table, action or event., R4 Each destination spec asserts empty, error, happy and one refusal., R5 The V2 coverage record reports exists only from a real route and a present spec; a *Gate is extend naming its owner., R6 No production screen renders a fixture; reads are live rows and writes go through the action registry.), and every write is an action rather than a bespoke route.

## Decisions

- D1 Measure the application, never the pack
- D2 Every §10.5 destination is a route in the one application
- D3 The UI never reaches around the action registry
- D4 Sequence the delivery units rather than parallelise them
- D5 Honest gates, each asserted in a spec
- D6 Drive the T12 organisation loop from the UI

## Acceptance

A signed-in tenant drives portfolio → programme → project → work package, organisation → release → binding, procedures intake → publish, tools call → ledger, improve → kata → adoption, operations incident → postmortem, and the ADM phase rail from the app; every destination's spec asserts empty, error, happy and one refusal; the V2 coverage record reports exists only from a real route and a present spec; no production screen renders a fixture. The instrument is `acceptance/programme/T18.toml`; the expected state is `active`.

## Architecture artefacts

Stakeholder Map — T18 The real V2 UI (Phase A); Driver/Goal/Objective Catalog — T18 The real V2 UI (Phase A); Requirements Catalog — T18 The real V2 UI (Phase A); Solution Concept Diagram — T18 The real V2 UI (Phase A); Business Capability Map — T18 The real V2 UI (Phase B); Data Entity/Data Component Catalog — T18 The real V2 UI (Phase C); Technology Standards Catalog — T18 The real V2 UI (Phase D)
