# Tranche-13 execution rehearsal — measured 2026-11-28

**What this is.** The T12 pack run through the real factory against a **throwaway copy** of the
record, to prove the pack executes and to find what remains after #755 authorises tranche 13.

**What this is not.** Not an authorisation. No tranche review was recorded, no approver decided
anything, and the receipt below is a rehearsal artefact under `/tmp/rehearsal/receipts/T12.json` —
never `docs/evidence/rework/T12.json`. The shared replay at `127.0.0.1:55458` was read only (a
`pg_dump`); every write went to the scratch container.

## Setup

| Item | Value |
|---|---|
| Scratch record | container `conv13-rehearsal`, `postgres://postgres:rehearsal@127.0.0.1:55475/conveyor`, port 55475 (same inside and out) |
| Restore | `pg_dump -Fc` from 55458 (15,769,764 bytes) → `pg_restore`; two warnings, both `role "conveyor_runtime" does not exist` (GRANTs only, no data loss) |
| Repo copy | the lane tree mirrored to `/tmp/rehearsal/repo` (no `.git`, no `target`), so every receipt and factory log lands outside the lane |
| Snapshot | `/tmp/snap-13` copied to `/tmp/rehearsal/snapshot`; `data/msp.json` tranche 13 set `planned → authorised` **as the batch's gate fixture only** |
| Transport | `PROGRAMME_RECORD_BIN` **and** `PROGRAMME_RECORD_LOCAL_BIN` = `/tmp/conv11-bin/conveyor`; `DATABASE_MIGRATE_URL` / `SNAPSHOT_DATABASE_URL` = the scratch DSN; `TENANT=nonagentic`, `APP_KEY=conveyor` |

**The transport trap, measured.** The first run failed on its first read —
`CONVEYOR_SSH_KEY is required for the real transport`. `rework-project.py` passes `--local-bin`
only for actions the deployed image does not serve; every other act goes through the deployed
engine. A replay-targeted rehearsal must therefore set `PROGRAMME_RECORD_LOCAL_BIN` (the
`programme-record.py` default), or the run writes to the **production cluster**. Nothing was
written by the failed attempt (T12 still had its four documents).

## The run

```
python3 scripts/rework-batch.py --tranche 13 \
  --snapshot /tmp/rehearsal/snapshot/data \
  --content-dir docs/evidence/rework \
  --journal /tmp/rehearsal/tranche-13-run.jsonl --publish
```

175 acts succeeded, then:

```
rework: projects.close refused at act 176: error: projects.close refused (409):
the project's tranche is not authorised; the programme's review authorises it
```

Journal: `PREFLIGHTED → RUNNING → BLOCKED`. The factory reopens the project before reworking it, so
the refused close leaves the scratch row **`active` v13** — the single cause of every red below.
`tranches.authorise` was then tried on the scratch copy and refused `422 review_id: is required`:
the engine will not authorise a tranche without a recorded review, which is #755's act and is not
manufactured here.

## What the pack produced before the gate

Measured on the scratch record after the run:

| Artefact set | Result |
|---|---|
| Documents | 19 for T12: the 4 BDD delivery documents, `architecture-artifact` (+7 instances), `architecture-analysis`, `architecture-design`, `inception-analysis`, `statement-of-architecture-work`, `project-brief`, `evidence`, `closure-review` — all `active` |
| Contracts | `statement_of_architecture_work` and `delivery_contract`, both **live**, board-approved |
| Architecture artefacts | 7 (the A–D set) |
| Baselines | 3, one approved by `01a1e8a7…` and taken by `01a1e607…` |
| Registers | assumption 3 · benefit 2 · change 1 · dependency 4 · issue 4 · risk 5 |
| WBS | 1 deliverable carrying the four WSJF integers |
| Phase-G review | recorded, level `consistent`, citing the published delegation `01a1ff1f…` |
| Closure review | composed and published from the pack's `closure_review` |

## The receipt

`verify-project.py --project T12` against a fresh snapshot of the scratch record: **16 checks, 11
pass, 5 fail, 0 warnings** — verdict red.

| Pass | Detail |
|---|---|
| `T12-baseline` · `T12-charter` · `T12-contract` · `T12-review` · `T12-waivers` | the MSP/TOGAF record set: an approved frozen baseline, the charter gate, a live board-approved contract, the delegation-citing review, no waiver |
| `T12-pi-cadence` · `T12-pi-plan` · `T12-pi-objectives` · `T12-wsjf` · `T12-demo-credits` · `T12-lessons` | the SAFe set: both tranche-13 cadences, both PI documents, the WSJF integers, the demo credit, the retro lesson |

| Fail | Cause |
|---|---|
| `T12-project` (`active`, expected `closed`) | the refused close left the row reopened |
| `T12-product` (18 open P0s) | all `project_in_unauthorised_tranche:*` for S06b…T17 — the programme-wide consequence of tranches 5–13 being `planned` on this record |
| `T12-artefact-standard` | `project_in_unauthorised_tranche:T12` |
| `T12-rework` | `project_in_unauthorised_tranche:T12` (P1) and `seed_live_drift:T12` (P1) — the seed says closed, the refused close left the row active |
| `gate` | the aggregate of the four above |

`T12-charter` failed in the first receipt run with a JSON decode error and passes in the second:
the manifest's command check shells `programme-record.py`, which without
`PROGRAMME_RECORD_LOCAL_BIN` reaches for the deployed transport. A harness artefact, not a pack
defect — and the second reason the local-bin variable is mandatory for a rehearsal.

## What this proves, and what it leaves

**Proved**: the pack's full MSP/TOGAF/SAFe/BDD content is accepted by the engine end to end —
175 acts, zero content refusals; every record-facing receipt check that does not depend on the
authorisation is green.

**Left**: the authorisation, and only the authorisation. On the shared record the same receipt will
also carry the programme-wide `project_in_unauthorised_tranche:*` packages until the tranche-12
review (#755) authorises tranche 13 and the upstream tranches advance — `T12-product` is
programme-scoped, so T12's receipt cannot be green while tranches 5–12 are planned.
