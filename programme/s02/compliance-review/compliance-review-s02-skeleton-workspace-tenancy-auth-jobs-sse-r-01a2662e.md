---
document_id: "01a2662e-4968-73e1-bd1b-169d770e1f91"
version: 1
title: "Compliance Review — S02 (Skeleton — workspace, tenancy, auth, jobs, SSE) (retrospective, issue #1468)"
project: "S02"
unit: "S02"
category: "compliance-review"
published_at: "2026-12-11T18:09:36.905967+00:00"
---

# Compliance review — S02
## Relationship

`compliant`. Review `01a1ff87-19a4-783f-85c5-033d5f38cedf` (reviewed 2026-11-21T19:13:26.122519+00:00) records the Phase-G relationship of S02's delivery to its governing contract `01a1ff85-bda3-7671-a5b1-42eae3b0e6ee`.

## Findings

Recorded retrospectively on 2026-11-21 under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. Level compliant: S02's Statement of Architecture Work, delivery contract and A–D artefacts are recorded against the delivered tree (migrations/0001_platform.sql; crates/store, crates/auth, crates/api; compose.yaml). The S2 gate's two-tenant isolation and login proofs are carried by apps/server/tests/rls.rs and the dev principal path; the append-only audit, fail-closed licence, SSE replay and SIGKILL/lease-reclaim proofs are carried by the named tests and modules. The long-job lease/recovery proof under two concurrent workers was outstanding: issue #2 named a test that did not exist on main or the branch. This batch lands apps/server/tests/jobs_lease_two_workers.rs at d367a4a9; two real `conveyor worker` children poll the same tenant while a stub holds one licence.sync handler for four leases, and P2.1–P2.3 are asserted from the row and the stub counter (attempts stays 1, the handler runs once, the finish is succeeded and the lease is cleared). Local run: `nextest run -p conveyor-server --test jobs_lease_two_workers` -> PASS (11.878 s); preflight 44938697512 (success). The acceptance is met

## Waivers

None recorded: the tenant's architecture waivers are empty for this project.

## Decision

`compliant`, recorded on the review row `01a1ff87-19a4-783f-85c5-033d5f38cedf`.
