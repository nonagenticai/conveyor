---
document_id: "01a27594-b0bc-71b3-b745-c6d7a0fccee6"
version: 1
title: "Architecture Requirement Catalog — PLATFORM (retrospective, 2026-11-26)"
project: "PLATFORM"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:44:53.320506+00:00"
---

## Metadata

The requirement catalog states what the architecture must be able to prove. AR1 is one record: the seed, the snapshot and the published pack agree at every review. AR2 is one action surface: every state change is a registered action with a read-back. AR3 is the benefit measurement record. AR4 is the delivery contract rule.

## Entries

Each requirement names its source and its verification. AR1 comes from B6 and the conformance baseline, verified by the coverage and register checks. AR2 comes from the action registry, verified by the projection and the audit. AR3 comes from SPEC_V2 §8.3, verified by the benefit lifecycle tests. AR4 comes from TOGAF and D63, verified by the contract and phase gates.

## Links

The catalog is the architecture's own requirements, distinct from the platform's operational ones. A requirement that cannot name a verification is removed or rewritten. The four rows are the ones the rework's decisions and the standards impose on this record.

## Document

The catalog closes the platform's artefact set. The requirements are the tests the platform's next review will run; the change catalog records the changes that made them true. Together they are the platform's argument that the standing project is governed, not merely running.
