---
document: procedures/architecture-and-pm-procedures
version: 2
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: procedure-draft
related_project: T16, T17, T9, T10
rationale: turn the architecture and programme/project-management work performed in this lane into database-resident procedure drafts — steps, gates and evidence — authored into the tenant through the governed T16/T17 route, so the platform can run the work rather than a one-off document describe it.
---

# Architecture and programme-management procedures — drafts

> **State on 2027-01-02.** PR-ARCH-01 to PR-ARCH-14 are live as version 1, published on 2026-12-26 without
> the human review that this document asks for. Review packs for PR-ARCH-09 to PR-ARCH-14 wait for the
> owner in `docs/evidence/architecture-buildout/procedure-reviews/`. An artefact is approved only on a
> published document (#3152), so where a step says "approve, then publish", publish the document first.

Fourteen procedure drafts for the architecture and programme/project-management capabilities
(`C-01`, `C-02`, `C-04`, `C-15`, `C-19`) defined in
[`../architecture/capability-model.md`](../architecture/capability-model.md) §2: `PR-ARCH-01…PR-ARCH-08`
(the architecture and PM procedure set), the two RCDA procedure drafts `PR-ARCH-09` (RCDA decision
cycle) and `PR-ARCH-10` (architecture runway) from the adopted RCDA map in
[`../architecture/preliminary/rcda-practice.md`](../architecture/preliminary/rcda-practice.md), and
the four governance procedure documents `PR-ARCH-11…PR-ARCH-14` (compliance review, waiver and
PDCA review calendar, phase advance, Board lifecycle). Each is an ordinary procedure: an ordered
step list, gates, declared outputs and failure branches, with a Gherkin acceptance.
**Live read-back 2026-12-29:** PR-ARCH-09…PR-ARCH-14 were published in the tenant on 2026-12-26
(`procedures.get`: status `published`, version 1, lock_version 2; ids in §5); PR-ARCH-01…PR-ARCH-08
remain drafts not published. Nothing in this document publishes itself.

## 1. Purpose and boundary

**These are the authored procedure documents; six are published procedure rows (live read-back
2026-12-29).** Every procedure here is authored into the tenant through the governed route of
`docs/SPEC_V2.md` §5.6–§5.7: the T16 conversion
(`procedures.ingest_sop|ingest_process|ingest_rdf|convert_source`) or the T17 authoring route
(`authoring.intake|draft|review|publish`). The route ends at a human review gate and a
`procedures.publish` release. PR-ARCH-09…PR-ARCH-14 were published on 2026-12-26
(`procedures.get`: status `published`, version 1, lock_version 2); PR-ARCH-01…PR-ARCH-08 remain
drafts not published in the tenant. **Nothing in this document publishes itself, and no row is
written by this lane.**

**Each is an ordinary procedure.** It has numbered steps, an action or a gate per step, declared
outputs, failure branches and evidence. It runs on the `procedure` executor through the one run
path (`docs/SPEC_V2.md` §4.5, §5.6; `seed/processes/README.md`). It is not a hard-coded wizard and
not a second engine.

**Action names are real.** Every action named below resolves in
[`../../design/data/actions.json`](../../design/data/actions.json) (1550 actions, version 1), except a
step explicitly marked **`to create`** where the registry serves no action. A step marked
`to create` is a design target, not a callable claim. Tables are named only where
`docs/SPEC_V2.md` §10.3 or §11.8 names them; this document adds none.

**BDD and DoD.** The Gherkin block in each procedure is its acceptance. Every scenario carries a
unique `@verify` id; the Definition of Done is derived per scenario, never authored
(`docs/SPEC_V2.md` §5.8). Every `Verify:` line below names its real acceptance test under
`crates/actions/tests/pr-arch-01..14.rs`, with the static route
`bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.1` proving the named test functions
exist; the tests are authored at HEAD and remain preflight-pending until a compiling
preflight/test run records their verdict.

## 2. Procedure catalogue

| id | Procedure | Capability | Trigger | Owner seat | Steps | Gates | Outputs |
|---|---|---|---|---|---|---|---|
| **PR-ARCH-01** | Capability modelling | C-02 | a capability is proposed, challenged, or a tranche needs it defined | enterprise architect | 8 | model validation; artefact approval by a distinct approver | capability rows, model revision, typed artefact, approval |
| **PR-ARCH-02** | Resource-gap analysis | C-02 | a capability has no resource, a service is ABSENT, or a project cannot build | enterprise architect | 7 | Board decision on severity; artefact approval | gap matrix, severity rows, escalation |
| **PR-ARCH-03** | Current-state architecture | C-02 | a baseline or review needs the measured as-is | enterprise architect | 6 | artefact approval; baseline acceptance | as-is artefact + entries, published document |
| **PR-ARCH-04** | Future-state and gap closure | C-02 | a tranche needs the target and its gap closure | enterprise architect | 7 | contract approval; Board decision; artefact approval | target artefact, gap-closure matrix, contract |
| **PR-ARCH-05** | State per tranche/project | C-01 | a tranche review is due, or a project state is challenged | programme manager (with programme/solution architect) | 7 | sponsoring-group decision (continue/pause/stop) | state table, review record, minutes |
| **PR-ARCH-06** | Plateau planning | C-01, C-02 | a tranche boundary or programme grouping is due | enterprise architect (with programme manager) | 7 | Board ratification; programme baseline approval | plateau artefact, roadmap, programme baseline |
| **PR-ARCH-07** | Service catalogue and service BDD | C-02, C-04 | a capability has no service contract, or a service needs a BDD | enterprise architect | 7 | Definition of Ready; contract approval; artefact approval | catalogue artefact, service spec, delivery card, contract |
| **PR-ARCH-08** | Studio publication and verification | C-02, C-15 | an approved artefact or procedure must be published and served | enterprise architect | 7 | publication approval; live read-back by a fresh verifier | published documents, publish status, proof id |
| **PR-ARCH-09** | RCDA decision cycle | C-02, C-19 | an architectural concern is raised or prioritised from delivery, an incident, a review, risk or cost | solution architect (with programme architect) | 6 | risk-and-cost priority order; researched options and evidence; Board decision when the decision changes a contract, a principle or a deviation; compliance review where a deviation is accepted | architectural-concerns backlog item, options analysis, architectural decision (ADR), typed artefact, trace_link, Board decision where required |
| **PR-ARCH-10** | Architecture runway | C-02, C-19 | a concern needs a runway improvement delivered beside user features | solution architect (with programme architect) | 6 | enabler feature accepted into the product/sprint backlog; NFR measurable (ISO/IEC 25010 attribute, non-blank target and measurement, one scope); trace_link to the architecture_artifact; distinct approver where the artefact is approved | enabler `feature` row (`enabler_kind` set), `nonfunctional_requirement` row, `trace_link` to the `architecture_artifact`, read-back, card |
| **PR-ARCH-11** | Compliance review | C-19 | a project with a live delivery contract reaches its Phase-G design gate, or a deviation from the architecture specification is found | programme architect | 7 | one compliance level; distinct reviewer (not the contract requester); Phase-G live delivery contract, review, live statement_of_intent and waiver | compliance review row, waiver where applicable, finding/CAPA, Phase-G gate result |
| **PR-ARCH-12** | Waiver and PDCA review calendar | C-19 | a compliance review records a deviation, a waiver reaches `reassessment_at`, or the review calendar is due | programme architect | 7 | accepting owner, reason, cost/risk and reassessment date; owner distinct from the reviewer; the waiving actor is not the requester; high/unknown risk Board decision; owner-only renew/close | waiver row, reassessment calendar dates, Board decision where required, renew/close receipt |
| **PR-ARCH-13** | Phase advance | C-19, C-02 | a project is ready to close its open ADM phase and open the next | programme architect | 7 | adopted profile; open phase order; one plateau's mandatory approved artefacts; live contract; Phase-G live statement_of_intent, review and waiver; Phase-H one outcome | accepted phase node with evidence, next phase open, phase/plateau recorded |
| **PR-ARCH-14** | Board lifecycle | C-19 | a governance body must be chartered/opened, convened, seated in a sitting, or retired; a draft board is claimed to govern | enterprise architect | 7 | draft cannot govern; own approved board decision convenes; non-empty charter, authority and members; active-body edit refusal; delegation_ref input | governance_body row (draft/active/retired), approval and decision rows, sitting decisions |

Total: 14 procedures, 96 steps, 55 scenarios.

**Owner seats** follow the role split in `docs/plans/architecture/architecture-roles-and-capabilities.md` §2–§3 and the two capability packs: PR-ARCH-01/02/03/04/06/07/08/14 lead under `enterprise_architect` (line-management, `line-management-architecture-procedures.md`); PR-ARCH-05/09/10/11/12/13 under `programme manager`/`solution architect`/`programme architect` (change-management, `change-management-architecture-procedures.md`). The `R-H03`/`R-H04` seat references are the same roles by their earlier responsibility ids.

**Separation of duties applies to every procedure.** The seat that drafts is never the seat that
approves. The code enforces distinct approvers on the approvals path and on contract approval:
`approvals.decide` refuses the requester deciding their own gate and enforces dual control
(`required_decisions` distinct approvers); `architecture.contracts_approve` refuses the
contract requester (`409 requester_is_approver`) and `architecture.artifacts_approve` refuses the
artefact's author (`409 requester_is_approver`; a legacy row with no recorded author is allowed
through, mirroring `architecture.contracts_approve`). The Board is a `governance_body` row, not a
seat (`docs/SPEC_V2.md` §8.1).

