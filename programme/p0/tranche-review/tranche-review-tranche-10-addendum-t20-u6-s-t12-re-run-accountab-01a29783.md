---
document_id: "01a29783-8ccc-722c-acdf-0780c3a02efe"
version: 1
title: "Tranche review — tranche 10 addendum: T20 U6's T12 re-run accountable-seat copy"
project: "P0"
unit: "tranche-10"
category: "tranche-review"
published_at: "2026-12-21T07:33:40.948556+00:00"
---

# Tranche review — tranche 10 addendum: T20 membership and T20 U6's T12 re-run accountable-seat copy

This is an addendum to the tranche-10 review record, published 2026-12-21 for conveyor#3193. It records T20's tranche-10 membership and the tranche-review copy of T12's re-run for T20 U6. It records no tranche decision and changes no existing review row.

## Evidence

- **T20 membership.** `seed/programme.json` carries T20 with `meta.tranche: 10`; `seed/programme-definition.json` tranche 10's exit text names S12, T5 and T20. The live T20 project row is `01a249bc-6380-7de8-bf09-8367397aa880` (active, ADM phase G).
- **Existing tranche-10 record (unchanged).** Tranche 10 (`01a1e9e1-28de-7da4-a03d-3147cb34a775`) is `closed`; its review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, reviewed 2026-11-30T08:10:51Z, version 1) and the published review document `01a275b0-2610-775b-a8b8-403254fd28e1` ("Tranche review — tranche 10 (2026-11-30)") are unchanged by this addendum. The live tranche row's exit criteria still name S12 and T5 only; T20's membership is recorded here and in the seed, and updating the live tranche row is left to the owner's change-control path.
- **T20 U6's T12 re-run copy.** T20 re-ran T12's organisation-loop acceptance with the organisation chart in place. The re-run executed `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance` and `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance_one_human`; receipt in CI run `50740124212` (`ci`, event `merge_group`, conclusion `success`, head SHA `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, the unit's base `origin/main`; the delivery unit changes no Rust source, manifest or build input), job `checks-shard (3)`, per-test lines: `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance_one_human` and `PASS ... conveyor-server::organisation_loop architecture_and_benefits_acceptance`.
- **Repository copy and receipt.** `docs/evidence/t20/tranche-review/tranche-review-copy.md` and `docs/evidence/t20/tranche-review/t12-rerun-receipt.json` (with `ci-run-50740124212.json`).
- **Source of the resolution table.** `docs/plans/T12/evidence.md` §"T20 re-run — the loop's benefits name their accountable seat".

## Benefit status

The benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a resolution instrument, not a measurement: no baseline, target, measurement or realization claim is made here; B7 remains unmeasured and the benefit stays unmeasured.

| Benefit | Accountable seat | Resolution |
|---|---|---|
| `B-LOOP` — the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` — the programme's `A` |
| `B-LOOP-SOLE` — the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 — the seat itself holds `approve` |

The live half was **not exercised in this re-run** (owner ruling 2026-11-24): the re-run is the harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction (2026-12-11)** in `docs/plans/T12/evidence.md`.

## Risk and issue register

- The 2026-11-30 tranche-10 review predates the live T20 project row (created 2026-12-06T05:03:21Z) and the live tranche row names only S12 and T5; T20's membership is recorded from the seed in this copy, and the live tranche-row text remains the owner's change-control path.
- Tranche 10 is closed: a second review is refused (`review_tranche_tx`, `TrancheNotReviewable`) and `tranches.review` requires an active published `tranche-review` document and a distinct approver. Any re-review is the sponsoring group's act through `tranches.review`, never a session-written decision.
- T12's acceptance remains open on its two recorded items (#3132): the rollback exercise receipt (#3136) and the live benefit-clause verdict (#3134). This copy changes neither T12's acceptance nor its live-half readings.
- B7 / the benefit remains unmeasured; no value, target, measurement date, benefit owner or realization percentage is asserted here.

## Decision

No tranche decision is recorded by this addendum. The existing tranche-10 review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, 2026-11-30T08:10:51Z) stands unchanged; this document records T20 U6's T12 re-run accountable-seat copy and T20's tranche-10 membership only. A re-review, if desired, remains the sponsoring group's `tranches.review` act through its distinct approver.
