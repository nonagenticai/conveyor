---
document_id: "01a2758d-12a9-73b4-b270-266530f5db6d"
version: 1
title: "Architecture Design — T18 The real V2 UI (retrospective, 2026-11-28)"
project: "T18"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:37:30.846282+00:00"
---

# Architecture design — T18 The real V2 UI (retrospective, 2026-11-24)

## Context and boundary

The design owns the route table, the application shell and the destination screen modules of the one Leptos CSR/WASM application served by the same binary on port 8930. It must not duplicate the action registry of SPEC_V2 §10.4, any aggregate or table owned by T0 to T17, the V1 routes it links, or the design pack, which stays the public programme site at /design/ and the reviewed reference (D64/D65). Out of scope are SSR, a second router or frontend, a mobile app, new ports and any production fixture; the blueprint it fits is the SPEC_V2 §10.5 destination table inside one Router.

## Aggregates, tables and actions

T18 adds no aggregate, table, action or event. The screens read the entities owned by the other slices: project, programme and tranche; wbs_node, project_baseline and project_register_item; department, job_catalogue, job_release, job_binding, approval_policy, decision and laya_inference_config; procedure, process, capability and authoring assets; run, run_step, tool, toolkit, tool_binding and tool_call; card, board, list, comment, kata, lesson, incident and runbook; and architecture artifact, contract, compliance review and waiver. Reads are literal GETs; writes are POST /api/actions/{name}/invocations carrying If-Match, Idempotency-Key and the approval id where the action is gated. Names match the registry, and the UI calls only registered actions.

## Decisions

Three decisions shape the design. ADR 0001 and ADR 0009 keep the client Leptos CSR/WASM in one Rust binary; SSR or a second frontend was rejected because it forks the V1 delivery path and adds a server surface T18 does not own. ADR 0013 makes the real UI the app and the design pack the reviewed reference only (D64/D65); treating docs/design as the operator surface was rejected because a mock page is evidence of intent, not of implementation. The single-writer seam in app.rs and screens/mod.rs required units #562 to #566 to be sequenced rather than parallelised, with #629 and #630 as follow-ons; the consequence is that each destination's spec lands behind its predecessor's merge.

## Acceptance

The design is accepted by the SPEC_V2 §12 T18 gate as encoded in acceptance/programme/T18.toml: every destination route exists with a screen module and a Playwright spec asserting empty, error, happy and one refusal, and the coverage record reports exists only from a real route and a present spec. Verify with `grep -n 'path!' apps/web/src/app.rs` for the route table, `ls apps/web/e2e/*.spec.ts` for the specs, `python3 scripts/build-v2-coverage.py --check` for the coverage record (currently exit 1 on stale output) and `python3 scripts/acceptance.py --manifest acceptance/programme/T18.toml` for the fifteen checks. The T12 organisation loop remains the final unfilled scenario.

## Architecture artefacts

This pack carries the seven Phase A to D artefacts the delivery track requires: the Stakeholder Map (matrix), the Driver/Goal/Objective Catalog, the Requirements Catalog and the Solution Concept Diagram in Phase A; the Business Capability Map in Phase B; the Data Entity/Data Component Catalog in Phase C; and the Technology Standards Catalog in Phase D. Each is owned by the T18 lane under the programme architect (conveyor-e2e), reviewed by the Architecture Board (conveyor-architecture-board) on 2026-11-24, and linked to its neighbours in the pack. The Phase-G compliance review is retrospective and consistent; no E to H artefact applies because T18 is a delivery-track project.
