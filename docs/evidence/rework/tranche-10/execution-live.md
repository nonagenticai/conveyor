# Tranche 10 — the live execution (#964)

Recorded live on 2026-11-30. Lane `issue/964-tranche-10`; all record acts through the product
actions against the production primary (tunnel `127.0.0.1:55440`, tenant `nonagentic`,
`pg_is_in_recovery() = f`), binary `/tmp/conv-deliver/conveyor`.

## The authorisation this execution consumes

The tranche-9 review recorded `continue` at `2026-11-30T08:09:58.513344+01`
(`07:09:58Z`), closing tranche 9 and authorising tranche 10 by review
`01a22b4a-01d3-7976-b598-371487f880e3`. The live pre-state was: tr10 `planned`, `review_at`
NULL, zero `tranche-10` cadence rows, zero `unit='tranche-10'` documents.

## P1 — the readiness promotion

`python3 scripts/promote-record.py --apply --journal docs/evidence/record/journal.jsonl
--local-bin /tmp/conv-deliver/conveyor --tenant nonagentic --programme-id
01a1d039-0d24-7d16-ae52-4841e96ccfac --output /tmp/tr10/promotion.json` → exit 0; all ten
tranche-10 acts created. One historical act refused: `tranche-authorise:4` (409, "the next
tranche cannot be authorised") — a non-replayable historical authorisation, recorded here,
not hidden; it is not a tranche-10 act.

The rows the promotion created, read back live — the cadences, PI documents and lesson on a
fresh snapshot; the plan approval from the live `approval` row, which the snapshot does not
export:

| Row | Live id |
|---|---|
| cadence pi | `01a22b54-b5d7-7944-804f-799bbdf0a411` |
| cadence refinement | `01a22b54-c248-7ca0-8368-95ff2ab83a00` |
| cadence demo | `01a22b54-cec0-7c47-811d-cb3bef2c4455` |
| cadence retro | `01a22b54-db0f-78f5-b98f-14a0b441dbdd` |
| PI plan (published, P0) | `01a22b54-e6b5-7374-a479-b29756365542` |
| PI objectives (published, P0) | `01a22b54-f493-7705-ba0d-4af32879d46b` |
| plan approval (approved) | `01a22b55-1dc9-7edd-9385-4aec24c714fa` |
| retro lesson | `01a22b55-4114-7f05-992e-9863836b9232` |

The plan approval is a live `approval` row — gate `cadences.approve_plan`, status `approved`,
decision `approve` by `01a1cf1e` — and its creation is recorded in `/tmp/tr10/promotion.json`;
the snapshot export does not carry approvals, so it is cited from the live row, not the snapshot.

The PI cadence meta names the live document ids, and the refinement WSJF inputs are exact:
S12 `{8,7,6,8}`, T5 `{9,6,9,13}`. The lesson is linked to the retro cadence.

## P2 — the factory

Pre-write snapshot `3b18ffbd6` (the lane head); both content checks exit 0; the dry run exits
0 with `S12 DRY` / `T5 DRY`, blocked 0. The live factory then ran
(`rework-batch.py --tranche 10 … --publish`, exit 0):

| Member | Factory state | Checks |
|---|---|---|
| S12 | `RECEIPT_GREEN` | 18 |
| T5 | `RECEIPT_RED` | 3 failures: `T5-rework` (three code packages), `gate`, `closed-on-red` |

T5's closure gate was decided at step 11 by a distinct approver
(`01a22b6c-3e33-7a8a-893e-6627c5dc214e`), and T5 closed.

### The T5 resolution the factory measured

The derived register drops a finding only when its ledger entry carries `resolved_by`. The
three T5 code units merged (#962 PR #978 `8588c1edf`, #975 PR #988 `6cd53edc7`, #976 PR #1001
`85d66116c`) but their resolutions were never recorded, so `v1-p93-1:T5`, `v1-w1b-3:T5` and
`v1-p119-1:T5` stayed open and reddened the receipt. This execution records each with its
measured evidence in `docs/evidence/v1-conformance-findings.json`:

| Finding | Commit | Executable test | PR checks |
|---|---|---|---|
| `v1-p93-1` | `8588c1edf` | `crates/actions/tests/eval_instrument_digest.rs::a_completed_run_pins_the_instrument_it_measured` | #978: 19 success / 2 skipped |
| `v1-w1b-3` | `6cd53edc7` | `crates/actions/tests/kata_tenant.rs::a_systemic_kata_opens_in_the_kata_tenant` (+ the target-tenant test) | #988: 20 success / 2 skipped |
| `v1-p119-1` | `85d66116c` | `crates/actions/tests/kata_contract_instrument.rs::a_schema_drift_opens_a_kata_with_a_contract_instrument` (+ the typed-signature and threshold tests) | #1001: 23 success / 3 skipped |

No check is weakened: each resolution names the merged commit, the executable test and the
PR's check result; every merge is an ancestor of the execution head.

## P3 — the receipts and the exit

The factory evidence and the three resolutions are commit `3323818ee`. The post-write snapshot
at that commit is `/tmp/tr10/post-A`; the receipts were re-rendered at it:

- `docs/evidence/rework/S12.json` — green, 18 checks, snapshot `3323818ee`.
- `docs/evidence/rework/T5.json` — green, 18 checks, snapshot `3323818ee`.

`check-tranche-exit.py --tranche 10 --snapshot /tmp/tr10/post-A/data --json-out
docs/evidence/rework/tranche-10/tranche-exit.json` → exit 0, `ready: true`: both members
closed, green and fresh at one sha.

## What the execution did not do

No closure was manufactured and no gate skipped: T5's closure gate is the factory's own step
11, decided by the distinct approver. No record state was hand-edited; the promotion and the
factory are the only writers. The one historical promotion refusal is recorded above.
