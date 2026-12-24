---
document_id: "01a2758e-014e-73dc-90ed-f99661909ced"
version: 1
title: "Data entity catalog — usage inventory"
project: "S00"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:48.020258+00:00"
---

# Data entity catalog — usage inventory

## Metadata

Retrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.

## Entries

Nine entities. The parity row is the contract's unit and carries exactly nine fields. The manifests hold the raw surface per application. matched.tsv joins an operation to an endpoint as evidence only, never as identity. Two Loki samples hold the traffic record with a positive control each. The execution census is bounded to 72 hours and 470 rows. The table counts cover 88 fr base tables, 57 RM domain tables and 33 Planka domain tables, with the migration tables named beside them. The Keycloak client row supplies client evidence without tokens. The SUMMARY hash binds the whole record.

## Links

This artefact carries two typed edges: Business capability map — usage inventory and Solution concept — usage inventory, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: name the stored entities the inventory is built from and proved with. Scope: the parity row, the manifests, the matched evidence, the two samples, the execution census, the row counts and the sign-off hash. It was authored retrospectively on 2026-11-26 from the schemas and the evidence paths the plan names, so the catalogue does not invent a table or a key the record does not carry.
