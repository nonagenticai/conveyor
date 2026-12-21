---
document: T20/msp-profile
version: 1
status: draft
project: T20
category: benefit-profile
owner: BCM
reviewer: SRO
review_date: 2026-12-07
phase: Preliminary
plateau: definition
---

# T20 — MSP profile

## 1. Business case addendum

**Why now.** The organisation is a **placement**, not a command structure (measured 2026-11-30,
`main@831e63929`, plan §2): `department(id, parent_id)` is a tree with no seats in it;
`job_binding` has no scope and no parent; position-scoped authority, RACI and a seat-level
`R ≠ A` rule do not exist; escalation is prose in a charter and a hardcoded list in SPEC §6.6.
The chain of work — programme → project → work package → card → run — exists; the chain of
command does not. Until a seat can be resolved, a benefit cannot name the seat accountable for
it, an escalation cannot compute to a holder, and a delegation cannot lapse on its own date.

**Options.**

| Option | What it buys | What it costs |
|---|---|---|
| Do nothing — role matrix and prose escalation | the compiled role defaults | no accountable seat per benefit, no computed escalation, no typed delegation; R20 unmitigated |
| A stored org chart / second role store | a picture of the organisation | a structure that can disagree with the work, and a second role store; rejected by SPEC §4.7 and plan §3 |
| **Typed position graph (T20)** | seats, grants, RACI, computed escalation and queues, all read from one graph | six new tables and seat-addressing columns on `message`; three migrations (`0119`, `0121`, `0122`); six action families; three `apps/web` and walk destinations |

**Cost and effort.** One delivered slice set, U1–U7: all seven units are merged on `origin/main` —
U1 #1130 (PR #1133, 2026-12-01), U2 #1136 (PR #1164, 2026-12-01), U3 #1141 (PR #1150, 2026-12-01),
U4 #1169 (PR #1294, 2026-12-02), U5 #1182 (PR #1323, 2026-12-03), U6 #1183 (PR #1353, 2026-12-03),
U7 #1194 (PR #1309, 2026-12-02) (measured in `docs/plans/T20/evidence.md`). The ongoing cost is the
seats' operation: holders or bindings on live chains, RACI letters on
capability, department, programme, project and work package, and dated delegations. The change
is an operating practice, not a new runtime.

**Investment appraisal.** The benefit is measured by the instruments in §2, not by the
capability's existence. B7's baseline is recorded `not measured` in the seed (the approval row
is the current record), and T20's own instruments are unmeasured until position and RACI rows
exist. An unmeasured baseline is reported `unmeasured`, never zero; the target for T20's
accountable-seat contribution is the SRO's to set at the tranche review.

## 2. Benefit profile B7

The seed records B7 as *Deliberated cross-department decisions*, category `programme benefit`,
owner BCM, `project_key` `T19`; B7's recorded benefit links name T19, T19F and T20. T20 does not
add a benefit: it supplies the instrument by which the programme's benefits — B7 among them — are
attributed, through `benefits.accountable_seat`, which resolves a benefit to its accountable
seat through the RACI `A` or the change chain's `approve` class. The T20→B7 link row is
**recorded** in `seed/programme-definition.json` and in the live record; this profile claims no
benefit measurement.

