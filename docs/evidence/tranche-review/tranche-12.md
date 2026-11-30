# Tranche 12 — the exit and the review that authorises tranche 13 (#1046)

Recorded live on 2026-11-30. Lane `issue/1046-tranche-12-review` (adopted; see Notes); the review
acts ran through the deployed pod (`CONVEYOR_GIT_SHA 183fcee1a`).

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 12 | **closed** | `review_at 2026-11-30T12:49:24.212083Z`; review `01a22c80-bdbd-7975-b309-e251f199f31d` (`continue`) |
| 13 | **authorised** | `authorisation_review_id 01a22c80-bdbd-7975-b309-e251f199f31d` |

The review gate: approval `01a22c80-b4c7-7c61-80a1-c6ae9f3bb19a` (`tranches.review`, approve,
requester `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` ≠ approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`),
decided as a **rule** under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The
published review document is `01a22c80-c8e3-76e6-92c5-73d4df923ffa` (`tranche-review`, project P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`, unit `tranche-12`), published
`2026-11-30T12:49:29.781970Z`, with the four headings (Evidence, Benefit status, Risk and issue
register, Decision). The Decision line cites the review id, not the tranche row.

## The tranche-12 exit this review consumed

Snapshot `7f0fed9447c2cdfd42604378c132ebd698ab3bbd` — the tr12 factory's post-write head, re-read
read-only for this review (migration 116, manifest sha256
`cf54737b3b350290ca1a5adb8bcb278c835be7ffbe4f16a39d24c66af980cd86`):

| Member | Receipt | Checks |
|---|---|---|
| T15 | green | 16 |

`python3 scripts/check-tranche-exit.py --tranche 12 --snapshot <post>/data` exits 0: *every member
is green and fresh*. The conformance audit at the same snapshot, run from the factory's checkout,
reports **zero** open packages of any severity for T15; the programme-wide counts (P0 2 / P1 6 /
P2 2) sit on other subjects.

## The readiness the exit rests on

Live since #961's step 0: four cadences at `tranche-12` (`01a22c69-f8db…` pi, `01a22c69-ff43…`
refinement, `01a22c6a-0576…` demo, `01a22c6a-0bef…` retro), both PI documents
(`01a22c6a-24be…` pi-plan, `01a22c6a-172a…` pi-objectives), the plan approval
`01a22c6a-9b9c-7da2-9ab2-ae44a1e6b24d`, and the retro lesson `01a22c6a-62ea-7179-a69f-ecb587e48433`.

## Notes

- The lane was adopted at owner instruction from `tranche-13-readiness-driver` (ref 86ec4d): that
  session was not running (absent from the peer list, no process in the worktree) and its runner
  was pushed at `78cf4d7ec`. The adoption kept the same branch and the runner; nothing was
  force-pushed.
- The factory ran live under #961 before its PR (#1107) merged; the live act, not the PR merge, is
  what this review consumes — the same order as tranches 4–11.
- The zero-open measure was taken from the conformance audit at the exit snapshot, run from the
  factory checkout (the v1 ledger at that head), not from main.
