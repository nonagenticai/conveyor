---
document_id: "01a27588-6eee-71af-8456-6c89c091bd2c"
version: 1
title: "User Stories — S04 Action registry"
project: "S04"
unit: "S04"
category: "user-stories"
published_at: "2026-12-14T17:31:27.830747+00:00"
---

# User Stories — S04 Action registry

## Personas

- **The action author** declares an action once and gets HTTP, MCP, OpenAPI, the admin CLI and
  external ingest from that one declaration.
- **The transport client** calls the served spec and gets the same schema, scopes and errors on
  every transport.
- **The operator** reduces the allowlist from one registry and reads one audit path.
- **The external integrator** ingests through the same fold the platform uses.

## Stories

- As an action author I declare an ActionSpec once and never fork it per transport; a second
  declaration path is a defect.
- As a transport client I receive the same served operation and the same typed refusal on HTTP
  and MCP.
- As the operator I read one registry (549 actions) and one served spec locked by hash.
- As an external integrator I ingest through the declared fold and read the created rows back.

## Scenarios

- Given a new action declaration, when the derive crate generates the spec, then the action is
  registered with its scopes, effect and approval target.
- Given the same action, when HTTP and MCP invoke it, then both answer with the same result and
  the same error shape.
- Given a changed spec, when the lock check runs, then the served document is regenerated and
  the new hash recorded, and a drift fails the check.
- Given an external ingest payload, when it is folded, then the declared rows exist and the fold
  is idempotent by its natural key.

## Verify

- `acceptance/programme/S04.toml`: the manifest's checks (derive crate, registry and
  vocabularies, parity, lock, ingest) execute against the live rows.
- `crates/actions/tests/parity_http_mcp.rs`: HTTP/MCP parity of results and refusals.
- The served-spec lock check in CI (`conveyor snapshot --check-lock`).

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #3 — S04 — the external action execution contract (import → invoke → restart)
  - #812 — S04 P4.1 — the live coding, worker and billing receipts
- This document's published page: `docs/design/docs/output-01a2221d-abb1-7522-bcdf-f5031d58de2e.html`.

## Notes

- Scope: the stories of S04 — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
