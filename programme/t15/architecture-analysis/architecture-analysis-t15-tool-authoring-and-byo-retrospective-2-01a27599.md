---
document_id: "01a27599-3ad2-740b-97f9-a41df95025b1"
version: 1
title: "Architecture Analysis — T15 Tool authoring and BYO (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:43:33.293178+00:00"
---

# Architecture Analysis — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Current state

The estate the design surveyed is unchanged in its primitives: T13 owns the four tool aggregates, the broker and the only call path; T6 owns the approval policy and service registration; T14 imports the estate. T15's delivered front door adds the draft lifecycle, both BYO adapters, tenant resolution and promotion without a new service, port or control plane. The design's open question — whether `openapiv3` 2.2.0 accepts 3.1 — remains the recorded risk T15-R1: the merged import proves parse-or-refuse on 3.1 samples, and the design's dedicated fixture was not created.

## Options considered

The eight decisions are the options actually taken. D1: reuse `approval_policy` keyed `tools.publish` rather than a toolkit policy table. D2: extend `governed_asset` with `tool_draft` rather than add an aggregate. D3: binding-scoped MCP discovery rather than a full remote list. D4: a tenant binding narrowed by the job, tenant and operation ceilings. D5: promotion opens a kata or development request rather than stamping a platform version. D6: reuse `ingest.rs` rather than a second OpenAPI reader. D7: `rmcp` client-only, never a second server. D8: 3.1 parse-or-refuse with a 3.0 fallback. Each consequence is recorded in the design's Decisions section and restated in this pack's Architecture Design document.

## Risks

The analysis risks are the register's T15-R1 to T15-R6. The material residual is T15-R1: the dedicated 3.1 fixture was not created, so the design's eighth scenario has samples but no dedicated proof; the risk stays open and the gate does not depend on it. The namespace-leak, MCP-widening, approval-key, credential and seed-claim risks were answered by the delivery's invariants and are recorded with owners and review dates. No risk is waived, suppressed or silently dropped.

## Dependency map

T15 declares `needs` on T13 (the tool aggregates, the broker and the call path), T6 (the approval policy and service registration) and P0 (the programme definition). The record marks all three closed, so no open construction edge remains. The design's specification sources are `docs/SPEC_V2.md` §11.5–§11.6 and §12; its realisation is issue #86 and PR #666 at merge `a2ef9194eb2c`; its sibling documents are the inception analysis `01a1ee5f-51f8-7613-8d20-35d470d53ecc` and the design `01a1ee5f-5b42-70c5-9c35-86f977d14e85`.
