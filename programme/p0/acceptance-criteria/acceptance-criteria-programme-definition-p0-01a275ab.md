---
document_id: "01a275ab-6ba4-7011-9737-ce3cca4829d7"
version: 1
title: "Acceptance criteria — Programme definition (P0)"
project: "P0"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:51:54.846782+00:00"
---

# Acceptance criteria — Programme definition (P0)

## Scenarios

- P0 exists as a tranche-0 project and T1–T19 are `blocked_by: [P0]`.
- The definition set is published on P0 with the P0 class's 21 categories.
- A delivery project blocked by P0 cannot start before acceptance.
- P0's board exists on the live tenant and reads back.
- The programme plan lists 50 projects with tranches and dependencies.
- Every benefit has a profile with baseline, target, method and owner, and at least one map path to a strategic objective.
- Every tranche has entry and exit criteria and a review date.
- Every delivery brief carries reuse sources and the two inception units.
- The architecture capability baseline is published on P0.
- Every architecture artefact carries the standard's metadata and at least one link.
- The Validation page shows P0 at tranche 0 and T1–T19 `blocked_by: [P0]`.

## Verify commands

- `cargo test -p conveyor-store seed_programme`
- `python3 scripts/build-coverage.py --check`
- `python3 scripts/check-output-standard.py`
- `python3 scripts/audit-programme-conformance.py --self-test`
- The live board read-back recorded on #120.
- The public-page checks recorded on #121 and #122.

## Results

Met at the P0 baseline and re-checked by the tranche-0 retrospective rework. #120, #121 and #122 are closed; P0 is `measured_status: built` and `status: closed`; the definition documents and the architecture pack are in the record. The live board and page checks recorded on the issues passed. The one act the plan leaves to the sponsoring group — the first-tranche authorisation (`tranche-review`) — is recorded by the programme, not by P0.

## Status

met — the three units closed and the definition set published; the tranche review remains the sponsoring group's act.

The status is met: the three units #120, #121 and #122 are closed, P0 is recorded as `measured_status: built` and `status: closed`, and the definition set is published on P0. The one outstanding act named in Results — the first-tranche authorisation through `tranche-review` — belongs to the sponsoring group and does not reopen P0's acceptance.

## Links

- Plan §8; #120, #121, #122; the P0 project row.