---

## 3. The procedures

### PR-ARCH-01 — Capability modelling

**Trigger.** A capability is proposed, challenged at a tranche review, or a new tranche needs its
capabilities defined.

**Inputs.** The capability register; the current model and its revision; the resource catalogue
(`../architecture/capability-model.md` §2–§4); the tenant's `adm_profile`.

**Steps.**

1. Create the modelling card and name the capability and scope — `cards.create`.
2. Read the capability register, the current model and its completeness — `capabilities.list`,
   `models.get`, `models.completeness`.
3. Draft or update the business capability row — `capabilities.create` /
   `capabilities.update`.
4. Draft the model elements and relationships (capability, resource, `realization` / `serving` /
   `assignment` / `access`) — `model_elements.create`, `model_relationships.create`.
5. Validate the model against the tenant profile — `architecture.profile_get`, `models.validate`.
6. Render and publish the model revision — `models.render`, `models.publish`.
7. Create the typed architecture artefact and link it to its sources —
   `architecture.artifacts_create`, `architecture.artifacts_link`.
8. Approve the artefact by a distinct approver — `architecture.artifacts_approve`.

**Gates and approvals.** Step 5 is a fail-closed validation. Step 8 is the approval gate: the
procedure requires a distinct holder (the Architecture Board, or a seat delegated `approve`) to
approve; the author does not approve its own artefact. `architecture.artifacts_approve` records
the acting principal as reviewer and refuses the artefact's author as approver
(`409 requester_is_approver`; a legacy NULL-author row is allowed through; the procedure rule is
AP-03 dual control). The Board decision, where the artefact is principle-level, is
`architecture.board_decide`.

**Outputs and evidence.** One capability row per capability, a published model revision, one typed
`architecture_artifact` with entries and links, one approval row, one event.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/SPEC_V2.md` §8.1; `docs/plans/architecture/capability-model.md`.

**Failure branches.**
- A profile-illegal element or relationship: `models.validate` fails; no artefact is written; return
  to step 4.
- The approver is the author: refused by `architecture.artifacts_approve`
  (`409 requester_is_approver`; a legacy NULL-author row is allowed through; AP-03 dual control;
  escalate to the Board).
- A resource is not in the resource catalogue: step 4 refuses; the resource is proposed as a
  recorded change, never invented.

```gherkin
Feature: PR-ARCH-01 capability modelling
  # source: docs/plans/architecture/capability-model.md §2–§6; docs/SPEC_V2.md §8.1

  @verify=proc-PR-ARCH-01-1
  Scenario: the request and the baseline are loaded
    Given an authorised seat opens a modelling card and the capability register exists
    When the card is created and the register and current model are read
    Then one card row exists and the read names the capability and its current model revision

  @verify=proc-PR-ARCH-01-2
  Scenario: the capability and its resources are drafted as typed rows
    Given the capability has one outcome and one accountable seat
    When the business capability, model elements and relationships are written
    Then every element is a typed row and no resource outside the resource catalogue is named

  @verify=proc-PR-ARCH-01-3
  Scenario: the model validates and a revision is published
    Given the drafted model names only profile kinds
    When validation runs and the revision is rendered and published
    Then validation returns no profile error and exactly one model revision is published

  @verify=proc-PR-ARCH-01-4
  Scenario: a distinct approver approves the artefact
    Given the author is not the approver
    When the capability artefact is created, linked and approved
    Then one approved artefact row exists and its approval names a different holder
```

`Verify: crates/actions/tests/pr-arch-01.rs::request_and_baseline`, `...::capability_and_resources`,
`...::validate_and_publish`, `...::approval_records_the_approver`.

---

### PR-ARCH-02 — Resource-gap analysis

**Trigger.** A capability has no resource, a service is `ABSENT`, or a project cannot build against
the modelled service.

**Inputs.** The capability model; the service catalogue; the project register; the served-action
census; the tool and procedure catalogues.

**Steps.**

1. Open the gap-analysis card and name the capability and tranche — `cards.create`.
2. Read the capability model, the service map and the register — `capabilities.list`,
   `capabilities.get`, `architecture.repository_search`, `projects.get`.
3. Measure each resource the capability needs against the served registry — `tools.list`,
   `procedures.list`, `models.gaps`, `authority.resolve`.
4. Write each gap with its severity (P1 blocks; P2 misstates) into a typed gap matrix —
   `architecture.artifacts_create`, `architecture.artifacts_entries`.
5. Link each gap to its delivering project, or mark **none named** — `architecture.artifacts_link`,
   `projects.get`.
6. Put the gap matrix to the Architecture Board — `architecture.board_open`,
   `architecture.board_decide`.
7. Approve and freeze the analysed matrix — `architecture.artifacts_approve`.

**Gates and approvals.** The Board decides severity and priority at step 6; a distinct approver
freezes the matrix at step 7. The analyst seat prepares; it does not decide.

**Outputs and evidence.** One gap-matrix artefact, one entry row per gap, one escalation per gap
with no named project, the Board decision, the approval.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/resource-gap-analysis.md`;
`docs/plans/architecture/service-catalogue.md`.

**Failure branches.**
- A resource is `ABSENT` from the registry: record `ABSENT`; no callable claim; the service BDD's
  Verify is `to create`.
- A gap has no delivering project: record **none named** and escalate via
  `positions.escalate_for`; never invent a project.
- The Board defers: the matrix stays draft and the reason is recorded with `meetings.position`.

```gherkin
Feature: PR-ARCH-02 resource-gap analysis
  # source: docs/plans/architecture/resource-gap-analysis.md §1–§3

  @verify=proc-PR-ARCH-02-1
  Scenario: the capability and its register rows are loaded
    Given an authorised seat opens a gap-analysis card for a capability
    When the capability, service map and register are read
    Then the read names every delivering project and every resource the capability cites

  @verify=proc-PR-ARCH-02-2
  Scenario: each gap is measured and classified
    Given the served registry is readable
    When every needed resource is compared with the registry and the gap matrix is written
    Then each gap carries a severity and evidence, and no unserved resource is described as callable

  @verify=proc-PR-ARCH-02-3
  Scenario: each gap maps to a project or is escalated
    Given the gap matrix exists
    When each gap is linked to a delivering project or marked none named
    Then every row has a project reference or an escalation, and no project is invented

  @verify=proc-PR-ARCH-02-4
  Scenario: the Board decides and a distinct approver freezes the matrix
    Given the matrix is complete and the author is not the approver
    When the Board decides and the artefact is approved
    Then one decision row and one approval row exist naming different holders
```

`Verify: crates/actions/tests/pr-arch-02.rs::capability_and_register`,
`...::gaps_measured_and_classified`, `...::gap_maps_or_escalates`, `...::board_decides_and_approves`.

---

### PR-ARCH-03 — Current-state architecture

**Trigger.** A baseline, a tranche review or a future-state design needs the measured as-is.

**Inputs.** The coverage record (`docs/design/data/coverage.json`); the served-action census
(`docs/design/data/actions.json`); the organisation and programme seeds; the architecture
repository.

**Steps.**

1. Open the as-is baseline card and set the four domains (business, application, data, technology)
   — `cards.create`.
2. Collect the measured evidence — the coverage census, the action census and the project rows —
   `coverage.census`, `coverage.read`, plus `projects.get`, `architecture.repository_search`.
3. Model each domain's elements and relationships in the repository — `models.create`,
   `model_elements.create`, `model_relationships.create`.
4. Write the as-is elements and the as-is gaps as artefact entries —
   `architecture.artifacts_create`, `architecture.artifacts_entries`.
