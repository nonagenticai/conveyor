---
document: T20/inception-analysis
version: 1
status: draft
project: T20
category: inception-analysis
owner: business-analyst
reviewer: programme-architect
review_date: 2026-12-07
phase: Preliminary
plateau: definition
---

# T20 — Inception analysis

## Business outcome

The organisation today is a **placement**: an industry holds departments, a department holds jobs, and a job binding says what a job may do. Nothing says who a seat reports to, what it may decide beyond its meta-role default, where an escalation lands, or who is accountable for a subject. T20 turns the placement into a **command structure**: seats with one command parent in a line or change chain, an authority set that refines the meta-role downward, four org charts that are four projections of one graph, a RACI assignment surface over capability, department, programme, project and work package, and an escalation computed from the chain instead of quoted in a charter.

The value is fourfold. A decision records the **seat**, not only the user, so accountability survives a change of holder. Escalation becomes computable and auditable rather than a prose convention that can point at a seat holding nothing. Separation of duties becomes one rule over seats, of which `development_project.implementer_id` is the project-scoped instance, instead of a single special-case column. And a benefit names its accountable seat by the same rule that governs authority, so the benefits register and the organisation chart cannot drift apart.

The plan's gate restates this as acceptance: a programme and a project each render their chart from the one graph; a seat resolves `accept` to the lowest ancestor holding it and refuses `409 no_authority_in_chain` where none does; a second `A` on a subject is `409 accountable_exists` and one seat as both `R` and `A` is `422 dual_control_same_holder`; a benefit resolves to its accountable seat through the RACI `A` or the change chain's `approve` class; a lapsed delegation stops resolving on its own date; and a note to a vacant seat is `409 position_vacant` while no note moves a card.

## Current state

Measured by the plan at `main@831e63929` on 2026-11-30. This inception was read-only and did not re-measure the tree; the live schema and migration ledger are **to record** in the architecture design.

| Part | State | Evidence |
|---|---|---|
| Reporting line | ABSENT | `department(id, parent_id)` is a department tree with no seats in it (`migrations/0001_platform.sql:60`); `job_binding` has no scope and no parent (`migrations/0040_organisation.sql:162`); no product hit for `report_to`, `chain_of_command` or `org_chart` under `crates/` |
| Position-scoped authority | ABSENT | `job_authority(tenant_id, meta_role, action, allowed)` is keyed on a role kind (`migrations/0095_job_authority.sql:23`); the gate is `Scope::granted_to` (`crates/actions/src/spec.rs:548`), reached from `precheck` (`crates/actions/src/invoke.rs:1120`) |
| RACI | ABSENT | `grep -rn "raci" migrations/ crates/` returns zero |
| Separation of duties | ONE COLUMN | `development_project.implementer_id` refuses the implementer its own review, merge or deploy gate (§5.4, §9.3) — `migrations/0068_development_project.sql:46` |
| Escalation | PROSE ONLY | §6.6 rule 6 hardcodes "parent WBS owner, then the PM, then the programme"; `charter.escalation path` is free text (§4.2) |
| Scope chain | EXISTS | `programme` → `project.programme_id` → `wbs_node(kind='work_package')` → `card` → `run` (`migrations/0002_domain.sql`, `0044_plan_spine.sql`, `0097_work_package_card.sql`) |
| Delegation vocabulary | ONE PRECEDENT | `meeting_attendance.delegated_from`, to be reused rather than re-invented |
| UI | ABSENT | `/organisation` lists jobs; there is no chart and no RACI (`docs/design/GEMBA-WALK-SPEC.md:75`) |
| Delivery state | MERGED | The plan's §8 snapshot (2026-11-30) is superseded by the measured merge state in `docs/plans/T20/evidence.md`: all seven units are merged on `origin/main` — U1 #1130 (PR #1133, 2026-12-01), U2 #1136 (PR #1164, 2026-12-01), U3 #1141 (PR #1150, 2026-12-01), U4 #1169 (PR #1294, 2026-12-02), U5 #1182 (PR #1323, 2026-12-03), U6 #1183 (PR #1353, 2026-12-03), U7 #1194 (PR #1309, 2026-12-02); per-unit pass results remain **to record** |

