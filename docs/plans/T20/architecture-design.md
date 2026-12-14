---
document: T20/architecture-design
version: 1
status: draft
project: T20
category: architecture-design
artifact_kind: matrix-or-diagram
owner: programme-architect
reviewer: Architecture Board
review_date: 2026-12-07
phase: A–F
plateau: PSA + HLD
---

# T20 — Architecture design (PSA and HLD)

## Context and boundary

T20 turns the organisation from a **placement** (industry → department → job) into a **command
structure**: a seat with a parent, an authority set and a holder; two chains over one graph; four
org charts that are four projections of one read; a RACI assignment surface over capability,
department, programme, project and work package; structured collaboration, recorded messaging and
three computed queues; and an escalation that is resolved from the chain instead of quoted in a
charter. It wires one resolver into the action gate and resolves a benefit to its accountable seat.

It does **not** add a fifth unit, a second role store, a chart or queue table, a chat, a second
decision store or a second frontend. `organisation_layer` stays configuration inheritance;
`membership.role`, `tenant_role_scope` and `job_authority` stay the principals and defaults; tenancy
stays the isolation boundary; a note never decides. The T19 approval row remains the only decision,
and the walk client remains a consumer of the same reads and actions.

This is a tailored ADM set for a software delivery slice; it is a document set now and imports as
typed `architecture_artifact` rows when the T9 repository is used. Every artefact carries the
standard's common metadata: title, status, version, owner, reviewer, review date, purpose,
stakeholders, scope, related project and its published document; links use
`derivation | realization | reuse | dependency`.

Migrations `0119_organisation_position.sql` (positions), `0121_organisation_raci.sql` (RACI) and
`0122_collaboration.sql` (collaboration) carry their ledger rows (`crates/store/src/migrate.rs`:
119, 121, 122) and are forward-only; application on the live Postgres is **to record**
(`docs/plans/T20/evidence.md`). The plan's §8 delivery snapshot (2026-11-30) is superseded by the
measured merge state in `evidence.md`: all seven units are merged.

## Architecture artefacts

| ID | Artefact | Type | Phase / plateau | Version | Owner | Reviewer | Review date | Status |
|---|---|---|---|---|---|---|---|---|
| A1 | Principles applied | catalog | A / PSA | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| A2 | Requirements catalog | catalog | A / PSA | 1 | business-analyst | programme-architect | 2026-12-07 | draft |
| A3 | Stakeholder map | matrix | A / PSA | 1 | business-analyst | SRO | 2026-12-07 | draft |
| A4 | Solution concept | diagram | A / PSA | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| B1 | Action family and read-model matrix | matrix | B / HLD | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| C1 | Data entity catalog | catalog | C / HLD | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| C2 | Authority resolver matrix | matrix | C / HLD | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| C3 | Conceptual data diagram | diagram | C / HLD | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| C4 | Invariant enforcement matrix | matrix | C / HLD | 1 | programme-architect | Architecture Board | 2026-12-07 | draft |
| D1 | Technology view | catalog | D / HLD | 1 | platform lead | Architecture Board | 2026-12-07 | draft |
| F1 | Migration and unit traceability | diagram | F / HLD | 1 | programme-manager | SRO | 2026-12-07 | draft |

