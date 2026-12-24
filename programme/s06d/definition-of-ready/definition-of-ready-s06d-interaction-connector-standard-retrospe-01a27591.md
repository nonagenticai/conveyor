---
document_id: "01a27591-3e9f-711f-b63e-0c78271b22c5"
version: 1
title: "Definition of Ready — S06d Interaction Connector Standard (retrospective, 2026-11-28)"
project: "S06d"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:38:15.535397+00:00"
---

# Definition of Ready — S06d Interaction Connector Standard

## Independent

S06d's build does not wait on an unmerged sibling slice: it consumes S02, S04, S05, S06, S06b and S06c, which the project row records as needs edges and which the 2026-11-28 snapshot shows measured built. The work lands in its own modules and its own test binaries, so a slice can be reviewed without another slice's branch in the diff.

## Negotiable

The standard's shape was negotiable while it was being written: which kinds ship first, which fields a ConnectorSpec carries, and how much of the command grammar is shared. The delivered cut is Telegram and the JSON webhook as the adapter kinds, with web as the human session and mcp as the licence principal, and the command vocabulary is the plan's §2 grammar rather than a fixed external contract.

## Valuable

The value is stated in the charter and the brief: the next interaction app is one registry entry instead of a new subsystem, config and credentials are rows instead of environment variables, and one approval resolves once across every channel with an auditable loss. Each benefit maps to a deliverable in the WBS rather than to an activity.

## Estimable

The plan enumerates the work in countable units: one migration (0038), four modules (channel, channel::command, channel::connectors, interaction), one inbound route, one worker hook for dispatch and close, and seven channels actions. The §5 gate names the binaries, so the size and the proof are both visible before the work starts.

## Small

The delivered scope fits one slice: the registry and its two adapters, the binding and grant tables, the inbound route, the shared grammar, the dispatcher and close sweep, and the policy actions. It adds no second state machine and no per-connector configuration surface, which is what keeps the change bounded to the connector seam.

## Testable

Every acceptance behaviour has a named suite: channel_inbound for the route and grammar, channel_policy for binding validation and the machine floor, interaction_dispatch for multicast and first response, and externals_declared for the absence of per-connector environment configuration. The plan's §5 gate is the single recorded verdict, so the Definition of Done can read one result per criterion.

## Dependencies

The typed dependencies are needs S02, S04, S05, S06, S06b and S06c, recorded on the project row in the 2026-11-28 snapshot. S02 supplies the workspace, tenancy and auth skeleton, S04 the registry and invoke authority, S05 projects and cards, S06 approvals and events, S06b the licence machine principal, and S06c the MCP task extension; S02, S04, S06b and S06c are closed and S05 and S06 are active while measured built.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
