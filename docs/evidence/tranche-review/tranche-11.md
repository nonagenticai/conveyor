# Tranche 11 — the exit and the review that authorises tranche 12 (#1044)

Recorded live on 2026-11-30. Lane `issue/1044-tranche-11-review`; the review acts ran through the
deployed pod (`CONVEYOR_GIT_SHA b27b29d9e`).

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 11 | **closed** | `review_at 2026-11-30T12:21:03.758752Z`; review `01a22c66-d056-70af-80e9-68a039fa983b` (`continue`) |
| 12 | **authorised** | `authorisation_review_id 01a22c66-d056-70af-80e9-68a039fa983b` |

The review gate: approval `01a22c66-7e93-70c2-9fb0-6e0857c1f5d9` (`tranches.review`, approve,
requester `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` ≠ approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`),
decided as a **rule** under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The
published review document is `01a22c67-2f3d-76e7-93f1-7f7eb05a3a81` (`tranche-review`, project P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`, unit `tranche-11`), published
`2026-11-30T12:21:37.139503Z`, version 1, with the four headings (Evidence, Benefit status, Risk
and issue register, Decision). The Decision line cites the review id, not the tranche row.

## The tranche-11 exit this review consumed

Snapshot `4115873f465ccc028e97ad9a0646d44067b5fc93` — **the factory's post-write head**, re-read
read-only for this review (generated `2026-11-30T09:08:09.511449+00:00`, migration 116, manifest
sha256 `1cd79c57172c126c838a02e5927ecf6026a2fd889ffcfbf8b7ce9f61b1d60d11`):

| Member | Receipt | Checks |
|---|---|---|
| S14 | green (active; #29 open) | 16 |
| T6 | green (closed) | 16 |
| T8 | green (closed) | 16 |

`python3 scripts/check-tranche-exit.py --tranche 11 --snapshot <post>/data` exits 0: *every member
is green and fresh*. The conformance audit over the same snapshot returns **zero** open member
packages at any severity (14 programme-wide gaps: P0 3 / P1 10 / P2 1, on later-tranche subjects).
The four P1 findings the factory carried are discharged with measured receipts: `57d8ef8fe` and
`000941941` are on main, and `7bfe5b9e1` moves the merge gate's quorum to the tenant policy row
(`the_merge_gate_quorum_comes_from_the_tenant_policy_row`).

## The readiness the exit rests on

Live since #963's promotion (2026-11-30 08:34Z): four cadences at `tranche-11` (`pi`
`01a22b97-0a26…`, `refinement` `01a22b97-1085…`, `demo` `01a22b97-16da…`, `retro`
`01a22b97-1d37…`), both PI documents published P0/unit `tranche-11` (`pi-plan`
`01a22b97-35b5…` at 08:34:19Z, `pi-objectives` `01a22b97-2855…` at 08:34:16Z), the plan gate
under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` (`cadences-exec.json`), and the lesson
`01a22b97-74c7…` with two independent anchors.

## Notes

- The factory ran live under #963 before its PR (#1081) merged; the live act, not the PR merge, is
  what this review consumes — the same order as tranches 4–10.
- The review id was taken from the post-review `tranches.list` read-back
  (`tr12.authorisation_review_id`); the action returns the tranche row, not the review id (the
  tr6/tr7 trap).
- The act inputs and outputs are under `docs/evidence/tranche-review/tranche-11/`: 01 approval
  request, 02 decide, 03 review, 04 tranches after, 06 compose, 07 publish, 08 documents get, and
  `tranche-exit.json`.
