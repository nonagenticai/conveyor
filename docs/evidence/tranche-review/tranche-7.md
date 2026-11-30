# Tranche 7 — the exit and the review that authorises tranche 8 (#755, slice 1)

Recorded live on 2026-11-29. Lane `issue/755-tranche-reviews`; the review acts ran through the
deployed pod (`CONVEYOR_GIT_SHA fc4a63b17`), the document through the same transport.

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 7 | **closed** | `review_at 2026-11-29T21:15:11Z`; authorised by the tranche-6 review `01a2289f-1f61-7221-b9ab-b7d239ce3a39` |
| 8 | **authorised** | `authorisation_review_id 01a22929-7e9d-79ec-b65f-dd69b6c681d5` |

The review gate: approval `01a22929-7724-721f-943d-9b51ae89edbf` (`tranches.review`, approve,
requester `01a1efd4…` ≠ approver `01a1e8a7…`), decided as a **rule** under the standing delegation
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The published review document is
`01a22929-cce0-7699-a27b-d386b2fce7a2` (`tranche-review`, project P0 `01a1dcb8…`, unit
`tranche-7`), published `2026-11-29T21:15:35Z`. (The first compose cited the action's `id` — the
tranche row — in its Decision line; it was unpublished and replaced by this corrected one.)

## The tranche-7 exit this review consumed

Snapshot `a131ccc25f7b068d064a9eb39bdc2cd213a1e739` (the #1020 lane's head), taken after the
factory and the publisher:

| Member | Receipt | Checks |
|---|---|---|
| S06c | green | 18 |
| S15 | green | 16 |
| S16 | green | 18 |

`python3 scripts/check-tranche-exit.py --tranche 7 --snapshot <post>/data` exits 0: *every member is
green and fresh*. The verifier's register at the same snapshot returns **zero** open member
packages at any severity.

## The readiness the exit rests on

Live since the #1020 P1 replay: four cadences at `tranche-7` (`01a22792-575f…`, `-643b…`, `-6752…`,
`-6ae8…`), both PI documents published P0/unit `tranche-7` (`01a22792-7bb2…`, `01a22792-7f4e…`), the
plan approval `01a22793-224b…` under delegation `01a1ff1f…`, and the lesson `01a22793-3b28…`.

## Notes

- The factory's first pass close-refused S06c and S16 on `project-registers` and `project-wbs`; the
  publisher composed both and the `--repair` pass closed them — the documented resumable flow.
- The 1 MiB output cap this composition needs landed with #959 (merged as #1040); the #1020 branch
  merged main before its PR.
