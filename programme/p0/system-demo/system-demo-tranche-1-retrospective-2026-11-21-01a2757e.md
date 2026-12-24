---
document_id: "01a2757e-248f-7796-9b73-61b0e28d8ae0"
version: 1
title: "System Demo — tranche 1 (retrospective, 2026-11-21)"
project: "P0"
unit: "tranche-1"
category: "system-demo"
published_at: "2026-12-14T17:04:31.079266+00:00"
---

# System demo — tranche 1 (retrospective, 2026-11-21)

Every completed deliverable exhibits its evidence; no demo, no credit.

## Demonstrated

- **S02 — the skeleton.** The two-worker long-handler proof issue #2 named is landed:
  `apps/server/tests/jobs_lease_two_workers.rs` (P2.1–P2.3) runs two real workers with
  `JOB_LEASE_SECS=2` against a handler held for four leases. Manifest 13/13 green.
- **T1 — the plan spine.** The ten gate scenarios are proved by named tests in
  `crates/actions/tests/plan_spine.rs`, `crates/api/tests/approval_dual.rs` and
  `crates/actions/tests/programme_baseline.rs`. Manifest 14/14 green.
- **T11 — metrics and metering.** The eight actions and eight integration tests recompute every
  metric from rows. Manifest 14/14 green; no calibrated C0–C5 threshold row is claimed.

## Evidence

- `acceptance/programme/S02.toml` 13/13, `T1.toml` 14/14, `T11.toml` 14/14 at snapshot
  `d367a4a992ca5338c82466e9d6ef308e62b01ba6`, generated `2026-11-21T19:48:06Z`.
- `apps/server/tests/jobs_lease_two_workers.rs`: local PASS (11.878 s); preflight run 44938697512
  (success) at the same SHA.
- `docs/evidence/rework/S02.json`, `T1.json`, `T11.json`; the transcripts in
  `docs/evidence/rework/<KEY>/transcript.jsonl`.

## Credits

- S02: `01a1ff87-9e5c-7454-8f79-8b33ada96519`
- T1: `01a1ff8c-29be-7604-a144-0bcc7a1ea107`
- T11: `01a1ff90-cd9e-7afc-afc7-ce5bac11a07f`

## Findings

- S02's acceptance instrument named a test that did not exist; it is landed in this batch.
- T1 had no contemporaneous charter, SoAW, contract or review; the closure is a retrospective
  reconstruction and does not attest contemporaneous intent.
- T11 has no live C0–C5 threshold row calibrated from real data; only the mechanism and its tests
  are claimed.
- The rework runner left stale published claims and created artefacts without a type binding;
  both are fixed and re-tested in this batch.

## Links

- Tranche-1 record: `docs/evidence/rework/tranche-1/acts.md`.
- PI plan `01a1ff76-1ac5-7318-9d4f-2e4b5af310f1`; PI objectives
  `01a1ff76-5199-7175-b850-c234588ff48f`.
