---
document: procedures/line-management-architecture-procedures
status: draft — authored 2026-12-22; no procedure published live, no approval or owner row written
capability: line-management architecture (continuous; strategic and tactical levels)
owner_seat: enterprise_architect (strategic architect for PR-LMA-01)
decision: owner direction 2026-12-22; DECISION-REGISTER.md R-15
---

# Line-management architecture procedures and artefact standard — drafts

This is the governance pack of the **line-management architecture capability**: the continuous
architecture practice at the strategic and tactical levels (Bevy conveyor game floors S2, S1,
T2, T1 — Executives/strategy, Enterprise architecture and Architecture Board, departments and
portfolios). It owns the strategic architecture, the enterprise baseline and target, the
standards and the roadmap that projects consume. The change-management pack is
[`change-management-architecture-procedures.md`](change-management-architecture-procedures.md);
the role split is [`../architecture/architecture-roles-and-capabilities.md`](../architecture/architecture-roles-and-capabilities.md).

The existing procedure drafts `PR-ARCH-01…14` in
[`architecture-and-pm-procedures.md`](architecture-and-pm-procedures.md) are re-seated to the
line-management capability where they belong (PR-ARCH-01, 02, 03, 04, 06, 07, 08, 14); this
file adds the three procedures that were missing.

## 1. Capability and seats

| Field | Value |
|---|---|
| Capability | line-management architecture (continuous) |
| Levels | strategic (S2/S1) and tactical (T1/T2) |
| Roles | `strategic_architect` (strategic), `enterprise_architect` (strategic + tactical), `domain_architect` (domain), `system_architect` (system inside a delivery) |
| Boundaries | sets and maintains the strategic/enterprise architecture, standards and roadmap; does **not** run a project's contract chain, Phase-G review or just-in-time decision (change-management) |
| Approval | the Architecture Board / owner approves (`architecture.artifacts_approve` by a distinct approver, `architecture.board_decide`); no preparer role approves its own artefact |

## 2. Procedure catalogue

| id | Procedure | Capability | Lead seat | Trigger | Gates | Outputs |
|---|---|---|---|---|---|---|
| PR-ARCH-01 | Capability modelling | line-management | enterprise architect | a capability is proposed, challenged, or a tranche needs it defined | model validation; artefact approval by a distinct approver | capability rows, model revision, typed artefact |
| PR-ARCH-02 | Resource-gap analysis | line-management | enterprise architect | a capability has no resource, a service is ABSENT, a project cannot build | Board decision on severity; artefact approval | gap matrix, severity rows, escalation |
| PR-ARCH-03 | Current-state architecture | line-management | enterprise architect | a baseline or review needs the measured as-is | artefact approval; baseline acceptance | as-is artefact + entries, published document |
| PR-ARCH-04 | Future-state and gap closure | line-management | enterprise architect | a tranche needs the target and its gap closure | contract approval; Board decision; artefact approval | target artefact, gap-closure matrix, contract |
| PR-ARCH-06 | Plateau planning | line-management | enterprise architect (with programme manager) | a tranche boundary or programme grouping is due | Board ratification; programme baseline approval | plateau artefact, roadmap, programme baseline |
| PR-ARCH-07 | Service catalogue and service BDD | line-management | enterprise architect | a capability has no service contract, or a service needs a BDD | Definition of Ready; contract approval | catalogue artefact, service spec, delivery card, contract |
| PR-ARCH-08 | Studio publication and verification | line-management | enterprise architect | an approved artefact or procedure must be published and served | publication approval; live read-back by a fresh verifier | published documents, publish status, proof id |
| PR-ARCH-14 | Board lifecycle | line-management | enterprise architect | a governance body must be chartered, convened, seated or retired | draft cannot govern; own approved decision convenes | governance_body row, approval and decision rows |
| **PR-LMA-01** | **Strategic architecture review** | line-management | strategic architect | a strategy signal, capability change, board request or annual/tranche review is due | Board/owner review; distinct artefact approver; principles citation lint | strategic architecture artefact (business model, operating model, go-to-market, three-horizon, enterprise continuum), strategic roadmap |
| **PR-LMA-02** | **Enterprise architecture standard and principles governance** | line-management | enterprise architect | the ADM profile, artefact standard, taxonomy, principles catalogue or governance log must change | distinct approver; `architecture.artifacts_approve`; citation lint | ADM profile, artefact standard, principles catalogue, governance log |
| **PR-LMA-03** | **Architecture governance calendar and maturity cycle** | line-management | enterprise architect | the assurance calendar is due, or maturity/skills must be assessed and planned | Board/owner acceptance of the calendar and maturity plan; owner role recorded, never a person | review calendar, maturity (9 dimensions) and skills (7 categories) assessments, dated target plan |

