---
document_id: "01a27599-331b-7600-95d4-526235870f95"
version: 1
title: "Solution Concept Diagram — T15 Tool authoring and BYO (Phase A)"
project: "T15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:32.075063+00:00"
---

# Solution Concept Diagram — T15 (Phase A)

## Metadata

Type diagram, version 1, owner the T15 project (#86), reviewer the Architecture Board at the 2026-11-28 retrospective, phase A, plateau PSA, related project T15. The nine edges are the design's solution concept, restated as the derivation, dependency, realization and reuse paths the pack records.

## Entries

The diagram starts at an OpenAPI document or a service scaffold and ends at an audited tool_call, passing through the draft lifecycle, the validation and replay, the approval gate, the immutable publication, the binding and its ceiling, and the promotion request. Two edges reuse existing stores: approval_policy for the gate and secret for the alias.

## Links

The diagram realizes the Requirements Catalog's seven requirements and reuses the Technology Standards Catalog's approval_policy and secret rows. Its E4 is the realization the Business Capability Map's publication governance names, and E6 is the call path the data catalog records.

## Document

The source is `docs/plans/inception/T15/02-architecture-design.md` § Architecture artefacts (Solution concept) and § Decisions D1–D7; the delivered route is PR #666. The acceptance is SPEC_V2 §12.
