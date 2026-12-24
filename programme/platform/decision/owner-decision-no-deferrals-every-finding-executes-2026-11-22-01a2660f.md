---
document_id: "01a2660f-6284-73fe-8c46-d25f36018192"
version: 1
title: "Owner decision — no deferrals; every finding executes (2026-11-22)"
project: "PLATFORM"
unit: "U5"
category: "decision"
published_at: "2026-12-11T17:55:24.451731+00:00"
---

## Context

The programme's findings and artefacts were being disposed of by dated instruments: `v1-s14-1`
carries a waiver accepted 2026-11-22 and expiring 2027-02-18; the acceptance manifest
`acceptance/programme/P0.toml` carries an `[[allow]]` for `benefit_baseline` expiring 2027-02-18;
and `verify-viability.py` requires every open finding to carry such a deferral or it refuses the
programme. On 2026-11-22 the owner directed that **all dated deferrals are no longer true: the
programme defers nothing; it executes the work.** The same direction moves decision and approval
authority to the Claude sessions, exercised with rigour, grounding, and captured and published
evidence.

This decision supersedes the owner decision of 2026-11-22 recorded as
`01a20208-5261-7085-a4a7-74f061e4842b` (register row `U5-RESIDUAL-S14`,
`01a20208-0c30-7f4f-a3b7-ab1b467e2b46`), which accepted the S14 cutover residual against a dated
waiver.

## Decision

1. No deferral, waiver, `[[allow]]` or dated residual is a valid disposition for any #526 finding
   or artefact. Every finding is executed.
2. `v1-s14-1` is executed: the S14 evidence tree is produced by running the harness, not waived.
   `v1-s06-2` is executed: S06b's gate proofs are run. The `benefit_baseline` allow is removed by
   measuring the six benefit baselines.
3. Where a proof cannot exist because the system it proved has been decommissioned, the finding's
   **claim is corrected** to what the surviving system can prove, with the decommissioning as its
   evidence. A correction is not a waiver and has no expiry.
4. The instruments refuse suppression: `verify-viability.py`, `verify-project.py`,
   `audit-programme-conformance.py` and `governance/conformance.json` treat a waiver or deferral on
   programme work as a finding. TOGAF `architecture_waiver` remains legal for a deviation from an
   architecture specification (SPEC_V2 §8.1) and the programme carries zero active ones at green.
5. Decision and approval authority is exercised by the Claude sessions as `rule` decisions with a
   resolving `via.delegation_ref`; every decision publishes its rationale and evidence.
6. The prior residual decision, its register row, and the findings ledger's waiver are superseded,
   not deleted; history stays.

## Consequences

- The findings ledger re-anchors `v1-s14-1` to this decision; its waiver is removed and the finding
  stays open until executed or its claim corrected.
- Landing the instrument change turns the gates red (98 open findings, 539 packages). The gate stays
  red until the work clears it; no green is claimed in the meantime.
- Every tranche review from tranche 3 cites this decision for its no-deferral verdict.
- S06b stops being an "environment gap" and becomes executed work.
- `acceptance/programme/P0.toml`'s `[[allow]]` is deleted when the six baselines are measured, not
  extended.

## Evidence

- The measured board at `58645942` (issue #526, comment 7077202144): 12 green / 35 red; 965
  artefacts (236 evidenced / 311 partial / 418 absent); 483 standards findings; 102 audit packages
  (11 P0); viability 6 of 6 NOT VIABLE; 62 contract gaps; one `[[allow]]`; 14 closed-on-red.
- The plan of record, `[redacted-path] v5, rulings R7–R9.
- The published delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Supersedes

`01a20208-5261-7085-a4a7-74f061e4842b` (decision document) and
`01a20208-0c30-7f4f-a3b7-ab1b467e2b46` (register row `U5-RESIDUAL-S14`).

## Not claimed

No finding is marked resolved by this decision. Nothing is invented. The S14 receipts that the
decommissioned systems cannot produce are either executed against the surviving harness or
corrected to the surviving proof; they are never asserted as receipts.
