---
document_id: "01a27589-75f0-7159-88f8-ca4e2ab95a08"
version: 1
title: "Definition of done — Programme definition (P0)"
project: "P0"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:32:39.163862+00:00"
---

# Definition of done — Programme definition (P0)

## Acceptance criteria

| Criterion | Verify |
|---|---|
| P0 is a tranche-0 project and T1–T19 are `blocked_by: [P0]` | `cargo test -p conveyor-store seed_programme`; `python3 scripts/build-coverage.py --check` |
| The definition set is published with the P0 class's 21 categories | `python3 scripts/check-output-standard.py`; the P0 pages in the pack |
| A delivery project blocked by P0 cannot start | the #120 gate scenario |
| P0's board exists on the live tenant | the #120 live read-back |
| The plan §8 rows (50 projects, benefit profiles, tranche criteria, briefs, architecture baseline, artefact metadata, Validation page) | the pack and governance-chain checks on #121 and #122 |

## Evidence at completion

#120, #121 and #122 are closed. P0 is `measured_status: built` and `status: closed`; the definition documents and the architecture pack are in the record. The live board read-back and the public-page checks are recorded on the issues.

## Repo gate

The units' gates: the seed test, `build-coverage.py --check`, `check-output-standard.py`, the pack checks and `build-docs.py --check`. The plan §8 acceptance is green. The historical #120 DoD names `rbuild`; that route is retired — the compile/lint verdict is the repository's preflight and its PR CI.

## Merge and closure

Each unit closed by its PR; P0 closed at tranche 0; the branches deleted. The tranche review is the sponsoring group's separate act.

## Links

- Plan §8; #120, #121, #122; the P0 project row.
