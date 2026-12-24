---
document_id: "01a2759c-bfc1-7050-b8c3-dadbc557c9c3"
version: 1
title: "Statement of architecture work — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:48:16.923877+00:00"
---

# Statement of architecture work — T20 Org charts, the chain of command and RACI

## Assignment

The Architecture Board assigns the T20 project — "Org charts, the chain of command and RACI" — to design and build the organisation's command structure under the owner's direction of 2026-11-30 (#1070): seats with a parent, an authority set and a holder; four org charts that are projections of one position graph; a RACI surface over capability, department, programme, project and work package; and an escalation computed from the chain instead of quoted in a charter. The assignment authorises the architecture work of `docs/plans/T20-org-charts-and-chain-of-command.md` and no second role store, no chat, no second frontend, no tenancy change and no backend surface outside that plan.

Unit state measured 2026-12-07 (`docs/plans/T20/evidence.md`): all seven units are merged on `origin/main` — U1 #1130, U2 #1136, U3 #1141, U4 #1169, U5 #1182, U6 #1183, U7 #1194. Migrations `0119`, `0121`, `0122` carry ledger rows; live-Postgres application is to record.

## Scope

**In:** the six new tables and the `message` seat-addressing columns (the plan's §10.3 seven-table change); the `chain_of_command` recursive view; the authority resolver at `precheck` (position → meta-role → compiled scope → refuse); the four chart projections from one graph; the RACI surface with exactly one `A`; structured collaboration, the computed work surface (`position_queue`, `working_set`, `team_queue`) and recorded messaging; the three `apps/web` destinations and the walk's Organisation routes.

**Out, deliberately:** `organisation_layer` (stays configuration inheritance); `membership.role`, `tenant_role_scope` and `job_authority` (stay principals and defaults — a position refines, never replaces); tenancy; the P0 engine decision and P6 primacy gate; any new decision store, chat or second frontend; any claim that a RACI letter is a gate — only an `approval` row decides (plan §3, §11). Boundary rule: a capability the server does not expose is an honest gate; a need for new backend surface stops the unit and escalates.

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board | reviews the set; records one compliance level; approves the contract when the T9 repository is used — decision and delegation to record |
| Sponsor / sponsoring group | owns the business case and outcome; accepts the closure recommendation |
| SRO | accepts the benefit and acceptance evidence; reviews this statement; signs project acceptance |
| programme-architect | owns the architecture set, artefact register and contract; never signs its own contract |
| programme-manager | owns the WBS, baseline, registers, issue queue and evidence; owns the closure review |
| PMO lead | owns change control and the project registers |
| business-analyst | owns the brief, analysis inception and BDD pack |
| BCM | owns the benefit profile and realisation measurement |
| delivery sessions (U1–U7) | own their unit's files, migrations and specs; a seam change stops and asks the parent's owner |
| platform / security | owns serving, identity, headers and secret hygiene |

## Acceptance criteria

Per unit (plan §8–§9): U1 migration applied forward-only on real Postgres, `422 position_scope_violation`, `422 position_cycle`, `409 position_vacant`; U2 refusal proved through HTTP, `409 authority_escalation_denied`, `409 no_authority_in_chain`; U3 three separate refusal scenarios (`409 accountable_exists`, `422 responsible_required`, `422 dual_control_same_holder`); U4 a note to a vacant seat `409 position_vacant`, a note cannot move a card, a thread resolves into a card or an approval, a consultation writes a `C` row; U5 each destination proved with Playwright asserting empty, error, happy and one refusal; U6 the seed is unchanged by T20's actions and T12's re-run is recorded in the tranche review; U7 the sole-holder exception, the one-seat refusal, and benefit resolution via RACI `A` or change-chain `approve`, with `409 position_vacant` and `409 no_authority_in_chain`.

The live record's ADM phase G and `programme_stage=capability` are the programme register's stage; they do not assert that the Phase-A gate has passed. This document and its register row are the draft at A/PSA.

## Contract

This is the Phase-A Statement of Architecture Work (register T20-A6). When the T9 repository is used, `architecture.contracts_request` records it, `architecture.board_decide` records the Board's decision with a published `delegation_ref`, and `architecture.contracts_approve` is performed by a **distinct approver** — never the requester, never a claimed human. **Live record: to record**; no contract id, Board decision or approval is asserted in this draft. The design gate and the Phase-G compliance review use the live delivery contract (`docs/plans/T20/delivery-contract.md`), not this SoAW. The approved body is immutable: a scope change is a new version with a dated note and change reference, and re-opens the Phase-A gate.
