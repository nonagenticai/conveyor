---
document_id: "01a2758c-06e4-724c-8dcb-59d9f8353fd6"
version: 1
title: "Technology Standards Catalog — T10 SAFe cadence and MSP tranches (Phase D)"
project: "T10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:13.944076+00:00"
---

## Metadata

Type catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d36-70c1-a5e8-f50956c5e3f9; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten standards. PostgreSQL 18 carries the cadence, tranche, demo, lesson and benefit tables in migrations/0056_cadence_tranche.sql; the Rust workspace is the implementation standard. WSJF is computed in the domain and never stored; the cadence state machine moves only along its table; the PI plan approval is the materialisation gate; demo evidence is an array of typed refs; retro closure requires a lesson per finding. Three standards are recorded as not met or partial: the tranche-review evidence check, the benefit-measurement value pair, and the programme governance rules around ownership, closure bypass and closure scope.

## Links

Derives from the Phase C data catalog and the repository's technology base. Reuses the workspace's PostgreSQL 18 and Rust standards and the delivery policy in docs/plans/03-DELIVERY.md. The compile and test verdict comes from the GitHub-hosted preflight.yml, never from local Rust compilation.

## Document

The catalog is the technology view of the slice. It distinguishes a standard that is implemented and proved by a named test from a standard whose row exists but whose check is too weak; the latter are recorded with their finding codes rather than presented as met.
