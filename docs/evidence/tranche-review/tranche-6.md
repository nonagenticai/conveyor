# Tranche 6 — the exit and the review that authorises tranche 7 (#959)

Recorded live on 2026-11-29. Lane `issue/959-tranche-6`; the live governance acts ran through the
deployed pod (`CONVEYOR_GIT_SHA fc4a63b17`), the standard's document writes through the lane binary
(the 1 MiB output cap this unit carries). The read snapshots were taken through the lane binary
against the primary over the lane's SSH tunnel.

## The record, after the run

| Tranche | State | Evidence |
|---|---|---|
| 6 | **closed** | `review_at 2026-11-29T18:44:02Z`; authorised by the tranche-5 review `01a2285b-00fa-78f9-890a-168e7d74ff24` |
| 7 | **authorised** | `authorisation_review_id 01a2289f-1f61-7221-b9ab-b7d239ce3a39` |

The review gate: approval `01a2289f-1739-7856-8d14-2a7cfd6ad86d` (`tranches.review`, approve,
requester `01a1efd4…` ≠ approver `01a1e8a7…`), decided as a **rule** under the standing delegation
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The published review document is
`01a2289f-8cf7-7180-a801-a347f22d9a7f` (`tranche-review`, project P0 `01a1dcb8…`, unit
`tranche-6`), published `2026-11-29T18:44:35Z`. (The first compose cited the action's `id` — the
tranche row — in its Decision line; it was unpublished and replaced by this corrected one.)

## The live readiness replay

The live record carried **no** tranche-6 readiness rows (the #838 delivery ran on the replay record
destroyed on 2026-11-28). The ten acts were replayed from the in-repo inputs before the factory:

| Act | Live id |
|---|---|
| `cadences.create` pi / refinement / demo / retro | `01a22860-5b20…`, `01a22860-5f1d…`, `01a22860-62f6…`, `01a22860-66a2…` |
| `documents.compose` PI plan / PI objectives (published, P0, unit `tranche-6`) | `01a22860-6a38…`, `01a22860-6e49…` |
| pi meta and refinement meta (S06b WSJF 10/13/8/8) | the two cadence rows |
| `cadences.approve_plan` under delegation `01a1fb9f…` | `01a22860-7c17…` |
| `lessons.propose` `k1` on the retro cadence | `01a22860-db6c…` |
| `documents.compose` S06a retirement decision | `01a22860-deec…` |

Journal and replay record: `docs/evidence/rework/tranche-6/live-readiness-{journal.jsonl,replay.json}`.
`S06a`'s manifest check no longer hardcodes the dead replay id; it resolves the published decision by
project and category.

## The five members at the exit snapshot

Snapshot `a0ef83fb12dad4df8eaa2059882a4e5ac0bad421`, taken after the last write:

| Member | Receipt | Checks |
|---|---|---|
| S06a | green | 5 |
| S06b | green | 18 |
| S10 | green | 18 |
| S11 | green | 18 |
| T19F | green | 17 |

`python3 scripts/check-tranche-exit.py --tranche 6 --snapshot /tmp/conv-deliver/tr6-post2/data`
exits 0: *every member is green and fresh*.

## The zero-open measure

The verifier's register at the same snapshot (the issue's `v1-tr6-remeasure` measure) returns **zero
open member packages at any severity**. During the run the only remaining row was
`std-delivery-acceptance-criteria-t19f:T19F` (P2, advisory to the receipt instrument); T19F's
acceptance-criteria document was authored and published before this exit. The review itself was
recorded on the preceding exit `1c3ac2cf1ad2…`, whose register carried that single P2; the final
exit and measure above supersede it.

## The standard changes this unit carries

- `MAX_OUTPUT_BYTES` raised to 1 MiB and migration `0115_document_body_size_1m.sql`: the standard's
  SoAW composition measured **603,681 bytes**; the close gate reads the published document per
  mandatory category, so the 256 KiB cap blocked every closing member.
- `scripts/programme-record.py` passes `-c conveyor` explicitly: the deployment's second
  (`migrate` init) container made kubectl print *"Defaulted container …"* as the first `rework:`
  line, hiding the real 409 from `rework-batch`'s resumable path.
- The tranche-6 packs now carry the v4 standard's authored delivery set — seven categories for each
  closing member (acceptance criteria, DoR, DoD, user stories, inception/architecture analysis and
  design) and four for T19F — authored from each pack's own SoAW, contract, registers, artefacts and
  acceptance manifest.