5. Validate the artefact and record the baseline — `architecture.profile_get`, `models.validate`.
6. Approve the baseline and publish its bytes — `architecture.artifacts_approve`;
   `documents.request_publish` (the author's flag) and the `documents.publish` approval gate on
   `document/<id>` — `approvals.request`, `approvals.decide` by an approver who is not the
   requester; `documents.publish` under an admin or `kata_executor` role (a non-publishing role
   is 403 `publish_forbidden`, a missing completed approving gate is 409 `approval_required`).

**Gates and approvals.** Step 5 validates; step 6 approves and publishes. The approver is distinct
from the author. A baseline that cannot cite a measured source is labelled `to measure`, never
narrated upward.

**Outputs and evidence.** One as-is artefact with entries, one published document, the approval,
the validation result.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/current-state.md`; `docs/SPEC_V2.md` §0.2, §0.7.

**Failure branches.**
- The coverage record is absent or stale: `coverage.read` reports no measured record for the
  project; the claim is `to measure`.
- An element has no served action family: it is recorded as a gap, not as a service.
- The published hash does not match the rendered artefact: the proof is not recorded and the card
  stays open.

```gherkin
Feature: PR-ARCH-03 current-state architecture
  # source: docs/plans/architecture/current-state.md §1–§6

  @verify=proc-PR-ARCH-03-1
  Scenario: the scope and the measured evidence are read
    Given an authorised seat opens an as-is card for four domains
    When the card is created and the coverage and project rows are read
    Then the scope names the four domains and every claim cites a measured or path source

  @verify=proc-PR-ARCH-03-2
  Scenario: the as-is domains and gaps are written as typed entries
    Given the measured evidence is available
    When the domain elements are modelled and the gaps are written as artefact entries
    Then every element and gap is a typed row and no status is narrated above the measured status

  @verify=proc-PR-ARCH-03-3
  Scenario: the baseline validates, is approved and is published
    Given the artefact names only profile kinds and the approver is not the requester
    When validation runs, the artefact is approved and its bytes are published under the approved `documents.publish` gate
    Then validation is clean, one approval exists and the published hash matches the artefact
```

`Verify: crates/actions/tests/pr-arch-03.rs::scope_and_evidence`,
`...::domains_and_gaps`, `...::validate_approve_publish`.

---

### PR-ARCH-04 — Future-state and gap closure

**Trigger.** A tranche needs its target architecture and the closure of the as-is gaps.

**Inputs.** The as-is baseline (`current-state.md`); the capability model; the resource-gap matrix;
the project register; the tenant `adm_profile`.

**Steps.**

1. Open the future-state card and load the as-is gaps — `cards.create`, `architecture.artifacts_list`.
2. Draft the target elements and their relations per domain — `model_elements.create`,
   `model_relationships.create`.
3. Map every as-is gap to a target element and a delivering project — `architecture.artifacts_link`,
   `projects.get`.
4. Write the gap-closure matrix (gap, target, project, tranche, evidence) —
   `architecture.artifacts_create`, `architecture.artifacts_entries`.
5. Run the layering and completeness checks — `models.completeness`, `models.gaps`.
6. Request the architecture contract and put it to the Board — `architecture.contracts_request`,
   `architecture.board_decide`.
7. Approve the target artefact — `architecture.artifacts_approve`.

**Gates and approvals.** Step 5 is fail-closed on an orphan layer. Step 6 is the Board contract
decision; `architecture.contracts_approve` is signed by a distinct holder. Step 7 is the artefact
approval.

**Outputs and evidence.** The target artefact, the gap-closure matrix, the contract request and
approval, the artefact links.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/future-state.md`;
`docs/plans/architecture/resource-gap-analysis.md`.

**Failure branches.**
- A gap has no delivering project: record **none named** and escalate; do not invent a project.
- A target element closes no gap and continues no as-is element: it is out of scope and is refused.
- The contract is not approved: the artefact stays draft and the Board's reason is recorded.

```gherkin
Feature: PR-ARCH-04 future state and gap closure
  # source: docs/plans/architecture/future-state.md §1–§7

  @verify=proc-PR-ARCH-04-1
  Scenario: the as-is gaps and target scope are loaded
    Given an authorised seat opens a future-state card
    When the as-is artefacts and gaps are read
    Then the target scope names only elements that close a gap or continue an as-is element

  @verify=proc-PR-ARCH-04-2
  Scenario: every target element and gap mapping is written
    Given the target scope is agreed
    When target elements and the gap-to-project links are written
    Then each gap has a target and a project, or an explicit none-named escalation

  @verify=proc-PR-ARCH-04-3
  Scenario: the layering check and the contract decision run
    Given the gap-closure matrix exists
    When the layering check runs and the contract is requested and decided
    Then no layer is orphaned and one contract decision is recorded

  @verify=proc-PR-ARCH-04-4
  Scenario: a distinct approver approves the target artefact
    Given the contract is approved and the author is not the approver
    When the target artefact is approved
    Then one approved artefact row exists naming a different holder
```

`Verify: crates/actions/tests/pr-arch-04.rs::load_gaps_and_target`,
`...::write_target_and_links`, `...::layering_and_contract`, `...::approval_records_the_approver`.

---

### PR-ARCH-05 — State per tranche/project

**Trigger.** A tranche review is due, or a project's declared state is challenged.

**Inputs.** `seed/programme.json` (declared tranche and project set);
`seed/programme-definition.json` (tranche exit text); `docs/design/data/coverage.json` (measured
status); the proof ledger.

**Steps.**

1. Open the tranche-state review card — `cards.create`.
2. Read the declared project set and the tranche exit text — `tranches.list`, `projects.get`,
   `programmes.get`.
3. Read each project's measured status from the coverage record — `coverage.read`, plus
   `projects.get`, `proofs.list`.
4. Compute the entry/exit state and the declared/computed tranche difference — `coverage.diff`.
5. Write the per-project state table as an artefact — `architecture.artifacts_create`,
   `architecture.artifacts_entries`.
6. Convene the tranche review and decide continue/pause/stop — `meetings.schedule`,
   `meetings.agenda_add`, `meetings.close_item`, `tranches.review`.
7. Publish the review record and minutes — `meetings.minutes_publish`, `architecture.reviews_record`.

**Gates and approvals.** The sponsoring group decides at step 6, one `approval_decision` per
qualifying seat with `via='meeting'`. The presenter does not decide. A quorum failure defers the
item; it cannot decide `inquorate`.

**Outputs and evidence.** The per-project state table, the tranche review record, the minutes, the
decision rows.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/state-by-tranche.md`;
`docs/plans/architecture/plateau-plan.md` §3.

**Failure branches.**
- The seed exit text and the project set disagree: report the disagreement; never resolve it inside
  the procedure.
- The measured status contradicts the declared status: quote the measured status; never upgrade it.
- A project named by the tranche has no register row: stop and name the missing row.

```gherkin
Feature: PR-ARCH-05 state per tranche and project
  # source: docs/plans/architecture/state-by-tranche.md §1–§3

  @verify=proc-PR-ARCH-05-1
  Scenario: the declared set and exit text are read
    Given a tranche review is due
    When the tranche, project and programme rows are read
    Then the declared project set and the exit text are recorded without change

  @verify=proc-PR-ARCH-05-2
  Scenario: measured status and declared/computed tranche are computed
    Given the coverage record is readable
    When each project's measured status and tranche difference is computed
    Then every cell quotes the measured status and both tranche numbers are shown

  @verify=proc-PR-ARCH-05-3
  Scenario: the state table is written as a typed artefact
    Given the state computation is complete
    When the per-project state table is written
    Then one artefact with one entry per project exists and no status is upgraded

  @verify=proc-PR-ARCH-05-4
  Scenario: the review decides and its record is published
    Given a quorate tranche review is convened
    When the item is closed and the record is published
    Then exactly one outcome is recorded per seat and the minutes name who decided
```

`Verify: crates/actions/tests/pr-arch-05.rs::declared_set_and_exit`,
`...::measured_and_tranche_diff`, `...::state_table_artefact`, `...::review_and_record`.

---

### PR-ARCH-06 — Plateau planning

**Trigger.** A tranche boundary or programme grouping is due, or the plateau schedule must be
re-cut.

**Inputs.** The as-is (`current-state.md`), the target (`future-state.md`) and the per-tranche state
(`state-by-tranche.md`); the programme seed; the `adm_profile`.

**Steps.**

1. Open the plateau-plan card — `cards.create`.
2. Read the as-is, target and per-tranche state — `architecture.artifacts_list`, `tranches.list`,
   `projects.get`.
3. Define the programme, tranche and project plateaus and their exit evidence —
   `architecture.artifacts_create`, `architecture.artifacts_entries`.
4. Validate the plateau rules V1–V9 (ownership, monotonicity, unique immutable key, exit evidence)
   — `models.validate`, `models.completeness`.
5. Ratify the grouping and baseline the programme plateau — `architecture.board_open`,
   `architecture.board_decide`, `programmes.baseline`.
6. Link each project to its plateau and acceptance — `architecture.artifacts_link`, `projects.get`.
7. Publish the plateau roadmap — `documents.request_publish` and the `documents.publish`
   approval gate on `document/<id>` (`approvals.request`, `approvals.decide` by an approver who
   is not the requester), then `documents.publish` under an admin or `kata_executor` role (403
   `publish_forbidden` otherwise, 409 `approval_required` without the gate).

**Gates and approvals.** The Architecture Board ratifies the grouping at step 5;
`programmes.baseline_approve` is signed by the sponsoring group; a distinct approver signs the
artefact. A plateau with no exit evidence is not baselined.

**Outputs and evidence.** The plateau artefact, the roadmap, the programme baseline, the project
links.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/plateau-plan.md`;
`docs/plans/T9-architecture-capability.md` §4.

**Failure branches.**
- A plateau claims an artefact a later plateau owns: V3 refuses; re-cut the plateau.
- A plateau names no exit evidence: V8 refuses; it is not baselined.
- The Board does not ratify the grouping: the plan stays draft.

```gherkin
Feature: PR-ARCH-06 plateau planning
  # source: docs/plans/architecture/plateau-plan.md §1–§5

  @verify=proc-PR-ARCH-06-1
  Scenario: the three state records are read
    Given an authorised seat opens a plateau-plan card
    When the as-is, target and per-tranche records are read
    Then the plan names exactly the projects and tranches those records hold

  @verify=proc-PR-ARCH-06-2
  Scenario: the plateaus and their exit evidence are defined and validated
    Given the three state records are loaded
    When the plateau artefact is written and the V1–V9 checks run
    Then each plateau names its exit evidence and no plateau owns a later plateau's artefact

  @verify=proc-PR-ARCH-06-3
  Scenario: the grouping is ratified and the programme plateau is baselined
    Given the plateau artefact passes validation
    When the Board ratifies the grouping and the programme baseline is taken
    Then one ratification and one baseline row exist

  @verify=proc-PR-ARCH-06-4
  Scenario: projects are linked and the roadmap is published
    Given the baseline exists
    When each project is linked to its plateau and the roadmap is published
    Then every project has at most one current plateau and the published hash matches
```

`Verify: crates/actions/tests/pr-arch-06.rs::three_state_records`,
`...::plateaus_and_exit_evidence`, `...::ratify_and_baseline`, `...::link_and_publish`.

---

### PR-ARCH-07 — Service catalogue and service BDD

**Trigger.** A capability has no service contract, or an application service needs its BDD before
delivery.

**Inputs.** The capability model and its layered service map; the served-action census; the
capability register; the service catalogue.

**Steps.**

1. Open the service-catalogue card and read the capability model — `cards.create`,
   `capabilities.list`.
2. Draft the business, application and technology service rows —
   `architecture.artifacts_create`, `architecture.artifacts_entries`.
3. Bind each application service to exactly one action family and a provider; mark an `ABSENT`
   family — `architecture.artifacts_link`, `tools.list`, `capabilities.get`.
4. Write the service's work-package spec — one user story, Gherkin with one `@verify` per scenario
   — `cards.spec_put`.
5. Read the spec and check the Definition of Ready — `cards.spec_get`.
6. Request and approve the service contract — `architecture.contracts_request`,
   `architecture.contracts_approve`.
7. Create the delivery card per service and approve the catalogue — `cards.create`,
   `architecture.artifacts_approve`.

**Gates and approvals.** Step 5 enforces the six INVEST criteria with issue-specific evidence
(`docs/SPEC_V2.md` §5.8; `422 work_package_dor_unmet`). Step 6 is contract approval by a distinct
holder. Step 7 is the artefact approval; the author does not approve.

**Outputs and evidence.** The catalogue artefact, one service spec (story, scenarios, INVEST, DoD),
one delivery card per service, the contract.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/service-catalogue.md`;
`docs/plans/architecture/capability-model.md` §5–§6.

**Failure branches.**
- The action family is `ABSENT`: the service is a target; its BDD's Verify is `to create`; it is not
  callable.
- A service names two action families: rule A1 refuses; split the service.
- A scenario has no `@verify`: `cards.spec_put` refuses `422 work_package_scenarios_missing`.

```gherkin
Feature: PR-ARCH-07 service catalogue and service BDD
  # source: docs/plans/architecture/service-catalogue.md §1–§7

  @verify=proc-PR-ARCH-07-1
  Scenario: the service rows are drafted from the capability model
    Given an authorised seat opens a service-catalogue card
    When the business, application and technology rows are written
    Then every application service sits under one business service and names one provider

  @verify=proc-PR-ARCH-07-2
  Scenario: each application service binds one action family
    Given the served-action census is readable
    When each application service is linked to its family and an ABSENT family is marked
    Then no service names two families and an ABSENT family writes no callable claim

  @verify=proc-PR-ARCH-07-3
  Scenario: the service spec carries a story and a verify per scenario
    Given the service rows exist
    When the spec is written and read for readiness
    Then the spec has one story, every scenario has a unique verify id and the DoR is met

  @verify=proc-PR-ARCH-07-4
  Scenario: the contract and the catalogue are approved by a distinct holder
    Given the spec meets the Definition of Ready and the author is not the approver
    When the contract is approved, the delivery card is created and the catalogue is approved
    Then one contract approval and one artefact approval exist naming different holders
```

`Verify: crates/actions/tests/pr-arch-07.rs::service_rows`,
`...::one_family_per_service`, `...::spec_and_readiness`, `...::contract_and_approval`.

---

### PR-ARCH-08 — Studio publication and verification

**Trigger.** An approved architecture artefact or a published procedure must be published to the
studio and served, and its served state verified.

**Inputs.** The approved artefact set; the rendered diagrams; the document catalogue; the
publication seam.

**Steps.**

1. Open the publication card — `cards.create`.
2. Assemble the approved artefact set and render each diagram — `architecture.artifacts_list`,
   `models.render`.
3. Store the rendered bytes — `documents.create`; request publication — `documents.request_publish`
   (the author's signal flag) and the `documents.publish` approval gate on `document/<id>` —
   `approvals.request`, `approvals.decide` by an approver who is not the requester; publish under
   an admin or `kata_executor` role — `documents.publish` (any other role is 403
   `publish_forbidden`; without a completed approving `documents.publish` decision on
   `document/<id>` it refuses 409 `approval_required`).
4. Start the publication job through the publication seam — `publish.start` (returns the job id);
   read the job state and any PR URL — `publish.status` (it reports the job id, state and PR URL,
   not a served-version string; the served bytes are evidenced by the hash read-back in step 5).
5. Verify the served output and the hash chain — `documents.get`, `documents.download`,
   `models.validate`.
6. Record the proof and attach it to the artefact — `proofs.record`, `proofs.attest`.
7. Close the card only when the live read-back matches — `proofs.reverify`, `cards.move`.

**Gates and approvals.** Step 3's publication gate is decided by an approver who is not the
requester (`approvals.decide`; the requester cannot decide the gate that judges their own work)
and `documents.publish` runs under an admin or `kata_executor` role (`can_publish`). Step 5 is
run by a **fresh verifier**, not the publisher. The card may not move to a done list before
step 7's read-back matches.

**Outputs and evidence.** Published documents, the publication job (`publish.start` job id;
`publish.status` reports the job id, state and PR URL), the served hash read-back, one proof id,
the closure row.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/asset-authoring.md`;
`docs/plans/architecture/services/AS-40-publication-seam.md`.

**Failure branches.**
- A render hash differs from the published hash: the proof is not recorded; the card stays open.
- The harness serves a stale version: the read-back hash differs from the published hash (step 5);
  `publish.status` reports only the job id, state and PR URL, so staleness is evidenced by the
  read-back and proof, not by `publish.status`; republishing is a new version, not an edit of the
  published one.
- The publisher is the verifier: separation of duties fails; a fresh verifier re-runs step 5.
- `documents.publish` runs under a role other than admin or `kata_executor`: refused 403
  `publish_forbidden`; without a completed approving `documents.publish` gate on `document/<id>`:
  refused 409 `approval_required`. The requester cannot decide the gate's approving decision.

```gherkin
Feature: PR-ARCH-08 studio publication and verification
  # source: docs/plans/asset-authoring.md; docs/plans/architecture/service-catalogue.md §7

  @verify=proc-PR-ARCH-08-1
  Scenario: the approved set is assembled and rendered
    Given an authorised seat opens a publication card for an approved artefact set
    When the artefacts are read and each diagram is rendered
    Then every artefact is approved and every render carries a hash

  @verify=proc-PR-ARCH-08-2
  Scenario: the documents and the page are published behind the gate
    Given the renders exist and the approver is not the requester
    When the documents are stored, the publish gate is approved by the approver and the documents are published by an admin
    Then one approved publish exists and `publish.status` reports the job id, state and PR URL (no served-version string; the served bytes are verified in scenario 3)

  @verify=proc-PR-ARCH-08-3
  Scenario: a fresh verifier checks the served output and records the proof
    Given the publisher is not the verifier
    When the served bytes and hashes are read back and the proof is recorded
    Then the served hash matches the artefact and one proof row exists

  @verify=proc-PR-ARCH-08-4
  Scenario: the card closes only on a matching read-back
    Given the proof exists
    When the live read-back is re-verified and the card is moved
    Then the card closes only when the re-verification matches
```

`Verify: crates/actions/tests/pr-arch-08.rs::assemble_and_render`,
`...::publish_behind_gate`, `...::fresh_verify_and_proof`, `...::close_on_readback`.

---

### PR-ARCH-09 — RCDA decision cycle

**Trigger.** An architectural concern is raised or prioritised from delivery, an incident, a
review, risk or cost.

**Inputs.** The architectural-concerns backlog; the risk register (`risks.dashboard`); the
delivery and review evidence of the concern; the existing architecture artefacts and decisions;
the Architecture Board and its decisions; the adopted RCDA practice
([`../architecture/preliminary/rcda-practice.md`](../architecture/preliminary/rcda-practice.md)
§1–§2); the standing delegation the decision cites.

**Steps.**

1. Open the RCDA decision card, collect the architectural concern into the one
   architectural-concerns backlog and order the backlog by risk and cost so the most expensive or
   riskiest aspect is worked next — `cards.create`, `cards.comment`, `risks.dashboard`.
2. Read the existing architecture artefacts, governed assets and Board decisions that bear on the
   concern — `architecture.artifacts_list`, `architecture.artifacts_get`, `governed_assets.list`,
   `architecture.board_list`.
3. Research possible solutions for the prioritised concern, recording candidate options and their
   trade-offs as evidence — `governed_assets.compose`, `architecture.artifacts_create`,
   `architecture.artifacts_link`.
4. Decide the best-fitting solution and record the architectural decision (ADR) with its concern
   and evidence as a `governed_asset(kind='adr')` and a typed `architecture_artifact` —
   `governed_assets.submit`, `trace_links.create`.
5. Where the decision changes a contract, a principle or a deviation, request the architecture
   governance gate and record the Board's decision — the author requests and never signs —
   `approvals.request`, `approvals.decide`, `architecture.board_decide`,
   `architecture.reviews_record`.
6. Read the decision back with its evidence, close the card, and carry any runway increment to
   PR-ARCH-10 beside user features — `governed_assets.get`, `trace_links.list`, `features.create`,
   `cards.move`.

**Gates and approvals.** Step 1 orders the backlog by risk and cost; a concern with no risk-and-cost
priority is not worked. Step 4 requires researched options and evidence; a decision with no options
is refused. Step 5 is the architecture governance gate: a decision that changes a contract, a
principle or a deviation is decided through `architecture.board_decide` (the Board is a
`governance_body` row, not a seat) and `approvals.decide` by a distinct holder; the author requests
(`approvals.request`) and never approves its own decision. A compliance review where a deviation is
accepted follows PR-ARCH-11 and PR-ARCH-12.

**Outputs and evidence.** One architectural-concerns backlog item (card), the options analysis and
its evidence, one architectural decision (ADR) recorded as `governed_asset(kind='adr')` and a typed
`architecture_artifact`, its `trace_link` to the concern, the Board decision and approval row where
the decision changes a contract, a principle or a deviation, and the card.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/preliminary/rcda-practice.md` §1–§2;
`docs/SPEC_V2.md` §8.1.

**Failure branches.**
- A concern has no risk-and-cost priority: return to step 1; RCDA works the most expensive or
  riskiest aspect first.
- A decision has no researched options or evidence: the decision is refused; return to step 3.
- The author tries to approve or decide its own decision: refused; the Board or a distinct holder
  decides at step 5.
- A decision changes a contract, a principle or a deviation without the Board's decision: the gate
  stays closed; record the Board decision before the decision is relied on.

```gherkin
Feature: PR-ARCH-09 RCDA decision cycle
  # source: docs/plans/architecture/preliminary/rcda-practice.md §1–§2

  @verify=proc-PR-ARCH-09-1
  Scenario: an architectural concern is collected and ordered by risk and cost
    Given an architectural concern is raised from delivery, an incident, a review, risk or cost
    When the concern is collected into the architectural-concerns backlog
    Then one backlog item exists and the backlog is ordered by risk and cost with the most expensive or riskiest aspect first

  @verify=proc-PR-ARCH-09-2
  Scenario: possible solutions are researched and recorded with their trade-offs
    Given a prioritised concern
    When candidate solutions are researched
    Then the options and trade-offs are recorded as evidence and no decision exists without them

  @verify=proc-PR-ARCH-09-3
  Scenario: the architectural decision is recorded with its concern and evidence
    Given the prioritised concern and its researched options
    When the best-fitting solution is decided and recorded
    Then one architectural decision (ADR) and typed architecture_artifact exist with the concern and evidence, and the trace reads back

  @verify=proc-PR-ARCH-09-4
  Scenario: a decision that changes a contract, principle or deviation passes the Board gate
    Given the decision changes a contract, a principle or a deviation and the author is not the approver
    When the governance gate is requested and decided
    Then the Board decision and approval name a distinct holder and an author decision is refused
```

`Verify: crates/actions/tests/pr-arch-09.rs::concern_prioritised`,
`...::solutions_and_tradeoffs`, `...::decision_with_evidence`, `...::board_gate`.

---

### PR-ARCH-10 — Architecture runway

**Trigger.** A concern needs a runway improvement delivered beside user features.

**Inputs.** The architectural decision from PR-ARCH-09; the adopted runway practice
([`../architecture/preliminary/rcda-practice.md`](../architecture/preliminary/rcda-practice.md)
§3); the product backlog (the tranche) and the sprint backlog; the typed `architecture_artifact`
the enabler builds; the ISO/IEC 25010 quality attributes.

**Steps.**

1. Open the runway card and read the architectural decision and the typed `architecture_artifact`
   the runway enabler builds — `cards.create`, `architecture.artifacts_get`,
   `architecture.artifacts_list`.
2. Create the architecture-runway enabler as a `feature` row with `enabler_kind: "architecture"` in
   the tranche product backlog, carried beside user features — `features.create`, `features.list`.
3. Make the requirement measurable: create the `nonfunctional_requirement` scoped to the enabler
   feature with an ISO/IEC 25010 `quality_attribute`, a non-blank `target` and `measurement` —
   `nonfunctional_requirements.create`, `nonfunctional_requirements.list`.
4. Trace the enabler feature to the typed `architecture_artifact` it builds and read the chain
   back from both ends — `trace_links.create`, `trace_links.list`.
5. Carry the enabler into the sprint backlog beside the user features (the same backlog, never a
   shadow backlog) and read the features back — `features.get`, `features.list`.
6. Where the artefact is not yet approved, approve it by a distinct approver, then read the
   enabler, requirement and trace back and close the card — `architecture.artifacts_approve`,
   `architecture.artifacts_get`, `cards.move`.

**Gates and approvals.** Step 2 accepts the enabler into the product backlog beside user features;
a separate shadow backlog is refused. Step 3 requires a measurable NFR: a non-blank `target` and
`measurement`, an ISO/IEC 25010 `quality_attribute`, and exactly one scope (programme, project or
the enabler feature); a blank target or measurement and a multi-scope requirement are refused. Step
4 requires both trace ends (`feature` and `architecture_artifact`) to resolve in the tenant. Step 6
approves the artefact by a distinct holder; the author does not approve.

**Outputs and evidence.** One enabler `feature` row with `enabler_kind: "architecture"` in the
tranche, one measurable `nonfunctional_requirement` row scoped to the enabler feature, one
`trace_link` from the enabler `feature` to the `architecture_artifact`, the read-back of the
enabler, NFR and trace, the approval where required, and the card.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/preliminary/rcda-practice.md` §3;
`migrations/0145_safe_work_items.sql`; `migrations/0148_safe_runway.sql`.

**Failure branches.**
- The NFR has a blank `target` or `measurement`: `nonfunctional_requirements.create` refuses
  `422` naming the field; no row is written; return to step 3.
- The NFR names more than one scope (or no scope): refused `422` naming `scope`; name exactly one
  of programme, project or the enabler feature.
- The trace points at an unknown or foreign `architecture_artifact`: `trace_links.create` refuses
  `404 not_found`; no edge is written; resolve the artefact first.
- The enabler is placed in a separate shadow backlog: refused; the enabler is a `feature` row
  carried beside user features in the product and sprint backlog.
- The enabler has no `trace_link` to its `architecture_artifact`: the increment is incomplete;
  return to step 4.

```gherkin
Feature: PR-ARCH-10 architecture runway
  # source: docs/plans/architecture/preliminary/rcda-practice.md §3

  @verify=proc-PR-ARCH-10-1
  Scenario: an architecture-runway enabler is carried beside user features in the product backlog
    Given an architectural decision needs a runway improvement delivered beside user features
    When the enabler feature is created with enabler_kind architecture in the tranche
    Then one architecture enabler feature exists beside the user features in the same product backlog

  @verify=proc-PR-ARCH-10-2
  Scenario: the enabler carries a measurable nonfunctional requirement scoped to it
    Given the architecture enabler feature exists
    When the nonfunctional requirement is created with a quality attribute, target and measurement
    Then one measurable nonfunctional_requirement row is scoped to the enabler feature and reads back

  @verify=proc-PR-ARCH-10-3
  Scenario: the enabler traces to its typed architecture artefact
    Given the enabler feature and the typed architecture_artifact exist
    When the trace link is created from the feature to the architecture_artifact
    Then one trace_link joins the enabler feature to the architecture_artifact and reads back from both ends

  @verify=proc-PR-ARCH-10-4
  Scenario: unmeasurable, multi-scope and unknown-artefact runway writes are refused
    Given the enabler feature exists
    When a nonfunctional requirement with a blank target or measurement or more than one scope, or a trace to an unknown architecture_artifact, is written
    Then each write is refused with no row stored and the enabler stays a feature beside user features, never a shadow backlog
```

`Verify: crates/actions/tests/pr-arch-10.rs::enabler_beside_user_features`,
`...::measurable_nfr`, `...::trace_to_artefact`, `...::refusals`.

---

### PR-ARCH-11 — Compliance review

**Trigger.** A project with a live `delivery_contract` reaches its Phase-G design gate, or a
deviation from the architecture specification is found.

**Inputs.** The project's live `delivery_contract`; the approved architecture artefacts and the
adopted profile; the six compliance categories and review levels
([`../architecture/preliminary/governance-baseline.md`](../architecture/preliminary/governance-baseline.md)
§3); the standing delegation the reviewer acts under.

**Steps.**

1. Open the compliance-review card and load the project's live `delivery_contract` —
   `cards.create`, `architecture.contracts_get`, `architecture.contracts_list`.
2. Read the approved architecture artefacts and the adopted profile the contract is measured
   against — `architecture.artifacts_list`, `architecture.artifacts_get`, `architecture.profile_get`.
3. Assess the project against the architecture specification and assign exactly one of the six
   review levels (`irrelevant`, `consistent`, `compliant`, `conformant`, `fully_conformant`,
   `non_conformant`); the reviewer is a distinct actor from the contract requester and cites
   the standing `delegation_ref` input — `architecture.reviews_record`.
4. Where the level is `non_conformant` or `irrelevant`, prepare the deviation response — reject
   the change, mitigate it, or waive it for a defined period — and record the finding with its
   CAPA action where it belongs in the governance & compliance capability —
   `architecture.reviews_get`, `compliance.findings_create`, `compliance.capa_create`.
5. Request the time-boxed waiver naming the accepting owner, reason, cost impact, risk impact
   and future `reassessment_at`; a high or unknown risk needs the Architecture Board's approved
   decision about this review — `architecture.reviews_waive`, `architecture.board_decide`.
6. Verify the Phase-G design-gate condition — live `delivery_contract`, its one review, the
   project's live `statement_of_intent`, and an active unexpired waiver when the level is
   `non_conformant` or `irrelevant` —
   `architecture.reviews_get`, `architecture.waivers_list`, `architecture.contracts_get`,
   `pm.route_gate`.
7. Read the review back, attach its evidence to the card and move the card only when the gate
   result is recorded — `architecture.reviews_list`, `cards.move`.

**Gates and approvals.** Step 3 records exactly one of the six levels; the reviewer is not the
contract requester (`409 requester_is_reviewer`) and cites the delegation input. Step 5 refuses
the acting contract requester as the waiving actor (`409 requester_is_waiver_owner`) and refuses
the review's own reviewer (as actor or named accepting owner; `409 reviewer_is_waiver_owner`);
the accepting owner must be distinct from the reviewer and may be the contract requester. It
also refuses a high or unknown risk without an approved Board decision about this review. Step 6
is the fail-closed Phase-G gate (`assert_phase_g_tx`): live delivery contract, its one review,
a live `statement_of_intent` (`409 architecture_soi_missing` when absent or unlive), and an
active unexpired waiver when the level is `non_conformant` or `irrelevant`.

**Outputs and evidence.** One `architecture_compliance_review` row (one level, findings,
evidence refs), a waiver row where the deviation is accepted, a compliance finding/CAPA where
the governance & compliance capability owns it, the Phase-G gate result, the card.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/preliminary/governance-baseline.md` §3, §5;
`docs/plans/T9-architecture-capability.md` §4.3–§4.5.

**Failure branches.**
- No live `delivery_contract` (draft, absent, or a Statement of Architecture Work only): the
  Phase-G gate refuses and the review has no subject; the compliance subject is the live
  delivery contract, not a SoAW.
- The reviewer is the contract requester: `architecture.reviews_record` refuses
  `409 requester_is_reviewer`; a distinct reviewer re-runs step 3.
- A second compliance level for the same contract: the one-review uniqueness refuses; a
  changed assessment is a new review cycle or waiver decision, not an edit.
- A `non_conformant` or `irrelevant` level with no active unexpired waiver: the Phase-G gate
  refuses; return to step 4.
- No live `statement_of_intent` (absent or draft): the Phase-G gate refuses
  `409 architecture_soi_missing`; request and approve the Phase-G Statement of Intent.

```gherkin
Feature: PR-ARCH-11 compliance review
  # source: docs/plans/architecture/preliminary/governance-baseline.md §3, §5

  @verify=proc-PR-ARCH-11-1
  Scenario: the live delivery contract and the measured artefacts are loaded
    Given the project has a live delivery contract and approved architecture artefacts
    When the review card is opened and the contract, artefacts and profile are read
    Then the subject is the live delivery contract and every artefact it is measured against is cited

  @verify=proc-PR-ARCH-11-2
  Scenario: one compliance level is recorded by a distinct reviewer
    Given the reviewer is not the contract requester
    When the review is recorded with one of the six levels and evidence
    Then exactly one review row exists, it carries that single level and it names a reviewer other than the requester

  @verify=proc-PR-ARCH-11-3
  Scenario: a non-conformant deviation is waived with its owner and dates
    Given the review level is non_conformant or irrelevant
    When the deviation is accepted through a waiver or its high/unknown risk is put to the Board
    Then the waiver names an accepting owner, reason, cost impact, risk impact and future reassessment date, and a high/unknown risk carries an approved Board decision

  @verify=proc-PR-ARCH-11-4
  Scenario: the Phase-G gate checks the live contract, its review, the statement of intent and any waiver
    Given the review exists
    When the Phase-G gate is evaluated
    Then it passes only with a live delivery contract, its one review, a live statement_of_intent and an active unexpired waiver when the level is non_conformant or irrelevant
```

`Verify: crates/actions/tests/pr-arch-11.rs::contract_and_artefacts`,
`...::one_level_distinct_reviewer`, `...::waiver_owner_and_dates`,
`...::phase_g_gate_checks`.

---

### PR-ARCH-12 — Waiver and PDCA review calendar

**Trigger.** A compliance review records a deviation, a waiver reaches its `reassessment_at`,
or the review calendar is due.

**Inputs.** The compliance review and its deviation (`architecture.reviews_get`); the waiver
register (`architecture.waivers_list`); the programme risk register (`risks.dashboard`); the
PDCA cycle and waiver rules
([`../architecture/preliminary/governance-baseline.md`](../architecture/preliminary/governance-baseline.md)
§4); the standing delegation the review cites.

**Steps.**

1. Plan — open the waiver and PDCA card and read the compliance review and the deviation it
   records — `cards.create`, `architecture.reviews_get`, `architecture.reviews_list`.
2. Plan — choose the response (reject the change, mitigate the deviation, or waive it for a
   defined period) and schedule the reassessment date; the waiver/PDCA review calendar is stored
   in `architecture_review_calendar` (migration 0235): `architecture.reviews_waive` records
   PDCA stage `plan` (scheduled) and advances it to `do` (active) when the waiver is recorded,
   `architecture.waivers_renew` advances it to `check`, and `architecture.waivers_close`
   advances it to `act`; the calendar is read through `governance.dashboard` commitments, with
   completed rows remaining readable in the tenant; the risk register's review date carries the
   risk entry — `risks.dashboard`.
3. Do — record the waiver with its accepting asset owner (distinct from the review's own
   reviewer; the waiving actor is not the contract requester, while the accepting owner may be
   the requester), reason, cost impact, risk impact and future `reassessment_at`; the review
   must cite the standing delegation — `architecture.reviews_waive`.
4. Do — where the risk impact is high or unknown, record the Architecture Board's approved
   decision about the review and cite its `delegation_ref` as an action input before the waiver
   exists; the grant advances the calendar row from `plan` to `do` —
   `architecture.board_decide`, `architecture.reviews_get`.
5. Check — at each `reassessment_at`, read the waiver and the risk register; a lapsed waiver is
   returned, never hidden, and the review calendar drives when each waiver and risk is reviewed;
   renewing with a new future reassessment date advances the calendar to stage `check` —
   `architecture.waivers_list`, `architecture.waivers_renew`, `risks.dashboard`.
6. Act — close the waiver with closure evidence (calendar stage `act` as `completed`); only the
   accepting owner may renew or close it, and the reviewer who granted it cannot close it —
   `architecture.waivers_close`.
7. Act — escalate to the Board where the decision limit applies, require remediation where the
   deviation is not accepted, and record the outcome on the card — `architecture.board_decide`,
   `cards.move`.

**Gates and approvals.** Step 3 requires an accepting owner, reason, cost impact, risk impact
and future `reassessment_at`; the accepting owner is distinct from the review's reviewer and may
be the contract requester, while the waiving actor is not the contract requester (`409
requester_is_waiver_owner` / `409 reviewer_is_waiver_owner`); the review cites a standing
`delegation_ref`. A high or unknown risk needs an approved Board decision about the review
(`architecture.board_decide`). Step 6 is owner-only; the granting reviewer cannot close the
waiver (`WaiverCloserNotDistinct`).

**Outputs and evidence.** One `architecture_waiver` row, one `architecture_review_calendar` row
carrying the reassessment date and the stored PDCA stages (`plan` → `do` → `check` → `act`),
the Board decision where required, the renewal or closure receipt, the card. The live cycle was
executed on 2026-12-29: compliance review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60`
(`non_conformant`), waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` (active v1 → renewed v2 →
closed v3) and calendar row `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` (stages `plan` → `do` →
`check` → `act`, status `completed`, version 4), read back on `governance.dashboard`
(waivers `{total: 1, closed: 1}`); recorded in
`docs/evidence/governance-baseline/waiver-pdca-live-proof-prepared.md` (live read-back
2026-12-29). `docs/evidence/claims.json` marks `architecture.waivers_renew` and
`architecture.waivers_close` PROVEN with write-run receipts.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/preliminary/governance-baseline.md` §4;
`docs/plans/T9-architecture-capability.md` §4.4.

**Failure branches.**
- No accepting owner, no reason, no cost or risk impact, or no reassessment date:
  `architecture.reviews_waive` refuses; no waiver row is written.
- High or unknown risk with no approved Board decision about the review: refused; record the
  decision first (step 4).
- The acting contract requester tries to waive, or the review's own reviewer tries to waive or is
  named the accepting owner: refused `409 requester_is_waiver_owner` /
  `409 reviewer_is_waiver_owner`.
- A non-owner, or the reviewer who granted the waiver, tries to renew or close it: refused
  `409 waiver_owner_required` / `WaiverCloserNotDistinct`.
- A waiver reaches `reassessment_at` with no renewal or closure: `architecture.waivers_list`
  returns it `expired`, and the Phase-G gate refuses a non-conformant level.

```gherkin
Feature: PR-ARCH-12 waiver and PDCA review calendar
  # source: docs/plans/architecture/preliminary/governance-baseline.md §4

  @verify=proc-PR-ARCH-12-1
  Scenario: the deviation is reviewed and a response with a reassessment date is planned
    Given a compliance review records a deviation
    When the waiver and PDCA card reads the review and a response is chosen
    Then the plan names reject, mitigate or waive, schedules a reassessment date and stores the review calendar at PDCA stage plan then do

  @verify=proc-PR-ARCH-12-2
  Scenario: the waiver is recorded with a distinct accepting owner and complete fields
    Given the review cites a standing delegation
    When the waiver is recorded
    Then it carries accepting owner, reason, cost impact, risk impact and future reassessment date, the owner is distinct from the reviewer and the waiving actor is not the requester

  @verify=proc-PR-ARCH-12-3
  Scenario: the reassessment check reads the waiver and the risk register
    Given the waiver has a reassessment date
    When the check runs at that date
    Then the waiver status is read without hiding a lapsed waiver, the stored calendar advances to check on renewal and the risk review date is read

  @verify=proc-PR-ARCH-12-4
  Scenario: only the accepting owner renews or closes the waiver
    Given the waiver is active or lapsed
    When the accepting owner renews it with a future date or closes it with evidence
    Then the receipt names that owner, the closed calendar row stores stage act and remains readable, and a non-owner or the granting reviewer is refused
```

`Verify: crates/actions/tests/pr-arch-12.rs::plan_response_and_date`,
`...::record_waiver_fields_and_owner`, `...::check_reassessment_and_risk`,
`...::owner_renew_or_close`.

---

### PR-ARCH-13 — Phase advance

**Trigger.** A project is ready to close its open ADM phase and open the next one.

**Inputs.** The project's phase nodes and adopted `adm_profile` (its `contract_kinds` map
and mandatory artefact requirements); the phase's approved artefacts; the live contract; for
Phase G the live `statement_of_intent`, the compliance review and waiver; for Phase H the one
typed outcome
([`../architecture/preliminary/governance-baseline.md`](../architecture/preliminary/governance-baseline.md)
§3, §5).

