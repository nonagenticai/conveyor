# SAFe gap analysis of the conveyor implementation

**Date:** 2026-12-05 · **Baseline:** `main@5286f0283` · **Decision it informed:** D79 (SPEC_V2 §15.1)

This report measures where the conveyor's SAFe vocabulary stops being load-bearing. It is an audit,
not a delivery unit; the delivery it produced is issue #1595 (`docs/plans/SAFe-6.0-conformance.md`).

## Verdict

Conveyor does not claim to implement SAFe, and it is right not to: `docs/SPEC_V2.md` §8.6
explicitly disclaims any compliance badge, and §8.2 is a seven-row concept-to-table mapping, not an
implementation of the framework. The honest finding is therefore not "conveyor's SAFe is buggy" but
**"SAFe is borrowed vocabulary here, and this is exactly where the borrowing stops being
load-bearing, plus the places where it actively misleads."** Thirteen gaps were verified (W1–W13);
three claims in an earlier draft were overstated and are corrected below.

## Method

- Every claim below was re-verified against `origin/main@5286f0283` with `grep`, `sed` and
  `git show`; the negative claims are proven by a negative search, not asserted.
- The SAFe side was read from `framework.scaledagile.com` (big picture, 6.0 configurations, LPM,
  Product Development Flow → Organizing Teams and ARTs). Several deep competency pages are
  login-gated; those links are marked *(account required)* rather than implied to be free.
- The verification block at the end is reproducible; each command's exit status is read directly
  (no `| head`, which would report the pipe's status, not the search's).

## What conveyor actually models

The real chain is four levels:

```
portfolio (migrations/0123_portfolio_hierarchy.sql:14)
  └ programme (migrations/0002_domain.sql:18)
      └ project (migrations/0002_domain.sql:33)
          └ card (migrations/0002_domain.sql:114)
```

`programme_tranche` (`migrations/0044_plan_spine.sql:232`) and `programme_cadence`
(`migrations/0044_plan_spine.sql:176`) are programme-level *objects*, not hierarchy nodes.
`value_stream`, `team`, `epic`, `feature`, `enabler`, `pi_objective` and `art` have no table; the
only `value_stream` hit in the repository is an ArchiMate profile concept
(`crates/domain/src/profile/archimate.rs:93`).

## The weaknesses

### Structural — SAFe levels that do not exist

**W1. The hierarchy is four levels; SAFe's is at least five.**
Verified chain above. Negative search over `migrations/` finds no `value_stream`, `art`, `solution`,
`solution_train`, `team`, `epic`, `feature`, `enabler`, `initiative` or `pi_objective` table.
→ https://framework.scaledagile.com/#big-picture ,
https://framework.scaledagile.com/safe-6-0-configurations

**W2. No SAFe work-item taxonomy — corrected.** The earlier draft said the card-type catalogue has
zero SAFe names. It is not empty: `seed/catalogue.json` (81 types) carries `architecture_epic`,
`development_feature_new`, `development_feature_update` and `research_spike`. The real gap is that
card types are tenant **templates**, not a hierarchy: there is no epic→feature→enabler link, no
portfolio or ART binding, and no typed row behind the template. Without an epic row the
build-measure-learn loop cannot be expressed.
→ https://framework.scaledagile.com/lean-portfolio-management-discipline/ ,
https://framework.scaledagile.com/product-development-flow-discipline/scaling-agile-requirements-competency

**W3. `capability` is a false friend — this actively misleads.**
`migrations/0020_capability.sql:16,34` defines `capability` as an **AI-agent capability**
(`capability_agent.model_ref`, `prompt_ref`), not a SAFe Capability. Anyone auditing conveyor
against SAFe's portfolio backlog reads that table and gets the wrong thing. This is the most
dangerous item in the report: a name collision that produces a false pass.

### Cadence — the time axis is MSP, not SAFe

**W4. Two unlinked time axes, and the governing one is not the SAFe one.**
`programme_tranche` is an ordinal `number int` with `entry_criteria`/`exit_criteria` JSON and a
state machine including `authorised` — an **MSP tranche**. `programme_cadence(kind='pi')` is the
SAFe PI. They are not joined: `programme_tranche` has no cadence link, and only `lesson_cadence`
and `programme_demo_credit` (`migrations/0056_cadence_tranche.sql`) hang off a cadence. A SAFe PI
is a fixed 8–12 week timebox; `programme_tranche` has no start, end or duration — only `review_at`.
**Nuance:** §8.3 deliberately says "a tranche is not a PI"; the two identities should stay
distinct. The defect is the missing timebox and the missing containment link, not the distinctness.
→ https://framework.scaledagile.com/product-development-flow-discipline/organizing-teams-and-arts-competency *(account required)*

**W5. PI planning is a job, not the ceremony.** `docs/SPEC_V2.md` §8.2 describes PI planning as a
`programme_cadence(kind='pi')` job that materialises draft cards from the backlog, ordered by WSJF,
subject to WIP limits, with a person approving the plan. The real event is a two-day planning
session producing a committed plan, PI objectives, a ROAM of risks and a confidence vote. Negative
search: no `pi_objective`, `roam` or `confidence_vote` anywhere in `migrations/` or `crates/`. The
scheduling half is built; the commitment half is not.

### Portfolio governance — absent entirely

**W6. No portfolio instruments.** `portfolio` is a container with key/name/status/owner/meta.
Missing: portfolio kanban, strategic themes, lean/value-stream budgets, investment horizons, epic
owner, EPG, portfolio-level OKRs/KPIs. SAFe LPM exists precisely to **fund value streams instead of
projects**; conveyor funds projects.
→ https://framework.scaledagile.com/lean-portfolio-management-discipline/ ,
https://framework.scaledagile.com/lean-portfolio-management-discipline/transitioning-to-value-stream-funding-competency