## 3. The new procedures

### PR-LMA-01 — Strategic architecture review

- **Lead seat:** `strategic_architect`. **Approver:** Architecture Board / owner (distinct).
- **Steps:** (1) read the strategic signals (drivers, assessments, goals, outcomes, capability
  changes); (2) model or revise the Motivation/Strategy elements through `models.*`,
  `model_elements.*`, `model_relationships.*` within the ArchiMate 3.2 profile; (3) author the
  strategic artefact (business model / operating model / go-to-market / three-horizon /
  enterprise continuum) as a typed artefact; (4) validate the model (`models.validate`,
  `models.traceability`); (5) bind to strategy sets, campaigns, benefits and trace links
  (`trace_links.create`); (6) submit for Board/owner review — the role never approves; (7)
  record the outcome and hand the updated target to the enterprise architect.
- **Gates:** model validation; artefact approval by a distinct approver; principle citation
  lint (`scripts/ci/check-principles.py`).
- **Outputs:** strategic architecture artefact with the LMA-AS-1 metadata, strategic roadmap,
  model revision.

### PR-LMA-02 — Enterprise architecture standard and principles governance

- **Lead seat:** `enterprise_architect`. **Approver:** Board / owner (distinct).
- **Steps:** (1) resolve the change (ADM profile, artefact type, taxonomy/metadata standard,
  principles catalogue, governance log); (2) author via `architecture.profile_tailor`,
  `architecture.types_create`, `architecture.artifacts_create|update|supersede`; (3) keep the
  repo checks green (`scripts/ci/check-principles.py`, `scripts/model-artefacts.py`); (4) submit
  for approval; (5) publish the governance-log entry or principles page through the standards
  pipeline after approval; (6) record the version and review date.
- **Gates:** distinct approver; `architecture.artifacts_approve`; the citation lint and the
  standard's mandatory metadata.
- **Outputs:** ADM profile, artefact standard/taxonomy, principles catalogue or governance log
  row at the approved version.

### PR-LMA-03 — Architecture governance calendar and maturity cycle

- **Lead seat:** `enterprise_architect`. **Approver:** Board / owner (accepts the calendar and
  the dated target plan).
- **Steps:** (1) read the waiver review calendar, review due dates and current maturity/skills
  assessments (`architecture.maturity_list`, `architecture.skills_list`); (2) assess
  (`architecture.maturity_assess`, `architecture.skills_assess` with a catalogue `job_key`);
  (3) prepare the maturity plan (`architecture.maturity_plan`) and the calendar dates; (4)
  submit for Board/owner acceptance; (5) record the accepted calendar and plan; the owner is
  the role, never a person.
- **Gates:** the owner role recorded; the Board/owner accepts the calendar and plan; no
  invented target or score.
- **Outputs:** review calendar, maturity (9 dimensions, 0–5) and skills (7 categories)
  assessments, dated target plan.

## 4. Artefact standard LMA-AS-1 — line-management architecture governance standard

