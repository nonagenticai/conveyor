#![forbid(unsafe_code)]

//! The only crate that speaks SQL (CONTRACT §1).
//!
//! Tenant scoping comes in two shapes, and the shape is visible in the signature:
//!
//! - **pool-first**: the function takes `&PgPool` and a [`TenantId`], and opens its own
//!   transaction with [`begin_scoped`] ([`jobs`], [`prune`], [`outbox::replay`],
//!   [`schedule`], [`licence`]). It commits before returning.
//! - **`_tx`**: the function takes an open `&mut PgConnection`, which the caller has already
//!   scoped with [`begin_scoped`] (or [`set_tenant`]), plus the [`TenantId`] it binds
//!   explicitly. The write and its outbox event therefore share the caller's transaction
//!   (CONTRACT §7) — the S03 domain modules are all this shape.
//!
//! Two reads are deliberately unscoped and say so in their own module docs: [`tenants`]
//! (`tenant` has no `tenant_id` and no RLS) and [`identity::resolve_identity`] (`app_user`
//! is global; the membership read runs under the SELECT-only `membership_self_read` policy).
//!
//! Every write that names a parent id resolves it in the caller's scope first — see
//! [`parent`]. A single-column FK does not enforce tenancy (CONTRACT §2).
//!
//! Queries are runtime-checked (`sqlx::query` / `query_as` with binds). The compile-time
//! `query!` macros need a live database (or an offline cache) at build time and are not
//! used anywhere in this workspace.
//!
//! Modules: [`outbox`] (event + doorbell), [`bus`] (the relay's unpublished-page cursor),
//! [`listen`] (the dedicated LISTEN connection), [`jobs`] (claim/fence/reclaim), [`schedule`] (cron → jobs under the advisory lock),
//! [`prune`] (retention, per tenant), [`audit`] (append-only), [`idempotency`] (POST replay),
//! [`licence`] (`app_licence`), [`tenants`] (the unscoped enumeration the worker needs),
//! [`seed`] (the `migrate --dev-seed` fixtures), [`parent`] (tenant-scoped parent resolution).
//!
//! S03 adds the domain query modules: [`project`], [`board`], [`list`], [`card`], [`run`],
//! [`approval`], [`governance`], [`catalogue`], [`revision`], [`andon`].
//!
//! S05a adds [`position`] (exact midpoints, appends and the board advisory lock) and the
//! board satellites: [`comment`], [`task`] (checklists and items), [`custom_field`] (fields
//! and their per-card values) and [`label`] (labels and the `card_label` join).
//!
//! S06 adds [`channel`] (bindings and per-user preferences) and [`delivery`] (messages, the
//! per-recipient deliveries and the drainer's claim/mark path).
//!
//! S07 adds [`project_request`] (the CP→conveyor intake), [`quality`] (the append-only score
//! history and the rubric's trigram read), [`trace_link`] (the single writer of the
//! polymorphic trace edge) and [`search`] (the three ranked arms, in one statement).
//!
//! S08 Part A adds [`portfolio`] (the four portfolio registers) and [`toc`] (the TOC tree over
//! S07's `outline` / `outline_node`). Both ship as skeletons in wave A and hold no items yet.
//!
//! S19 adds [`eval`] — the instrument's store: the eval and its versions, the recomputed
//! instrument digest and the one-shot split lock, the write-only answer key ([`eval::cases`]),
//! the metrics ([`eval::metrics`]) and the driver's two writes ([`eval::results`]). The two
//! sign-off gates are ordinary `approval` rows carrying `eval_id`, so [`approval`] changes by one
//! nullable column and the readiness predicate lives in [`eval::evals`].

// The shared integration-test harness (`apps/server/tests/common/mod.rs`, included by path in
// the `record_page` unit test) names this crate by its public name. Production builds never
// need the alias; test builds do, because a unit test is compiled INSIDE the crate.
#[cfg(test)]
extern crate self as conveyor_store;

