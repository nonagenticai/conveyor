---
document_id: "01a2758f-515b-71cd-be34-c3e1778e7921"
version: 1
title: "Definition Of Ready — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:36:46.098066+00:00"
---

# Definition of ready — S11 Processes, Steps and SOPs (retrospective)
## Independent

The unit lands without another unit's files: its pack, receipts and transcript are its own; its orderings are the typed dependencies below.

The unit's files are its own pack, evidence and transcript; the only orderings are the typed dependencies recorded below.

## Negotiable

The outcome is fixed (a zero-open record and a green receipt); the prose in this set is settled at delivery.

The outcome is fixed — a zero-open member record and a green receipt — and the wording of this set is what delivery settles.

## Valuable

It removes the member's open standard packages and closes the record's artefact gap, which the tranche review needs for `continue`.

The value is the removed standard packages and the review's ability to decide `continue` on a true member record.

## Estimable

The baseline is the tranche-6 snapshot; the pack, manifest and receipt paths are named in this set and in the unit's evidence.

The baseline is the tranche-6 pre-write snapshot; the pack, manifest, receipt and journal paths are named in this set.

## Small

One member, one pack, one factory pass, one receipt: the closing members reuse the same authored set.

One pack, one factory pass and one receipt; no product code, no migration and no other member's files.

## Testable

Every claim is checked by `acceptance/programme/S11.toml`; the receipt records each check at the snapshot sha.

The verifier runs `scripts/verify-project.py` against the post-write snapshot and writes one row per manifest check into the receipt.

## Dependencies

- S11-D1 — S11 depends on S03, S04, S06 and S07
- S11-D2 — S11 blocks S12's read models and S13's sub-process engine
- S11-D3 — S15 fills the executor-scoping arm and S16 changes the built publish action

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