The published document is this file for every row; the typed repository rows derive from it and
were created and approved in the record on 2026-12-07 (the `approve-*.md`, `artifact-*.md` and
`document-*.md` receipts under `docs/evidence/t20/gov/`):
`01a25031-4050-7675-8617-fde9cf974863` Drivers, goals and objectives;
`01a25031-a276-7687-b3a0-c0ca52f1de96` Requirements catalog;
`01a25031-ca55-7cf3-b474-c57522374436` Solution concept;
`01a25031-00d1-7a2b-8ad4-4703fd7156c5` Stakeholder map;
`01a25034-d3c5-7b7d-bd0e-b6331fd116b7` Business capability map;
`01a25034-e2d0-7740-9f2e-85a75831a7a5` Data entity catalog;
`01a25034-f203-76fa-bdaf-31380cda2858` Technology standards. The record's later rework
superseded the Solution concept and the Business capability map with their approved replacements
`01a25c4c-6bc8-726a-97b5-b61a04d6fee3` Command structure solution concept and
`01a25c4f-b1ca-7c89-9b89-19137b4afb59` Command structure capability map. On 2026-12-13 the five
approved Document packages were re-versioned (supersede → attach the T20 set document → approve;
the receipt is `docs/evidence/rework/artefacts/2026-12-13-packages.md`), so the live approved
replacements are `01a26f71-d5a0-7ad5-8876-5dd3dc490795` Drivers, goals and objectives,
`01a26f71-f058-7ca5-a7fe-99e399a65382` Requirements catalog,
`01a26f71-b037-7e0a-8c57-783da95487b7` Stakeholder map,
`01a26f72-0bd7-77b4-9286-610641b6805f` Data entity catalog and
`01a26f72-260d-70ec-b15c-2f1d60bab911` Technology standards. Those five and the two
command-structure rows are the live approved set; the superseded originals above are history. All
seven originals were status `approved` at their creation;
the Solution concept and Business capability map link the composed document
`01a25037-b0b2-73e5-a452-c0f871c6a97f` (T20 — Architecture artifact (the typed TOGAF set)), and the
rest publish through this file. The Architecture Board's sitting on 2026-12-07 remains the
governance review, and this document claims no Board approval. The local pack is
`docs/architecture/t20/` — the manifest, the A/PSA and B/HLD models and the two bindings; the
model-artefacts apply names the register keys from the record. On 2026-12-09 that apply
(conveyor#1987) superseded the two diagram rows and re-created them model-backed: the current
approved heads are `01a25c4c-6bc8-726a-97b5-b61a04d6fee3` (T20 — Command structure solution
concept) and `01a25c4f-b1ca-7c89-9b89-19137b4afb59` (T20 — Command structure capability map), each
carrying its drawn-object entries (25 and 8) in place of the former 13 and 7 prose entries. The
superseded rows and the intermediate versions remain in the record as history, not as current
claims. Plan §12's precondition — the live project row does not exist — is superseded by the live
row `01a249bc-6380-7de8-bf09-8367397aa880`.

## Aggregates, tables and actions

### Project Start Architecture (Phase A)

### A1 — Principles applied (catalog)

| ID | Principle | Rationale | Implication |
|---|---|---|---|
| P1 | **One graph, many projections** | four chart structures drift; one graph cannot disagree with itself | a seat is a row; the chart, chain, queues and escalation are reads over the same rows; no chart, queue or metric table |
| P2 | **Refine the role store; never replace it** | a second role store makes the effective permission ambiguous | `membership.role`, `tenant_role_scope` and `job_authority` stay the principals and defaults; `position_authority` withholds within them, never adds (`409 authority_escalation_denied`) |
| P3 | **The chain resolves authority** | authority must be computable from the record, not quoted | the gate resolves position grant (or live delegation) → meta-role default → compiled scope → refuse; escalation is the lowest ancestor holding the class or `409 no_authority_in_chain` |
| P4 | **Separation of duties is between seats** | conflicting responsibility must be structurally visible, not a convention | exactly one `A` per subject; at least one `R`; one seat never both (`422 dual_control_same_holder`), with the tenant-scoped sole-holder exception |
| P5 | **Computed, not quoted or stored** | derived state cannot drift from the work it describes | escalation, the accountable seat, the queues and the charts are reads; a delegation expires on its own `ends_at`; a note never decides |

### A2 — Requirements catalog (typed)

| ID | Type | Requirement | Source |
|---|---|---|---|
| R1 | condition | A position is a seat, not a person: one command parent, `chain ∈ line\|change`, six scope kinds today; D78 adds `portfolio` as a seventh (design only — no migration; built by D78/U2-U16) | §4.7, D70, D78 |
| R2 | constraint | A parent is in the same chain at the same or a broader scope (`422 position_scope_violation`); a loop is `422 position_cycle` | §4.7, D70 |
| R3 | condition | The line chain is tenant → department → job; the change chain is portfolio → programme → project → work package, the tenant seat rooting it until portfolio seats exist (D78 — design only, no migration; built by D78/U2-U16) | §4.7, D78 |
| R4 | condition | Whole-organisation, programme, project and work-package charts are one read; line seats holding a RACI letter over the scope are overlaid | §4.7, D71 |
| R5 | constraint | Exactly one `A` per subject (`409 accountable_exists`); at least one `R` (`422 responsible_required`) | §4.7, D72 |
| R6 | constraint | One seat is never both `A` and `R` (`422 dual_control_same_holder`); two seats held by one person only when the tenant has exactly one active human member | §4.7, D72 |
| R7 | constraint | A position grant withholds, never adds, to the meta-role default (`409 authority_escalation_denied`) | §4.7, D73 |
| R8 | condition | A vacant seat keeps its authority and loses its vote (`409 position_vacant`); it may not decide or be addressed | §4.7 |
| R9 | constraint | Escalation resolves to the lowest ancestor holding the class, or `409 no_authority_in_chain` naming the class and the root | §4.7, D76 |
| R10 | constraint | A delegation is time-boxed (`ends_at` mandatory); a lapsed row is ignored by the resolver, never swept | §4.7, D74 |
| R11 | constraint | A note never moves a card; a thread resolves into a card or an approval, never a decision store | §4.7, D75 |
| R12 | condition | A handoff is still a card; consultation, review and co-assignment are structured requests; a consultation writes a `C` row | §4.7, §6.6 rule 1 |
| R13 | condition | The three queues are computed over `card`, `run` and `lease`; no stored surface | §4.7 |
| R14 | condition | A benefit resolves to the `A` over its governing subject, else the change chain's lowest `approve` seat; vacant `409 position_vacant`, none `409 no_authority_in_chain` | §4.7, plan §8 U7 |
| R15 | delta | `development_project.implementer_id` becomes the project-scoped `R ≠ A` instance and carries the sole-holder exception | §5.4, §9.3, D72 |
| R16 | assumption | `meeting_attendance.delegated_from` is the delegation vocabulary; T20 reuses it | plan §2 |
| R17 | constraint | T20 touches neither `organisation_layer`, tenancy, the compiled role matrix, nor the four units | plan §3, §11 |

### A3 — Stakeholder map (matrix)

| Stakeholder | Concern | Influence | Interest | Engagement |
|---|---|---|---|---|
| Owner / sponsoring group | the command structure is auditable; a benefit names an accountable seat | high | high | approves the tranche; owner of D70–D76 |
| Programme manager | every programme and project renders its chart from the one graph | high | high | reads `positions.chart`; assigns RACI letters |
| Department / line seat holder | standing authority survives every project | high | high | holds line seats; grants and withholds |
| Delivery seat / job binding | queue truth; escalation is bounded and computed | high | high | reads the three queues; escalates up the chain |
| Verification / security seat | `R ≠ A`; the implementer cannot accept their own work | high | medium | holds `A` or `R` as the subject requires |
| Benefit owner / BCM | the benefit resolves to an accountable seat, not a name | medium | high | reads `benefits.accountable_seat` |
| Implementer | excluded from the accepting `A` when the tenant has two or more humans | high | medium | subject of the refusal; sole-holder exception |
| Console and walk user | honest empty, denied and refusal states | medium | medium | `apps/web` and walk destinations |
| Architecture Board | the set is reviewed; approval is not claimed here | high | low | reviews this document |

### A4 — Solution concept (diagram)

```
position (a seat, at most one parent)                 chain ∈ line | change
  ├─ scope: tenant | department | programme | project | work_package | capability
  ├─* position_authority(action, decision_class, allowed, max_effect)
  │     └─* position_delegation(to_user, class, starts_at, ends_at)  — lapses, never swept
  ├─* raci_assignment(subject_kind, subject_id, letter, position_id) — one A per subject
  ├─* collaboration_request(from_seat, to_seat, kind, subject, card_id)
  └─* message_thread(subject card|approval) → message(from_seat, to_seat, intent, thread_id)

chain_of_command(position_id, ancestor_id, depth)      ← the one ancestry read (recursive)
card.assignee_id = holder_user_id ∨ card.job_binding_id = binding_id
    → position_queue | working_set | team_queue        (computed; no table)
position grant / live delegation → meta-role default → compiled scope → refuse   (precheck)
lowest ancestor holding the class → escalation | 409 no_authority_in_chain
RACI A over project (else programme) → benefit accountable seat | else chain `approve`
approval → the only decision; a note and a RACI letter are never one
```

### Logical architecture (Phase C)

### C1 — Data entity catalog

Seven table-shaped stores carry the surface: six new tables plus the extended `message` (S06). The
`chain_of_command` view is the one ancestry read; `position_queue`, `working_set` and `team_queue`
are pure joins and are never stored.

| Entity | Key content | Relationships and constraints |
|---|---|---|
| `position` | tenant, `chain`, `scope_kind`, five typed scope FKs today (a sixth, `portfolio_id`, is design only under D78 — no migration), `job_id?`, `parent_position_id?`, `holder_user_id?`, `binding_id?`, `title`, `status ∈ open\|active\|closed`, `meta`, `version` | CHECK exactly one scope FK matches the kind (tenant seat: none); self-parent CHECK; unique `(tenant, chain, scope_kind, five FKs, job_id, parent)` `NULLS NOT DISTINCT`; RLS `FORCE` |
| `position_authority` | `position_id`, `action`, `decision_class`, `allowed`, `max_effect`, `updated_by`, `updated_at` | PK `(position_id, action, decision_class)`; action-shape CHECK; `allowed=false` is a withholding row |
| `position_delegation` | position, from/to user, `authority_class`, `starts_at`, `ends_at`, `revoked_at` | CHECK `ends_at > starts_at`; live index `WHERE revoked_at IS NULL` |
| `raci_assignment` | tenant, `subject_kind ∈ capability\|department\|programme\|project\|work_package`, `subject_id`, `letter ∈ R\|A\|C\|I`, `position_id`, `meta`, `version` | partial unique `uq_raci_accountable` `WHERE letter = 'A'`; unique `uq_raci_cell (tenant, subject, position, letter)`; RLS `FORCE` |
| `collaboration_request` | `kind ∈ consultation\|review\|handoff\|co_assignment`, from/to seat, subject kind/id, `verdict`, `card_id` | handoff names its card (CHECK); one verdict per request; both seats NOT NULL |
| `message_thread` | subject `card\|approval` + id, `position_id`, `status ∈ open\|resolved\|closed`, `resolution_kind ∈ card\|approval`, `resolution_id`, `resolved_by_position_id`, `resolved_at` | the CHECK on subject kind is the schema's whole part of "a decision store cannot occupy a thread" |
| `message` (S06, extended) | nullable `from_position_id`, `to_position_id`, `thread_id`, `intent ∈ inform\|ask\|answer\|notify` | `thread_id` is the sole message→thread membership; free refs stay in `meta`; delivery rows are unchanged |

`raci_assignment.subject_id` and `collaboration_request.subject_id` cannot be foreign keys: the
subject table depends on `subject_kind` (a polymorphic pair). An FK bypasses RLS, so the store
resolves the subject in the caller's tenant and checks that a work package names a `wbs_node` row of
kind `work_package`.

### C2 — The scope rule, the parent rule and the five nullable FKs

**Scope rule.** A position copies `organisation_layer`'s proven shape (migration `0074`): five
nullable foreign keys — `department_id`, `programme_id`, `project_id`, `work_package_id`,
`capability_id` — and a CHECK that exactly one is non-null and matches `scope_kind`. A tenant seat
has all five null. A work-package seat cannot silently name a programme, and a tenant seat has no
scope row at all. The work-package FK can only guarantee a `wbs_node`; the store checks the kind.

**Parent rule.** A seat has at most one command edge (`parent_position_id`) or none at a chain
root. The schema refuses only a self-parent; the store enforces the two cross-row rules: the parent
is in the same chain at the same or a broader scope (`422 position_scope_violation`) and the edge
does not close a loop (`422 position_cycle`). Both are joins over rows, so neither is a CHECK.

**Chain roots.** The tenant-scoped seat roots both chains today. The programme seat is the change
chain's first child, and the line chain then descends through departments to job seats.

**Portfolio scope (D78 design change; owner, 2026-12-07).** D78 (2026-12-02) makes the portfolio
a first-class row holding programmes and solo projects (`portfolio_id` on `programme` and
`project`; a solo project has `portfolio_id` and no `programme_id`), so the tenant row is no
longer the portfolio. `portfolio` joins the `scope_kind` vocabulary for seats and bindings that
must resolve at portfolio level, with a sixth nullable `portfolio_id` FK and the same
exactly-one-kind CHECK when it is built; the change chain beneath the tenant seat then becomes
portfolio → programme → project → work package. The portfolio-root resolution is: a benefit or
decision with no programme/project subject resolves through the portfolio's members, with the
change chain's `approve` class standing as the default until a portfolio-scoped seat exists. This
is **design only — no migration; the portfolio mechanics are built by their own units
(D78/U2-U16)**. Until those units land, the built state is the one above: the tenant seat roots
both chains and the programme seat is the change chain's first child.

**Uniqueness.** `uq_position` uses `NULLS NOT DISTINCT` so two identical root seats collide instead
of every all-null parent being treated as different.

**Tenant safety.** Every new table is `ENABLE`/`FORCE ROW LEVEL SECURITY` with `tenant_isolation`
on `app_current_tenant()`. The view is `security_invoker = true` and carries the tenant predicate
inside the recursion, so a join cannot cross tenants. A foreign scope id is refused in the store as
well as by the FK, because an FK bypasses RLS.

### C3 — The authority resolver at precheck

The gate gains one resolution step before the existing scope check, at `precheck`
(`crates/actions/src/invoke.rs`):

1. resolve the caller's **active seat** at the action's target scope; no seat → the gate falls
   through to the existing checks, so a principal with no position is not regressed;
2. `position_decision_grant_tx`: a position grant or a live delegation. A vacant seat used as the
   deciding seat is `409 position_vacant`; a withholding row is `403 authority_withheld`; a grant
   whose `max_effect` ranks below the action's declared effect is `403 authority_withheld`; no row
   → continue;
3. the seat's job **meta-role default** (`job_authority`);
4. the compiled `Scope::granted_to`;
5. refuse.

The invoke gate asks for the action's declared effect (`read | write | spend | destructive`);
`positions.escalate_for` and `benefits.accountable_seat` take a caller-named domain class (for
example `approve`). A grant written at a domain class governs that class's escalations; it does not
fire the invoke gate. `authority.grant` checks the meta-role at write time: a grant that would add
to it is `409 authority_escalation_denied`, because a position refines downward only (D73).
`authority.resolve` reports `granted | withheld | none`, `via ∈ position | delegation`, and the
`max_effect` ceiling when one is set.

`positions.escalate_for(position, decision_class)` walks `chain_of_command` for the lowest ancestor
holding the class, honours a live delegation and ignores a lapsed one; when none holds it the
refusal is `409 no_authority_in_chain` naming the class and the chain's root.

`development_project.implementer_id` is reframed as the project-scoped instance of `R ≠ A`: the
action that sets it checks `raci_assignment` where a subject has one, the column stays for rows
written before T20, and the sole-holder exception applies to it as it does to the general rule.

### C4 — The RACI surface and its refusals

`raci.assign | revoke | list | matrix` operate on the five subject kinds. A row names a **position**,
never a user, so a letter cannot escape the chain; the position names its holder.

- **Exactly one `A` per subject.** The partial unique index
  `uq_raci_accountable (tenant_id, subject_kind, subject_id) WHERE letter = 'A'` **is** D72's rule;
  a second seat's `A` is `409 accountable_exists`. The same seat re-assigning its own letter is the
  same cell (a replay), not a second accountable.
- **`R` is anchored to its `A`.** An `R` whose subject has no accountable is
  `422 responsible_required` — the plan's "R alone". A revoke is free: a subject may be unstaffed,
  and `raci.matrix` reports the resulting incompleteness rather than refusing the revoke.
- **One seat never wears both letters**, in any tenant: assigning `A` where the same seat holds
  `R`, or `R` where the same seat holds `A`, is `422 dual_control_same_holder`.
- **Holder-level separation is tenant-scoped.** In a tenant with two or more active human members,
  a holder cannot carry the `A` where the same holder carries the `R` on the subject, and the
  project's implementer cannot be its accepting `A`. A tenant with exactly one active human member
  may carry the `R` and the `A` on two different seats that member occupies — the sole-holder
  exception (owner, 2026-12-01; D72). `raci.matrix` returns `sole_holder`, so a subject that flips
  to incomplete when a second human joins is visible rather than silently accepted.
- **A `C` is a consultation, an `I` a notification.** Neither is a gate; only an `approval` row
  decides. `collaboration.request` of kind `consultation` writes the addressee's `C` row in the
  same transaction; a subject outside the RACI surface refuses the request by name and the whole
  call rolls back.
- **Vacancy.** A seat is addressable when it has a holder **or** a binding; vacant is
  `holder_user_id IS NULL AND binding_id IS NULL`. A vacant seat cannot decide
  (`409 position_vacant`) and cannot be addressed by a note or a consultation; a benefit resolved to
  a vacant seat is `409 position_vacant`.

### C5 — Collaboration, messaging and the three queues

Three layers, one rule: only an `approval` decides.

| Layer | Store | The rule |
|---|---|---|
| structured | `collaboration_request(kind, from_position_id, to_position_id, subject, verdict, card_id)` | a handoff is still a card (CHECK); one verdict per request; the addressee must hold its seat (`409 position_vacant`); a consultation writes a `C` row |
| shared work surface | **computed, no table** — `position_queue`, `working_set`, `team_queue` over `card`, `run` and `lease` | the surface is derived, so it cannot disagree with the work |
| messaging | `message_thread` + `message` | the thread's subject is a card or an approval; `resolution_kind` is `card \| approval`; a note never moves a card; `thread_id` is the sole membership; `meta` carries free refs |

**The queue predicate** (SPEC_V2 §4.7). A card belongs to seat `p` when
`card.assignee_id = p.holder_user_id` or `card.job_binding_id = p.binding_id`; its project is
`board.project_id`; its lease is live while `lease_token` is set and `lease_expires_at > now()`; its
run is live while `status ∈ queued | running | waiting_approval`. `position_queue` is that predicate
for one seat; `working_set` adds "leased or live run"; `team_queue` applies it to the
`chain_of_command` descendants of a seat and unions cards whose `board.project_id` has an `R` or an
`A` held by a descendant seat. Archived cards and `done`/`archive` lists are excluded by default,
and `team_queue` excludes vacant seats by default. Ordering is
`due_at NULLS LAST, board.position, list.position, card.position, card.id`; `working_set` leads with
`lease_expires_at`, `team_queue` with `depth`. A thread spends the same run budget as the work it
discusses.

### C6 — The four chart projections

The **whole-organisation** chart composes the two roots. The **programme**, **project** and
**work-package** charts are the same graph filtered at that scope, with the line seats that hold a
RACI letter over the scope overlaid on it. `positions.chart(scope_kind, scope_id)` returns the graph
and the overlay in one read — the four charts are one action because they are one graph. No chart is
authored, and a chart with no seat at its scope says so rather than showing an empty frame.
`positions.chain` returns the `chain_of_command` path; `positions.escalate_for` returns the resolved
seat per decision class. The destination is one route with a scope switcher; a route per scope would
let the projections diverge (D71).

### High-Level Design (Phases B–D)

### B1 — Action families and their contracts

Every action is one `ActionSpec` declaration → HTTP + MCP + OpenAPI + generated client. There is no
new event kind: a position, authority, RACI or collaboration change is an ordinary governed write
(`event`/`audit_event`), and a note is not an event.

| Family | Actions | Effect / scope | Writes or reads | Contract and refusal |
|---|---|---|---|---|
| positions | `positions.create\|update\|close\|get\|list\|chart\|chain\|escalate_for\|delegate\|revoke_delegation` | write / `organisation:write` for create, update, close, delegate, revoke; read / `organisation:read` for get, list, chart, chain, escalate_for | `position`, `position_delegation`; reads the graph and chain | create/update validate chain, parent and scope (`422 position_scope_violation`, `422 position_cycle`); update carries `If-Match`; `escalate_for` is the lowest holder or `409 no_authority_in_chain`; delegation carries a mandatory window |
| authority | `authority.grant\|revoke\|list\|resolve` | write / `organisation:write`; read / `organisation:read` | `position_authority` | a grant above the meta-role is `409 authority_escalation_denied`; `resolve` returns `granted \| withheld \| none`, `via`, `max_effect` |
| raci | `raci.assign\|revoke\|list\|matrix` | write / `organisation:write`; read / `organisation:read` | `raci_assignment` | `409 accountable_exists`, `422 responsible_required`, `422 dual_control_same_holder`; `matrix` reports `sole_holder` |
| collaboration | `collaboration.request\|answer\|list` | write / `organisation:write`; read / `organisation:read` | `collaboration_request`, and a `C` row for a consultation | addressee must hold its seat (`409 position_vacant`); one verdict; a handoff names a card |
| messages | `messages.open_thread\|post\|list\|resolve` | write / `organisation:write`; read / `organisation:read` | `message_thread`, `message` | a note to a vacant seat is `409 position_vacant`; a thread's subject is a card or an approval; `resolve` names a card or an approval, never a decision |
| queues | `queues.position\|working_set\|team` | read / `organisation:read` | none; computed over card, run and lease | the predicate and ordering of C5; no stored surface |
| benefits | `benefits.accountable_seat` | read / `portfolio:read` | none; `raci_assignment` + `chain_of_command` | `via ∈ raci \| chain`; vacant `409 position_vacant`; none `409 no_authority_in_chain` |

### B2 — Read models

| Read | Shape | Source | Rule |
|---|---|---|---|
| `chain_of_command` | `(position_id, ancestor_id, depth)` | recursive view over `parent_position_id` | `security_invoker`; tenant predicate inside the recursion |
| `positions.chart` | graph + RACI overlay at one scope | `position` + `raci_assignment` | one read; four projections; no stored chart |
| `positions.chain` | path from the root to the seat | `chain_of_command` | the ancestry read only |
| `position_queue` / `working_set` / `team_queue` | ordered card rows | `card`, `board`, `list`, `lease`, `run`, chain descendants | computed; orderings and exclusions per C5 |
| `raci.matrix` | subject rows × position cells + `sole_holder` | `raci_assignment` + `position` + the active human count | completeness is derived, never stored |
| `authority.resolve` | `granted \| withheld \| none`, `via`, `max_effect` | `position_decision_grant_tx` | position grant or live delegation |
| `benefits.accountable_seat` | seat, `via ∈ raci \| chain`, `depth` | `raci_assignment`, `chain_of_command` | the `A` over project (else programme), else the lowest `approve` seat; a member with no programme resolves through the portfolio's members (D78 — design only, no migration) |
| `collaboration.list` / `messages.list` | recorded requests and threads | the two tables | lists page via `next_cursor` (§10.5.5) |

### B3 — The `/organisation` destinations and the `/design/` studio

`/organisation` keeps its V1 job catalogue and binding surface. T20 adds three V2 routes in
`apps/web`:

- **`/organisation/chart`** — one destination with a scope switcher (whole organisation, programme,
  project, work package), because the four charts are one read. The chart is a DOM tree: a node is a
  button, its ancestors and their authority sit in a list beside it, and a node is a URL. No
  capability exists only in the drawing.
- **`/organisation/raci`** — the assignment matrix: a row is a subject of §4.7, a cell is a
  position, and a second `A` on a subject is refused in the form with the server's own
  `409 accountable_exists`. `sole_holder` is shown, so the exception is visible.
- **`/organisation/positions/:id`** — one seat: its chain, its delegated authorities with their
  expiry, and the resolved escalation per decision class, so the escalation path is linkable.

Each destination is a contract, not a page (§10.5.2): route, screen module, read path, write path,
permission scope per control, empty/partial/error/denied states, and a Playwright spec asserting
empty, error, happy and one refusal. The V2 coverage record reads the §10.5 route table,
`apps/web/src/app.rs` and the spec; a destination counts only when both the route and its spec
exist. No production screen renders a fixture.

**The `/design/` studio.** `/design/` is the public programme site and the reviewed design reference,
served from the same image; `studio.html` is evidence of intent, never the implementation of a
destination. T20 adds no page there as an implementation, adds no fixture, and does not make the
pack a second frontend. A studio page may illustrate the chart or the matrix; the app route and its
spec remain the acceptance. The V2 coverage row for these destinations is **to record** when the
specs land.

The walk's Organisation destination (`GEMBA-WALK-SPEC.md`) carries the same three routes; a seat is
a **view preset**, never a privilege. The walk adds no table, action, event or port, renders the
same honest states and no fixture, and is measured by `scripts/build-walk-coverage.py`;
`apps/web` remains normative until the owner accepts the parity gate (D65, D67).

### D1 — Technology view

PostgreSQL 19 with `ENABLE`/`FORCE ROW LEVEL SECURITY` and `tenant_isolation` on every new table;
the `security_invoker` recursive view; the existing Rust action registry and its one `ActionSpec` →
HTTP + MCP + OpenAPI + generated client; the existing Leptos CSR/WASM console on the same binary
and port; the walk client over the same read routes and action registry. No Redis, no new port, no
hosted model, no graph or chat service, no second frontend, no stored chart, queue or metric.

### F1 — Migration and delivery diagram

```
0119 position, position_authority, position_delegation, chain_of_command      (U1)
  └→ precheck resolver, positions.escalate_for, implementer_id reframe       (U2)
       └→ 0121 raci_assignment, raci.matrix                                  (U3)
            └→ 0122 collaboration_request, message_thread, message ext,
                 three queues                                                (U4)
                 ├→ U7 sole-holder rule, benefits.accountable_seat
                 └→ U5 /organisation destinations + walk routes
                      └→ U6 registration and acceptance (T12 re-run)
```

The order is also the build order: `0119` must land before any resolver; `0121` before any chart's
RACI overlay; `0122` before the note and queue surfaces; U7 landed before U5 because U5 renders the
sole-holder mode and the accountable seat; U6 closed the sequence. Each unit is one issue and one PR
(plan §8).

## Data and behaviour invariants

| # | Invariant | Enforcing layer | Failure |
|---|---|---|---|
| 1 | One command parent or none; never self | FK `position_parent_fk`; CHECK `position_not_its_own_parent`; store cycle check | `422 position_cycle`; constraint violation |
| 2 | Parent in the same chain at the same or a broader scope | store (cross-row join) | `422 position_scope_violation` |
| 3 | Exactly one scope FK matching `scope_kind`; tenant seat none (a sixth, `portfolio_id`, joins the set when D78's portfolio seats are built — design only, no migration) | CHECK `position_scope` + five FKs today; store validates the target and the work-package kind | constraint violation; store refusal |
| 4 | No duplicate seat | unique `uq_position` `NULLS NOT DISTINCT` | unique violation |
| 5 | Tenant isolation | RLS `FORCE` + `tenant_isolation`; `security_invoker` view | row invisible; store refuses a foreign subject |
| 6 | Vacant = no holder and no binding; vacant loses the vote | store/action | `409 position_vacant` |
| 7 | Grant withholds, never adds | action `authority.grant`; resolver order | `409 authority_escalation_denied` |
| 8 | Delegation is time-boxed; lapsed rows are ignored | CHECK `ends_at > starts_at`; resolver predicate | no resolution; no sweep |
| 9 | Exactly one `A` per subject | partial unique index `uq_raci_accountable` | `409 accountable_exists` |
| 10 | `R` is anchored to its `A` | store join on the subject | `422 responsible_required` |
| 11 | One seat never both letters; holder-level separation in a multi-human tenant | store (advisory lock per subject + joins) | `422 dual_control_same_holder` |
| 12 | Sole-holder exception only with exactly one active human member, on two seats | store's active-human count; `raci.matrix` reports `sole_holder` | refusal above; visible state |
| 13 | RACI names a position, never a user | FK `raci_assignment_position_fk`; action input | FK violation |
| 14 | A handoff names its card | CHECK `collaboration_request_handoff_card` | constraint violation |
| 15 | A note never decides | CHECK on thread subject `card\|approval` and resolution kind | constraint violation; action refusal |
| 16 | Queues and charts are computed | no table; read joins over card/run/lease and the graph | cannot diverge by construction |
| 17 | Escalation is computed | `chain_of_command` recursion | `409 no_authority_in_chain` |
| 18 | Benefit accountable seat resolves through RACI or the chain | action/store resolution | `409 position_vacant`; `409 no_authority_in_chain` |
| 19 | The implementer cannot be the accepting seat | the existing gate check; RACI `A` check where a subject has assignments | the existing separation refusal; sole-holder exception |
| 20 | No new event kind | governed write writes `event`/`audit_event`; a note is not an event | — |
| 21 | A benefit or decision with no programme/project subject resolves through the portfolio's members; the change chain's `approve` class is the default until a portfolio-scoped seat exists (D78) | design only — no migration; built by D78/U2-U16 | — (not enforced until built) |

## Traceability to the plan's units

| Unit | Design elements | Unit acceptance (plan §8) | State (measured) |
|---|---|---|---|
| **U1** | `0119`: `position`, `position_authority`, `position_delegation`, the two chains, `chain_of_command`; C2 scope and parent rules | a project seat parented to a work-package seat is `422 position_scope_violation`; a loop is `422 position_cycle`; a vacant seat cannot decide (`409 position_vacant`) | delivered (#1130), per plan §8 |
| **U2** | C3 resolver at `precheck`; `positions.escalate_for`; `implementer_id` reframed | a position grant withholds an action the meta-role allows and cannot add one (`409 authority_escalation_denied`); escalation lands on the lowest holder or refuses | delivered (#1136), per plan §8 |
| **U3** | `0121`: `raci_assignment`, `raci.matrix`; C4 refusals | second `A` is `409 accountable_exists`; `R` alone is `422 responsible_required`; one holder as `R` and `A` is `422 dual_control_same_holder` | delivered (#1141), per plan §8 |
| **U4** | `0122`: `collaboration_request`, `message_thread`, the `message` seat columns; the three queues; C5 | a note to a vacant seat is `409 position_vacant`; a thread resolves into a card or an approval and never a decision; a consultation writes a `C` row or is refused | delivered (#1169, PR #1294), per the measured record in `evidence.md` |
| **U5** | B3 destinations; the chart, RACI and seat screens; walk Organisation routes | each spec asserts empty, error, happy and one refusal; the chart's node is a URL | delivered (#1182, PR #1323), per the measured record in `evidence.md` |
| **U6** | registration and acceptance; the seed row and §12 stay in one unit | `seed/programme.json` unchanged by T20's own actions; T12 re-runs and names the accountable seat per benefit | delivered (#1183, PR #1353), per the measured record in `evidence.md` |
| **U7** | C4 sole-holder rule; `benefits.accountable_seat` | exactly one active human member may wear two seats as `R` and `A`; one seat as both letters stays `422 dual_control_same_holder`; a benefit resolves via the RACI `A` or the chain's `approve` class; vacant `409 position_vacant`, none `409 no_authority_in_chain` | delivered (#1194, PR #1309), per the measured record in `evidence.md` |

Tree note: this worktree contains `crates/actions/src/collaboration.rs`,
`crates/store/src/collaboration.rs` and `migrations/0122_collaboration.sql`. That is a tree fact,
not a delivery, CI or deployment claim; unit state is re-verified against GitHub before it is cited.

## Artefact links

| From | Kind | To | Evidence |
|---|---|---|---|
| A1 principles | derivation | A4 solution concept | P1–P5 shape the graph and the reads |
| A2 requirements | derivation | C1–C5 | each requirement maps to a table, a refusal or a read |
| A4 solution concept | realization | C1 data entities, B1 actions | the diagram names them |
| A3 stakeholders | dependency | B1 action families | each seat's concern uses the family |
| C4 invariants | realization | D1 technology view | PostgreSQL constraints, indexes, RLS and the action layer |
| F1 migration | dependency | U1–U7 | the build order |
| D70–D76 | derivation | A1, A4 | the owner decisions the set records |
| T19 `meeting_attendance.delegated_from` | reuse | C1 `position_delegation` | the delegation vocabulary is reused |
| T19 `approval` | reuse | C5 messaging | only an approval decides |
| T10 `programme`, `project`, `benefit` | reuse | C1/C6, `benefits.accountable_seat` | the chain and benefit subjects are existing rows |

## Decisions

| ID | Decision | Rationale | Where it shows |
|---|---|---|---|
| AD1 | One position graph, two chains (D70) | a second tree would drift; the line and change chains share one shape | `position`, `chain`, the parent rule, `chain_of_command` |
| AD2 | The four org charts are projections, not structures (D71) | no chart can disagree with another | `positions.chart`, one route with a scope switcher |
| AD3 | RACI names a position, with exactly one `A` (D72) | a letter cannot escape the chain; conflicting responsibility is visible | `raci_assignment`, `uq_raci_accountable`, the three refusals |
| AD4 | Position authority refines the meta-role default, downward only (D73) | a seat may narrow authority, never widen it | `authority.grant`, the resolver order |
| AD5 | Delegation is time-boxed and never moves the seat (D74) | no delegation can be forgotten into permanence | `ends_at`, the ignored lapsed row, no sweep |
| AD6 | Messaging is recorded and never decides (D75) | a chat would become a second decision store | `message_thread`, the subject and resolution CHECKs |
| AD7 | The escalation path is computed, not described (D76) | prose paths go stale and differ from the record | `chain_of_command`, `escalate_for`, `409 no_authority_in_chain` |
| AD8 | No second role store, no fifth unit, no chat; `organisation_layer` untouched | the four units and the principal model stay the record | the boundary in Context; the resolver's refinement order |
| AD9 | The sole-holder exception is tenant-scoped and visible (owner, 2026-12-01; D72) | a one-human tenant must be able to run; a second human must flip the subject visibly | `raci.matrix.sole_holder`; the implementer pin carries the same exception |

## Acceptance

The delivery design gate: T20 is an ordinary delivery project under the P0 brief and the T9
capability. The set above is the PSA/HLD evidence; a deviation (a stored chart, a second role store,
a queue table, a message that decides, an escalation quoted in prose) is a change request, never a
silent fork. The compliance review records one level against the statement of architecture work when
the project closes.

The acceptance itself is the plan §1 gate: a programme and a project each render their chart from
the one graph; a seat resolves `accept` to the lowest ancestor holding it and refuses
`409 no_authority_in_chain` where none does; a second `A` on a subject is `409 accountable_exists`;
one seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with exactly one
active human member may carry the `R` and the `A` on two seats held by that member; a benefit
resolves to its accountable seat through the RACI `A` or the change chain's `approve` class; the
implementer of a work package cannot be the seat that accepts it; a lapsed delegation stops
resolving on its own date; a note to a vacant seat is `409 position_vacant`, and no note moves a
card. The per-unit gates are plan §8–§9.

The live T20 project row (`01a249bc-6380-7de8-bf09-8367397aa880`), the seven typed
`architecture_artifact` rows named above and the V2 coverage row (`scripts/v2-slice-artefacts.json`
`T20`) are recorded, with their receipts under `docs/evidence/t20/gov/` (2026-12-07). No Board
approval is claimed by this document.

## Review and links

- Review date: 2026-12-07 (Architecture Board sitting, tranche 10)
- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md`
- Spec: `docs/SPEC_V2.md` §4.7, §4.2, §6.6, §6.7, §10.3–§10.5, §12 T20, §15.1 D70–D76
- Migrations: `migrations/0119_organisation_position.sql`,
  `migrations/0121_organisation_raci.sql`, `migrations/0122_collaboration.sql` (U4; ledger row 122
  recorded)
- Actions: `crates/actions/src/positions.rs`, `authority.rs`, `raci.rs`, `collaboration.rs`; the
  gate at `crates/actions/src/invoke.rs` (`precheck`)
- Store: `crates/store/src/positions.rs`, `raci.rs`, `collaboration.rs`, `spine.rs`
- UI: `apps/web/src/app.rs` (`/organisation/chart`, `/organisation/raci`,
  `/organisation/positions/:id`), `apps/web/src/screens/org_chart.rs`
- Walk: `docs/design/GEMBA-WALK-SPEC.md` (Organisation destination)
- Template: `docs/plans/T19/architecture-design.md`