pub mod actions;
pub mod andon;
// #1822 U4: timecoded annotations on run stages.
pub mod annotations;
// W2V gap U6 (#1992): the app-review persistence — a captured screen bound to one document and
// the running → complete review that scores it.
pub mod app_review;
pub mod approval;
pub mod async_invocation;
// #4720: approval evidence in a public pack follows the origin of its card.
pub(crate) mod public_approval_meta;
// #4720: a replaced row keeps its links and no text.
pub mod public_replaced;
// #4720: what the public projection left out, in numbers.
pub mod public_report;
// T9 (SPEC_V2 §8.1, §10.3, D63): the TOGAF ADM store — the artefact repository, the tailored
// profile, the board, the four contract kinds, the phase gate, compliance and assessments.
pub mod architecture;
// #282: the tenant's decision about how one destructive action is gated — whether it needs an
// approval at all, and whether its requester may decide it. A missing row is the strict default.
pub mod approval_policy;
pub mod audit;
// T17 (#87, SPEC_V2 §5.7): the authoring intake, draft, review and publish lifecycle.
pub mod authoring;
/// #3356 P2: retire an authoring asset with in-use checks and secret teardown.
pub mod authoring_retire;
pub mod benchmark;
// R09 (#1979): the typed blog evidence ledger — claims, artefacts, open questions, beat-to-claim
// article evidence and the review record over the five tables 0167 creates.
pub mod blog_evidence;
pub mod board;
// S13/CONTRACT §7: the bus cursor — the unpublished `event` rows and the mark that records a
// publication. The relay in `apps/server` is its only caller.
pub mod autonomy;
pub mod bus;
pub mod capability;
// conveyor#3147 (C-U1): the `capabilities.portfolio` read model — delivery aggregated by C-ID.
pub mod capability_portfolio;
// conveyor#2719 (AS-31): marketing campaign and lead-intake rows.
pub mod campaign;
// Session 23 (2026-12-22 local build-out): campaign-programme budget and crossing approval.
pub mod campaign_budget;
// conveyor#3160 (C-U5): the read queries behind `benefits.trace` — trace edges, model graph,
// benefit_link text-ref resolution and realising campaigns.
pub mod benefit_trace;
pub mod capability_domain;
pub mod card;
pub mod catalogue;
pub mod channel;
pub mod closure_review;
pub mod coach;
pub mod halt;
// The derived programme hierarchy (tranche → project → work package), published as
// `msp.hierarchy` in every snapshot.
pub mod hierarchy;
// T20 U4 (#1169, SPEC_V2 §4.7, §10.3): the collaboration layer — structured requests, the
// card/approval-anchored threads and the seat-addressed notes over S06's `message`.
pub mod collaboration;
pub mod comment;
// conveyor#2671: the run's compiled context manifest (Explain context).
pub mod context_manifest;
pub mod copilot;
// T13 (#2359 P8): refusal counting and quarantine for a sealed credential alias.
pub mod credential_health;
// #2983: the governance & compliance domain store — obligations, controls, assessments,
// findings/CAPA, exceptions and the policy-review metadata read model.
pub mod compliance;
pub mod custom_field;
pub mod data_governance;
// conveyor#2782 (C2 H1-D2): data quality rules, versioned thresholds, read-time measures and
// data incidents — no stored metric table (D37).
pub mod data_quality;
pub mod delivery;
pub mod document;
pub mod eval;
pub mod feedback;
pub mod governance;
// SPEC_V2 §5.8 (D69, conveyor#935): the work-package spec — the card's story, Gherkin feature
// and INVEST DoR, and the scope predicate that says which cards are work packages.
pub mod work_package_spec;
// ADR 0043 (conveyor#3835): the record-side lineage helpers — typed WBS dependency edges (the
// work-package `needs` graph), the synced GitHub pull-request facts the acceptance binding reads,
// and the programme-definition governance jobs.
pub mod work_package_lineage;
// conveyor#1112: the derived delivery progress (work.progress) — one read model from the card
// to the portfolio, published in the snapshot for every client.
pub mod progress;
// T20 U1 (#1130, SPEC_V2 §4.7): the position graph, the chain-of-command ancestry and the
// seat's authority and delegation rows.
pub mod positions;
// T20 U3 (#1141, SPEC_V2 §4.7 D72): the RACI assignment surface — one accountable and at least
// one responsible seat per subject, and no holder as both.
pub mod raci;
// #1595 P9 (SAFe 6.0, SPEC_V2 §8.2 D79): the architectural runway — non-functional requirements
// scoped to exactly one programme, project or enabler feature.
pub mod runway;
// #450: the host registry read — the inventory of hosts the conveyor may reach (§10.4.1).
pub mod host;
pub mod idempotency;
pub mod identity;
pub mod interaction;
// S16: the inference ledger — the engine's write, the keyset list and the usage aggregate.
pub mod inference;
pub mod invite;
// #526 (SPEC_V2 §6.7, ledger v1-w1b-5): the tenant's meta-role × action authority matrix and
// the run-bound resolver — the binding narrows, the tenant row decides, an absent row is the
// compiled §6.7 cell.
pub mod job_authority;
pub mod jobs;

