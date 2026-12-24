---
document_id: "01a2759d-15da-75e6-9998-1f3af7af5538"
version: 1
title: "Tranche review — M0 Programme registration"
project: "M0"
unit: "M0"
category: "tranche-review"
published_at: "2026-12-14T17:48:34.912546+00:00"
---

# Tranche review — M0 Programme registration

This is the tranche-14 review's evidence pack. **Determination: the review has not been held.** In
the live record, tranche 14 (`01a249bc-72b2-7dbc-9d64-14e3fb7f962e`) has `review: null`,
`authorised: false`, `declared_state: "planned"` and the flag `review_missing`
(`msp.json` `tranche_reconciliation`); `msp.json` `tranche_reviews` holds 16 rows, none for tranche
14. The decision is the owner's act; no session may write it.

## Evidence

The review's subject is M0's definition set (`docs/plans/merqi/M0-programme-registration.md` §3,
§9), measured against the live rows:

| Evidence | Where | State |
|---|---|---|
| M0 project row | `programme.json` `/projects[4]`, id `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` | active; tranche 14; issue #1513; `measured_status: proposed` |
| Tranches 14–16 | `msp.json` `tranches` | planned; `authorised: false` |
| Definition set | `docs/plans/merqi/M0/` — mandate, programme brief, blueprint delta, dossier, governance, stakeholders, reuse map, evidence register, analysis plan, briefs, decisions, playbooks | draft; published through this pack |
| Decision register D1–D11 | `M0/decisions/DECISION-REGISTER.md` | D1–D10 decided by the owner (2026-12-04/06); D11 decided 2026-12-07, in flight on #1749 |
| As-is evidence register | `M0/as-is-evidence-register.md` | measured facts with sources; unverified claims marked |
| Baselines | M1 | none measured |
| Design validation | M2 | not performed; M2 row paused |

Acceptance items from §9 that the record can show: M0 registered with issue #1513; tranches 14–16
exist; the merqi output classes exist in `seed/output-standard.json`; the pack is on the lane. Items
that depend on a test run or the owner — `check-output-standard.py`, `build-docs.py --check`,
design-pack checks, owner acceptance — are not evidenced by the snapshot alone.

## Benefit status

**Determination: every merqi benefit is `unmeasured`; no profile exists to measure against.**

- The five candidates — lead response time, campaign-to-lead conversion, manual touches per closed
  deal, cost per produced asset, incident rate — all carry baseline `unmeasured — M1`
  (`M0/programme-brief.md` §2).
- `msp.json` `benefit_profiles`, `benefit_measurements`, `benefit_links` and `benefit_transitions`
  contain no merqi row; the nine profiles belong to earlier projects.
- The "duplicated surfaces retired" candidate is withdrawn because the old applications stay
  untouched (D4).
- `unmeasured` is reported literally, never zero (`governance.md` §5).

## Risk and issue register

| Ref | Risk / issue | Owner | State |
|---|---|---|---|
| R1 | Current applications' behaviour is untrustworthy | M1 | open; audit not started |
| R2 | Old applications stay in service and drift | programme | open; mitigated by D4 input-only posture |
| R3 | Autonomy-governance coverage is assumed | M2/M6 | open; coverage note records covered/partial/absent |
| R4 | Content toolset gap (`produce.still`, `produce.qc`) | M5A/M5B | open; render deferred to M5V |
| R5 | Video/render assumed in scope | M5T | open; D10 external provider, live leg blocked |
| R6 | Autonomous spend runs away | M5A–M5C | controlled by D9 per-programme budget |
| R7 | Tranche-14 review pauses the increment | owner | open by definition |
| I1 | Tranche 14 has no review entry (`review_missing`) | owner / PMO | open |
| I2 | Live tranche-16 exit text says M7 retires the old applications, contradicting D4 | PMO | open; correction through change control |
| I3 | M2 row is paused before publishing its inception outputs | programme | open |
| I4 | M2 contract counts (`analyse.*: 9`, `media.*: 19`) differ from M0's measured six and 14 | M2 | open; M2 owns the live inventory |

## Decision

**Not taken.** The options the owner holds are continue, pause or stop
(`M0-programme-registration.md` §7; `governance.md` §2). Preparing the recommendation is
`programme-manager`'s role; signing it is the owner's, and the review is recorded against the
evidence above. The condition for "continue" in the plan of record is that the definition set is
accepted and M1/M2 publish their inception outputs; M1 and M2 have not started, so a continue
decision would authorise tranche 15's preparation while the tranche-14 exit is still open. The
review entry, when taken, must record which decision was made and on which evidence — never a
synthetic approval row.
