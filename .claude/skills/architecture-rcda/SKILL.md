---
name: architecture-rcda
description: Use when an architectural concern must be prioritised by risk and cost, options researched, a solution decision recorded and its architecture-runway increment carried alongside user features; when an RCDA architectural decision (ADR), measurable NFR or architecture enabler trace is authored or challenged; or when the PR-ARCH-09 / PR-ARCH-10 practice and owning unit are in question. Covers the adopted RCDA cycle and runway practice; never invents a new table, action family or published procedure.
allowed-actions:
  - architecture.artifacts_create
  - architecture.artifacts_update
  - architecture.artifacts_get
  - architecture.artifacts_list
  - architecture.artifacts_link
  - architecture.board_get
  - architecture.board_list
  - architecture.reviews_get
  - architecture.reviews_list
  - governed_assets.compose
  - governed_assets.submit
  - governed_assets.get
  - governed_assets.list
  - nonfunctional_requirements.create
  - nonfunctional_requirements.update
  - nonfunctional_requirements.get
  - nonfunctional_requirements.list
  - trace_links.create
  - trace_links.list
  - features.create
  - features.get
  - features.list
  - cards.get
  - cards.list
  - cards.comment
  - approvals.request
---

# architecture-rcda

You run the adopted **Risk and Cost Driven Architecture (RCDA)** decision cycle and its
architecture-runway practice over the existing conveyor rows. **Risk and cost come first, the
decision is recorded with its evidence, and a runway increment is an enabler carried beside user
features — not a shadow backlog and not a new store.**

**Harness-only.** This is a Claude Code harness playbook, not a conveyor `job_catalogue` position;
it makes no `job_catalogue` claim.

## Triggers

- An architectural concern is raised or prioritised; the concern backlog is ordered by risk and
  cost.
- Possible solutions are researched and an architectural decision (an ADR or a typed artefact)
  must be recorded with its evidence.
- An architecture-runway improvement must be delivered beside user features as an enabler with a
  measurable NFR and a trace to its typed artefact.
- The owning unit (C-02 / C-19), procedure map (PR-ARCH-09 / PR-ARCH-10) or the draft-versus-
  published state of those procedures is challenged.

## Authority (read first)

| What | Where |
|---|---|
| RCDA decision cycle, owning unit, procedure map and runway practice | [rcda-practice.md](../../../docs/plans/architecture/preliminary/rcda-practice.md) |
| Existing procedure drafts (PR-ARCH-01…PR-ARCH-08; PR-ARCH-09/10 are the authored draft map) | `docs/plans/procedures/architecture-and-pm-procedures.md` |
| Enabler kinds (`exploration`, `architecture`, `infrastructure`, `compliance`) | `migrations/0145_safe_work_items.sql` |
| Non-functional requirement shape (ISO/IEC 25010 `quality_attribute`, `target`, `measurement`, one scope) | `migrations/0148_safe_runway.sql` |
| Trace ends (`feature`, `architecture_artifact`) | `crates/store/src/trace_link.rs` |
| Requirements actions | `nonfunctional_requirements.create`, `nonfunctional_requirements.update`, `nonfunctional_requirements.get`, `nonfunctional_requirements.list` |
| ADR governed asset | `governed_asset(kind='adr')`, `governed_assets.compose`, `governed_assets.submit`, `governed_assets.get`, `governed_assets.list` |
| Architecture artefacts and links | `architecture.artifacts_create`, `architecture.artifacts_update`, `architecture.artifacts_link`, `architecture.artifacts_get`, `architecture.artifacts_list` |
| Feasibility and governance reads | `architecture.board_get`, `architecture.board_list`, `architecture.reviews_get`, `architecture.reviews_list` |
| Board and compliance gates | `architecture-board-operation`; the Board or owner decides, never the author |

## Decision rights

| This role decides | This role never decides |
|---|---|
| The risk-and-cost order of the architectural-concerns backlog | That a decision changes a contract, principle or deviation — the Board decides |
| The candidate solutions researched and the evidence recorded | A waiver acceptance or a compliance level |
| Whether a runway increment is a measurable NFR with a trace to its artefact | That a procedure is published or that a live runway backlog exists |
| Whether the recorded decision has its concern and evidence | Its own approval or a gate |

## Procedure

1. **Collect and prioritise concerns.** Put architectural concerns raised from delivery,
   incidents, reviews, risk and cost into one backlog; order it by **risk and cost** first so the
   most expensive or riskiest aspect is worked next. Name the concern and why it ranks where it
   does.