// T5 (SPEC_V2 §6.3, §9.3–§9.4; issue #77): the kata record, its six Gets and the held-out
// measurement.
pub mod kata;
// T8 (SPEC_V2 §7.6, §10.3, §10.4, §12 T8, D36; issue #79): the lesson lifecycle — independent
// evidence, a person's review and promotion to a governed-asset source draft.
pub mod lead_handover;
pub mod lesson;
// conveyor#2784 (C2/H2): the master entity register, source-of-truth matrix and identity crosswalk.
pub mod master_data;
// T6 (SPEC_V2 §5.4, §6.4, §9.1, §9.3; issue #80): the development charter, its immutable step
// evidence and the closure record.
pub mod development;
// conveyor#4717: who may decide a development project's gates, and what proves its checks.
pub mod development_gate;
// T6 (conveyor#3177): the GitHub channel's tenant-scoped fact rows — issues, branches, pull
// requests, check runs, merges and their append-only history.
pub mod github_channel;

pub mod label;
// T2 (SPEC_V2 §7): the decision ladder's policies, refinements, laya configs and decisions.
pub mod ladder;
// #295 / ADR 0008: the per-card append-only claim/fact ledger — INSERT and SELECT only.
pub mod ledger;
// H1-D3 (conveyor#2783): the end-to-end lineage read model and provenance query.
pub mod licence;
pub mod lineage;
pub mod list;
pub mod listen;
// S15: work-package memory — the hot rows and the derived digest.
pub mod meetings;
pub mod memory;
// conveyor#2671: the memory-records read model and its add-only exclusion/supersession.
pub mod memory_records;
// T11 (SPEC_V2 §7.5, §11.9; issue #84): the metrics read models, the versioned threshold
// configuration and the reconciliation record — no metric is stored (D37).
/// #3355: the governance ERP register.
pub mod erp;
pub mod metrics;
pub mod migrate;
pub mod model;
// conveyor#3164 (C-U6): read-only binding-completeness queries for the programme model.
pub mod model_binding;
/// conveyor#1820 U2: the tenant music library and the run's one attached audio bed.
pub mod music;
pub mod outbox;
pub mod parent;
pub mod platform;
pub mod pool;
pub mod portfolio;
/// The SAFe portfolio governance instruments (#1595 P5): strategic themes and the
/// value-stream budgets the epic funding guardrail reads.
pub mod portfolio_governance;
/// #3354: deterministic portfolio and catalogue recommendations.
pub mod portfolio_recommend;
/// The SAFe PI commitment half (#1595 P4): PI objectives, ROAM risks and confidence votes,
/// with their cadence's ART and the team-membership check.
pub mod safe_cadence;
/// The SAFe levels above and below the programme (#1595 P2): value streams, teams and the
/// tranche↔team membership.
pub mod safe_levels;
/// The SAFe work-item taxonomy (#1595 P3): business capabilities, epics, features and the
/// story→feature link.
pub mod safe_work_items;
/// SPEC_V2 §7.3: the seeded default decision policies and option sets.
pub mod seed_ladder;
// conveyor#2671: sources, extracted passages and the seven-state transformation chain.
pub mod source;
// T1 (SPEC_V2 §5.1, §5.3–§5.5, §8.3): the plan spine and the MSP rows.
pub mod position;
pub mod process;
pub mod spine;
// The judge/park writes the step executor needs (0033's run_step.judge and the run tree).
pub mod process_judge;
pub mod public_card_text;
// SPEC D29: the default process catalogue — `seed/processes/**`, parsed and applied.
pub mod process_seed;
// SPEC D28 / CONTRACT §21: the procedure (SOP) version family.
pub mod procedure;
// SPEC D30 / CONTRACT §21: the process map — the declarative DAG bound to a project type.
pub mod process_map;
pub mod project;
pub mod project_deliverable;
pub mod project_request;
// #2377 U2: the shared idempotent tenant-provisioning routine (tenant, portfolio, seven default domains,
// starter capabilities, licence entitlement, site slug).
pub mod provisioning;
// The public export lists published capabilities.
pub mod published_capability;
// SPEC_V2 §5.3/§5.4 (#744): the delivery-proof certificate a gate resolves as typed evidence.
pub mod proof;
// SPEC D27: the prompt catalogue — the recipe read by pin, and the facts a compile draws from.
pub mod prompt;
// SPEC D27: the built-in prompt texts, seed material for the catalogue.
pub mod prompts;
// S16: the prompt audit's rows, decisions and cadence helpers.
pub mod prompt_audit;
pub mod prune;
pub mod public_rows;
pub mod quality;
pub mod rbac;
// conveyor#4779: the last good issue list per tenant repository.
pub mod issue_registry;
pub mod repository;
// R1 of the research capability (conveyor#3423): the tenant research profile, its immutable
// versioned definitions and the project pin.
pub mod research_profile;
// R2 of the research capability (conveyor#3423): the bibliographic source record, the
// versioned lockable protocol and the versioned sealable corpus.
pub mod research_corpus;
pub mod research_protocol;
pub mod research_source;
// R3 of the research capability (conveyor#3423): the evidence spine — the hash-pinned evidence
// location, the typed observation, the typed claim with its evidence links and the
// interpretation ceiling (migrations/0249_research_evidence.sql).
pub mod research_claim;
pub mod research_evidence;
pub mod research_observation;
// R4 of the research capability (conveyor#3423): the PRISMA screening kernel — assignments,
// blinded decisions, conflicts and adjudication, computed flow, the auto-exclusion policy and
// score stream, the completion snapshot and the duplicate-cluster port
// (migrations/0250_research_screening.sql).
pub mod research_dedupe;
pub mod research_screening;
// R5 of the research capability (conveyor#3423): the content-addressed analysis specification,
// the append-only analysis run and its manifest (migrations/0251_research_analysis.sql).
pub mod research_analysis;
// R6 of the research capability (conveyor#3423): the prepared output snapshot, the compiled
// hash-pinned documents and the publication gate (migrations/0252_research_output.sql).
pub mod research_output;

