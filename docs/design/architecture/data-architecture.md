# Data architecture — the conveyor record

The conveyor record is one Postgres database owned by the conveyor server. It is born-locked: every
service keeps its own database and its own user, and no service reaches into another's tables. This
document is the TOGAF Phase C data architecture for that record — its principles, its conceptual and
logical model, its tenancy boundary, its lifecycle and its invariants. The machine-readable
catalogue is `data-entities.json`; the physical table list below and the canonical ERD are generated
from it, so the picture and the record cannot disagree.

## 1. Scope and sources

| In scope | Out of scope |
|---|---|
| The tables created by the root `migrations/*.sql` — the conveyor record DB | The four `apps/*` services' own databases (the research, licensing, inference-router and scientific stores); see §11 |
| The catalogue `docs/design/architecture/data-entities.json` | The published snapshot `docs/design/data/architecture.json`, which is generated from the live record and must never be hand-edited |
| The generated physical catalogue and ERD | Cluster-level storage (Postgres roles, backups, the standby); that is the estate's data runbook, not this record's model |

`docs/design/data/coverage.json` is a gitignored build output (`.gitignore` ignores
`/docs/design/data/*` except `actions.json` and `issues.json`), regenerated and verified by
`python3 scripts/build-coverage.py --check`, not a committed snapshot.

