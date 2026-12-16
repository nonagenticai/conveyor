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

Sources: `docs/SPEC_V2.md` §8.1 (the artefact standard's Phase C data set), the T9 architecture
plan's artefact standard, and the migrations themselves — every table fact in this document is
derived by replaying those files, never typed from memory.

The catalogue is `docs/design/architecture/data-entities.json`: one entry per current table carrying
its bounded `context`, its `created_in` migration, its `tenancy` state, its `lifecycle` note, whether
it is a `core` entity, and its foreign-key `relationships`. `scripts/check-data-architecture.py`
derives the physical half (the table set, the RLS state, the foreign keys) from the migrations and
refuses any disagreement; the authored half is what the SQL cannot say.

## 1.1 The data family's owner

The data family has one owner: the ArchiMate `data_entity_catalog` in
`docs/design/architecture/data-entities.json` (the 66 live catalogue rows). The UML `logical_data`
form is **derived** from that catalogue and is not authored independently; the one live draft
`logical_data` artefact is retired in favour of it, because a second form would be a second owner
(conveyor#1578).

## 2. Data principles

- **P1 — One record database, born-locked.** Every service owns exactly one database and one user.
  A delivery service never reuses another's credentials and never queries another's tables. Exchange
  is by typed action, not by join.
- **P2 — Tenant isolation is a database policy, not a query convention.** Every tenant-scoped table
  enables and forces row-level security with a `tenant_isolation` policy keyed on
  `app_current_tenant()`. A table without a tenant column is a deliberate global, named in the
  catalogue's `tenancy_allowlist` with its reason; the gate refuses an un-explained table.
- **P3 — Identity and concurrency are explicit.** Rows carry `uuidv7()` primary keys (time-ordered),
  natural keys where the domain has one (`tenant.slug`, `project.key`, `programme.key`), and a
  `version` column on mutable aggregates for `If-Match`. An append-only fact carries `created_at`
  and no `version`.
- **P4 — The outbox is the only fan-out source.** `event` is the transactional outbox: a state
  change and its event commit together, and every consumer reads the outbox rather than another
  domain's tables.
- **P5 — Append-only facts are told apart from mutable aggregates.** The catalogue's `lifecycle`
  column records which shape a table has, derived from its columns: `deleted_at` is a soft delete,
  `updated_at` is an in-place mutable aggregate, `created_at` alone is append-only, and a table with
  none of them is mutable without history.
- **P6 — Generated artefacts are never hand-edited.** The physical catalogue section of this
  document and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`.
  The same rule applies to the published design snapshot, which only the publisher writes.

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
- One live `schedule` row per (tenant, kind, dedupe_key): a re-enqueue while one is pending or
  running is a no-op, never a second worker.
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

Five tables are deliberately global, and the catalogue's `tenancy_allowlist` names them with the
reason: `tenant` (the root itself — its id is the scoping key), `app_user` (a global identity; the
tenant scope is carried by `membership`), `platform_admin` (a platform operator grant),
`host_registry` (the estate host registry) and `commercial_price` (a global price list). The gate
refuses a table with no RLS statement and no reason, and refuses an allowlisted table that does carry
RLS — so the boundary cannot drift in either direction.

## 6. Lifecycle, retention and deletion

The catalogue's `lifecycle` column is the per-table truth, derived from the columns:

| Shape | Derived from | Consequence |
|---|---|---|
| Soft delete | `deleted_at` | The row remains; readers filter it out |
| Mutable aggregate | `updated_at` | In-place update with `version` and `If-Match` |
| Append-only fact | `created_at` only | Never updated in place; history is the rows |
| Mutable, no history | neither | A configuration or join row |

Retention follows the record's purpose: `revision` is the single history table for governed assets,
and a job prunes model revisions to the last 50; `card_ledger`, `tool_call`, `audit_event` and
`event` are the append-only evidence trail and are retained; `message` is written once per send and
never edited. A table that needs a different retention is a catalogue `lifecycle`/`notes` change and
a migration, not a query-time convention.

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

## 9. The canonical ERD

The ERD below is generated from the catalogue's core entities and foreign keys. The source is
`diagrams/er-canonical.mmd`; the light and dark SVGs are rendered by
`docs/design/scripts/build-architecture-diagrams.sh` and the architecture page displays them. The
diagram changes only when the catalogue's core set or the migrations' foreign keys change.

## 10. Physical catalogue (generated)

<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->

273 tables in 13 bounded contexts; 28 core entities.

| Table | Context | Tenancy | Lifecycle | Created in |
|---|---|---|---|---|
| `adm_profile` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_artifact` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_artifact_entry` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_artifact_link` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_compliance_review` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_contract` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_iteration` | architecture | force | mutable (updated in place) | `0141_project_stage_iterations.sql` |
| `architecture_iteration_focus` | architecture | force | mutable (updated in place) | `0141_project_stage_iterations.sql` |
| `architecture_maturity` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_skill_assessment` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `architecture_waiver` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `artifact_type` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `governance_body` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |
| `governed_asset` | architecture | force | mutable (updated in place) | `0002_domain.sql` |
| `model` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |
| `model_element` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |
| `model_relationship` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |
| `model_validation_run` | architecture | force | append-only (created, never updated) | `0009_s08_models.sql` |
| `model_view` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |
| `principle_conflict` | architecture | force | mutable (updated in place) | `0007_requirements.sql` |
| `quality_evaluation` | architecture | force | append-only (created, never updated) | `0007_requirements.sql` |
| `revision` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |
| `trace_link` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |
| `view_connection` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |
| `view_object` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |
| `benchmark_case` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |
| `benchmark_instance` | benchmark | force | append-only (created, never updated) | `0025_s17_benchmark.sql` |
| `benchmark_run` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |
| `benchmark_suite` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |
| `benefit_dependency` | benefits | force | append-only (created, never updated) | `0136_benefit_plan_structures.sql` |
| `benefit_link` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `benefit_measurement` | benefits | force | mutable | `0089_benefit_measurement.sql` |
| `benefit_profile` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `benefit_transition` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `governed_asset_benefit_binding` | benefits | force | append-only (created, never updated) | `0136_benefit_plan_structures.sql` |
| `business_capability` | delivery | force | mutable (updated in place) | `0145_safe_work_items.sql` |
| `development_closure` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |
| `development_project` | delivery | force | mutable (updated in place) | `0068_development_project.sql` |
| `development_step` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |
| `epic` | delivery | force | mutable (updated in place) | `0145_safe_work_items.sql` |
| `feature` | delivery | force | mutable (updated in place) | `0145_safe_work_items.sql` |
| `lesson` | delivery | force | mutable (updated in place) | `0056_cadence_tranche.sql` |
| `nonfunctional_requirement` | delivery | force | mutable (updated in place) | `0148_safe_runway.sql` |
| `pi_confidence_vote` | delivery | force | mutable (updated in place) | `0146_safe_cadence.sql` |
| `pi_objective` | delivery | force | mutable (updated in place) | `0146_safe_cadence.sql` |
| `pi_risk` | delivery | force | mutable (updated in place) | `0146_safe_cadence.sql` |
| `portfolio` | delivery | force | mutable (updated in place) | `0123_portfolio_hierarchy.sql` |
| `programme` | delivery | force | mutable (updated in place) | `0002_domain.sql` |
| `programme_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `programme_cadence` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `programme_demo_credit` | delivery | force | mutable | `0056_cadence_tranche.sql` |
| `programme_stream` | delivery | force | mutable (updated in place) | `0140_programme_streams.sql` |
| `programme_tranche` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `programme_tranche_review` | delivery | force | mutable | `0051_tranche_review.sql` |
| `project` | delivery | force | mutable (updated in place) | `0002_domain.sql` |
| `project_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `project_deliverable` | delivery | force | mutable (updated in place) | `0201_project_lifecycle.sql` |
| `project_dependency` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `project_register_item` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `project_repository` | delivery | force | append-only (created, never updated) | `0013_documents.sql` |
| `project_request` | delivery | force | mutable (updated in place) | `0007_requirements.sql` |
| `project_stakeholder` | delivery | force | mutable (updated in place) | `0008_s08_portfolio.sql` |
| `project_stream_membership` | delivery | force | mutable (updated in place) | `0140_programme_streams.sql` |
| `project_tranche_membership` | delivery | force | mutable (updated in place) | `0140_programme_streams.sql` |
| `proof` | delivery | force | append-only (created, never updated) | `0076_lean_proof.sql` |
| `proof_policy` | delivery | force | mutable (updated in place) | `0081_unit_proof_policy.sql` |
| `record_page` | delivery | force | append-only (created, never updated) | `0133_record_page.sql` |
| `record_refresh` | delivery | force | mutable | `0126_record_snapshot.sql` |
| `record_snapshot` | delivery | force | append-only (created, never updated) | `0126_record_snapshot.sql` |
| `record_state` | delivery | force | mutable (updated in place) | `0126_record_snapshot.sql` |
| `repository` | delivery | force | mutable (updated in place) | `0013_documents.sql` |
| `stakeholder_profile` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `strategic_theme` | delivery | force | mutable (updated in place) | `0147_safe_portfolio_governance.sql` |
| `team` | delivery | force | mutable (updated in place) | `0144_safe_levels.sql` |
| `tranche_team` | delivery | force | append-only (created, never updated) | `0144_safe_levels.sql` |
| `value_stream` | delivery | force | mutable (updated in place) | `0144_safe_levels.sql` |
| `value_stream_budget` | delivery | force | mutable (updated in place) | `0147_safe_portfolio_governance.sql` |
| `wbs_node` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |
| `work_package_spec` | delivery | force | mutable (updated in place) | `0112_work_package_spec.sql` |
| `eval` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |
| `eval_attempt_error` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `eval_audit` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |
| `eval_audit_finding` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `eval_case` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |
| `eval_case_result` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `eval_climb` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |
| `eval_grade` | eval | force | mutable (updated in place) | `0036_s19_output_grade.sql` |
| `eval_metric` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `eval_run` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `eval_trace` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `eval_version` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |
| `capability` | inference | force | mutable (updated in place) | `0020_capability.sql` |
| `capability_agent` | inference | force | mutable (updated in place) | `0020_capability.sql` |
| `capability_autonomy` | inference | force | mutable (updated in place) | `0189_capability_autonomy.sql` |
| `capability_domain` | inference | force | mutable (updated in place) | `0188_capability_domain_patterns.sql` |
| `capability_knowledge` | inference | force | mutable (updated in place) | `0020_capability.sql` |
| `capability_relation` | inference | force | append-only (created, never updated) | `0020_capability.sql` |
| `inference_call` | inference | force | append-only (created, never updated) | `0024_s16_inference_audit.sql` |
| `laya_inference_config` | inference | force | mutable (updated in place) | `0040_organisation.sql` |
| `memory_record_exclusion` | inference | force | mutable | `0203_knowledge_read_models.sql` |
| `prompt` | inference | force | mutable (updated in place) | `0030_prompt_catalogue.sql` |
| `prompt_audit` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |
| `prompt_audit_finding` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |
| `prompt_section` | inference | force | append-only (created, never updated) | `0030_prompt_catalogue.sql` |
| `runner_artefact` | inference | force | append-only (created, never updated) | `0041_runner.sql` |
| `runner_run` | inference | force | append-only (created, never updated) | `0041_runner.sql` |
| `tenant_service_endpoint` | inference | force | mutable (updated in place) | `0157_tenant_service_endpoint.sql` |
| `tool` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |
| `tool_binding` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |
| `tool_call` | inference | force | append-only (created, never updated) | `0055_tool_platform.sql` |
| `tool_credential_health` | inference | force | mutable (updated in place) | `0177_tool_credential_health.sql` |
| `tool_drop_entry` | inference | force | mutable (updated in place) | `0185_tool_retirement.sql` |
| `tool_promotion` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |
| `tool_source` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |
| `toolkit` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |
| `toolkit_probe` | inference | force | mutable | `0185_tool_retirement.sql` |
| `work_package_memory` | inference | force | append-only (created, never updated) | `0020_capability.sql` |
| `kata` | kata | force | mutable (updated in place) | `0066_kata.sql` |
| `kata_adoption` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |
| `kata_candidate` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |
| `kata_get` | kata | force | append-only (created, never updated) | `0066_kata.sql` |
| `kata_measurement` | kata | force | append-only (created, never updated) | `0066_kata.sql` |
| `kata_propagation` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |
| `kata_revert` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |
| `app_capture` | knowledge | force | mutable (updated in place) | `0165_app_review.sql` |
| `authoring_asset` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |
| `authoring_intake` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |
| `blog_artefact` | knowledge | force | append-only (created, never updated) | `0167_blog_evidence.sql` |
| `blog_article_evidence` | knowledge | force | append-only (created, never updated) | `0167_blog_evidence.sql` |
| `blog_claim` | knowledge | force | append-only (created, never updated) | `0167_blog_evidence.sql` |
| `blog_open_question` | knowledge | force | append-only (created, never updated) | `0167_blog_evidence.sql` |
| `blog_review` | knowledge | force | append-only (created, never updated) | `0167_blog_evidence.sql` |
| `document` | knowledge | force | mutable (updated in place) | `0013_documents.sql` |
| `knowledge_retrieval` | knowledge | force | append-only (created, never updated) | `0104_knowledge_retrieval_ledger.sql` |
| `music_attachment` | knowledge | force | mutable (updated in place) | `0155_music_track.sql` |
| `music_track` | knowledge | force | append-only (created, never updated) | `0155_music_track.sql` |
| `narration_cast_pin` | knowledge | force | mutable (updated in place) | `0181_narration.sql` |
| `narration_direction` | knowledge | force | mutable (updated in place) | `0181_narration.sql` |
| `narration_lexicon` | knowledge | force | append-only (created, never updated) | `0181_narration.sql` |
| `narration_phrase` | knowledge | force | mutable (updated in place) | `0181_narration.sql` |
| `narration_phrase_event` | knowledge | force | append-only (created, never updated) | `0181_narration.sql` |
| `narration_pronunciation_proposal` | knowledge | force | append-only (created, never updated) | `0181_narration.sql` |
| `procedure` | knowledge | force | mutable (updated in place) | `0035_process_tree.sql` |
| `site_publish` | knowledge | force | mutable (updated in place) | `0191_site_publish.sql` |
| `source` | knowledge | force | mutable (updated in place) | `0203_knowledge_read_models.sql` |
| `source_pack` | knowledge | force | mutable (updated in place) | `0203_knowledge_read_models.sql` |
| `source_pack_member` | knowledge | force | append-only (created, never updated) | `0203_knowledge_read_models.sql` |
| `source_passage` | knowledge | force | mutable (updated in place) | `0203_knowledge_read_models.sql` |
| `storyboard` | knowledge | force | mutable (updated in place) | `0154_storyboard.sql` |
| `storyboard_asset` | knowledge | force | mutable (updated in place) | `0154_storyboard.sql` |
| `storyboard_branch` | knowledge | force | mutable (updated in place) | `0161_storyboard_branch.sql` |
| `storyboard_event` | knowledge | force | append-only (created, never updated) | `0200_storyboard_authoring.sql` |
| `storyboard_merge` | knowledge | force | append-only (created, never updated) | `0161_storyboard_branch.sql` |
| `storyboard_panel` | knowledge | force | mutable (updated in place) | `0154_storyboard.sql` |
| `storyboard_panel_image` | knowledge | force | append-only (created, never updated) | `0200_storyboard_authoring.sql` |
| `storyboard_scene` | knowledge | force | mutable (updated in place) | `0154_storyboard.sql` |
| `storyboard_snapshot` | knowledge | force | append-only (created, never updated) | `0200_storyboard_authoring.sql` |
| `storyboard_vo_line` | knowledge | force | mutable (updated in place) | `0154_storyboard.sql` |
| `app_licence` | licensing | force | mutable (updated in place) | `0001_platform.sql` |
| `commercial_price` | licensing | none | mutable (updated in place) | `0045_commercial_price.sql` |
| `usage_event` | licensing | force | mutable | `0179_usage_event.sql` |
| `andon_state` | operations | force | mutable (updated in place) | `0002_domain.sql` |
| `coach_interruption` | operations | force | mutable (updated in place) | `0057_coach.sql` |
| `coach_remedy` | operations | force | append-only (created, never updated) | `0057_coach.sql` |
| `feedback` | operations | force | mutable (updated in place) | `0080_feedback.sql` |
| `metric_reconciliation` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |
| `metric_threshold` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |
| `collaboration_request` | organisation | force | mutable (updated in place) | `0122_collaboration.sql` |
| `department` | organisation | force | mutable (updated in place) | `0001_platform.sql` |
| `industry` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |
| `job` | organisation | force | mutable (updated in place) | `0001_platform.sql` |
| `job_authority` | organisation | force | mutable (updated in place) | `0095_job_authority.sql` |
| `job_binding` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |
| `job_catalogue` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |
| `job_department` | organisation | force | append-only (created, never updated) | `0040_organisation.sql` |
| `job_release` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |
| `meeting` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |
| `meeting_agenda_item` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |
| `meeting_attendance` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |
| `meeting_position` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |
| `meeting_type` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |
| `message_thread` | organisation | force | mutable (updated in place) | `0122_collaboration.sql` |
| `organisation_layer` | organisation | force | mutable (updated in place) | `0074_organisation_layers.sql` |
| `organisation_layer_setting` | organisation | force | mutable (updated in place) | `0109_release_layers.sql` |
| `position` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |
| `position_authority` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |
| `position_delegation` | organisation | force | append-only (created, never updated) | `0119_organisation_position.sql` |
| `raci_assignment` | organisation | force | mutable (updated in place) | `0121_organisation_raci.sql` |
| `action_invocation` | spine | force | mutable (updated in place) | `0001_platform.sql` |
| `action_registry` | spine | force | mutable (updated in place) | `0003_action_registry.sql` |
| `app_user` | spine | none | mutable (updated in place) | `0001_platform.sql` |
| `approval` | spine | force | mutable (updated in place) | `0002_domain.sql` |
| `approval_decision` | spine | force | append-only (created, never updated) | `0002_domain.sql` |
| `approval_policy` | spine | force | mutable (updated in place) | `0050_approval_policies.sql` |
| `async_invocation` | spine | force | mutable (updated in place) | `0063_async_invocation.sql` |
| `audit_event` | spine | force | mutable (updated in place) | `0001_platform.sql` |
| `catalogue_entry` | spine | force | mutable (updated in place) | `0002_domain.sql` |
| `channel_action_grant` | spine | force | mutable (updated in place) | `0038_s06d_connector_standard.sql` |
| `channel_binding` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |
| `channel_preference` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |
| `decision` | spine | force | mutable (updated in place) | `0040_organisation.sql` |
| `decision_option` | spine | force | append-only (created, never updated) | `0040_organisation.sql` |
| `decision_option_entry` | spine | force | append-only (created, never updated) | `0071_ladder_option_sets.sql` |
| `decision_option_refinement` | spine | force | mutable (updated in place) | `0103_ladder_option_set_union.sql` |
| `decision_option_set` | spine | force | mutable (updated in place) | `0071_ladder_option_sets.sql` |
| `decision_policy` | spine | force | mutable (updated in place) | `0040_organisation.sql` |
| `decision_policy_refinement` | spine | force | mutable (updated in place) | `0040_organisation.sql` |
| `delivery` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |
| `dependency_registry` | spine | none | mutable (updated in place) | `0152_dependency_registry.sql` |
| `email_send` | spine | force | append-only (created, never updated) | `0195_email_send.sql` |
| `email_sender` | spine | force | mutable (updated in place) | `0193_email_sender.sql` |
| `email_suppression` | spine | force | append-only (created, never updated) | `0194_email_suppression.sql` |
| `event` | spine | force | mutable (updated in place) | `0001_platform.sql` |
| `gate_kind` | spine | none | append-only (created, never updated) | `0149_gate_kind.sql` |
| `gate_refusal` | spine | force | append-only (created, never updated) | `0105_gate_refusal_ledger.sql` |
| `host_registry` | spine | none | mutable (updated in place) | `0048_host_registry.sql` |
| `idempotency_key` | spine | force | mutable (updated in place) | `0001_platform.sql` |
| `identity_crosswalk` | spine | force | mutable (updated in place) | `0204_master_data.sql` |
| `interaction_dispatch` | spine | force | append-only (created, never updated) | `0038_s06d_connector_standard.sql` |
| `invite` | spine | force | append-only (created, never updated) | `0028_rbac_provisioning.sql` |
| `master_entity` | spine | none | mutable (updated in place) | `0204_master_data.sql` |
| `membership` | spine | force | mutable (updated in place) | `0001_platform.sql` |
| `message` | spine | force | append-only (created, never updated) | `0005_control_plane.sql` |
| `platform_admin` | spine | none | mutable | `0028_rbac_provisioning.sql` |
| `schedule` | spine | force | mutable (updated in place) | `0001_platform.sql` |
| `secret` | spine | force | mutable (updated in place) | `0013_documents.sql` |
| `source_of_truth_matrix` | spine | none | mutable (updated in place) | `0204_master_data.sql` |
| `tenant` | spine | none | mutable (updated in place) | `0001_platform.sql` |
| `tenant_halt` | spine | force | mutable (updated in place) | `0190_tenant_halt.sql` |
| `tenant_role_scope` | spine | force | mutable (updated in place) | `0028_rbac_provisioning.sql` |
| `webhook_subscription` | spine | force | mutable (updated in place) | `0004_board.sql` |
| `worker_heartbeat` | spine | none | mutable | `0184_worker_heartbeat.sql` |
| `app_review` | work | force | mutable (updated in place) | `0165_app_review.sql` |
| `board` | work | force | mutable (updated in place) | `0002_domain.sql` |
| `board_membership` | work | force | mutable (updated in place) | `0004_board.sql` |
| `book_asset_import` | work | force | mutable | `0196_book_catalog.sql` |
| `book_audio_download` | work | force | mutable | `0197_book_requests_downloads.sql` |
| `book_coaching_conversation` | work | force | append-only (created, never updated) | `0199_book_coaching.sql` |
| `book_coaching_session` | work | force | mutable (updated in place) | `0199_book_coaching.sql` |
| `book_download_token` | work | force | mutable (updated in place) | `0197_book_requests_downloads.sql` |
| `book_edition` | work | force | mutable (updated in place) | `0196_book_catalog.sql` |
| `book_email_log` | work | force | append-only (created, never updated) | `0197_book_requests_downloads.sql` |
| `book_interview_token` | work | force | mutable | `0197_book_requests_downloads.sql` |
| `book_request` | work | force | mutable (updated in place) | `0197_book_requests_downloads.sql` |
| `campaign` | work | force | mutable (updated in place) | `0206_campaign_lead_sales.sql` |
| `card` | work | force | mutable (updated in place) | `0002_domain.sql` |
| `card_label` | work | force | append-only (created, never updated) | `0004_board.sql` |
| `card_ledger` | work | force | append-only (created, never updated) | `0053_card_ledger.sql` |
| `card_type` | work | force | mutable (updated in place) | `0002_domain.sql` |
| `comment` | work | force | mutable (updated in place) | `0004_board.sql` |
| `conversation` | work | force | mutable (updated in place) | `0018_copilot.sql` |
| `conversation_turn` | work | force | mutable (updated in place) | `0018_copilot.sql` |
| `custom_field` | work | force | mutable (updated in place) | `0004_board.sql` |
| `custom_field_value` | work | force | mutable (updated in place) | `0004_board.sql` |
| `label` | work | force | mutable (updated in place) | `0004_board.sql` |
| `lead` | work | force | mutable (updated in place) | `0206_campaign_lead_sales.sql` |
| `lead_capture` | work | force | append-only (created, never updated) | `0192_lead_capture.sql` |
| `list` | work | force | mutable (updated in place) | `0002_domain.sql` |
| `process` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |
| `process_map` | work | force | mutable (updated in place) | `0035_process_tree.sql` |
| `process_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |
| `review_item` | work | force | mutable (updated in place) | `0156_review_item.sql` |
| `run` | work | force | mutable (updated in place) | `0002_domain.sql` |
| `run_annotation` | work | force | mutable (updated in place) | `0159_run_annotation.sql` |
| `run_context_call` | work | force | append-only (created, never updated) | `0203_knowledge_read_models.sql` |
| `run_context_manifest` | work | force | mutable (updated in place) | `0203_knowledge_read_models.sql` |
| `run_nudge` | work | force | append-only (created, never updated) | `0128_run_nudge.sql` |
| `run_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |
| `run_step_gate` | work | force | append-only (created, never updated) | `0174_run_step_gate.sql` |
| `sales_transition` | work | force | append-only (created, never updated) | `0206_campaign_lead_sales.sql` |
| `task` | work | force | mutable (updated in place) | `0004_board.sql` |
| `task_list` | work | force | mutable (updated in place) | `0004_board.sql` |
| `workflow` | work | force | mutable (updated in place) | `0019_s13_workflow.sql` |

<!-- END GENERATED: physical-catalogue -->

## 11. External stores (the dissemination view)

The four applications under `apps/` keep their own databases and their own migrations: the research
service, the licensing service, the inference router and the scientific client. They are outside
this catalogue by design — the record DB never joins across them. The conveyor reaches each through
its typed actions; a data-dissemination view that needs their rows is a Phase C artefact for that
project, not a table in this record.

## 12. How this stays true

1. A schema change is a new `migrations/*.sql` file. `scripts/check-data-architecture.py --check`
   derives the new table set and fails unless the catalogue documents it, with a context, a tenancy
   state and a lifecycle note.
2. `--write` merges the derived facts into `data-entities.json`, preserving every authored field,
   then regenerates the physical catalogue above and the ERD.
3. The gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the required
   `delivery-governance` CI job, which fails the `checks` context — including on a docs-only PR, so
   an architecture change cannot merge around it.
4. The PR template's architecture/data-impact row and `issue-deliver`'s Definition of Done make the
   update part of the unit's evidence, not a follow-up.