// R7 of the research capability (conveyor#3423): the regulatory-model denylist and the
// terminology mapping of a mapping claim (migrations/0253_research_terminology_mapping.sql).
pub mod research_bitemporal;
pub mod research_denylist;
pub mod research_object;
pub mod research_terminology_mapping;
// R8 of the research capability (conveyor#3423): the proposal-only stores of the research tools
// — the search strategy, the extraction proposal and the appraisal draft
// (migrations/0254_research_tools.sql).
pub mod research_tooling;

// R9-A of the research capability (#3423): the strategy_claim consumer link to accepted
// research claims and evidence (migrations/0255_research_consumers.sql).
pub mod retire;
// R9-B of the research capability (#3423): the apps/scientific evidence-review compatibility
// primitives — reviewer queue projection, bulk import + quarantine and the sealed export bundle
// (migrations/0256_research_compat.sql).
pub mod research_compat;
// R13-A of the research capability (#3423): the capability-pack primitive — the built-in pack
// catalogue and the append-only installed-pack rows (migrations/0258_research_packs.sql).
pub mod research_pack;
// R13-B of the research capability (#3423): the search execution record — one append-only run
// per executed search strategy (migrations/0259_research_search_run.sql).
pub mod research_search;
// R15-A of the research capability (#3423): content-rights predicates over the rights
// snapshots recorded on research_source and research_evidence (checked at retrieval, display
// and export).
pub mod research_rights;
// R15-D of the research capability (#3423): the ordinary (non-canonical) legal guideline
// registry (migrations/0262_research_brand_guideline.sql).
pub mod research_guideline;
// R20-L of the research capability (#3423): inter-rater reliability (Cohen's/Fleiss' kappa,
// ICC(1,1), agreement rate) over blinded screening decisions and appraisal drafts.
pub mod research_hash_profile;
pub mod research_reliability;
pub mod strategy_research;
// conveyor#1821 (W2V gap U3): the needs-review queue — a run queued by an explicit request, read
// and dismissed with a recorded reason, and reminded once after 24 hours.
pub mod review;
pub mod revision;
// #1212: the served standards record's version, snapshot and refresh outbox.
pub mod record;
// T0 (SPEC_V2 §4, §10.3): industry, job catalogue, immutable release, binding and the
// `organisation` snapshot section.
pub mod organisation;
pub mod run;
// conveyor#2719 (AS-33): sales lead-to-order transitions.
pub mod run_step_gate;
pub mod runner;
pub mod sales;
// Wave E (2026-12-22 local build-out): sales pipeline, conversational SDR, GTM engine; C1-D1.
pub mod gtm;
pub mod i18n;
pub mod improvements;
pub mod proposals;
pub mod sales_pipeline;
pub mod schedule;
pub mod scope;
pub mod sdr;
pub mod search;
pub mod secret;
pub mod seed;
pub mod sequence;
// Session 23 (2026-12-22 local build-out): artifact_type chart extent validation.
pub mod artifact_type_extent;
// Session 23: pricing quotes/templates/acceptance, campaign performance, discovery, QC read,
// governance derived reads and coverage reads.
pub mod campaign_performance;
pub mod coverage;
pub mod discovery;
pub mod governance_reads;
pub mod pricing;
pub mod qc_read;
// Session 23 (2026-12-22 local build-out): ICP/persona/segment profiling and governed
// strategy artefacts (BMC, operating model, GTM, …).
pub mod icp;
pub mod strategy_artefact;
// conveyor#3209 P2: the provider-slot sync outbox and last-pushed state.
pub mod seed_benchmark;
pub mod seed_organisation;
pub mod seed_programme;
pub mod slot_sync;
// conveyor#2441 P3: the early-access signup queue (0214_signup_approvals.sql).
pub mod signup;
pub mod snapshot;
pub mod test_tenant;
// #1804: the tenant-scoped, versioned storyboard panel board, its per-panel compare-and-swap
// and its byte-exact voice-over lines.
pub mod storyboard;
// S2 2.2: the conversation surface's live-row readers (pointer on the turn, document hydrated
// from the subject's rows at request time).
pub mod surface;
pub mod task;
// #2692: whether one tenant is provisioned and schedulable, separate from the process readiness.
pub mod tenant_readiness;
// T13 (SPEC_V2 §11.8): toolkit/tool/tool_binding resolution and the append-only tool_call ledger.
pub mod tool;
// conveyor#2634 (merqi M7): recorded toolkit probes and the signed drop register.
pub mod tool_retirement;
// #2443 P1: the usage ledger for non-model spend (a tool call or a turn), written in the caller's tx.
pub mod usage;
// T15 (#86, SPEC_V2 §11.3–§11.6, §11.8): the tool authoring drafts, the registered sources and
// the immutable publication the broker's registered-destination dispatch resolves.
pub mod tool_authoring;
// #1725 (M5T): the per-tenant service endpoint registry — one destination per (tenant, service),
// read before the environment default (`None` → `CONVEYOR_EXTERNAL_<SERVICE>_URL` → unconfigured).
pub mod tenant_service_endpoint;
pub mod tenants;
pub mod trace_link;
pub mod tranche_exit;
pub mod validation;
pub mod view;
pub mod webhook;
// conveyor#2607: the worker's liveness heartbeat row, read by `/health/ready`.
pub mod worker_heartbeat;
// S13: the workflow engine's rows — one document, its publish freeze, and the one-published-per-key
// rule the database owns. `run_step`'s trace writes land with the executor.
pub mod workflow;