| Field | Value |
|---|---|
| id | **LMA-AS-1** |
| owner | enterprise architect proposes; Board/owner approves by a distinct approver |
| scope | strategic and enterprise architecture artefacts at the continuous strategic and tactical levels |
| seed rows | the 64 `artifact_type` rows (`crates/store/src/architecture.rs` `seed_standard_tx`); mandatory per phase/plateau through the ADM profile |
| categories | `architecture-principles`, `adm-profile`, `artifact-standard`, `architecture-governance-log`, `architecture-capability`, `architecture-analysis`, `architecture-design`, `architecture-artifact`, `architecture-artifact-instance`, `maturity-assessment`, `skills-assessment`, `phase-preliminary`, `phase-a`, `phase-b`, `phase-c`, `phase-d`, `phase-e`, `phase-f`, `candidate-solutions`, `gap-analysis`, `benefits-diagram`, `project-context-diagram`, `business-model-canvas`, `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`, `strategic-workshop-sequence` |
| required metadata | the common metadata of `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §3 (owner, reviewer, review date, version, purpose, stakeholders, scope, project, published document); a diagram also carries `meta.viewpoint` and `document_id`; a catalog/matrix carries its entries |
| traceability | `trace_link` to the capability and value-stream ends, and to the goal `model_element` it serves (there is no `goal` end type — a goal is a `model_element` of kind `goal`); principle citations through `capability.meta.principles` and the `AP-01…AP-33` entries |
| gate | the ADM phase-gate rule (`architecture.phases_advance` / snapshot `phase_progress`); stale model-bound artefacts refuse (`architecture_artifact_model_stale`) |
| strategic categories | `business-model-canvas`, `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard` and `strategic-workshop-sequence` were added to `seed/output-standard.json` on 2026-12-22 as grounded templates (authored documents, `due: false`, no live rows); the #3116 Table C gap is closed |

Diagram and BDD authoring: [`diagram-development-procedures.md`](diagram-development-procedures.md) binds the seeded diagram keys and BDD artefacts to their family, lead role, skill, procedure (PR-DIAG-01…04) and gates; the output-standard categories above are document categories (authored and published through `documents.compose` / `documents.publish` by `standards-author`), a different namespace from the 64 seeded `artifact_type` rows. The seven strategic categories (`business-model-canvas`, `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`, `strategic-workshop-sequence`) are document templates in `seed/output-standard.json`, not `artifact_type` rows — no type is invented for them.

### Gherkin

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
    Then the lead seat is enterprise_architect and the outputs are the review calendar, maturity/skills assessments and a dated target plan

  @verify=ARCHROLE.LMA.4
  Scenario: The strategic-architecture artefacts have grounded output-standard categories
    Given the seven strategic-artefact categories and seed/output-standard.json
    When the categories, their templates and LMA-AS-1 are read
    Then business-model-canvas, target-operating-model, go-to-market, three-horizon-planning, enterprise-continuum, swot-balanced-scorecard and strategic-workshop-sequence each exist as a category with a template and required headings, LMA-AS-1 names them, and an unanswered template cell stays GAP
```

Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.1 — PR-LMA-01 strategic architecture review.
Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.2 — PR-LMA-02 enterprise architecture standard and principles governance.
Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.3 — PR-LMA-03 architecture governance calendar and maturity cycle.
Verify: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.LMA.4 — grounded strategic-artefact output-standard categories.

## 5. What this does not claim

- No procedure is published (`procedures.publish` pending, an owner/Board act); no live artefact
  or approval row is written.
- The strategic-artefact categories for Business Model Canvas, target operating model,
  go-to-market, three-horizon planning, Enterprise Continuum, SWOT and Balanced Scorecard, and
  the strategic-workshop sequence were added to `seed/output-standard.json` on 2026-12-22 as
  grounded templates (`business-model-canvas`, `target-operating-model`, `go-to-market`,
  `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`,
  `strategic-workshop-sequence`); templates only, no live row or approval — the #3116 Table C
  gap is closed.
- `domain_architect` and `system_architect` are active bound roles (2026-12-22); no live agent row is created yet (role-text evidence agent_id null, live-pending).
