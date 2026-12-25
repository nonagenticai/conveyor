# The harness role skills are harness-only

The role playbooks in the repository `CLAUDE.md` — the skills a Claude Code session loads to run
a role — are **harness-only**. They are instructions for a session that holds the repository and
the estate credentials; they are not conveyor `job_catalogue` positions and they make no
`job_catalogue` claim. The 2026-12-05 agent-layer measurement (F6) found them with zero
representation in `seed/` or `governance/`; this page records that absence as the intended
position rather than a suspected omission.

| Role skill | Disposition | What it does in the harness |
|---|---|---|
| `programme-manager` | harness-only | a tranche boundary, end-of-tranche review or baseline update is prepared for the sponsoring group |
| `pmo-lead` | harness-only | the programme office runs its registers, change control and assurance calendar |
| `programme-architect` | harness-only | a programme or tranche runs its change-management architecture — architecture contract chain, ADM phase/plateau set, Phase-G compliance review, waiver/PDCA, just-in-time architecture and the architecture runway under PR-CMA-01..03 and CMA-AS-1; leads the programme/tranche `process_flow` procedure route under PR-DIAG-03 |
| `solution-architect` | harness-only | a delivery project's analysis and architecture inception and its contract request; leads project UML diagrams and delivery processes under PR-DIAG-02/03 and project ArchiMate Phase C/D diagrams under PR-DIAG-01 |
| `strategic-architect` | harness-only | the line-management strategic architecture (Motivation/Strategy model, BMC, operating model, go-to-market, horizons, continuum) is set and reviewed under PR-LMA-01 and LMA-AS-1; receives the Motivation/Strategy diagram views under PR-DIAG-01 |
| `enterprise-architect` | harness-only | the line-management enterprise architecture (baseline/target, ADM profile, artefact standard, governance calendar, maturity/skills) is governed under PR-LMA-02/03 and LMA-AS-1; leads the seeded ArchiMate 3.2 diagrams (PR-DIAG-01), the `business_use_case` diagram (PR-DIAG-02) and the service BDD (PR-ARCH-07 / PR-DIAG-04) |
| `domain-architect` | harness-only | one bounded architecture domain — its baseline/target, artefacts and views and standards conformance — is authored under the enterprise seat (PR-LMA-02/03 inputs, LMA-AS-1) and its domain views under PR-DIAG-01 |
| `system-architect` | harness-only | one system's architecture inside a delivery — its artefacts, NFRs and architecture-runway enablers — is designed under the solution seat (PR-CMA-01/02 inputs, CMA-AS-1) and its system ArchiMate/UML views under PR-DIAG-01/02 |
| `archimate-modeller` | harness-only | the execution playbook of the named lead role for PR-DIAG-01: an ArchiMate 3.2 model becomes a rendered document and a typed artefact (not a seed agent row) |
| `uml-modeller` | harness-only | the execution playbook of the named lead role for PR-DIAG-02: a UML 2.5.1 model becomes a rendered document and a typed artefact (not a seed agent row) |
| `bpmn-modeller` | harness-only | the execution playbook of the named lead role for PR-DIAG-03: a BPMN 2.0 draft is authored for its human review gate (not a seed agent row) |
| `benefits-manager` | harness-only | benefit profiles, baselines, transitions and realization are made measurable |
| `business-analyst` | harness-only | a project brief or an analysis/architecture inception is authored |
| `project-manager` | harness-only | a charter, WBS, baseline, gate set or closure is prepared |
| `standards-author` | harness-only | an output is authored to the adopted artefact standard |
| `quality-manager` | harness-only | the standards fixpoint, closure evidence or independent acceptance is run |
| `release-manager` | harness-only | a release receipt, deployed identity, cutover or live probe is proven |
| `operations` | harness-only | an incident, runbook, mitigation or postmortem is recorded |
| `kanban-coach` | harness-only | a blocked card, triage, remedy or escalation is bounded |
| `kata` | harness-only | a systemic improvement's instrument, measurement and adoption are run |
| `issue-pickup` | harness-only | a unit is found and claimed on the issue queue |
| `issue-sweep` | harness-only | the queue's claim truth is reported without changing it |
| `issue-create` | harness-only | a plan remainder becomes an issue that carries the delivery contract |
| `issue-deliver` | harness-only | one claimed issue is delivered as one PR |
| `bdd-delivery` | harness-only | the story, Gherkin, INVEST and per-scenario DoD standard is applied under PR-DIAG-04 |
| `delivery-unit` | harness-only | a delivery is chartered, advanced, gated and closed as a `development_project` row |
| `programme-sync` | harness-only | a delivery unit's record is repaired from GitHub facts |
| `architecture-maturity` | harness-only | the nine-dimension maturity and seven-category Skills Framework assessments are recorded, read and planned |
| `architecture-rcda` | harness-only | an architectural concern is prioritised by risk and cost, decided and carried as an architecture-runway enabler |
| `architecture-board-operation` | harness-only | an Architecture Board charter, sitting, decision, compliance review or waiver is operated under its charter |
| `artifact-taxonomy` | harness-only | a TOGAF artefact type, kind and mandatory metadata are resolved and authored to the 64-type standard |
| `principles-author` | harness-only | the AP-01…AP-33 principles catalogue, snapshot projection and citation lint are authored and checked |
| `strategy-architect` | harness-only | the Motivation/Strategy model core, strategy sets, campaign links, benefit traces and capability/value-stream links are authored under a declared allowlist with no approve/decide action |