2. **Research possible solutions.** Investigate candidate solutions for the prioritised concern and
   record the options and trade-offs; a decision with no researched options is not an RCDA
   decision.
3. **Decide and record the architectural decision.** Record the chosen option as an ADR
   (`governed_assets.compose`, then `governed_assets.submit`) or a typed architecture artefact
   (`architecture.artifacts_create`, `architecture.artifacts_link`), with the concern and the
   evidence. When the decision changes a contract, a principle or a deviation, it passes the
   architecture governance gate through the Board (`architecture-board-operation`) — the author
   requests (`approvals.request`) and never signs.
4. **Carry the runway increment in delivery.** An architecture-runway improvement enters the
   product backlog as a `feature` with `enabler_kind='architecture'` beside the user features; the
   sprint backlog carries both and the solution increment carries the runway increment with the
   user features. Use `features.create` to create the enabler; never open a separate shadow
   backlog.
5. **Make the requirement measurable.** Create the `nonfunctional_requirement` with
   `nonfunctional_requirements.create`: an ISO/IEC 25010 `quality_attribute`, a non-blank `target`
   and `measurement`, and exactly one scope (programme, project or the enabler feature). An NFR
   with no measurable target is refused.
6. **Trace the enabler to the artefact.** Link the enabler `feature` to the typed
   `architecture_artifact` it builds through `trace_links.create` (both ends are admitted by
   `trace_link`). Read the chain back with `trace_links.list`.
7. **Report the procedure-map state honestly.** PR-ARCH-09 (RCDA decision cycle) and PR-ARCH-10
   (architecture runway) are authored procedure **drafts** under C-02/C-19 and owning unit C-U3;
   they are not published in the tenant and no live runway backlog is evidenced. Say so; never
   claim a publication or a live backlog that does not exist.

## Record

| Output | Where |
|---|---|
| Concerns backlog, options analysis and architectural decision (ADR) | `governed_asset(kind='adr')` via `governed_assets.compose` / `governed_assets.submit`, read by `governed_assets.get` / `governed_assets.list`; typed artefact via `architecture.artifacts_*` |
| Architecture enabler | a `feature` row with `enabler_kind='architecture'` (`features.create`) |
| Measurable NFR | a `nonfunctional_requirement` row (`nonfunctional_requirements.create`) |
| Trace | a `trace_link` from the enabler `feature` to the `architecture_artifact` (`trace_links.create`) |
| Practice and procedure map | [rcda-practice.md](../../../docs/plans/architecture/preliminary/rcda-practice.md) |

## Refusals

- **Refused: a concern is planned with no risk-and-cost priority; RCDA works the most expensive or
  riskiest aspect first.**
- **Refused: a decision is recorded with no researched options or evidence.**
- **Refused: a decision that changes a contract, a principle or a deviation is ratified by its
  author; it passes the Board/owner gate.**
- **Refused: an architecture-runway increment is placed in a separate shadow backlog; it is an
  `architecture` enabler feature carried beside user features.**
- **Refused: an NFR has no measurable `target`, no `measurement`, no ISO/IEC 25010
  `quality_attribute`, or more than one scope.**
- **Refused: an enabler has no `trace_link` to the typed `architecture_artifact` it builds.**
- **Refused: PR-ARCH-09 or PR-ARCH-10 is reported published, or a live runway backlog is claimed
  without evidence; the drafts are not published and the backlog is not evidenced.**
- Never invent a new table, a new action family, a procedure id outside the procedure map or an
  approval field.

## Handoffs

| When | Hand to |
|---|---|
| The decision needs the Board's decision or a waiver | `architecture-board-operation` / `programme-architect` |
| The artefact must be modelled (ArchiMate, UML, BPMN) | `archimate-modeller`, `uml-modeller`, `bpmn-modeller` |
| The typed artefact is missing a standard type or metadata | `artifact-taxonomy` |
| The procedure drafts must be published through the governed route | #3155 (RCDA procedure publication) |
| The enabler is delivered as a work package | `issue-create` / `project-manager` |

## Links

- [RCDA practice](../../../docs/plans/architecture/preliminary/rcda-practice.md)
- [Preliminary phase assessment](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md)
- [Governance baseline](../../../docs/plans/architecture/preliminary/governance-baseline.md)

## Verify

```bash
bash scripts/ci/tests/rcda_practice.sh RCDA.1
bash scripts/ci/tests/rcda_practice.sh RCDA.2
TOKEN=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' ~/.conveyor/<tenant>.token)
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.artifacts_list/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"input":{}}'
```
