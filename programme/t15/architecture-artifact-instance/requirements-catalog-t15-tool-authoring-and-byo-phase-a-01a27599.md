---
document_id: "01a27599-2d7a-75a7-8a9f-a749fcedb8d8"
version: 1
title: "Requirements Catalog — T15 Tool authoring and BYO (Phase A)"
project: "T15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:30.888607+00:00"
---

# Requirements Catalog — T15 (Phase A)

## Metadata

Type catalog, version 1, owner the T15 project (#86), reviewer the Architecture Board at the 2026-11-28 retrospective, phase A, plateau PSA, related project T15 in tranche 12. The seven requirements are the design's R-T15-1 to R7, each paired with the action and the test suite its acceptance names.

## Entries

The catalog covers the OpenAPI draft import, the service-scaffold registration, the remote-MCP binding, the tenant binding and its narrowing rule, the human-default publication gate, the promotion request and the one-call audit. Each row names the carrying action and the merged test binary, so the requirement is read against evidence rather than prose.

## Links

The catalog is realized by the Solution Concept Diagram's nine edges and realizes the Driver/Goal/Objective catalog's O1–O3. Its R5 is the requirement the Stakeholder Map's publication concern depends on, which is why the map links here rather than the reverse.

## Document

The source is `docs/plans/inception/T15/02-architecture-design.md` § Architecture artefacts (Requirements) and § Acceptance; the merged tests are `crates/actions/tests/tool_authoring.rs` and `byo_tools.rs` at PR #666. The gate is SPEC_V2 §12.
