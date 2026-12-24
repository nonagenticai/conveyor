---
document_id: "01a27591-6cac-7044-a3c8-83d163816297"
version: 1
title: "Project Brief — S06d (retrospective, 2026-11-29)"
project: "S06d"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:38:19.267631+00:00"
---

# Project Brief — S06d Interaction Connector Standard (retrospective, 2026-11-28)

## Outcome

The connector standard is the built capability that makes a new user-interaction app one registry entry: a ConnectorSpec per kind carrying its typed config schema, secret names, default grants, capabilities and authenticate/parse/send functions; one binding row; one inbound route; one shared command grammar; one multicast dispatcher with a first-response close; and a tenant-admin grant matrix. Web, Telegram and MCP are the first three instances, and the next connector no longer rebuilds parsing, identity, grants, retries or delivery state.

## Boundary

S06d owns the connector registry, the binding and its config validation, the one inbound route, the command grammar, multicast dispatch, the first-response close and the policy matrix. It does not own the action registry or invoke (S04), projects and cards (S05), the approval state machine and events (S06), the machine principal (S06b) or MCP tasks (S06c). A second approval state machine, per-connector environment variables and machine grants for the web channel are explicitly outside it.

## Reuse sources

The slice plan's §2 table names what S06d reuses: the S06 approval state machine and its decision writer, the S04 action registry and Authority path, the S05 project and card actions reached through the grammar's do form, and S06b's licence principal for the mcp kind. Inside the crate the adapters reuse one config-schema validator, one sealed-secret accessor and one delivery-state writer rather than growing per-kind copies of each.

## Inception units

The plan's build order is the inception sequence: add migration 0038 with the binding, grant, dispatch and delivery tables under forced row-level security; define ConnectorSpec and the two shipped adapters; add the shared command grammar; add the one inbound route; add the multicast dispatcher and the close sweep to the worker; add channels.kinds/bind/get/list/unbind/test and channels.policy_get/set/reset; then regenerate the served lock. Each step names the suite the plan's §5 gate re-ran after the fix.

## Dependencies

The project row records needs edges to S02, S04, S05, S06, S06b and S06c. S02 supplies the workspace, tenancy, auth, jobs and SSE skeleton, S04 the registry and the invoke authority, S05 the project and card actions, S06 the approval machine and events, S06b the licence machine principal that makes mcp a connector identity, and S06c the MCP task extension. At the 2026-11-28 snapshot S02, S04, S06b and S06c are closed; S05 and S06 remain active rows while measured built.

## Acceptance

Acceptance is the slice plan's §5 gate at `99ed39f` plus the five-failure fix: clippy and fmt clean, the served OpenAPI lock OK, and the affected binaries re-run green — `conveyor-api --lib`, `externals_declared`, `kata_role`, `channel_inbound`, `channel_policy`, `conveyor-server --test prune`, `interaction_dispatch` and `conveyor-store --lib`. The full suite was not repeated end-to-end after the fixes, and this brief records that rather than implying a clean whole-workspace run.

## Capabilities

Connector onboarding as one registry entry; inbound interaction through one authenticated, parsed route; multicast approval delivery to every eligible channel; first-response resolution with the losing deliveries expired and one closure notice per dispatch; and tenant-admin governance through a stored grant matrix that can narrow but never widen the computed machine floor. Each capability is delivered by a named module in the Phase C catalog and exercised by a named suite.

## Plan

The plan is `docs/plans/slices/S06d-connector-standard.md`; the build is complete in the tree at the pinned snapshot, and this brief is the retrospective reading of it. The tranche-8 rework publishes the lifecycle set this brief belongs to, and the tranche-8 review is the forum that accepts the re-close. No further build step is claimed by this brief.
