# Tranche-13 execution readiness — the step-0 replay on a production-shaped copy (2026-11-29)

The ten readiness acts exist on the replay copy only. Production — the record execution reads —
carries **zero** `programme_cadence` rows at `period='tranche-13'`, zero `unit='tranche-13'`
documents and no tranche-13 lesson (measured 2026-11-29 against the primary, migration 116).
`scripts/rework-readiness.py` re-applies the acts with the target record's ids at execution
**step 0**; this receipt proves it end to end on a production-shaped copy. The real record was only
read, and this unit writes nothing to it.

## Target

| Item | Value |
|---|---|
| copy | `pg_dump -Fc` of the primary (21.7 MB, 21:15Z), restored into a fresh `postgres:18` `t13-exec-pg` (`127.0.0.1:58413`); the identical dump restored into `t13-pristine` (`:58414`) for the integrity diff |
| copy state before the acts | tr0–7 `closed`, tr8 `authorised`, tr9–13 `planned`; **0** tranche-13 cadences, **0** tranche-13 documents; schema 116 |
| lane | `issue/968-tranche-13` @ `f153be1df` (origin/main `5183c30ed` merged) |
| binary | built from the lane head with `cargo-guard.py build --locked --bin conveyor`, copied immediately to `/tmp/t13-exec-bin/conveyor` (interactive use only; never a gate) |
| inputs | `docs/evidence/record/inputs/tr13-exec/` — ten slots with provenance in its README |
| transport | the lane binary's admin CLI against the copy; all three `DATABASE_*` URLs and `SNAPSHOT_DATABASE_URL` at the copy, `APP_KEY`; `PROGRAMME_RECORD_BIN` and `PROGRAMME_RECORD_LOCAL_BIN` both on the lane build |

## Fixture (copy only)

`programme_tranche_review` `01a2292b-4e09-7cc4-8062-818fb03e4fb4` — tranche 12, decision
`continue`, `evidence.fixture=true` — linked as tranche 13's `authorisation_review_id`; tranche 12
set `closed`. A bare state flip is refused `closure_tranche_not_authorised` (measured on #954's
tranche-9 rehearsal).

## The gap, proved before step 0

```
python3 scripts/rework-batch.py --tranche 13 --snapshot /tmp/t13-exec/snap-pre/data \
  --content-dir docs/evidence/rework --journal /tmp/t13-exec/tranche-13.jsonl --dry-run
exit=1
neither the tranche 13 refinement nor the WBS has a WSJF for project T12
```

The WSJF refusal is the first one; `demo_cadence()` would follow. Both are the missing readiness
step, and neither can be reached without it — the 2026-11-28 rehearsal ran on a copy that already
carried the acts, so it never proved this.

## Step 0 — exit 0, four cadences read back

```
python3 scripts/rework-readiness.py --tranche 13 \
  --inputs docs/evidence/record/inputs/tr13-exec \
  --snapshot /tmp/t13-exec/snap-pre/data \
  --out /tmp/t13-exec/cadences-exec.json --bin /tmp/t13-exec-bin/conveyor
exit=0
```

Rows minted on the copy:

| row | kind | id |
|---|---|---|
| tranche-13 PI | `cadence` | `01a2292c-4d8e-7f44-90e4-375a8ea7b642` (meta v2; `awaiting_approval`) |
| tranche-13 refinement | `cadence` | `01a2292c-4de2-730f-9416-74988e480dc3` (v2) |
| tranche-13 demo | `cadence` | `01a2292c-4e44-772f-871d-cacef4b004a3` |
| tranche-13 retro | `cadence` | `01a2292c-4e8d-78e7-8944-62686ea31db1` |
| PI plan | `document` | `01a2292c-4fe9-7563-82b6-622d12ad7322` (published, `unit: tranche-13`) |
| PI objectives | `document` | `01a2292c-4f3c-73ac-bb93-7381f4c5120f` (published, `unit: tranche-13`) |
| plan approval | `approval` | `01a2292c-50c9-702a-b876-2a82b311e6f0` (`cadences.approve_plan`, approved) |
| retro lesson | `lesson` | `01a2292c-517d-7576-a379-75cf95ea0411`, citing cards `01a20eb5-1ceb-…` and `01a20ec3-275b-…` |

The lesson's `rework_key` evidence (`mandatory_artefacts:tranche-13`, `contract_missing:tranche-13`)
resolved to live card ids from the snapshot; the historical `{kind: path}` evidence is refused by
`lessons.propose` and was not used. The issue's readiness assertion on the post-step-0 snapshot
prints `tranche-13 readiness: ok`.

## Dry run, factory, receipt, exit

| step | command | result |
|---|---|---|
| dry run | batch on the post-step-0 snapshot | **exit 0**, `T12 DRY`, `{"blocked":0,"green":0,"red":0}` |
| factory | `--publish` on the same snapshot | pack applies; T12 closes with a distinct approver (requester `01a1e607…`, approver `01a1e8a7…`); 17 checks; `T12 RECEIPT_RED` |
| receipt | `verify-project.py --project T12` | **14 PASS / 3 FAIL**: `T12-product` (**6** open P0 `project_in_unauthorised_tranche`: S12, S20, S21, T5, T6, T8), the derived `gate`, `closed-on-red` |
| exit | `check-tranche-exit.py --tranche 13` | **exit 1**, `ready:false`, `T12 red` — the honest negative control |

The six packages are the fixture's artifact, not a standing #968 debt: the fixture authorises
tranche 13 without exiting tranches 9–12, so the closed projects in those still-planned tranches
count against T12 (the rule's `owner_project` has been T12 since #504). The real chain exits 9–12
before the tranche-12 review authorises tranche 13, so the packages clear along the way.
`T12-rework` — the unresolved P0/P1 *finding* package check — passes.

## Integrity

177 tables compared count-for-row between the rehearsal copy and the pristine restore: **23
changed, all in the rework domain** (`action_invocation`, `approval`, `approval_decision`,
`architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`,
`architecture_compliance_review`, `architecture_contract`, `audit_event`, `comment`, `document`,
`event`, `gate_refusal`, `governed_asset`, `lesson`, `programme_cadence`, `programme_demo_credit`,
`programme_tranche_review`, `project_baseline`, `project_register_item`, `revision`, `trace_link`,
`wbs_node`). **No table was created or lost.** The fixture's two `programme_tranche` state updates
do not change row counts (updates, not inserts).

Raw outputs beside this file: `execution-readiness-receipt.json` (the red 14/17 receipt),
`execution-readiness-exit.json` (exit `ready:false`, T12 red) and
`execution-readiness-integrity.txt` (the 177-table row-count diff).

## What this proves — and what it does not

It proves the mechanism from a production-shaped record that did **not** carry the readiness rows:
step 0 creates the ten rows with the target record's ids, the snapshot carries them, the batch
preflights, the factory applies the pack and closes T12, and the receipt and exit behave exactly as
the structural control predicts.

It does **not** prove a live authorisation: the fixture is labelled and exists only on the
disposable copy, tranches 9–12 are unexited, and the real step 0 remains execution's act after
#755's tranche-12 review. Production was read once (`pg_dump`) and never written.
