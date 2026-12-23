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
(`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`) and the 64 seeded
`artifact_type` rows (`crates/store/src/architecture.rs` `seed_standard_tx`).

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
This is an enforced governance rule (AP-03 dual control): `approvals.decide` enforces
requester ≠ approver and dual control; `architecture.contracts_approve` refuses the requester
(`409 requester_is_approver`) and `architecture.artifacts_approve` refuses the artefact's author
(`409 requester_is_approver`; a legacy row with no recorded author is allowed through, as for a
legacy contract with no recorded requester).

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
- **Namespace**: those 93 output-standard categories are **document categories** (authored and
  published through `documents.compose` / `documents.publish` by `standards-author`); they are a
  different namespace from the 64 seeded `artifact_type` rows (`seed_standard_tx`, keyed
  `catalog`, `matrix`, `diagram`, `principles_catalog`). The seven strategic categories
  (`business-model-canvas`, `target-operating-model`, `go-to-market`, `three-horizon-planning`,
  `enterprise-continuum`, `swot-balanced-scorecard`, `strategic-workshop-sequence`) are document
  templates in `seed/output-standard.json`, not `artifact_type` rows.
- **Required metadata**: the common metadata of
  `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §3 (owner, reviewer,
  review date, version, purpose, stakeholders, scope, project, published document; diagram
  `meta.viewpoint` + `document_id`; entries for catalog/matrix) and the seeded `artifact_type`
  row for the artefact (`seed_standard_tx`, 64 rows).
- **Traceability**: `trace_link` to the capability and value-stream ends, and to the goal
  `model_element` it serves (there is no `goal` end type — a goal is a `model_element` of kind
  `goal`); principle citations via `capability.meta.principles` and the `AP-01…AP-33` entries.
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
  `phase-h`, `inception-analysis`. These are output-standard **document categories** (authored
  and published through `documents.compose` / `documents.publish` by `standards-author`), a
  different namespace from the 64 seeded `artifact_type` rows.
- **Required metadata**: as LMA-AS-1 (the common metadata standard + `artifact_type` row +
  entries/viewpoint rules); contract bodies are immutable once approved and change by
  `architecture.contracts_supersede`; a compliance review names exactly one level and the live
  delivery contract; a waiver names its accepting owner and reassessment date.
- **Traceability**: `trace_link` ends per `crates/store/src/trace_link.rs` (19 ends) — the
  delivery contract, architecture artefacts, campaign, benefit profile, strategy set; a goal is
  a `model_element` of kind `goal`, not a separate end type; the runway enabler links `feature`
  → `nonfunctional_requirement` → `architecture_artifact`.
- **Gate**: the design gate `pm.route_gate` against the live approved delivery contract; the
  Phase-G gate; the T20/SAFe PI gate where the delivery runs a PI cadence.

## 4. New procedure drafts — acceptance scenarios (cross-reference)

These continue the `architecture-and-pm-procedures.md` draft set; they are NOT published
procedure rows. Owner seat is the split role named above; no approval or waiver row is invented.

The canonical Gherkin for the seven new procedure scenarios is defined once, in the two capability
packs:

- `@verify=ARCHROLE.LMA.1`, `ARCHROLE.LMA.2`, `ARCHROLE.LMA.3`, `ARCHROLE.LMA.4` —
  [`line-management-architecture-procedures.md`](../procedures/line-management-architecture-procedures.md)
  §3–§4 and its **Gherkin** block.
- `@verify=ARCHROLE.CMA.1`, `ARCHROLE.CMA.2`, `ARCHROLE.CMA.3` —
  [`change-management-architecture-procedures.md`](../procedures/change-management-architecture-procedures.md)
  §3–§4 and its **Gherkin** block.

A single `@verify` id has one scenario body in the repository; this document keeps no duplicate
block. `bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.1`–`ARCHROLE.CMA.3` runs
those scenarios.

## 5. Role ↔ procedure ↔ artefact-standard ownership

| Capability | Roles | Procedures | Artefact standard |
|---|---|---|---|
| Line-management (continuous; strategic + tactical) | `strategic_architect`, `enterprise_architect`, `domain_architect` | PR-ARCH-01, 02, 03, 04, 06, 07, 08, 14; PR-LMA-01, 02, 03 | **LMA-AS-1** |
| Change-management (non-continuous; programme + project) | `programme_architect`, `solution_architect`, `system_architect` | PR-ARCH-05, 09, 10, 11, 12, 13; PR-CMA-01, 02, 03 | **CMA-AS-1** |

**Diagram and BDD authoring.** The 39 seeded diagram keys and the BDD acceptance artefacts are
owned through `PR-DIAG-01…04` as mapped in §7. The modelling skills `archimate-modeller`,
`uml-modeller` and `bpmn-modeller` (and `bdd-delivery`) are the execution playbooks of the named
lead roles — harness-only skills, not seeded jobs and not seed role-agent rows.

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
- The modelling skills `archimate-modeller`, `uml-modeller` and `bpmn-modeller` and the
  `bdd-delivery` skill are harness playbooks executed by the named lead roles; they are not
  seeded runtime jobs or seed role-agent rows. `PR-DIAG-01…04` are drafts like the rest: no live
  procedure, model publication, artefact or approval row is claimed.
- The seed role allowlists, organisation grants, skill frontmatter, role texts and role-text
  evidence were reconciled against the skill-mandated and `PR-DIAG-01…04` action set on
  2026-12-23 (§7.1); the three destructive grants previously held by `strategic_architect` were
  removed and approval/decision actions remain forbidden.

## 7. Diagram authoring ownership

This is the role view of the diagram and BDD authoring matrix in
[`diagram-development-procedures.md`](../procedures/diagram-development-procedures.md) §1; the two
must agree key-for-key. The seeded standard has 64 `artifact_type` rows, of which 39 are `diagram`
(32 ArchiMate 3.2, 6 UML 2.5.1, 1 BPMN 2.0). Lead roles are seeded job keys in
`seed/organisation.json`. The three modelling skills `archimate-modeller`, `uml-modeller` and
`bpmn-modeller` (and `bdd-delivery` for `PR-DIAG-04`) are the execution playbooks of the named
lead roles, not seed agent rows.

| Family / seeded key group | Lead role | Supporting role(s) | Modelling skill | Procedure | When / trigger | Gate |
|---|---|---|---|---|---|---|
| **ArchiMate 3.2 — mandatory keys**: `principle_derivation`, `principle_realization` (preliminary/psa); `solution_concept` (a/psa); `business_capability_map` (b/hld); `project_context_diagram`, `benefits_diagram` (e/hld) | `enterprise_architect` | `strategic_architect` for Motivation/Strategy views (`principle_derivation`, `principle_realization`, `business_capability_map`, `benefits_diagram`); `domain_architect` (bounded domain); `system_architect` (system inside a delivery); `solution_architect` (delivery design option) | `archimate-modeller` | PR-DIAG-01 | Phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement (`architecture.profile_get` `standard[]` row at the project's phase/plateau) | Mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; 61-kind / 11-relationship profile and registry-matrix legality; render `graph_hash` = publish `content_hash` |
| **ArchiMate 3.2 — optional b/hld keys**: `business_footprint`, `functional_decomposition`, `value_stream_stages`, `organization`, `business_process_cooperation`, `product` | `enterprise_architect` | `strategic_architect` for Strategy views (`value_stream_stages`); `domain_architect`; `system_architect`; `solution_architect` | `archimate-modeller` | PR-DIAG-01 | Tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| **ArchiMate 3.2 — optional c/hld keys**: `conceptual_data`, `logical_data`, `data_dissemination`, `application_communication`, `process_application_realization`, `application_migration`, `software_distribution`, `application_cooperation`, `application_structure`, `application_usage`, `service_realization` | `enterprise_architect` | `domain_architect`; `system_architect`; `solution_architect` | `archimate-modeller` | PR-DIAG-01 | Tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| **ArchiMate 3.2 — optional d/hld keys**: `platform_decomposition`, `processing`, `environments_locations`, `physical` | `enterprise_architect` | `domain_architect`; `system_architect`; `solution_architect` | `archimate-modeller` | PR-DIAG-01 | Tenant profile names the key at d/hld, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| **ArchiMate 3.2 — optional a/psa keys**: `requirements_realization`, `strategy`, `outcome_realization`, `resource` | `enterprise_architect` | `strategic_architect` for Motivation/Strategy views; `domain_architect`; `system_architect`; `solution_architect` | `archimate-modeller` | PR-DIAG-01 | Tenant profile names the key at a/psa, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| **ArchiMate 3.2 — optional preliminary/psa keys**: `layered` | `enterprise_architect` | `domain_architect`; `system_architect`; `solution_architect` | `archimate-modeller` | PR-DIAG-01 | Tenant profile names the key at preliminary/psa, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| **UML 2.5.1 — `business_use_case`** (b/hld, optional) | `enterprise_architect` | `domain_architect`; `system_architect`; `solution_architect` | `uml-modeller` | PR-DIAG-02 | Tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of the eight families (`class`, `package`, `component`, `use_case`, `sequence`, `activity`, `state_machine`, `deployment`); endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| **UML 2.5.1 — `application_use_case`, `class_diagram`, `sequence_diagram`, `component_diagram`, `package_diagram`** (c/hld, optional) | `solution_architect` (with `system_architect` where a system's architecture) | `system_architect` | `uml-modeller` | PR-DIAG-02 | Tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | Gates only when the tenant profile names it; `meta.diagram_kind` one of the eight families; endpoint rules (`include`/`extend` use_case → use_case, `message` lifeline → lifeline, `realization` → interface or component); `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| **BPMN 2.0 — `process_flow`** (b/hld, optional) | `programme_architect` (programme/tranche; `solution_architect` for a project delivery process) | `solution_architect`; `system_architect` where a system's architecture is in scope | `bpmn-modeller` | PR-DIAG-03 (Route A model graph; Route B procedure ingestion) | Tenant profile names `process_flow` at b/hld, or a programme/tranche governed procedure or project delivery process needs its route (gates only when named) | Gates only when the tenant profile names it; Route B human review gate (`procedures.review_source` by a person, no self-review; `approvals.decide` where a converted SOP is published); BPMN flow legality rules in `models.validate` and XSD/semantic validation (`scripts/ci/bpmn-validate.py`); `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| **BDD — Service BDD** (service work-package spec; not a seeded `artifact_type`; document categories in `seed/output-standard.json`) | `enterprise_architect` | `standards-author` for the document; `business-analyst` for the inception context | `bdd-delivery` | PR-DIAG-04 (service BDD, PR-ARCH-07 step 4) | A capability has no service contract, or a service needs its BDD before delivery (PR-ARCH-07 step 4), after the capability/service model is approved | `cards.spec_put` / `cards.spec_get`; `422 work_package_scenarios_missing` / `422 work_package_dor_unmet`; PR contract and scenario-attest; PR-ARCH-07 contract approval |
| **BDD — Delivery-item BDD** (unit issue / card work-package spec; not a seeded `artifact_type`) | Authoring role of the unit/card (a seeded job key; e.g. `solution_architect`, or `product_owner` for a card spec) | `quality-manager` for the independent verdict | `bdd-delivery` | PR-DIAG-04 (delivery-item BDD) | Every delivery unit issue and every card work-package spec; an artefact/diagram is reviewable only with its BDD acceptance scenarios authored (ordering rule) | `cards.spec_put` / `cards.spec_get`; `422 work_package_scenarios_missing` / `422 work_package_dor_unmet` / `422 work_package_evidence_unmet`; PR contract (`pr_contract.py`) and scenario-attest (`scenario_attest.py`) |

