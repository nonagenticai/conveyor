---
document_id: "01a27591-2a16-7775-b025-d6f178c51d56"
version: 1
title: "User Stories — S06d Interaction Connector Standard (retrospective, 2026-11-28)"
project: "S06d"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:38:09.316504+00:00"
---

# User Stories — S06d Interaction Connector Standard

## Personas

The standard serves four personas named in the slice plan's objective and its §2 table: the tenant admin, who binds a connector and owns the grant matrix; the connector builder, who adds a kind; the approval responder, who answers a gate from whichever channel they hold; and the platform operator, who runs the dispatch and close worker. The mcp kind adds the licence principal S06b supplies, so an agent can answer a gate as a machine binding without a new persona.

## Stories

- As a tenant admin, I want to bind a connector kind from the web UI with a typed config and named secrets, so that credentials are Postgres rows and no per-connector environment variable exists.
- As a connector builder, I want to add a kind as one ConnectorSpec with authenticate/parse/send, so that the next interaction app costs one registry entry rather than a subsystem.
- As an approval responder, I want a pending approval offered on every eligible channel, so that the first terminal response decides it.
- As a security owner, I want the machine floor and eval gates enforced by the action layer, so that no stored grant can widen them.
- As a platform operator, I want the losing deliveries expired and notified once, so that the decision has an auditable loss without a second state machine.

## Scenarios

Given a tenant holds a binding whose config omits a required field, when channels.bind validates it against the kind's config_schema, then the bind is refused and no row is written. Given an inbound platform payload, when the adapter authenticates with the binding's sealed secret and parses it, then the shared command grammar maps it to approve, run, close, do or help and invoke runs with Authority::Channel. Given a pending approval with two eligible machine bindings and one web inbox, when interaction.dispatch fans it out, then each gets one delivery and the dispatch primary key prevents a second fan-out. Given the first terminal decision arrives, when interaction.close runs, then every live sibling becomes expired with last_error 'superseded: resolved via <channel>' and one closure notice is sent per dispatch. Given a tenant admin tries to grant a machine channel an eval sign-off, when channels.policy_set and invoke evaluate machine_forbidden, then the grant and the call are refused.

## Verify

The stories are verified by `crates/api/tests/channel_inbound.rs` for the inbound route and grammar, `crates/api/tests/channel_policy.rs` for binding validation and the machine floor, `apps/server/tests/interaction_dispatch.rs` for multicast and the first-response close, and `crates/api/tests/externals_declared.rs` for the absence of per-connector environment configuration. The recorded verdict is the plan's §5 gate at `99ed39f` plus the five-failure fix, with the full workspace suite not repeated end-to-end afterwards.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a2292e-6b36-74f8-9e02-1cfe85201344.html`.

## Notes

- Scope: the stories of S06d — Interaction connector standard — web, Telegram, MCP first; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
