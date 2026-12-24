---
document_id: "01a27590-befd-73a7-b2f3-d3063065a98a"
version: 1
title: "Architecture Analysis — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)"
project: "S16"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:37:52.709530+00:00"
---

# Architecture Analysis — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)

## Current state

Before the ledger the conveyor could not answer what a model call cost or whether it was cached: the engine called the provider and the caller saw tokens at best, and cost was reconstructed after the fact from provider dashboards that are not tenant-scoped and not queryable with the run. The three inference tables exist with row-level security forced; the capture is the engine's single seam; the audit is a bounded procedure.

## Options considered

Three options were weighed. (a) Provider-dashboard reporting only: rejected — not tenant-scoped, not durable and not joined to the prompt. (b) One durable row per call written at the engine seam: chosen — the cost question becomes a query and the prompt identity travels with the row. (c) Sampling: rejected — a sampled ledger cannot prove cost and hides the calls that matter.

## Risks

A call path that bypasses the engine seam would leave an unrecorded call; the cache-class vocabulary can change under the provider; and a high prompt-audit finding must block the publish without false positives. Each has an owning check in the manifest and a suite in the tree, and the live-router rehearsal is recorded as deferred rather than met.

## Dependency map

S02 supplies the engine seam; S03 the action catalogue; S04 the registry and invocation; S10 and S11 the copilot and start surfaces that read the ledger. Each dependency is delivered and closed, and none is a service outside this repository.
