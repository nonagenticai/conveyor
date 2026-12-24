---
document_id: "01a2758c-c521-758f-8477-a9f342c44c77"
version: 1
title: "Technology Standards Catalog — T7 Operations (Phase D)"
project: "T7"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:13.223121+00:00"
---

# Technology Standards Catalog — T7 Operations (Phase D)

## Metadata

Type catalog; phase d; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d34-7f89-a0be-f3de3c9f540e; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 8 entries. Language — Rust for the five incident actions, the four writes and the gate; Kubernetes — the in-cluster client for the write verbs and the read family; the API returns the observed state; Approval policy — the tenant's policy is the quorum floor; a one-decision ops gate is refused; Dry run — a recorded ok action_invocation of the same action and input, matched by request_hash; Dual control — two distinct human approvers; a job participant does not count; Card meta keys — triaged_at, mitigated_at, mitigation, postmortem, evidence, resolved_at; Web — the /operations route and the Operations E2E; Evidence — the 31-test operations suite and the two T7 findings fixed at ca155fada. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position.

## Links

The artefact is not an orphan: Stakeholder Map — T7 Operations (Phase A) (dependency). The link kinds are the four §8.1 kinds and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Technology Standards Catalog — T7 Operations (Phase D) for T7. It is anchored in SPEC_V2 §6.5/§9.2, the issue #78 delivery, the executed T7-acceptance suite and the two fixes at ca155fada: the incident lifecycle, the four gated writes, the postmortem/kata loop and the console are the build the record now governs. The artefact is authored for the retrospective close; where the execution record and the plan differ, the execution record is carried.