pub use actions::{
    AuditRow, DepartmentRow, EventRowOut, InvocationRecord, JobRow, MemberRow, RegistryRow,
    ScheduleRowOut, TenantRow, VersionMismatch,
};
pub use andon::{ANDON_SCOPE_KINDS, AndonScope, AndonState, AndonStoreError, AndonTransition};
pub use approval::{
    ApprovalStoreError, NewApproval, expire_due_tx, insert_approval_tx, record_decision_tx,
};
pub use audit::{AuditEntry, AuditError, record};
pub use board::{BoardMemberStoreError, BoardStoreError, NewBoard, NewCardType};
pub use card::{CardStoreError, ClaimGranted, NewCard};
pub use catalogue::{CatalogueStoreError, NewCatalogueEntry};
pub use channel::{
    CHANNEL_KINDS, ChannelBindingRecord, ChannelPreferenceRecord, ChannelStoreError,
    NewChannelBinding,
};
pub use comment::{CommentStoreError, NewComment};
pub use custom_field::{CustomFieldStoreError, NewCustomField};
pub use delivery::{
    DeliveryStoreError, InsertedDelivery, MAX_DELIVERY_BATCH, MessageRecord, NewDelivery,
    NewMessage, RecipientDelivery,
};
// `delivery::DELIVERY_MAX_ATTEMPTS` (S06's channel budget, 5) is deliberately NOT re-exported
// here: `webhook::DELIVERY_MAX_ATTEMPTS` (S05's webhook retry budget, 3) already owns the
// crate-root name, and two budgets under one name is how the wrong one gets used.
pub use governance::{GovernanceStoreError, NewAsset};
pub use idempotency::{Lookup, request_hash};
pub use identity::{Identity, MembershipRow, resolve_identity};
pub use jobs::{Job, claim, claim_batch, enqueue, fail, finish_dead, finish_succeeded};
pub use label::{LabelStoreError, NewLabel};
pub use licence::{LicenceRow, LicenceUpsert};
pub use list::{ListStoreError, NewList};
pub use listen::{EventListen, ListenError, probe_direct};
pub use migrate::{
    MIGRATOR, RUNTIME_GRANTS_SQL, RUNTIME_ROLE, StoreMigrateError, apply_runtime_grants,
    assert_runtime_role, migrate, runtime_migrator,
};
// The model store functions are called through `store::model::`; the import path's
// head-only writer is re-exported here too because it is the SECOND public freeze entry
// point beside `model::publish_model_tx` (S08 Part B2).
pub use model::write_head_revision_tx;
pub use outbox::{
    EventRow, NewEvent, OutboxError, ReplayScope, append, bounds, max_seq_tx, replay,
};
pub use parent::{Parent, ParentError, ensure_optional_parent_tx, ensure_parent_tx};
pub use pool::{ACQUIRE_TIMEOUT, MAX_CONNECTIONS, connect, connect_bounded, connect_lazy, ping};
pub use project::{NewProgramme, NewProject, ProjectStoreError};
pub use revision::RevisionStoreError;
pub use run::{NewRun, RunStoreError};
pub use schedule::{
    CATCH_UP_CAP, CATCH_UP_CATCH_UP, CATCH_UP_SKIP_BACKLOG, Cron, CronError, DEFAULT_SCHEDULES,
    ScheduleRow, default_catch_up_policy, materialise, materialise_all, missing_default_schedules,
    seed_defaults, seed_defaults_for_tenant, seed_defaults_for_tenant_tx, valid_catch_up_policy,
};
pub use scope::{begin_scoped, begin_scoped_read_only, begin_scoped_read_only_for, set_tenant};
pub use search::{
    KEY_EXACT_BONUS, SearchArm, SearchHit, SearchRequest, SearchStoreError, W_RANK, W_TRGM,
    WORD_SIMILARITY_THRESHOLD,
};
pub use seed::{DEV_TENANTS, DEV_USERS, SeedError};
pub use task::{NewTask, NewTaskList, TaskStoreError};
pub use webhook::{
    DELIVER_KIND, DELIVERY_MAX_ATTEMPTS, DeliveryTarget, NewWebhook, WebhookRecord,
    WebhookStoreError, WebhookUpdate,
};

pub use conveyor_domain::TenantId;

use conveyor_domain::Version;

/// A row's `version` is `bigint NOT NULL DEFAULT 1`; the clamp keeps a read total even if a
/// row were hand-edited to 0, which no store path can produce.
pub(crate) fn version_of(raw: i64) -> Version {
    Version::new(raw.max(1) as u64).unwrap_or(Version::INITIAL)
}

#[cfg(any(test, debug_assertions))]
static TEST_LOOPBACK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Open the service-destination loopback hatch for test binaries without an `unsafe` env write.
#[cfg(any(test, debug_assertions))]
pub fn allow_loopback_for_tests() {
    TEST_LOOPBACK.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Whether a test binary asked for the loopback hatch.
pub fn loopback_allowed_for_tests() -> bool {
    #[cfg(any(test, debug_assertions))]
    {
        TEST_LOOPBACK.load(std::sync::atomic::Ordering::SeqCst)
    }
    #[cfg(not(any(test, debug_assertions)))]
    {
        false
    }
}