Sources: `docs/SPEC_V2.md` §8.1 (the artefact standard's Phase C data set), the T9 architecture
plan's artefact standard, and the migrations themselves — every table fact in this document is
derived by replaying those files, never typed from memory.

The catalogue is `docs/design/architecture/data-entities.json` (`data-entities/v2`): one entry per
current table carrying its bounded `context`, its `created_in` migration, its `tenancy` state, its
declared `lifecycle_class`, its authored `definition`, `glossary_term`, `owner`, `classification`
and `retention_class`, whether it is a `core` entity, its foreign-key `relationships`, and every
derived column (type, nullability, default, constraints) with the same authored metadata and its
`glossary_term`. The top-level `glossary` holds one definition per term (term, definition, owner and
steward) and `external_stores` is the inventory outside the record DB (§11).
`scripts/check-data-architecture.py` derives the physical half (the table and column set, the RLS
state, the constraints, the foreign keys) from the migrations and refuses any disagreement, an
undescribed table or column, a duplicate glossary term, a lifecycle class that contradicts the
columns, or an uncatalogued store; the authored half is what the SQL cannot say.

## 1.1 The data family's owner

The data family has one owner: the ArchiMate `data_entity_catalog` in
`docs/design/architecture/data-entities.json` (the 66 live catalogue rows). The UML `logical_data`
form is **derived** from that catalogue and is not authored independently; the one live draft
`logical_data` artefact is retired in favour of it, because a second form would be a second owner
(conveyor#1578).

## 2. Data principles

The data principles are AP-21…AP-33 of the PF-1 v5 catalogue (`docs/architecture/principles/catalogue.v5.json`).

- **AP-21 — One record database, born-locked.** Every service owns exactly one database and one user.
  A delivery service never reuses another's credentials and never queries another's tables. Exchange
  is by typed action, not by join.
- **AP-22 — Tenant isolation is a database policy, not a query convention.** Every tenant-scoped table
  enables and forces row-level security with a `tenant_isolation` policy keyed on
  `app_current_tenant()`. A table without a tenant column is a deliberate global, named in the
  catalogue's `tenancy_allowlist` with its reason; the gate refuses an un-explained table.
- **AP-23 — Identity and concurrency are explicit.** Rows carry `uuidv7()` primary keys (time-ordered),
  natural keys where the domain has one (`tenant.slug`, `project.key`, `programme.key`), and a
  `version` column on mutable aggregates for `If-Match`. An append-only fact carries `created_at`
  and no `version`.
- **AP-24 — The outbox is the only fan-out source.** `event` is the transactional outbox: a state
  change and its event commit together, and every consumer reads the outbox rather than another
  domain's tables.
- **AP-25 — Append-only facts are told apart from mutable aggregates.** The catalogue declares each
  table's `lifecycle_class` (`append-only`, `mutable`, `soft-delete`, `configuration`) and
  `scripts/check-data-architecture.py --check` verifies it against the derived columns: an
  append-only table may not carry `updated_at` or `deleted_at` without an authored exception and
  reason (the grant-enforced ledgers carry one), a soft-delete table must carry `deleted_at`, and a
  mutable or configuration table may not carry `deleted_at`.
- **AP-26 — Generated artefacts are never hand-edited.** The physical catalogue section of this
  document and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`.
  The same rule applies to the published design snapshot, which only the publisher writes.
- **AP-27 — Metadata is data, generated and annotated.** The catalogue derives the physical facts
  from the migrations and authors only what SQL cannot say; a field is described before it can be
  used: a column with no definition, owner and classification is a gate failure, not an omission.
- **AP-28 — Lineage is a derived read model.** Lineage edges are computed from recorded ledgers,
  stored references, hashes and declared schema or model links; the record does not add a write path
  only to please a lineage graph.
- **AP-29 — Governance is rows.** Owner, steward, classification, retention class, quality rule and
  threshold are rows or catalogue fields with an evidence gate; measures are computed at read time
  from rows (D37), never stored as opinions.
- **AP-30 — Master data once.** Every master fact has one canonical key and one system of record; a
  cross-system identity is a pinned crosswalk entry, and the record never copies another system's
  row to resolve identity.
- **AP-31 — Lifecycle is declared and verified.** Append-only facts, mutable aggregates, soft-delete
  rows and retention classes are declared; the catalogue check verifies the declaration against the
  columns; retention is a policy with an enforcing test, not a constant in a prune function.
- **AP-32 — Dissemination is evidenced.** Every served page or published output carries a recorded
  reference (id, hash, version) to the document rows and record rows it was produced from.
- **AP-33 — External stores are in the inventory.** Every persistent store is named with its owner,
  boundary, retention class and access path; a persistent store that appears in no inventory is
  drift.

## 3. The conceptual model

### 3.1 Tenancy and identity

`tenant` is the scoping root: its id is the key every scoped row carries. `app_user` is a **global**
identity (a person, an agent or a service), deliberately not tenant-scoped; `membership` joins a
user to a tenant and is the row that scopes them. `platform_admin` is a platform-level operator
grant, also global. `invite` and `tenant_role_scope` carry onboarding and role scope; `secret` holds
write-only credentials; `host_registry` names the hosts an action may reach (a name a caller can
use, never an address a caller can supply).

### 3.2 Programme and delivery

The delivery spine is `programme` → `programme_tranche` → `project` → `development_project`. A
tranche review is a `programme_tranche_review`; baselines are `programme_baseline` and
`project_baseline`; dependencies are `project_dependency`; the register is `project_register_item`.
The work breakdown is `wbs_node`, and a unit's proof policy is `proof_policy` with its certificate
`proof`. `repository` and `project_repository` bind the delivery to its source; `stakeholder_profile`
is the MSP stakeholder analysis, distinct from `project_stakeholder` (who is involved). `lesson` is
the lessons register.

### 3.3 Architecture

The ADM record is `artifact_type` (the seeded standard), `adm_profile` (the tailored phase/plateau
requirement set), `architecture_artifact` with its entries and links, `architecture_contract`,
`architecture_compliance_review`, `architecture_waiver` and `architecture_maturity`. Models are
`model`, `model_element`, `model_relationship`, `model_validation_run` and `model_view`; a view's
connectors are `view_connection`/`view_object`. `governed_asset` holds requirements, principles and
ADRs under one lifecycle; `revision` is their one history table; `principle_conflict`,
`quality_evaluation`, `governance_body` and `trace_link` complete the governance web.

### 3.4 Work and execution

A `board` holds `list`s; a `list` holds `card`s of a `card_type`, with labels and custom fields. The
`card_ledger` is the append-only transition record. Execution is `run` → `run_step`, against a
`process` → `process_step`; `workflow` names the run's workflow. `task`/`task_list` are the
lightweight checklist; `conversation`/`conversation_turn` hold the interaction with the copilot.

### 3.5 Governance and decisions

`approval` is the gate; `approval_decision` is one person's decision on it; `approval_policy` sets
the gate rules. `decision` is the decision ladder's record, with option sets and policy refinements;
`gate_refusal` records a refused gate. The approval ladder is the only route to a state transition.

### 3.6 Knowledge and procedures

`document` is the authored content attached to cards, projects and artefacts. `authoring_asset` and
`authoring_intake` carry the authoring pipeline; `knowledge_retrieval` records what was retrieved.
`procedure` is the SOP a step is judged against — distinct from `process`, the ordered work a card
executes.

### 3.7 Benefits

`benefit_profile` defines a benefit; `benefit_link` maps it to the delivery that realises it;
`benefit_measurement` records a measured value against a baseline and target; `benefit_transition`
records the move between measured states.

### 3.8 Inference and tools

`tenant_inference_endpoint` and `laya_inference_config` bind a tenant's model route; `inference_call`
records one routed call. The prompt registry is `prompt` (with its audits and sections); the tool
estate is `tool`/`toolkit`/`tool_source`/`tool_binding`, and `tool_call` is the broker's ledger entry
for one call. `runner_run`/`runner_artefact` record the executor; `capability` with its agent,
knowledge and relation rows is the configured agent capability.

### 3.9 Improvement and evaluation

`kata` is one improvement cycle, with adoption, candidate, get, measurement, propagation and revert
rows. `eval` is the evaluation suite: cases, runs, results, grades, metrics, traces and versions.
`benchmark_*` holds the benchmark suites, cases, instances and runs.

### 3.10 Operations and licensing

`andon_state` is the flow-protection signal; `coach_interruption` and `coach_remedy` are the coach's
records; `feedback` is the feedback intake; `metric_threshold` and `metric_reconciliation` are the
measured-level thresholds and the reconciliation record. `app_licence` and `commercial_price` are the
licensing and commercial records.

### 3.11 Organisation, jobs, meetings and authority

The `organisation` bounded context owns **jobs, departments, positions, authority and decision
forums** (`data-entities.json` `contexts.organisation`): 21 tenant-scoped tables, all FORCE RLS with
tenant isolation, all catalogued under the owner `conveyor-organisation-data-owner`. Nineteen are
`mutable`; `job_department` and `position_delegation` are `append-only` / `permanent`. `job` is the
one `restricted` / `operational` table; the other 20 are `internal` / `tenant-lifetime`. None is a
`core` ERD entity.

**Organisation spine and job releases** (`0001_platform.sql`, `0040_organisation.sql`,
`0074_organisation_layers.sql`, `0109_release_layers.sql`):

| Table | Role |
|---|---|
| `industry` | Top of the organisation spine: one tenant may hold several industries, each with `key`, `name` and `status` (`active` \| `retired`); the departments inside it are ordered. |
| `department` | One department concept, not a fork: the `(tenant, name, parent_id)` table grows `industry_id`, `ordinal`, `is_primary` and `archetype`; ordered inside an industry with exactly one primary department per industry. |
| `job_catalogue` | The position/job definition: the editable draft anatomy lives in `definition` (`job_key`, `industry_id`, `family`, `title`, `status`, `meta`); a catalogue row is never executed directly. |
| `job_department` | The ordered placement of a job in one or more departments of its industry, from 1, with exactly one primary (`job_department_*` FKs to `job_catalogue` and `department`). |
| `job_release` | The immutable compiled release: `release_hash` (SHA-256 over the canonical snapshot) and `release_snapshot`; publishing again writes a new row, never an edit. |
| `job_binding` | Position × release × executor binding: pins `job_id`, `release_id`, `release_hash`, `release_snapshot`, `capability_id`, `process_id`, `capability_agent_id` and `executor_kind`. |
| `organisation_layer` | Release knowledge layers base → industry → department archetype → department → job: one row per `(tenant, level, scope, kind)` with an optional `value` and a `required` flag that tightens downward only. |
| `organisation_layer_setting` | The layer/kind declarations a release compiles from: one declaration of one kind at one layer, with `archetype` keying rows by `(industry, archetype)`; stores declarations only, never a compiled result. |
| `job` | V1's durable work queue (`kind`, `dedupe_key`, `status` `pending` \| `running` \| `succeeded` \| `failed` \| `dead`, `payload`, `run_after`, `attempts`, `max_attempts`, lease fields, `last_error`, `continuation`). Distinct from `job_catalogue` (the position): two concepts, two stores, neither renamed into the other; a job is claimed by a state transition guarded by `lease_token`, not by `If-Match`. |

**Authority, seats and RACI** (`0095_job_authority.sql`, `0119_organisation_position.sql`,
`0123_portfolio_hierarchy.sql`, `0144_safe_levels.sql`, `0121_organisation_raci.sql`):

| Table | Role |
|---|---|
| `job_authority` | The tenant's meta-role × action authority matrix: stores only the cells a tenant changed; an absent row is the compiled default; a binding narrows, never grants. |
| `position` | A seat, not a person: one command edge (`parent_position_id`), one scope (`scope_kind` over `tenant`, `department`, `portfolio`, `value_stream`, `programme`, `tranche`, `project`, `team`, `work_package` and `capability`, with exactly one matching scope FK and none for `tenant`), an optional holder (`holder_user_id` NULL = vacant) and optional `job_id`/`binding_id`; the line chain is tenant → department → job and the change chain is the tenant-scoped portfolio seat → programme → project → work package; `chain_of_command` is the only ancestry read. |
| `position_authority` | Withholds or grants one `decision_class` on one `action` for one seat (`allowed`, `max_effect`, `updated_by`). |
| `position_delegation` | Moves an authority to a user (`from_user_id` → `to_user_id`) and lapses on its own `ends_at`; append-only. |
| `raci_assignment` | A RACI `letter` on one subject (capability, department, programme, project or work package) naming a `position_id`, never a user; exactly one A per subject, R with no A refuses `responsible_required`, and one holder as A and R refuses `dual_control_same_holder`. |

**Decision forums** (`0065_meetings.sql`):

| Table | Role |
|---|---|
| `meeting_type` | The versioned forum policy: agenda sources, required participation, quorum, decision rule, evidence minimum, decision window, timebox, allowed outcomes, convener authority. A meeting pins `meeting_type_id` and `meeting_type_version`, so a policy change never rewrites an in-flight forum. |
| `meeting` | One instance on one card: convener (`convener_kind`, `convener_id`, `convener_governance_body_id`), type and version, `cadence_slot`, `opens_at`, `decision_window_end`, `closed_at`, `status`. |
| `meeting_agenda_item` | The resolved objects of an agenda item: `resolved_kind`/`resolved_id`, `participating_departments`, `evidence_refs`, `outcome`, `outcome_ref`, `defer_reason`, `closed_at`. |
| `meeting_attendance` | The seats: `participant_kind`/`participant_id`, `seat`, `department_id`, `invitation_state`, `response_state`, `delegated_from`. |
| `meeting_position` | The deliberation: `stance`, `rationale`, `conditions`, `commitment`, `surface`; one live position per participant per item, and a changed stance supersedes the old row (`superseded_at`). The meeting is a card plus a typed record; no table here is a second decision store — a meeting decision is an `approval_decision` row through the participant extension. |

**Collaboration** (`0122_collaboration.sql`): three layers, one rule — only an `approval` decides.

| Table | Role |
|---|---|
| `collaboration_request` | The structured layer: requester and addressee seats (`from_position_id`, `to_position_id`), a subject (`subject_kind`, `subject_id`), a closed-set `kind`, a `verdict` (NULL until the addressee answers) and, for a handoff, the `card_id` that carries the work ("a handoff is still a card"). |
| `message_thread` | The messaging layer's subject anchor: the subject is a card or an approval (`subject_kind`), `position_id` is the seat the thread belongs to, and `resolution_kind` (`card` \| `approval`) + `resolution_id` name the work it resolves into — never a second decision store. |

## 4. The logical model

### 4.1 Keys, scope and versioning

- Every table has a `uuidv7()` primary key unless it is a natural-key table (`tenant.slug`,
  `artifact_type.key`, `commercial_price.model`).
- A tenant-scoped row carries `tenant_id uuid NOT NULL DEFAULT app_current_tenant()`, and the RLS
  policy enforces it. The catalogue's `tenancy` column is the per-table truth.
- A mutable aggregate carries `version bigint` and is updated with an `If-Match` check; an
  append-only fact carries `created_at` only (and is never updated in place).
- A foreign key is the relationship of record: the catalogue's `relationships` are the actual
  `REFERENCES` edges, resolved through renames, with dropped tables removed.

### 4.2 Cardinalities the schema enforces

- One membership per (tenant, user); one platform-admin grant per user.
- One published `process` per (tenant, card type, key): the partial unique index is the invariant,
  not a handler check.
- One live root `run` per card; one live child run per (parent run, step); run depth is capped at 3.
- One `schedule` row per (tenant_id, kind, name): that tuple is the schedule's identity. One
  live `job` row per (tenant, kind, dedupe_key): a re-enqueue while one is pending or running is
  a no-op, never a second worker.
- One governance body membership per (tenant, body, user); one approval decision per gate and user.
- A `card` may name a parent card; a `wbs_node` may name a parent node; an `architecture_artifact`
  may supersede another of the same key. These self-references are parent/supersession edges, not
  second entities, and the ERD draws them as notes rather than loops.

### 4.3 The core ERD

`diagrams/er-canonical.mmd` is generated from the catalogue's `core` entities and their foreign
keys. The ERD is the readable backbone — tenancy, the delivery hierarchy, the work and execution
model, the architecture record, governance, benefits, the tool ledger — not every table; the full
table graph is the catalogue's `relationships` field. It is rendered to light and dark
SVGs by `docs/design/scripts/build-architecture-diagrams.sh` and shown on the architecture page.

### 4.4 Ownership: the bounded contexts

Each table belongs to exactly one bounded context; the catalogue is grouped by it.

| Context | Owns |
|---|---|
| `spine` | Tenancy, identity, the control plane, messaging and the approval ladder |
| `architecture` | ADM artefacts, models, governance, requirements and their revisions |
| `delivery` | Programme, tranche, project and unit delivery records |
| `organisation` | Jobs, departments, positions, authority and decision forums |
| `work` | Boards, cards, runs, processes and conversations |
| `knowledge` | Documents, authoring, procedures (SOPs) and knowledge retrieval |
| `inference` | Model providers, prompts, tools, runners and agent capabilities |
| `benefits` | Benefit profiles, links, measurements and transitions |
| `kata` | Continuous-improvement cycles and their measurements |
| `operations` | Andon, coaching, feedback and operational metrics |
| `benchmark` | Benchmark suites, cases and runs |
| `eval` | Evaluation cases, runs, grades and traces |
| `licensing` | App licences and commercial pricing |

## 5. Tenancy and the RLS boundary

Every tenant-scoped table in the record runs `ALTER TABLE … ENABLE ROW LEVEL SECURITY` and
`ALTER TABLE … FORCE ROW LEVEL SECURITY` with one `tenant_isolation` policy; `FORCE` matters because
the table owner is then subject to the policy too. A migration that backfills across tenants
temporarily uses `NO FORCE` and restores `FORCE`, the pattern the Phase C artefact seed follows.

13 tables are deliberately global, and the catalogue's `tenancy_allowlist` names them with
the reason: `tenant` (the root itself — its id is the scoping key), `app_user` (a global identity;
the tenant scope is carried by `membership`), `platform_admin` (a platform operator grant),
`host_registry` (the estate host registry), `commercial_price` (a global price list),
`dependency_registry` (the estate dependency registry), `gate_kind` (the global gate vocabulary),
`worker_heartbeat` (global worker liveness), `data_classification_class` (the global closed
classification vocabulary), `data_retention_class` (the global closed retention-class vocabulary),
`master_entity` (the global master entity register), `signup_approvals` (the platform-scoped
signup intake/approval queue) and `source_of_truth_matrix` (the global source-of-truth matrix).
The gate refuses a table with no RLS statement and no reason, and refuses an allowlisted table
that does carry RLS — so the boundary cannot drift in either direction.

## 6. Lifecycle, retention and deletion

Every table carries a declared `lifecycle_class` with a closed vocabulary; `--check` refuses a
declaration that contradicts its columns:

| Lifecycle class | Column rule the check verifies | Consequence |
|---|---|---|
| `soft-delete` | must carry `deleted_at` | The row remains; readers filter it out |
| `mutable` | must not carry `deleted_at` | In-place update with `version` and `If-Match` |
| `append-only` | must not carry `updated_at` or `deleted_at` unless a column has an authored exception with a reason and evidence | Never updated in place; history is the rows |
| `configuration` | must not carry `deleted_at` | Reference or vocabulary data |

The grant-enforced append-only ledgers (`event`, `audit_event`, `action_invocation`) carry an
authored exception for their envelope `updated_at`, because `scripts/grants-runtime.sql` revokes
UPDATE on them (only `event`'s relay cursor columns are granted column-level UPDATE). Retention is
recorded per table and column as a `retention_class` (`permanent`, `tenant-lifetime`, `operational`,
`snapshot-window`, `external-policy`); `revision` is the single history table for governed assets
and a job prunes model revisions to the last 50; `card_ledger`, `tool_call`, `audit_event` and
`message` are retained as the evidence trail. A table that needs a different lifecycle or retention
is a catalogue change and a migration, not a query-time convention.

## 7. Invariants the schema holds

- A state transition passes through a gate: `decision` and `approval` are the only route, and the
  dual-control rule refuses the same person satisfying both sides of a governed asset's approval.
- An approved `architecture_artifact` that is a diagram carries a document and a viewpoint; a
  catalogue carries entries (the Phase C completeness gate added with the artefact standard).
- The outbox `event` is the only fan-out; a consumer that queries another domain's tables is a
  defect, not an optimisation.
- Migrations are forward-only: a schema change is a new numbered file, and the migration ledger is
  checked before every push.

## 8. Lineage and provenance

The record carries its own evidence chain: `card_ledger` (card transitions), `decision` and
`approval` (the ladder), `run`/`run_step` and `tool_call` (execution and broker calls), `revision`
(governed-asset history), `audit_event` (control-plane actions), `eval_trace` (evaluation) and
`event` (the outbox). `trace_link` is the one many-to-many across governed assets, cards and model
elements. A provenance question is answered by joining those ledgers, never by a second shadow
history.

**Full-scope lineage review.** The end-to-end chain, the bounded `trace_links.view` (rooted at a
requirement or run and excluding most ledgers) and the recorded lineage gaps (record page →
document, output page → source rows, loose ledger references, fetched leaf ids) are measured in
[`../../plans/architecture/data-architecture-review.md`](../../plans/architecture/data-architecture-review.md)
(`DA-R02`, `DA-R09`). All four gaps are closed in `docs/design/architecture/data-lineage-gaps.json`:
migration `0251_lineage_gap_closure.sql` adds the tenant-composite FKs and the
`knowledge_retrieval_leaf` table, and the lineage read model is served as `data.lineage_query`; the
roadmap is [`../../plans/architecture/data-maturity-roadmap.md`](../../plans/architecture/data-maturity-roadmap.md).

## 9. The canonical ERD

The ERD below is generated from the catalogue's core entities and foreign keys. The source is
`diagrams/er-canonical.mmd`; the light and dark SVGs are rendered by
`docs/design/scripts/build-architecture-diagrams.sh` and the architecture page displays them. The
diagram changes only when the catalogue's core set or the migrations' foreign keys change.

## 10. Physical catalogue (generated)

<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->

370 tables in 13 bounded contexts; 4611 columns; 28 core entities.

| Table | Context | Tenancy | Lifecycle class | Columns | Created in |
|---|---|---|---|---|---|
| `adm_profile` | architecture | force | mutable | 13 | `0054_architecture.sql` |
| `architecture_artifact` | architecture | force | mutable | 26 | `0054_architecture.sql` |
| `architecture_artifact_entry` | architecture | force | mutable | 10 | `0054_architecture.sql` |
| `architecture_artifact_link` | architecture | force | mutable | 8 | `0054_architecture.sql` |
| `architecture_compliance_review` | architecture | force | mutable | 13 | `0054_architecture.sql` |
| `architecture_contract` | architecture | force | mutable | 22 | `0054_architecture.sql` |
| `architecture_iteration` | architecture | force | mutable | 9 | `0141_project_stage_iterations.sql` |
| `architecture_iteration_focus` | architecture | force | mutable | 8 | `0141_project_stage_iterations.sql` |
| `architecture_maturity` | architecture | force | mutable | 12 | `0054_architecture.sql` |
| `architecture_review_calendar` | architecture | force | mutable | 12 | `0270_waiver_review_calendar.sql` |
| `architecture_skill_assessment` | architecture | force | mutable | 13 | `0054_architecture.sql` |
| `architecture_waiver` | architecture | force | mutable | 15 | `0054_architecture.sql` |
| `artifact_type` | architecture | force | configuration | 13 | `0054_architecture.sql` |
| `compliance_assessment` | architecture | force | mutable | 14 | `0215_governance_compliance.sql` |
| `compliance_capa_action` | architecture | force | mutable | 15 | `0215_governance_compliance.sql` |
| `compliance_control` | architecture | force | mutable | 12 | `0215_governance_compliance.sql` |
| `compliance_control_obligation` | architecture | force | mutable | 7 | `0215_governance_compliance.sql` |
| `compliance_control_test` | architecture | force | mutable | 12 | `0215_governance_compliance.sql` |
| `compliance_exception` | architecture | force | mutable | 19 | `0215_governance_compliance.sql` |
| `compliance_finding` | architecture | force | mutable | 17 | `0215_governance_compliance.sql` |
| `compliance_obligation` | architecture | force | mutable | 15 | `0215_governance_compliance.sql` |
| `data_asset_ownership` | architecture | force | mutable | 11 | `0210_data_governance.sql` |
| `data_classification` | architecture | force | mutable | 11 | `0210_data_governance.sql` |
| `data_classification_class` | architecture | none | append-only | 6 | `0210_data_governance.sql` |
| `data_retention_class` | architecture | none | append-only | 4 | `0210_data_governance.sql` |
| `data_retention_policy` | architecture | force | mutable | 13 | `0210_data_governance.sql` |
| `governance_body` | architecture | force | mutable | 14 | `0054_architecture.sql` |
| `governed_asset` | architecture | force | mutable | 24 | `0002_domain.sql` |
| `model` | architecture | force | mutable | 15 | `0009_s08_models.sql` |
| `model_element` | architecture | force | mutable | 11 | `0009_s08_models.sql` |
| `model_relationship` | architecture | force | mutable | 10 | `0009_s08_models.sql` |
| `model_validation_run` | architecture | force | append-only | 10 | `0009_s08_models.sql` |
| `model_view` | architecture | force | mutable | 9 | `0009_s08_models.sql` |
| `principle_conflict` | architecture | force | mutable | 9 | `0007_requirements.sql` |
| `quality_evaluation` | architecture | force | append-only | 8 | `0007_requirements.sql` |
| `revision` | architecture | force | append-only | 11 | `0002_domain.sql` |
| `trace_link` | architecture | force | append-only | 9 | `0002_domain.sql` |
| `view_connection` | architecture | force | mutable | 11 | `0009_s08_models.sql` |
| `view_object` | architecture | force | mutable | 13 | `0009_s08_models.sql` |
| `benchmark_case` | benchmark | force | mutable | 18 | `0025_s17_benchmark.sql` |
| `benchmark_instance` | benchmark | force | append-only | 16 | `0025_s17_benchmark.sql` |
| `benchmark_run` | benchmark | force | mutable | 29 | `0025_s17_benchmark.sql` |
| `benchmark_suite` | benchmark | force | mutable | 12 | `0025_s17_benchmark.sql` |
| `benefit_dependency` | benefits | force | append-only | 6 | `0136_benefit_plan_structures.sql` |
| `benefit_link` | benefits | force | mutable | 13 | `0044_plan_spine.sql` |
| `benefit_measurement` | benefits | force | append-only | 12 | `0089_benefit_measurement.sql` |
| `benefit_profile` | benefits | force | mutable | 28 | `0044_plan_spine.sql` |
| `benefit_transition` | benefits | force | mutable | 14 | `0044_plan_spine.sql` |
| `governed_asset_benefit_binding` | benefits | force | append-only | 5 | `0136_benefit_plan_structures.sql` |
| `dev_gate_set` | delivery | force | mutable | 10 | `0268_dev_gate_set.sql` |
| `development_closure` | delivery | force | append-only | 17 | `0068_development_project.sql` |
| `development_project` | delivery | force | mutable | 15 | `0068_development_project.sql` |
| `development_step` | delivery | force | append-only | 7 | `0068_development_project.sql` |
| `epic` | delivery | force | mutable | 16 | `0145_safe_work_items.sql` |
| `erp_commitment` | delivery | force | mutable | 15 | `0243_erp_register.sql` |
| `erp_contract` | delivery | force | mutable | 13 | `0243_erp_register.sql` |
| `erp_delivery` | delivery | force | mutable | 13 | `0243_erp_register.sql` |
| `erp_invoice` | delivery | force | mutable | 15 | `0243_erp_register.sql` |
| `erp_party` | delivery | force | mutable | 11 | `0243_erp_register.sql` |
| `erp_payment` | delivery | force | mutable | 17 | `0243_erp_register.sql` |
| `feature` | delivery | force | mutable | 14 | `0145_safe_work_items.sql` |
| `github_branch_fact` | delivery | force | mutable | 6 | `0236_github_channel.sql` |
| `github_check_run_fact` | delivery | force | mutable | 10 | `0236_github_channel.sql` |
| `github_fact_history` | delivery | force | append-only | 8 | `0236_github_channel.sql` |
| `github_issue_fact` | delivery | force | mutable | 9 | `0236_github_channel.sql` |
| `github_merge_fact` | delivery | force | mutable | 9 | `0236_github_channel.sql` |
| `github_pull_request_fact` | delivery | force | mutable | 16 | `0236_github_channel.sql` |
| `lesson` | delivery | force | mutable | 22 | `0056_cadence_tranche.sql` |
| `nonfunctional_requirement` | delivery | force | mutable | 16 | `0148_safe_runway.sql` |
| `pi_confidence_vote` | delivery | force | mutable | 9 | `0146_safe_cadence.sql` |
| `pi_objective` | delivery | force | mutable | 13 | `0146_safe_cadence.sql` |
| `pi_risk` | delivery | force | mutable | 13 | `0146_safe_cadence.sql` |
| `portfolio` | delivery | force | mutable | 10 | `0123_portfolio_hierarchy.sql` |
| `portfolio_recommendation` | delivery | force | mutable | 13 | `0242_portfolio_recommendations.sql` |
| `programme` | delivery | force | mutable | 12 | `0002_domain.sql` |
| `programme_baseline` | delivery | force | mutable | 11 | `0044_plan_spine.sql` |
| `programme_cadence` | delivery | force | mutable | 14 | `0044_plan_spine.sql` |
| `programme_demo_credit` | delivery | force | append-only | 7 | `0056_cadence_tranche.sql` |
| `programme_stream` | delivery | force | mutable | 10 | `0140_programme_streams.sql` |
| `programme_tranche` | delivery | force | mutable | 16 | `0044_plan_spine.sql` |
| `programme_tranche_review` | delivery | force | append-only | 9 | `0051_tranche_review.sql` |
| `project` | delivery | force | mutable | 22 | `0002_domain.sql` |
| `project_baseline` | delivery | force | mutable | 12 | `0044_plan_spine.sql` |
| `project_deliverable` | delivery | force | mutable | 11 | `0203_project_lifecycle.sql` |
| `project_dependency` | delivery | force | mutable | 11 | `0044_plan_spine.sql` |
| `project_register_item` | delivery | force | mutable | 35 | `0044_plan_spine.sql` |
| `project_repository` | delivery | force | append-only | 5 | `0013_documents.sql` |
| `project_request` | delivery | force | mutable | 21 | `0007_requirements.sql` |
| `project_stakeholder` | delivery | force | mutable | 10 | `0008_s08_portfolio.sql` |
| `project_stream_membership` | delivery | force | mutable | 10 | `0140_programme_streams.sql` |
| `project_tranche_membership` | delivery | force | mutable | 10 | `0140_programme_streams.sql` |
| `proof` | delivery | force | append-only | 20 | `0076_lean_proof.sql` |
| `proof_policy` | delivery | force | mutable | 10 | `0081_unit_proof_policy.sql` |
| `record_page` | delivery | force | append-only | 7 | `0133_record_page.sql` |
| `record_refresh` | delivery | force | mutable | 7 | `0126_record_snapshot.sql` |
| `record_snapshot` | delivery | force | append-only | 7 | `0126_record_snapshot.sql` |
| `record_state` | delivery | force | mutable | 4 | `0126_record_snapshot.sql` |
| `repository` | delivery | force | mutable | 10 | `0013_documents.sql` |
| `stakeholder_profile` | delivery | force | mutable | 19 | `0044_plan_spine.sql` |
| `strategic_theme` | delivery | force | mutable | 11 | `0147_safe_portfolio_governance.sql` |
| `team` | delivery | force | mutable | 9 | `0144_safe_levels.sql` |
| `tranche_team` | delivery | force | append-only | 5 | `0144_safe_levels.sql` |
| `value_stream` | delivery | force | mutable | 11 | `0144_safe_levels.sql` |
| `value_stream_budget` | delivery | force | mutable | 9 | `0147_safe_portfolio_governance.sql` |
| `wbs_node` | delivery | force | mutable | 21 | `0044_plan_spine.sql` |
| `work_package_spec` | delivery | force | mutable | 11 | `0112_work_package_spec.sql` |
| `eval` | eval | force | mutable | 15 | `0026_s19_eval.sql` |
| `eval_attempt_error` | eval | force | append-only | 13 | `0026_s19_eval.sql` |
| `eval_audit` | eval | force | mutable | 15 | `0026_s19_eval.sql` |
| `eval_audit_finding` | eval | force | append-only | 12 | `0026_s19_eval.sql` |
| `eval_case` | eval | force | mutable | 15 | `0026_s19_eval.sql` |
| `eval_case_result` | eval | force | append-only | 19 | `0026_s19_eval.sql` |
| `eval_climb` | eval | force | mutable | 22 | `0026_s19_eval.sql` |
| `eval_grade` | eval | force | mutable | 14 | `0036_s19_output_grade.sql` |
| `eval_metric` | eval | force | append-only | 14 | `0026_s19_eval.sql` |
| `eval_run` | eval | force | append-only | 22 | `0026_s19_eval.sql` |
| `eval_trace` | eval | force | append-only | 9 | `0026_s19_eval.sql` |
| `eval_version` | eval | force | append-only | 11 | `0026_s19_eval.sql` |
| `capability` | inference | force | mutable | 15 | `0020_capability.sql` |
| `capability_agent` | inference | force | mutable | 16 | `0020_capability.sql` |
| `capability_autonomy` | inference | force | mutable | 8 | `0189_capability_autonomy.sql` |
| `capability_domain` | inference | force | mutable | 7 | `0188_capability_domain_patterns.sql` |
| `capability_knowledge` | inference | force | mutable | 9 | `0020_capability.sql` |
| `capability_relation` | inference | force | append-only | 5 | `0020_capability.sql` |
| `inference_call` | inference | force | append-only | 29 | `0024_s16_inference_audit.sql` |
| `laya_inference_config` | inference | force | mutable | 8 | `0040_organisation.sql` |
| `memory_record_exclusion` | inference | force | append-only | 7 | `0205_knowledge_read_models.sql` |
| `prompt` | inference | force | mutable | 11 | `0030_prompt_catalogue.sql` |
| `prompt_audit` | inference | force | mutable | 11 | `0024_s16_inference_audit.sql` |
| `prompt_audit_finding` | inference | force | mutable | 22 | `0024_s16_inference_audit.sql` |
| `prompt_section` | inference | force | append-only | 10 | `0030_prompt_catalogue.sql` |
| `runner_artefact` | inference | force | append-only | 9 | `0041_runner.sql` |
| `runner_run` | inference | force | append-only | 14 | `0041_runner.sql` |
| `slot_sync_outbox` | inference | force | mutable | 8 | `0235_slot_sync_outbox.sql` |
| `slot_sync_state` | inference | force | mutable | 7 | `0235_slot_sync_outbox.sql` |
| `tenant_service_endpoint` | inference | force | mutable | 10 | `0157_tenant_service_endpoint.sql` |
| `tool` | inference | force | mutable | 22 | `0055_tool_platform.sql` |
| `tool_binding` | inference | force | mutable | 15 | `0055_tool_platform.sql` |
| `tool_call` | inference | force | append-only | 22 | `0055_tool_platform.sql` |
| `tool_credential_health` | inference | force | mutable | 11 | `0177_tool_credential_health.sql` |
| `tool_drop_entry` | inference | force | mutable | 16 | `0185_tool_retirement.sql` |
| `tool_promotion` | inference | force | mutable | 11 | `0070_tool_authoring.sql` |
| `tool_source` | inference | force | mutable | 14 | `0070_tool_authoring.sql` |
| `toolkit` | inference | force | mutable | 14 | `0055_tool_platform.sql` |
| `toolkit_probe` | inference | force | mutable | 10 | `0185_tool_retirement.sql` |
| `work_package_memory` | inference | force | mutable | 17 | `0020_capability.sql` |
| `kata` | kata | force | mutable | 32 | `0066_kata.sql` |
| `kata_adoption` | kata | force | append-only | 6 | `0067_kata_gate.sql` |
| `kata_candidate` | kata | force | mutable | 12 | `0094_kata_union.sql` |
| `kata_get` | kata | force | append-only | 7 | `0066_kata.sql` |
| `kata_measurement` | kata | force | append-only | 24 | `0066_kata.sql` |
| `kata_propagation` | kata | force | mutable | 9 | `0094_kata_union.sql` |
| `kata_revert` | kata | force | append-only | 10 | `0067_kata_gate.sql` |
| `app_capture` | knowledge | force | mutable | 9 | `0165_app_review.sql` |
| `asset_template` | knowledge | force | mutable | 11 | `0234_authoring_materialisation.sql` |
| `authoring_artifact` | knowledge | force | mutable | 16 | `0239_authoring_sources.sql` |
| `authoring_asset` | knowledge | force | mutable | 19 | `0064_authoring.sql` |
| `authoring_asset_secret` | knowledge | force | append-only | 4 | `0244_retire_in_use.sql` |
| `authoring_intake` | knowledge | force | mutable | 10 | `0064_authoring.sql` |
| `authoring_question` | knowledge | force | mutable | 16 | `0240_authoring_questions.sql` |
| `authoring_suggestion` | knowledge | force | mutable | 13 | `0241_authoring_classify.sql` |
| `blog_artefact` | knowledge | force | append-only | 8 | `0167_blog_evidence.sql` |
| `blog_article_evidence` | knowledge | force | append-only | 6 | `0167_blog_evidence.sql` |
| `blog_claim` | knowledge | force | append-only | 15 | `0167_blog_evidence.sql` |
| `blog_open_question` | knowledge | force | append-only | 10 | `0167_blog_evidence.sql` |
| `blog_review` | knowledge | force | append-only | 12 | `0167_blog_evidence.sql` |
| `document` | knowledge | force | mutable | 24 | `0013_documents.sql` |
| `i18n_catalogue` | knowledge | force | mutable | 15 | `0257_locale_catalog.sql` |
| `i18n_catalogue_entry` | knowledge | force | mutable | 7 | `0257_locale_catalog.sql` |
| `i18n_locale` | knowledge | force | mutable | 12 | `0257_locale_catalog.sql` |
| `knowledge_retrieval` | knowledge | force | append-only | 8 | `0104_knowledge_retrieval_ledger.sql` |
| `knowledge_retrieval_leaf` | knowledge | force | append-only | 7 | `0251_lineage_gap_closure.sql` |
| `music_attachment` | knowledge | force | mutable | 8 | `0155_music_track.sql` |
| `music_track` | knowledge | force | mutable | 17 | `0155_music_track.sql` |
| `narration_cast_pin` | knowledge | force | mutable | 6 | `0181_narration.sql` |
| `narration_direction` | knowledge | force | mutable | 7 | `0181_narration.sql` |
| `narration_lexicon` | knowledge | force | append-only | 6 | `0181_narration.sql` |
| `narration_phrase` | knowledge | force | mutable | 9 | `0181_narration.sql` |
| `narration_phrase_event` | knowledge | force | append-only | 8 | `0181_narration.sql` |
| `narration_pronunciation_proposal` | knowledge | force | append-only | 9 | `0181_narration.sql` |
| `procedure` | knowledge | force | mutable | 20 | `0035_process_tree.sql` |
| `site_publish` | knowledge | force | mutable | 14 | `0191_site_publish.sql` |
| `source` | knowledge | force | mutable | 21 | `0205_knowledge_read_models.sql` |
| `source_pack` | knowledge | force | mutable | 9 | `0205_knowledge_read_models.sql` |
| `source_pack_member` | knowledge | force | append-only | 6 | `0205_knowledge_read_models.sql` |
| `source_passage` | knowledge | force | mutable | 14 | `0205_knowledge_read_models.sql` |
| `storyboard` | knowledge | force | mutable | 14 | `0154_storyboard.sql` |
| `storyboard_asset` | knowledge | force | mutable | 9 | `0154_storyboard.sql` |
| `storyboard_branch` | knowledge | force | mutable | 13 | `0161_storyboard_branch.sql` |
| `storyboard_event` | knowledge | force | append-only | 12 | `0202_storyboard_authoring.sql` |
| `storyboard_merge` | knowledge | force | append-only | 11 | `0161_storyboard_branch.sql` |
| `storyboard_panel` | knowledge | force | mutable | 22 | `0154_storyboard.sql` |
| `storyboard_panel_image` | knowledge | force | append-only | 10 | `0202_storyboard_authoring.sql` |
| `storyboard_scene` | knowledge | force | mutable | 8 | `0154_storyboard.sql` |
| `storyboard_snapshot` | knowledge | force | append-only | 8 | `0202_storyboard_authoring.sql` |
| `storyboard_vo_line` | knowledge | force | mutable | 10 | `0154_storyboard.sql` |
| `strategy_artefact` | knowledge | force | mutable | 12 | `0259_icp_gtm_campaign_management.sql` |
| `strategy_artefact_claim` | knowledge | force | mutable | 6 | `0259_icp_gtm_campaign_management.sql` |
| `strategy_brand_fact` | knowledge | force | append-only | 7 | `0200_strategy_capability.sql` |
| `strategy_brand_identity` | knowledge | force | mutable | 20 | `0200_strategy_capability.sql` |
| `strategy_claim` | knowledge | force | mutable | 15 | `0200_strategy_capability.sql` |
| `strategy_set` | knowledge | force | mutable | 16 | `0200_strategy_capability.sql` |
| `tool_request` | knowledge | force | mutable | 13 | `0234_authoring_materialisation.sql` |
| `app_licence` | licensing | force | mutable | 9 | `0001_platform.sql` |
| `commercial_price` | licensing | none | configuration | 8 | `0045_commercial_price.sql` |
| `usage_event` | licensing | force | mutable | 7 | `0179_usage_event.sql` |
| `andon_state` | operations | force | mutable | 11 | `0002_domain.sql` |
| `coach_interruption` | operations | force | mutable | 19 | `0057_coach.sql` |
| `coach_remedy` | operations | force | append-only | 6 | `0057_coach.sql` |
| `data_incident` | operations | force | mutable | 19 | `0211_data_quality.sql` |
| `data_quality_rule` | operations | force | mutable | 13 | `0211_data_quality.sql` |
| `data_quality_threshold` | operations | force | append-only | 9 | `0211_data_quality.sql` |
| `feedback` | operations | force | mutable | 14 | `0080_feedback.sql` |
| `improvement_baseline` | operations | force | append-only | 19 | `0250_improvement_baseline.sql` |
| `metric_reconciliation` | operations | force | append-only | 12 | `0059_metrics.sql` |
| `metric_threshold` | operations | force | append-only | 8 | `0059_metrics.sql` |
| `collaboration_request` | organisation | force | mutable | 13 | `0122_collaboration.sql` |
| `department` | organisation | force | mutable | 11 | `0001_platform.sql` |
| `industry` | organisation | force | mutable | 9 | `0040_organisation.sql` |
| `job` | organisation | force | mutable | 15 | `0001_platform.sql` |
| `job_authority` | organisation | force | mutable | 6 | `0095_job_authority.sql` |
| `job_binding` | organisation | force | mutable | 15 | `0040_organisation.sql` |
| `job_catalogue` | organisation | force | mutable | 12 | `0040_organisation.sql` |
| `job_department` | organisation | force | append-only | 6 | `0040_organisation.sql` |
| `job_release` | organisation | force | mutable | 11 | `0040_organisation.sql` |
| `meeting` | organisation | force | mutable | 16 | `0065_meetings.sql` |
| `meeting_agenda_item` | organisation | force | mutable | 15 | `0065_meetings.sql` |
| `meeting_attendance` | organisation | force | mutable | 13 | `0065_meetings.sql` |
| `meeting_position` | organisation | force | mutable | 16 | `0065_meetings.sql` |
| `meeting_type` | organisation | force | mutable | 19 | `0065_meetings.sql` |
| `message_thread` | organisation | force | mutable | 14 | `0122_collaboration.sql` |
| `organisation_layer` | organisation | force | mutable | 12 | `0074_organisation_layers.sql` |
| `organisation_layer_setting` | organisation | force | mutable | 14 | `0109_release_layers.sql` |
| `position` | organisation | force | mutable | 23 | `0119_organisation_position.sql` |
| `position_authority` | organisation | force | mutable | 8 | `0119_organisation_position.sql` |
| `position_delegation` | organisation | force | append-only | 10 | `0119_organisation_position.sql` |
| `raci_assignment` | organisation | force | mutable | 10 | `0121_organisation_raci.sql` |
| `action_invocation` | spine | force | append-only | 12 | `0001_platform.sql` |
| `action_registry` | spine | force | mutable | 14 | `0003_action_registry.sql` |
| `app_user` | spine | none | mutable | 9 | `0001_platform.sql` |
| `approval` | spine | force | mutable | 18 | `0002_domain.sql` |
| `approval_decision` | spine | force | append-only | 12 | `0002_domain.sql` |
| `approval_policy` | spine | force | mutable | 12 | `0050_approval_policies.sql` |
| `async_invocation` | spine | force | mutable | 13 | `0063_async_invocation.sql` |
| `audit_event` | spine | force | append-only | 12 | `0001_platform.sql` |
| `catalogue_entry` | spine | force | configuration | 11 | `0002_domain.sql` |
| `channel_action_grant` | spine | force | mutable | 6 | `0038_s06d_connector_standard.sql` |
| `channel_binding` | spine | force | mutable | 9 | `0005_control_plane.sql` |
| `channel_preference` | spine | force | mutable | 9 | `0005_control_plane.sql` |
| `decision` | spine | force | mutable | 36 | `0040_organisation.sql` |
| `decision_option` | spine | force | append-only | 10 | `0040_organisation.sql` |
| `decision_option_entry` | spine | force | mutable | 10 | `0071_ladder_option_sets.sql` |
| `decision_option_refinement` | spine | force | mutable | 11 | `0103_ladder_option_set_union.sql` |
| `decision_option_set` | spine | force | mutable | 9 | `0071_ladder_option_sets.sql` |
| `decision_policy` | spine | force | mutable | 12 | `0040_organisation.sql` |
| `decision_policy_refinement` | spine | force | mutable | 11 | `0040_organisation.sql` |
| `delivery` | spine | force | mutable | 14 | `0005_control_plane.sql` |
| `dependency_registry` | spine | none | configuration | 8 | `0152_dependency_registry.sql` |
| `email_send` | spine | force | append-only | 11 | `0195_email_send.sql` |
| `email_sender` | spine | force | mutable | 13 | `0193_email_sender.sql` |
| `email_suppression` | spine | force | append-only | 5 | `0194_email_suppression.sql` |
| `event` | spine | force | append-only | 15 | `0001_platform.sql` |
| `gate_kind` | spine | none | configuration | 5 | `0149_gate_kind.sql` |
| `gate_refusal` | spine | force | append-only | 6 | `0105_gate_refusal_ledger.sql` |
| `host_registry` | spine | none | configuration | 10 | `0048_host_registry.sql` |
| `idempotency_key` | spine | force | mutable | 9 | `0001_platform.sql` |
| `identity_crosswalk` | spine | force | mutable | 14 | `0206_master_data.sql` |
| `interaction_dispatch` | spine | force | append-only | 8 | `0038_s06d_connector_standard.sql` |
| `invite` | spine | force | append-only | 10 | `0028_rbac_provisioning.sql` |
| `master_entity` | spine | none | mutable | 10 | `0206_master_data.sql` |
| `membership` | spine | force | mutable | 10 | `0001_platform.sql` |
| `message` | spine | force | append-only | 13 | `0005_control_plane.sql` |
| `platform_admin` | spine | none | append-only | 3 | `0028_rbac_provisioning.sql` |
| `schedule` | spine | force | mutable | 14 | `0001_platform.sql` |
| `secret` | spine | force | mutable | 9 | `0013_documents.sql` |
| `signup_approvals` | spine | none | append-only | 29 | `0214_signup_approvals.sql` |
| `source_of_truth_matrix` | spine | none | mutable | 7 | `0206_master_data.sql` |
| `tenant` | spine | none | mutable | 8 | `0001_platform.sql` |
| `tenant_halt` | spine | force | mutable | 6 | `0190_tenant_halt.sql` |
| `tenant_memory_store` | spine | force | mutable | 3 | `0228_tenant_memory_store.sql` |
| `tenant_role_scope` | spine | force | mutable | 6 | `0028_rbac_provisioning.sql` |
| `webhook_subscription` | spine | force | mutable | 12 | `0004_board.sql` |
| `worker_heartbeat` | spine | none | mutable | 2 | `0184_worker_heartbeat.sql` |
| `app_review` | work | force | mutable | 10 | `0165_app_review.sql` |
| `board` | work | force | mutable | 9 | `0002_domain.sql` |
| `board_membership` | work | force | mutable | 10 | `0004_board.sql` |
| `book_asset_import` | work | force | configuration | 11 | `0196_book_catalog.sql` |
| `book_audio_download` | work | force | configuration | 7 | `0197_book_requests_downloads.sql` |
| `book_coaching_conversation` | work | force | append-only | 5 | `0199_book_coaching.sql` |
| `book_coaching_session` | work | force | mutable | 25 | `0199_book_coaching.sql` |
| `book_download_token` | work | force | mutable | 13 | `0197_book_requests_downloads.sql` |
| `book_edition` | work | force | mutable | 17 | `0196_book_catalog.sql` |
| `book_email_log` | work | force | append-only | 8 | `0197_book_requests_downloads.sql` |
| `book_interview_token` | work | force | configuration | 7 | `0197_book_requests_downloads.sql` |
| `book_request` | work | force | mutable | 12 | `0197_book_requests_downloads.sql` |
| `campaign` | work | force | mutable | 19 | `0208_campaign_lead_sales.sql` |
| `campaign_budget` | work | force | mutable | 9 | `0258_campaign_budget.sql` |
| `campaign_budget_approval` | work | force | append-only | 11 | `0258_campaign_budget.sql` |
| `campaign_diagnostic` | work | force | append-only | 20 | `0255_campaign_diagnostics.sql` |
| `campaign_member` | work | force | append-only | 7 | `0259_icp_gtm_campaign_management.sql` |
| `campaign_performance_report` | work | force | append-only | 12 | `0261_campaign_performance_discovery.sql` |
| `campaign_target` | work | force | append-only | 10 | `0259_icp_gtm_campaign_management.sql` |
| `campaign_transition` | work | force | append-only | 10 | `0259_icp_gtm_campaign_management.sql` |
| `card` | work | force | mutable | 30 | `0002_domain.sql` |
| `card_label` | work | force | append-only | 4 | `0004_board.sql` |
| `card_ledger` | work | force | append-only | 9 | `0053_card_ledger.sql` |
| `card_type` | work | force | mutable | 10 | `0002_domain.sql` |
| `comment` | work | force | mutable | 9 | `0004_board.sql` |
| `company` | work | force | mutable | 11 | `0247_sales_pipeline.sql` |
| `contact` | work | force | mutable | 11 | `0247_sales_pipeline.sql` |
| `contact_company_link` | work | force | append-only | 9 | `0247_sales_pipeline.sql` |
| `conversation` | work | force | mutable | 15 | `0018_copilot.sql` |
| `conversation_turn` | work | force | mutable | 13 | `0018_copilot.sql` |
| `custom_field` | work | force | mutable | 12 | `0004_board.sql` |
| `custom_field_value` | work | force | mutable | 7 | `0004_board.sql` |
| `deal` | work | force | mutable | 14 | `0247_sales_pipeline.sql` |
| `demand_sequence` | work | force | mutable | 12 | `0254_demand_sequences.sql` |
| `demand_sequence_enrollment` | work | force | mutable | 14 | `0254_demand_sequences.sql` |
| `demand_sequence_step` | work | force | append-only | 11 | `0254_demand_sequences.sql` |
| `demand_sequence_step_execution` | work | force | append-only | 14 | `0254_demand_sequences.sql` |
| `discovery_record` | work | force | append-only | 12 | `0261_campaign_performance_discovery.sql` |
| `gtm_cadence` | work | force | mutable | 13 | `0249_gtm_engine.sql` |
| `gtm_measurement` | work | force | append-only | 13 | `0249_gtm_engine.sql` |
| `gtm_plan` | work | force | mutable | 14 | `0249_gtm_engine.sql` |
| `gtm_run` | work | force | mutable | 21 | `0249_gtm_engine.sql` |
| `gtm_run_step` | work | force | append-only | 12 | `0249_gtm_engine.sql` |
| `icp_claim_link` | work | force | mutable | 6 | `0259_icp_gtm_campaign_management.sql` |
| `icp_persona` | work | force | mutable | 15 | `0259_icp_gtm_campaign_management.sql` |
| `icp_profile` | work | force | mutable | 14 | `0259_icp_gtm_campaign_management.sql` |
| `icp_segment` | work | force | mutable | 13 | `0259_icp_gtm_campaign_management.sql` |
| `label` | work | force | mutable | 9 | `0004_board.sql` |
| `lead` | work | force | mutable | 14 | `0208_campaign_lead_sales.sql` |
| `lead_capture` | work | force | append-only | 6 | `0192_lead_capture.sql` |
| `lead_handover` | work | force | append-only | 15 | `0212_lead_qualification_handover.sql` |
| `lead_link` | work | force | append-only | 9 | `0256_crm_typed_links.sql` |
| `lead_qualification` | work | force | append-only | 13 | `0212_lead_qualification_handover.sql` |
| `list` | work | force | mutable | 11 | `0002_domain.sql` |
| `opportunity` | work | force | mutable | 20 | `0247_sales_pipeline.sql` |
| `pricing_basis` | work | force | mutable | 15 | `0253_proposals_pricing_contracts.sql` |
| `process` | work | force | mutable | 22 | `0015_s11_procedure.sql` |
| `process_map` | work | force | mutable | 11 | `0035_process_tree.sql` |
| `process_step` | work | force | mutable | 24 | `0015_s11_procedure.sql` |
| `produce_qc_result` | work | force | append-only | 11 | `0279_produce_qc_result.sql` |
| `review_item` | work | force | mutable | 11 | `0156_review_item.sql` |
| `run` | work | force | mutable | 32 | `0002_domain.sql` |
| `run_annotation` | work | force | mutable | 13 | `0159_run_annotation.sql` |
| `run_context_call` | work | force | append-only | 21 | `0205_knowledge_read_models.sql` |
| `run_context_manifest` | work | force | mutable | 8 | `0205_knowledge_read_models.sql` |
| `run_nudge` | work | force | append-only | 8 | `0128_run_nudge.sql` |
| `run_step` | work | force | mutable | 27 | `0015_s11_procedure.sql` |
| `run_step_gate` | work | force | append-only | 10 | `0174_run_step_gate.sql` |
| `sales_contract` | work | force | mutable | 19 | `0253_proposals_pricing_contracts.sql` |
| `sales_contract_acceptance` | work | force | append-only | 16 | `0260_pricing_acceptance.sql` |
| `sales_document_template` | work | force | append-only | 12 | `0260_pricing_acceptance.sql` |
| `sales_pipeline` | work | force | mutable | 12 | `0247_sales_pipeline.sql` |
| `sales_proposal` | work | force | mutable | 17 | `0253_proposals_pricing_contracts.sql` |
| `sales_proposal_acceptance` | work | force | append-only | 16 | `0260_pricing_acceptance.sql` |
| `sales_proposal_claim` | work | force | append-only | 6 | `0253_proposals_pricing_contracts.sql` |
| `sales_proposal_line` | work | force | append-only | 12 | `0253_proposals_pricing_contracts.sql` |
| `sales_quote` | work | force | append-only | 20 | `0260_pricing_acceptance.sql` |
| `sales_quote_line` | work | force | append-only | 9 | `0260_pricing_acceptance.sql` |
| `sales_step` | work | force | mutable | 15 | `0247_sales_pipeline.sql` |
| `sales_transition` | work | force | append-only | 17 | `0208_campaign_lead_sales.sql` |
| `sdr_conversation_export` | work | force | append-only | 9 | `0248_sdr_conversation.sql` |
| `sdr_handover` | work | force | append-only | 13 | `0248_sdr_conversation.sql` |
| `sdr_policy` | work | force | mutable | 11 | `0248_sdr_conversation.sql` |
| `sdr_qualification` | work | force | append-only | 15 | `0248_sdr_conversation.sql` |
| `task` | work | force | mutable | 12 | `0004_board.sql` |
| `task_list` | work | force | mutable | 10 | `0004_board.sql` |
| `workflow` | work | force | mutable | 10 | `0019_s13_workflow.sql` |

<!-- END GENERATED: physical-catalogue -->

## 11. External stores (the dissemination view)

The catalogue's `external_stores` inventory names every persistent store outside the record DB —
the four `apps/*` service stores (research, licenses, inference-router, scientific), `strata`,
MinIO and the served record — each with its owner, boundary, retention class and access path. The
four applications under `apps/` keep their own databases and migrations and are outside this record
by design: measured in
[`../../plans/architecture/data-architecture-review.md`](../../plans/architecture/data-architecture-review.md)
§2 as 24 migration files and 88 `CREATE TABLE` statements, the record DB never joins across them,
and the conveyor reaches each through its typed actions. `strata` holds domain knowledge bytes and
embeddings (the record keeps only pinned packs and ledgers), MinIO object storage holds
tenant-prefixed object bytes (`tenant/<tenant_id>/` keys, content hash, SSE; D57 and §11.10)
through the storage adapter, and the served record snapshot and design pack (`record_snapshot`,
`record_page`, published output pages) is the disseminated snapshot/pages projection. `--check`
refuses an uncatalogued store or a store entry missing any of the four fields. Their governance,
lineage, master-data and metadata targets are in
[`../../plans/architecture/data-maturity-roadmap.md`](../../plans/architecture/data-maturity-roadmap.md).

## 12. How this stays true

1. A schema change is a new `migrations/*.sql` file. `scripts/check-data-architecture.py --check`
   derives the new table and column set and fails unless the catalogue documents every table and
   column with its authored definition, glossary term, owner, classification, retention class and
   verified lifecycle class, and its glossary and external-store inventory are complete.
2. `--write` merges the derived table/column facts into `data-entities.json`, preserving every
   authored field and the glossary and store inventory, then regenerates the physical catalogue
   above and the ERD.
3. The gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and as the
   `delivery-governance: the data-architecture drift gate` step of the required `policy` job in
   `.github/workflows/ci-public.yml`, which the `checks` context depends on — including on a
   docs-only PR, so an architecture change cannot merge around it.
4. The PR template's architecture/data-impact row and `issue-deliver`'s Definition of Done make the
   update part of the unit's evidence, not a follow-up.
