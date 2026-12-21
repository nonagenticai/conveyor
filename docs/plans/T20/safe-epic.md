---
document: T20/safe-epic
version: 1
status: draft
project: T20
category: epic
phase: F
plateau: HLD
owner: programme-manager
reviewer: SRO
review_date: 2026-12-07
---

# T20 — SAFe epic

## Epic

**Hypothesis.** If every seat is a `position` with a parent, an authority set and a holder, and the
four charts, the RACI assignment and the escalation path are all read from that one graph, then the
organisation gains a command structure it can compute — who may decide, where an escalation
resolves and which seat is accountable — so authority and accountability stop living in prose that
can drift from the seats actually held.

**Outcome.** The plan §1 T20 gate in nine clauses: a programme and a project each render their chart
from the one graph; a seat resolves `accept` to the lowest ancestor holding it or refuses
`409 no_authority_in_chain`; a second `A` is `409 accountable_exists`; one seat as both `R` and `A`
is `422 dual_control_same_holder`, with a sole-holder exception; a benefit resolves to its
accountable seat; the implementer cannot accept its own work package; a lapsed delegation stops
resolving; a note to a vacant seat is `409 position_vacant` and no note moves a card.

**Non-goals.** A second role store; a replacement of `job_authority`; a change to
`organisation_layer`, tenancy or the compiled role matrix; a chat; a second frontend; RACI letters
as gates. The full not-claimed list is plan §11, restated below.

## Live record and state

