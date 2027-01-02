# SWOT and Balanced Scorecard

The SWOT fields sort recorded facts: strengths and weaknesses are inside the programme, opportunities and threats outside it. The scorecard names a target only where one was set.

## Strengths

- Every tenant table is isolated in the database itself. (Source: `docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md`)
- 12 of the 44 benefits with a target are realised, among them auditable decisions (B1), self-development (B3) and one model (B5). (Source: live `metrics.programme`, 2027-01-02)
- The cost of work is visible: 4,423 of 4,527 model calls carry a price. (Source: live `metrics.usage`, 2027-01-02)

## Weaknesses

- Only 1,456 of 6,283 decided approvals carry evidence. (Source: live `metrics.programme`, 2027-01-02)
- 830 of 1,134 runs failed. (Source: live `metrics.maturity`, 2027-01-02)
- The plan can claim progress that it cannot read back. This risk is high and open. (Source: `programme/p0/programme-risk-register/programme-risk-register-conveyor-buildout-retrospective-2026-11-01a27588.md`; live `metrics.programme`, 2027-01-02)
- The operating units take little part in the architecture work: level 1 of 5. (Source: `docs/plans/architecture/preliminary/architecture-maturity-model.md`)

## Opportunities

- Other products build conversations between agents; organisations need positions, gates and evidence. (Source: `docs/SPEC_V2.md`)
- New tenants can join with their own product applications. (Source: `docs/SPEC_V2.md`)
- Sales is open as a capability since 27 December 2026. (Source: `docs/plans/architecture/owner-decisions-2026-12-27.md`)
- The repository is public, so people outside can improve a published output. (Source: `seed/programme-definition.json`)

## Threats

- Paid generation without a ceiling can run away. (Source: `docs/plans/merqi/M0/programme-brief.md`)
- A burst of agents can use up the CI and agent budget. (Source: `programme/p0/programme-risk-register/programme-risk-register-conveyor-buildout-retrospective-2026-11-01a27588.md`)
- Video depends on an outside provider, and none is designated yet. (Source: `docs/plans/merqi/M0/programme-brief.md`)
- The many outside tools bring integration risk. (Source: `docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md`)

## Financial

- Measure: cost per produced asset (BL-04). Baseline USD 0.003223, measured on 21 December 2026. (Source: `docs/plans/merqi/M1/benefit-baselines.md`)
- Target: at most USD 0.0016. (Source: `docs/plans/merqi/M1/benefit-baselines.md`)
- There is no money appraisal, and no target for token spend. (Source: `programme/p0/business-case/business-case-01a2757b.md`; `programme/p0/resource-plan/resource-plan-programme-definition-01a275b3.md`)

## Customer

- Measure: time until a lead gets its first answer (BL-01). Baseline 3.53 seconds (median of 4 leads). (Source: `docs/plans/merqi/M1/benefit-baselines.md`)
- Target: at most 1.8 seconds. (Source: `docs/plans/merqi/M1/benefit-baselines.md`)
- Measure: leads per campaign (BL-02). It is not measured and has no target. (Source: `docs/plans/merqi/M1/benefit-baselines.md`)

## Internal business processes

- Measure: manual touches per closed deal (BL-03). Baseline 8 (one deal). Target: at most 4. (Source: `docs/plans/merqi/M1/benefit-baselines.md`)
- Measure: failed runs per week (BL-05). Baseline 5.5. Target: at most 2.75. (Source: `docs/plans/merqi/M1/benefit-baselines.md`)
- Every choice has a decision row (B1). (Source: `seed/programme-definition.json`)

## Learning and growth

- Measure: improvements that are measured before they are adopted (B11). Baseline: no standing measurement. Target: a change without an instrument is refused. (Source: `seed/programme-definition.json`; live `metrics.programme`, 2027-01-02)
- Measure: architecture maturity in nine dimensions. Baseline 1 to 3 of 5. The Architecture Board has not set the target levels. (Source: `docs/plans/architecture/preliminary/architecture-maturity-model.md`)

## Scenario analyses

- None has been made. For the marketing and sales work, four delivery options were compared, among them doing nothing. (Source: `docs/plans/merqi/M0/programme-brief.md`)