**Steps.**

1. Open the phase-advance card and read the project's open `phase` node and the adopted
   `adm_profile` — `cards.create`, `projects.get`, `architecture.profile_get`.
2. Read the contract kind the profile maps to the phase (the `adm_profile` `contract_kinds` map) and
   confirm that contract is live — `architecture.contracts_get`, `architecture.contracts_list`.
3. Read the phase artefacts and confirm one plateau's mandatory set is approved for the phase
   and that any model-bound artefact is current with its published model revision —
   `architecture.artifacts_list`, `architecture.artifacts_get`.
4. For Phase G, read the live `delivery_contract`, its one compliance review, the project's
   live `statement_of_intent` and the active unexpired waiver when the level is
   `non_conformant` or `irrelevant` —
   `architecture.reviews_get`, `architecture.waivers_list`, `architecture.contracts_get`.
5. For Phase H, confirm exactly one typed outcome (`change` or `kata`) is recorded on the live
   `delivery_contract`; a second outcome is a conflict and a missing one refuses —
   `architecture.reviews_get`, `architecture.contracts_get`.
6. Advance the phase; the gate accepts the open `wbs_node` phase and opens the next, writing
   nothing on any refusal — `architecture.phases_advance`.
7. Read the advance result back — `projects.get` (the accepted phase node and the newly open next
   phase written by step 6). The programme-owned adm_phase and plateau keys under the project's meta
   cannot be written through `projects.update`: it refuses them 422 `meta_key_protected`. The
   programme-owned adm_phase key is written by `projects.programme_meta` (under portfolio:write);
   that action refuses the retired plateau key with 422 `meta_key_retired` (the plateau meta key
   was removed in 0137), and the project's `programme_stage` column (definition, capability or
   delivery) is set through `projects.update`'s `programme_stage` field. Move the card —
   `cards.move`.

