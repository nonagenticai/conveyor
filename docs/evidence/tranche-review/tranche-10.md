# Tranche 10 — the exit and the review that authorises tranche 11 (#1043)

Recorded live on 2026-11-30. Lane `issue/1043-tranche-10-review`; the review acts ran through the
deployed pod (`CONVEYOR_GIT_SHA d23efc0e8`).

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 10 | **closed** | `review_at 2026-11-30T08:10:48Z`; review `01a22b81-b988-7e56-9e59-663baf15b359` (`continue`) |
| 11 | **authorised** | `authorisation_review_id 01a22b81-b988-7e56-9e59-663baf15b359` |

The review gate: approval `01a22b81-b342-73c7-a722-20a00910ac83` (`tranches.review`, approve,
requester `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` ≠ approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`),
decided as a **rule** under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The
published review document is `01a22b81-bf67-71c3-a762-fc93a79fe226` (`tranche-review`, project P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`, unit `tranche-10`), published `2026-11-30T08:10:54Z`, with
the four headings (Evidence, Benefit status, Risk and issue register, Decision). The Decision line
cites the review id, not the tranche row.

## The tranche-10 exit this review consumed

Snapshot `3323818ee583ba5f4e5efcf28aeb9e64a75e6180` — the factory's post-write head, re-read
read-only for this review (migration 116, manifest sha256
`effe73bc52f4663a453cc57a0c764992535fe0a4f67147b2e9c4f27d679c0414`):

| Member | Receipt | Checks |
|---|---|---|
| S12 | green | 18 |
| T5 | green | 18 |

`python3 scripts/check-tranche-exit.py --tranche 10 --snapshot <post>/data` exits 0: *every member
is green and fresh*. The derived register over the same snapshot, built from the v1 ledger at
`3323818ee`, returns **zero** open member packages at any severity (36 packages total; the three
T5 findings `v1-p93-1`, `v1-w1b-3` and `v1-p119-1` carry their `resolved_by` entries at that head).

## The readiness the exit rests on

Live since #964's promotion: four cadences at `tranche-10` (`01a22b54-b5d7…`, `01a22b54-c248…`,
`01a22b54-cec0…`, `01a22b54-db0f…`), both PI documents published P0/unit `tranche-10`
(`01a22b54-e6b5…`, `01a22b54-f493…`), the plan approval `01a22b55-1dc9…`, and the retro lesson
`01a22b55-4114…`. The refinement's WSJF inputs are S12 `{8,7,6,8}` and T5 `{9,6,9,13}`.

## Notes

- The factory's first T5 pass was `RECEIPT_RED` on the three long-standing code packages; the
  resolutions are recorded in `docs/evidence/v1-conformance-findings.json` at `3323818ee` and the
  receipts were re-rendered green at that sha. The review consumed that final head.
- The zero-open measure must be derived from the ledger at the exit head: measuring the same
  snapshot from an older checkout still shows those three rows open. That is a measurement
  artefact, not a record difference.
- The factory ran live under #964 before its PR (#1074) merged; the live act, not the PR merge, is
  what this review consumes — the same order as tranches 4–9.
