---
document_id: "01a2758e-9028-71c7-9664-dcae95d741eb"
version: 1
title: "Statement of Architecture Work — S00 usage inventory (retrospective, 2026-11-26)"
project: "S00"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:40:51.087940+00:00"
---

# Statement of Architecture Work — S00 usage inventory (retrospective, 2026-11-26)

## Assignment

Measure, from durable and sampled evidence, which fr, RM, Planka and n8n operations the estate
actually uses, and publish one signed `parity/parity.yaml` that every later slice consumes as
`parity_ids` and that S14 gates on at 100 % of `used`. Zero-usage surface is dropped rather than
ported (D2/R5). This Statement records the work retrospectively, dated 2026-11-26, under delegation
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Scope

**In:** every fr served operation plus handlers absent from the served spec; all RM routes; all
Planka OpenAPI paths; distinct `(package, resource, operation)` tuples in active n8n workflows; the
named flows `conveyor.start`, `wip.pull`, `ask_fr`, `err.card`; row counts and Keycloak clients as
evidence.

**Out:** coding-*, artifacts, worker_management, inference-router, licenses and billing_service
(D12/D14); n8n flows as features (S13); procedure_management's 54 endpoints (D10); UI screens (S12);
performance; data migration (D7).

## Responsibilities

- **Programme architect (author):** the surface lists, the evidence record, the classification and
  the gate.
- **Programme owner (reviewer and signatory):** signs the inventory — every `used` id will be built,
  every `dropped` id will not.
- **Later slices (consumers):** cite `parity_ids`; no private feature lists.
- **S14 (cutover):** gates on 100 % of `used` and on no `dropped` id being built.

## Acceptance criteria

G1 unique ids; G2 id shape; G3 an acceptance string on every `used` row; G4 every surface exactly
once; G5 manifests reconcile to the row count; G6 two B-class Loki samples when any B `used`
remains; G7 a decision or replacement on every `dropped` row; `check-jsonschema` passes against
`parity/schema.json`. Sign-off records the sha256 of `parity/parity.yaml` in `parity/SUMMARY.md`.

## Contract

This work is executed under the S00 delivery contract, approved by the Architecture Board and
reviewed at Phase G; the contract carries this scope, the WBS deliverable and the acceptance above.
Changes after sign-off are recorded as change-control rows against the scope baseline, not as silent
edits to the inventory.