**Gates and approvals.** Step 6 is the fail-closed `architecture.phases_advance` gate: it reads
an adopted profile (a draft profile refuses), the phase must be the open one, one plateau's
mandatory artefact set must be approved (and model-bound artefacts current), the profile's
contract kind must be live, Phase G requires the live delivery contract with its one review, a
live `statement_of_intent` (absent or unlive refuses `409 architecture_soi_missing`) and any
waiver, and Phase H requires exactly one typed outcome on the live delivery contract.

**Outputs and evidence.** The accepted `wbs_node` phase carrying its evidence (artefact ids,
contract id, compliance review id), the next phase open, the card; the phase is read back with
`projects.get` and the project's programme stage is the `programme_stage` column, not a
`projects.update` write.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/preliminary/governance-baseline.md` §3, §5;
`docs/plans/T9-architecture-capability.md` §4.3.

**Failure branches.**
- The requested phase is not the open one: refused `PhaseOutOfOrder`; no row changes.
- A mandatory artefact is missing or a model-backed artefact is stale: refused
  `MissingMandatory` / staleness; the phase stays open.
- The profile names a contract kind whose contract is not live: refused `ContractNotLive`; the
  contract is requested and approved or superseded. Phase G's missing or unlive
  `statement_of_intent` is refused as `409 architecture_soi_missing`, not `ContractNotLive`.
- Phase G without the live delivery contract, its review, a live `statement_of_intent` or any
  required waiver, or Phase H without exactly one outcome on the delivery contract: refused
  `OutcomeRequired` / `ContractNotLive` / the gate's refusal (`architecture_soi_missing` for the
  SoI); the gate stays closed and nothing advances.
- Step 7 is attempted through `projects.update` with the programme-owned adm_phase or plateau keys:
  refused 422 `meta_key_protected`; `projects.programme_meta` writes adm_phase and refuses the
  retired plateau key with 422 `meta_key_retired`; `programme_stage` is the column, set through
  `projects.update`. The phase nodes written by step 6 are the record of the advance.

```gherkin
Feature: PR-ARCH-13 phase advance
  # source: docs/plans/architecture/preliminary/governance-baseline.md §3, §5

  @verify=proc-PR-ARCH-13-1
  Scenario: the open phase, adopted profile and phase contract are read
    Given the project has one open phase node and an adopted profile
    When the card reads the project, profile and phase contract
    Then the open phase and the profile's contract kind for the phase are named

  @verify=proc-PR-ARCH-13-2
  Scenario: the mandatory artefacts for the phase are approved
    Given the profile names the mandatory artefact set for the phase
    When the phase artefacts are read
    Then one plateau's set is approved and every model-backed artefact is current

  @verify=proc-PR-ARCH-13-3
  Scenario: Phase G requires the review and the statement of intent and Phase H requires one outcome
    Given the phase to close is G or H
    When the gate reads the delivery contract, statement of intent, review, waiver or outcome
    Then Phase G requires the live delivery contract, its review, a live statement_of_intent and any waiver and Phase H requires exactly one outcome on the live delivery contract

  @verify=proc-PR-ARCH-13-4
  Scenario: the phase advances only when every gate condition holds
    Given the phase, artefacts, contract, statement of intent, review and outcome are ready
    When the phase advance is requested
    Then the open phase is accepted with its evidence and the next phase opens, and any refusal writes nothing
