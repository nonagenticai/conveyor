# Tranche 9 — the live execution (#954)

Recorded on the production record on 2026-11-30, against the deployed pod binary
(`CONVEYOR_GIT_SHA d23efc0e8`) through the session shim `/tmp/t9-live/bin.sh`: `admin action
invoke` runs `kubectl exec deploy/conveyor`; `snapshot` runs a copy of the pod binary on the
primary host with the pod's own env (DB URLs rewritten to `127.0.0.1:5432`) and copies the pack
back as a tar stream.

## Authorisation

Tranche 9 was `authorised` at `2026-11-30T06:12:12Z` by the tranche-8 review
`01a22b15-203b-76d3-b396-cfbe9e57aca2` (recorded by #1041 — see
`docs/evidence/tranche-review/tranche-8.md`). The live act, not the review's PR merge, is what
authorised the factory.

## The record before any act

| fact | measured |
|---|---|
| tranche 8 / 9 | `closed` / `authorised` |
| `programme_cadence` at `tranche-9` | **0** rows |
| `document` at `unit='tranche-9'` | **0** rows |
| S18 / S20 / S21 | `active` / `closed` / `closed` |
| snapshot | `git_sha d23efc0e8…`, generated `2026-11-30T06:13:24Z`, 1,206 files, manifest `facc4ab2…` |

## Step 0 — the readiness acts

`python3 scripts/rework-readiness.py --tranche 9 --inputs docs/evidence/record/inputs/tr9-exec
--snapshot /tmp/t9-live/snap-pre --out /tmp/t9-live/cadences-exec.json --bin /tmp/t9-live/bin.sh`

Pass 1 created the four cadence rows and composed the two PI documents, then was refused **412**
on the first cadence meta update — *the cadence row changed since it was read*. This is the
documented live behaviour (the engine moves a new `pi` cadence to `awaiting_approval` and bumps its
version after the create's output was read), and the driver is resumable. Pass 2 adopted the rows
by natural key and completed, exit 0:

| artefact | live id | state |
|---|---|---|
| pi cadence | `01a22b1d-9e62-701a-a2a1-c5f4c6565bb0` | `awaiting_approval` (v3) |
| refinement cadence | `01a22b1d-a697-784b-b1c1-1db5ceb39c6c` | `materialised` |
| demo cadence | `01a22b1d-ae22-798d-902c-a3673fbe75a2` | `planned` |
| retro cadence | `01a22b1d-b656-78fd-8571-49ce8c965ecc` | `planned` |
| pi-plan document | `01a22b1d-d69d-70f2-abda-16a382f7ccfa` | published, P0, unit `tranche-9` |
| pi-objectives document | `01a22b1d-c587-73ec-908e-24ec18a78f09` | published, P0, unit `tranche-9` |
| plan approval | `01a22b1f-5736-7891-822a-47585397c81f` | `approved`, a **rule** under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` |
| lesson | `01a22b1e-1fef-7049-9eda-7b8561248e9d` | linked to the retro cadence, two card anchors |

One live difference from the rehearsal: the live worker had already moved the new `pi` cadence to
`awaiting_approval` before the driver's planned-state branch, so the driver adopted the state and
did not itself re-approve. The plan gate was recorded directly through `cadences.approve_plan` with
the **live** cadence id, decided as a rule by the distinct delegate — the same act, the same one
approval row. The rehearsal's `pi-plan_tranche-9.json` carries the rehearsal cadence id; the live
payload is `docs/evidence/rework/tranche-9/live/pi-plan-tranche-9-live.json`.

Post-step-0 snapshot: `git_sha d23efc0e8…`, generated `2026-11-30T06:21:45Z`, 1,208 files,
manifest `0fd769b6…`.

## Dry run

`python3 scripts/rework-batch.py --tranche 9 --snapshot /tmp/t9-live/snap-post/data
--content-dir docs/evidence/rework --journal /tmp/t9-live/batch-dry.jsonl --dry-run` → **exit 0**,
`S18 DRY` / `S20 DRY` / `S21 DRY`, `{"blocked": 0, "green": 0, "red": 0}`.

## The factory

`python3 scripts/rework-batch.py --tranche 9 --snapshot /tmp/t9-live/snap-post/data
--content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-9-live.jsonl
--publish` → **exit 0**, `{"blocked": 0, "green": 3, "red": 0}`.

| Member | Receipt | Checks | Finished (Z) |
|---|---|---|---|
| S18 | **RECEIPT_GREEN** | 16 | 06:35:09 |
| S20 | **RECEIPT_GREEN** | 18 | 06:49:38 |
| S21 | **RECEIPT_GREEN** | 16 | 07:01:01 |

S20's first pass was refused by its own close gate — *project S20 cannot close until its mandatory
artefacts exist (missing: project-registers, project-wbs)* — and the batch's publish-and-resume
path composed and published the nine authored class documents, after which `09 projects.close ok`
closed S20. This is the documented resumable flow, not a failure; `publish_exit: 1` on the batch
members is the publisher's own outcome and is the same value #952's live batch recorded.

The member receipts are `docs/evidence/rework/{S18,S20,S21}.json` at `snapshot.git_sha
d23efc0e8…`; the per-member transcripts, act lists and factory logs are under
`docs/evidence/rework/{S18,S20,S21}/` and `docs/evidence/rework/batch/tranche-9/`.

## The exit

`python3 scripts/check-tranche-exit.py --tranche 9 --snapshot /tmp/t9-live/snap-exit/data
--json-out docs/evidence/rework/tranche-9/tranche-exit.json` → **exit 0**, `ready: true`:

| Member | State | Checks |
|---|---|---|
| S18 | green | 16 |
| S20 | green | 18 |
| S21 | green | 16 |

The exit snapshot (`git_sha d23efc0e8…`, generated `2026-11-30T07:00:44Z`, 1,278 files, manifest
`99259cb6…`) is retained at `/tmp/t9-live/snap-exit` for the tranche-9 review (#1042).

## The record after the run

S18 `active` (its own instrument), S20 `closed` (with its never-before-published closure review),
S21 `active` (reopened from the production `closed` row so its pack could be applied, and kept
active by its own instrument).

## Integrity

177 tables were counted row-for-row before and after the run on the live primary: **none created,
none lost**; 28 tables changed, all in the rework/worker domain (`action_invocation`, `approval`,
`approval_decision`, `architecture_artifact*`, `architecture_compliance_review`,
`architecture_contract`, `audit_event`, `comment`, `delivery`, `document`, `event`, `gate_refusal`,
`governed_asset`, `idempotency_key`, `interaction_dispatch`, `job`, `lesson`, `message`,
`programme_cadence`, `programme_demo_credit`, `project_baseline`, `project_register_item`, `proof`,
`revision`, `trace_link`, `wbs_node`). The per-table counts are
`docs/evidence/rework/tranche-9/live/integrity.tsv`.

## What this proves — and what it does not

It proves the factory, the publisher, the receipts and the exit on the live production record at the
deployed head, and that the authorisation chain (tranche-8 review → tranche-9 authorised → factory)
runs end to end. It does not record the tranche-9 review: that is #1042, which consumes this exit.
