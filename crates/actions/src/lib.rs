#![forbid(unsafe_code)]
//! S04 — the action registry: one declaration, four projections.
//!
//! `api → actions → store → domain` (CONTRACT §1). The crate owns [`ActionSpec`], the
//! compile-time [`registry`], the invocation engine, the MCP transport, the OpenAPI fold,
//! the served-spec lock and the external ingest. Nothing here speaks SQL directly; every
//! query lives in `crates/store`.
//!
//! `extern crate self as conveyor_actions` makes the proc macro's absolute paths
//! (`::conveyor_actions::…`) resolve inside the crate that defines them.

extern crate self as conveyor_actions;

pub use conveyor_actions_derive::action;
pub use inventory;
pub use schemars;
pub use serde_json;
pub use sqlx;

pub mod agent_surface;
// ADR 0007 §5: the `analyse.*` family — the analysis library's invocable surface.
pub mod analysis;
// #1822 U4: timecoded annotations on run stages.
pub mod annotations;
// W2V gap U6 (#1992): the app-review capture → critique → report family over app_capture/app_review.
pub mod app_review;
// T9 (SPEC_V2 §8.1, §10.3, §10.4, D63): the TOGAF ADM action family.
pub mod architecture;
// T17 (#87, SPEC_V2 §5.7, §10.4): the tenant asset authoring family.
pub mod authoring;
// #3356 P2: retire an authoring asset with in-use checks and secret teardown.
pub mod authoring_retire;
// S17: the benchmark harness — suites, runs, cases.
pub mod benchmark;
// #1735 P3: the benchmark sandbox tools — read/edit/run_tests in the per-case session, dispatched
// through the detached handler with no invocation transaction held.
pub mod benchmark_sandbox;
// #1721: the blog builtins — the dossier (`blog.dossier_*`, B04), the content contract
// (`blog.manifest_parse`, `blog.vocabulary_load`, `blog.contract_check`, B09) and the review rung
// (`blog.check`, `blog.claim_map`, …, B06/B10); B07 publish/retrieval live in `blog/*` submodules.
pub mod blog;
pub mod board;
// #1714 (B02): commissioning — prove a BACKLOG row unclaimed and start it exactly once.
pub mod blog_commission;
pub mod blog_start;
// #2377 U2: the book campaign's editions, download tokens, assets, follow-up, waitlist and coaching.
pub mod book;
// T13 (SPEC_V2 §11.3): the tool broker — resolve, gate, validate, dispatch and ledger one call.
pub mod broker;
// #1317 (GEMBA-WALK U5): the running image's own build identity.
pub mod build;
// S15: the capability aggregate — `capabilities.*` and `capability_agents.*`.
pub mod capability;
// conveyor#2719 (AS-31): marketing campaign and lead intake.
pub mod campaign;
// Session 23 (2026-12-22 local build-out): campaign-programme spend budget, usage roll-up and
// crossing approval actions (migration 0258).
pub mod campaign_budget;
// conveyor#3160 (C-U5): `benefits.trace` — the motivation-to-benefit trace read.
pub mod benefit_trace;
// S06d: the connector standard — grants, compiled defaults, the machine floor and adapters.
pub mod channel;
// conveyor#4596: `ci.scenario_attestation` — a scenario proven by a test CI ran on main.
pub mod ci_evidence;
pub mod coach;
// #2983: the governance & compliance action family — compliance domain plus governance
// lifecycle extensions over the existing bodies and policy rows.
pub mod compliance;
// T20 U4 (#1169, SPEC_V2 §4.7): the collaboration layer — structured requests, anchored
// message threads and the three computed queues.
pub mod collaboration;
pub mod control;
// CONTENT WP1 (conveyor#2941): the channel-neutral content contract, evidence ledger, corrections
// and benchmark/leaderboard records.
pub mod content;
// conveyor#2568 (owner plan U3): the platform transcript store — external conversation upsert
// and idempotent turn import over the S10 conversation tables.
pub mod conversations;
// conveyor#2784 (C2/H2): the served master-data reads — the register, matrix and identity crosswalk.
pub mod data_master;
// H1-D3 (conveyor#2783): the `data.lineage_query` read model over the record's ledgers.
pub mod data;
// conveyor#2781 (C2 H0): the metadata catalogue and glossary reads — `data.catalog_*` and
// `data.glossary_*` over the embedded `data-entities/v2` catalogue.
pub mod data_governance;
pub mod data_metadata;
// conveyor#2782 (C2 H1-D2): data quality rules, read-time measures and data incidents —
// `data.quality_rule_*` and `data.incident_*`.
pub mod data_quality;
// #161 P3: the deck toolkit — one action rendering the model to .pptx, PDF or PNG.
pub mod deck;
// S5.2 (D92, SPEC_V2 §6.9): the definition-meeting orchestration actions on `project_requests`.
pub mod definition;
// #1976 DS4: `decks.animate` — the detached composer that turns a deck into timed clips and a
// video, one media.produce_video job per slide.
pub mod deck_animate;
// #366: the spreadsheet toolkit — produce a .xlsx from a workbook, read one back.
pub mod artifact_store;
pub mod documents;
// #2377 U3: governed outbound email over the Microsoft 365 sender.
pub mod email;
// #3355: the governance ERP register (parties, contracts, commitments, invoices, payments,
// deliveries).
pub mod erp;
pub mod eval;
pub mod executor;
pub mod feedback;
pub mod fixtures;
pub mod governance;
pub mod handlers;
pub mod sheets;
// Wave E (owner-lifted ruling 26, 2026-12-22, local build-out): GTM engine, sales pipeline,
// conversational SDR and C1-D1 improvement baseline action families.
pub mod gtm;
pub mod improvements;
pub mod sales_pipeline;
pub mod sdr;
// Session 21 (owner-lifted ruling 26, 2026-12-22, local build-out): i18n locale catalogue
// (E.5), proposals/pricing/contracts (E.3) and demand-generation sequences (C2).
pub mod i18n;
pub mod proposals;
pub mod sequence;
// Session 23 (2026-12-22 local build-out): pricing/acceptance, campaign performance + discovery,
// M6 governance reads, M2 run lifecycle and coverage.* read family.
pub mod campaign_performance;
pub mod coverage;
pub mod discovery;
pub mod governance_reads;
pub mod m6_reads;
pub mod pricing;
// Website authoring: `site.plan` folds a canonical snapshot into a deterministic plan before
// `site.publish` renders it; W1 (conveyor#2652) adds the page spec, the site inventory and the
// publish seam into the external shared website harness under `site.page_spec`.
pub mod sales;
pub mod site;
// T14 (#83): the estate import wave, its probe and the zero-use report — the toolkit catalogue
// `tools.call` resolves against.
pub mod toolkits;
// #2443 P1: the usage-ledger drain to the billing shim (the ledger itself is `store::usage`).
pub mod usage;
// S16: the inference-ledger read surface.
pub mod inference;
pub mod ingest;
pub mod integrations;
pub mod invoke;
pub mod invoke_stream;
// #1480: the integration credentials a transport supplies to a compiled handler — the GitHub
// read token the closure receipt resolves against.
pub mod sources;

