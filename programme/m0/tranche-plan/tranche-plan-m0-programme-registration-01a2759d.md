---
document_id: "01a2759d-0d7d-7015-902c-1d5228da193b"
version: 1
title: "Tranche plan — M0 Programme registration"
project: "M0"
unit: "M0"
category: "tranche-plan"
published_at: "2026-12-14T17:48:31.419139+00:00"
---

# Tranche plan — M0 Programme registration

The plan adopts the live seed in `msp.json` (`tranches`, numbers 14–16) and
`docs/plans/merqi/M0-programme-registration.md` §7; it does not invent a parallel list.

## Tranches

| Tranche | Theme | Projects | Live id | State |
|---|---|---|---|---|
| 14 | Define | M0, M1, M2 | `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` | planned; `authorised: false` |
| 15 | Deliver | M3, M4, M5A, M5B, M5C, M5T, M5V, M6 | `01a249bc-72cf-700f-b323-eea5181a52b1` | planned; `authorised: false` |
| 16 | Retire | M7 | `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` | planned; `authorised: false` |

All three carry the `tranche_reconciliation` flag `review_missing` and `declared_state:
"planned"`. The live tranche-14 project count is two rows (M0 active, M2 paused); the other
projects register when their first unit opens.

## Entry and exit criteria

| Tranche | Entry (live `entry_criteria`) | Exit (live `exit_criteria`) |
|---|---|---|
| 14 | "the owner authorises the merqi increment; M0 is registered" | "M0's definition set is accepted; M1 and M2 publish their inception outputs; the review records continue, pause or stop" |
| 15 | "the tranche-14 review decides continue" | "M3, M4, M5 and M6 meet their BDD acceptance with published evidence; the review records continue, pause or stop" |
| 16 | "the tranche-15 review decides continue" | "M7 retires the old applications and the remaining w2v services, the drop register is signed, and live probes pass" |

**Record inconsistency (determination):** the plan of record (`M0-programme-registration.md` §7)
and the dossier give tranche 15 as M3, M4, M5A, M5B, M5C, M5T, M5V and M6, while the live tranche-15
exit text says "M3, M4, M5 and M6". The live tranche-16 exit text says M7 "retires the old
applications", while D4 and the plan say the old sales, marketing, growth and Twenty applications
stay untouched and only the remaining w2v services are retired. The plan is the authority; the live
rows need a correction through change control, not a silent rewrite.

The D6 design gate sits inside tranche 15: no delivery project starts without a live architecture
contract. M5T is the documented exception (D10, 2026-12-06), authorised for its definition/SAFe unit
before the M2 gate.

## Review dates

| Tranche | `review_at` in the record | Review row |
|---|---|---|
| 14 | 2026-12-06T00:00:00Z | `review: null`; no merqi entry in `msp.json` `tranche_reviews` |
| 15 | null | none |
| 16 | null | none |

**Determination: only the tranche-14 date is recorded, and it has passed relative to today
(2026-12-13) without a review entry.** The pack's own document review date is 2027-01-15
(`M0-programme-registration.md` header). The tranche-14 review is the owner's act; the
`programme-manager` prepares the evidence and does not sign it (`governance.md` §1). No calendar
date exists for tranches 15 and 16.

## Sequencing

1. **M0 first, always:** the definition set must be accepted before any M1–M7 unit is claimed
   (`M0-programme-registration.md` §7–§9).
2. **M1 before M2:** M2's current-state analysis and boundary decisions depend on M1's evidenced
   inventory, dispositions and duplication map.
3. **M2 before delivery:** the live architecture contract gates M3, M4, M5A, M5B, M5C and M6 (D6).
4. **M5T exception:** D10 authorises the tool estate's definition now; M5A–M5C and M5V consume it.
5. **M7 last:** retirement needs M5A/M5B/M5C parity evidence; render retirement waits until the
   capability exists (D10).

The forced dependency is evidence → design → build → retire. Any other order would let a delivery
project start on an unmeasured current state or an unapproved design, which the tranche reviews
exist to prevent.
