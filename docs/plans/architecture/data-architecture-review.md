# Full-scope data architecture review

- **Status:** review for delivery (companion plan: [`data-maturity-roadmap.md`](data-maturity-roadmap.md))
- **Baseline:** `main@cb09be41de`, measured 2026-12-15; catalogue counts re-measured at the architecture-buildout lane HEAD `6b56c67aa7` on 2026-12-22
- **Phase C reference:** [`docs/design/architecture/data-architecture.md`](../../design/architecture/data-architecture.md) (the record DB's catalogue, principles and drift gate)
- **Programme context:** SPEC_V2 §0 (D80–D86), §10.1 ownership matrix, §10.3 data-model additions, §11.8 and §11.10; `docs/plans/architecture/current-state.md` §4, `future-state.md` §4, `programme-architecture.md` §6.

## 1. Scope, method and evidence rule

This review covers the **full scope of conveyor data**: every store the conveyor reads or writes and every place a fact or its provenance is recorded — not only the record database.

| In scope | Out of scope |
|---|---|
| The record DB (`migrations/*.sql`) and its catalogue | Product applications' own runtime state and the agent platform's own product data (D80–D81) |
| The external service databases under `apps/*/` | The website harness and hosting (D82, W1) |
| The `strata` knowledge store (bytes, embeddings, packs, stores) | Backups, standby and storage operations (the estate data runbook) |
| MinIO object storage under `tenant/<tenant_id>/` | Cluster-level configuration |
| The served record snapshot and the design pack (`record_snapshot`, `record_page`, `docs/design/data`, published outputs) | The legacy V1 services retired by D54 |
| Execution surfaces referenced by the record (GitHub repos, PRs, CI runs; Kubernetes jobs; the coding fleet) | |

**Evidence rule.** Every count and claim below was measured at `main@cb09be41de` with a command or derived from a file at that baseline. A fact that could not be measured is marked `to measure`; no number is copied from a plan or from memory. The principal measurements:

**Re-measured at the merged lane tree (2027-01-02).** `python3 -I scripts/check-data-architecture.py --root . --check`
reports **424 tables in 13 bounded contexts**, 5324 columns and 28 core entities, clean
(**336 migration files**, `0001_platform.sql` … `0348_standing_project.sql`: main's `0267_tenant_service_endpoint_contract_drop.sql`, `0268_dev_gate_set.sql`, `0269_tool_timeout_bound_1500.sql`, `0270_tool_row_timeout_backfill.sql`, `0271_tool_row_timeout_backfill_rls.sql` and `0272_slot_sync_secret_trigger.sql`, `0273_jeveration_price.sql`, `0274_project_tranche_membership_backfill.sql`–`0277_tenant_removal.sql` keep their numbers; the research lane's block is `0290`–`0328`; the lane's block is `0280`–`0289` with `0330_sales_acceptance_invoice_bridge.sql`, `0331_tranche_reopen.sql` and `0332_wbs_dependency.sql` renumbered at the 2026-12-26 merges over main's `0329_turn_client_key.sql`; the agent-plan round's `0333_surface_action_nonce.sql`, `0334_portfolio_recommendation_truth.sql`, `0335_authoring_promote_provenance.sql`, `0336_slot_sync_replay.sql` and `0338_run_started_by.sql` are renumbered above 0332 at the 2026-12-28 Batch A fold; `0339_telegram_bot_identity.sql`, `0340_issue_registry_snapshot.sql` and `0348_standing_project.sql` follow, `0341`–`0347` being held by other lanes). The catalogue
carries 424 tables in 13 bounded contexts, 13 `tenancy_allowlist` tables (411 force-RLS, 13 none), 264 mutable / 149 append-only / 11 configuration lifecycle classes, 1137 foreign-key relationships on 386 entities,
2031 glossary terms (`glossary_term` non-empty on all 424 rows) and notes on 60 tables. The HEAD
`6b56c67aa7` measurement above is kept as recorded; the session-24 tree (2026-12-23) held 270 migration files through `0286_architecture_standard_diagram_types.sql`, before the merges added the lane's `0283`–`0285` and main's `0269`. The findings register (§4) records the gaps as measured
at the 2026-12-15 baseline; the counts in this section and §2.1 are the merged-tree measurement. Snapshot
evidence paths cited by this re-measurement: `docs/design/architecture/data-entities.json`,
`docs/design/architecture/data-architecture.md`, `docs/design/architecture/data-governance.json`,
`docs/design/architecture/master-data.json`, `docs/design/architecture/data-lineage-gaps.json`,
`docs/design/architecture/diagrams/er-canonical.mmd`,
`scripts/check-data-architecture.py`, `scripts/build-coverage.py`,
`scripts/ci/tests/data_architecture_review.sh`. The studio bundle measured here as
docs/design/architecture.js was archived to `archive/ci-theatre/docs/design/architecture.js`
in #4366.
`docs/design/data/coverage.json` is a gitignored build output (`.gitignore` ignores
`/docs/design/data/*` except `actions.json`), regenerated and verified by
`python3 scripts/build-coverage.py --check`, not a missing committed snapshot.

| Measurement | Command | Result |
|---|---|---|
| Record catalogue counts | `python3 -I scripts/check-data-architecture.py --check` | 424 tables, 28 core, 13 contexts, clean |
| Migration files | `ls migrations/*.sql \| wc -l` | 336 (`0001_platform.sql` … `0348_standing_project.sql`; main keeps `0267`–`0279`; the research lane's block is `0290`–`0328`; the lane's blocks are `0280`–`0289`, `0330_sales_acceptance_invoice_bridge.sql`, `0331_tranche_reopen.sql` and `0332_wbs_dependency.sql`; `0333`–`0337` add the surface nonce, recommendation truth, promotion provenance, slot-sync replay history and capability agent timeout bound 1560, `0338` the run starter, `0339` the Telegram bot identity, `0340` the issue registry snapshot and `0348` the standing-project declaration; `0289` adds the direct `produce.qc` result read model and `0330` links `erp_invoice` to `sales_contract_acceptance`; the earlier `6b56c67aa7` baseline held 269 through `0285_phase_d_technology_artifact_types.sql`) |
| Catalogue shape | `python3 -I -c "import json; d=json.load(open('docs/design/architecture/data-entities.json')); …"` | 424 entities, 13 contexts, 13 allowlist tables, 28 core; keys `table, context, created_in, tenancy, lifecycle_class, definition, glossary_term, owner, classification, retention_class, core, notes, relationships, lifecycle_exceptions, columns`; 3 entities with `renamed_in`; 1137 FK relationships on 386 entities; 2031 glossary terms; 5324 columns; notes non-empty on 60 entities |
| Lifecycle / tenancy split | same catalogue | lifecycle: 264 `mutable`, 149 `append-only`, 11 `configuration`; tenancy: 411 `force`, 13 `none`; zero soft-delete tables |
| External app stores | `python3 -I` replay of `apps/*/migrations/*.sql` and `apps/research/discovery-migrations/*.sql` | 4 services, 24 migration files, 88 `CREATE TABLE` statements (research 10, licenses 22, inference-router 9, scientific 47) |
| SQL comments | `rg -n 'COMMENT ON' migrations/` | 74 table/column comments across 25 migrations (18 tables, 56 columns), plus 1 `COMMENT ON FUNCTION` in `migrations/0252_data_maturity_improvement.sql` |
| Architecture record | `ls docs/design/architecture/diagrams/*.mmd \| wc -l` | 30 Mermaid sources |

## 2. The measured full-scope landscape

### 2.1 The record database

The record DB is one Postgres schema born-locked to the conveyor service (AP-21). At the merged lane tree (re-measured 2027-01-02) it holds **424 tables in 13 bounded contexts**, 28 of them core entities in the generated ERD.

| Context | Tables | What it owns |
|---|---:|---|
| `delivery` | 60 | portfolio, programme, tranche, project, WBS, baselines, registers, benefits links, development project/step/closure, proofs, record snapshot |
| `spine` | 46 | tenancy, identity, approval ladder, decisions, events, audit, schedules, channels, action registry |
| `knowledge` | 99 | documents, authoring, procedures, retrieval, storyboards, music, narration, blog evidence |
| `work` | 88 | boards, cards, runs, processes, conversations, tasks, review items |
| `architecture` | 39 | ADM artefacts, contracts, compliance, waivers, models, governed assets, revisions, trace links, maturity |
| `inference` | 29 | prompts, tools, toolkits, bindings, calls, runner, capabilities, endpoints |
| `organisation` | 21 | industry, department, job catalogue/release/binding, positions, authority, RACI, meetings, collaboration |
| `eval` | 12 | eval suites, cases, runs, results, grades, metrics, traces, climb, audit |
| `kata` | 7 | improvement cycles, measurements, candidates, adoption, revert |
| `benefits` | 6 | benefit profiles, links, measurements, transitions, dependencies |
| `operations` | 10 | andon, coach, feedback, metric thresholds and reconciliation |
| `benchmark` | 4 | suites, cases, instances, runs |
| `licensing` | 3 | app licences, commercial price, usage events |

**Catalogue automation.** `docs/design/architecture/data-entities.json` is `data-entities/v2`: it carries the derived columns and authored `definition`, `glossary_term`, `owner`, `classification`, `retention_class`, `lifecycle_class`, `core`, `notes`, the glossary and the external-store inventory. `scripts/check-data-architecture.py` replays the root migrations (CREATE TABLE, RENAME, DROP, RLS ENABLE/FORCE, REFERENCES in CREATE and ALTER) to derive the table and column set, `created_in`/`renamed_in`, tenancy and foreign keys. `--write` regenerates the catalogue, the generated physical-catalogue section of `data-architecture.md`, `er-canonical.mmd` and the embedded ERD block of `architecture.js`. `--check` refuses catalogue disagreement, an undescribed table or column, a duplicate glossary term, a lifecycle-class contradiction, an uncatalogued store, stale generated blocks, missing ERD renders and workflow drift; it runs in `scripts/ci/design-pack.sh` and in the `policy` job of `.github/workflows/ci-public.yml` (the data-architecture step inside it; the `checks` job depends on `policy`).

The catalogue carries the column dictionary, glossary, owner, classification, retention class and lifecycle class for every table and column; the 2026-12-15 baseline's table-level metadata gap is the findings-register `DA-R01` history. At HEAD notes are non-empty on 60 of 424 tables (`campaign`, `campaign_budget`, `campaign_budget_approval`, `campaign_diagnostic`, `campaign_member`, `campaign_performance_report`, `campaign_target`, `campaign_transition`, `company`, `contact`, `contact_company_link`, `deal`, `demand_sequence`, `demand_sequence_enrollment`, `demand_sequence_step`, `demand_sequence_step_execution`, `discovery_record`, `gtm_cadence`, `gtm_measurement`, `gtm_plan`, `gtm_run`, `gtm_run_step`, `i18n_catalogue`, `i18n_catalogue_entry`, `i18n_locale`, `icp_claim_link`, `icp_persona`, `icp_profile`, `icp_segment`, `improvement_baseline`, `knowledge_retrieval_leaf`, `lead`, `lead_link`, `opportunity`, `portfolio`, `pricing_basis`, `produce_qc_result`, `sales_contract`, `sales_contract_acceptance`, `sales_document_template`, `sales_pipeline`, `sales_proposal`, `sales_proposal_acceptance`, `sales_proposal_claim`, `sales_proposal_line`, `sales_quote`, `sales_quote_line`, `sales_step`, `sales_transition`, `sdr_conversation_export`, `sdr_handover`, `sdr_policy`, `sdr_qualification`, `signup_approvals`, `strategy_artefact`, `strategy_artefact_claim`, `surface_action_nonce`, `tenant_service_endpoint`, `work_package_memory`, `worker_heartbeat`); `COMMENT ON` covers 74 table/column comments (18 tables, 56 columns) across 25 migrations, plus 1 function comment in `migrations/0252_data_maturity_improvement.sql`. The declared lifecycle class is verified by `--check` against the derived columns.

The **append-only evidence ledgers** are in the record DB; §2.7 lists them. `event` is the transactional outbox (AP-24). The **served record** tables (`record_snapshot`, `record_state`, `record_refresh`, `record_page`) are described in §2.5. The **tenancy boundary** is force-RLS on 407 tables with 13 deliberately global tables named in `tenancy_allowlist` with reasons: `app_user`, `commercial_price`, `data_classification_class`, `data_retention_class`, `dependency_registry`, `gate_kind`, `host_registry`, `master_entity`, `platform_admin`, `signup_approvals`, `source_of_truth_matrix`, `tenant`, `worker_heartbeat`.

### 2.2 External service databases

Four services under `apps/` keep their own databases and migrations; they are outside the record catalogue by design and reached only through typed actions or the broker.

| Service (`apps/`) | Migration files | Tables | Store contents (measured) | How the conveyor reaches it |
|---|---:|---:|---|---|
| research (`apps/research`) | 2 (`apps/research/migrations/0001_media_baseline.sql` + `apps/research/discovery-migrations/0001_discovery_graph.sql`) | 10 | media collections/items/download jobs; discovery work, edges, snowball jobs | external actions `webscraper.*`, `media_discovery.*`, `discovery.*`; internal `research.*` transports |
| licensing (`apps/licenses`) | 3 | 22 | apps, bundles, licences, plans, regions, tenants, tokens, grants (`public.*`) | HTTP licence sync client, machine introspect, bundle-token mint |
| inference router (`apps/inference-router`) | 18 | 9 | prompt canary routing, replay log, tenant inference policy/audit, `inference_call` ledger, laya shadow | `completions.create` / `inference.chat` → `POST /api/chat/completions` |
| scientific (`apps/scientific`) | 1 | 47 | reviews, corpus versions, deduplication runs/clusters/resolutions, screening, extraction datasets, observations, assertions, evidence snapshots, outbox/jobs | `scientific_stats.*` / `scientific_formal.*` |

Other app directories hold no store: `billing-shim` (stateless HTTP shim), `host-agent` (fixed-verb SSH agent), `media` (executor binaries; legacy contracts only), `walk`, `web`; `apps/server` uses the root record DB. The four stores total **24 migration files and 88 `CREATE TABLE` statements**; their tables, owners, retention and access are not in any catalogue in this repository beyond the `apps/*/migrations` files themselves.

### 2.3 The knowledge store (`strata`)

`strata_rag` / `strata_ingest` own domain-knowledge bytes and embeddings (SPEC_V2 §10.1, §10.2; D61 names strata as shared stateless infrastructure). The conveyor reaches strata through `crates/actions/src/integrations/strata.rs` for: `knowledge.query` (pinned `leaf_ids` + metadata filter), `capabilities.bind_knowledge` and readiness (`GET /api/platform/packs/{key}/{version}/stores`), `memory.consolidate` (digest ingest), `memory.recall`, `documents.ingest`, `procedures.ingest_*` / `procedures.ingest_rdf`, and `research.book_query`.

The record DB stores the **pins and ledgers**, never the strata rows:

| Record object | Migration | What it pins |
|---|---|---|
| `capability_knowledge` | `0020_capability.sql:62-75` | `pack_key`, `pack_version`, `min_score`, `required` |
| `procedure.knowledge_pack_ref`, `process.knowledge_pack_ref` | `0060_procedure_ingestion.sql:22-28,38-39` | `<store_id>/<job_id>` of the paired pack |
| `document.external_ref` | `0013_documents.sql:80` | strata ingest job id or `<store_id>/<job_id>` |
| `knowledge_retrieval` | `0104_knowledge_retrieval_ledger.sql:11-24` | capability, packs count, hits, degraded, run id — the metric row |
| `knowledge_retrieval_leaf` | `0251_lineage_gap_closure.sql:42-70` | one row per fetched leaf: retrieval_id, pack_key, pack_version, leaf_id (tenant-scoped, FORCE RLS) |
| `work_package_memory` | `0020_capability.sql:89-111` | hot memory rows and the digest row (`meta` row ids, consolidated_at); strata source id `conveyor:work:<card_id>` is deterministic |

`leaf_ids` are persisted: strata leaves are still fetched live per pack version (cached in-process for 300 s, `crates/actions/src/knowledge/retrieval.rs`), and each query writes one `knowledge_retrieval_leaf` row per fetched leaf in the retrieval transaction (`crates/store/src/knowledge.rs::record_knowledge_retrieval_with_leaves_tx`, migration `0251_lineage_gap_closure.sql`). Strata's own rows — documents, chunks, stores, packs, embeddings — appear in no catalogue in this repository; `data-architecture.md` §11 names only the four `apps/*` databases.

### 2.4 Object storage (MinIO)

The conveyor writes objects directly to MinIO through its own adapter (`crates/actions/src/integrations/objects.rs`, `crates/actions/src/storage.rs`, `storage_actions.rs`; D57, SPEC_V2 §11.10). Measured contract: mandatory `tenant/<tenant_id>/` prefix (job keys `tenant/<tenant>[/project/<p>][/run/<r>]/<name>`, document keys `tenant/<tenant>/<document>/<hash-prefix16>`), SSE-S3 AES256 on the sealed adapter, SHA-256 content hash on write and verified on read, caps (64 MiB job object, 10 MiB document upload, 1 MiB text output), no bucket administration and no S3 credential in a job; default bucket `conveyor-documents`.

Columns that reference objects: `document.object_key` + `document.content_hash` (64-hex check, `0013_documents.sql:69-88`), `runner_artefact.object_key` + `sha256` + `bytes` (`0041_runner.sql:67-86`). `record_page.sha256` hashes the inline `record_page.content bytea`, not a MinIO object. Object bytes are not catalogued; only these columns are.

### 2.5 The served record snapshot and the design pack

The served record is written from record rows by a worker and stored in four tables:

- `record_snapshot` (`tenant_id`, `version`, `source_sha`, `generated_at`, `json`, `created_at`), `record_state` (current snapshot pointer, version) and `record_refresh` (durable outbox) — `0126_record_snapshot.sql`.
- `record_page` (`tenant_id`, `version`, `path`, `content bytea`, `sha256`, `created_at`) — `0133_record_page.sql`. The path is `docs/standards/<artefact-id>.html`.

The worker (`crates/store/src/record.rs::run_once`, generator `apps/server/src/record_worker.rs`) claims a refresh, runs `conveyor snapshot` and `publish-record.py`, inserts the snapshot and all pages in one transaction, then prunes old snapshots keeping the newest two and moves the pointer. The live API routes read `record_snapshot` and `record_page` (`crates/api/src/record.rs`, `crates/api/src/design.rs`); output pages `/design/docs/output-<uuid>.html` are rendered live from `document` rows (`crates/pack/src/live.rs`). The static design pack (`docs/design/data/*.json` and `docs/design/docs/output-*.html`) is a generated build product; only `docs/design/data/actions.json` is tracked in git. `docs/design/data/coverage.json` is a gitignored build output verified by `python3 scripts/build-coverage.py --check`, not a missing committed snapshot. The publish scripts are `docs/design/scripts/publish-data.sh` (live half, read-only DB), `publish-standards.sh` (committed-pack half) and `scripts/ci/build-design-pack*.sh` (source-derived half).

Provenance at the boundary is **indirect**:

- **Output page → document row**: the page path carries the `document.id`; `outputs.js` and the page carry `provenance` fields (hash = `document.content_hash`, version, status, commit, gate) and the register carries `hash`; the live route renders from the `document` row directly. This is a stable id + hash reference, not a DB foreign key.
- **Record page → record rows/documents**: `record_page` has no `document_id`, no `record_snapshot_id` FK and no per-page `source_sha`; the link is `(version, path, sha256)` ↔ the `record_snapshot.json` artefact entry (`artefact.document.path`, `artefact.document.sha256`) ↔ `artefact.sources[kind=documents].items[].id` (`scripts/generate-standards.py`). `record_snapshot.source_sha` is the git commit the snapshot was produced from, not a row-level link.

### 2.6 Execution surfaces outside the record

The record holds **pinned references**, never copies (SPEC_V2 §10.1; D38, D41):

- GitHub repositories: `repository` (`provider`, `url`, `default_branch`, `installation_ref`, `credential_secret_id`) and `project_repository` (`0013_documents.sql:45-104`).
- Delivery units: `development_project` (not `delivery` — `delivery` in `0005_control_plane.sql` is outbound communications fan-out) carries `repo`, `lane`, `issue_ref` as loose text (`0068_development_project.sql`, `0077_development_issue_ref.sql`); `development_step` and `development_closure` carry branch, PR URL, CI run id, merge SHA, deployed digest and live-check JSON as evidence (`0068_development_project.sql:96-153`).
- Kubernetes and the coding fleet: `runner_run` (image, namespace, job name, status) and `runner_artefact` (object key, hash, bytes) for jobs; `tool_call` with `tool_id` FK, toolkit key/version, binding id, input hash, status, latency, cost; `tool_binding.meta.namespace` for the ops toolkit. Busy cards may carry `meta.issue`/`unit_key`/`origin` (intake).
- `app_licence.raw` is an explicitly synced licence snapshot (a recorded exception to pinned references).

### 2.7 Ledgers and outbox

| Table | Migration | Shape (catalogue) | Writer |
|---|---|---|---|
| `event` (outbox) | `0001_platform.sql:98` | mutable (has `updated_at`); topic, type, aggregate, payload, correlation, causation | `crates/store/src/outbox.rs` |
| `audit_event` | `0001_platform.sql:167` | mutable (has `updated_at`), comment says append-only by grant | `crates/store/src/audit.rs` |
| `action_invocation` | `0001_platform.sql:188` | mutable (has `updated_at`); actor, action, input hash, outcome, trace id | `crates/store/src/actions.rs` |
| `approval_decision` | `0002_domain.sql:231` | append-only; approval, approver, decision, via | `crates/store/src/approval.rs` |
| `trace_link` | `0002_domain.sql:303` | append-only; polymorphic from/to type+id, five kinds | `crates/store/src/trace_link.rs` |
| `revision` | `0002_domain.sql:341` | append-only; entity type/id, seq, content hash | `crates/store/src/governance.rs` |
| `inference_call` | `0024_s16_inference_audit.sql:10` | append-only; run/step/turn, prompt ref/version/sha256, model, tokens, latency, outcome | `crates/store/src/inference.rs` |
| `eval_trace` | `0026_s19_eval.sql:241` | append-only; eval run, case, rep, turns, sha256 | `crates/store/src/eval/traces.rs` |
| `decision` | `0040_organisation.sql:290` | mutable; kind, question, input hash, probabilities, policy, outcome | `crates/store/src/ladder.rs` |
| `runner_run` / `runner_artefact` | `0041_runner.sql:21,67` | append-only | `crates/store/src/runner.rs` |
| `card_ledger` | `0053_card_ledger.sql:19` | append-only; card, kind, body, source, verdict | `crates/store/src/ledger.rs` |
| `tool_call` | `0055_tool_platform.sql:143` | append-only; run/step/card, tool id, toolkit version, status, cost | `crates/store/src/tool.rs` |
| `knowledge_retrieval` | `0104_knowledge_retrieval_ledger.sql:11` | append-only; capability, packs, hits, degraded, run id | `crates/store/src/metrics.rs` |
| `gate_refusal` | `0105_gate_refusal_ledger.sql:12` | append-only; gate, action, reason | `crates/store/src/metrics.rs` |
| `schedule` | `0001_platform.sql:146` | mutable; kind, cron, payload, next run | `crates/store/src/schedule.rs` |
| `idempotency_key` | `0001_platform.sql:207` | mutable; scope, key, request hash, response | `crates/store/src/idempotency.rs` |

References are mixed, and migration `0251_lineage_gap_closure.sql` closed the recorded gap (`loose_ledger_references` in `docs/design/architecture/data-lineage-gaps.json`): `decision`, `tool_call`, `runner_*`, `approval_decision`, `card_ledger`, `eval_trace.eval_run_id` (`eval_trace_eval_run_fk`) and `knowledge_retrieval.run_id` (`knowledge_retrieval_run_fk`) carry typed tenant-composite foreign keys; typed check constraints validate `event.aggregate_type`, `audit_event.resource_type`/`resource_id` pairing, `action_invocation.trace_id`, `runner_artefact.object_key`, `document.external_ref` and `development_closure`'s pinned reference columns. The remaining polymorphic or externally owned references — `event.aggregate_id`, `audit_event.resource_id`, `action_invocation.trace_id`, `inference_call.run_id`, `trace_link` and `revision` entity refs, `runner_artefact.object_key`, `document.external_ref`, `knowledge_retrieval.capability_id` and `development_*` evidence — carry no foreign key by design and are validated and resolved at read time by the typed reference registry in `crates/store/src/lineage.rs`; the served `data.lineage_query` (`crates/actions/src/data/mod.rs`) reads them, so provenance joins are not hand-written.

## 3. Target full-scope data architecture

The target adds **no second store**: it makes the existing stores catalogued, governed and queryable, and it adds governance, lineage, master-data and metadata as rows and read models over what is already recorded. The data-management capabilities are ordered by [`data-maturity-roadmap.md`](data-maturity-roadmap.md).

### 3.1 Principles (AP-27…AP-33; extends AP-21…AP-26 of the Phase C document)

- **AP-27 — Metadata is data, generated and annotated.** The catalogue derives the physical facts from the migrations and authors only what SQL cannot say. A field is described before it can be used: a column with no definition, owner and classification is a gate failure, not an omission.
- **AP-28 — Lineage is a derived read model, not a second history.** Lineage edges are computed from recorded ledgers, stored references, hashes and declared schema/model links. The record does not add a write path only to please a lineage graph.
- **AP-29 — Governance is rows.** Owner, steward, classification, retention class, quality rule and threshold are rows or catalogue fields with an evidence gate. Measures are computed at read time from rows (D37), never stored as opinions.
- **AP-30 — Master data once.** Every master fact has one canonical key and one system of record. A cross-system identity is a pinned crosswalk entry; the record never copies another system's row to resolve identity.
- **AP-31 — Lifecycle is declared and verified.** Append-only facts, mutable aggregates, soft-delete rows and retention classes are declared; the catalogue check verifies the declaration against the columns; retention is a policy with an enforcing test, not a constant in a prune function.
- **AP-32 — Dissemination is evidenced.** Every served page or published output carries a recorded reference (id, hash, version) to the document rows and record rows it was produced from.
- **AP-33 — External stores are in the inventory.** Every persistent store is named with its owner, boundary, retention class and access path. A persistent store that appears in no inventory is drift.

### 3.2 Domain map and ownership registry

| Domain | System of record | Consumer | Integration seam | Master entities | Roadmap |
|---|---|---|---|---|---|
| Tenancy, identity, permissions | conveyor record DB | humans, agent front end | `/api`, `/mcp`, sessions | `tenant`, `app_user`, `membership` | metadata H0, governance H1 |
| Programme, portfolio, delivery | conveyor record DB | humans, agent front end | actions, served record | `portfolio`, `programme`, `project`, `development_project` | metadata H0, master data H2 |
| Work, runs, decisions, approvals | conveyor record DB | humans, workers | actions, outbox `event` | `card`, `run`, `approval`, `decision` | lineage H1 |
| Architecture, governance artefacts | conveyor record DB | humans, agent front end | actions, served record pages | `architecture_artifact`, `governed_asset`, `model` | lineage H1, metadata H0 |
| Documents and bytes | conveyor `document` + MinIO | all surfaces | storage adapter (`tenant/<id>/` prefix, hash) | `document` | metadata H0, lineage H1, governance H1 |
| Domain knowledge | strata (`strata_rag`/`strata_ingest`) | conveyor jobs | `knowledge.query`, `ingest.*` (pinned packs/leaves) | `capability_knowledge`, `procedure`/`process.knowledge_pack_ref` | master data H2, governance H1 |
| Model calls | inference router; record `inference_call` ledger | conveyor jobs | router HTTP; ledger rows | `prompt`, `tenant_inference_endpoint`, `laya_inference_config` | lineage H1, governance H1 |
| Licensing and charging | licensing service; record `app_licence` snapshot | conveyor | licence sync client | `app_licence`, `tenant` | master data H2 |
| Research and scientific evidence | research / scientific service DBs | conveyor jobs | external actions/toolkits | — (pinned references) | inventories H0/H1 |
| Tool execution, coding, cluster | tool backends, cluster, coding fleet | conveyor broker | `tool_call`, `tool_binding`, `runner_run` | `tool`, `toolkit`, `tool_binding`, `repository` | lineage H1, master data H2 |
| Served record and design pack | record snapshot tables; generated pack | public site, console | `record_snapshot`, `record_page`, live routes | standards artefacts | lineage H1, integration H3 |

### 3.3 Storage classes and lifecycle

| Class | Examples | Shape | Retention rule (target) | Enforced by |
|---|---|---|---|---|
| Record — mutable aggregate | `project`, `card`, `programme`, `tool_binding` | `updated_at` + `version`, `If-Match` | current state retained; history where a `revision`/ledger exists | catalogue lifecycle + governance policy (H1) |
| Record — append-only fact | `card_ledger`, `approval_decision`, `tool_call`, `inference_call`, `event` | insert only | retained as evidence; class declared and checked | lifecycle check in `check-data-architecture.py` (H0) |
| History | `revision`, `model_revision` | append-only per entity | policy per entity type | governance policy (H1) |
| Served snapshot and pages | `record_snapshot` (newest two), `record_page` (all versions) | derived | declared retention with evidence | governance policy (H1) + record worker tests |
| Object bytes | MinIO `tenant/<id>/…` | content-hashed, SSE, capped | declared retention per object class; deletion via document purge | governance policy (H1) + storage tests |
| Knowledge | strata stores/leaves/packs | external | pack/leaf owner is strata; conveyor pins version | ownership contract + crosswalk (H2) |
| External service DBs | research, licensing, router, scientific | external | per-service policy published in the inventory | inventory + owners (H0/H1) |
| Execution references | GitHub, k8s, CI refs | pinned text/JSON | as long as the record row lives | lineage read model (H1) |

### 3.4 Metadata architecture

Six layers, one owner (the data catalogue) and one drift gate:

1. **Physical schema** — `migrations/*.sql`, derived by replay (`scripts/check-data-architecture.py`).
2. **Table catalogue** — `data-entities.json` v2: table, context, created_in, tenancy, declared lifecycle and retention class, definition, glossary term, owner, classification, core, notes, FK relationships and derived columns (existing).
3. **Column dictionary and glossary (H0)** — `data-entities/v2` adds per-column type, nullability, default, derived constraints, a business definition and a glossary term; a glossary term carries definition, owner and steward. Generation stays from migrations; definitions are authored and preserved across `--write`.
4. **Governance annotations (H1)** — owner, steward, classification, retention class and quality rule references per table/column, stored as rows with an approval record; the catalogue shows the resolved view.
5. **Lineage graph (H1)** — recorded and declared edges (see §3.5).
6. **Data maturity read model (H3)** — dimensions × levels computed at read time from the catalogue, governance rows, lineage completeness and quality measures.

### 3.5 Lineage architecture

**Nodes:** external intake (document, URL, procedure ingest, tool backend), `action_invocation`, `run`/`run_step`, ledger rows (`tool_call`, `inference_call`, `eval_trace`, `knowledge_retrieval`, `audit_event`), record rows (typed FKs and loose refs), `event`, `revision`, `trace_link`, `record_snapshot`, `record_page`/output page, `document`, MinIO object, strata pack/store/document, GitHub/CI/K8s reference.

**Edges:** *recorded* edges come from ledgers and stored references (ids, hashes, versions, object keys, pack refs, PR/commit/CI fields); *declared* edges come from the catalogue's foreign keys and the models/contracts (models' traceability, architecture artefact links). A lineage query returns the path between a subject (row id, document id, output page, strata pack) and its ancestors/descendants with the edge evidence (table, column, value) and names any gap where the chain breaks.

**Recorded lineage gaps (`docs/design/architecture/data-lineage-gaps.json`, all four closed 2026-12-22):** record page → document and output page → source rows resolve through recorded JSON pointers and document content hashes (§2.5); loose ledger references are closed by the tenant-composite FKs (`eval_trace_eval_run_fk`, `knowledge_retrieval_run_fk`) and the typed reference registry in `crates/store/src/lineage.rs` (§2.7, §2.6); fetched `leaf_ids` persist in `knowledge_retrieval_leaf`. `data.lineage_query` is served (`crates/actions/src/data/mod.rs`) over those recorded references and hashes and names any gap where the chain breaks; the bounded `trace_links.view` remains a narrower model-level read (rooted at a requirement or run; excludes `inference_call`, `audit_event`, `action_invocation`, `card_ledger`, `knowledge_retrieval`, `decision`, `revision`). Lineage does not claim value-level or column-level lineage across arbitrary transforms until the recorded edges carry the columns.

### 3.6 Master data architecture

Master entities live in the record DB with one canonical key each: `tenant` (slug), `app_user` (global identity), organisation (`industry`/`department`/`position`/`job_catalogue`/`job_release`), programme (`portfolio`/`programme`/`project`, with natural keys `key`/`slug`), capability (`capability`, `job_binding` pinned by `release_hash`), tool (`tool`, `toolkit` versioned), document (`document` + `content_hash`), and the reference vocabularies (`gate_kind`, `catalogue_entry`, `commercial_price`, `dependency_registry`).

The **master entity register (H2)** holds one row per master entity and system of record; the **source-of-truth matrix** is rows, not prose; the **identity crosswalk** maps a record ref `(entity, record_id)` to an external identity `(system, external_id)` — strata pack key/version or store/leaf id, router model/provider refs, licence/tenant ids, GitHub repository/issue/PR/CI run, Kubernetes namespace/job name. Resolution is deterministic and approved: no fuzzy merge without a recorded decision; a crosswalk entry is a pinned reference, never a copied row.

### 3.7 Governance architecture

- **Roles:** a data owner and a data steward per bounded context and per governed domain (platform, tenant), recorded as rows; the data governance body is a `governance_body` row.
- **Classification:** classes `public`, `internal`, `confidential`, `restricted` plus personal-data flags, assigned per table/column; the served record and public pack publication check the class of everything they expose.
- **Retention:** a retention class per table/object/knowledge class with the enforcing deletion or prune path and its evidence; a retention violation is a failing check, not a convention.
- **Quality:** rules (completeness, validity, uniqueness, referential integrity, freshness) attached to table/column; measures computed read time; thresholds versioned like `metric_threshold`; a breach opens a data incident (a `project_register_item` or a dedicated row) and, when systemic, a kata (C1).
- **Assurance:** read-time measures, gates in `scripts/ci/design-pack.sh` and the required `policy` job; the existing `architecture_maturity` (TOGAF nine dimensions 0–5) and `metrics.maturity` (C0–C5 process evidence) remain distinct instruments; data maturity is the roadmap's own read model (H3).

### 3.8 Integration and dissemination

One system of record per fact; exchange by typed action or outbox event, never by joining another service's tables (AP-21, AP-24). External service stores and strata are behind typed actions/tool broker; MinIO under the tenant prefix with hash and cap; the served record/design pack is conveyor's **dissemination view** and must record provenance (§3.5, AP-32). Published outputs and record pages carry a doc id/hash/version and a snapshot version; the public pack is a projection, never a second owner.

### 3.9 Measurement

Every roadmap level is computed from rows: catalogue coverage (columns described / total), governance coverage (owners, classification, retention classes assigned / total), lineage completeness (queryable edges / declared required edges), quality measures against thresholds, and the data maturity level per dimension. No metric is stored as an opinion (D37). Targets and the maturity scale are in [`data-maturity-roadmap.md`](data-maturity-roadmap.md) §2.

### 3.10 Relation to the programme's architecture artefacts and the application

- **ArchiMate.** `docs/design/architecture/data-entities.json` is the ArchiMate `data_entity_catalog`
  and the one owner of the data family (`docs/design/architecture/data-architecture.md` §1.1); the
  capability model (`docs/plans/architecture/capability-model.md`, ArchiMate 3.2) realizes the data
  capability under C-07 Measurement and improvement with C1 and C2; the programme architecture
  (`docs/plans/architecture/programme-architecture.md`) carries the data layer; the canonical and
  generated ERDs are drawn from the catalogue. C2 extends this catalogue rather than adding a
  second.
- **UML.** The catalogue's UML `logical_data` form is derived from the catalogue and not authored
  independently (`data-architecture.md` §1.1); the column dictionary and glossary the roadmap adds
  complete that derived model, and the typed models under `docs/architecture/*/manifest.json` cite
  the catalogue and this review.
- **BPMN.** The delivery-unit process (`bpmn-delivery` and SPEC_V2 §5.6–§5.7) is the process every
  unit follows; the governance procedures the roadmap names (quality remediation, retention
  enforcement, identity-merge approval) are authored as procedure/BPMN drafts behind the human
  review gate, with the lineage read model as their evidence chain.
- **BDD Gherkin.** SPEC_V2 §5.8 and `docs/plans/07-BDD-DELIVERY.md` govern every unit; the four
  roadmap units carry `@verify` Gherkin scenarios (`DATA-META.*`, `DATA-GOV.*`, `DATA-LIN.*`,
  `DATA-MDM.*`) and the application-surface unit carries `DATA-APP.*` with a Playwright spec.
- **The application.** The capability is a feature of the conveyor application, not only rows and
  documents: the Data governance destination in `apps/web` (#2796, C2-D5) renders the Catalogue,
  Governance, Lineage and Master data views from the served `data.*` actions, with empty, error,
  happy and refusal states, a UI-map row and BDD Playwright scenarios.

## 4. Findings register

Every finding is a measured gap against the target, not a runtime defect unless stated, as measured at the 2026-12-15 baseline; the HEAD re-measurement is §1. IDs are stable across the roadmap and the filed issues.

| ID | Severity | Gap | Evidence (measured at `main@cb09be41de`) | Recommendation | Horizon |
|---|---|---|---|---|---|
| `DA-R01` | High | Metadata is table-level only: no columns, definitions, types, owners, classification, retention or glossary. | At the 2026-12-15 baseline `data-entities.json` v1 carried table-level metadata only (notes on 3 tables; 33 `COMMENT ON` across 19 migrations); `check-data-architecture.py` replayed tables/RLS/FKs only. | Extend the catalogue (`data-entities/v2`) with column dictionary, glossary, annotations and a drift gate that refuses an undescribed column (U1). | H0 |
| `DA-R02` | High | Lineage is prose only; the one cross-ledger read is bounded and excludes most evidence tables. | `data-architecture.md` §8 (lines 234–241) names ledgers, no read model; `trace_links.view` roots at one requirement/run (cards → runs → steps → artefacts → evidence, capped) and excludes `inference_call`, `audit_event`, `action_invocation`, `card_ledger`, `knowledge_retrieval`, `decision`, `revision`; no `data.*`/`lineage.*`/`metadata.*` action family; `models.traceability*` and `architecture.artifacts_links` are model/artefact traceability. | Build an end-to-end lineage read model and provenance query over the ledgers, refs and hashes; name every gap it cannot close (U3). | H1 |
| `DA-R03` | High | Data governance is absent: no owners/stewards, classification, data quality rules, data policy, access review or retention policy rows. | Zero schema/action hits for data owner/steward/classification/PII/quality rule/data incident/access review; retention is constants and worker jobs (`crates/store/src/prune.rs`, `apps/server/src/worker.rs`); `architecture_maturity` is TOGAF 9 dimensions (`0054_architecture.sql:309`) and `metrics.maturity` is C0–C5 over nine approval/run/benefit metrics (`0059_metrics.sql:16`) — neither is data maturity. | Add governance rows, actions and gates: ownership, classification, retention classes, quality rules/measures, incidents (U2). | H1 |
| `DA-R04` | High | No master-data register or cross-system identity crosswalk; no golden-record/dedupe rules. | No glossary, master hub, crosswalk, golden record or party master in schema or actions (only a retired historical `tenant_id_crosswalk` note in `docs/plans/02-DATA-ARCHITECTURE.md:2069`); `catalogue_entry` is an 11-kind vocabulary (`0002_domain.sql:322`) plus global `gate_kind`, `commercial_price`, `dependency_registry`; external ids are ad hoc columns (`tenant.slug`, `app_user.oidc_subject`, `document.external_ref`, `job_binding.release_hash`, `development_project.issue_ref`, `runner_run.namespace/job_name`). | Define the master entity register, source-of-truth matrix and identity crosswalk with a no-copy gate (U4). | H2 |
| `DA-R05` | Medium | The full scope outside the record DB is uncatalogued or partially inventoried. | `data-architecture.md` §11 (lines 500–506) names only four `apps/*` stores; measured 4 app stores · 24 migration files · 88 `CREATE TABLE` statements; strata rows are in no catalogue (only the pins/ledgers of §2.3); MinIO objects are referenced only by `document.object_key/content_hash` and `runner_artefact.object_key/sha256`; the served record and design pack are described only in code/gateways. | Add the external-store inventory to the catalogue and governance (owners, boundary, retention class, access); fold strata/MinIO/served-record into metadata H0 and governance H1. | H0/H1 |
| `DA-R06` | Medium | Programme and architecture docs misstate the measured record. | `current-state.md:215-218` says 171 migration files and live table count `to measure` (at the 2026-12-15 baseline: 183 migrations; re-measured at HEAD `6b56c67aa7`: 269 migrations, 368 tables); `data-architecture.md:199` says "Five tables are deliberately global" while `tenancy_allowlist` names 13; `architecture.js:1993` says "179-table catalogue"; `data-architecture.md:516` names a `delivery-governance` job that is now a step in job `policy`; measured action/prefix counts in `current-state.md`/`future-state.md`/`plateau-plan.md` lag at the 2026-12-15 review baseline (925/182 vs 956/188; re-measured at HEAD `6b56c67aa7`: 1382 actions / 221 prefixes). | Correct the data-domain counts and links in this unit (U0); re-measure the remaining programme counts under the programme docs owner. | H0 |
| `DA-R07` | Medium | Programme/project-management data documentation has no data-management target, and the maturity track holds only the configuration loop. | `future-state.md` §4 lists target aggregate groups and G-07/G-08 only; `programme-architecture.md` §6 covers ownership and proposed aggregates only; `plateau-plan.md` §4.5 maturity track = C1; `docs/plans/maturity/` holds `C1-measurement-and-improvement.md` (CMMI-5 loop over roles/jobs/processes/procedures/prompts/tools) only; no data maturity dimension in the programme metrics. | Add the target data-management capabilities to the programme docs and publish the data maturity roadmap with the four units (U0). | H0 |
| `DA-R08` | Medium | Lifecycle classes are a column-name heuristic and disagree with append-only intent; retention is per-module code, not policy. | At the 2026-12-15 baseline `lifecycle_for` (`scripts/check-data-architecture.py:408-415`) derived from `deleted_at`/`updated_at`/`created_at` (171 mutable / 60 append-only / 8 mutable / 0 soft-delete; at HEAD `6b56c67aa7` the declared classes are 250 mutable / 109 append-only / 9 configuration / 0 soft-delete); `event`, `audit_event` and `action_invocation` carry `updated_at` and are catalogued "mutable (updated in place)" while their comments declare append-only/evidence; `--check` does not compare stored lifecycle to the derived flags; retention = prune constants (`crates/store/src/prune.rs`) and snapshot-n=2 (`crates/store/src/record.rs`). | Make lifecycle a declared class verified by the catalogue gate (U1); add retention classes, enforcing tests and evidence (U2). | H0/H1 |
| `DA-R09` | Medium | Served-record provenance is indirect and partly out-of-band files. | `record_page` stores `(tenant, version, path, content, sha256)` with no FK to `record_snapshot`/`document` (`0133_record_page.sql:11-28`); path is `docs/standards/<artefact-id>.html`; mapping runs through `record_snapshot.json` artefact document path/sha and `sources[kind=documents].items[].id` (`scripts/generate-standards.py:1883-1905,3148-3154`); output pages map by `document.id` filename + provenance hash (`crates/pack/src/outputs.rs:84-104,318-379`); record snapshot `source_sha` is a git commit, not rows. | Record a per-page provenance link (doc/page/snapshot/source rows) and expose it through the lineage read model (U3, with U1's identifiers). | H1 |
| `DA-R10` | Medium | No data-quality measurement or data-incident route. | `quality.score` is governed-asset document quality (`crates/actions/src/governance/quality.rs:60`, `0007_requirements.sql:86`), not data quality; design-pack checks are structural (catalogue drift, links); no data-quality rules, measures, thresholds or data-incident register (`project_register_item` covers programme risk/issue). | Add data-quality rules, read-time measures, versioned thresholds and a data-incident route (U2); measure them in the maturity read model (H3). | H1 |

## 5. Recommendations and the roadmap

The findings are ordered into four horizons in [`data-maturity-roadmap.md`](data-maturity-roadmap.md). Each horizon's deliverables map to one filed unit:

| Horizon | Deliverable | Findings | Issue |
|---|---|---|---|
| H0 | Metadata management: catalogue v2, column dictionary, glossary, annotations fields, lifecycle declaration check | `DA-R01`, `DA-R05` (inventory), `DA-R08` (class) | U1 |
| H1 | Data governance rows and gates: ownership, classification, retention, quality, incidents | `DA-R03`, `DA-R08` (retention), `DA-R10` | U2 |
| H1 | Data lineage read model and provenance query | `DA-R02`, `DA-R09` | U3 |
| H2 | Master data register, source-of-truth matrix, identity crosswalk | `DA-R04`, `DA-R05` (crosswalk) | U4 |
| H3 | Data maturity read model and standing measured loop | `DA-R06`, `DA-R07` (measurement) | owner decision (see §7) |

U1 lands first; U2 consumes the catalogue fields U1 adds; U3 and U4 are related to U1 and U2 but file-disjoint. Each issue carries its own BDD acceptance and `Verify:` route. The review itself is delivered with the programme-doc corrections and four diagrams; no runtime change is made here.

## 6. Corrections applied to the programme documents

In this unit (U0):

- `docs/plans/architecture/current-state.md` §4: the measured footprint was corrected at the baseline (re-measured at HEAD `6b56c67aa7`: 269 migration files, 368 tables, 13 contexts, 28 core, 13 global allowlist, 355 force RLS; merged lane tree 2027-01-02: 336 migration files, 424 tables, 5324 columns, 13 contexts, 28 core, 13 global allowlist, 411 force RLS) and the full-scope inventory (§2.2–§2.6) is added with the review linked.
- `docs/plans/architecture/future-state.md` §4: the target data domain adds the governance, lineage, master-data and metadata layers and links this review and the roadmap.
- `docs/plans/architecture/programme-architecture.md` §6: the data layer states the full-scope ownership, the seven data principles and the data-management capabilities.
- `docs/design/architecture/data-architecture.md` §8, §11, §12: links to this review and the roadmap; §8 names the bounded ledger joins and the roadmap; §11 names strata, MinIO and the served record; the tenancy paragraph names all thirteen global tables.
- the studio bundle measured here as docs/design/architecture.js was archived to `archive/ci-theatre/docs/design/architecture.js` in #4366; the canonical ERD (`docs/design/architecture/diagrams/er-canonical.mmd`) is regenerated from the catalogue, and the four diagrams remain registered in `docs/design/architecture/`.
- `docs/plans/00-INDEX.md`: entry for this review and the roadmap.
- `scripts/ci/tests/data_architecture_review.sh` and its line in `scripts/ci/design-pack.sh`: the static gate for this review, the roadmap, the four diagrams and the corrected documents.

Remaining doc drift recorded as `DA-R06` (action/prefix counts and the `delivery-governance` step name in `data-architecture.md` §12) is left to the next programme-docs unit rather than silently changed here.

## 7. Open questions and what this review does not claim

- **Recorded decision (owner, 2026-12-15).** The owner approved registering the standing project row; C2 — Data governance and management is registered in the maturity track at tranche 15 by #2787 (SPEC_V2 §12 C2, D87), with its plan `docs/plans/maturity/C2-data-governance-and-management.md` and inception set `docs/plans/inception/C2/`. The four units (#2781–#2784) carry the `C2` label; they were filed under `T9` when this review was authored and are now C2's units.
- **Not claimed.** No count here is a live database count: the record catalogue is derived from the migrations (the live schema was not queried for this review). No runtime defect is claimed beyond what the evidence names; `to measure` items (for example live row volumes, table sizes, per-tenant growth) are left open. No CMMI or DAMA appraisal is claimed. No migration, seed, action or live publish is part of this unit.
