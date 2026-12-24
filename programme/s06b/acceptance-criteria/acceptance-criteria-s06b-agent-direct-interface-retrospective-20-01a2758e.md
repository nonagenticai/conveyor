---
document_id: "01a2758e-b78e-7292-913d-532c0293c406"
version: 1
title: "Acceptance Criteria — S06b Agent Direct Interface (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:36:19.489360+00:00"
---

# Acceptance criteria — S06b Agent Direct Interface (retrospective, Phase G)
## Scenarios

The member's executable acceptance is `acceptance/programme/S06b.toml`: 17 checks over the project row, baseline, charter, closure output, contract, Phase-G review, closure gate, waivers, PI cadence and plan, WSJF, demo credit, lesson, product findings, artefact standard and rework resolution. Its product gate: The gate is one real agent task over `/mcp`: create a project, read its progress, open and answer an approval, close the project, with `decided_by_kind='agent'` recorded, no `nonagenticai_mcp_server` component in the path, and no `X-MCP-Binding` header. The local proof is `crates/api/tests/mcp_agent.rs::one_licence_principal_task_creates_reads_decides_and_closes`; the deployed agent-app run is S14's gate and is recorded as deferred.

## Verify commands

Each check is a named snapshot check or a command in the manifest; the verifier runs them against the tranche snapshot and writes one row per check into `docs/evidence/rework/S06b.json`. The acceptance ids are: S06b-project; S06b-baseline; S06b-charter; S06b-closure-outputs; S06b-contract; S06b-review; S06b-closure-gate; S06b-waivers; S06b-pi-cadence; S06b-pi-plan; S06b-pi-objectives; S06b-wsjf; S06b-demo-credits; S06b-lessons; S06b-product; S06b-artefact-standard; S06b-rework.

## Results

The receipt `docs/evidence/rework/S06b.json` records each check's result at the snapshot sha; a check that fails keeps the receipt red and the tranche exit refuses the review. The factory's acts and transcript are under `docs/evidence/rework/S06b/`.

## Status

Green only when every check in the manifest passes at the same snapshot the tranche exit reads; the tranche review consumes that exit, not this document.

The status is the receipt's verdict at the tranche snapshot; the tranche review records `continue` only on a green exit.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22894-4df8-74ae-bc35-6c190aaa1f2e.html`.
