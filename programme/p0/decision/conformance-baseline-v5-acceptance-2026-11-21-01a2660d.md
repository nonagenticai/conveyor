---
document_id: "01a2660d-8425-7690-b8a6-9d5dc9971493"
version: 1
title: "Conformance baseline v5 — acceptance (2026-11-21)"
project: "P0"
unit: "#526"
category: "decision"
published_at: "2026-12-11T17:54:34.593670+00:00"
---

# Conformance baseline v5 — acceptance (2026-11-21)

## Context

The U5b batch reworked tranche 1 — S02, T1 and T11 — through the reconstituted lifecycle and
re-derived the ledger from a fresh snapshot of the live record: `git_sha`
`d367a4a992ca5338c82466e9d6ef308e62b01ba6`, generated `2026-11-21T19:48:06.428670+00:00`, 128
published outputs. The committed v4 baseline was derived before the batch; the fresh audit
reports **182 P0/P1 entries — 27 P0 / 155 P1** and 3 P2.

The batch closed **14 entries** and deleted them, not re-dated: 3 P0
(`closed_without_closure_review` T1 and T11; `pi_plan_missing` tranche 1 PI) and 11 P1
(`contract_missing` T1 and T11; `mandatory_artefacts` S02, T1 and T11;
`unpublished_declared_output` S02, T1 and T11; `pi_cadence_missing`, `backlog_refinement_missing`
and `pi_objectives_missing` for tranche 1). One new **P2** records that the definition seed still
says S02 is active while the live record closes it: the seed is the programme definition image,
and this batch does not rewrite the definition to match the record.

S02's acceptance gained the proof issue #2 named: `apps/server/tests/jobs_lease_two_workers.rs`
(P2.1–P2.3), local PASS (11.878 s), preflight run 44938697512 (success). T1 and T11 close with
their retrospective records and the honest gaps the review names: T1 had no contemporaneous
governance record, and T11 has no calibrated C0–C5 threshold row.

## Decision

`conveyor-approver` accepts baseline v5 under the U5 delegation
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, with `conveyor-e2e` as executor. Every entry carries a
disposition (`rework`, except S06a's one `fold`), the programme owner and an expiry of
2027-02-18; the batch that fixes an entry deletes it.

## Consequences

The strict audit is green against v5: no new P0/P1 and no entry without a live gap. The
tranche-1 review can proceed on a ledger that matches the live record. The next batch
(tranche 2: S03, T2) starts from these 182 entries plus the three P2 observations.

## Evidence

- Snapshot `d367a4a992ca5338c82466e9d6ef308e62b01ba6`, generated
  `2026-11-21T19:48:06.428670+00:00`, manifest sha256
  `f135ff3789cfb930fef38bbdf7ac2a466705c8f5e3ffe34a940716898cef4334`, 128 published outputs.
- `docs/evidence/conformance-baseline.json` (version 5).
- `acceptance/programme/{S02,T1,T11}.toml` green at the same snapshot; evidence in
  `docs/evidence/rework/{S02,T1,T11}.json`.
- Lessons from the tranche-1 retro: `01a1ff82-cc70-7b18-bb12-6501ac4239e4`,
  `01a1ff82-e836-7867-981f-4bdfcfa860f0`, `01a1ff83-06d1-7ff1-84c4-1f0d7957efc7`,
  `01a1ff83-23de-713d-8099-d3e9ec8d74ea`, `01a1ff83-3f5c-7734-830a-c8bb6c45024f`.
