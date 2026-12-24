---
document_id: "01a2759c-d5ba-7015-9e38-f3f4314c1661"
version: 1
title: "Benefit profile — M0 Programme registration"
project: "M0"
unit: "M0"
category: "benefit-profile"
published_at: "2026-12-14T17:48:17.977998+00:00"
---

# Benefit profile — M0 Programme registration

## Identification and purpose

**Determination: M0 creates no MSP benefit profile.** The plan of record
(`docs/plans/merqi/M0-programme-registration.md` §3, lines 93–97) states that "the MSP business
case and benefit profiles are **not** in this set": P0 §6 refuses a profile without a measured
baseline, and M1 measures the baselines while the old practice is still observable. The M0 project
row (`programme.json` `/projects[4]`, id `01a249bc-6ac5-7a1d-afc3-1dca46207ebf`) lists
`benefit-profile` among `meta.expected_outputs` because it is a required category of the
`merqi-definition` class in `seed/output-standard.json`, not because a profile is produced.

What M0 does record is the set of **benefit candidates** in `docs/plans/merqi/M0/programme-brief.md`
§2: lead response time, campaign-to-lead conversion, manual touches per closed deal, cost per
produced asset, and incident rate on marketing/sales flows. Reference: M0, issue #1513.

The candidate "duplicated surfaces retired" is withdrawn (programme brief §2): D4 leaves the old
applications untouched, so the programme cannot claim their retirement as a benefit.

## Performance

No profile carries a baseline, target or KPI. The candidates and their intended measures are:

| Candidate | Baseline | Target | Measure |
|---|---|---|---|
| Lead response time | unmeasured — M1 | fixed after M1 | inbound lead to first recorded outreach |
| Campaign-to-lead conversion | unmeasured — M1 | fixed after M1 | qualified leads per campaign / spend |
| Manual touches per closed deal | unmeasured — M1 | fixed after M1 | recorded manual interventions per deal |
| Cost per produced asset | unmeasured — M1 | fixed after M1 | metered cost per produced asset |
| Incident rate on marketing/sales flows | unmeasured — M1 | fixed after M1 | failed runs and silent-failure reports per week |

`unmeasured` is reported literally, never as zero (programme brief §2; governance.md §5). The live
`msp.json` `benefit_profiles` collection holds nine rows and none is tagged `merqi` or `M0`.

## Cost

**Determination: no cost figure is recorded.** The programme brief §3 marks cost, timescale and
effort "Unmeasured"; M1 inventories the surfaces and M2 estimates the delivery, after which the
brief is re-baselined at the tranche-14 review. The known cost classes are the v1 content gap
(`produce.still`, `produce.qc`, the unresolved text/asset/audio phases), the marketing and sales
domain actions, the native typed-card model, and any confirmed autonomy-governance gap. The cost of
measuring the baselines is M1's audit effort (`M0/analysis-plan.md` §2.5).

## Conditions

A benefit profile may be created only after M1 has measured its baseline with a value, method,
window and source (`M0/analysis-plan.md` §2 and `@verify=M1.4`). The old applications must remain in
service for the baseline window (D4), and the benefit owner is the BCM (`governance.md` §1). No
profile, target or measurement row exists in the live record for this increment.

## Uncertainty and dependencies

The baselines depend on M1 evidence being observable (`@verify=M1.4`); the targets depend on the M2
design and the owner's implementation decision (D6); realization depends on tranches 15–16. The
programme risk register names the hazards: the old behaviour is not trustworthy, and the old
applications stay in service and drift (`programme-brief.md` §4). A dropped surface without usage
evidence would also invalidate a baseline, which is why drops are signed (analysis-plan §2.6).

## Responsibility and attribution

Ownership is defined but unassigned: the BCM owns benefit profiles and realization, the SRO accepts
them, and `benefits-manager` prepares them (`governance.md` §1; `governance.md` §3). **Determination:
no BCM position, job id or `benefit_owner_job_id` is bound in the record for M0** — the
`benefit_profiles` rows that carry owner ids belong to earlier projects (for example the T12 loop
profile), and none is merqi. Attribution therefore rests with the owner/SRO at the tranche-14
review; a named BCM is a precondition of the first profile.
