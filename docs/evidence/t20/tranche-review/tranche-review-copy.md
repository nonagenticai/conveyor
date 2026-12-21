# T20 U6 — tranche-review copy of T12's re-run: the accountable seat per benefit

Recorded 2026-12-21 for conveyor#3193. This is the repository copy of the live `tranche-review`
addendum published as document `01a29783-8ccc-722c-acdf-0780c3a02efe` (project P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc`,
unit `tranche-10`, category `tranche-review`, status active, published `2026-12-21T07:33:40.948556Z`, version 1;
publish gate `01a29783-daca-7f58-8443-c2f6a30c669a` decided by the designated approver `conveyor-approver` through the
human-actor route). It records T20's tranche-10 membership and the tranche-review copy of T12's
re-run; it records no tranche decision and changes no existing review row.

## The T12 re-run — the loop's benefits name their accountable seat

T20's organisation chart is in place (positions, the two chains, RACI and the change-chain
escalation), so T12's organisation-loop acceptance re-ran with it (`docs/plans/T12/evidence.md`
§"T20 re-run — the loop's benefits name their accountable seat").

- **Executed tests.** `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance`
  and `apps/server/tests/organisation_loop.rs::architecture_and_benefits_acceptance_one_human`.
- **Executed command and receipt.** CI run `50740124212` (`ci`, event
  `merge_group`, conclusion `success`, head SHA `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, job
  `checks-shard (3)`; `cargo nextest run --profile ci --no-tests=fail --color never --locked (ci-public.yml checks-shard 3 of 4; nextest 0.9.150)`) — per-test lines:
  - `PASS [   2.728s] (1137/1453) conveyor-server::organisation_loop architecture_and_benefits_acceptance_one_human`
  - `PASS [   6.933s] (1140/1453) conveyor-server::organisation_loop architecture_and_benefits_acceptance`
  The run executed at `ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`, the unit's base `origin/main`; this unit changes no
  Rust source, manifest or build input, so the tested Rust tree is the delivery tree. The
  structured receipt is `docs/evidence/t20/tranche-review/t12-rerun-receipt.json` and
  `docs/evidence/t20/tranche-review/ci-run-50740124212.json`.

| Benefit | Accountable seat | Resolution |
|---|---|---|
| `B-LOOP` — the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` — the programme's `A` |
| `B-LOOP-SOLE` — the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 — the seat itself holds `approve` |

The live half was **not exercised in this re-run** (owner ruling 2026-11-24): this re-run is the
harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live
half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction
(2026-12-11)** in `docs/plans/T12/evidence.md`.

The benefit remains **unmeasured** (`B7` stays unmeasured): T20 supplies the accountable-seat
resolution instrument only; no baseline, target, measurement, measurement date, benefit owner or
realization claim is asserted here.

## T20's tranche-10 membership and the existing tranche-10 record

- **T20 membership.** `seed/programme.json` carries T20 at `meta.tranche: 10`;
  `seed/programme-definition.json`'s tranche-10 exit text names S12, T5 and T20. The live T20
  project row is `01a249bc-6380-7de8-bf09-8367397aa880` (active, ADM phase G).
- **Existing tranche-10 review (unchanged).** Tranche 10
  (`01a1e9e1-28de-7da4-a03d-3147cb34a775`) is `closed` (version 5); its exit criteria name S12
  and T5 only (unchanged; updating the live row is left to the owner's change-control path). Its
  2026-11-30 review `01a22b81-b988-7e56-9e59-663baf15b359` (decision `continue`, reviewed
  `2026-11-30T08:10:51.635984Z`, version 1) is unchanged, as is the published tranche-10 review
  document `01a275b0-2610-775b-a8b8-403254fd28e1`.
- **No forged decision.** No new tranche decision, re-review, owner or Board approval is written
  on a person's behalf. The only approval recorded here is the `documents.publish` gate
  `01a29783-daca-7f58-8443-c2f6a30c669a` for `document/01a29783-8ccc-722c-acdf-0780c3a02efe`, decided by `conveyor-approver` through the human-actor route
  (owner direction 2026-11-30). A re-review remains the sponsoring group's act through
  `tranches.review` with its distinct approver; `review_tranche_tx` refuses a second review of a
  closed tranche (`TrancheNotReviewable`).

## Receipts and read-back

- Repository copy: this file. Live read-back: `live/document-get.json`.
- Structured receipt: `t12-rerun-receipt.json`; CI evidence: `ci-run-50740124212.json`.
- Live acts: `live/01-document-compose.txt`, `live/02-document-publish-before-approval.txt`,
  `live/03-approval-request.txt`, `live/04-approval-decision.json`,
  `live/05-document-publish.txt`, and the before/after read-backs
  (`live/tranches-list.json`, `live/tranches-review-list.json`,
  `live/document-tranche10-before.json`, `live/document-tranche10-after.json`).
