---
document_id: "01a2757d-ac0a-708c-97ae-3c5625539a54"
version: 1
title: "Architecture waiver — the register at 2026-11-19"
project: "T9"
unit: "#387"
category: "waiver"
published_at: "2026-12-14T17:04:00.761217+00:00"
---

# Architecture waiver — T9 TOGAF ADM capability (retrospective, 2026-11-24)

## Deviation

No deviation is waived in this rework. The architecture waiver register for T9 is empty at the snapshot, and the published page 01a1f2e0-d72c-776e-b137-a48ad1560663 records that same empty register at 2026-11-19. The Phase-G review records the level compliant and carries six open findings — v1-p81-4, v1-p81-5, v1-p81-6, v1-w2a-3, v1-w2a-4 and v1-w2a-6 — as work packages with acceptance clauses rather than deviations accepted against the delivery contract 01a20280-25ea-759d-8f96-51980017b97e. The one clause not proved, the Phase-H exactly-one rule, is a finding to fix, not a capability the programme chooses to live without.

## Accepting owner

No accepting owner is named because no waiver row is created; the absence is the record, not an omission in it. The rule the empty register enforces is that a waiver must name the accepting asset owner and the scope of that owner's authority, and the action refuses a waiver without one. The Architecture Board (conveyor-architecture-board, row 01a1f2c0-b22a-7e27-a6cc-1a8e48db327e) is the approving body for the capability and its contracts, but it is not the accepting owner of a deviation, and this document does not assign that role to it.

## Reason and impact

No reason or impact is recorded because no deviation is accepted, and inventing one would manufacture an approval the reviews do not support. The impact of not waiving is explicit: the six open findings stay visible in the conformance ledger and the Phase-G findings, the project closes on the P0-only product gate with the P1/P2 packages still owned, and the next reader inherits an honest gap rather than a silent acceptance. The alternative — a dated waiver for the Phase-H clause — would hide the missing proof behind an owner and a review date that no evidence justifies.

## Reassessment

No reassessment date is set, for the same reason: there is no accepted deviation to reassess. The rule is nevertheless live — `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver` proves that a waiver without an owner or a review date is refused — so a future review that does accept a deviation must name the owner, the reason, the additional cost and risk, and the reassessment date before the waiver row can exist. Until then this document records the absence at the 2026-11-24 snapshot.
