---
document_id: "01a2759c-efc0-7623-af25-9067f20167bf"
version: 1
title: "Programme plan — M0 Programme registration"
project: "M0"
unit: "M0"
category: "programme-plan"
published_at: "2026-12-14T17:48:26.322890+00:00"
---

# Programme plan — M0 Programme registration

Source: `docs/plans/merqi/M0-programme-registration.md` §7–§8, `M0/projects-dossier.md`, and the
live plan in `msp.json` (tranches 14–16, programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`).

## Tranches

| Tranche | Theme | Projects | Live row | State |
|---|---|---|---|---|
| 14 | Define | M0, M1, M2 | `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` | planned; `authorised: false`; `review_at` 2026-12-06; `review: null` |
| 15 | Deliver | M3, M4, M5A, M5B, M5C, M5T, M5V, M6 | `01a249bc-72cf-700f-b323-eea5181a52b1` | planned; `review_at` null |
| 16 | Retire | M7 | `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6` | planned; `review_at` null |

All three rows report `authorised: false` and the flag `review_missing`
(`msp.json` `tranche_reconciliation`).

## Projects and sequencing

| Order | Project | Tranche | Depends on | Deliverable |
|---|---|---|---|---|
| 1 | M0 | 14 | — | definition set, seed row, tranches 14–16 (issue #1513) |
| 2 | M1 | 14 | M0 | evidenced inventory, disposition register, duplication map, baselines |
| 3 | M2 | 14 | M0, M1 | the one architecture contract and typed artefacts (live row `01a260f9-567f-7bf9-a803-d62df315f434`, currently paused) |
| 4 | M5T | 15 | M0 | per-tenant endpoint registry, tools, platform exposure, licences (issue #1725) |
| 5 | M3 | 15 | M2, M5A | agentic sales pipeline as actions, procedures, typed lead cards |
| 6 | M4 | 15 | M2, M5A | pull-based marketing engine |
| 7 | M5A | 15 | M2 | `produce.still`, text/asset/audio path, converted procedures, budget |
| 8 | M5B | 15 | M2 | `produce.qc`, analysis procedures and documents |
| 9 | M5C | 15 | M2 | website review and redesign documents; no live change |
| 10 | M5V | 15 | M5T | multi-track video editing studio (issue #1749) |
| 11 | M6 | 15 | M1, M2 | native CRM cards and a confirmed governance gap (or retirement) |
| 12 | M7 | 16 | M5A, M5B, M5C | remaining v1 w2v services retired with parity evidence |

The dependency that forces the order is the design gate: no delivery project starts without a live
architecture contract (D6). M5T is the explicit exception — D10 authorises its definition/SAFe unit
now; the M5A–M5C builds remain gated. Registration is staged: M0, M5T and M5V have seed rows; every
other candidate registers when its first unit is opened because `check-coverage.cjs` refuses a
non-built project with no open unit.

## Gates

| Gate | Opens | Closes when |
|---|---|---|
| Definition acceptance | tranche 14 after M0 is registered | the owner accepts the definition set; M1 and M2 inception outputs are published; the design is validated by fresh agents; the review records continue/pause/stop |
| Tranche-14 review | the owner's act (`programme-manager` prepares evidence) | continue → tranche 15; pause or stop recorded |
| Tranche-15 review | the delivery tranche | every project meets its BDD acceptance with published evidence; continue/pause/stop |
| Architecture contract | M2 | a live `architecture_contract` (the M2 record currently holds `01a26100-44bd-70f7-bd43-3d1701600ed8`, status live) |
| Registration gate | any candidate's first unit | `check-coverage.cjs` passes with a real open unit |

## First three months

**Determination: no calendar schedule is recorded**; `review_at` exists only for tranche 14
(2026-12-06) and is already past relative to today (2026-12-13). What the record fixes is the
sequence, not dates:

1. Land M0 and its acceptance (`M0-programme-registration.md` §9); the pack's own review date is
   2027-01-15.
2. The owner holds the tranche-14 review on the M0 evidence; no M1/M2 unit is claimed before it
   (`M0-programme-registration.md` §7).
3. M1 opens its first unit — the content and production slice (`M0/briefs/M1-as-is-analysis.md`) —
   and publishes partial inventory, dispositions and baselines.
4. M2 starts against M1's published current state and produces the contract and typed artefacts.

The live record shows the first two rows already created (M0 active, M2 paused), so the plan's
"first months" work is the tranche-14 review and M1's first units, not project creation.