Assessed honestly, the starting state is better than the table's "absent" column suggests and narrower than a rewrite. The primitives T20 composes **already exist**: the change scope chain, the card and run, the approval and its decision rows, the job binding, the meeting attendance row. What is missing is the **edge** (a seat's parent), the **refinement** (an authority set below the meta-role), the **assignment surface** (RACI) and the **read** (charts and queues). That is why the plan can be incremental: it adds one graph and four derived reads over rows that already carry the work.

Two measured facts bound the design. First, separation of duties exists in exactly one column and is enforced inside the development-project gates; any general rule must treat that column as an instance, not as a legacy exception to be deleted, because rows written before T20 carry only the column. Second, escalation exists in two places — the hardcoded §6.6 order and the charter's free text — so T20 must make both advisory without removing the human's ability to escalate at any point. The absence greps are source-level evidence, not a live deployment probe; a live `\d position` and the applied-migration state (the 0119, 0121 and 0122 ledger rows are recorded; application on the live Postgres is **to record**) must be recorded before the design is baselined.

One timing gap has appeared since the plan was written: §4.7 and D70 name a **portfolio** root for the change chain, and D78 (owner, 2026-12-02) makes portfolios first-class with `portfolio_id` on `programme` and `project`, including solo projects with no programme. The plan's `scope_kind` list (2026-11-30) does not include `portfolio`. The owner resolved the gap on 2026-12-07: `portfolio` joins the `scope_kind` vocabulary in the architecture design — design only, no migration; the portfolio mechanics are built by their own units (D78/U2-U16), and the live schema and ledger rows remain **to record**.

## Design decisions the plan settles

**1. One position graph, two chains, four chart projections (D70, D71).** A `position` is a seat with exactly one command parent, in the permanent line chain (tenant → department → job) or the temporary change chain (portfolio → programme → project → work package). The whole-organisation, programme, project and work-package charts are one read of one graph filtered at its scope, with the line seats holding a RACI letter over the scope overlaid. The alternatives were: keep the `department` tree as the org structure and add holder columns; author one chart per scope as a stored structure; or model the change chain only as WBS edges. The first fails because the department tree has no seats and therefore cannot carry authority, delegation or a holder; the second is the drift the decision exists to prevent, since two authored charts can disagree; the third cannot express the line overlay or a vacant seat, and it has no portfolio root. One graph also lets a chart state "no seat at this scope" honestly instead of rendering an empty frame.

**2. Position authority resolves first and only downward (D73).** The gate resolves in order: the caller's active seat's `position_authority` → `job_authority`'s meta-role default → the compiled `Scope::granted_to` → refuse. A position may withhold what the meta-role allows and may never grant what it withholds (`409 authority_escalation_denied`). The alternatives were: replace `job_authority` with position rows; let position grants add to the meta-role; or check position authority only at organisation and admin routes. Replacement would be a second role store and would rewrite every existing principal; upward grants would let an org author mint privilege and would contradict §4.2's "lower a limit, never raise it"; checking only some routes would leave the common gate — the one every action passes — unrefined. The design must also state, to record, what happens to a caller with no seat: the default reading is that the existing meta-role path is unchanged, because T20 refines principals and never removes them.

**3. Escalation and `accept` resolve to the lowest ancestor holding the class (D76).** `positions.escalate_for(position, decision_class)` walks `chain_of_command` and lands on the **lowest ancestor** holding the class, honouring a live delegation and ignoring a lapsed one; none → `409 no_authority_in_chain` naming the class and the chain's root. The alternatives were: keep §6.6 rule 6's hardcoded "parent WBS owner, then the PM, then the programme"; keep `charter.escalation path` as the authoritative record; or build a routing table of fixed escalations. The hardcoded order is wrong for line seats and for cross-department decisions; free text cannot be validated and may name a seat holding nothing; a routing table duplicates the graph and drifts from it on the next reorganisation. `chain_of_command` is a recursive view over `parent_position_id`, so the charter's prose becomes advisory and the chain is authoritative.

