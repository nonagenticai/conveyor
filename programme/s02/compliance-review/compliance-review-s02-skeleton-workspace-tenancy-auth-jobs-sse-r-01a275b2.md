---
document_id: "01a275b2-36b7-72aa-9137-b8a4fb0e2025"
version: 1
title: "Compliance Review — S02 (Skeleton — workspace, tenancy, auth, jobs, SSE) (retrospective, issue #1468)"
project: "S02"
unit: "S02"
category: "compliance-review"
published_at: "2026-12-14T18:01:07.278840+00:00"
---

# Compliance review — S02

## Relationship

`compliant`. Review `01a1ff87-19a4-783f-85c5-033d5f38cedf` (reviewed 2026-11-21T19:13:26.122519+00:00) records the Phase-G relationship of S02's delivery to its governing contract `01a1ff85-bda3-7671-a5b1-42eae3b0e6ee`.
The relationship recorded here is the Phase-G link between this unit's delivery and the governing contract named above; this retrospective document restates that link for the published record and leaves the review level and every identifier it cites unchanged.

## Findings

Recorded retrospectively on 2026-11-21 under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. Level compliant: S02's Statement of Architecture Work, delivery contract and A–D artefacts are recorded against the delivered tree (migrations/0001_platform.sql; crates/store, crates/auth, crates/api; compose.yaml). The S2 gate's two-tenant isolation and login proofs are carried by apps/server/tests/rls.rs and the dev principal path; the append-only audit, fail-closed licence, SSE replay and SIGKILL/lease-reclaim proofs are carried by the named tests and modules. The long-job lease/recovery proof under two concurrent workers was outstanding: issue #2 named a test that did not exist on main or the branch. This batch lands apps/server/tests/jobs_lease_two_workers.rs at d367a4a9; two real `conveyor worker` children poll the same tenant while a stub holds one licence.sync handler for four leases, and P2.1–P2.3 are asserted from the row and the stub counter (attempts stays 1, the handler runs once, the finish is succeeded and the lease is cleared). Local run: `nextest run -p conveyor-server --test jobs_lease_two_workers` -> PASS (11.878 s); preflight 44938697512 (success). The acceptance is met
Taken together, these findings set the level recorded in the Decision section. Each finding is preserved as the review row carries it, with the code or note where one is recorded; this document adds no finding and accepts no deviation beyond what the row states, and the named files, tests and identifiers remain the evidence the review relies on.

## Waivers

None recorded: the tenant's architecture waivers are empty for this project.
No architecture waiver is recorded for this project: the tenant's architecture.waivers set is empty. No clause of the governing contract has been waived and no deviation has been accepted by waiver, so each finding listed above stands as recorded and the review level rests on the evidence and delegation the findings name. Any later acceptance of a deviation would need its own waiver row and cannot be read into this review.

## Decision

`compliant`, recorded on the review row `01a1ff87-19a4-783f-85c5-033d5f38cedf`.
The decision stands exactly as recorded on the review row `01a1ff87-19a4-783f-85c5-033d5f38cedf`: this document repeats the review's own level and neither raises nor lowers it. No waiver was needed to reach the level and no deviation was accepted in place of a clause; where a finding records a deviation, that deviation remains visible in the Findings section above and is not cured by this publication.
