---
document: T20/statement-of-architecture-work
version: 1
status: draft
project: T20
category: statement-of-architecture-work
phase: A
plateau: PSA
owner: programme-architect
reviewer: SRO
review_date: 2026-12-07
---

# T20 — Statement of Architecture Work

> **Version 1 — 2026-12-07.** Initial Phase-A statement for T20, prepared with the T20 artefact
> pack. No live contract, Board decision, approval or compliance verdict is asserted here; those
> acts are **to record** by the delivery session. The live project row is
> `01a249bc-6380-7de8-bf09-8367397aa880`, `active`, `programme_stage = capability`, ADM phase G
> (measured); this statement records the Phase-A assignment that the delivery and its Phase-G
> review are read against.

## Assignment

The Architecture Board assigns the T20 project — "Org charts, the chain of command and RACI" — to
design and build the organisation's command structure under the owner's direction of 2026-11-30
(#1070): seats with a parent, an authority set and a holder; four org charts that are projections
of one position graph; a RACI surface over capability, department, programme, project and work
package; and an escalation computed from the chain instead of quoted in a charter. The assignment
is the Phase-A contract: it authorises the architecture work of
`docs/plans/T20-org-charts-and-chain-of-command.md`; it authorises no second role store, no chat,
no second frontend, no tenancy change and no backend surface outside that plan.

Unit state measured 2026-12-07 (`docs/plans/T20/evidence.md`): all seven units are merged on
`origin/main` — U1 #1130, U2 #1136, U3 #1141, U4 #1169, U5 #1182, U6 #1183, U7 #1194. Migrations
`0119`, `0121` and `0122` carry their ledger rows; application on the live Postgres is **to
record**.

## Scope

**In:** the six new tables and the `message` seat-addressing columns of plan §4 (the plan's §10.3
seven-table change); the `chain_of_command` recursive view; the authority resolver at `precheck`
(position → meta-role → compiled scope → refuse); the four chart projections from the one graph;
the RACI surface with exactly one `A`; structured collaboration, the computed work surface
(`position_queue`, `working_set`, `team_queue`) and recorded messaging; the `apps/web`
`/organisation/chart`, `/organisation/raci` and `/organisation/positions/:id` destinations and the
walk's Organisation routes.

**Out, deliberately:** `organisation_layer` (stays configuration inheritance); `membership.role`,
`tenant_role_scope` and `job_authority` (stay the principals and the defaults — a position refines,
never replaces); tenancy (a tenant remains the isolation boundary); the P0 engine decision and the
P6 walk primacy gate; any new decision store, chat or second frontend; any claim that a RACI letter
is a gate — only an `approval` row decides (plan §3, §11).

**Boundary rule:** a capability the server does not expose is an honest gate. A need for new
backend surface stops the unit and escalates; it is never added by T20.

## Architecture orientation

The T20 set runs ADM phases A→F across two plateaus, and its Phase-G review reads the result:

- **Phase A / PSA (this statement).** The assignment, the principles applied, the requirements, the
  stakeholder map, the driver/goal/objective and the solution concept — the inception standard of
  P0 §5 and the PSA artefacts of SPEC_V2 §8.1. The architecture's core is one `position` graph with
  four projections and one resolver at the gate, never four stored charts.
- **Phases B–D / typed artefacts.** The business service, data-entity and application/technology
  views of the same design, recorded as typed `architecture_artifact` rows and links in the T9
  repository.
- **Phases E–F / HLD.** The delivery contract states the build's acceptance against this
  assignment; the `D##` decision record in the architecture design carries each design decision.
- **Phase G / capability.** The compliance review records one verdict against the live delivery
  contract, and the evidence measures each contract clause.

The live record's ADM phase G and `programme_stage = capability` are the programme register's
stage. They do not assert that the Phase-A gate has been passed: this document and its register row
are the draft at A / PSA, and the delivery session records each later act as it happens.

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board | reviews this set; records one compliance level; approves the contract when the T9 repository is used — the decision and its delegation are to record |
| Sponsor / sponsoring group | owns the business case and the outcome; chairs the sponsoring group; accepts the closure recommendation |
| SRO | accepts the benefit and the acceptance evidence; reviews this statement; signs the project acceptance |
| programme-architect | owns the architecture set, the artefact register and the contract; never signs its own contract |
| programme-manager | owns the WBS, baseline, registers, the issue queue and the evidence; owns the closure review |
| PMO lead | owns change control and the project registers |
| business-analyst | owns the brief, the analysis inception and the BDD pack (user stories and acceptance criteria) |
| BCM | owns the benefit profile and the benefit realization measurement |
| delivery sessions (U1–U7) | own their unit's files, migrations and specs; a seam change stops and asks the parent's owner |
| platform / security | owns serving, identity, headers and secret hygiene |

## Deliverables

The live record declares 17 `expected_outputs`, in the record's order below, and one declared
closure output. Each maps to its pack document; "to record" items are live acts the delivery
session performs and are never asserted here.

| # | Output | Pack document | Register row |
|---|---|---|---|
| 1 | project-brief | `docs/plans/T20/project-brief.md` | T20-A0 |
| 2 | evidence | `docs/plans/T20/evidence.md` | T20-A1 |
| 3 | inception-analysis | `docs/plans/T20/inception-analysis.md` | T20-A2 |
| 4 | architecture-analysis | `docs/plans/T20/architecture-design.md` (analysis/PSA half) | T20-A3 |
| 5 | architecture-design | `docs/plans/T20/architecture-design.md` (PSA + HLD sets, `D##` record) | T20-A4 |
| 6 | architecture-artifact | live T9 `architecture_artifact` rows and links; entries drawn from `architecture-design.md` | T20-A5 |
| 7 | statement-of-architecture-work | this file; live contract and Board decision **to record** | T20-A6 |
| 8 | delivery-contract | `docs/plans/T20/delivery-contract.md`; live contract and Board decision **to record** | T20-A7 |
| 9 | compliance-review | `docs/plans/T20/compliance-review.md`; live verdict **to record** | T20-A8 |
| 10 | project-wbs | `docs/plans/T20/project-wbs-baseline-registers.md` (WBS section) | T20-A9 |
| 11 | project-baseline | `docs/plans/T20/project-wbs-baseline-registers.md` (baseline section) | T20-A10 |
| 12 | project-registers | `docs/plans/T20/project-wbs-baseline-registers.md` (registers) and `docs/plans/T20/artifact-register.md` | T20-A11 |
| 13 | change-control | `docs/plans/T20/project-wbs-baseline-registers.md` (change-control section) | T20-A12 |
| 14 | user-stories | `docs/plans/T20/bdd-pack.md` | T20-A13 |
| 15 | acceptance-criteria | `docs/plans/T20/bdd-pack.md` | T20-A14 |
| 16 | definition-of-ready | `docs/plans/T20/bdd-pack.md` | T20-A15 |
| 17 | definition-of-done | `docs/plans/T20/bdd-pack.md` | T20-A16 |
| — | closure-review (declared closure output, `meta.closure_outputs`) | `docs/plans/T20/closure-review.md` | T20-A17 |

Supporting documents outside the 17 categories: `docs/plans/T20/msp-profile.md` (the benefit
profile, P0 §6) and `docs/plans/T20/safe-epic.md` (features, enablers, WSJF inputs, PI). They carry
the standard's common metadata; if the project's output-standard class requires those categories,
the delivery session records the category and its publication, otherwise a determination.

## Acceptance

**Per unit (plan §9, with the plan §8 acceptance column).**

- **U1** — the migration is applied forward-only on real Postgres; a project seat parented to a
  work-package seat is `422 position_scope_violation`; a loop is `422 position_cycle`; a vacant
  seat cannot decide (`409 position_vacant`).
- **U2** — the refusal is proved through HTTP, not a unit call; a position grant withholds an
  action the meta-role allows and cannot add one (`409 authority_escalation_denied`); escalation
  lands on the lowest holder or refuses (`409 no_authority_in_chain`).
- **U3** — the three refusals are three separate scenarios: a second `A` is `409
  accountable_exists`; `R` alone is `422 responsible_required`; one holder as `R` and `A` is `422
  dual_control_same_holder`.
- **U4** — a note to a vacant seat is `409 position_vacant`; a note cannot move a card; a thread
  resolves into a card or an approval, never a decision; a consultation writes a `C` row or is
  refused.
- **U5** — each destination is proved with Playwright asserting empty, error, happy and one
  refusal; the chart's node is a URL.
- **U6** — registration and acceptance: `seed/programme.json` is unchanged by T20's own actions;
  T12 re-runs with the chart and names the accountable seat per benefit, recorded in the tranche
  review.
- **U7** — the sole-holder rule and `benefits.accountable_seat`: a tenant with exactly one active
  human member may carry the `R` and the `A` on two seats held by that member; one seat as both
  letters stays `422 dual_control_same_holder`; a benefit resolves to its accountable seat through
  the RACI `A` or the change chain's `approve` class; a vacant seat is `409 position_vacant`, none
  is `409 no_authority_in_chain`.

**Project gate (plan §1; live seed `gate`).** A programme and a project each render their chart
from the one graph; a seat resolves `accept` to the lowest ancestor holding it and refuses
`409 no_authority_in_chain` where none does; a second `A` on a subject is `409 accountable_exists`;
one seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with exactly one
active human member may carry the `R` and the `A` on two seats held by that member; a benefit
resolves to its accountable seat through the RACI `A` or the change chain's `approve` class; the
implementer of a work package cannot be the seat that accepts it; a lapsed delegation stops
resolving on its own date; a note to a vacant seat is `409 position_vacant`, and no note moves a
card.

**Phase-G compliance review.** Read against the live delivery contract, not this statement (#395):
one of the six verdicts, with the live verdict **to record**. Closure reads the evidence and the
contract and records the declared closure output (`closure-review`).

## Constraints and assumptions

**Constraints.**

- Migrations are forward-only: `0119`, `0121` and `0122` are recorded in the ledger and are never
  edited.
- Every new table is `ENABLE`/`FORCE ROW LEVEL SECURITY` with `tenant_isolation` on
  `app_current_tenant()`.
- No second role store: resolution order is position → meta-role default → compiled scope →
  refuse; no action takes a position id where it today takes a role.
- No new event kind: a position change is a governed write event; a note never decides.
- The seed row is frozen: `seed/programme.json` changes only by repository PR, never by a publish;
  T20's own actions must not change it.
- API routes stay unversioned; tenancy stays the isolation boundary; `organisation_layer`,
  `membership`/`tenant_role_scope` and `job_authority` are not modified.

**Assumptions.**

- T0, T1, T2, T9, T10, T19 and P0 are available as the plan's typed dependencies.
- `organisation_layer`'s five-nullable-FK scope shape (migration `0074`) is reusable for
  `position`.
- `message` can gain nullable seat-addressing columns without a new store.
- A seat is addressable when it has a holder or a binding; only a seat with neither is vacant.
- The four charts are projections of one graph; a stored chart is a defect, not a design choice.

## Contract

This document is the Phase-A Statement of Architecture Work. When the T9 repository is used,
`architecture.contracts_request` records it, `architecture.board_decide` records the Board's
decision with a published `delegation_ref`, and `architecture.contracts_approve` is performed by a
**distinct approver** — never the requester, never a claimed human. **Live record: to record** by
the delivery session; no contract id, board decision or approval is asserted in this draft. The
design gate and the Phase-G compliance review use the live delivery contract, not this SoAW.

## Versioning

The approved body is immutable. A scope change is a new version with a dated version note and its
change reference: the superseded version is never edited in place, and the change **re-opens the
Phase-A gate**. The Board re-reviews and, when the T9 repository is used, re-approves through a new
contract request and a new board decision. A change below this level is a decision against the
project baseline, recorded in the change-control output (T20-A12).

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md`
- Register: `docs/plans/T20/artifact-register.md`
- Brief: `docs/plans/T20/project-brief.md`; analysis: `docs/plans/T20/inception-analysis.md`
- Spec: `docs/SPEC_V2.md` §4.7 (amended at §4.2, §6.6, §6.7, §10.3–§10.5, §12, §15.1 D70–D76)
- Standard: `docs/plans/P0-programme-definition.md` §5; `docs/plans/T9-architecture-capability.md`
  §4.3–§4.5; #395
- Live record: `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880`
- Units (all merged, measured 2026-12-07): #1130, #1136, #1141, #1169, #1182, #1183, #1194