**4. Separation of duties is between seats, with exactly one `A` and a sole-holder exception (D72, D77).** `raci_assignment` names a position, never a user; exactly one `A` per subject (partial unique index), at least one `R`, and one seat may not be both `A` and `R` on one subject. Two seats held by the same person may carry the letters only when the tenant has exactly one active human member, and `raci.matrix` reports that `sole_holder` mode so the subject's incompleteness becomes visible the moment a second human joins. `development_project.implementer_id` is reframed as the project-scoped instance of the same rule, and the implementer pin carries the same exception. The alternatives were: user-keyed RACI; a new separation-of-duties engine over users and subjects; or keeping `implementer_id` as an independent rule beside a seat-keyed RACI. User-keyed letters escape the chain and make the person, not the seat, the unit of accountability; a second engine duplicates a join that is already expressible over rows, and the `R ≠ A` refusal is an action refusal because it is a join, not a row-level constraint; two independent rules can disagree about the same project. The sole-holder exception is a deliberate weakening for a one-human tenant, which is why it is a reported mode and not a silent bypass.

**5. Delegation is time-boxed and never moves the seat (D74).** `position_delegation` transfers one authority class until its `ends_at`; the resolver ignores a lapsed row, so no sweep is needed and no delegation can be forgotten into permanence. The alternatives were: a revocation sweep; permanent delegation; or moving the seat's holder to the delegate. A sweep leaves a window of wrong authority and makes correctness depend on a job that may not run; permanence is exactly the failure mode the decision names; moving the holder loses who was accountable and erases the seat's identity in past decisions. The vocabulary reuses `meeting_attendance.delegated_from`, and `starts_at`, `ends_at` and `revoked_at` are all recorded.

**6. Structured collaboration is recorded; the handoff stays a card (D75, §4.7).** `collaboration_request` carries `kind ∈ consultation|review|handoff|co_assignment`, from and to positions, the subject, a verdict and an optional `card_id`. A handoff is still a card plus an event (§6.6 rule 1); a consultation also writes a `C` row or is refused; a review names the artefact it judges and still resolves through an approval. The alternatives were: a chat or request table that assigns work; modelling reviews directly as approvals; or a polymorphic assignment foreign key. A request table that assigns work becomes the second handoff path §6.6 forbids; a review without its artefact cannot be judged; a polymorphic key erases the subject type and defeats the RLS and scope FKs. The request records the collaboration; it never becomes the work.

**7. Messaging is recorded and never decides (D75).** A `message` is a note attached to a subject, in a thread that resolves into a card or an approval; no note moves a card and no thread is a decision store. A note to a vacant seat is `409 position_vacant`, a thread spends the work's run budget, `message.thread_id` is the sole message-to-thread membership, and free-form references live in `meta`, not in a `refs` column. The alternatives were: a thread as the decision record; a note as an implicit task assignment; or an external chat system as the record. The first and third create a second decision store outside the governed row; the second contradicts §6.6 rule 1 and would let a message move work without a card, an assignee or an event.

**8. Queues are three reads of one predicate, never stored (D75, §4.2).** A card belongs to seat `p` when `card.assignee_id = p.holder_user_id` or `card.job_binding_id = p.binding_id`; its project is `board.project_id`; its lease is live while `lease_token` is set and `lease_expires_at > now()`; its run is live while `status ∈ queued|running|waiting_approval`. `position_queue` is that predicate for one seat, `working_set` adds "leased or live run", and `team_queue` applies it to the `chain_of_command` descendants and unions cards whose project has an `R` or `A` held by a descendant seat. The alternatives were: stored membership tables; materialized views refreshed on a schedule; or treating board lists as the queue. Stored membership disagrees with the card, lease and run after a move or an expiry; a refresh lag makes "working set" a stale opinion; board lists are authored, while the queue must be derived. §4.2's "metrics are computed, never stored as opinion" is the same rule, and the ordering (`due_at`, board, list, card; `lease_expires_at` first for the working set; `depth` first for the team queue) is part of the read, not a stored field.

**9. A benefit resolves to its accountable seat (D62, §4.7).** `benefits.accountable_seat` returns the `A` over the benefit's governing subject — its project, else its programme, with the programme's `A` serving a project that has none (`via: "raci"`) — and with no `A` it returns the lowest seat in the governing change chain holding the `approve` class (`via: "chain"`, with its depth). A solo project, which has no programme (D78), resolves through the portfolio's members, with the change chain's `approve` class the default until a portfolio-scoped seat exists (design only — no migration; built by D78/U2-U16). A resolved vacant seat is `409 position_vacant`; a chain with no seat holding the class is `409 no_authority_in_chain`. The alternatives were: a `benefit.owner_user_id`; the programme manager by convention; or the benefit's charter prose. Person-keyed ownership escapes the seat record and repeats the fault RACI avoids; convention is not computable and changes silently with a reorganisation; prose cannot be validated or tested. The RACI `A` with a change-chain fallback is one rule applied to a second subject kind, not a second resolver.

