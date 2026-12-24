---
document_id: "01a2758d-503f-71db-a3ba-d52bcfa717e6"
version: 1
title: "Project Brief — S06b (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:35:37.638177+00:00"
---

# Project Brief — S06b Agent Direct Interface (retrospective, 2026-11-27)

## Outcome

An agent operates the conveyor over the conveyor's own `/mcp` surface: it creates a project, reads its progress, answers an approval and closes the project, and the decision records `decided_by_kind='agent'`. The outcome is true in the tree today on the loopback path and is exercised by the `mcp_agent` suite; the deployed agent-app run is S14's gate.

## Boundary

S06b owns the tool key, the machine principal, attribution, the approval-request action and the agent-side registration contract. It does not own the `/mcp` transport or scope filtering (S04), the approval state machine (S06), the copilot surface (S10), MCP tasks (S06c), workflow authoring (S13), or the signed channel it supersedes (S06a). The `fr` toolkit retires at cutover and is not carried.

## Reuse sources

The slice plan's source table names what S06b reads from S04, S05, S06 and the agent's `mcp_import.rs`. The machine authenticator reuses the one-membership rule and the JWT-shape rule already in `authenticate`; the approval-request action reuses `insert_approval_tx`; the tool surface reuses the registry's `tool_json` and adds only `_meta.operation`.

## Inception units

The plan's build order is the inception sequence: re-capture the agent and mcp_server SHAs, add the tool key, add `Principal.kind`, add the machine authenticator and cache, wire it before membership resolution, add `approvals.request`, fix the three attribution sites, add the scoping test, run the end-to-end session, and regenerate the served lock. Each step has a named test binary in the plan.

## Dependencies

S04 supplies the registry and the `/mcp` transport; S05 supplies `projects.create|get|close` and `cards.get`; S06 supplies `approvals.list|decide` and `events.list`. S06b in turn unblocks S10's copilot projection and S14's deployed agent task. The project row records these edges, and all upstream members are green at the same snapshot.

## Acceptance

The plan's §7 property table is the acceptance: the tool key, the import, the machine-auth tenant isolation, the JWT-shape rule, attribution, escalation, the end-to-end task, and the absence of a middleman header or host. The content is accepted when `crates/api/tests/mcp_agent.rs` and `crates/actions/tests/mcp_meta.rs` pass and the receipt is green on the 17 manifest checks.

## Capabilities

Machine identity from a licence bearer, a scoped tool list, agent-operated project delivery, standalone gate escalation and attributable decisions. Each capability is delivered by a named module in the Phase C catalog and proven by a named suite; none depends on the retired signed channel.

## Plan

The plan is `docs/plans/slices/S06b-agent-direct-interface.md`. Its build order is complete in the tree; this brief is the retrospective reading of it. The live agent-app task, the importer check and the deployed run stay S14's, and the tranche-6 review is the project's closure forum.
