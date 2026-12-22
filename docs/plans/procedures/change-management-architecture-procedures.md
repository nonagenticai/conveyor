---
document: procedures/change-management-architecture-procedures
status: draft — authored 2026-12-22; no procedure published live, no approval or owner row written
capability: change-management architecture (non-continuous; programmes and projects, MSP/SAFe)
owner_seat: programme_architect (programme level) and solution_architect (project level)
decision: owner direction 2026-12-22; DECISION-REGISTER.md R-15
---

# Change-management architecture procedures and artefact standard — drafts

This is the governance pack of the **change-management architecture capability**: the
architecture working inside the change machine — programmes (MSP) and projects/sprints/PIs
(SAFe) — following their processes and procedures, including just-in-time architecture and the
architecture runway. It is grounded in the Bevy conveyor game's change-management zone (T2
Central Change Management Office and Portfolio offices; T1 Programme offices; O2 Solution
architecture and project desks). The line-management pack is
[`line-management-architecture-procedures.md`](line-management-architecture-procedures.md); the
role split is [`../architecture/architecture-roles-and-capabilities.md`](../architecture/architecture-roles-and-capabilities.md).

The existing procedure drafts `PR-ARCH-01…14` in
[`architecture-and-pm-procedures.md`](architecture-and-pm-procedures.md) are re-seated to the
change-management capability where they belong (PR-ARCH-05, 09, 10, 11, 12, 13); this file
adds the three procedures the owner named: just-in-time architecture, the architecture runway
enabler intake and the programme architecture contract set-up.

## 1. Capability and seats

| Field | Value |
|---|---|
| Capability | change-management architecture (non-continuous) |
| Levels | programme / tranche (MSP), project / sprint / PI (SAFe) |
| Roles | `programme_architect` (programme level, active bound), `solution_architect` (project level, active bound), `system_architect` (system inside a delivery, active bound) |
| Boundaries | runs the change inside its programme or project; does **not** set the enterprise standard or plateau roadmap (line-management) |
| Approval | the Architecture Board / owner approves contracts, waivers and gates (`architecture.contracts_approve`, `architecture.board_decide`, `pm.route_gate`); a distinct reviewer records the compliance review |

## 2. Procedure catalogue

| id | Procedure | Capability | Lead seat | Trigger | Gates | Outputs |
|---|---|---|---|---|---|---|
| PR-ARCH-05 | State per tranche/project | change-management | programme manager (with programme/solution architect) | a tranche review is due, or a project state is challenged | sponsoring-group decision | state table, review record, minutes |
| PR-ARCH-09 | RCDA decision cycle | change-management | solution architect (with programme architect) | an architectural concern is raised or prioritised from delivery, an incident, a review, risk or cost | risk-and-cost priority; researched options; Board decision where a contract, principle or deviation changes | concern backlog item, options analysis, ADR, typed artefact, trace_link |
| PR-ARCH-10 | Architecture runway | change-management | solution architect (with programme architect) | a concern needs a runway improvement delivered beside user features | enabler feature accepted into the product/sprint backlog; NFR measurable; trace_link to the architecture_artifact | enabler `feature` row, `nonfunctional_requirement` row, trace_link, card |
| PR-ARCH-11 | Compliance review | change-management | programme architect | a project with a live delivery contract reaches its Phase-G design gate, or a deviation is found | one compliance level; distinct reviewer; Phase-G live delivery contract, review, SoI and waiver | compliance review row, waiver, finding/CAPA, Phase-G gate result |
| PR-ARCH-12 | Waiver and PDCA review calendar | change-management | programme architect | a compliance review records a deviation, a waiver reaches `reassessment_at`, or the review calendar is due | accepting owner, reason, cost/risk, reassessment date; owner distinct from reviewer; waiving actor not the requester | waiver row, reassessment dates, Board decision where required, renew/close receipt |
| PR-ARCH-13 | Phase advance | change-management | programme architect | a project is ready to close its open ADM phase and open the next | adopted profile; open phase order; one plateau's mandatory approved artefacts; live contract; Phase-G SoI/review/waiver; Phase-H one outcome | accepted phase node, next phase open, phase/plateau recorded |
| **PR-CMA-01** | **Just-in-time architecture decision (sprint/PI)** | change-management | solution architect | a sprint or PI raises an architectural concern that must be decided now | RCDA priority; evidence; Board decision only when a contract, principle or deviation changes; decision traced to the delivery contract/artefact | ADR (`adr-register`), typed artefact revision, trace_link, sprint/PI dependency note |
| **PR-CMA-02** | **Architecture runway enabler intake and traceability** | change-management | programme architect (programme backlog) / solution architect (sprint/PI backlog) | an approved architecture-runway improvement must enter the backlog beside user features | enabler feature accepted; measurable NFR (ISO/IEC 25010 attribute, non-blank target, one scope); trace_link to the architecture_artifact; capacity agreed with the programme/portfolio | enabler `feature` row (`enabler_kind`), `nonfunctional_requirement` row, runway ledger entry, trace_link, card |
| **PR-CMA-03** | **Programme architecture contract set-up (tranche)** | change-management | programme architect | a programme/tranche starts or a project needs its architecture contract chain | the contract kind decides the gate; distinct approver; Board decision under its charter; the live delivery contract is the Phase-G subject | live `architecture_contract` (SoAW / delivery contract / SoI / RfAW), Board decision ref, compliance method |

