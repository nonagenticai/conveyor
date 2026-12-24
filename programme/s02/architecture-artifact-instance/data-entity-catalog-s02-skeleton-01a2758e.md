---
document_id: "01a2758e-e39c-728b-8db8-6b5b387e0ee1"
version: 1
title: "Data entity catalog — S02 Skeleton"
project: "S02"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:10.674644+00:00"
---

# Data entity catalog — S02 Skeleton

## Metadata

Retrospective catalog for S02, authored 2026-11-26. Phase c, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.

## Entries

Eleven tables carry the skeleton. Tenant is the root and carries no row-level security because it is the aggregate the rest hang from; every other table carries tenant_id and a forced policy. Event is both the outbox and the SSE source, so its sequence is the resume key. Job is the leased unit, with status, attempts and lease_expires_at as the columns the proofs read. Audit and action_invocation are the evidence tables; idempotency_key is the replay guard; app_licence is the entitlement row the gate reads.

## Links

The catalog derives from the capability map and from the solution concept: every table serves a named capability and is read or written by a named component. The technology standards record the engine, the role model and the policy shape these tables require. The tenancy column is the join between this catalog and the RLS requirement, which is why the two are reviewed together.

## Document

The document records the data entities as the plan's §5 deliverables fix them: exactly eleven platform tables, not a table per feature. The retrospective adds the tenancy rule each row carries, because that rule is what makes the catalog auditable: a table without tenant_id would be a hole in the isolation gate, and naming it here makes the hole visible before it is built.
