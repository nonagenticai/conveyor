---
document_id: "01a2757d-5323-70ec-9d4b-dc65db985c8e"
version: 1
title: "T4 — Evidence"
project: "T4"
unit: "#387"
category: "evidence"
published_at: "2026-12-14T17:03:43.338018+00:00"
---

# Evidence — T4 Kanban coach (retrospective, 2026-11-24)

## Claim

T4 is the kanban coach of SPEC_V2 §12: one interruption yields exactly one coach card, one triage and at most one remedy; a repeat signature escalates and is not retried; a coach card about a coach card is impossible because failed coach runs, nested runs and the public card path are all refused and the chain settles at one card; a systemic class opens one measured kata, escalates when no instrument is pinned, and a transient class opens none. The project row records `status: active`, `meta.measured_status: built`, `meta.viability: rework`; issue #75 'T4 — Kanban coach' is closed. This evidence records the capability and the retrospective lifecycle, and it records that the governance gate is red at the snapshot; it claims no closure.

## Evidence

- **Project row:** 01a1d039-0d33-7e7e-890e-b437b0c78db9, key T4, `status: active`, tranche 4, ADM phase G, plateau capability, track v2, dependencies T3 and P0, issue #75 closed, expected outputs project-brief and evidence, closure output closure-review, reopened 2026-11-24T16:57:39Z for the retrospective rework (#526) under decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. - **Baseline and contracts:** scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 taken 2026-11-22T09:19:40Z and approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; Statement of Architecture Work 01a2028b-dde6-7ed4-9e47-6e582f2341d8 approved by 01a2028b-f63c-7c27-b580-d4cba2c1e70f; delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; both requested by 01a1e607-17d9-77d3-98d3-a43a87c4633d. - **Implementation:** `crates/actions/src/coach.rs` implements coach.interrupt, coach.triage, coach.remedy and coach.escalate; `crates/store/src/coach.rs` holds TRIAGE_CLASSES (transient, conveyor_defect, job_defect, project_decision, external), REMEDY_CLASSES (retry, move, repull, block, ask, note) and the partial unique index uq_coach_interruption_open; `crates/actions/src/kata.rs` supplies kata.open with the pinned instrument. The coach agent's allowed_actions carries coach.triage and not coach.remedy, and the remedy effect runs before its append-only row. - **Executable gate:** `scripts/check-t4-coach-gate.py` maps each SPEC_V2 §12 clause to named tests in `crates/actions/tests/coach.rs`; `--self-test` checks the mapping, `--run` executes exactly those tests and writes docs/evidence/rework/T4-coach-gate.json, and `--check` refuses evidence that no longer hashes to HEAD and the test file. - **Phase-G record:** the live review 01a2028e-a1be-779d-a762-8d118fc2ec0b on the delivery contract records level non_conformant at 2026-11-22T09:20:30Z; no active waiver exists.

## Verification

`python3 scripts/check-t4-coach-gate.py --self-test` is the dependency-free assertion that all four clauses map to defined tests with no duplicate mapping; `--check` validates a recorded run against the checked-out HEAD and the current test file. The compile and test verdict is not taken on this workstation: under the repository's current rule the Rust build answer comes from the GitHub-hosted preflight and the PR's CI, not from a local cargo run. The governance verdict is `docs/evidence/rework/T4.json`, whose 2026-11-24T21:07:28Z run reports verdict red with T4-charter, T4-review, T4-artefact-standard and T4-rework failing and the manifest gate aggregating them. This retrospective's own check is `scripts/rework-content-check.py --project T4`, which validates the pack against the facts and the snapshot offline.

## Links

- SPEC_V2 §12, T4 row: 'Kanban coach — interruption taxonomy, closed remedy set, per-signature uniqueness, depth cap' with the four-clause gate. - SPEC_V2 §6.2 (closed sets), §6.3 and §9.3–§9.4 (kata), §10.3 (jobs on the spine). - `crates/actions/src/coach.rs`, `crates/store/src/coach.rs`, `crates/actions/src/kata.rs`, `crates/actions/tests/coach.rs`, `scripts/check-t4-coach-gate.py`, `scripts/grants-runtime.sql`. - Published outputs: evidence 01a1f2c9-b705-7665-b4e9-1b0ea03e5c95, project brief 01a2028e-0490-74e9-8334-3deb68d10593, closure review, change control .

## Gap

The record does not contain a green run of the coach gate. `docs/evidence/rework/T4.json` fails four checks: T4-charter because the charter check needs the `CONVEYOR_SSH_KEY` transport; T4-review because the contract review lacks a published delegation_ref or is non_conformant without a waiver; T4-artefact-standard because fifteen mandatory artefact packages are open; T4-rework because the P1 package `std-togaf-phase-g-t4-g:T4` is unresolved. No sha-bound `T4-coach-gate.json` run is present in the inputs, so the twelve tests are named, not demonstrated, here. The tranche-4 exit criteria are not attested and no closure review is reissued; the project remains active.