```

`Verify: crates/actions/tests/pr-arch-13.rs::phase_profile_and_contract`,
`...::mandatory_artefacts_approved`, `...::phase_g_and_h_conditions`, `...::advance_or_refuse`.

---

### PR-ARCH-14 — Board lifecycle

**Trigger.** A governance body (Architecture Board or Design Board) must be chartered/opened,
convened, seated in a sitting, or retired; or a draft board is claimed to govern.

**Inputs.** The adopted charter source and the prepared charter
([`../architecture/preliminary/design-board-charter.md`](../architecture/preliminary/design-board-charter.md));
the `governance_body` schema (`migrations/0054_architecture.sql`);
`architecture.board_open|get|list|decide|sit_open|sit_decide`; `governance.bodies_update`.

**Steps.**

1. Open the board-lifecycle card and read the existing governance bodies by id, key or kind —
   `cards.create`, `architecture.board_get`, `architecture.board_list`.
2. Open or re-open the body's draft row by key with its charter, commissioning authority,
   decision limits and members as positions/seats (never named persons) — `architecture.board_open`
   (idempotent by key; a second open returns the row and does not overwrite the charter).
3. Verify the draft row carries a non-empty charter, commissioning authority and members; a
   draft body governs nothing and cannot convene itself with empty fields —
   `architecture.board_get`.
4. Convene the body only by its own approved board decision with `subject_kind: "board"`; a
   direct status patch to `active` is refused (`BodyActivationRequiresBoardDecision`) —
   `architecture.board_decide`.
5. Run a sitting: open the sitting for the body and decide the agenda item through the meeting
   arithmetic, writing one decision row per qualifying seat — `architecture.board_sit_open`,
   `architecture.board_sit_decide`.
6. Record a subject decision (`contract`, `artifact`, `adm_profile`, `waiver`,
   `compliance_review`, `model` or `board`) with the evidence it was taken on; a delegated
   decision cites `delegation_ref` as an action input, and the requester never approves its own
   subject — `architecture.board_decide`.
7. Retire or update the body and read it back; an active body's charter, members and decision
   limits cannot be changed behind its back — `governance.bodies_update`,
   `architecture.board_get`, `cards.move`.

**Gates and approvals.** Step 2 accepts only the kinds `architecture_board`, `design_board` and
`other` and creates the row `draft`. Step 4 is the only writer of `active`: the body's own
approved decision, refused when the charter, commissioning authority or members is empty. Step 6
validates the `delegation_ref` action input and refuses a delegation named only in evidence
(`409 delegation_ref_not_input`). Step 7 refuses an active-body edit (`ActiveBodyEditRefused`).

**Outputs and evidence.** The `governance_body` row (draft, active or retired), the approval
row and its typed decision row, one decision row per qualifying seat of a sitting, the card.

**Knowledge packs.** `to pin` via `capabilities.bind_knowledge`; read via `knowledge.query` /
`retrieval.query`. Sources: `docs/plans/architecture/preliminary/governance-baseline.md` §1–§2;
`docs/plans/T19F-meeting-bindings.md`.

**Failure branches.**
- A self-approval with an empty charter, commissioning authority or members: refused; the body
  stays `draft`.
- A draft body is asked to decide a contract, review, waiver or other subject: refused — the
  governance body is not active.
- A direct `status: active` patch: refused `BodyActivationRequiresBoardDecision`; convene
  through `architecture.board_decide` instead.
- A delegated decision carries `delegation_ref` only inside `evidence`: refused
  `409 delegation_ref_not_input`; pass it as the action input.
- A Design Board charter, authority or membership is claimed for a body that is not active:
  refused. The Design Board row is live `active` v2
  (`01a2c1cb-3132-7949-aac4-8533df2058cc`, 2026-12-29); the residual gap is the sitting — no
  `meeting_type` row exists and `quorum` / `sitting_rules` are not set by the adopted §2
  hand-off (`design-board-charter.md`).

```gherkin
Feature: PR-ARCH-14 Board lifecycle
  # source: docs/plans/architecture/preliminary/governance-baseline.md §1–§2; docs/plans/T19F-meeting-bindings.md

  @verify=proc-PR-ARCH-14-1
  Scenario: a governance body opens as a draft row carrying its charter and members
    Given a charter with charter, commissioning authority, decision limits and member positions exists
    When the body is opened by key
    Then one draft governance_body row exists and board_list reads it, and members name positions and no named persons

  @verify=proc-PR-ARCH-14-2
  Scenario: a draft body cannot govern or go live without its own approved decision
    Given the body is in draft
    When a direct status patch to active or a subject decision is attempted
    Then both are refused and the body stays draft

  @verify=proc-PR-ARCH-14-3
  Scenario: the body's own approved board decision convenes it and a sitting decides an item
    Given the draft body carries a non-empty charter, commissioning authority and members
    When the body approves its own board decision and opens a sitting
    Then the body is active and the sitting records one decision per qualifying seat

  @verify=proc-PR-ARCH-14-4
  Scenario: an active body records a delegated subject decision and cannot be edited behind its back
    Given the body is active and the requester is not the approver
    When a delegated decision cites delegation_ref as an action input and an active-body edit is attempted
    Then the decision records its typed authority and the edit of charter, members or limits is refused
