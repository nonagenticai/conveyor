---
document_id: "01a27599-485c-70e5-ba8d-2a88fb209d40"
version: 1
title: "User Stories — T15 Tool authoring and BYO (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:43:41.885718+00:00"
---

# User Stories — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Personas

The tenant admin binds tools and sets the approval policy that publishes them. The job author imports a spec, binds a toolkit and calls it from a job. Platform security reviews egress, credentials and effect class. Operations reads the tool-call ledger and the deployment state. The Architecture Board owns the delivery contract and its Phase-G decision. The development job is the future consumer of a promoted toolkit, recorded from the design's stakeholder matrix and engaged only through the promotion request.

## Stories

As a tenant admin, I want to import an OpenAPI document or register a service scaffold as a draft toolkit, so that a tenant can author tools without a platform release. As a job author, I want to publish behind a human-default approval gate and call the tool from a job, so that the call is governed and audited. As a tenant admin, I want to bind a remote MCP subset at job or tenant scope, so that only the bound subset is callable. As platform security, I want each call to record one `tool_call` with no credential and the binding ceiling to be the minimum, so that a tool cannot widen its effect. As the Architecture Board, I want promotion to open a request rather than stamp a version, so that the platform version stays under governance.

## Scenarios

The delivered scenarios are: a tool generated from a spec is published and called by a job; a scaffold registers its own OpenAPI; publication waits for a human by default; a tenant policy changes the publication gate without a code change; only the bound MCP subset is callable and each call is audited; a call-time URL is refused and a BYO toolkit is tenant-scoped; the publishing job cannot widen its own effect ceiling; an unbounded draft is refused and an undeclared class defaults to `read`; a destructive tool needs a named approver; and promotion is not an admin toggle. A 3.1 sample imports or is refused with a typed error; the design's dedicated fixture for that scenario was not created (risk T15-R1, open).

## Verify

Each scenario names a test in `crates/actions/tests/tool_authoring.rs` or `byo_tools.rs`; the ten named functions are the merged evidence at PR #666 (merge `a2ef9194eb2c`), whose checks all concluded SUCCESS. The 3.1 scenario is exercised by the 3.1 samples inside `tool_authoring.rs` (the stored `"openapi": "3.1.0"` fixtures), while the dedicated `openapi31.rs` fixture named by the design was not created and is recorded as an open risk, not claimed as a passing test.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #86 — T15 — Tool authoring and BYO
  - #961 — programme: tranche 12 — T15 pack, readiness and its closure record
- This document's published page: `docs/design/docs/output-01a22c6e-6da9-70c0-9961-49bba604f7ed.html`.

## Notes

- Scope: the stories of T15 — Tool authoring and BYO; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
