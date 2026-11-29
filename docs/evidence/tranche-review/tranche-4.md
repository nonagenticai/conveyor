# Tranche 4 — the exit and the review that authorises tranche 5 (#854)

Recorded live on 2026-11-28. The lane is `issue/854-tranche-4`; the deployed binary at the time of
the execution was `CONVEYOR_GIT_SHA a4d049ee7` (image `sha256:dbe4d391…`); the read snapshots were
taken through a copy of the v4-capable binary `9ef678e0f` on strato against the primary.

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 4 | **closed** | review_at `2026-11-28T21:46:39Z`; authorised by the tranche-3 review `01a22231-474d-7ce9-bc57-8bb7c99c2dbb` |
| 5 | **authorised** | `authorisation_review_id 01a2241f-e3dd-7079-b4c6-40cbed252f8b` |

The review gate: approval `01a2241f-dd95-7e5b-b896-53c7003915a2` (`tranches.review`, approve,
requester `01a1efd4…` ≠ approver `01a1e8a7…`), decided as a **rule** decision under the standing
delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The published review document is
`01a2241f-e9b1-772c-bc39-170d913f5497` (`tranche-review`, project P0, unit `tranche-4`).

## The ten members

| Member | Live state | Receipt |
|---|---|---|
| S05 | active (v8) | green — 16 checks |
| S07 | closed (v10) | green — 18 checks |
| S09 | closed (v13) | green — 18 checks |
| T4 | closed (v14) | green — 19 checks |
| T9 | closed (v16) | green — 18 checks |
| T10 | closed (v15) | green — 18 checks |
| T14 | closed (v17) | green — 16 checks |
| T16 | closed (v12) | green — 18 checks |
| T18 | active (v3) | green — 16 checks |
| T19 | closed (v5) | green — 18 checks |

S05 and T18 stay active by their instruments' own status; the other eight close. Every receipt is
rendered at the lane head `74d892596` from `/tmp/t14-live/live-post/data`
(`git_sha 74d892596…`), and `check-tranche-exit.py --tranche 4` exits 0: *every member is green and
fresh*.

## The audit

The live audit fixpoint (`audit → generate-standards.py → audit`, all with `--out /tmp/…`) leaves
**zero own-scope packages for the ten members**; programme-wide 433 open. The two T16 CODE findings
(`v1-p56-1`, `v1-p56-2`) are resolved by the T16 slice's ledger entries. The committed
`standards-findings.json` is re-pinned by the tranche publish (`publish-data.sh` +
`publish-standards.sh`); until that publish, the zero is reproducible from the regenerated findings
at the live snapshot, not from the checked-in ledger.

## What the execution fixed (all committed on the lane)

- the tranche-4 refinement cadence carried **no** WSJF inputs; it is seeded with the ten members'
  four integers, and the PI plan's body is still empty (a separate standards gap);
- **T18 declared no `project_type`**, so its board refused the rework card's move; it is `it`;
- a **keep-active project kept a stale `closure_outputs`** declaration, keeping its mandatory
  closure-review package open — the factory now clears it;
- the compliance-review template now composes for a **zero-waiver** project (a typed fallback
  absence, never a waiver);
- `verify-project.py` reads a **`delivery_contract`** rather than the first live contract (T14's
  SoAW was passing as its contract);
- `rework-batch.py` falls back to the lane head when a snapshot has no `git_sha`, instead of
  inheriting `"unknown"` and making the whole roster read as stale.

## Reproduce

```
python3 scripts/check-tranche-exit.py --tranche 4 --snapshot <snap>/data --evidence-dir docs/evidence/rework
python3 scripts/verify-project.py --project <KEY> --snapshot <snap>/data     # each of the ten
python3 scripts/audit-programme-conformance.py --snapshot <snap>/data --outputs <snap>/docs/outputs.js \
  --findings docs/evidence/v1-conformance-findings.json --findings <regenerated>/standards-findings.json \
  --rework-out /tmp/rework.json --out /tmp/audit
```