Supporting decisions follow from these nine: the four queues and `chain_of_command` are **views, not tables**, so no read can disagree with the work; the five nullable scope foreign keys today (six once D78's `portfolio_id` is built — design only, no migration) copy `organisation_layer`'s proven shape (`0074`), with a `CHECK` that exactly one scope is non-null and matches `scope_kind`; every new table is `FORCE ROW LEVEL SECURITY` with `tenant_isolation`; `positions.chart` is the only chart read; and no new event kind is added, because a position change is an ordinary governed write and a note is not an event.

## Gap risks

| Risk | Why the gap is real | What the delivery does, or records |
|---|---|---|
| Portfolio scope postdates the plan | §4.7 and D70 name a portfolio root; D78 (2026-12-02) makes portfolios first-class, with solo projects that have no programme; the plan's `scope_kind` list (2026-11-30) omits `portfolio` | Resolved (owner, 2026-12-07): `portfolio` joins the `scope_kind` vocabulary and chain validation in the architecture design only — no migration; the portfolio mechanics are built by D78/U2-U16. A benefit or decision with no programme/project subject resolves through the portfolio's members, the change chain's `approve` class the default until a portfolio-scoped seat exists; a solo project's `accountable_seat` follows the same default. The live schema and ledger rows remain **to record** |
| Resolver regression at the common gate | `precheck` is on every action; a new first step can withhold what a principal holds today, or resolve in the wrong order | Define the caller-with-no-seat fallback (default: meta-role path unchanged); prove one withhold and one deny-over-grant through HTTP in U2, not only by unit call |
| Legacy implementer rows | The reframe checks `raci_assignment` "where present"; rows written before T20 carry only the column | Record a census of `development_project` rows and a backfill or no-backfill decision; keep the column; test both states |
| Vacancy definition tension | §4.7's field comment says `holder_user_id` null = vacant, while the queue paragraph and the plan say vacant only when holder **and** binding are null | State in the architecture design that a binding-holding seat is addressable and may decide through its job binding, following T19's job-seat approval precedent; correct the comment |
| A second role store grows | Position grants could become a parallel RBAC beside `membership`, `tenant_role_scope` and `job_authority` | Fix the resolver order; no action takes a position id where it takes a role today; assert that a position cannot extend the meta-role (`409 authority_escalation_denied`) |
| Sole-holder exception widens dual control | A tenant can fall from two humans to one, and back; a silent exception would let one person hold both letters | `raci.matrix` reports `sole_holder`; the exception is inert on a second active human; the implementer pin carries the same exception; D77's waiver is audited in `via` |
| Messaging drifts into chat | A thread with an assignment path would become the handoff §6.6 forbids | `resolution_kind` is constrained to `card|approval`; a note carries no assignment; vacant-seat refusal; thread run budget; no event |
| Recursive reads are expensive and unindexed | `chain_of_command`, `position_queue` and `team_queue` read tenant-wide cards, runs and leases on every chart or queue call | Index `parent_position_id`, the scope triple, card assignee and binding, lease expiry and run status; record the latency budget and query plans in the architecture design |
| Seed, spec and delivery state disagree | `seed/programme.json` is frozen and the T20 row is hand-written; the plan's §8 sequencing is superseded by the measured merge state in `evidence.md` | U6's acceptance is "the seed is unchanged by T20's own actions" plus the seed test; record merge state from `evidence.md`, never in this document |

## Exclusions

- **`organisation_layer` stays configuration inheritance.** Gaining an org chart does not make the layer one, and T20 does not touch it.
- **`membership.role`, `tenant_role_scope` and `job_authority` stay the principals and the defaults.** A position refines them; it never replaces them, and there is no second role store.
- **Tenancy is unchanged.** The tenant remains the isolation boundary; several programmes and several line charts may live in one tenant.
- **The engine decision (P0) and the walk's primacy gate (P6) are untouched.**
- **No replacement of `job_authority`, no change to the compiled role matrix, and no claim that RACI letters are gates.** Only an `approval` row decides.
- **No new decision store, no chat, no second frontend, no new event kind, no new port or external runtime.**
- **No chart is authored.** The four charts are one read, and no stored chart structure is created.
- **No calendar or AV dependency.** Messaging and collaboration are recorded rows; an external feed, if any, is a read.

## Constraints and licences

All work is in this repository: the existing Rust workspace, the Leptos `apps/web`, the `apps/walk` client and the existing Postgres line. Migrations are forward-only on Postgres 19; every new table is tenant-isolated with `FORCE ROW LEVEL SECURITY`; the five-scope FK pattern is copied from `0074`, not re-invented. No third-party licence is introduced. The walk consumes the same registered actions and adds no action, table or fixture; a seat there is a view preset, never a privilege. The architecture design is reviewed by `programme-architect`; the owner or the Board approves what the standard requires, and no session writes an approval row on the owner's behalf.

## Open questions

| # | Question | Default |
|---|---|---|
| 1 | Does `position.scope_kind` gain `portfolio`, or is the portfolio seat outside T20 while the programme seat remains the change-chain root? | **Resolved (owner, 2026-12-07):** `portfolio` joins `scope_kind` in the architecture design, because D78 makes a solo project a benefit subject with no programme; this is design only — no migration, and the portfolio mechanics are built by D78/U2-U16. The portfolio-root resolution and the solo-project default are recorded in the architecture design; the live migration and rows stay **to record** |
| 2 | Is a seat with a binding and no human holder "vacant"? | No: it is addressable and may decide through its job binding, as T19's job-seat approval does; the §4.7 field comment is corrected |
| 3 | What does `precheck` do for a caller holding no position? | The existing meta-role and compiled-scope path is unchanged; positions refine principals, never remove them |
| 4 | Do pre-T20 `implementer_id` rows require a RACI backfill? | Keep the column; backfill only where the project already has RACI rows, and record the census and the residual gap |

## Recommendation

The project is viable and should proceed, but not to build in this session. The gap is measured and real — no seats, no RACI, one separation-of-duties column, escalation in two prose locations, and an organisation page that is a job list — while the primitives the solution composes already exist, so the work is an incremental graph plus derived reads rather than a rewrite. The nine decisions are adversarial to the two failure modes this change invites: a second role store beside the meta-role, and a second decision store beside the approval. Both are excluded explicitly and both have a testable refusal.

The next artefact is the **architecture design**. It should realise, in this order:

1. A re-measured live current state and migration ledger, recording the 0119, 0121 and 0122 ledger rows and the merged U1–U7 state, and the actual `position` schema (the live-Postgres apply and schema to record; not assumed here).
2. The resolver contract at `precheck`: seat authority → meta-role → compiled scope → refuse, the no-seat fallback, and the HTTP-level denial proof.
3. The DDL for `position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request` and `message_thread`, with the five-scope FK pattern, RLS, indexes and the partial unique `A` index.
4. Parent, scope and cycle validation for both chains, with the portfolio decision from open question 1 recorded as design only — no migration; built by D78/U2-U16.
5. The `chain_of_command` view and the `positions.escalate_for` resolution, including the delegation lapse rule.
6. The chart projection contract: one `positions.chart` action, four scopes, the RACI overlay, and the empty-scope statement.
7. The RACI refusals, `sole_holder` mode, the `implementer_id` reframe and the legacy-row census.
8. The collaboration and message invariants, and the three queue predicates with their ordering and indexes.
9. `benefits.accountable_seat` with both resolution paths (`raci`, `chain`) and both refusals (`position_vacant`, `no_authority_in_chain`).
10. The seed registration, the §12 T20 entry and the U6 acceptance that T20's own actions leave `seed/programme.json` unchanged.

The delivery session then owns the issue queue, unit order and claim state; this inception owns only the definition and the recommendation. `programme-architect` reviews the design, and the build starts only when the design's current-state section is recorded from the live system rather than inherited from this document.

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md`
- Architecture design: `docs/plans/T20/architecture-design.md`
- Spec: `docs/SPEC_V2.md` §4.2, §4.7, §6.6, §6.7, §10.3–§10.5, §12 T20, §15.1 D70–D78
- Owner direction: issue #1070 (2026-11-30); D78 (owner, 2026-12-02) for portfolios
- Related decisions: D62 (benefits realization), D66 (meetings), D69 (delivery-item standard), D72–D77 (seats, RACI, delegation, messaging, sole holder)
