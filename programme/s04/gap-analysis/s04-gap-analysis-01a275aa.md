---
document_id: "01a275aa-ef4c-749f-a27e-176b4b44eee8"
version: 1
title: "S04 — Gap analysis"
project: "S04"
unit: "S04"
category: "gap-analysis"
published_at: "2026-12-14T17:51:22.845601+00:00"
---

# S04 — Gap analysis

## Baseline

The v1 registry without the derive crate: declarations and routes could drift, and the served spec
had no lock. That is the starting point this gap analysis measures against: without the derive
crate, the registry's declarations and the routes could diverge, and the served spec carried no
lock to stop the drift.

## Target

The S04 gate: derive, manifest, OpenAPI, MCP, invocation and ingest from one declaration, locked.
The target is a single declaration as the source for the derive crate, the manifest, OpenAPI, MCP,
invocation and ingest, with the served spec locked so that those surfaces stay tied to that
declaration.

## Gaps and work packages

Closed by the two accepted deliverables (derive crate; registry and vocabularies) under change
`01a2054b-3f86…`; the remaining work packages are the deliverables' decomposition rows, recorded
as such. The gap between the unlocked v1 registry in the baseline and the locked
single-declaration target in this record is therefore closed by those two accepted deliverables,
and the remaining work packages are recorded as the deliverables' decomposition rows.
