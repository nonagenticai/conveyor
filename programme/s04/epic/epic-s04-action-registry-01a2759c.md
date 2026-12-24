---
document_id: "01a2759c-6ceb-744a-900c-c34d3ce07393"
version: 1
title: "Epic — S04 action registry"
project: "S04"
unit: "S04"
category: "epic"
published_at: "2026-12-14T17:47:54.945412+00:00"
---

# Epic — S04 action registry

## Epic

One declaration per invocable operation, from which the manifest, the OpenAPI document, the MCP
tool set and the HTTP routes are generated, so HTTP and MCP cannot diverge. The outcome is
observable at the slice's gate: 20 actions answer identically over HTTP and MCP, and
`served-spec.lock.json` refuses a changed surface.

## Features

| Feature | Acceptance |
|---|---|
| The action declaration and compile-time registry | `ActionSpec` + `#[action]`; a boot assertion refuses an inconsistent registry; no hand-written surface |
| Manifest and OpenAPI derivation | `GET /api/actions` lists every action; the served-spec lock fails on drift |
| Invocation semantics | `POST /api/actions/{name}/invocations` writes an audit row and an outbox event per call and enforces idempotency and the action's timeout |
| MCP delivery | the same actions answer through the MCP tool surface at `/mcp` |
| OpenAPI ingest | an external service's spec is ingested; a breaking refresh exits 2 and needs an approval |

## Enablers

- S02's tenancy and audit foundation: `begin_scoped`, `audit_event`, `action_invocation`.
- S03's fourteen domain aggregates and their transitions.
- `migrations/0003_action_registry.sql` and the `action_registry` table.

## WSJF

| Input | Value |
|---|---|
| Business value | 13 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 13 |
| Job size | 8 |
| **WSJF** | **(13 + 8 + 13) / 8 = 4.25** |

The programme's highest-value spine item after T3: every later slice adds actions through this
registry rather than a new surface, so it precedes S05–S11.
