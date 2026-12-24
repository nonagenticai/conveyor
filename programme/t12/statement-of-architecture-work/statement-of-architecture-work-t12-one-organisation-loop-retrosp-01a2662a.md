---
document_id: "01a2662a-b28e-77ef-9042-8be7b58534ee"
version: 1
title: "Statement of Architecture Work — T12 One organisation loop (retrospective, 2026-11-28)"
project: "T12"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:07:55.861926+00:00"
---

# Statement of Architecture Work — T12 One organisation loop (retrospective, 2026-11-28)

## Assignment

The architecture work assigns T12 V2's acceptance: one tenant drives the registered actions through every loop stage in one server-harness file family and asserts the audit row, the budget refusal and the benefit attribution at each transition. This is the retrospective statement for a project the replay record carries as closed at version 12 with `meta.measured_status` built — a row whose `updated_at` 2026-11-27T03:02:59Z arrived with the record copy taken at 2026-11-28T17:04:57.486Z — read at the 2026-11-28 snapshot under the standing delegation.

## Scope

In scope: `apps/server/tests/organisation_loop.rs` with its twelve scenarios and the fixture rows a refusal needs. Out of scope: any production table, action, module or migration; a loop aggregate; a second audit writer; a coach, kata or development implementation inside the test; and an HTTP client that bypasses the action registry. The harness reuses `organisation_gate.rs`'s fixture pattern and adds no second database harness.

## Responsibilities

The programme architect authors this statement; the delivery team is accountable for the harness; the Architecture Board reviews the artefact set and the Phase-G level; the SRO accepts the closure at the tranche-13 review; the BCM is consulted on the operational-area attribution and the delta; and the tenant sponsor is accountable for the gate as a whole.

## Acceptance criteria

The gate is `SPEC_V2` §12 T12 verbatim, mapped to P1–P12. The record carries the project as measured built and the harness merged as PR #670. The four open acceptance items — P7's live half unexercised, the rollback exercise not run, no conveyor-side budget refusal and no live benefit delta — are stated, not claimed as met. The compile verdict is the repository's GitHub-hosted preflight, not a retired `rbuild` command.

## Contract

The contract is the delivery contract this pack carries: registry-driven actions only; one audit row per transition with tenant, actor kind and evidence ref; spend derived at call grain; the P6/P7 live halves visibly not-run with #8; and no new table, action family or migration.
