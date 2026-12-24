---
document_id: "01a2757b-eb44-77a3-8aa1-8200ed4192f0"
version: 1
title: "Project Brief — SPEC-V2 (retrospective, 2026-11-26)"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "project-brief"
published_at: "2026-12-14T17:02:12.089070+00:00"
---

# Project Brief — SPEC-V2 (retrospective, 2026-11-26)

## Outcome

SPEC-V2 delivers `docs/SPEC_V2.md`, the conveyor's organisational operating model, and publishes it as the `spec` output: an organisation spine of industry → department(s) → job with an immutable release and a tenant-scoped binding, a work hierarchy from programme to run, a four-rung decision ladder, and TOGAF, SAFe, PMP and MSP implemented as rows and gates rather than documents. The outcome the plan states in §13 is that the organisation's work becomes auditable at the level of a single decision — which option, which confidence, which policy, which person, which evidence.

## Boundary

Out of scope are V1's S-slices, which are not re-opened; the V2 delivery slices T0–T19 and T19F, which are their own projects; and `docs/SPEC_LEGACY_KAG.md`, which owns the legacy-kag and w2v rewrites (D54). The model explicitly does not do customer care (D48), does not import a manifest from another system (D33), and does not claim TOGAF certification, SAFe compliance, PMP certification, MSP conformance or full ADM conformance (§8.6).

## Reuse sources

The plan reuses the ideas of the agent platform's KH model (D106–D115) and reimplements them, so there is no runtime import (D33). It reuses V1's Rust substrate, its capability → procedure → step → action or gate knowledge, its run, approval, action_invocation and event memory, its capability_agent executor configuration, its inference ledger and its eval and benchmark instruments. The retrospective record reuses the snapshot's approved A–D rows and the rework note's residuals.

## Inception units

The delivery units are the V2 slices: T0 to T3 and T13 in the first three months, T4 to T12 and T14 to T19 as the following work, and T19F as the measured follow-on (§12). The retrospective reconstitution of this project's own lifecycle is the #526 unit, whose 38 acts are recorded in `transcript.jsonl` and read back one write at a time by `programme-record.py`. Units T9 and T10 are measured built on 2026-11-23, and T19F on 2026-11-24.

## Dependencies

Every delivery slice depends on the T0 spine and, from T6 and T7 onward, on the T13 tool spine (§12). The decision ladder depends on laya, live on the DGX behind a Jev-compatible bridge on :9210 at roughly 17 to 21 ms per request measured 2026-10-10. Knowledge depends on strata_ingest and strata_rag; bytes depend on MinIO; metering depends on billing_service as the charging system. The project's approvals depend on the standing #526 delegation, and its closure depends on the one gate with an approver other than its requester.

## Acceptance

`python3 scripts/verify-project.py --project SPEC-V2 --snapshot <fresh>` is green with 11 checks and 0 failures at `d7293f96`, and the strict audit on the same snapshot carries no P0/P1 entry for the project; the rework note records both. The acceptance manifest `acceptance/programme/SPEC-V2.toml` is the gate's evidence. The seven A–D artefacts are approved rows, the Phase-G review `01a1ff43-a1bc-758d-89dc-c97d0fb0265a` records level compliant, and the WBS deliverable is accepted.

## Capabilities

The project installs thirteen capabilities: organisation management, work management, programme management, benefits realization, architecture management, decision management, tool governance, measurement, self-development, operations, authoring, organisational memory and the decision forums. Organisation management and decision management are specified and land in T0 and T2; programme management, architecture management and decision forums are built; the rest are partial. Each is recorded with its evidence in the capability map.

## Plan

The retrospective plan runs charter, Statement of Architecture Work, the seven A–D artefacts, the delivery contract and its approval, the scope baseline with one WBS deliverable, the Phase-G review and the `spec` output, then closure through the one gate. The forward plan is §12: T0 to T3 plus T13 in the first three months, then the remaining slices, with T9 and T10 built, T19 built and T19F measured. The plan is `docs/SPEC_V2.md`, active, and it remains the source the tranche reviews read.
