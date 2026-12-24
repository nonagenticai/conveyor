---
document_id: "01a26641-3eae-70a1-b24d-12bf5fab0779"
version: 1
title: "Evidence — S04 Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest"
project: "S04"
unit: "S04"
category: "evidence"
published_at: "2026-12-11T18:12:37.714224+00:00"
---

# Evidence — S04 Action registry (retrospective, 2026-11-26)

## Claim

The slice's gate holds: twenty actions behave identically over HTTP and MCP; the manifest,
resolved operation and MCP tool share one `spec_hash`; a duplicate or out-of-charset name fails
closed before bind; a schema-invalid input returns RFC 9457 with populated `errors[]`; an
idempotent replay yields one `action_invocation`; and the served lock catches drift while a
breaking ingest is refused. An approved imported action resolves through the same surfaces,
survives a restart, and a revoked approval answers typed unavailable.

## Evidence

`crates/actions/tests/parity_http_mcp.rs` compares `http.body` with `mcp.structuredContent` for
all twenty actions. `crates/actions/tests/action_resolution.rs` proves the imported round trip
over HTTP and MCP with path/query bindings and the tenant bearer, across a restart and after
revocation. `docs/design/data/actions.json` is the served registry at 593 actions (569 internal,
24 external) and `served-spec.lock.json` is the locked contract. The project record carries the
approved scope baseline, the approved charter gate and the closure gate decided by a distinct
approver.

## Verification

The commands are the slice's own: `cargo test -p conveyor-actions`, the server's
`--print-openapi --check-lock`, a duplicate-registration serve that exits 1, and the manifest
`acceptance/programme/S04.toml` executed by `scripts/verify-project.py`. The rework receipt
`docs/evidence/rework/S04.json` is the statement of the record before and after this pack.

## Links

Plan `docs/plans/slices/S04-action-registry.md`; project `01a1d039-0d28-7eb6-a62a-f420e742595c`;
issue #3 closed, runtime merge `6d215982d`; tranche-3 review.

## Gap

The parity contract from S00 does not yet name this slice's actions (`parity_ids:
PENDING-S0`). It is an S00 trace obligation, not a gap in the S04 gate, and it is carried as an
open register item rather than edited from here.