## 3. The new procedures

### PR-CMA-01 — Just-in-time architecture decision (sprint/PI)

- **Lead seat:** `solution_architect`; the `programme_architect` is consulted for programme-wide
  impact.
- **Steps:** (1) capture the concern in the sprint/PI with its risk and cost; (2) research the
  options and record the evidence; (3) run the RCDA decision cycle (PR-ARCH-09) inside the
  sprint/PI; (4) if the decision changes a contract, a principle or a deviation, escalate to the
  Architecture Board (a Board decision is theirs, never the architect's); (5) record the ADR
  (`adr-register`) and trace it to the delivery contract and the affected architecture
  artefact (`trace_links.create`); (6) note the dependency in the sprint/PI and the runway
  enabler it needs (PR-CMA-02).
- **Gates:** RCDA priority; evidence; Board decision where required; the decision is traced.
- **Outputs:** ADR, typed artefact revision, `trace_link`, sprint/PI dependency note.

### PR-CMA-02 — Architecture runway enabler intake and traceability

- **Lead seat:** `programme_architect` for the programme backlog; `solution_architect` for the
  sprint/PI backlog.
- **Steps:** (1) take the approved runway improvement (PR-ARCH-10) and confirm capacity with
  the programme/portfolio; (2) write the measurable NFR — ISO/IEC 25010 attribute, non-blank
  target and measurement, one scope; (3) create the enabler `feature` row with `enabler_kind`
  set and the `nonfunctional_requirement` row; (4) link the enabler to the
  `architecture_artifact` with `trace_links.create`; (5) record the runway ledger entry; (6)
  open the delivery card in the accepting backlog.
- **Gates:** enabler feature accepted into the backlog; measurable NFR; trace_link to the
  architecture_artifact exists; capacity agreed.
- **Outputs:** enabler `feature` row, `nonfunctional_requirement` row, runway ledger entry,
  `trace_link`, card.

### PR-CMA-03 — Programme architecture contract set-up (tranche)

- **Lead seat:** `programme_architect`.
- **Steps:** (1) identify the phase and plateau from the programme/tranche and project brief;
  (2) name the contract kind (`statement_of_architecture_work`, `delivery_contract`,
  `statement_of_intent`, `request_for_architecture`); (3) draft the contract and the mandatory
  artefacts the profile requires; (4) prepare the Board act (`architecture.contracts_request`,
  `architecture.board_decide`, then `architecture.contracts_approve` by a distinct approver);
  (5) read back the live approved contract; (6) hand the project to `solution_architect` for
  the delivery design and to the Phase-G review.
- **Gates:** the contract kind decides the gate; distinct approver; Board decision under its
  charter; the live delivery contract is the Phase-G subject.
- **Outputs:** live `architecture_contract`, Board decision ref, compliance method.

## 4. Artefact standard CMA-AS-1 — change-management architecture governance standard

| Field | Value |
|---|---|
| id | **CMA-AS-1** |
| owner | programme architect (contract chain, compliance, waiver) and solution architect (design artefacts, ADRs, runway enablers) propose; Board/owner approves |
| scope | programme and project architecture artefacts inside the change machine (MSP/SAFe) |
| seed rows | the 47 `artifact_type` rows (`crates/store/src/architecture.rs` `seed_standard_tx`); the four contract kinds; the `adr-register` and runway rows |
| categories | `statement-of-architecture-work`, `request-for-architecture-work`, `delivery-contract`, `statement-of-intent`, `architecture-analysis`, `architecture-design`, `architecture-artifact`, `architecture-artifact-instance`, `requirements-catalog`, `candidate-solutions`, `gap-analysis`, `compliance-review`, `waiver`, `adr-register`, `inception-analysis`, `phase-a`, `phase-g`, `phase-h` |
| required metadata | the common metadata of `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §3; contract bodies immutable once approved and changed only by `architecture.contracts_supersede`; a compliance review names exactly one level and the live delivery contract; a waiver names its accepting owner and reassessment date; a diagram carries `meta.viewpoint` and `document_id`; a catalog/matrix carries its entries |
| traceability | `trace_link` (19 ends, `crates/store/src/trace_link.rs`) — delivery contract, architecture artefacts, campaign, benefit profile, strategy set; a goal is a `model_element` of kind `goal`, not a separate end type; a runway enabler links `feature` → `nonfunctional_requirement` → `architecture_artifact` |
| gate | design gate `pm.route_gate` against the live approved delivery contract; the Phase-G gate; the SAFe PI gate where the delivery runs a PI cadence |

Diagram and BDD authoring: [`diagram-development-procedures.md`](diagram-development-procedures.md) binds the seeded diagram keys and BDD artefacts to their family, lead role, skill, procedure (PR-DIAG-01…04) and gates; the output-standard categories above are document categories (authored and published through `documents.compose` / `documents.publish` by `standards-author`), a different namespace from the 47 seeded `artifact_type` rows.

### Gherkin

```gherkin
Feature: Change-management architecture assigns its procedures, artifacts and standards

  @verify=ARCHROLE.CMA.1
  Scenario: A just-in-time architecture decision is led by the solution architect
    Given a sprint or PI that raises an architectural concern and PR-CMA-01
    When the procedure's seat, gates and outputs are read
    Then the lead seat is solution_architect, the decision is an ADR traced to the delivery contract/artefact, and the Board decides only when a contract, principle or deviation changes

  @verify=ARCHROLE.CMA.2
  Scenario: An architecture-runway enabler enters the backlog with a measurable NFR and a trace link
    Given PR-CMA-02 and an approved architecture-runway improvement
    When the enabler is assessed
    Then an enabler feature row, a measurable nonfunctional_requirement row and a trace_link to the architecture_artifact are required before acceptance

  @verify=ARCHROLE.CMA.3
  Scenario: A programme sets up its architecture contract chain inside its tranche under CMA-AS-1
    Given PR-CMA-03 and a programme tranche
    When the contract chain is prepared
    Then the contract kind decides the gate, a distinct approver approves, and the live delivery contract is the Phase-G subject
```

Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.CMA.1 — PR-CMA-01 just-in-time architecture decision.
Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.CMA.2 — PR-CMA-02 architecture runway enabler intake and traceability.
Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.CMA.3 — PR-CMA-03 programme architecture contract set-up.

## 5. What this does not claim

- No procedure is published (`procedures.publish` pending, an owner/Board act); no live
  contract, review, waiver, approval or runway row is written.
- The live `programme_architect` role is an active bound role (2026-12-22; role-text evidence agent_id null, live-pending); the
  playbook is the harness skill `programme-architect`.
- The architecture runway enabler's rows are created through the tenant's existing
  `feature`, `nonfunctional_requirement` and `trace_link` aggregates; no new table or action is
  introduced by this draft.
