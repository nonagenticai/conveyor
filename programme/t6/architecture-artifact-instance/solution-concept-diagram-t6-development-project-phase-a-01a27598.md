---
document_id: "01a27598-9774-7278-86fb-b8b84f22dfb8"
version: 1
title: "Solution Concept Diagram — T6 Development project (Phase A)"
project: "T6"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:50.052908+00:00"
---

# Solution Concept Diagram — T6 Development project (Phase A)

## Metadata

Type: solution concept. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase A, PSA plateau, project T6.

## Entries

One chain: the implementer's lane produces a pull request, the repository's CI decides the run, the project row records each step with its approver, and the deploy applies a digest with a tested rollback and a live probe. No step is skipped and no gate is decided by the builder.

## Links

Reuses the Stakeholder Map: the implementer's exclusion is what the chain's approver columns encode, and the release manager's seat is the one that reads the live probe.

## Document

The concept is a governance chain, not a pipeline diagram. Its output is a record a reviewer can read: who approved the merge, which run refused it, which digest deployed, and what the rollback would restore.