// T5 (SPEC_V2 §6.3, §9.3–§9.4; issue #77): the kata — six Gets, the pre-registered
// prediction and the held-out measurement, on an ordinary V2 binding.
pub mod kata;
// T8 (SPEC_V2 §7.6, §10.3, §10.4, §12 T8, D36; issue #79): organisational memory — the
// `lessons.*` family, independent evidence, a person's review and promotion to a source draft.
pub mod lead;
pub mod lead_handover;
pub mod lesson;
// T6 (SPEC_V2 §5.4, §6.4, §9.1, §9.3; issue #80): the development project — the charter, the
// immutable step evidence, the review/merge/deploy gates, the earned auto-merge policy and the
// closure record.
pub mod development;

// S15: capability-bound retrieval from strata platform packs.
pub mod knowledge;
pub mod lock;
pub mod mcp;
// #1819 U1: `media.captions` — the ASR host's verbose_json mapped to a shot-local SRT/VTT export.
mod captions;
// #139 P3.1: the media group's toolkit — one action per capability kind, plus the probe.
pub mod media;
// #1802 P4: the narration mux — one ffmpeg job joining a stored video and its narration.
pub mod media_mux;
pub mod produce;
// S15: work-package memory — remember, recall, the record read model and lifecycle, and digest
// rebuild.
pub mod memory;
// T19 (SPEC_V2 §6.8, D66; issue #606): the meetings family — the decision forum's typed record.
pub mod meetings;
// T11 (SPEC_V2 §7.5, §11.9; issue #84): the metrics family — recompute-from-rows reads, the
// versioned threshold configuration and the programme's MSP/governance metrics.
pub mod metrics;
pub mod model;