**Unseeded strategy-architect keys — not diagrams.** `stakeholder_map` (seeded at a/psa,
mandatory) is a **matrix** and `driver_goal_objective` (seeded at a/psa, mandatory) is a
**catalog**; both are authored through the `standards-author` entries route
(`architecture.artifacts_create` with entries, `document_id` or `contract_id`), led by
`strategic_architect` under PR-LMA-01. `value_stream_map` is **not seeded** — no `artifact_type`
row exists for it; the seeded value-stream diagram key is `value_stream_stages` above.

### 7.1 Role allowlist reconciliation (reconciled, measured 2026-12-23)

Measured against `seed/role-agents.json` `allowed_actions` (mirrored in `seed/organisation.json`
`definition.grants` and the role text), each `.claude/skills/<role>/SKILL.md` frontmatter and
`docs/evidence/agent-wiring/role-text.json`. Every action named by the six skills and by
`PR-DIAG-01…04` exists in the action registry (`crates/actions/src`). For all six roles the seed
allowlist, organisation grants, skill frontmatter, role text and role-text evidence are equal.
Approval and decision actions (`architecture.artifacts_approve`, `architecture.contracts_approve`,
`architecture.board_decide`, `architecture.board_sit_decide`, `approvals.decide`) remain forbidden,
and no role holds a destructive grant. **No named action is absent from the registry.**