| Group | Fields |
|---|---|
| Identification and purpose | **reference** B7 · **description** Deliberated cross-department decisions (seed) · **category** programme benefit · **objectives** accountability for every claimed benefit resolves to a seat; escalation is computed from the chain, not quoted (decision ladder: rule → laya → generation → human) · **observable outcome** a benefit resolves to its accountable seat through the RACI `A` or the change chain's `approve` class; escalation to a decision class lands on the lowest ancestor holding it or refuses `409 no_authority_in_chain` |
| Performance | **KPIs** accountable-seat resolution rate (benefits resolved ÷ benefits claimed), vacant-seat rate on live chains, escalation resolution and refusal counts, dual-control refusals (`409 accountable_exists`, `422 dual_control_same_holder`), delegation-lapse handling · **baseline** `unmeasured — no position or RACI rows exist before T20` (measured 2026-11-30, plan §2: `grep -rn "raci" migrations/ crates/` → zero; no seat table); B7's seed baseline remains `not measured` · **target** no new target is claimed here: B7's recorded tranche-4 target (seed) stands as recorded, and T20's accountable-seat target is the SRO's to set at the tranche review after the first measured cycle · **measurement method** read-time aggregates over `position`, `position_authority`, `position_delegation`, `raci_assignment` and the `benefits.accountable_seat` resolution; a metric reads rows and writes nothing · **financial value** not expressed |
| Cost | the T20 build (U1–U7) and the business change: holders and bindings take seats, departments staff the chart, RACI letters are assigned and reviewed, every delegation carries an end date, and the chart replaces prose escalation as the answer |
| Conditions | **capabilities required** T0 organisation spine, T1 plan spine and registers, T2 decision ladder and policy, T9 `governance_body`, T10 benefit profiles, T19 approval primitive; **outcomes that must already exist** `app_user`, `job_binding`, `job_authority`, `development_project.implementer_id`, `card`, `programme_cadence`; **changes to operating practice** accountability is read from seats, not quoted; escalation is computed from the chain; a note never decides and a thread never decides; a delegation without an end date is refused |
| Uncertainty and dependencies | **risks** R20 (org-chart theatre, §4) and the plan §10 risks: a second role store, charts built as stored structures, messaging becoming a chat, seed/§12 drift, a forgotten delegation; **dependencies outside the programme** none beyond the tenant holding its seats; T12's acceptance re-runs with the chart in place and names the accountable seat per benefit it claims |
| Responsibility and attribution | **who realizes it** the programme architect and the delivery team; **benefit owner** BCM (the seed's B7 owner); **operational area** programme management, architecture and project management — the areas whose decisions and benefits the seats attribute |

The profile is approved only when the BCM and SRO accept it and the baseline is measured while
the placement-only practice is still observable. Until then the profile is `draft`, the benefit
is reported unmeasured and no approval is claimed.

## 3. Benefits map

| Field | Value |
|---|---|
| output_ref | T20 position graph and `benefits.accountable_seat` |
| capability_ref | an accountable seat resolves per benefit through the RACI `A` or the change chain's `approve` class |
| operational_outcome | every claimed benefit names its accountable seat; escalation to a decision class computes to a holder or refuses |
| benefit | B7 |
| strategic_objective | decision ladder (rule → laya → generation → human) |

The edge is one path: T20's output enables the capability; the capability produces the
operational outcome; the outcome is valued as B7 and contributes to the ladder objective. The
baseline is `unmeasured` — no seat rows exist before delivery (plan §2); the target is the
SRO's at the tranche review. A slip in T20 puts the accountable-seat attribution of every
claimed benefit at risk; a tenant that never seats its chart is an operational-outcome risk,
not a T20 build failure. The seed's B7 links name T19, T19F and T20; the T20 link is
**recorded** in `seed/programme-definition.json` and in the live record.

The seed row carries benefit B7 with the §3 `output_ref`, `capability_ref`, `operational_outcome`
and `strategic_objective`. The live `benefit_link` edge `01a297a1-0b10-7bd8-8fc6-832ec75682c4`
records benefit B7 with the §3 `capability_ref`, `operational_outcome` and `strategic_objective`,
and `output_ref` `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` — T20's WBS work-package node "Deliver
T20's org charts, chain of command and RACI" (the `benefits.link` action requires the output level
to resolve to a `wbs_node` of a project in the programme, `crates/store/src/spine.rs:3515-3545`).

## 4. Risk R20 — org-chart theatre

R20 is recorded in T19's profile in its meeting form; this profile records its T20 form.

| Field | Value |
|---|---|
| Cause | a chart drawn once and left decorative; seats never held or bound; authority still answered by the meta-role default; escalation still quoted from a charter; a delegation with no date |
| Event | the chart exists but does not command — position rows sit beside a resolver and a RACI surface nobody reads |
| Effect | no benefit can name its accountable seat; B7's decision record has no owner; the programme pays for a graph that changes no decision |
| Owner | programme manager (operational), BCM (benefit) |
| Appetite | low; the plan's controls are the mitigation, not a tolerance |
| Mitigation | the plan §10 controls: the resolver reads position → meta-role default → compiled scope in that order, and no action takes a position id where it today takes a role; `positions.chart` is the only chart read and every chart is a projection of the graph; a note carries no assignment and moves no card; the seed row and SPEC §12 are written in the same unit and the seed has its own test; `ends_at` is mandatory and the resolver ignores a lapsed row. The gate's refusals (`409 no_authority_in_chain`, `409 accountable_exists`, `422 dual_control_same_holder`, `409 position_vacant`) make the theatre observable in the action ledger |
| Review date | 2026-12-07 (profile review) and the tranche-10 review |