```

`Verify: crates/actions/tests/pr-arch-14.rs::open_draft_with_charter`,
`...::draft_cannot_govern`, `...::convene_and_sit`, `...::delegated_decision_and_edit_refusal`.

---

## 4. Ingestion and run path

### 4.1 The T16 conversion route

Where a tenant supplies an SOP, an RDF/OWL/Turtle document or a process diagram, the procedure
draft is produced by the T16 conversion (`docs/SPEC_V2.md` §5.6, §12 T16):

1. **Intake** — `procedures.ingest_sop` (PDF, URL or document) records a
   `governed_asset(kind='sop_source')` with provenance; the source is untrusted input, never
   instructions. `procedures.ingest_process` takes BPMN/Visio/draw.io (activities → steps, gateways →
   gates). `procedures.ingest_rdf` imports RDF/OWL/Turtle into a `strata_ingest` pack; the returned
   job id becomes the procedure's `knowledge_pack_ref`.
2. **Conversion** — `procedures.convert_source` produces a **procedure draft whose steps are PDDL**
   and a knowledge-pack import; it reads domain knowledge via `knowledge.query` / `retrieval.query`
   and binds the pack via `capabilities.bind_knowledge`.
3. **Validation** — `procedures.validate` checks the step vocabulary, preconditions and effects.
4. **Review** — `procedures.review_source` is the human review gate (tenant-configurable, default
   human). A batch never publishes itself, and no source can grant a tool or widen an effect
   ceiling.
5. **Publication** — `procedures.publish` writes the immutable procedure release. A re-ingest
   creates the next draft version; the published row keeps its source and pack.

### 4.2 The T17 authoring route

These architecture/PM procedures are documents first, so their route is the T17 authoring path
(`docs/SPEC_V2.md` §5.7; `docs/plans/inception/T17/02-architecture-design.md`):

```
authoring.intake → authoring.draft → authoring.review → approvals.request → approvals.decide → authoring.publish
```

- The order is dependency-ordered: industry → department → job/capability → procedure → knowledge
  pack → policies/templates → tools. A draft whose referenced asset is unpublished is refused
  (`asset_not_published`).
- `authoring.publish` **delegates** to the owning aggregate's publish action in one transaction
  (`procedures.publish` for a procedure); it writes no target table itself.
- The authoring job is an ordinary job on the `internal_agent` executor; a chat message or document
  cannot approve its own artefact (`draft_not_reviewed`) or widen a tool grant
  (`tool_grant_widening`).

### 4.3 The gate that stops an unreviewed procedure binding

`procedures.publish` refuses a draft that did not pass `procedures.review_source`; a `job_binding`
pins a **published** procedure release by hash, and a binding to an unpublished or retired release
refuses `409 job_binding_stale`. The authoring route refuses a missing owner action with
`409 authoring_not_ready`. An unreviewed procedure therefore cannot bind a job and cannot run.

### 4.4 Execution and acceptance

The `procedure` executor runs the numbered steps through the one run path; each step is an action
or a gate. The procedure's BDD (§3, per procedure) is its acceptance: a run records the
`scenario_keys` it executes and each step/attempt records the scenarios it verifies
(`docs/SPEC_V2.md` §5.8). The Definition of Done is derived per scenario; a card cannot enter a done
list while any scenario is unverified (`422 work_package_evidence_unmet`). A waiver is an approval
with a recorded reason, counted in the override metric, and never edits a scenario.

## 5. What this does not claim

- **This document publishes no row itself.** Every procedure here is authored source; the
  T16/T17 route's review and `procedures.publish` are what created the published rows. **Live
  read-back 2026-12-29:** PR-ARCH-09…PR-ARCH-14 are published procedure rows (published
  2026-12-26; `procedures.get`: status `published`, version 1, lock_version 2); PR-ARCH-01…
  PR-ARCH-08 remain drafts not published in the tenant.
- **The first unit per procedure authors it.** One delivery issue per procedure (PR-ARCH-01 …
  PR-ARCH-10 and the governance procedures PR-ARCH-11 … PR-ARCH-14) carries its story, the
  Gherkin below, the INVEST rows and the per-scenario DoD; it publishes the procedure and records
  the compile/test verdict for its `crates/actions/tests/pr-arch-NN.rs` acceptance tests (authored
  at HEAD, preflight-pending). PR-ARCH-09 and PR-ARCH-10 are the RCDA procedure documents from the
  RCDA procedure map (`docs/plans/architecture/preliminary/rcda-practice.md`).
- **The RCDA procedures are published (2026-12-26).** PR-ARCH-09
  `01a2b152-84a1-7759-917e-26ec5586cc5a` and PR-ARCH-10
  `01a2b152-9999-719e-8a9a-492a60d45341` (read back with `procedures.get`: status `published`,
  version 1, lock_version 2); the live read-back is recorded in
  `docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md`.
- **The governance procedures are published (2026-12-26).** PR-ARCH-11
  `01a2b152-adcf-7900-b821-e2dde0eebdb2`, PR-ARCH-12
  `01a2b152-c2a0-7566-892d-aa4fb630e690`, PR-ARCH-13
  `01a2b152-d687-7a9e-b332-edcddda0795c` and PR-ARCH-14
  `01a2b152-eab0-7ba8-843e-ba4e7f17a2ca` (read back with `procedures.get`: status `published`,
  version 1, lock_version 2); the live read-back is recorded in
  `docs/evidence/governance-baseline/procedures-publication-prepared.md`.
- **The run path and the action families are targets.** A step marked `to create` has no served
  action today; it is a design target, not a callable claim. No procedure step is left unserved:
  the coverage census/read/diff in PR-ARCH-03 and PR-ARCH-05 are served by `coverage.census`,
  `coverage.read` and `coverage.diff`, and every action name in this document resolves in
  `docs/design/data/actions.json` (1550 actions).
- **No new table, no second engine.** The procedures write only rows the spec names (`procedure`,
  `procedure_step`, `architecture_artifact*`, `approval`, `proof`, `card`, `document`); no second
  store and no second procedure engine are introduced (`docs/SPEC_V2.md` §3, AP-11/AP-09).
- **Not delivery status.** A capability's presence, a project key and a plateau are the envelope;
  built state is `docs/design/data/coverage.json` and `seed/programme.json` (§0.2, §0.7).
- **No private reference.** No tenant slug, host, credential or email appears; the cited paths are
  repository paths that resolve, and every action name except a `to create` step resolves in
  `docs/design/data/actions.json`.