/// #2416: project-scoped verbatim narration phrases, acting direction, pronunciation
/// proposals and the surgical re-roll.
pub mod narration;
// conveyor#1820 U2: the tenant music library and the run's one attached audio bed.
pub mod music;
pub mod openapi;
// T7 (#170): the cluster operations read family — `ops.k8s_pods|deployments|events|logs|flux_status|
// ci_status`, served by the `conveyor-ops` client.
pub mod ops;
// T0 (SPEC_V2 §4, §10.4): the organisation spine — industries, the job catalogue, immutable
// releases and bindings.
pub mod organisation;
// Where a decision in a person's name may be taken: not by the copilot, and in part not over MCP.
pub mod person_decision;
// T20 U1 (#1130, SPEC_V2 §4.7): the position graph — seats, their chart and their refusals.
pub mod portfolio;
// #3354: deterministic portfolio and catalogue recommendations.
pub mod portfolio_recommend;
// T20 U2 (#1136, SPEC_V2 §4.7): the seat-authority actions over that graph.
pub mod authority;
pub mod positions;
// T20 U3 (#1141, SPEC_V2 §4.7 D72): the RACI assignment surface over those seats.
pub mod process;
pub mod raci;
// SPEC D28 / CONTRACT §21: the SOP (procedure) that judges a process step.
pub mod pm;
pub mod procedure;
// SPEC D30 / CONTRACT §21: the user-facing process map — two read actions.
pub mod process_map;
// conveyor#2359 P9 (§11.3): a long call's bounded progress — the in-process sink the broker
// registers, and the `tools.progress` read that surfaces the events it leaves on the run topic.
pub mod progress;

