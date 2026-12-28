---
document: T20/project-wbs-baseline-registers
version: 1
status: draft
project: T20
category: project-wbs
phase: Preliminary
plateau: definition
owner: programme-manager
reviewer: SRO
review_date: 2026-12-07
---

# T20 — WBS, scope baseline, registers and change control

> The WBS, the scope baseline and the registers the delivery and the closure read, and the rule that
> keeps them honest. This one document satisfies four artefact-register rows: T20-A9 (`project-wbs`),
> T20-A10 (`project-baseline`), T20-A11 (`project-registers`) and T20-A12 (`change-control`). It
> records facts taken from the plan; it asserts no live baseline id, approval or change row — those
> are **to record** at the live act.

## 1. Status and authority

- **Plan.** `docs/plans/T20-org-charts-and-chain-of-command.md`, owner direction 2026-11-30 (issue
  #1070).
- **Live project record (measured).** `development_projects` id
  `01a249bc-6380-7de8-bf09-8367397aa880`, active, ADM phase G, `programme_stage` capability. Its
  expected outputs are catalogued in `docs/plans/T20/artifact-register.md`.
- **Migrations (measured).** `0119` (positions), `0121` (RACI) and `0122` (collaboration) carry
  their ledger rows in `crates/store/src/migrate.rs`; application on the live Postgres is **to
  record** (`docs/plans/T20/evidence.md`).
- **Unit state (measured).** All seven units are merged on `origin/main` — U1 #1130 (PR #1133,
  2026-12-01), U2 #1136 (PR #1164, 2026-12-01), U3 #1141 (PR #1150, 2026-12-01), U4 #1169
  (PR #1294, 2026-12-02), U5 #1182 (PR #1323, 2026-12-03), U6 #1183 (PR #1353, 2026-12-03), U7
  #1194 (PR #1309, 2026-12-02) (`evidence.md`). The plan's §8 snapshot is superseded.
- **Authoring per the artefact register.** A9/A10 are project-manager rows, A11/A12 pmo-lead rows;
  this combined document is owned by the programme manager and reviewed by the SRO. No approval is
  asserted here.

## 2. WBS

**Conventions.** One unit node = one issue = one branch = one PR. The acceptance column is the plan
§8 text; the plan §9 gate applies per unit — U1's migration applied forward-only on real Postgres,
U2's refusal proved through HTTP, U3's three refusals as three separate scenarios, U4 proving a note
cannot move a card, U5 proved with Playwright, U6's T12 re-run recorded in the tranche review — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured). The
rows are in build order as delivered: U7 landed after U4 and before U5; U5 consumed U1–U4 and U7.

| WBS | Node | Content | Acceptance (plan §8) | State and dependency |
|---|---|---|---|---|
| 0.1 | Project registration | The live `development_projects` row and the T20 pack: brief, inception, architecture, typed artefacts, SoAW, delivery contract, compliance review, this WBS/baseline/registers, BDD pack | The row is active at phase G; every pack artefact carries owner, reviewer, review date and a document; the artefact register names each planned document | Row measured live; pack draft v1. Live artefact ids, contracts and approvals **to record** |
| 1.1 | U1 — positions data model | `0119`: `position`, `position_authority`, `position_delegation`; the `line` and `change` chains; the `chain_of_command` view | A project seat parented to a work-package seat is `422 position_scope_violation`; a loop is `422 position_cycle`; a vacant seat cannot decide (`409 position_vacant`) | Delivered #1130; `0119` ledger row recorded, live apply to record |
| 1.2 | U2 — resolver and escalation | The resolution step at `precheck` (position → `job_authority` meta-role → `Scope::granted_to` → refuse); `positions.escalate_for`; `implementer_id` reframed | A position grant withholds an action the meta-role allows; it cannot add one (`409 authority_escalation_denied`); escalation lands on the lowest holder or refuses | Delivered #1136; needed U1 |
| 1.3 | U3 — RACI | `0121`: `raci_assignment`, the partial unique `A` index; `raci.matrix` | The second `A` is `409 accountable_exists`; `R` alone is `422 responsible_required`; one holder as `R` and `A` is `422 dual_control_same_holder` | Delivered #1141; `0121` ledger row recorded, live apply to record; needed U1 |
| 1.4 | U4 — collaboration and queues | `0122`: `collaboration_request`, `message_thread`, the `message` seat-addressing columns; `queues.position\|working_set\|team` | A note to a vacant seat is `409 position_vacant`; a thread resolves into a card or an approval and never a decision; a consultation writes a `C` row or is refused | Delivered #1169 (PR #1294); `0122` ledger row recorded, live apply to record; followed U2 |
| 1.5 | U7 — sole holder and accountable seat | The sole-holder seat rule; `benefits.accountable_seat` — the `A` over the benefit's governing subject, else the change-chain root checked and escalated for `approve` | A tenant with exactly one active human member may wear two seats as `R` and `A`; one seat as both letters stays `422 dual_control_same_holder`; a benefit resolves through the RACI `A` or the change chain's `approve` class; a vacant seat is `409 position_vacant`, none is `409 no_authority_in_chain` | Delivered #1194 (PR #1309); followed U4; landed before U5 |
| 1.6 | U5 — UI destinations | The three `apps/web` destinations (`/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`) and the walk's Organisation routes | Each Playwright spec asserts empty, error, happy and one refusal; the chart's node is a URL | Delivered #1182 (PR #1323); needed U1–U4 and U7 |
| 1.7 | U6 — registration and acceptance | The `seed/programme.json` T20 row and the SPEC_V2 §12 determination, written together; the acceptance re-run | `seed/programme.json` is unchanged by T20's own actions; T12 re-runs with the chart and names the accountable seat per benefit; recorded in the tranche review | Delivered #1183 (PR #1353); closed the unit sequence; tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) |
| 2.1 | Closure review | T20-A17 closure review and T20-A1 evidence, read against the delivery contract | Every contract clause is measured in the evidence; the closure review records one of the six verdicts | **To record** |
| 2.2 | Project close | The #302 close gate and the T10 tranche-review receipt | The close-gate evidence set is recorded; the tranche review reads the closure; the live row advances only by the owner's decision | **To record** |

No node starts before its dependencies are merged. A unit that discovers its acceptance cannot be
met stops and raises a change request (§5); it does not redefine its acceptance.

## 3. Baseline

### 3.1 Scope baseline

Frozen as version 1 at approval; until then this is the draft the 2026-12-07 review refuses or
passes.

**In scope:**

- The §4.7 object: seats with a parent, an authority set and a holder, in the `line` and `change`
  chains.
- The data model of plan §4: six new tables (`position`, `position_authority`, `position_delegation`,
  `raci_assignment`, `collaboration_request`, `message_thread`), the `message` seat-addressing
  columns, and the `ENABLE`/`FORCE` RLS shape copied from `0074`.
- The recursive read views `chain_of_command`, `position_queue`, `working_set`, `team_queue` —
  views, never tables (§4.7).
- The authority resolver at `precheck`, `positions.escalate_for`, and the `implementer_id`
  reframing.
- The four chart projections through the one `positions.chart` read; the RACI surface and matrix;
  structured collaboration, recorded messaging and the computed work surface.
- The sole-holder rule and `benefits.accountable_seat` (U7).
- The `apps/web` destinations and the `apps/walk` Organisation routes.

**Out of scope, permanently:**

- `organisation_layer` stays configuration inheritance; T20 does not touch it.
- `membership.role`, `tenant_role_scope` and `job_authority` stay the principals and the defaults;
  no second role store.
- Tenancy: a tenant remains the isolation boundary (AP-10).
- The P0 engine decision and the P6 primacy gate.
- §11's not-claimed list: no change to `organisation_layer`, tenancy or the compiled role matrix;
  no replacement of `job_authority`; no new decision store, no chat, no second frontend; no claim
  that RACI letters are gates — only an `approval` row decides.

A change to either list is a change request with a `baseline_ref` (§5), never a silent edit.

### 3.2 Schedule baseline

Stage order and gates, no calendar dates:
`0.1 → 1.1 → 1.2 → 1.3 → 1.4 → 1.5 (U7) → 1.6 (U5) → 1.7 (U6) → 2.1 → 2.2`.
Each unit started only when its unit dependencies were merged, and each unit's §9 gate was green
before the next dependent unit started. U7 followed U4 and preceded U5; U5 consumed U1–U4 and U7;
U6 closed the sequence.

### 3.3 Cost baseline

The existing image, service, database and migration runner; migrations `0119`, `0121`, `0122` under
the existing forward-only runner. No new runtime, service, queue, store, dependency or frontend.
Test cost is the existing Rust suites plus the new Playwright specs. **No token-spend KPI** (owner
decision 2026-11-25).

### 3.4 Approval

| Baseline | id | approved_by | taken_at |
|---|---|---|---|
| WBS | `01a2b657-7b9b-70ec-aae9-a7d105933e53` (frozen in the scope baseline snapshot) | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `2026-12-27T07:11:55Z` |
| scope | `01a2b657-7b9b-70ec-aae9-a7d105933e53` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `2026-12-27T07:11:55Z` |
| schedule | `01a2b657-c776-7602-abf9-70e2fccbf962` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `2026-12-27T07:12:15Z` |
| cost | `01a2b657-e8c5-7901-ab1c-28465563492a` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `2026-12-27T07:12:23Z` |

Recorded live on 2026-12-27 through `scripts/programme-record.py`: the charter asset
`01a2b657-330a-7023-af07-a4bc79ebb2c6` and its gate `01a2b657-3413-7ec9-af84-4e77e6958f60` were
approved; the three baselines were taken by `georgiedekker`
`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and approved by the distinct approver
`conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` under the published standing
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (act pack
`docs/evidence/rework/T20/2026-12-27-scope-baseline/`). Each baseline freezes the same 10 WBS
nodes (9 ADM phase nodes and the work package `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58`) with an
empty register; the scope baseline is the approved, frozen row the acceptance manifest's
`T20-scope-coverage` check reads.

A re-baseline needs an approved change request citing the current baseline (`change_id`), as the
engine's `baseline_change_guard` requires. A baseline write that refuses — a `human_only_gate` or a
409 — is a gate decision recorded against the current baseline; it is never worked around.

## 4. Registers

### 4.1 Risk register

| ID | Risk (plan §10) | Owner | Mitigation / control | Status |
|---|---|---|---|---|
| R-T20-1 | A second role store grows beside `membership` / `tenant_role_scope` | programme-architect | The resolver reads position → meta-role → compiled scope in that order; no action takes a position id where it today takes a role; U2's refusal scenario proves the withholding | Open |
| R-T20-2 | The four charts drift because one is built as a stored structure | solution-architect | `positions.chart` is the only chart read; the views are not tables (§4.7); U5's chart tests read the same action | Open |
| R-T20-3 | Messaging becomes a chat | solution-architect | A note carries no assignment; a thread resolves into a card or an approval, never a decision; a note to a vacant seat is refused (U4) | Open |
| R-T20-4 | The seed row and SPEC_V2 §12 disagree | programme-manager | Both are written in U6, in one PR; the seed test validates the row; the seed is frozen and changes only by a repository PR | Open |
| R-T20-5 | A delegation is forgotten into permanence | pmo-lead | `ends_at` is mandatory and the resolver ignores a lapsed row; U2's escalation and U7's resolution exercise it | Open |

### 4.2 Assumption register

| ID | Assumption | If false |
|---|---|---|
| A-T20-1 | T0's `job`, `job_binding`, `job_authority` stay the principal/authority defaults; a position refines them | U1/U2 are re-estimated and the change request amends the baseline |
| A-T20-2 | `meeting_attendance.delegated_from` remains the delegation vocabulary precedent; no new vocabulary is invented | U2/U4 change their data shape by change request |
| A-T20-3 | The seed is frozen; T20's registration is a repository PR, never a publish | U6's acceptance and the seed test change |
| A-T20-4 | The live T20 row stays active at phase G through delivery | This baseline lapses; a re-baseline is required |
| A-T20-5 | `0119`/`0121`/`0122` stay recorded in the migration ledger and are never edited | a collision is a baseline change |
| A-T20-6 | The one-active-human-member case U7 tests is representable through existing tenant actions, with no tenancy change (AP-10) | U7's acceptance needs an SRO decision before it can be proved |

### 4.3 Dependency register

| ID | Dependency | What T20 consumes | Affected nodes |
|---|---|---|---|
| D-T20-1 | T0 — Model and contracts | `job`, `job_binding`, `job_authority`; the `0074` five-nullable-scope-FK pattern | U1, U2 |
| D-T20-2 | T1 — Plan spine | programme → project → `wbs_node` → `card` → `run`; `board.project_id`; `card.assignee_id` / `job_binding_id` — the queue membership predicate and chart parentage | U1, U4, U5 |
| D-T20-3 | T2 — Decision ladder | The approval rows and the change chain's `approve` class that U7 resolves; RACI letters never decide | U7 |
| D-T20-4 | T9 — TOGAF ADM capability | The artefact repository, standard categories and typed-artefact links; the pack's register and this document's category | Registration, closure |
| D-T20-5 | T10 — SAFe cadence and MSP tranches | The tranche review that records U6's T12 re-run — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) | U6, closure |
| D-T20-6 | T19 — Decision forums (meetings) | The approval primitive and the `meeting_attendance.delegated_from` delegation precedent; collaboration sits beside meetings, never replaces them | U2, U4, U7 |
| D-T20-7 | P0 — the engine decision | Untouched; a position refines the compiled scope, never replaces the engine | U2 |
| D-T20-8 | T12 — the acceptance re-run | The end-to-end acceptance with the chart, naming the accountable seat per benefit | U6, closure |
| D-T20-9 | #302 — closure evidence | The close-gate evidence set the closure review supplies | 2.1, 2.2 |

**Unit dependencies.** U2 needed U1; U3 needed U1; U4 followed U2; U7 followed U4 and preceded
U5; U5 needed U1–U4 and U7; U6 closed the sequence. A dependency that moves is recorded as a change
(§5), and the WBS row it touches is re-baselined.

## 5. Change control

### 5.1 The rule

While this set is draft version 1, corrections are versioned edits made through the 2026-12-07
review. Once the baseline is approved live, a change to the WBS, the scope in/out lists, the stage
order, the cost shape, an approved artefact or the dependency typing is a **change request**, never
an edit in place: an approved artefact is superseded (version +1), never rewritten (artefact
register, Review).

### 5.2 The request

One change is one document in the `change-request` category, `CR-T20-00n`, following the GEMBA-WALK
precedent (`docs/plans/inception/GEMBA-WALK/08-change-request-001-host-and-identity.md`):

- the driver (an owner direction or a measured defect) and the from → to statement;
- why the accepted position no longer meets the direction, with sources;
- the options considered, each assessed, with the chosen option named;
- the impact: scope, schedule, cost, benefit (or "no benefit claimed"), the risk-register rows
  added and closed, the affected contracts, decisions and typed artefacts;
- the decision: who decided, under what delegation or signature — never the requester;
- the implementation order, the acceptance evidence per scenario, and the rollback.

A rollback is itself a change request with its own evidence.

### 5.3 The decision and the re-baseline

The decision is recorded live through `changes.request` with the current `baseline_ref`; the
re-baseline is `projects.baseline` with that `change_id`, as the engine's `baseline_change_guard`
requires. The decision is taken by a seat other than the requester — the SRO or the Architecture
Board, as the affected artefact's review assigns. A session prepares the evidence and the
recommendation; it never signs for the owner. If the baseline write refuses (`human_only_gate`, 409),
the refusal is recorded against the current baseline and the decision is made through the change —
the gate is a decision point, not a workaround.

### 5.4 What the precedent shows

CR-WALK-001 changed the accepted serving architecture and identity, amended W0, split W2 into
W2a/W2b/W2c, closed R-WALK-4, added R-WALK-6..9, superseded the SoAW, the delivery contract and an
ADR in part, and stated an implementation order, per-scenario acceptance evidence and a rollback. It
was decided as a delegated rule decision under the published delegation of 2026-11-22, not a human
signature, with a distinct approver where a signature was needed. T20 adopts that shape and that
separation of duties; the live decision for any T20 change is **to record**, and this document
asserts no change row or approval.

### 5.5 Register and pack updates

A change updates, in the same act: the WBS row(s) it touches, the scope in/out lists (if changed),
the risk register (rows added and closed), the dependency register (rows re-typed) and the artefact
register (the rows' versions). The change register itself has **no open row** at this draft; the
first `CR-T20-00n` is opened by whichever act needs it, and its live id, decision and evidence are
recorded then.

## 6. Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md` §3 (scope), §8 (build order), §9
  (gates), §10 (risks), §11 (not claimed), §12 (model determination)
- Artefact register: `docs/plans/T20/artifact-register.md` (T20-A9–A12, T20-A17)
- Spec: `docs/SPEC_V2.md` §4.7, §4.2, §6.6–6.7, §10.3–10.5, §12 T20, §15.1 D70–D76
- Change-control precedent: `docs/plans/inception/GEMBA-WALK/08-change-request-001-host-and-identity.md`;
  baseline template: `docs/plans/inception/GEMBA-WALK/09-project-baseline.md`
- Live record: `development_projects` `01a249bc-6380-7de8-bf09-8367397aa880` (measured; this pack's
  live artefact rows, contracts and approvals to record)
- Issues: #1070 (owner direction); U1 #1130, U2 #1136, U3 #1141, U4 #1169, U5 #1182, U6 #1183,
  U7 #1194 (all merged, measured 2026-12-07); T12; #302
- Migrations: `0119`, `0121`, `0122` recorded in the ledger; live apply to record

**Review.** The set is reviewed with the pack on 2026-12-07; a row missing its owner, reviewer,
review date or document is refused. The delivery session replaces each "to record" pointer with the
live document, id or verdict as it is produced, and marks nothing published because the markdown
exists.