The live `development_projects` row is `01a249bc-6380-7de8-bf09-8367397aa880` — active, programme
`nonagentic`, programme stage `capability`, ADM phase G. The seed row `T20` names tranche 10 and
this project's plan. Measured 2026-12-07 (`docs/plans/T20/evidence.md`): all seven units are merged
on `origin/main` — U1 #1130 (PR #1133, 2026-12-01), U2 #1136 (PR #1164, 2026-12-01), U3 #1141
(PR #1150, 2026-12-01), U4 #1169 (PR #1294, 2026-12-02), U5 #1182 (PR #1323, 2026-12-03), U6 #1183
(PR #1353, 2026-12-03), U7 #1194 (PR #1309, 2026-12-02). The plan's §8 snapshot is superseded.

This epic is a supporting document outside the 17 expected outputs (artifact register);
it claims no live category, artefact id, review or approval.

## Features

| ID | Feature | Unit | Benefit hypothesis | Acceptance (plan §8) |
|---|---|---|---|---|
| F1 | Seats and the chain of command are one graph | U1 | If a seat carries scope, parent and holder in one table with two chains, then every chart is a projection of the same graph, so a chart cannot drift from the seats that exist | U1 — a project seat parented to a work-package seat is `422 position_scope_violation`; a loop is `422 position_cycle`; a vacant seat cannot decide (`409 position_vacant`) |
| F2 | Authority resolves at the gate; escalation is computed | U2 | If `precheck` resolves position grant → meta-role default → compiled scope and a grant can withhold but never add, then authority is seat-scoped without a second role store, and escalation is a walk of the chain, not a quoted list | U2 — a grant withholds an action the meta-role allows and cannot add one (`409 authority_escalation_denied`); escalation lands on the lowest holder or refuses |
| F3 | RACI: exactly one `A`, and `R ≠ A` | U3 | If RACI letters attach to seats with one partial unique index and an action refusal, then every subject names one accountable seat and separation of duties generalises from `implementer_id` | U3 — the second `A` is `409 accountable_exists`; `R` alone is `422 responsible_required`; one holder as both letters is `422 dual_control_same_holder` |
| F4 | The benefit's accountable seat and the sole-holder rule | U7 | If a benefit resolves through the RACI `A` or the change chain's `approve` class, then a benefit can name the seat that owns it while a tenant with one active human member stays operable | U7 — a benefit resolves via the `A` or the `approve` class; the sole-holder case carries both letters on two seats; a vacant seat is `409 position_vacant`, none is `409 no_authority_in_chain` |
| F5 | Structured collaboration and the three queues | U4 | If a note addresses a seat, a thread resolves into a card or an approval, and the queues are computed predicates over existing card rows, then collaboration informs the work without deciding it and a queue cannot disagree with the board | U4 — a note to a vacant seat is `409 position_vacant`; a thread never decides; a consultation writes a `C` row or is refused |
| F6 | The chart, RACI matrix and seat destinations | U5 | If the three destinations render from `positions.chart` in `apps/web` and the walk, then a person sees the chain, the authority and the resolved escalation where the work happens | U5 — each spec asserts empty, error, happy and one refusal; the chart's node is a URL |
| F7 | Registration and programme acceptance | U6 | If the project registers in the seed and T12 re-runs with the chart, then the acceptance names the accountable seat per benefit and the spec and programme cannot disagree | U6 — `seed/programme.json` is unchanged by T20's own actions; T12 re-runs with the chart and names the accountable seat per benefit |

## Enablers

| ID | Enabler | Serves |
|---|---|---|
| E1 | Migration `0119` applied — `position`, `position_authority`, `position_delegation`; the line and change chains; `chain_of_command` | F1, F2, F4 |
| E2 | Migration `0121` applied — `raci_assignment` and `uq_raci_accountable` (exactly one `A`) | F3, F4 |
| E3 | Migration `0122` applied in U4 — `collaboration_request`, `message_thread` and the `message` seat-addressing columns; forward-only, ledger row 122 recorded | F5 |
| E4 | The resolver at `precheck` — position grant → `job_authority` meta-role default → `Scope::granted_to` → refuse; a grant withholds, never adds | F2, F4, F7 |
| E5 | The computed queues — `position_queue`, `working_set`, `team_queue` as recursive reads, never stored | F5, F7 |

All three migrations carry their ledger rows in `crates/store/src/migrate.rs` (119, 121, 122);
application on the live Postgres is **to record** (`evidence.md`). No other migration is claimed
here.

## WSJF

The score is computed from four typed integer inputs; the score itself is never stored. The inputs
below are **estimated** from the plan for ranking, not measured: no live WSJF record asserts them,
and the ranking is re-taken when a delivery session records the inputs.

| Epic | Business value | Time criticality | Risk reduction | Job size | Computed (estimated) |
|---|---:|---:|---:|---:|---:|
| T20 — org charts, the chain of command and RACI | 8 | 5 | 8 | 8 | (8 + 5 + 8) / 8 = **2.6** |

- **Business value 8** — the chain of command is the substrate for benefit accountability (U7) and
  dual control (U3); it enables the value, it does not itself deliver revenue.
- **Time criticality 5** — no external date is named; the tranche-10 review and T12's acceptance
  consume U5 and U6, and all seven units have landed.
- **Risk reduction 8** — retires prose escalation, a second `A` on a subject and an implementer
  accepting its own work; plan §10 names the remaining drift classes.
- **Job size 8** — seven units, all now merged; U5's three routes across two frontends were the
  largest residual.

## PI objectives — tranche 10 PI

The seed names T20's tranche (10) and no programme-increment length; the PI cadence is **to record**
(SPEC §8.3 scopes a PI to the tranche and T10 supplies the cadence rows). The committed set is
taken at PI planning; the state column is the measured unit status, not a commitment or approval.

| ID | Objective | Unit | State (measured) | Demo evidence |
|---|---|---|---|---|
| PI-1 | A programme and a project each render their chart from one position graph | U1 | delivered (#1130) | `422 position_scope_violation`, `422 position_cycle`, `409 position_vacant` |
| PI-2 | Authority resolves down the chain; a grant withholds, never adds; escalation lands or refuses | U2 | delivered (#1136) | `409 authority_escalation_denied`; escalation lands or `409 no_authority_in_chain` |
| PI-3 | Exactly one `A` per subject; `R ≠ A`; both letters only through the sole-holder exception | U3 | delivered (#1141) | `409 accountable_exists`, `422 responsible_required`, `422 dual_control_same_holder` |
| PI-4 | Collaboration is structured; the queues are computed reads; no note moves a card | U4 | delivered (#1169, PR #1294) | `409 position_vacant`; a thread never decides; a consultation writes `C` or is refused |
| PI-5 | A benefit resolves to its accountable seat; the sole-holder rule holds | U7 | delivered (#1194, PR #1309) | plan §8 U7 scenarios |
| PI-6 | The chart, matrix and seat destinations render and refuse as specified | U5 | delivered (#1182, PR #1323) | Playwright: empty, error, happy, one refusal; the node is a URL |
| PI-7 | Registration and T12's acceptance name the accountable seat per benefit | U6 | delivered (#1183, PR #1353) | `seed/programme.json` unchanged by T20; T12 re-run recorded in the tranche review — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) |

## Acceptance

The gate is plan §1's nine clauses; the per-unit proof shape is plan §9 (U1's migration applied
forward-only on real Postgres; U2's refusal proved through HTTP; U3's three refusals as three
scenarios; U4's note cannot move a card; U5 proved with Playwright; U6 records T12's re-run in the
tranche review). The measured record (`evidence.md`) shows all seven units merged (#1130, #1136,
#1141, #1169, #1182, #1183, #1194); their per-unit evidence locations are in that register, while
the pass results remain to record. Nothing beyond that measured merge state is claimed.

## Dependencies

| Relation | Artefact | Why |
|---|---|---|
| depends-on (seed) | T0, T1, T2, T9, T10, T19, P0 | model and contracts, plan spine, decision ladder, artefact repository, cadence and benefit profiles, approval primitive, programme gate |
| related | T12 | the organisation-loop acceptance re-runs with the chart in place |
| delivered by | #1130 (U1), #1136 (U2), #1141 (U3), #1169 (U4), #1182 (U5), #1183 (U6), #1194 (U7) | all merged on `origin/main`, measured 2026-12-07 (`evidence.md`) |
| remaining (results, not units) | per-unit pass results, the live-Postgres apply, U2's HTTP proof and Playwright runs | still to record (`evidence.md`); the tranche-review copy is recorded — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) |

## Inspect & adapt

The retro reads what the gate makes observable — refusals by code
(`409 no_authority_in_chain`, `409 accountable_exists`, `422 dual_control_same_holder`), any chart
read outside `positions.chart`, any lapsed delegation that still resolves, and T12's
accountable-seat re-run — plus the PI's ROAM risks and confidence votes once recorded. Baselines
and targets are to record; this draft claims no measured result.

## Not claimed (plan §11)

- No change to `organisation_layer`, to tenancy, or to the compiled role matrix.
- No replacement of `job_authority`; a position grant is a refinement.
- No new decision store, no chat, no second frontend.
- No claim that RACI letters are gates: only an `approval` row decides.

Nor does this epic claim delivered results beyond the measured unit state above, WSJF inputs as
measured, a PI cadence the seed does not name, or any review, approval, artefact id or publication
not yet recorded.

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md` (§1 gate, §6 actions, §7 UI, §8 units,
  §9 acceptance, §10 risks, §11 not claimed)
- Brief: `docs/plans/T20/project-brief.md`
- Artefact register: `docs/plans/T20/artifact-register.md`
- Spec: `docs/SPEC_V2.md` §4.7, §4.2, §6.6, §6.7, §10.3–§10.5, §12 T20, §15.1 D70–D76; §8.3 PI
  planning
- Seed: `seed/programme.json` `T20` (tranche 10)
- Live row: `development_projects` `01a249bc-6380-7de8-bf09-8367397aa880`
- Owner direction: issue #1070 (2026-11-30)