## 5. Stakeholder profiles

Roles only; no individual is named.

| Stakeholder | Concerns / sensitivities | Importance | Influence | Interest | Exposure | Support | Engagement target |
|---|---|---|---|---|---|---|---|
| Owner / sponsoring group | a commanded organisation and a named accountable seat per benefit | high | high | high | high | support | holds the ultimate seat; decides the tranche review |
| SRO | the benefit profile, the R20 posture and the tranche record | high | high | high | medium | support | approves this profile; sets the target at the review |
| Programme manager | tranche 10's record, U1–U7 delivery and R20 operation | high | high | high | high | support | accountable for the seats' operation |
| Programme architect / Architecture Board | the §4.7 contract, model-backed artefacts and phase-G compliance | high | high | medium | medium | support | design gate and compliance review |
| BCM | accountable-seat resolution and measurement; no target invented | high | medium | high | high | support | benefit owner; reports the baseline and the delta |
| Department heads | their departments' seats, authority and computed queues | high | medium | high | high | support | staff the chart with held or bound seats |
| Seat holders and job holders | their resolved authority, delegations and queues | high | medium | high | high | support | hold or bind the seats; accept dated delegations |
| Delivery teams and agent holders | `working_set` and `team_queue`; the card path unchanged | medium | medium | high | medium | support | work the queues; a note never moves a card |
| T12 acceptance | the organisation loop re-runs with the chart in place | high | medium | medium | medium | support | acceptance evidence names the accountable seat per benefit |
| PMO lead | registers, change control and the review calendar | medium | medium | medium | low | support | records the tranche placement and the review |

## 6. Tranche authorisation

T20 is recorded under **tranche 10** — `seed/programme.json` `T20.meta.tranche` = 10. The live
row `01a249bc-6380-7de8-bf09-8367397aa880` is `active`, programme stage `capability`, ADM
phase G. The programme definition's tranche-10 row (`seed/programme-definition.json`) lists
S12 and T5 and does not yet name T20; recording T20's membership there is **to record** by the
programme office — this profile claims no change to the tranche row. Its exit is the SPEC §12
T20 gate with the U1–U7 evidence of plan §8–§9. The tranche-10 review's evidence is the B7
baseline (unmeasured at entry), the R20 posture, the accountability instruments from the
delivered units and the blueprint alignment from the architecture design. The review decides
continue, pause or stop; a re-baseline goes through change control, never through the review.

## 7. Transition and measurement

The old practice is placement plus prose escalation; the baseline is measured while it is still
observable (plan §2, measured 2026-11-30 at `main@831e63929`: no seat table, zero RACI rows,
escalation prose only). T20 enacts the new practice: create the seats, hold or bind them,
grant authority downward, assign RACI letters, compute escalation and the three queues.
Post-transition the BCM measures the instruments of §2, reports the delta against the
placement-only baseline and keeps measuring until the realization plan names who continues
after programme closure. The BCM is the benefit owner; the programme manager is accountable
for the seats' operation.

## 8. Links

- Brief: `docs/plans/T20/project-brief.md`
- Register: `docs/plans/T20/artifact-register.md`
- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md`
- Architecture: `docs/plans/T20/architecture-design.md`
- Seed: `seed/programme.json` (`T20`, tranche 10, the 17 expected outputs);
  `seed/programme-definition.json` (B7 and the tranche rows)
- Live row: `development_projects` `01a249bc-6380-7de8-bf09-8367397aa880`
- Owner direction: issue #1070 (2026-11-30)
- Spec: `docs/SPEC_V2.md` §4.7, §4.2, §6.6, §6.7, §10.3–§10.5, §12 T20, §15.1 D70–D76; P0 §6
