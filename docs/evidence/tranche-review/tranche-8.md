# Tranche 8 — the exit and the review that authorises tranche 9 (#1041)

Recorded live on 2026-11-30. Lane `issue/1041-tranche-8-review`; the review acts ran through the
deployed pod (`CONVEYOR_GIT_SHA d23efc0e8`).

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 8 | **closed** | `review_at 2026-11-30T06:12:12Z`; review `01a22b15-203b-76d3-b396-cfbe9e57aca2` (`continue`) |
| 9 | **authorised** | `authorisation_review_id 01a22b15-203b-76d3-b396-cfbe9e57aca2` |

The review gate: approval `01a22b14-ab10-7f86-a660-cb7f12565253` (`tranches.review`, approve,
requester `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` ≠ approver
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), decided as a **rule** under the standing delegation
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The review row reads back with
`decision=continue`, `reviewed_by=01a1e8a7-8b23-76a9-9114-aafb95f7a545`, evidence pinned to
`snapshot_sha d23efc0e854d0a0c643dc590155035be4fdc33df` and the three evidence arrays.

The published review document is `01a22b15-dfdc-7677-be34-f611da6c9775` (`tranche-review`, project
P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc`, unit `tranche-8`), published
`2026-11-30T06:13:24Z`, with the four headings (Evidence, Benefit status, Risk and issue register,
Decision). At the deployed head `documents.compose` publishes a `publishable` output itself; the
explicit `documents.publish` re-stamped `published_at` without a version bump (version 1
throughout). The Decision line cites the review id, not the tranche row (the #755 trap).

## The tranche-8 exit this review consumed

Snapshot `d23efc0e854d0a0c643dc590155035be4fdc33df` — the deployed head, generated
`2026-11-29T21:45:45Z`, migration 116, manifest sha256 `8e05e2730d65add8ba758eef24db4a00ce04e1fbe354f530a966d5834bc971a9`.
It was taken after #952's factory and publisher; the `generated_at` is unchanged from that run, so
the record had not moved since.

| Member | Receipt | Checks |
|---|---|---|
| S06d | green | 18 |
| S13 | green | 18 |
| S19 | green | 16 |

`python3 scripts/check-tranche-exit.py --tranche 8 --snapshot <post>/data` exits 0: *tranche 8 exit
criteria hold: every member is green and fresh*. The JSON is
`docs/evidence/tranche-review/tranche-8/tranche-exit.json`. The three receipts were refreshed at
this head (`docs/evidence/rework/{S06d,S13,S19}.json`); the receipts on main carried the #952 lane
head `f86f3126`, which the squash merge did not keep as an ancestor of `main`. The verifier's
register at the same snapshot returns **zero** open member packages at any severity (the
programme-wide counts P0 9 / P1 40 / P2 3 sit on later-tranche subjects).

## The readiness the exit rests on

The four tranche-8 cadences — pi `01a22399-f85e-7187-93d1-a5152a2a8ae7`, refinement
`01a2239a-0803-72eb-8f6a-6d18233495d6`, demo `01a2239a-1600-773d-a35f-554d4f8c8c81`, retro
`01a2239a-2408-7694-9918-32f04275fdc0` — both PI documents published P0/unit `tranche-8` (pi-plan
`01a2239a-31d1-762c-b3ff-fe637bc38544`, pi-objectives `01a2239a-419e-7261-9f63-5b3e70b1da40`), the
plan approval `01a2239a-69e9-70b9-a00e-68712c047657` under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`,
and the lesson `01a2239a-8339-706f-a7a1-76d4f93fd956` linked to the retro cadence with two card
anchors. Full measurement: `docs/evidence/rework/tranche-8/readiness-gate.md`.

## Notes

- The only writes are the review, its gate approval and its document; no other record row was
  touched. The inputs and every action's output are committed under
  `docs/evidence/tranche-review/tranche-8/`.
- The two review ids on the row are different acts: `01a22929-7e9d-79ec-b65f-dd69b6c681d5`
  authorised tranche 8 (recorded by the tranche-7 review); `01a22b15-203b-76d3-b396-cfbe9e57aca2`
  is tranche 8's own review, which closes it and authorises tranche 9.
- The tranche-8 members' ten open risks (S06d 3, S13 3, S19 4) carry no owner job on the record;
  they remain open into tranche 9 and are named in the review document's Risk section.
