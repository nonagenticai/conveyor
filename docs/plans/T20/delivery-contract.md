---
document: T20/delivery-contract
version: 1
status: draft
project: T20
category: delivery-contract
phase: F
plateau: HLD
owner: programme-architect
reviewer: Architecture Board
review_date: 2026-12-07
---

# T20 — Delivery contract

> Draft version 1, authored 2026-12-07. This is the Phase-F delivery contract that the T20 Phase-G
> compliance review reads in place of the Statement of Architecture Work (T9 §4.3–§4.4, #395). The
> live `architecture_contract` row (`kind=delivery_contract`, phase `f`), the Board decision and the
> distinct-approver approval are **to record** by the delivery session; this markdown asserts no
> live contract, decision, verdict or approval. The project and unit facts below are the measured
> record in `docs/plans/T20/evidence.md` (2026-12-07); every future act is marked *to record*.

## 1. Record and assignment

**Live project.** `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880` — T20,
`active`, programme stage `capability`, ADM phase G. Its plan is
`docs/plans/T20-org-charts-and-chain-of-command.md`; its seed row is `seed/programme.json` (`T20`),
hand-written by the registering PR and frozen thereafter. Its expected outputs are the 17:
project-brief, evidence, inception-analysis, architecture-analysis, architecture-design,
architecture-artifact, statement-of-architecture-work, delivery-contract, compliance-review,
project-wbs, project-baseline, project-registers, change-control, user-stories,
acceptance-criteria, definition-of-ready, definition-of-done; its declared closure output is
`closure-review`. The artefact register (`docs/plans/T20/artifact-register.md`) maps this file to
T20-A7.

**Assignment.** This contract derives from the T20 Statement of Architecture Work
(`docs/plans/T20/statement-of-architecture-work.md`, authored; live contract and Board decision to
record) and from the plan's
objective and gate (§1). It commits the delivery to the plan's units U1–U7 and to the SPEC §12 T20
gate, and authorises no work outside the plan's §3 scope and §11 not-claimed list. The live project
row is at phase G while this artefact is registered at phase F / plateau HLD (register T20-A7): it
is authored now so the Phase-G review has its subject.

## 2. Delivery commitments

### 2.1 The aggregate acceptance

The project is accepted when the SPEC §12 T20 gate holds in all nine clauses:

1. A programme and a project each render their chart from the one graph.
2. A seat resolves `accept` to the lowest ancestor holding it, and refuses
   `409 no_authority_in_chain` where none does.
3. A second `A` on a subject is `409 accountable_exists`.
4. One seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with exactly one
   active human member may carry the two letters on two seats held by that member.
5. A benefit resolves to its accountable seat through the RACI `A` or the change chain's `approve`
   class.
6. The implementer of a work package cannot be the seat that accepts it.
7. A lapsed delegation stops resolving on its own date.
8. A note to a vacant seat is `409 position_vacant`.
9. No note moves a card.

Every clause is owned by at least one unit below and is evidenced through that unit's scenarios,
never by prose.

### 2.2 The units

Each unit is one issue and one PR; the acceptance in this section is the acceptance the unit's
branch must prove before its PR opens.

**U1 — the seat model and the chain (delivered, #1130).**
- *Proves:* migration `0119` (`position`, `position_authority`, `position_delegation`, the line and
  change chains, `chain_of_command`) applied forward-only on real Postgres; scope is exactly one of
  the five nullable FKs and matches `scope_kind`; a vacant seat cannot decide.
- *Refusals:* `422 position_scope_violation` (a project seat parented to a work-package seat),
  `422 position_cycle` (a parent loop), `409 position_vacant` (a vacant seat deciding).
- *Evidence:* the applied-migration read-back and the HTTP scenarios in the unit's DoD rows.

**U2 — the resolver at the gate (delivered, #1136).**
- *Proves:* `precheck` resolves position → meta-role default → compiled scope → refuse;
  `positions.escalate_for` lands on the lowest ancestor holder, honouring a live delegation and
  ignoring a lapsed one; `development_project.implementer_id` is reframed as the project-scoped
  instance of `R ≠ A`. The refusal is proved through HTTP, not a unit call.
- *Refusals:* `409 authority_escalation_denied` (a position grant that would add beyond the
  meta-role), `409 no_authority_in_chain` (no ancestor holds the class).
- *Evidence:* the HTTP refusal and resolution scenarios in the unit's DoD rows.

**U3 — the RACI surface (delivered, #1141).**
- *Proves:* migration `0121` (`raci_assignment` with the partial unique index on one `A` per
  subject) and `raci.matrix`; the three refusals are three separate scenarios.
- *Refusals:* `409 accountable_exists` (a second `A`), `422 responsible_required` (`R` alone),
  `422 dual_control_same_holder` (one holder as both `R` and `A`).
- *Evidence:* the three scenario rows in the unit's DoD.

**U4 — collaboration, threads and queues (delivered, #1169; PR #1294).**
- *Proves:* migration `0122` (`collaboration_request`, `message_thread`, `message`'s seat-addressing
  columns) and the three computed queues (`queues.position`, `queues.working_set`, `queues.team`);
  a thread resolves into a card or an approval; a consultation writes a `C` row or is refused; a
  note cannot move a card.
- *Refusals:* `409 position_vacant` (a note to a vacant seat); a consultation without a `C` row is
  refused.
- *Evidence:* the note-cannot-move-a-card scenario and the queue reads in the unit's DoD.

**U5 — the destinations (delivered, #1182; PR #1323).**
- *Proves:* `apps/web` `/organisation/chart`, `/organisation/raci` and `/organisation/positions/:id`,
  and the walk's Organisation routes; the chart's node is a URL; a second `A` is refused in the
  form with the server's code shown verbatim.
- *Refusals:* each Playwright spec asserts empty, error, happy and one refusal; no production
  screen renders a fixture.
- *Evidence:* the Playwright spec results in the unit's DoD.

**U6 — registration and acceptance (delivered, #1183; PR #1353; closed the slice).**
- *Proves:* `seed/programme.json` is unchanged by T20's own actions; T12 re-runs with the chart in
  place and names the accountable seat per benefit.
- *Refusals:* none of its own; the gate is that the seed check and T12's re-run are recorded in the
  tranche review.
- *Evidence:* the seed check and the T12 re-run record, cited in `evidence.md`.

**U7 — the sole-holder seat rule and `benefits.accountable_seat` (delivered, #1194; PR #1309;
landed before U5, which consumes its `sole_holder` mode and its accountable-seat read).**
- *Proves:* a tenant with exactly one active human member may wear two seats as `R` and `A`; a
  benefit resolves to its accountable seat through the RACI `A`, else the change-chain root checked
  and escalated for `approve`.
- *Refusals:* one seat as both letters stays `422 dual_control_same_holder`; a vacant seat is
  `409 position_vacant`; none is `409 no_authority_in_chain`.
- *Evidence:* the sole-holder and benefit-resolution scenarios in the unit's DoD.

### 2.3 Evidence

Evidence is `docs/plans/T20/evidence.md` (T20-A1): one row per contract clause in §2.1 and one row
per unit in §2.2, each naming the command or record and its result. A row is written only from a
real run — a PR's CI conclusion, a migration read-back, an HTTP response, a Playwright result, a
live read of T12's re-run. A delivered unit's evidence is the merged PR that carried it; until a
pass is captured, the unit's DoD is the evidence location. The Phase-G review and the closure
review read this file, not a narrative.

## 3. Delivery method

- **One issue = one branch = one PR.** The unit is claimed as a GitHub issue from the queue
  (`gh issue list --label unit --state open`; `status:blocked` is not claimable; read `gh pr list`
  first so a unit already carrying a PR gets a commit, not a second PR). The branch is
  `issue/<n>-<slug>`, pushed before the work, and carries the whole unit however many sessions it
  takes. The body carries `Closes #<n>`; the PR opens once, non-draft, only when the unit's
  acceptance command is green locally.
- **Worktrees.** Work in `.worktrees/issue-<n>`; a commit in the shared root is refused.
- **Local gates.** The per-issue acceptance command runs green locally; `bash
  scripts/ci/gate-affected.sh` runs at the exact head before the PR; `bash scripts/ci/gate.sh`
  runs once at the final ready-lane head, not per push; a docs-only diff is `git diff --check`
  plus every relative Markdown link resolving. There is no local Rust compile: `preflight.yml` is
  the compile verdict, and `cargo-guard.py` on m4 is only for interactive work.
- **CI budget.** Two full runs per issue — the PR's CI and its merge — plus at most one fix run
  after a red; preflight dispatches are the compile loop and are not counted. No draft PRs and no
  push/draft to probe CI. Never wait on CI: one bounded check (≤ 10 minutes), then the next unit
  or the `<!-- handoff -->` comment from `docs/plans/03-DELIVERY.md`.
- **Data rules.** Migrations are forward-only on real Postgres; every table is `ENABLE`/`FORCE ROW
  LEVEL SECURITY` with `tenant_isolation` on `app_current_tenant()`; API routes are unversioned.
- **Separation of duties.** The builder never certifies its own gate; the delivery session records
  the evidence it produced, the Phase-G verdict is recorded by the reviewing role, and the Board
  approves this contract through a distinct approver — never the requester.

## 4. Compliance method

1. **Subject.** The Phase-G review reads **this contract**, not the SoAW (T9 §4.3–§4.4, #395). The
   contract is recorded through `architecture.contracts_request` → `architecture.board_decide` →
   `architecture.contracts_approve`; the live row, decision and approval are to record.
2. **Exactly one level.** `architecture_compliance_review` records exactly one level per delivery
   project — one of `irrelevant`, `consistent`, `compliant`, `conformant`, `fully_conformant`,
   `non_conformant` — with its findings and evidence refs. A second level on the same review is
   refused.
3. **Measurement.** Each clause in §2 is checked against its cited evidence (§2.3), the unit DoD and
   the live read-backs the plan requires. A clause without cited evidence is a finding; the
   recorded level names the findings that prevented a higher one.
4. **Waivers.** A deviation is rejected, mitigated, or accepted through `architecture_waiver` for a
   defined period; the waiver names the accepting asset owner, the reason, the additional cost and
   risk, and the reassessment date, and is refused without an owner and a date. No session records
   an owner, approval or verdict on the owner's behalf; it prepares the evidence and the
   recommendation.
5. **Record.** The live review row and verdict are to record at the project's close (register
   T20-A8); this draft claims no verdict.

## 5. Definition of done

The reference is `docs/plans/T20/bdd-pack.md` (register T20-A13–A16): one BDD story per unit
(`As a <role>, I want <capability>, so that <value>`); Gherkin `Feature`/`Scenario`/`Given`/`When`/
`Then` with one unique `@verify` id per scenario in one file; the INVEST Definition of Ready with
evidence; and the Definition of Done as one row per scenario with the command and the result. A
unit is done only when its DoD rows are green on a real run and cited in the evidence; a scenario
without a command and a result is not done. The Phase-G review and the closure review read the
DoD, not a summary of it.

## 6. Change rule

A scope change is **a change request plus a new contract version**. The change is recorded as a
`project_register_item(kind='change')` with its impact block and the change gate (T9 §4.4); this
contract is then superseded by a new version, never edited in place, and the new version re-opens
its gate — the approved body is immutable (T9 §4.3). A change to the SoAW's assignment re-creates
this contract under the amended assignment, as the GEMBA-WALK change requests did. An accepted
deviation is a waiver under §4, not a scope change; a new requirement is never slipped into a
unit's PR.

## 7. Not claimed

- No change to `organisation_layer`, to tenancy or to the compiled role matrix; no replacement of
  `job_authority` — a position grant is a refinement that can withhold, never add.
- No second role store and no stored chart or queue structure: `chain_of_command`,
  `position_queue`, `working_set` and `team_queue` are computed reads over rows.
- No new event kind, no chat, no second frontend; a note never decides and a thread resolves into a
  card or an approval.
- RACI letters are not gates: only an `approval` row decides.
- Not engaged: P0's engine decision and the walk's primacy gate (P6).
- No invented live facts: the live architecture contract, Board decision, approval, Phase-G
  verdict, T12 re-run result, benefit realisation numbers, and the model-backed architecture
  register with its `docs/architecture/t20/` manifest (plan §12) are to record, not claimed here.
- The author does not certify this contract: the Architecture Board reviews it and a distinct
  approver approves it.

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md` §8–§11
- Register: `docs/plans/T20/artifact-register.md` (T20-A7)
- Brief: `docs/plans/T20/project-brief.md`
- SoAW: `docs/plans/T20/statement-of-architecture-work.md` (authored; live contract and Board
  decision to record)
- BDD pack: `docs/plans/T20/bdd-pack.md` (authored; DoD results to record)
- Evidence: `docs/plans/T20/evidence.md` (authored; results to record)
- Closure review: `docs/plans/T20/closure-review.md` (authored; verdict to record)
- Standard: `docs/plans/T9-architecture-capability.md` §4.3–§4.4; #395
- Spec: `docs/SPEC_V2.md` §4.7, §12 T20, §15.1 D70–D76
- Owner direction: issue #1070 (2026-11-30)
- Delivery contract: this file; live contract and board decision to record