| Role | Before (seed = grants = skill) | Actions added | Destructive actions removed | After (seed = grants = skill = role-text evidence) |
|---|---|---|---|---|
| `strategic_architect` | 53 | 16: `architecture.profile_get`; `cards.spec_get`, `cards.spec_put`; `documents.create`, `documents.get`, `documents.list`, `documents.publish`, `documents.request_publish`, `documents.update`; `model_views.create`, `model_views.generate`, `model_views.get`, `model_views.list`, `model_views.update`; `view_connections.create`, `view_objects.create` — PR-DIAG-01 steps 1/4/8 and PR-DIAG-04 | 3: `architecture.artifacts_delete`, `models.delete`, `trace_links.delete` | 66 |
| `enterprise_architect` | 70 | 5: `cards.spec_get`, `cards.spec_put`, `documents.publish`, `models.publish`, `trace_links.create` — PR-DIAG-01/02 steps 6/8 and PR-DIAG-04 | 0 | 75 |
| `domain_architect` | 66 | 4: `documents.create`, `documents.publish`, `documents.request_publish`, `models.publish` — PR-DIAG-01 steps 6/8 | 0 | 70 |
| `programme_architect` | 60 | 15: `documents.create`, `documents.publish`, `documents.request_publish`; `model_views.create`, `model_views.generate`, `model_views.get`, `model_views.list`, `model_views.update`; `models.create`, `models.publish`; `procedures.ingest_process`, `procedures.publish`, `procedures.review_source`; `view_connections.create`, `view_objects.create` — PR-DIAG-01 and PR-DIAG-03 | 0 | 75 |
| `system_architect` | 56 | 10: `documents.create`, `documents.publish`, `documents.request_publish`; `model_views.create`, `model_views.generate`, `model_views.update`; `models.create`, `models.publish`; `view_connections.create`, `view_objects.create` — PR-DIAG-01/02 steps 2/4/6/8 | 0 | 66 |
| `solution_architect` | 37 (role-text evidence was 33) | 21: `architecture.artifacts_supersede`; `cards.spec_put`; `documents.create`, `documents.publish`, `documents.request_publish`; `model_elements.create`, `model_relationships.create`; `model_views.create`, `model_views.generate`, `model_views.get`, `model_views.list`, `model_views.update`; `models.create`, `models.publish`, `models.render`; `procedures.ingest_process`, `procedures.publish`, `procedures.review_source`; `trace_links.create`; `view_connections.create`, `view_objects.create` — PR-DIAG-01/02/03/04 | 0 | 58 |