### Roles — MSP roles, not SAFe roles

**W7. No SAFe role is first-class data.** Roles are `job_key` rows seeded from JSON
(`seed/programme-definition.json` = sro, bcm, sponsoring_group, board — all MSP;
`seed/organisation.json` has generic product_owner, release_manager and architect). Absent: Release
Train Engineer, system architect, product management, business owner, epic owner, solution
management, LACE, SCM coach, scrum master, team coach.

### Measurement — governance-shaped, not flow-shaped

**W8. Flow measurement is partial — corrected.** The earlier draft said nothing measures delivery
flow. Flow **does** exist: `crates/actions/src/metrics/mod.rs:754` computes WIP, throughput, lead
time, cycle time and flow efficiency, and §7.5 names the family. The real gaps are velocity,
predictability / PI-objective attainment and team/ART rollups, which depend on W2/W5. (The
`Velocity` in `crates/walk-world/src/component.rs:73` is Bevy physics, not a metric.)
→ https://framework.scaledagile.com/measure-and-grow/ *(account required)*

### Missing disciplines

**W9. No continuous delivery pipeline / release on demand.** Absent from the hierarchy, the cadence
kinds and the §8.2 mapping. SAFe's team level rests on a CD pipeline and built-in quality.
→ https://framework.scaledagile.com/team-and-technical-agility-discipline/ *(account required)*

**W10. No architectural runway, and the TOGAF half is not joined to the SAFe half.** Conveyor has a
genuinely strong ADM capability (§8.1) but no architectural runway, no non-functional requirement as
a first-class row, and no enabler backlog for runway work. The two frameworks never meet in the
schema.
→ https://framework.scaledagile.com/team-and-technical-agility-discipline/implementing-the-architectural-runway-competency *(account required)*

**W11. Large Solution level entirely absent — and the repository never says so.** No solution
train, solution context, solution intent, supplier coordination or lean systems engineering. For a
single-value-stream software programme this is **correct scoping**; the weakness is that it is
unstated, so a reader cannot tell a deliberate exclusion from an oversight.
→ https://framework.scaledagile.com/large-solution-integration-and-delivery-discipline/ *(account required)*

### Meta-weaknesses — the ones that let the rest persist

**W12. No version pin and no conformance target.** At the baseline, zero hits for "SAFe 6",
"SAFe 6.0", "Scaled Agile" or `framework.scaledagile.com`; no statement of which SAFe the §8.2
mapping targets. This is why the drift above is invisible: no standard the code is measured against.
→ https://framework.scaledagile.com/safe-6-0-configurations

**W13. Gates are convention, not schema — with a nuance.** `approval(gate, kind, required_decisions)`
takes `gate` as **free text**, and `approval_policy` maps action → required|waived with
self-approval forbidden|allowed. §8.2 asserts "lean governance — gates at value boundaries, not per
card", but no SAFe value-boundary gate is enumerated in the schema, so a tenant can configure a gate
away. Nuance: making a gate waivable is a deliberate tenant control; the defect is that gate keys
are unenumerated free text, not that policy exists.

## Where conveyor is stricter than SAFe

A one-sided audit is not credible; this half is real.

- **WSJF is arithmetic.** `WsjfInputs{business_value, time_criticality, risk_reduction, job_size}`
  (`crates/domain/src/spine.rs:57-68`) are four typed integers; the score is computed on read and
  **never stored**, with an explicit rule that a model may draft the narrative but never the numbers.
  Most SAFe tooling does not do this.
- **"No demo, no credit" is enforced**, not aspirational — `programme_demo_credit` carries
  `UNIQUE (tenant_id, cadence_id, deliverable_id)` (`migrations/0056_cadence_tranche.sql:46`).
- **Traceability beats the standard.** `trace_link` is required at creation time for
  architecture-governed work; SAFe does not require this.
- **The §8.6 disclaimer is good practice** — claiming less than you built is more honest than the
  reverse.

## Recommendation

Two coherent options:

- **(A) Pin SAFe 6.0 and close the structural gaps.** The load-bearing minimum is W1 (value stream
  and ART levels), W2/W3 (work-item taxonomy and the AI `capability` disambiguation), W4 (link the
  tranche to its PIs and give the PI a timebox) and W12 (pin a version).
- **(B) Drop the SAFe framing.** Delete the §8.2 mapping and the "SAFe cadence" language, and say
  plainly that the delivery model is MSP + TOGAF with a timebox borrowed from scrum.

The owner chose **(A)** on 2026-12-05, with the Large Solution level stated as a deliberate
exclusion. D79 records the pin; issue #1595 delivers it as typed rows and a machine-checked claim.

## Verification (reproducible)

```bash
# Every level table the report says is absent: expect 0
grep -rciE "create table (if not exists )?(value_stream|art|solution|solution_train|team|epic|feature|enabler|initiative|pi_objective)\b" migrations/*.sql | grep -v ':0$' ; test $? -eq 1

# The commitment half: expect 0 hits
grep -rniE "pi_objective|roam|confidence_vote" migrations/ crates/ | wc -l | grep -qx 0

# The tranche has no cadence link and no duration
sed -n '232,252p' migrations/0044_plan_spine.sql

# The disclaimer is present
sed -n '1321,1327p' docs/SPEC_V2.md
```

At the baseline all four commands pass. After issue #1595 lands, the first two are expected to find
the new rows; the report is the before-measurement, not a live assertion.
