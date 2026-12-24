---
document_id: "01a2759c-8b69-764c-974b-a5b6a5e0efa5"
version: 1
title: "Architecture design — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "architecture-design"
published_at: "2026-12-14T17:48:04.889273+00:00"
---

# Architecture design — T20 Org charts, the chain of command and RACI

## Context and boundary

T20 turns the organisation from a placement (industry → department → job) into a command structure: a seat with a parent, an authority set and a holder; two chains over one graph; four org charts as four projections of one read; a RACI surface over capability, department, programme, project and work package; structured collaboration, recorded messaging and three computed queues; and escalation resolved from the chain rather than quoted in a charter. Source: `docs/plans/T20/architecture-design.md` §"Context and boundary".

The boundary excludes a fifth unit, a second role store, a chart or queue table, a chat, a second decision store and a second frontend. `organisation_layer` stays configuration inheritance; `membership.role`, `tenant_role_scope` and `job_authority` stay the principals and defaults; tenancy stays the isolation boundary; a note never decides; the T19 approval row remains the only decision.

## Aggregates, tables and actions

- **Migrations.** `0119_organisation_position.sql` (`position`, `position_authority`, `position_delegation`, the line and change chains, `chain_of_command`); `0121_organisation_raci.sql` (`raci_assignment` with partial unique `uq_raci_accountable`); `0122_collaboration.sql` (`collaboration_request`, `message_thread`, `message` seat-addressing columns). Ledger rows 119, 121, 122 in `crates/store/src/migrate.rs`; forward-only; live Postgres apply **to record**.
- **Position shape.** `position(id, tenant_id, chain ∈ line|change, scope_kind, scope_id, job_id?, parent_position_id?, holder_user_id?, binding_id?, title, status, meta, version)` with exactly one typed scope FK, the five-nullable-FK pattern from `0074`, and `UNIQUE ... NULLS NOT DISTINCT`.
- **RLS.** Every new table is `ENABLE`/`FORCE ROW LEVEL SECURITY` with `tenant_isolation` on `app_current_tenant()`.
- **Views, not tables.** `chain_of_command`, `position_queue`, `working_set` and `team_queue` are recursive/join reads. The one membership predicate: a card belongs to seat `p` when `card.assignee_id = p.holder_user_id` or `card.job_binding_id = p.binding_id`; the lease is live while set and unexpired; the run is live while `queued|running|waiting_approval`.
- **Actions.** positions (`create|update|close|get|list|chart|chain|escalate_for|delegate|revoke_delegation`); authority (`grant|revoke|list|resolve`); raci (`assign|revoke|list|matrix`); collaboration (`request|answer|list`); messages (`open_thread|post|list|resolve`); queues (`position|working_set|team`). `positions.chart(scope_kind, scope_id)` returns graph and overlay in one read.
- **Data entities (live `Data entity catalog` id `01a26f72-0bd7-77b4-9286-610641b6805f`):** `position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread`, `message (extended)`, `chain_of_command (view)`, and the three computed queue reads.

## Decisions

| ID | Decision | Rationale |
|---|---|---|
| AD1 | One position graph, two chains (D70) | a second tree would drift |
| AD2 | The four charts are projections, not structures (D71) | no chart can disagree with another |
| AD3 | RACI names a position, exactly one `A` (D72) | a letter cannot escape the chain |
| AD4 | Position authority refines the meta-role, downward only (D73) | a seat may narrow, never widen |
| AD5 | Delegation is time-boxed and never moves the seat (D74) | no delegation lasts by neglect |
| AD6 | Messaging is recorded and never decides (D75) | a chat would be a second decision store |
| AD7 | Escalation is computed, not described (D76) | prose paths go stale |
| AD8 | No second role store, no fifth unit, no chat; `organisation_layer` untouched | the principal model stays the record |
| AD9 | The sole-holder exception is tenant-scoped and visible (D72, owner 2026-12-01) | a one-human tenant can run; a second human flips it visibly |

The portfolio `scope_kind` is design-only (owner, 2026-12-07): no migration; mechanics built by D78/U2–U16.

## Acceptance

The plan §1 gate in nine clauses: a programme and a project each render their chart from the one graph; a seat resolves `accept` to the lowest ancestor and refuses `409 no_authority_in_chain`; a second `A` is `409 accountable_exists`; one seat as both `R` and `A` is `422 dual_control_same_holder`, with the one-human-tenant exception on two seats; a benefit resolves through the RACI `A` or the change chain's `approve`; the implementer cannot be the accepting seat; a lapsed delegation stops resolving; a note to a vacant seat is `409 position_vacant`; no note moves a card. Per-unit gates are plan §8–§9.

## Architecture artefacts

Live approved rows in `/tmp/u3-live/data/architecture.json` (phase `a`, plateau `psa`):

| Artefact | Type | Live id |
|---|---|---|
| Command structure solution concept | diagram | `01a25c4c-6bc8-726a-97b5-b61a04d6fee3` |
| Command structure capability map | diagram | `01a25c4f-b1ca-7c89-9b89-19137b4afb59` |
| Drivers, goals and objectives | catalog | `01a26f71-d5a0-7ad5-8876-5dd3dc490795` |
| Requirements catalog | catalog | `01a26f71-f058-7ca5-a7fe-99e399a65382` |
| Stakeholder map | matrix | `01a26f71-b037-7e0a-8c57-783da95487b7` |
| Data entity catalog | catalog | `01a26f72-0bd7-77b4-9286-610641b6805f` |
| Technology standards | catalog | `01a26f72-260d-70ec-b15c-2f1d60bab911` |

Published as `T20 — Architecture artifact (the typed TOGAF set)` (`documents` id `01a223...` category `architecture-artifact`, published 2026-12-07). The superseded Solution concept and Business capability map rows are history. The `docs/architecture/t20/` manifest is present per the #1987 apply; its live manifest id is **to record** from the record.
