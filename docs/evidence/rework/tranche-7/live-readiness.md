# Tranche 7 — the live readiness replay (2026-11-29)

Issue #1020. The tranche-7 packs were delivered to the replay record on 2026-11-28 (#951), but that
staging record was destroyed at `2026-11-28T17:04:57Z`; the live production record had **no**
tranche-7 cadence, **no** S06c/S15/S16 project baseline and **49 open audit packages (8 P0)** on
its members. This receipt records the live replay of the ten readiness acts.

## Target

| Item | Value |
|---|---|
| transport | the deployed pod's admin CLI (`kubectl -n conveyor exec -i deploy/conveyor -- conveyor admin action invoke`) |
| deployed revision | `CONVEYOR_GIT_SHA 58d744f0ab018123f3254533989e70fd8354eb23` |
| actor | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (the machine principal the deployed CLI resolves) |
| delegation | `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` |

## The ten acts

| # | Action | Natural key | Live id |
|---|---|---|---|
| 1 | `cadences.create` | `cadence:tranche-7/pi` | `01a22792-575f-7704-b9c5-90fd14f935b3` |
| 2 | `cadences.create` | `cadence:tranche-7/refinement` | `01a22792-643b-7937-b52c-a0b55bffbbc7` |
| 3 | `cadences.create` | `cadence:tranche-7/demo` | `01a22792-6752-7757-800e-3f4a35c95177` |
| 4 | `cadences.create` | `cadence:tranche-7/retro` | `01a22792-6ae8-783c-9118-dfe31a5d21a6` |
| 5 | `documents.compose` | PI plan | `01a22792-7bb2-7009-acc5-577220e62ea9` |
| 6 | `documents.compose` | PI objectives | `01a22792-7f4e-72b7-a2f7-508c2b766ad0` |
| 7 | `cadences.update` | `cadence:tranche-7/pi/meta` | `01a22792-575f-7704-b9c5-90fd14f935b3` (v4) |
| 8 | `cadences.update` | `cadence:tranche-7/refinement/meta` | `01a22792-643b-7937-b52c-a0b55bffbbc7` (v3) |
| 9 | `cadences.approve_plan` | `pi-plan:tranche-7` | `01a22793-224b-75a1-a622-2e6f34121b10` |
| 10 | `programme_lessons.propose` | `lesson:tranche-7:k1` | `01a22793-3b28-7286-99bf-69bcab1919f5` |

The inputs are `docs/evidence/record/inputs/tr7/`; the action-level journal is
`docs/evidence/rework/tranche-7/live-readiness-journal.jsonl`; the machine record with the
staging-to-live id map is `live-readiness-replay.json`.

## Read-back (measured after the acts)

- `cadences.list` on the live record returns four rows at `period='tranche-7'`: `pi`, `refinement`,
  `demo`, `retro`. The pi row carries `meta.documents` (both PI ids) and `meta.pi_plan`; the
  refinement row carries `meta.refinement.wsjf_inputs` for S06c, S15 and S16.
- `documents.get` reads both PI documents back: published, `project_id` P0, `unit='tranche-7'`,
  version 1.
- The plan gate `cadences.approve_plan` on the pi cadence is **approved**: decision `approve`,
  `decided_by_kind='rule'`, delegation `01a1ff1f…`, at `2026-11-29T13:51:23Z`.
- `programme_lessons.propose` returns the lesson `01a22793-3b28…`, state `proposed`, `finding_key
  k1`, on the retro cadence.

## The stop gate

Tranche 7 is still `planned` on the live record. `scripts/rework-batch.py::ensure_authorised`
refuses a planned tranche, so the S06c/S15/S16 factory, the fresh receipts and the tranche-7 exit
cannot run until **#959** records the tranche-6 review and authorises tranche 7. No receipt or exit
in this unit is written against a rehearsed or fixture authorisation; the next act is the live
factory on a fresh pre-write snapshot, followed by `verify-project.py` for the three members and
`check-tranche-exit.py --tranche 7`.
