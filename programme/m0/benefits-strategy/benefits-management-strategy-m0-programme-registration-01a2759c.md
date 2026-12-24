---
document_id: "01a2759c-e25f-7321-93a5-65eadcdd028d"
version: 1
title: "Benefits management strategy — M0 Programme registration"
project: "M0"
unit: "M0"
category: "benefits-strategy"
published_at: "2026-12-14T17:48:21.754615+00:00"
---

# Benefits management strategy — M0 Programme registration

## Measurement methods

**Determination: no benefits-management-strategy row exists for merqi**, and no method exists yet
for a post-transition measurement. The method that is committed is M1's
(`docs/plans/merqi/M0/analysis-plan.md` §2.5 and `@verify=M1.4`): each candidate measure is published
with a value, a method, a window and a source, and any candidate that cannot be measured is marked
`unmeasured`, never zero.

The named methods are the candidates in `programme-brief.md` §2: time from inbound lead to first
recorded outreach; qualified leads per campaign divided by spend; recorded manual interventions per
deal; metered cost per produced asset; failed runs and silent-failure reports per week. The sources
are M1's request/document counts, log volume, row counts by table and recency, and licence/metering
records (`analysis-plan.md` §2.2). The post-transition method is a named gap to be fixed after M1,
not an assumed instrument.

## Review cycle

Benefits are reviewed at the end-of-tranche reviews, on the evidence the `programme-manager`
prepares (`governance.md` §1, §3). The cycle is:

| Tranche | Review point | Benefit evidence available |
|---|---|---|
| 14 | `msp.json` row `01a249bc-72b2-7dbc-9d64-14e3fb7f962e`; `review_at` 2026-12-06 | none measured; candidates only |
| 15 | `01a249bc-72cf-700f-b323-eea5181a52b1`; `review_at` null | M1 baselines; first realization claims |
| 16 | `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`; `review_at` null | post-transition measurement (M7) |

The tranche-14 review has not occurred: `msp.json` `tranche_reconciliation` reports
`review: null`, `authorised: false`, `declared_state: "planned"`, flag `review_missing`. There is no
merqi row in `msp.json` `tranche_reviews` (16 rows, all earlier tranches).

## Roles and assessment

| Role | Responsibility | Source |
|---|---|---|
| BCM | owns benefit profiles and realization | `governance.md` §1 |
| SRO / owner | accepts the profiles and the realization claims | `governance.md` §1–§2 |
| `benefits-manager` skill | prepares the profile: baseline, target, method, owner | `governance.md` §3 |
| `quality-manager` | independent acceptance of the evidence | `governance.md` §3 |
| `programme-manager` | prepares the tranche-review evidence; never signs it | `governance.md` §1 |

Separation of duties applies: the role that builds a gate's subject never certifies it
(`governance.md` §1). **Determination: no BCM is appointed in the record**, so no assessment has
been performed; the first profile is blocked on the appointment and on M1's baselines.

## Realization process

The planned process is baseline → target → transition → readiness → embedding → post-closure
measurement. M0 fixes only the first step: M1 measures the baseline while the old practice runs
(`programme-brief.md` §2; `analysis-plan.md` §5 exit criteria). **Determination: there is no
transition, readiness or realization entry for merqi** — `msp.json` `benefit_transitions` and
`benefit_realisation` hold nine rows each and none names the increment. This is deliberate: P0 §6
refuses a realization claim before a measured baseline, and the dossier defers target-setting to the
tranche-14 re-baseline. No post-closure owner or cadence is recorded.
