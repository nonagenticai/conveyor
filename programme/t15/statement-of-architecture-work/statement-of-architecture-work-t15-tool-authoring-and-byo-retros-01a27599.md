---
document_id: "01a27599-413d-7795-bead-abf1583c6110"
version: 1
title: "Statement of Architecture Work — T15 Tool authoring and BYO (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:43:41.425403+00:00"
---

# Statement of Architecture Work — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Assignment

The architecture work assigns T15 the tool estate's authoring front door: OpenAPI draft import, service-scaffold registration, remote-MCP discovery as a client, tenant-binding resolution in the broker and the promotion request. T13 owns the four tool aggregates and the call path; T14 imports the estate; T6 supplies service registration. This statement governs the retrospective record of a project the record marks closed and measured built, authored against the 2026-11-28 readiness snapshot and read under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Scope

In scope are the draft lifecycle on `governed_asset(kind='tool_draft')`, `toolkits.import_openapi`, `toolkits.import_mcp`, `tool_authoring.draft|validate|test|review`, `tools.publish|retire`, `tool_bindings.create|update|retire` and `toolkits.promote`, with the `approval_policy` extension for approver kind, count and expiry. Out of scope are tenant code execution, a caller-supplied URL at call time, a second MCP server, a second OpenAPI reader, a second control plane and any archived kag binding; the boundary is the one the design fixed and the delivery kept.

## Responsibilities

The programme architect authors this retrospective statement; the delivery team owns the code and the merged tests; the Architecture Board owns the delivery contract and its decision; platform security owns the review of egress, credentials and effect class; the programme manager owns the closure record. No role in this statement re-decides the build that PR #666 merged, and the tranche-12 authorisation remains the programme owner's act recorded by #1044.

## Acceptance criteria

The gate reads: a tool generated from a spec is published and called by a job; publication approval defaults to a human and is tenant-configurable; a BYO MCP server is bound, narrowed and audited; a tenant cannot exceed its effect ceiling. The refusals are part of the acceptance: an unbounded draft is refused, an undeclared class defaults to `read`, and a destructive tool needs a named approver. The merged tests in `tool_authoring.rs` and `byo_tools.rs` are the evidence, and the closure review records the same four criteria with their test names.

## Contract

The delivery contract is this pack's `delivery_contract`: it names the commitments, the compliance route at the receipt's snapshot, the Board's approval and the acceptance manifest `acceptance/programme/T15.toml`. It is approved under the standing delegation and does not reopen the delivered architecture; its change-control clause records that this unit's one change is the T15 manifest's acceptance-standard correction, justified in the tranche-12 readiness gate.
