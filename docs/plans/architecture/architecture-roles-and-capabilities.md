---
document: architecture/architecture-roles-and-capabilities
title: Architecture roles — line-management and change-management capabilities
status: draft — authored locally; no procedure published live, no approval or owner row written
owner: enterprise-architect (proposed seat; the Board/owner approves)
category: architecture-design
decision: owner direction 2026-12-22 (session plan); DECISION-REGISTER.md R-15
---

# Architecture roles and capabilities — line-management and change-management

This document splits the single generalist `architect` into the four architecture roles the
owner named on 2026-12-22 — **strategic, enterprise (with domain and system roles),
programme, solution (project)** — and gives conveyor two architecture capabilities, each with
its own governance pack (processes, procedures, artefact standard):

1. the **line-management architecture capability** — continuous, at the strategic and tactical
   levels of the organisation, as depicted on the Bevy conveyor game's Strategic 2/1 and
   Tactical 2/1 floors;
2. the **change-management architecture capability** — non-continuous, working inside
   programmes and projects following MSP/SAFe processes and procedures, including just-in-time
   architecture and the architecture runway.

It is grounded in the game's building (`gemba-cinematic-ui` worktree
`crates/walk-game/data/building.json`), the recorded direction R-15
(`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1a: line management
(continuous) beside the architecture/portfolio/programme/project change machine
(non-continuous)), the existing 14 architecture procedure drafts
(`docs/plans/procedures/architecture-and-pm-procedures.md`), the artefact standard
(`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`) and the 41 seeded
`artifact_type` rows (`crates/store/src/architecture.rs:722`).

**Status.** Every procedure and standard named here is a **draft**. The T17 authoring route
(`docs/SPEC_V2.md` §5.7) publishes a procedure only after a distinct approver's review; no
`procedures.publish` row, live artefact, owner or approval is written by this document.

## 1. The four architecture roles

The runtime keys are the seeded job keys in `seed/organisation.json`; the skills are the Claude
Code playbooks in `.claude/skills/`.

| Role | Game floor / room | Capability | Mandate | Runtime key | Skill |
|---|---|---|---|---|---|
| **Strategic architect** | S2 Strategic 2: Executive council, Business Model Canvas, Operating model, Go-to-market; S1 | Line-management (strategic) | Turns strategic intent into the strategic architecture: drivers→capabilities→value streams→target; business model, operating model, go-to-market, three-horizon and enterprise-continuum artefacts | `strategic_architect` (active) | `strategic-architect` |
| **Enterprise architect** | S1 Strategic 1: Enterprise architecture, Architecture Board; T2 | Line-management (strategic + tactical) | Owns the enterprise architecture baseline and target, the gap closure, the plateau/tranche roadmap, the tailored ADM profile, the taxonomy and artefact standard, the repository, the governance calendar, maturity/skills and Board support | `enterprise_architect` (active) | `enterprise-architect` |
| **Programme architect** | T2 Tactical 2: Central Change Management Office, Portfolio offices; T1: Programme offices | Change-management (programme, MSP) | Runs the architecture contract chain inside a programme/tranche: Statement of Architecture Work, Request for Architecture Work, delivery contract, phase advance, Phase-G compliance review, waiver/PDCA, just-in-time architecture decisions and the runway at programme level | `programme_architect` (active) | `programme-architect` |
| **Solution (project) architect** | O2 Operations 2: Solution architecture, project desks | Change-management (project, SAFe) | Designs one delivery: analysis and architecture inception, options, typed artefacts, delivery contract request, RCDA decision cycle, just-in-time architecture in the sprint/PI, architecture-runway enabler intake | `solution_architect` (active) | `solution-architect` |

**Domain and system roles** (activated 2026-12-22 as active bound `internal_agent` jobs):
`domain_architect` (O2 Domain architecture — a bounded domain's baseline/target and standards
conformance, under the enterprise architect) and `system_architect` (a system's architecture
inside a delivery, under the solution architect).

**Relationship to the existing generic `architect` role.** `architect` stays a bound runtime
role and keeps its existing grants (the route `preliminary_agent_roles.sh` asserts); it is the
general architecture-practice seat. The split adds the two line-management roles named above;
where `architect` and `enterprise_architect` both hold an enterprise-governance action, the
enterprise architect is the capability's owner and `architect` remains the generalist route.

**Separation of duties (unchanged).** Every role prepares; none approves its own artefact,
contract, review or waiver. Approval or decision stays with `architecture.artifacts_approve`,
`architecture.contracts_approve`, `architecture.board_decide`, `approvals.decide` under the
Board's charter (`docs/plans/architecture/preliminary/governance-baseline.md` §1) — never in
a preparer role's allowlist (`seed/role-agents.json` `role_text` "must not call" clauses).

## 2. Capability 1 — Line-management architecture (continuous)

**Definition.** The organisation's standing architecture practice at the strategic and tactical
levels. It is always on: it does not wait for a project; it sets and maintains the strategic
architecture, the enterprise baseline/target, the standards and the roadmap that projects
consume.

**Role owners.** `strategic_architect` (strategic level), `enterprise_architect` (strategic and
tactical levels; `domain_architect`, `system_architect`).

**Processes and procedures.** Existing procedure drafts re-seated to the line-management roles,
plus new drafts in §4; the full capability pack is
[`docs/plans/procedures/line-management-architecture-procedures.md`](../procedures/line-management-architecture-procedures.md):

| Procedure | Name | Capability | Lead seat | Gates | Outputs |
|---|---|---|---|---|---|
| PR-ARCH-01 | Capability modelling | Line-management | enterprise architect | model validation; artefact approval by a distinct approver | capability rows, model revision, typed artefact |
| PR-ARCH-02 | Resource-gap analysis | Line-management | enterprise architect | Board decision on severity; artefact approval | gap matrix, severity rows, escalation |
| PR-ARCH-03 | Current-state architecture | Line-management | enterprise architect | artefact approval; baseline acceptance | as-is artefact + entries, published document |
| PR-ARCH-04 | Future-state and gap closure | Line-management | enterprise architect | contract approval; Board decision; artefact approval | target artefact, gap-closure matrix |
| PR-ARCH-06 | Plateau planning | Line-management | enterprise architect (with programme manager) | Board ratification; programme baseline approval | plateau artefact, roadmap |
| PR-ARCH-07 | Service catalogue and service BDD | Line-management | enterprise architect | Definition of Ready; contract approval | catalogue artefact, service spec |
| PR-ARCH-08 | Studio publication and verification | Line-management | enterprise architect | publication approval; live read-back by a fresh verifier | published documents |
| PR-ARCH-14 | Board lifecycle | Line-management | enterprise architect | draft cannot govern; own approved board decision convenes | governance_body row, sitting decisions |
| **PR-LMA-01** | Strategic architecture review | Line-management | strategic architect | Board/owner review; artefact approval | strategic architecture artefact (BMC/OM/GTM/horizons/continuum), strategic roadmap |
| **PR-LMA-02** | Enterprise architecture standard and principles governance | Line-management | enterprise architect | artefact approval by a distinct approver; principles citation lint | ADM profile, artefact standard, principles catalogue/governance log |
| **PR-LMA-03** | Architecture governance calendar and maturity cycle | Line-management | enterprise architect | Board/owner acceptance of the calendar and maturity plan | review calendar, maturity (9 dimensions) and skills (7 categories) assessments, dated target plan |

**Artefact standard — LMA-AS-1 (line-management architecture governance standard).**

- **Owner**: `enterprise_architect` proposes; the Board/owner approves (`architecture.artifacts_approve`
  by a distinct approver).
- **Artefact families and categories** (`seed/output-standard.json`, 93 categories):
  `architecture-principles`, `adm-profile`, `artifact-standard`, `architecture-governance-log`,
  `architecture-capability`, `architecture-analysis`, `architecture-design`,
  `architecture-artifact`, `architecture-artifact-instance`, `maturity-assessment`,
  `skills-assessment`, `phase-preliminary`, `phase-a`, `phase-b`, `phase-c`, `phase-d`,
  `phase-e`, `phase-f`, `candidate-solutions`, `gap-analysis`, `benefits-diagram`,
  `project-context-diagram`, `business-model-canvas`, `target-operating-model`, `go-to-market`,
  `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`,
  `strategic-workshop-sequence`.
- **Required metadata**: the common metadata of
  `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §3 (owner, reviewer,
  review date, version, purpose, stakeholders, scope, project, published document; diagram
  `meta.viewpoint` + `document_id`; entries for catalog/matrix) and the seeded `artifact_type`
  row for the artefact (`seed_standard_tx`, 47 rows).
- **Traceability**: `trace_link` to the capability/value-stream/goal it serves; principle
  citations via `capability.meta.principles` and the `AP-01…AP-33` entries.
- **Gate**: the ADM phase-gate rule (`architecture.phases_advance` / `phase_progress`) for any
  phase-marked artefact; an unreviewed or stale-bound artefact refuses.

## 3. Capability 2 — Change-management architecture (non-continuous)

**Definition.** The architecture working inside the change machine — programmes (MSP) and
projects/sprints/PIs (SAFe) — following their processes and procedures. It delivers the
architecture just in time for the change and feeds the runway enablers that keep the change
machine fed.

**Role owners.** `programme_architect` (programme/tranche level), `solution_architect`
(project/sprint/PI level).

**Processes and procedures.** Existing procedure drafts re-seated, plus three new drafts (§4); the
full capability pack is
[`docs/plans/procedures/change-management-architecture-procedures.md`](../procedures/change-management-architecture-procedures.md):

| Procedure | Name | Capability | Lead seat | Gates | Outputs |
|---|---|---|---|---|---|
| PR-ARCH-05 | State per tranche/project | Change-management | programme manager (with programme/solution architect) | sponsoring-group decision (continue/pause/stop) | state table, review record |
| PR-ARCH-09 | RCDA decision cycle | Change-management | solution architect (with programme architect) | risk-and-cost priority; researched options; Board decision where a contract, principle or deviation changes | architectural concern, options, ADR, typed artefact, trace_link |
| PR-ARCH-10 | Architecture runway | Change-management | solution architect (with programme architect) | enabler feature accepted into the product/sprint backlog; NFR measurable; trace_link to the architecture_artifact | enabler `feature` row, `nonfunctional_requirement` row, trace_link, card |
| PR-ARCH-11 | Compliance review | Change-management | programme architect | one compliance level; distinct reviewer; Phase-G live delivery contract, review, SoI, waiver | compliance review row, waiver, finding/CAPA, Phase-G gate result |
| PR-ARCH-12 | Waiver and PDCA review calendar | Change-management | programme architect | accepting owner, reason, cost/risk, reassessment date; owner distinct from reviewer; waiving actor not the requester | waiver row, reassessment calendar dates, Board decision where required |
| PR-ARCH-13 | Phase advance | Change-management | programme architect | adopted profile; open phase order; one plateau's mandatory approved artefacts; live contract; Phase-G SoI/review/waiver; Phase-H one outcome | accepted phase node, next phase open |
| **PR-CMA-01** | Just-in-time architecture decision (in the sprint/PI) | Change-management | solution architect | RCDA priority; evidence; Board decision only when a contract, principle or deviation changes; the decision traced to the delivery contract/artefact | ADR (`adr-register`), typed artefact revision, trace_link, sprint/PI dependency note |
| **PR-CMA-02** | Architecture runway enabler intake and traceability | Change-management | programme architect (programme backlog) / solution architect (sprint/PI backlog) | enabler feature accepted; measurable NFR (ISO/IEC 25010 attribute, non-blank target, one scope); trace_link to the architecture_artifact; capacity agreement with the programme/portfolio | enabler `feature` row (`enabler_kind`), `nonfunctional_requirement` row, runway ledger entry, trace_link, card |
| **PR-CMA-03** | Programme architecture contract set-up (tranche) | Change-management | programme architect | the contract kind decides the gate; distinct approver; Board decision under its charter; the live delivery contract is the Phase-G subject | live `architecture_contract` (SoAW/SoI/RfAW/delivery contract), Board decision ref, compliance method |

**Artefact standard — CMA-AS-1 (change-management architecture governance standard).**

- **Owner**: `programme_architect` (contract chain, compliance, waiver) and `solution_architect`
  (design artefacts, ADRs, runway enablers) propose; the Board/owner approves.
- **Artefact families and categories**: `statement-of-architecture-work`,
  `request-for-architecture-work`, `delivery-contract`, `statement-of-intent`,
  `architecture-analysis`, `architecture-design`, `architecture-artifact`,
  `architecture-artifact-instance`, `requirements-catalog`, `candidate-solutions`,
  `gap-analysis`, `compliance-review`, `waiver`, `adr-register`, `phase-a`, `phase-g`,
  `phase-h`, `inception-analysis`.
- **Required metadata**: as LMA-AS-1 (the common metadata standard + `artifact_type` row +
  entries/viewpoint rules); contract bodies are immutable once approved and change by
  `architecture.contracts_supersede`; a compliance review names exactly one level and the live
  delivery contract; a waiver names its accepting owner and reassessment date.
- **Traceability**: `trace_link` ends per `crates/store/src/trace_link.rs` (19 ends) — the
  delivery contract, architecture artefacts, campaign, benefit profile, strategy set; the
  runway enabler links `feature` → `nonfunctional_requirement` → `architecture_artifact`.
- **Gate**: the design gate `pm.route_gate` against the live approved delivery contract; the
  Phase-G gate; the T20/SAFe PI gate where the delivery runs a PI cadence.

## 4. New procedure drafts (Gherkin)

These continue the `architecture-and-pm-procedures.md` draft set; they are NOT published
procedure rows. Owner seat is the split role named above; no approval or waiver row is invented.

```gherkin
Feature: Line-management architecture assigns its procedures, artifacts and standards

  @verify=ARCHROLE.LMA.1
  Scenario: A strategic architecture review is led by the strategic architect
    Given the line-management capability and its strategic architecture procedure PR-LMA-01
    When the procedure's owner seat and gates are read
    Then the lead seat is strategic_architect, the Board/owner approves, and the output is a strategic architecture artefact with the standard's metadata

  @verify=ARCHROLE.LMA.2
  Scenario: The enterprise architecture standard and principles governance is owned by the enterprise architect
    Given the line-management capability and PR-LMA-02 with artefact standard LMA-AS-1
    When the procedure's owner seat, gates and standard categories are read
    Then the lead seat is enterprise_architect, the Board/owner approves by a distinct approver, and the standard names its categories and required metadata

  @verify=ARCHROLE.LMA.3
  Scenario: The governance calendar and maturity cycle is owned by the enterprise architect
    Given the line-management capability and PR-LMA-03
    When the procedure's owner seat, gates and outputs are read
    Then the lead seat is enterprise_architect and the outputs are the review calendar and maturity/skills assessments

  @verify=ARCHROLE.LMA.4
  Scenario: The strategic-architecture artefacts have grounded output-standard categories
    Given the seven strategic-artefact categories and seed/output-standard.json
    When the categories, their templates and LMA-AS-1 are read
    Then business-model-canvas, target-operating-model, go-to-market, three-horizon-planning, enterprise-continuum, swot-balanced-scorecard and strategic-workshop-sequence each exist as a category with a template and required headings, LMA-AS-1 names them, and an unanswered template cell stays GAP
```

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

## 5. Role ↔ procedure ↔ artefact-standard ownership

| Capability | Roles | Procedures | Artefact standard |
|---|---|---|---|
| Line-management (continuous; strategic + tactical) | `strategic_architect`, `enterprise_architect`, `domain_architect` | PR-ARCH-01, 02, 03, 04, 06, 07, 08, 14; PR-LMA-01, 02, 03 | **LMA-AS-1** |
| Change-management (non-continuous; programme + project) | `programme_architect`, `solution_architect`, `system_architect` | PR-ARCH-05, 09, 10, 11, 12, 13; PR-CMA-01, 02, 03 | **CMA-AS-1** |

**Game mapping.** S2 Strategic 2 (C-level; BMC, OM, GTM) → strategic architect. S1 Strategic 1
(Enterprise architecture, Architecture Board) → enterprise architect. T2 Tactical 2 (Central
change office, Portfolio offices) and T1 (Programme offices) → programme architect. O2
(Domain architecture, Solution architecture, project desks) → domain architect (line
management); solution architect and system architect (change management).

**Seed.** `seed/organisation.json` carries the active jobs `strategic_architect`, `enterprise_architect`,
`programme_architect`, `domain_architect`, `system_architect`, `solution_architect` and
`architect`. `seed/role-dispositions.json` disposes the active roles as `bound` and
`seed/role-agents.json` carries their role text and allowlists.
`scripts/ci/tests/architecture_roles_split.sh` asserts this document's procedures, standards,
roles, dispositions, skills and CLAUDE.md rows statically.

## 6. What this does not claim

- No procedure is published (`procedures.publish` pending, owner/Board act); no live
  `architecture_artifact`, contract, approval or waiver row is written.
- The strategic-artefact categories for Business Model Canvas, target operating model,
  go-to-market, three-horizon planning, Enterprise Continuum, SWOT and Balanced Scorecard, and
  the strategic-workshop sequence were added to `seed/output-standard.json` on 2026-12-22 as
  grounded templates (`business-model-canvas`, `target-operating-model`, `go-to-market`,
  `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`,
  `strategic-workshop-sequence`); templates only, no live artefact or approval row is claimed —
  the #3116 Table C gap is closed.
- No live agent rows are created: the role texts and the role-text evidence carry `agent_id`
  null (live-pending), and the migration-free seed change awaits the owner-approved re-seed.
- The runtime `seed_organisation` counts and the agent-wiring census change with the three added
  active roles (programme, domain and system) and are updated in the same change; a live re-seed is
  owner-approved and pending.
