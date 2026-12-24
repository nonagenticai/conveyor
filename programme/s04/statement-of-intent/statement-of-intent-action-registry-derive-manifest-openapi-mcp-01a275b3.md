---
document_id: "01a275b3-f62c-71c1-a5f1-299f3cb36a97"
version: 1
title: "Statement Of Intent — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest"
project: "S04"
unit: "artefact:S04:statement-of-intent:095038ec20a842e3"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:48.533406+00:00"
---

# Statement Of Intent — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest

## Intended use

The statement of intent records the intended use of the work as follows: S04 makes one `ActionSpec` declaration the source of the manifest, operation, MCP tool and route, so HTTP and MCP cannot diverge. It replaces the 24 n8n node packages and fr's 88 capability declarations; later slices add actions, never a surface. The statement is recorded in `architecture.json#/contracts` as contract `01a23f92-ec7e-782e-9536-c9e6ebf18c2c` (titled "Statement of Intent — S04", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d28-7eb6-a62a-f420e742595c`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:42:07.168062+00:00`.

## Ownership

The statement records ownership as follows: S04 is the owning programme project (issues #13) and the action registry is the single owner of surfaces. `assert_registry_consistent` runs in `serve`, `worker` and every test, and startup fails if the database names an action the binary lacks. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:42:03.004558+00:00` and updated at `2026-12-04T05:42:07.168062+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-c44f-7bbb-9255-719035d31a8e`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:07.168062+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S04 makes one `ActionSpec` declaration the source of the manifest, operation, MCP tool and route, so HTTP and MCP cannot diverge. It replaces the 24 n8n node packages and fr's 88 capability declarations; later slices add actions, never a surface.",
        "Measures of effectiveness": "`docs/plans/slices/S04-action-registry.md` \u00a77: all 20 actions (16 internal + 4 `fixtures.*`) behave identically over HTTP and MCP; one `spec_hash` per action equals the manifest, resolved operation and MCP tool; duplicate names, MCP collisions and out-of-charset names exit 1; schema-invalid input is RFC 9457 with populated `errors[]`; an idempotent replay returns the same status/body and writes one `action_invocation`; `--check-lock` fails on drift and a breaking ingest is refused 422. Delivery evidence records `docs/design/data/actions.json` at 527 actions and `crates/actions/tests/parity_http_mcp.rs`.",
        "Ownership": "S04 is the owning programme project (issues #13) and the action registry is the single owner of surfaces. `assert_registry_consistent` runs in `serve`, `worker` and every test, and startup fails if the database names an action the binary lacks."
      },
      "created_at": "2026-12-04T05:42:03.004558+00:00",
      "enacting_actions": [],
      "id": "01a23f92-ec7e-782e-9536-c9e6ebf18c2c",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S04",
      "updated_at": "2026-12-04T05:42:07.168062+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/plans/slices/S04-action-registry.md` §7: all 20 actions (16 internal + 4 `fixtures.*`) behave identically over HTTP and MCP; one `spec_hash` per action equals the manifest, resolved operation and MCP tool; duplicate names, MCP collisions and out-of-charset names exit 1; schema-invalid input is RFC 9457 with populated `errors[]`; an idempotent replay returns the same status/body and writes one `action_invocation`; `--check-lock` fails on drift and a breaking ingest is refused 422. Delivery evidence records `docs/design/data/actions.json` at 527 actions and `crates/actions/tests/parity_http_mcp.rs`. The statement is the Phase `a` contract `01a23f92-ec7e-782e-9536-c9e6ebf18c2c` for project `01a1d039-0d28-7eb6-a62a-f420e742595c`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:42:07.168062+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
