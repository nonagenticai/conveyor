# Tranche 9 — the exit and the review that authorises tranche 10 (#1042)

Recorded live on 2026-11-30. Lane `issue/1042-tranche-9-review`; the review acts ran through the
deployed pod (`CONVEYOR_GIT_SHA d23efc0e8`).

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 9 | **closed** | `review_at 2026-11-30T07:09:50Z`; review `01a22b4a-01d3-7976-b598-371487f880e3` (`continue`) |
| 10 | **authorised** | `authorisation_review_id 01a22b4a-01d3-7976-b598-371487f880e3` |

The review gate: approval `01a22b49-ea21-715e-ab30-a64f361ac4fa` (`tranches.review`, approve,
requester `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` ≠ approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`),
decided as a **rule** under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The
published review document is `01a22b4a-1177-72f8-aea4-e428cf4f1cc0` (`tranche-review`, project P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`, unit `tranche-9`), published `2026-11-30T07:10:08Z`, with
the four headings (Evidence, Benefit status, Risk and issue register, Decision). The Decision line
cites the review id, not the tranche row.

## The tranche-9 exit this review consumed

Snapshot `d23efc0e854d0a0c643dc590155035be4fdc33df` — the deployed head, re-read read-only for this
review (generated `2026-11-30T07:00:44Z`, migration 116, manifest sha256
`c60599b52b469813c818a649fb9c98f27a2d28089e108cec15552413703655e9`):

| Member | Receipt | Checks |
|---|---|---|
| S18 | green | 16 |
| S20 | green | 18 |
| S21 | green | 16 |

`python3 scripts/check-tranche-exit.py --tranche 9 --snapshot <post>/data` exits 0: *every member is
green and fresh*. The verifier's register at the same snapshot returns **zero** open member
packages at any severity.

## The readiness the exit rests on

Live since #954's step 0: four cadences at `tranche-9` (`01a22b1d-9e62…`, `01a22b1d-a697…`,
`01a22b1d-ae22…`, `01a22b1d-b656…`), both PI documents published P0/unit `tranche-9`
(`01a22b1d-d69d…`, `01a22b1d-c587…`), the plan approval `01a22b1f-5736…` under delegation
`01a1ff1f…`, and the lesson `01a22b1e-1fef…`.

## Notes

- The factory ran live under #954 before its PR (#1068) merged; the live act, not the PR merge, is
  what this review consumes — the same order as tranches 4–8.
- The record after the factory: S18 `active`, S20 `closed` (its closure review published), S21
  `active`.
- The review id was taken from the post-review `tranches.list` read-back
  (`tr10.authorisation_review_id`); the action returns the tranche row, not the review id (the
  tr6/tr7 trap).