**Skill boundary.** Both `strategic-architect` and `strategy-architect` exist intentionally:
`strategic-architect` is the line-management role playbook for the seeded `strategic_architect`
role, and `strategy-architect` is the C-U7 Motivation/Strategy model-authoring skill — its
counterpart used by a separate harness, not a competing role.

A session that finds one of these skills named where a `job_catalogue` position is expected has
found a category error: the catalogue represents conveyor's own jobs, not the Claude Code harness.

## Preliminary harness skills (#3156)

The five skills above (`architecture-maturity`, `architecture-rcda`,
`architecture-board-operation`, `artifact-taxonomy`, `principles-author`) are **harness-only**:
they are Claude Code playbooks for a session, they make no `job_catalogue` claim, and no seed job
or binding is created for them. Their runtime wiring is separate: the runtime roles keep their
own seed names (`architecture_board` is the governance-only Board target; the skills are not
positions).

### Applied `CLAUDE.md` § Roles rows (owner-directed, R-08)

`CLAUDE.md` is a rule file (R-08: owner-applied). The exact `## Roles — load the skill` table rows
below were prepared by the #3156 slice and the owner directed their application on 2026-12-21;
they are now in `CLAUDE.md` § Roles verbatim. `scripts/check-skills.py --check` enforces the table ↔
installed skill agreement in both directions and reports `36 skills and 4 agents checked; 0
failures` with them applied (35 at #3156; `strategy-architect` added by #3162).

| Work | Skill |
|---|---|
| Maturity and Skills Framework assessment (9 dimensions, 7 categories, plan) | `architecture-maturity` |
| RCDA decision cycle and architecture runway practice | `architecture-rcda` |
| Architecture Board operation (charter, sittings, decisions, compliance, waivers) | `architecture-board-operation` |
| TOGAF artefact taxonomy and mandatory metadata standard | `artifact-taxonomy` |
| Architecture principles authoring (AP-01…AP-33) and citation lint | `principles-author` |

### Runtime agent-layer wiring (#3156)

The Preliminary actions are granted to their owning runtime roles in the seeded job grants
(`seed/organisation.json` `definition.grants`, mirrored in `seed/role-agents.json`
`allowed_actions`), and each owning role's text names the same surface:

| Preliminary action | Owning runtime role | Effect |
|---|---|---|
| `architecture.profile_get`, `architecture.profile_tailor`, `architecture.types_create` | `architect` (reads also `solution_architect`) | read / write |
| `architecture.maturity_assess`, `architecture.maturity_plan`, `architecture.maturity_list` | `architect` (reads also `quality_manager`) | write / read |
| `architecture.skills_assess`, `architecture.skills_list` | `architect` (reads also `quality_manager`) | write / read |
| `architecture.board_open`, `architecture.board_sit_open` | `architect` | write |
| `architecture.board_get`, `architecture.board_list` | `architect`, `solution_architect`, `reviewer`, `quality_manager` | read |
| `architecture.board_decide`, `architecture.board_sit_decide` | `reviewer` (records the Board decision under the Board's charter and delegation) | write |
| `architecture.waivers_list` | `architect`, `solution_architect`, `quality_manager` | read |
| `architecture.waivers_renew`, `architecture.waivers_close` | `quality_manager` (the action keeps its accepting-owner check) | write |

`architect` no longer holds `architecture.artifacts_approve` or `architecture.contracts_approve`;
its role text and grants agree that an authority or gate decision escalates to the project manager
and the architecture board. Every escalation target named by role text resolves to a runtime role
or job: `architecture_board` (governance-only decision forum, added as a seeded job) and
`programme_architect` (standby catalogue identity, added as a seeded job) close the two missing
targets; the human `owner` is the decision signatory (BR-38), not a runtime role. `seed/agent-grants.json`
holds agent→toolkit grants only; the architecture action grants are job-definition grants in
`seed/organisation.json`, so no toolkit grant row is invented for them.