Notes:

- `strategic_architect` held three destructive grants (`architecture.artifacts_delete`,
  `models.delete`, `trace_links.delete`); they were removed from the seed allowlist, the
  organisation grants, the skill frontmatter and the role text so no architecture role holds a
  destructive grant. The role authors and links; it does not delete.
- `solution_architect` role-text evidence listed 33 actions (it lacked `architecture.board_get`,
  `architecture.board_list`, `architecture.profile_get` and `architecture.waivers_list`); the
  evidence is reconciled to the 58 seed actions.
- `procedures.review_source` is in the `programme_architect` and `solution_architect` allowlists
  because PR-DIAG-03 Route B names it; the human review gate stands (a person reviews, and the
  action refuses self-review with `source.self_review_forbidden`).
- `architecture.artifacts_approve` is the distinct approver's act, not a role grant, and remains
  forbidden (with `architecture.contracts_approve`, `architecture.board_decide`,
  `architecture.board_sit_decide` and `approvals.decide`) on every role.

`strategy-architect` is harness-only with no seed role-agent row (its allowlist is tested by
`scripts/ci/tests/arch_strategy_architect.sh` CU7.1–CU7.2), so it has no seed reconciliation. The
modelling and BDD skills (`archimate-modeller`, `uml-modeller`, `bpmn-modeller`, `bdd-delivery`)
are harness-only execution playbooks, not seed agent rows; their own skill frontmatter is their
allowlist.

**Skill boundary.** `strategic-architect` and `strategy-architect` both exist intentionally:
`strategic-architect` is the line-management role playbook for the seeded `strategic_architect`
role (the Skill column in §2 and §7), and `strategy-architect` is the C-U7 Motivation/Strategy
model-authoring skill — its counterpart used by a separate harness, not a competing role.
