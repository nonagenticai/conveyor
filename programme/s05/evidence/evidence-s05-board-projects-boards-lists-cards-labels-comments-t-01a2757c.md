---
document_id: "01a2757c-2caf-704b-8fdd-bda5ee63a4e6"
version: 1
title: "Evidence — S05 Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "S05"
category: "evidence"
published_at: "2026-12-14T17:02:29.154732+00:00"
---

# Evidence — S05 Board (retrospective, 2026-11-24)

## Claim

S05 is the board slice of the conveyor — nine tables, 39 actions, 15 events, SSE, the webhook emitter and the board-export/v1 CLI — and the record claims it built, but at the 2026-11-24 snapshot the project was closed out of sequence and no Phase-G review evidences the six gate properties; this rework reconstructs the lifecycle record and re-closes the project on the P0 checks of its acceptance instrument.

## Evidence

- **Project row:** 01a1d039-0d29-796d-967b-1e819a4dd40a, key S05, `status: closed`, version 7, created 2026-11-12T14:46:02Z, updated 2026-11-21T01:05:43Z; meta `adm_phase: G`, `plateau: delivery`, `track: v1`, `tranche: 4`, `viability: rework`, `measured_status: built`, `plan_status: planned`, `issues: []`, `expected_outputs: [project-brief, evidence]`, `closure_outputs: []`.
- **Out-of-sequence close:** the accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c (created 2026-11-21T01:16:24Z, status accepted) records the close in an unauthorised tranche before the tranche review as a retrospective exception under the standing delegation.
- **Tranche:** tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce) created 2026-11-17T14:19:56Z and authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue).
- **Cadence:** the tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e (2026-11-22T09:41:50Z, kind refinement) records the WSJF inputs 10/8/10/5; the tranche-4 PI cadence (2026-11-22T09:41:31Z) lists S05 in its capacity projects.
- **Publication:** the project's only document is the active evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f, created 2026-11-16T22:42:46Z and published 2026-11-16T22:42:48Z.
- **Plan content:** nine tables (board_membership, label, card_label, comment, task_list, task, custom_field, custom_field_value, webhook_subscription), 39 actions, 15 event types, the SSE topics, the webhook emitter and the board-export/v1 CLI, with the six gate properties a–f in §7.
- **Gap in the record:** the snapshot contains no charter asset, Statement of Architecture Work, delivery contract, Phase A–D artefact set, Phase-G compliance review or closure review for S05, and no run of the six gate properties.

## Verification

An independent reader can repeat the record checks through the acceptance instrument `acceptance/programme/S05.toml` and the plan §7 gate: `docker compose up -d db`; `cargo run -p conveyor-server -- migrate --dev-seed`; serve on [redacted-ip]:8930 (never port 8000); import tests/fixtures/board/v1-1000.json; export and `admin diff board` for zero deltas; `k6 run` tests/load/board.js for p95 ≤ 120 ms at 20 rps; and `cargo test -p conveyor-api --test position --test webhook_shape --test race_move --test sse_board`. The catalog read asserts no card_membership and no attachment table. The compile/test verdict comes from the repository's GitHub-hosted preflight. This rework's write is checked by `scripts/rework-content-check.py` before `scripts/rework-project.py` runs it.

## Links

- Plan: `docs/plans/slices/S05-board.md`
- Acceptance instrument: `acceptance/programme/S05.toml`
- Project: 01a1d039-0d29-796d-967b-1e819a4dd40a
- Tranche 4: 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; authorising review: 01a22231-474d-7ce9-bc57-8bb7c99c2dbb
- Refinement cadence: 01a202a2-2705-7392-a2d1-03ca2b3a174e
- Accepted P0 exception: 01a1fbad-0be3-7557-9402-cfb405a3147c
- Published evidence page: 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f
- Standing delegation: 01a1ff1f-e4ba-72dc-9c1a-13049933cf14

## Gap

- No recorded run of the six gate properties: replay fidelity, one winner, 1k load, webhook shape, SSE and no second store are defined in plan §7 but not evidenced in the snapshot.
- No contemporaneous charter, Statement of Architecture Work, delivery contract, Phase A–D artefacts, Phase-G review or closure review existed; this set is retrospective and does not attest contemporaneous intent.
- The plan frontmatter is `status: planned` while the project meta says `measured_status: built`; the two are not reconciled.
- The close preceded the tranche-4 authorisation by three days and is carried only by the accepted P0 exception.
- The Planka fork is absent; the per-event data envelope and List.type transitions are UNVERIFIED and must be measured, not guessed (plan trap 1).
- The live Planka database holds five test cards and is never gate evidence (plan traps 1 and 8).