/// Programme ordering: the dependency gate shared by the two run-start paths.
mod programme;
// SPEC D27: prompt compilation — one catalogue, three surfaces (agent.run, copilot, prompt audit).
pub mod prompt;
// #744 (SPEC_V2 §5.3/§5.4): the delivery-proof certificate — record, re-verify, read. A
// certificate is built from an engine-persisted `lean4.check|prove` invocation, never from a
// caller-supplied verdict.
pub mod proof;
// S16: the prompt-audit surface and its deterministic scan.
pub mod prompt_audit;
pub mod publish;
pub mod rbac;
pub mod registry;
// S04 P1: one tenant-aware resolution model for compiled and approved imported actions.
pub mod resolve;
// R1 of the research capability (conveyor#3423): the tenant research profile — create, version,
// activate, get and pin a project to an activated version.
pub mod research;
// T15 (#1821, W2V gap U3): the needs-review queue — request, inbox, dismiss and the
// once-only 24-hour reminder over the `review_item` store.
pub mod review;
// SPEC_V2 §5.8 (conveyor#1693): the actions whose runner attempt may prove a `@verify` scenario.
pub mod scenario_executor;
// #1725 P6 (M5T): the per-tenant service endpoint registry — destination, source and the
// write-only `<service>.token` credential.
pub mod service_endpoint;
// T1 (SPEC_V2 §5, §8.2, §8.3): the plan spine and the MSP rows.
pub mod spec;
pub mod spine;
// S1 (conversation surface): the pure A2UI 1.0 Basic Catalog builders, validator and emitters
// for the conversation canvas (plan §1, §6.9). No SQL, no IO: typed rows in, document out.
pub mod surface;
// S2 2.2: the surface transport — `surfaces.show` (the pointer the agent chooses) and the
// live hydration seam from store readers through the pure emitters.
pub mod surfaces;
// conveyor#2671: the source transformation read (`sources.list` / `sources.get`).
pub mod source_actions;
// #1804: the tenant-scoped, versioned storyboard panel board and its per-line voice-over.
pub mod storyboard;
pub mod storyboard_branches;
// conveyor#2188: `storyboards.export` — one board rendered as CSV, EDL, FCPXML or PDF. The PDF
// renderer is its own module so the layout can evolve without touching the format contracts.
pub mod storyboard_export;
// Public (doc-hidden) so the integration test that binds SBE.1.3 can assert the page layer the
// PDF is converted from: a PDF carries glyph outlines, so its content cannot be asserted.
#[doc(hidden)]
pub mod storyboard_export_pdf;
// T13 (SPEC_V2 §11.10): the job object-storage adapter — tenant-prefixed, hashed, capped.
pub mod storage;
pub mod storage_actions;
// M5V (#1749): the video-editing studio — the project card, the `studio.timeline/1`
// document and their W1 actions (`docs/plans/merqi/M5V/video-editor-design.md`).
pub mod studio;
// M8 (#2779 P3): the strategy + brand capability — strategy sets, evidence-backed claims, brand
// identity, the person-approval gates and the publish gate for their governed documents.
pub mod strategy;
// T13 (SPEC_V2 §11.3): the `tools.call` action declaration (the broker enforces it).
pub mod tools;
// T15 (#86, SPEC_V2 §11.3–§11.6): tool authoring and BYO — OpenAPI draft import, the
// publication gate, MCP discovery and the registered-destination dispatch.
pub mod tool_authoring;
// T2 (SPEC_V2 §7): the decision ladder — `ladder.*` over `decision_policies.*`,
// `refinements.*` and `laya_configs.*`.
pub mod ladder;
// SPEC_V2 §7.3: the mandatory laya decision path shared by the production cases.
pub mod decision_case;
// #1693: `verify.command` — run a card scenario as an argv its caller names.
pub mod verify;
pub mod views;
// #450 (SPEC_V2 §11.2): the worker and provider inventory — the durable queue and the host
// registry, served where the retired `worker-management` external used to be read.
pub mod workers;
// S13: `workflows.*` — the engine's authoring surface (one document, versioned by key).
pub mod workflow;
// #182 slice A: the tenant's own YouTube channel — OAuth client, connect, status, disconnect.
pub mod youtube;

pub use invoke::{
    ActionError, Authority, HandlerCtx, InvokeOutcome, InvokeRequest, MAX_DEPTH, Precondition,
    UsageContext, enforce_usage_quota_for, invoke, invoke_with_build, invoke_with_timeout,
};
pub use registry::{
    ActionRegistration, Registry, RegistryError, assert_registry_consistent, registry,
};
pub use research::research_deny_guard;
pub use spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, ApprovalTarget, Confirm, Effect, FieldError,
    HandlerFn, HandlerFuture, HandlerOutput, HandlerRef, Schema, SchemaRef, Scope, Tenancy,
    validate_input, validate_request,
};
pub use views::{
    ActionManifest, ActionManifestEntry, ActionSpecView, InvocationBody, InvocationResponse, Page,
    PageIn,
};

// #2744: `media.prepare_image` — crop, split, downscale and re-encode a stored screenshot.
pub mod media_image;
// #2745: `media.verify_selectors` — the job-backed selector probe and browser-pass action.
pub mod media_selectors;
// #2935 P4: `media.verify_recording` — the generalised recording/film verification action.
pub mod media_verify_recording;
