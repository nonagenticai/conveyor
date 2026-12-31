//! The registry and the invocation contract (S04 properties b, c-partial, d).
//!
//! One value, three projections: the manifest entry, the `$ref`-resolved OpenAPI operation
//! and the MCP tool all carry the same `spec_hash`, and that hash is **recomputed here**
//! from the operation's own fields and schemas — a projection reading a second source
//! could not reproduce it.

use crate::support;

use std::collections::BTreeSet;

use conveyor_actions::ActionKind;
use conveyor_actions::openapi::operation_json;
use conveyor_actions::registry::{assert_registry_consistent, registry};
use conveyor_actions::spec::{sha256_hex, validate_input};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};

/// S04 §5.1's 20 actions, S05a's 12, S05b's 23, S05c's 4, S06's 17, S07's 31, S08's
/// Part A 33 + Part B1 32 + Part B2's 3 exchange actions, and S06b's `approvals.request`.
///
/// ⚠️ 2026-11-08: **minus 24** — `tocs.*` (6), `toc_nodes.*` (4), `deliverables.*` (5),
/// `project_capabilities.*` (4) and `registers.*` (5) were deleted with the seven tables migration 0011
/// dropped on the S00 day-2 verdicts. 177 → 153.
///
/// **S09 adds 27**: `documents.*` (7), `secrets.*` (5), `repositories.*` (6), the read-only `workers.list`/
/// `providers.list`/`graphs.list`/`artifacts.list`/`billing.summary` and the external `coding_jobs.create|get`
/// and `retrieval.query`. ⚠️ This comment used to say the last sixteen "are not registered yet" — they have
/// been since Part B; `documents.ingest` was the actual absentee and is registered here. 153 → 180.
/// **S11 adds 6**: `processes.create|get|list|update|publish|retire`. 180 → 186.
/// **S11 step 7 adds 1**: `process_runs.start` (the process surface's run entry point). 186 → 187.
/// **S10 adds 1**: `completions.create` (the copilot's model, a declared external read). 187 → 188.
/// **S06c adds 1**: `projects.execute` (the MCP task start). 188 → 189.
/// **S19 Part A adds 19**: `evals.*` (6, `draw_split` included), `eval_versions.*` (3),
/// `eval_cases.*` (5, `import` included), `eval_metrics.*` (3) and `eval_signoffs.*` (2).
/// 189 → 208.
/// **S16 adds 8**: `inference_calls.list`, `inference_usage.report`, the four `prompt_audits.*`
/// and the two `prompt_findings.*` reads/decisions. **S17 adds 8**: `benchmark_suites.list`, the
/// six `benchmark_runs.*` and `benchmark_cases.list`. 208 → 216 → 224.
/// **S13 adds 6** (step 4): the workflow definition's authoring surface —
/// `workflows.create|get|list|publish|retire|update`. 224 → 230.
/// **S19 Part B adds 7**: `eval_runs.*` (4) and `eval_results.*` (3). 230 → 237.
/// **S13 step 6 adds 3**: `workflow_runs.start|get|cancel`. 237 → 240.
/// **S15 steps 6–13 add 3**: `knowledge.query`, `memory.remember`, `memory.recall`. 240 → 243.
/// **S15 step 5 adds 7**: `capabilities.list|get|bind_knowledge` and
/// `capability_agents.create|get|list|update`. 243 → 250.
/// **RBAC provisioning (`web-ui-wave-2-rbac`) adds 7**: `roles.policy_get|policy_reset|policy_set`,
/// `invites.create|list|revoke` and `members.remove`. 250 → 257.
/// **S13 step 8 adds 2**: `agent.run` (internal) and `inference.chat` (external). 257 → 259.
/// **S13 step 9 adds 1**: `workflow_traces.export` (internal). 259 → 260.
/// **The integration train adds the previously uncommitted lanes**: S15's knowledge/memory (3)
/// and capability (7) actions, the RBAC pass's 7, S13's `agent.run`/`inference.chat`/
/// `workflow_traces.export`, and **S13's named flows add 1** — `cards.list`, because `wip.pull`
/// reads a lane through an action. **S19 Part C adds 7**: `eval_runs.report`, the three
/// `eval_audits.*`, the two `eval_findings.*` and `eval_runs.export` (all internal).
/// 269 + 7 → **276**; whoever merges last re-derives it.
/// **S18 step 2 adds 1**: `benchmark_runs.trend`. **S13 adds 11**: the SOP's six, the two
/// `process_maps.*`, `laya.judge` and the two `eval_grades.*`. 277 → **288**.
/// **#70 adds 5 internal**: `documents.compose`, `projects.update`, `publish.start`,
/// `publish.status` and `repositories.update`. 299 → **304**.
/// **#92 adds 1 internal**: `card_types.list` — the read `catalogues.list` cannot serve,
/// because `card_type` is deliberately not one of the eleven catalogue namespaces. 304 → **305**.
/// **T0 adds 15 internal**: `industries.*` (3), `job_catalogue.*` (5), `job_releases.*` (3) and
/// `job_bindings.*` (4) — the organisation spine (SPEC_V2 §4, §10.4). 305 → **320**.
/// **#139 P3.1 adds 9 internal**: the eight media capability kinds and the `media.capabilities`
/// probe. 320 → **332** (the three video kinds joined after the first measurement).
/// **#161 P3 adds 1 internal**: `decks.render`, the deck toolkit. 332 → **333**.
/// **#182 slice A adds 5 internal**: the tenant's own YouTube channel —
/// `youtube.client_set|client_get|connect|status|disconnect`. 333 → **338**.
/// **#182 slice B adds 3 internal**: `youtube.upload|privacy|retract`. 338 → **341**.
/// **#156 adds 5 internal**: the work-store publish/request/revision actions. 341 → **346**.
/// **#174 adds 1 external**: `media.generate_image`, the MOSS-Image host over the engine's own
/// declared-external path (it is the first action to declare an `Artefact`). 346 → **347**.
/// **#173 adds 2 external**: `produce.speech` and `media.transcribe` (the audio hosts). 347 → **349**.
/// **#160 adds 2 internal**: `inference_endpoint.get|set`, the tenant's registered inference
/// destination and its sealed credential. 349 → **351**.
/// **T1 adds 27 internal**: the plan spine (wbs/baselines/registers/dependencies/in_flight/
/// tranches/benefits/cadences/stakeholders). 351 → **378**.
/// **#170 adds 6 internal**: the `ops.*` cluster read family (T7) —
/// `ops.pods|deployments|events|logs|flux_status|ci_status`. 378 → **384**.
/// **#171 adds 3 internal**: the gated `ops.*` writes — `ops.restart|scale|rollback`.
/// 384 → **387**.
/// **T2 adds 11 internal**: the decision ladder — `decision_policies.*` (3),
/// `refinements.*` (2), `laya_configs.*` (2), `ladder.record|evaluate|list|apply_draft` (4).
/// 387 → **398**.
/// **#245 adds 2 internal**: `documents.preview` and `documents.return`. 398 → **400**.
/// **#163 adds 1 internal**: `produce.script`, the blueprint layer's dispatch.
/// 400 → **401**.
/// **#172 adds 3 internal**: the host family — `ops.host_status|host_logs|host_restart_unit`
/// (T7, SPEC_V2 §10.4.1: the per-host agent, not the cluster API). 401 → **404**.
/// **#282 adds 3 internal**: the approval-policy family.
/// **T3 adds 6 internal**: the PM job.
/// **#154 adds 1 internal**: `analyse.site`, the analysis library's invocable read.
/// **#164 adds 1 internal**: `analyse.video`, the video family over executor evidence.
/// **#303 adds 2 internal**: `benefits.retire` and `tranches.retire`, the governed retirement path.
/// **#295 adds 2 internal**: `cards.ledger_append` and `cards.ledger_list`, the claim/fact ledger.
/// **T9 adds 26 internal**: the `architecture.*` family (see the block below `approvals.request`).
/// **#76 adds 1 internal**: `tools.call`, the tool broker (it dispatches a declared external
/// action and adds no external target).
/// **T11 (#84) adds eight internal**: `metrics.flow`, `metrics.job`, `metrics.maturity`,
/// `metrics.programme`, `metrics.reconcile`, `metrics.threshold_get`, `metrics.threshold_update`
/// and `metrics.usage`.
/// **T16 (#85) adds five internal**: `procedures.ingest_sop|ingest_process|ingest_rdf`,
/// `procedures.validate` and `procedures.review_source` — the SOP/process-document intake and its
/// source review (no `pko.*` action exists: owner decision 2026-11-19, #413).
/// **#462 adds `programmes.refresh`** (internal, idempotent write): 490 → 491.
/// **#508 adds 6 internal**: the three project transitions (`projects.activate|pause|archive`),
/// `projects.baseline`, `projects.programme_meta` and `tranches.authorise` — the write path's
/// bypasses close. 491 → **497**.
/// **#511 adds 3 internal**: `programmes.baseline`, `programmes.baseline_approve` and
/// `programmes.baselines_list` — the MSP management/governance/boundary trio's writer,
/// approver and read. 497 → **500**.
/// **#511 (rework path) adds 2 internal**: `projects.charter` (charter an EXISTING project) and
/// `projects.reopen` (the closed → active transition the retrospective's `rework` verdict
/// authorises). 500 → **502**.
/// **v1-w1c-3 adds 2**: `ladder.prepare` (internal read) and `laya.classify` (external) —
/// the L1 path's own laya call, whose verified invocation a laya decision cites. 527 → **529**.
/// **v1-w1c-4 adds 5 internal**: the authored option set family —
/// `decision_options.create|update|publish|refine|get`. 529 → **534**.
/// **#15 (S21 step 3) adds 5 internal**: the `prompt_recipes.create|get|list|activate|retire`
/// catalogue surface. 534 → **539**.
/// **#526 (tr2) adds 1 internal**: `benefits.measure` — the baseline/interim/post reading a
/// realization cites. 539 → **540**.
/// **#526 register gaps add 1 internal**: `benefits.measurement_list` — the read-back of the
/// measurements a `benefits.measure` write records. 540 → **541**.
/// **#560 (T14) adds 5 external**: `scientific_stats.meta_analysis|confidence_interval|trend`
/// and `scientific_formal.translate|verify` — the estate toolkit's scientific reads (546).
/// **#556/#590 add 8 internal**: `storage.get|put`, `tool_bindings.create|list|retire|update`
/// and `tools.resume|retire`. 546 → **554**.
/// **#526 (w3-gov-assets-1) adds 5 internal**: `governed_assets.compose|get|list|submit|approve` —
/// the generic surface for the MSP programme-artefact kinds. 554 → **559**; the promotion
/// replay's read adds 560.
/// **T19 (#606) adds 12 internal**: the meetings family
/// (`meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|`
/// Every action the registry serves, in the order `registry().names()` returns it.
/// Regenerated at the main merge; the per-lane history above is superseded.
/// **#935 adds 2 internal**: `cards.spec_get|spec_put` — the §5.8 work-package spec. 635 → 637.
/// **#854 T16 adds one internal**: `procedures.ingest_batch` — the SOP batch intake. 637 → 638.
/// **#958 adds one internal**: `procedures.convert_source` — the SOP conversion's computed step,
/// the published `procedure.author` process's only action. 638 → 639.
/// **#976 adds 1 internal**: `tools.contract_check` — the contract-test instrument class. 639 → 640.
/// **T20 U1 (#1130) adds 6 internal**: `positions.create|update|close|get|list|chart`. 640 → 646.
/// **T20 U3 (#1141) adds 4 internal**: `raci.assign|revoke|list|matrix`. 646 → 650.
/// **T20 U2 (#1136) adds 8 internal**: `positions.chain|escalate_for|delegate|revoke_delegation`
/// and `authority.grant|revoke|list|resolve`. 650 → 658.
/// **#1213 adds 1 internal**: `architecture.waivers_list` — the waiver register's read. 658 → 659.
/// **#1243 adds 1 internal**: `architecture.artifacts_retire` — a legacy untyped approved row is
/// retired against its typed replacement. 659 → 660.
/// **#1257 (U8) adds 4 internal**: `portfolios.create|get|list|update` — D78's first-class
/// portfolio. 670 → 674.
/// **#1259 (U2) adds 2 internal**: `presence.list` — the tenant's live-run presence read, and
/// `runs.nudge` — the pause-inject-resume steering write. 674 → 676.
/// **#1258 adds 2 internal**: `andon.state|andon.history` — the scoped cord's current
/// state and its transitions. 676 → 678.
/// **T20 U7 (#1194) adds 1 internal**: `benefits.accountable_seat` — a benefit's accountable
/// seat through the RACI `A` or the change chain's `approve` class. 678 → 679.
/// **#1317 (U5) adds 1 internal**: `workers.leases` — the live lease, the runner attempt and
/// the answering build; **#1308 adds 3 internal** (`coach.list`, `lessons.get`, `lessons.list`);
/// and **#1259 adds 2 internal** (`presence.list`, `runs.nudge`).
/// **#1388 (U9) adds 3 internal**: `incidents.list`, `runbooks.mark` and `runbooks.list`.
/// **#1420 adds 6 internal**: the `dev.*` composition actions.
/// **T13 (#1452) adds 1 internal**: `actions.available` — the actions a caller may invoke on a
/// record. **#1606 adds 1 internal**: `capability_agents.usage`, the agent layer's operator
/// report. **#1591/#1592/#1593 add 15 internal** (the four plan/binding/dependency actions, six
/// programme-stream actions and five architecture iteration actions). Measured at the merged
/// head: 709 actions, 684 internal + 25 external.
/// **#1735 P3 adds 3 internal**: `benchmark_sandbox.read_file|edit_file|run_tests` — the case
/// session's tools, dispatched through the detached handler with no invocation transaction held.
/// **#1804 adds 8 internal**: the storyboard panel board — `storyboards.create|get|list|update|
/// reorder|approve|restore` and `vo_lines.set`. On the merged main base (main's 782 including
/// `media.captions`): 782 → **790**, internal 746 → **754**.
/// **#1725 (M5T) adds 14 internal**: `service_endpoint.get|set|list|delete`,
/// `produce.brief|storyboard|still|qc|deliver|redesign`, `analyse.inspect|assess|extract_frames`
/// and `media.generate_video`; the lane's `service_endpoint.*` replace the removed
/// `inference_endpoint.get|set`. **#1693 adds the internal `verify.command`**; main's `review.*`
/// family joins at the 2026-12-11 merge. The base is `a2c2b72af4`'s **858 actions, 821
/// internal + 37 external**. **#1749 (M5V) adds 24 internal** actions — the `studio.*` project,
/// timeline, media-bin, presence, proposal, preview, render, caption family and
/// `media.render_timeline|render_segment|export_captions` — taking it to 882, internal 845.
/// Main's five net additions after that base join: `app_review.capture|start|report`,
/// `produce.blueprints` and `produce.run` (internal), plus `tools.publish`, which replaces the
/// internal `tool_authoring.publish` (net zero). At the 2026-12-11 merge: **887 actions, 850
/// internal + 37 external**. Main's later lanes add #2030's internal `service_endpoint.test`,
/// #1953's four internal `storyboards.fork|branches|diff|merge`, #1802's five internal
/// (`produce.walkthrough`, `media.mux_video`, `media.generate_deck`, `youtube.consent_url`,
/// `youtube.token_import`), #1976's internal `decks.animate`, and #1979's seven internal blog
/// actions (`blog.claims_query|cores_compose|split_refuse|research_plan|research_compose|
/// review_plan|review_converge`). #2188 adds the internal `storyboards.export` read,
/// #2122 the internal `review.artifacts` read, and **#2318 (U1) the six §10.4 named verbs**
/// (`jobs.create|update|release|retire`, `programme_config.get|set`). **#2089 adds the two
/// internal `architecture.types_create|artifacts_delete` actions** at the 2026-12-12 merge:
/// 904 actions, 867 internal + 37 external. **#2331 (U2) adds the nine §10.4 production,
/// benefits and capabilities verbs** (`produce.asset|deck|publish_youtube|render`,
/// `benefits.baseline|close|transition`, `capabilities.design|publish`) — eight internal and
/// one external — at this merge. The union with #2276's seven internal cadence-cycle/MSP-track
/// verbs, #2345's internal `speech.voices` catalogue and main's `decks.slide_preview|templates`
/// additions at the 2026-12-12 merge, plus #2347's two internal `webdesign.redesign|refine`
/// actions, #2423's internal `proofs.catalogue`, the #2359 lane's internal `run.gate` and
/// `tools.progress` actions, #2418's three internal per-clip studio operations
/// (`studio.clip_regenerate|clip_renarrate|clip_voiceover`), #2416's narration and
/// audiobook actions, #2409's internal `media.inspect_app` action, #2588's nine external
/// `coding_workspaces.*` actions, conveyor#2568's `conversations.import_turns|upsert`, and
/// #2377's capability/domain, site, lead, email and book actions at the 2026-12-15 merge.
// 1,036 &str entries exceed clippy's large_const_arrays threshold; this is a test fixture table.
#[allow(clippy::large_const_arrays)]
const EXPECTED: [&str; 1548] = [
    "actions.available",
    "actions.describe",
    "actions.list",
    "agent.run",
    "analyse.app",
    "analyse.assess",
    "analyse.brand",
    "analyse.brand_extract",
    "analyse.compare",
    "analyse.content",
    "analyse.design_tokens",
    "analyse.environment",
    "analyse.extract_frames",
    "analyse.fixes_rank",
    "analyse.icp",
    "analyse.inspect",
    "analyse.ocr",
    "analyse.report",
    "analyse.report_pdf",
    "analyse.site",
    "analyse.video",
    "analyse.vision",
    "andon.engage",
    "andon.history",
    "andon.release",
    "andon.state",
    "annotations.apply",
    "annotations.create",
    "annotations.dismiss",
    "annotations.list",
    "annotations.update",
    "app_review.capture",
    "app_review.report",
    "app_review.start",
    "approval_policies.get",
    "approval_policies.list",
    "approval_policies.set",
    "approvals.decide",
    "approvals.escalate",
    "approvals.list",
    "approvals.request",
    "architecture.artifacts_approve",
    "architecture.artifacts_create",
    "architecture.artifacts_delete",
    "architecture.artifacts_entries",
    "architecture.artifacts_get",
    "architecture.artifacts_link",
    "architecture.artifacts_links",
    "architecture.artifacts_list",
    "architecture.artifacts_retire",
    "architecture.artifacts_supersede",
    "architecture.artifacts_update",
    "architecture.assessments_remove",
    "architecture.board_decide",
    "architecture.board_get",
    "architecture.board_list",
    "architecture.board_open",
    "architecture.board_sit_decide",
    "architecture.board_sit_open",
    "architecture.contracts_approve",
    "architecture.contracts_get",
    "architecture.contracts_list",
    "architecture.contracts_request",
    "architecture.contracts_supersede",
    "architecture.iterations_create",
    "architecture.iterations_focus_clear",
    "architecture.iterations_focus_set",
    "architecture.iterations_get",
    "architecture.iterations_list",
    "architecture.maturity_assess",
    "architecture.maturity_list",
    "architecture.maturity_plan",
    "architecture.phases_advance",
    "architecture.profile_get",
    "architecture.profile_tailor",
    "architecture.repository_search",
    "architecture.reviews_get",
    "architecture.reviews_list",
    "architecture.reviews_record",
    "architecture.reviews_waive",
    "architecture.skills_assess",
    "architecture.skills_list",
    "architecture.types_create",
    "architecture.waivers_close",
    "architecture.waivers_list",
    "architecture.waivers_renew",
    "artifacts.list",
    "audiobook.direction",
    "audiobook.reroll",
    "audit.list",
    "authoring.answer",
    "authoring.ask",
    "authoring.asset_get",
    "authoring.assets",
    "authoring.classify",
    "authoring.draft",
    "authoring.draft_catalogue",
    "authoring.intake",
    "authoring.intakes",
    "authoring.promote_source",
    "authoring.proposal_accept",
    "authoring.publish",
    "authoring.questions",
    "authoring.retire",
    "authoring.review",
    "authoring.waive",
    "authority.autonomy",
    "authority.autonomy_set",
    "authority.grant",
    "authority.halt_set",
    "authority.list",
    "authority.resolve",
    "authority.revoke",
    "baselines.get",
    "baselines.list",
    "baselines.take",
    "benchmark_cases.list",
    "benchmark_runs.cancel",
    "benchmark_runs.compare",
    "benchmark_runs.get",
    "benchmark_runs.list",
    "benchmark_runs.promote",
    "benchmark_runs.start",
    "benchmark_runs.trend",
    "benchmark_sandbox.edit_file",
    "benchmark_sandbox.read_file",
    "benchmark_sandbox.run_tests",
    "benchmark_suites.list",
    "benefits.accountable_seat",
    "benefits.baseline",
    "benefits.close",
    "benefits.create",
    "benefits.delete",
    "benefits.dependency_add",
    "benefits.dependency_list",
    "benefits.get",
    "benefits.link",
    "benefits.link_list",
    "benefits.list",
    "benefits.measure",
    "benefits.measurement_list",
    "benefits.realization_plan",
    "benefits.report",
    "benefits.retire",
    "benefits.strategy",
    "benefits.trace",
    "benefits.transition",
    "benefits.transition_list",
    "benefits.transition_upsert",
    "benefits.unlink",
    "benefits.update",
    "billing.rollup",
    "billing.summary",
    "blog.beat_slices",
    "blog.check",
    "blog.check_merge_plan",
    "blog.check_shape",
    "blog.claim_map",
    "blog.claims_query",
    "blog.commission_check",
    "blog.contract_build",
    "blog.contract_check",
    "blog.cores_compose",
    "blog.dossier_export",
    "blog.dossier_merge",
    "blog.dossier_slice",
    "blog.dossier_validate",
    "blog.framings_plan",
    "blog.index_check",
    "blog.manifest_parse",
    "blog.metrics",
    "blog.og_render",
    "blog.pr_status",
    "blog.publish",
    "blog.render",
    "blog.research_compose",
    "blog.research_plan",
    "blog.review_certify",
    "blog.review_converge",
    "blog.review_fix",
    "blog.review_plan",
    "blog.review_recheck",
    "blog.review_target",
    "blog.rq",
    "blog.spec_bundle",
    "blog.split_refuse",
    "blog.start",
    "blog.verify_retrieval",
    "blog.verify_start",
    "blog.vocabulary_fetch",
    "blog.vocabulary_load",
    "boards.get",
    "boards.set_member",
    "book.asset_import",
    "book.coaching_finalize",
    "book.coaching_get",
    "book.coaching_message",
    "book.coaching_reap",
    "book.coaching_start",
    "book.coaching_stats",
    "book.coaching_transcript_read",
    "book.delivery_read",
    "book.downloads_audio_mint",
    "book.downloads_consume",
    "book.downloads_expire",
    "book.downloads_issue",
    "book.downloads_read",
    "book.editions_ensure",
    "book.editions_list",
    "book.followup_run",
    "book.followup_schedule",
    "book.interview_event",
    "book.request_create",
    "book.waitlist_backfill",
    "cadences.approve_plan",
    "cadences.create",
    "cadences.credit_demo",
    "cadences.credit_list",
    "cadences.delete",
    "cadences.demo",
    "cadences.list",
    "cadences.materialise",
    "cadences.plan",
    "cadences.refine",
    "cadences.retro",
    "cadences.update",
    "campaign.archive",
    "campaign.budget_approval_request",
    "campaign.budget_get",
    "campaign.budget_list",
    "campaign.budget_set",
    "campaign.close",
    "campaign.create",
    "campaign.diagnose",
    "campaign.diagnostics_get",
    "campaign.diagnostics_list",
    "campaign.get",
    "campaign.lifecycle_get",
    "campaign.list",
    "campaign.member_add",
    "campaign.member_list",
    "campaign.pause",
    "campaign.performance_generate",
    "campaign.performance_report_get",
    "campaign.performance_report_list",
    "campaign.qc_findings_get",
    "campaign.resume",
    "campaign.schedule_set",
    "campaign.target_add",
    "campaign.target_list",
    "campaign.transition_list",
    "campaign.update",
    "campaign.usage_get",
    "capabilities.bind_knowledge",
    "capabilities.create",
    "capabilities.design",
    "capabilities.get",
    "capabilities.list",
    "capabilities.portfolio",
    "capabilities.publish",
    "capabilities.retire",
    "capabilities.update",
    "capability_agents.create",
    "capability_agents.get",
    "capability_agents.list",
    "capability_agents.update",
    "capability_agents.usage",
    "capability_domains.list",
    "capability_domains.update",
    "card_types.list",
    "cards.add_label",
    "cards.archive",
    "cards.assign",
    "cards.claim",
    "cards.comment",
    "cards.create",
    "cards.duplicate",
    "cards.get",
    "cards.ledger_append",
    "cards.ledger_list",
    "cards.list",
    "cards.move",
    "cards.release",
    "cards.remove_feature",
    "cards.remove_label",
    "cards.renew",
    "cards.spec_get",
    "cards.spec_put",
    "cards.unarchive",
    "cards.update",
    "catalogues.import",
    "catalogues.list",
    "changes.request",
    "channels.bind",
    "channels.get",
    "channels.kinds",
    "channels.list",
    "channels.policy_get",
    "channels.policy_reset",
    "channels.policy_set",
    "channels.test",
    "channels.unbind",
    "coach.escalate",
    "coach.interrupt",
    "coach.list",
    "coach.remedy",
    "coach.triage",
    "coding_capabilities.get",
    "coding_github.call",
    "coding_jobs.artifacts",
    "coding_jobs.cancel",
    "coding_jobs.create",
    "coding_jobs.events",
    "coding_jobs.files",
    "coding_jobs.get",
    "coding_jobs.list",
    "coding_workspaces.apply",
    "coding_workspaces.architecture",
    "coding_workspaces.blob",
    "coding_workspaces.checkpoint",
    "coding_workspaces.create",
    "coding_workspaces.delete",
    "coding_workspaces.diagrams",
    "coding_workspaces.diff",
    "coding_workspaces.graph",
    "coding_workspaces.impact",
    "coding_workspaces.import",
    "coding_workspaces.list",
    "coding_workspaces.read",
    "coding_workspaces.restore",
    "coding_workspaces.revisions",
    "coding_workspaces.search",
    "coding_workspaces.status",
    "coding_workspaces.symbols",
    "coding_workspaces.traceability",
    "coding_workspaces.tree",
    "collaboration.answer",
    "collaboration.list",
    "collaboration.request",
    "comments.delete",
    "comments.update",
    "company.create",
    "company.get",
    "company.list",
    "completions.create",
    "compliance.assessments_complete",
    "compliance.assessments_get",
    "compliance.assessments_list",
    "compliance.assessments_record_test",
    "compliance.assessments_start",
    "compliance.capa_create",
    "compliance.capa_get",
    "compliance.capa_list",
    "compliance.capa_update",
    "compliance.controls_create",
    "compliance.controls_get",
    "compliance.controls_link",
    "compliance.controls_list",
    "compliance.controls_update",
    "compliance.dashboard",
    "compliance.exceptions_close",
    "compliance.exceptions_get",
    "compliance.exceptions_list",
    "compliance.exceptions_renew",
    "compliance.exceptions_request",
    "compliance.findings_create",
    "compliance.findings_get",
    "compliance.findings_list",
    "compliance.findings_update",
    "compliance.findings_verify_close",
    "compliance.obligations_create",
    "compliance.obligations_get",
    "compliance.obligations_list",
    "compliance.obligations_update",
    "contact.create",
    "contact.get",
    "contact.lead_links",
    "contact.link_company",
    "contact.link_lead",
    "contact.links",
    "contact.list",
    "content.benchmark_record",
    "content.build_verify",
    "content.copy_check",
    "content.evidence_check",
    "content.evidence_ingest",
    "content.evidence_revise",
    "content.figure_check",
    "content.leaderboard_snapshot",
    "content.newsletter_preview",
    "content.newsletter_send",
    "content.page_cleanup",
    "content.page_commit",
    "content.page_get",
    "content.page_list",
    "content.page_merge",
    "content.page_open_pr",
    "content.page_render",
    "content.page_status",
    "content.public_link_check",
    "content.qa_record",
    "content.render_chart",
    "content.seo_a11y_check",
    "content.video_input_pack",
    "context.manifest_get",
    "contract.accept",
    "contract.acceptance_get",
    "contract.acceptance_list",
    "contract.create",
    "contract.get",
    "contract.list",
    "contract.send",
    "contract.submit",
    "conversations.import_turns",
    "conversations.upsert",
    "coverage.census",
    "coverage.diff",
    "coverage.read",
    "custom_fields.clear_value",
    "custom_fields.create",
    "custom_fields.delete",
    "custom_fields.set_value",
    "custom_fields.update",
    "data.catalog_get",
    "data.catalog_list",
    "data.classification_list",
    "data.classification_set",
    "data.crosswalk_get",
    "data.crosswalk_set",
    "data.glossary_get",
    "data.glossary_list",
    "data.incident_close",
    "data.incident_list",
    "data.incident_open",
    "data.lineage_query",
    "data.master_list",
    "data.ownership_list",
    "data.ownership_set",
    "data.quality_rule_list",
    "data.quality_rule_measure",
    "data.quality_rule_set",
    "data.retention_list",
    "data.retention_set",
    "deal.close",
    "deal.get",
    "deal.list",
    "deal.open",
    "decision_options.create",
    "decision_options.get",
    "decision_options.publish",
    "decision_options.refine",
    "decision_options.update",
    "decision_policies.create",
    "decision_policies.list",
    "decision_policies.update",
    "decisions.create",
    "decisions.get",
    "decisions.list",
    "decisions.transition",
    "decisions.update",
    "decks.animate",
    "decks.render",
    "decks.slide_preview",
    "decks.templates",
    "departments.create",
    "departments.list",
    "dev.gate_set_get",
    "dev.gate_set_set",
    "dev.implement",
    "dev.merge",
    "dev.open",
    "dev.release",
    "dev.rollback",
    "dev.verify",
    "development_projects.change_judging_surface",
    "development_projects.charter",
    "development_projects.close",
    "development_projects.deploy",
    "development_projects.deploy_gate",
    "development_projects.get",
    "development_projects.github_state",
    "development_projects.list",
    "development_projects.live_verify",
    "development_projects.merge_gate",
    "development_projects.pr_merge",
    "development_projects.pr_open",
    "development_projects.record_step",
    "development_projects.review_gate",
    "development_projects.rollback",
    "development_projects.sync_github",
    "discovery.citations",
    "discovery.get",
    "discovery.list",
    "discovery.paper",
    "discovery.record",
    "discovery.references",
    "discovery.search",
    "discovery.sources",
    "documents.compose",
    "documents.create",
    "documents.delete",
    "documents.download",
    "documents.get",
    "documents.ingest",
    "documents.list",
    "documents.preview",
    "documents.publish",
    "documents.report",
    "documents.request_publish",
    "documents.return",
    "documents.revision_get",
    "documents.revision_list",
    "documents.revision_restore",
    "documents.store_artifact",
    "documents.update",
    "email.send",
    "epics.create",
    "epics.get",
    "epics.list",
    "epics.transition",
    "epics.update",
    "erp.commitment_cancel",
    "erp.commitment_create",
    "erp.commitment_get",
    "erp.commitment_list",
    "erp.commitment_settle",
    "erp.commitment_update",
    "erp.contract_activate",
    "erp.contract_cancel",
    "erp.contract_close",
    "erp.contract_create",
    "erp.contract_get",
    "erp.contract_list",
    "erp.contract_update",
    "erp.delivery_accept",
    "erp.delivery_create",
    "erp.delivery_get",
    "erp.delivery_list",
    "erp.delivery_problem",
    "erp.delivery_reject",
    "erp.delivery_update",
    "erp.invoice_create",
    "erp.invoice_from_acceptance",
    "erp.invoice_get",
    "erp.invoice_issue",
    "erp.invoice_list",
    "erp.invoice_pay",
    "erp.invoice_update",
    "erp.invoice_void",
    "erp.party_create",
    "erp.party_get",
    "erp.party_list",
    "erp.party_update",
    "erp.payment_cancel",
    "erp.payment_capture",
    "erp.payment_create",
    "erp.payment_get",
    "erp.payment_list",
    "erp.payment_refund",
    "erp.payment_update",
    "eval_audits.get",
    "eval_audits.list",
    "eval_audits.start",
    "eval_cases.create",
    "eval_cases.delete",
    "eval_cases.import",
    "eval_cases.list",
    "eval_cases.update",
    "eval_climbs.compare",
    "eval_climbs.get",
    "eval_climbs.list",
    "eval_climbs.round",
    "eval_climbs.start",
    "eval_climbs.stop",
    "eval_findings.decide",
    "eval_findings.list",
    "eval_grades.create",
    "eval_grades.get",
    "eval_metrics.create",
    "eval_metrics.delete",
    "eval_metrics.update",
    "eval_results.get",
    "eval_results.label",
    "eval_results.list",
    "eval_runs.cancel",
    "eval_runs.export",
    "eval_runs.get",
    "eval_runs.list",
    "eval_runs.regrade",
    "eval_runs.report",
    "eval_runs.start",
    "eval_signoffs.decide",
    "eval_signoffs.request",
    "eval_versions.create",
    "eval_versions.get",
    "eval_versions.list",
    "evals.create",
    "evals.draw_split",
    "evals.get",
    "evals.list",
    "evals.retire",
    "evals.update",
    "events.list",
    "features.create",
    "features.get",
    "features.list",
    "features.update",
    "feedback.create",
    "feedback.list",
    "fixtures.echo",
    "fixtures.fail",
    "fixtures.slow",
    "fixtures.timeout",
    "gate_kinds.list",
    "github.actions_runs_cancel",
    "github.actions_runs_get",
    "github.actions_runs_list",
    "github.actions_runs_logs",
    "github.actions_runs_rerun",
    "github.branches_create",
    "github.branches_delete",
    "github.branches_get",
    "github.branches_list",
    "github.commits_compare",
    "github.commits_create_file_changes",
    "github.commits_get",
    "github.issues_assignees_add",
    "github.issues_assignees_remove",
    "github.issues_close",
    "github.issues_comment",
    "github.issues_create",
    "github.issues_get",
    "github.issues_labels_add",
    "github.issues_labels_remove",
    "github.issues_list",
    "github.issues_milestones_create",
    "github.issues_milestones_list",
    "github.issues_update",
    "github.pulls_checks",
    "github.pulls_comment",
    "github.pulls_create",
    "github.pulls_get",
    "github.pulls_list",
    "github.pulls_list_files",
    "github.pulls_merge",
    "github.pulls_review",
    "github.pulls_update",
    "github.workflows_disable",
    "github.workflows_dispatch",
    "github.workflows_enable",
    "github.workflows_list",
    "governance.agent_raci",
    "governance.bodies_update",
    "governance.capability_matrix",
    "governance.dashboard",
    "governance.policies_list",
    "governance.policies_set_review",
    "governance.policy_history",
    "governed_assets.approve",
    "governed_assets.bind_benefit",
    "governed_assets.compose",
    "governed_assets.get",
    "governed_assets.list",
    "governed_assets.submit",
    "governed_assets.unbind_benefit",
    "gtm.cadence_get",
    "gtm.cadence_list",
    "gtm.cadence_set",
    "gtm.campaign_create",
    "gtm.measurement_get",
    "gtm.measurement_list",
    "gtm.measurement_record",
    "gtm.plan_create",
    "gtm.plan_get",
    "gtm.plan_list",
    "gtm.run_complete",
    "gtm.run_fail",
    "gtm.run_get",
    "gtm.run_list",
    "gtm.run_start",
    "gtm.run_step",
    "gtm.run_step_get",
    "gtm.run_step_list",
    "i18n.catalog_get",
    "i18n.catalog_list",
    "i18n.catalog_set",
    "i18n.locale_list",
    "improvements.baseline_get",
    "improvements.baseline_list",
    "improvements.baseline_upsert",
    "incidents.list",
    "industries.create",
    "industries.get",
    "industries.list",
    "inference.chat",
    "inference_calls.list",
    "inference_usage.report",
    "invites.create",
    "invites.list",
    "invites.revoke",
    "job_authorities.get",
    "job_authorities.set",
    "job_bindings.create",
    "job_bindings.get",
    "job_bindings.list",
    "job_bindings.resolve",
    "job_bindings.retire",
    "job_catalogue.create",
    "job_catalogue.get",
    "job_catalogue.list",
    "job_catalogue.retire",
    "job_catalogue.update",
    "job_releases.list",
    "job_releases.preview_conflicts",
    "job_releases.publish",
    "job_releases.retire",
    "job_releases.withdraw",
    "jobs.create",
    "jobs.get",
    "jobs.list",
    "jobs.release",
    "jobs.retire",
    "jobs.retry",
    "jobs.update",
    "kata.adopt",
    "kata.analyse",
    "kata.close",
    "kata.get",
    "kata.hypothesise",
    "kata.list",
    "kata.measure",
    "kata.observe",
    "kata.open",
    "kata.propagate",
    "kata.propose",
    "kata.standardise",
    "kata.stretch",
    "kata.sustain",
    "knowledge.query",
    "labels.create",
    "labels.delete",
    "labels.update",
    "ladder.apply_draft",
    "ladder.evaluate",
    "ladder.list",
    "ladder.prepare",
    "ladder.record",
    "laya.classify",
    "laya.judge",
    "laya_configs.create",
    "laya_configs.list",
    "lead.capture",
    "lead.handover",
    "lead.handover_get",
    "lead.handover_list",
    "lead.intake",
    "lead.qualification_get",
    "lead.qualify",
    "lean4.check",
    "lean4.elaborate",
    "lean4.prove",
    "lessons.get",
    "lessons.list",
    "lessons.promote",
    "lessons.propose",
    "lessons.review",
    "licences.get",
    "lists.create",
    "lists.move",
    "lists.update",
    "me.get",
    "media.analyze_audio",
    "media.analyze_video",
    "media.capabilities",
    "media.captions",
    "media.capture_static_insert",
    "media.compile_video",
    "media.concat_audio",
    "media.export_captions",
    "media.generate_deck",
    "media.generate_image",
    "media.generate_svg",
    "media.generate_video",
    "media.inspect_app",
    "media.jeveration_text_to_image",
    "media.mux_video",
    "media.ocr",
    "media.prepare_image",
    "media.probe_video",
    "media.produce_video",
    "media.qa_page",
    "media.record_browser",
    "media.render_html",
    "media.render_mermaid",
    "media.render_segment",
    "media.render_static_insert",
    "media.render_timeline",
    "media.run_gherkin",
    "media.thumbnail",
    "media.transcribe",
    "media.verify_recording",
    "media.verify_selectors",
    "media_discovery.collection_create",
    "media_discovery.collections",
    "media_discovery.score",
    "media_discovery.search",
    "media_discovery.sources",
    "meetings.agenda_add",
    "meetings.close",
    "meetings.close_item",
    "meetings.defer",
    "meetings.get",
    "meetings.invite",
    "meetings.list",
    "meetings.minutes_publish",
    "meetings.open",
    "meetings.position",
    "meetings.respond",
    "meetings.schedule",
    "meetings.type_get",
    "meetings.type_list",
    "members.list",
    "members.remove",
    "members.set_role",
    "memory.digest_rebuild",
    "memory.recall",
    "memory.record_exclude",
    "memory.record_expire",
    "memory.record_get",
    "memory.record_supersede",
    "memory.records_list",
    "memory.remember",
    "messages.list",
    "messages.open_thread",
    "messages.post",
    "messages.resolve",
    "messages.send",
    "metrics.data_maturity",
    "metrics.flow",
    "metrics.job",
    "metrics.maturity",
    "metrics.predictability",
    "metrics.programme",
    "metrics.reconcile",
    "metrics.reconciliation",
    "metrics.threshold_get",
    "metrics.threshold_update",
    "metrics.usage",
    "model_elements.create",
    "model_elements.delete",
    "model_elements.list",
    "model_elements.update",
    "model_relationships.create",
    "model_relationships.delete",
    "model_relationships.list",
    "model_relationships.update",
    "model_views.create",
    "model_views.delete",
    "model_views.generate",
    "model_views.get",
    "model_views.list",
    "model_views.update",
    "models.compare",
    "models.completeness",
    "models.create",
    "models.delete",
    "models.export_bpmn",
    "models.export_xmi",
    "models.gaps",
    "models.get",
    "models.impact",
    "models.import_xmi",
    "models.list",
    "models.publish",
    "models.render",
    "models.traceability",
    "models.update",
    "models.validate",
    "music.attach",
    "music.content",
    "music.delete",
    "music.list",
    "music.register",
    "music.update",
    "music.upload",
    "narration.phrases_create",
    "narration.phrases_list",
    "narration.pronunciation_accept",
    "narration.pronunciation_propose",
    "nonfunctional_requirements.create",
    "nonfunctional_requirements.get",
    "nonfunctional_requirements.list",
    "nonfunctional_requirements.update",
    "notifications.list",
    "notifications.update",
    "opportunity.advance",
    "opportunity.create",
    "opportunity.get",
    "opportunity.list",
    "opportunity.paid_step",
    "opportunity.step_document",
    "ops.dependency_health",
    "ops.git_ci_status",
    "ops.host_logs",
    "ops.host_metrics",
    "ops.host_restart_unit",
    "ops.host_status",
    "ops.incident",
    "ops.k8s_deployments",
    "ops.k8s_events",
    "ops.k8s_flag_flip",
    "ops.k8s_flux_status",
    "ops.k8s_logs",
    "ops.k8s_pods",
    "ops.k8s_restart",
    "ops.k8s_rollback",
    "ops.k8s_scale",
    "ops.metrics",
    "ops.mitigate",
    "ops.postmortem",
    "ops.resolve",
    "ops.stack",
    "ops.triage",
    "organisation_layers.list",
    "organisation_layers.set",
    "pi_confidence_votes.cast",
    "pi_confidence_votes.list",
    "pi_objectives.create",
    "pi_objectives.get",
    "pi_objectives.list",
    "pi_objectives.update",
    "pi_risks.create",
    "pi_risks.get",
    "pi_risks.list",
    "pi_risks.update",
    "pipeline.create",
    "pipeline.get",
    "pipeline.list",
    "pm.baseline",
    "pm.charter",
    "pm.close",
    "pm.get",
    "pm.plan",
    "pm.route_gate",
    "pm.status",
    "portfolio.in_flight",
    "portfolio.recommend",
    "portfolio.recommendation_set_status",
    "portfolio.recommendations",
    "portfolios.create",
    "portfolios.get",
    "portfolios.list",
    "portfolios.update",
    "positions.chain",
    "positions.chart",
    "positions.close",
    "positions.create",
    "positions.delegate",
    "positions.escalate_for",
    "positions.get",
    "positions.list",
    "positions.revoke_delegation",
    "positions.update",
    "presence.list",
    "pricing.basis_create",
    "pricing.basis_get",
    "pricing.basis_list",
    "pricing.quote_compute",
    "pricing.quote_get",
    "pricing.quote_list",
    "pricing.template_get",
    "pricing.template_list",
    "pricing.template_set",
    "principles.create",
    "principles.dismiss_conflict",
    "principles.get",
    "principles.list",
    "principles.list_conflicts",
    "principles.transition",
    "principles.update",
    "procedures.convert_source",
    "procedures.create",
    "procedures.get",
    "procedures.ingest_batch",
    "procedures.ingest_process",
    "procedures.ingest_rdf",
    "procedures.ingest_sop",
    "procedures.list",
    "procedures.publish",
    "procedures.retire",
    "procedures.review_source",
    "procedures.update",
    "procedures.validate",
    "process_maps.create",
    "process_maps.get",
    "process_maps.list",
    "process_maps.publish",
    "process_maps.retire",
    "process_maps.update",
    "process_runs.start",
    "processes.create",
    "processes.get",
    "processes.list",
    "processes.publish",
    "processes.retire",
    "processes.update",
    "produce.asset",
    "produce.blueprints",
    "produce.brief",
    "produce.deck",
    "produce.deliver",
    "produce.demo_film",
    "produce.film_plan",
    "produce.film_storyboard",
    "produce.film_timeline",
    "produce.package",
    "produce.publish_youtube",
    "produce.qc",
    "produce.redesign",
    "produce.render",
    "produce.run",
    "produce.scene_plan",
    "produce.script",
    "produce.speech",
    "produce.still",
    "produce.storyboard",
    "produce.vo_pack",
    "produce.walkthrough",
    "programme_config.get",
    "programme_config.set",
    "programme_definition_jobs.set",
    "programme_lessons.list",
    "programme_lessons.propose",
    "programmes.baseline",
    "programmes.baseline_approve",
    "programmes.baselines_list",
    "programmes.create",
    "programmes.get",
    "programmes.list",
    "programmes.project_assign",
    "programmes.project_unassign",
    "programmes.refresh",
    "programmes.stream_create",
    "programmes.stream_list",
    "programmes.stream_matrix",
    "programmes.stream_retire",
    "programmes.update",
    "project_dependencies.create",
    "project_dependencies.delete",
    "project_dependencies.list",
    "project_requests.approve",
    "project_requests.clarify",
    "project_requests.create",
    "project_requests.definition_start",
    "project_requests.definition_synthesize",
    "project_requests.get",
    "project_requests.list",
    "project_requests.promote",
    "project_requests.reject",
    "project_requests.update",
    "projects.activate",
    "projects.archive",
    "projects.baseline",
    "projects.charter",
    "projects.children",
    "projects.clone",
    "projects.close",
    "projects.close_request",
    "projects.create",
    "projects.deliverable_create",
    "projects.deliverable_delete",
    "projects.deliverable_get",
    "projects.deliverable_start",
    "projects.deliverable_update",
    "projects.draft",
    "projects.execute",
    "projects.from_intent",
    "projects.get",
    "projects.pause",
    "projects.programme_meta",
    "projects.reopen",
    "projects.reorder_children",
    "projects.set_parent",
    "projects.update",
    "prompt_audits.check",
    "prompt_audits.get",
    "prompt_audits.list",
    "prompt_audits.start",
    "prompt_budgets.report",
    "prompt_findings.apply",
    "prompt_findings.decide",
    "prompt_findings.list",
    "prompt_recipes.activate",
    "prompt_recipes.create",
    "prompt_recipes.diff",
    "prompt_recipes.discard",
    "prompt_recipes.get",
    "prompt_recipes.list",
    "prompt_recipes.retire",
    "prompt_recipes.update",
    "proofs.attest",
    "proofs.catalogue",
    "proofs.get",
    "proofs.list",
    "proofs.record",
    "proofs.render",
    "proofs.reverify",
    "proposal.accept",
    "proposal.acceptance_get",
    "proposal.acceptance_list",
    "proposal.create",
    "proposal.get",
    "proposal.list",
    "proposal.send",
    "proposal.submit",
    "providers.list",
    "publish.start",
    "publish.status",
    "quality.score",
    "queues.position",
    "queues.team",
    "queues.working_set",
    "raci.assign",
    "raci.list",
    "raci.matrix",
    "raci.revoke",
    "refinements.list",
    "refinements.publish",
    "registers.create",
    "registers.delete",
    "registers.get",
    "registers.list",
    "registers.update",
    "repositories.create",
    "repositories.delete",
    "repositories.get",
    "repositories.link",
    "repositories.list",
    "repositories.unlink",
    "repositories.update",
    "requirements.compare",
    "requirements.create",
    "requirements.get",
    "requirements.list",
    "requirements.transition",
    "requirements.update",
    "research.analysis_decide",
    "research.analysis_get",
    "research.analysis_run",
    "research.analysis_spec",
    "research.appraisal_judge",
    "research.appraise_draft",
    "research.artifact_lookup",
    "research.book_query",
    "research.citation_verify",
    "research.claim_accept",
    "research.claim_link_evidence",
    "research.claim_list",
    "research.claim_propose",
    "research.claim_reject",
    "research.claim_supersede",
    "research.claim_trace",
    "research.contradictions",
    "research.corpus_add",
    "research.corpus_create",
    "research.corpus_get",
    "research.corpus_seal",
    "research.dedupe_cluster",
    "research.dedupe_list",
    "research.dedupe_resolve",
    "research.dedupe_run",
    "research.dedupe_runs",
    "research.evidence_capture",
    "research.evidence_get",
    "research.evidence_list",
    "research.evidence_snapshot",
    "research.evidence_snapshot_get",
    "research.evidence_snapshot_list",
    "research.export_verify",
    "research.extract_propose",
    "research.extraction_accept",
    "research.flow",
    "research.guideline_get",
    "research.guideline_register",
    "research.hash_profile_get",
    "research.hash_profile_verify",
    "research.import_create",
    "research.import_get",
    "research.locator_resolve",
    "research.manifest_build",
    "research.mapping_accept",
    "research.mapping_diff",
    "research.mapping_for_term",
    "research.mapping_get",
    "research.mapping_list",
    "research.mapping_propose",
    "research.media_search",
    "research.media_transcript",
    "research.object_add",
    "research.object_create",
    "research.object_get",
    "research.object_list",
    "research.object_revise",
    "research.observation_accept",
    "research.observation_list",
    "research.observation_propose",
    "research.observation_reject",
    "research.observation_supersede",
    "research.output_compile",
    "research.output_export",
    "research.output_export_list",
    "research.output_get",
    "research.output_prepare",
    "research.output_publish",
    "research.output_signoff",
    "research.output_supersede",
    "research.output_withdraw",
    "research.pack_get",
    "research.pack_install",
    "research.pack_list",
    "research.papers_search",
    "research.profile_activate",
    "research.profile_create",
    "research.profile_get",
    "research.profile_pin",
    "research.profile_version",
    "research.protocol_create",
    "research.protocol_get",
    "research.protocol_list",
    "research.protocol_lock",
    "research.protocol_version",
    "research.provenance_get",
    "research.provenance_set",
    "research.quarantine_list",
    "research.reliability_compute",
    "research.repo_capture",
    "research.repo_read",
    "research.repo_snapshot",
    "research.rights_check",
    "research.rights_get",
    "research.rights_set",
    "research.screen_adjudicate",
    "research.screen_assign",
    "research.screen_complete",
    "research.screen_conflicts",
    "research.screen_decide",
    "research.screen_decisions",
    "research.screen_policy_get",
    "research.screen_policy_set",
    "research.screen_queue",
    "research.screen_score",
    "research.screen_stages",
    "research.screen_unblind",
    "research.search_run",
    "research.search_run_get",
    "research.search_runs",
    "research.search_strategy",
    "research.snapshot_verify",
    "research.source_capture",
    "research.source_get",
    "research.source_register",
    "research.source_resolve",
    "research.surveillance_check",
    "research.verification_run",
    "research.web_capture",
    "retrieval.query",
    "retros.close",
    "retros.record_findings",
    "review.artifacts",
    "review.dismiss",
    "review.inbox",
    "review.reject",
    "review.remind",
    "review.request",
    "review.waive",
    "risks.dashboard",
    "roles.policy_get",
    "roles.policy_reset",
    "roles.policy_set",
    "run.gate",
    "runbooks.list",
    "runbooks.mark",
    "runs.abandon",
    "runs.ancestors",
    "runs.cancel",
    "runs.checkpoints_edit",
    "runs.checkpoints_get",
    "runs.context_get",
    "runs.create",
    "runs.finish",
    "runs.get",
    "runs.list",
    "runs.nudge",
    "runs.pause",
    "runs.regenerate",
    "runs.restart_plan",
    "runs.resume",
    "runs.start",
    "sales.advance",
    "sales.approve",
    "schedules.list",
    "schedules.upsert",
    "scientific_formal.translate",
    "scientific_formal.verify",
    "scientific_stats.confidence_interval",
    "scientific_stats.meta_analysis",
    "scientific_stats.trend",
    "sdr.conversation_export",
    "sdr.handover",
    "sdr.policy_get",
    "sdr.policy_set",
    "sdr.qualify",
    "search.query",
    "secrets.create",
    "secrets.delete",
    "secrets.get",
    "secrets.list",
    "secrets.rotate",
    "sequence.add_step",
    "sequence.create",
    "sequence.enroll",
    "sequence.get",
    "sequence.list",
    "sequence.run_step",
    "sequence.status",
    "service_endpoint.delete",
    "service_endpoint.get",
    "service_endpoint.list",
    "service_endpoint.set",
    "service_endpoint.test",
    "sheets.export",
    "sheets.import",
    "site.inventory_list",
    "site.plan",
    "site.publish",
    "site.publish_page",
    "site.verify",
    "sources.get",
    "sources.list",
    "speech.voices",
    "stakeholders.create",
    "stakeholders.delete",
    "stakeholders.get",
    "stakeholders.list",
    "stakeholders.profile_create",
    "stakeholders.profile_delete",
    "stakeholders.profile_list",
    "stakeholders.profile_update",
    "stakeholders.update",
    "storage.get",
    "storage.put",
    "storyboards.approve",
    "storyboards.asset_create",
    "storyboards.asset_delete",
    "storyboards.asset_list",
    "storyboards.asset_update",
    "storyboards.branches",
    "storyboards.create",
    "storyboards.diff",
    "storyboards.draft",
    "storyboards.events",
    "storyboards.export",
    "storyboards.fork",
    "storyboards.get",
    "storyboards.list",
    "storyboards.merge",
    "storyboards.panel_image",
    "storyboards.panel_rewrite",
    "storyboards.reorder",
    "storyboards.restore",
    "storyboards.snapshot_create",
    "storyboards.snapshot_delete",
    "storyboards.snapshot_list",
    "storyboards.snapshot_restore",
    "storyboards.update",
    "strategic_themes.create",
    "strategic_themes.get",
    "strategic_themes.list",
    "strategic_themes.update",
    "strategy.artefact_get",
    "strategy.artefact_list",
    "strategy.artefact_set",
    "strategy.brand_fact_by_research",
    "strategy.brand_fact_cite_research",
    "strategy.brand_fact_research",
    "strategy.brand_identity_set",
    "strategy.claim_add",
    "strategy.claim_by_research",
    "strategy.claim_cite_research",
    "strategy.claim_research",
    "strategy.claim_use",
    "strategy.icp_get",
    "strategy.icp_list",
    "strategy.icp_match",
    "strategy.icp_set",
    "strategy.persona_set",
    "strategy.segment_set",
    "strategy.set_create",
    "strategy.set_get",
    "strategy.set_list",
    "studio.caption_transcribe",
    "studio.caption_update",
    "studio.clip_regenerate",
    "studio.clip_renarrate",
    "studio.clip_voiceover",
    "studio.media_generate",
    "studio.media_import",
    "studio.media_list",
    "studio.presence_list",
    "studio.presence_report",
    "studio.preview_render",
    "studio.project_create",
    "studio.project_get",
    "studio.proposal_decide",
    "studio.propose",
    "studio.render_finalize",
    "studio.render_start",
    "studio.render_status",
    "studio.timeline_apply",
    "studio.timeline_create",
    "studio.timeline_get",
    "studio.timeline_restore",
    "studio.timeline_revert",
    "studio.timeline_revisions",
    "surfaces.show",
    "task_lists.create",
    "task_lists.delete",
    "task_lists.update",
    "tasks.create",
    "tasks.delete",
    "tasks.move",
    "tasks.update",
    "teams.create",
    "teams.get",
    "teams.list",
    "teams.update",
    "tenant_services.slot_sync_list",
    "tenant_services.slot_sync_replay",
    "tenants.get",
    "tenants.update_settings",
    "tool_authoring.draft",
    "tool_authoring.promote",
    "tool_authoring.review",
    "tool_authoring.test",
    "tool_authoring.validate",
    "tool_bindings.create",
    "tool_bindings.list",
    "tool_bindings.retire",
    "tool_bindings.update",
    "tool_calls.list",
    "toolkits.discover_mcp",
    "toolkits.import_openapi",
    "toolkits.list",
    "toolkits.publish",
    "toolkits.register_mcp",
    "tools.absence_probe",
    "tools.call",
    "tools.caller_matrix",
    "tools.contract_check",
    "tools.dispatch",
    "tools.drop_register",
    "tools.drop_sign",
    "tools.get",
    "tools.list",
    "tools.probe",
    "tools.progress",
    "tools.publish",
    "tools.resume",
    "tools.retire",
    "tools.usage",
    "trace_links.create",
    "trace_links.delete",
    "trace_links.list",
    "trace_links.view",
    "tranche_teams.add",
    "tranche_teams.list",
    "tranche_teams.remove",
    "tranches.authorise",
    "tranches.create",
    "tranches.delete",
    "tranches.list",
    "tranches.reopen",
    "tranches.resume",
    "tranches.retire",
    "tranches.review",
    "tranches.review_list",
    "tranches.update",
    "value_stream_budgets.create",
    "value_stream_budgets.get",
    "value_stream_budgets.list",
    "value_stream_budgets.update",
    "value_streams.create",
    "value_streams.get",
    "value_streams.list",
    "value_streams.update",
    "verify.command",
    "view_connections.create",
    "view_connections.delete",
    "view_connections.update",
    "view_objects.create",
    "view_objects.delete",
    "view_objects.update",
    "vo_lines.set",
    "wbs.cards_backfill",
    "wbs.create",
    "wbs.delete",
    "wbs.dependencies_list",
    "wbs.dependencies_set",
    "wbs.get",
    "wbs.list",
    "wbs.update",
    "webdesign.redesign",
    "webdesign.refine",
    "webhooks.create",
    "webhooks.delete",
    "webhooks.test",
    "webhooks.update",
    "webscraper.scrape_bulk",
    "webscraper.scrape_url",
    "work_package.pr_merge",
    "work_package.pr_open",
    "workers.leases",
    "workers.list",
    "workflow_runs.cancel",
    "workflow_runs.get",
    "workflow_runs.start",
    "workflow_traces.export",
    "workflows.create",
    "workflows.get",
    "workflows.list",
    "workflows.publish",
    "workflows.retire",
    "workflows.update",
    "youtube.caption",
    "youtube.client_get",
    "youtube.client_set",
    "youtube.connect",
    "youtube.consent_url",
    "youtube.disconnect",
    "youtube.playlist_add",
    "youtube.privacy",
    "youtube.retract",
    "youtube.status",
    "youtube.thumbnail",
    "youtube.token_import",
    "youtube.upload",
    "youtube.video_status",
    "youtube.video_update",
];

// @verify=PRB.4.1 conveyor#2064: the registry is exactly the declared set, and the grounding
// self-test proves the action map grounds every served action.
// @verify=endpoint-registry-mirror
// @verify=DECKMOTION.8
// @verify=FAB.P4.2
#[test]
fn the_registry_is_exactly_the_declared_set() {
    let registry = assert_registry_consistent().expect("the compiled registry is consistent");
    assert_eq!(registry.len(), EXPECTED.len(), "{:?}", registry.names());
    for name in EXPECTED {
        assert!(registry.get(name).is_some(), "missing action {name}");
    }
    let internal = registry
        .iter()
        .filter(|spec| spec.kind == ActionKind::Internal)
        .count();
    let external = registry
        .iter()
        .filter(|spec| spec.kind == ActionKind::External)
        .count();
    // S19 Part B adds 7 internal actions (4 `eval_runs.*`, 3 `eval_results.*`); S13 step 6 adds
    // 3 more (`workflow_runs.*`); S15 adds 10 (3 knowledge/memory + this step's 7 capability
    // actions); the RBAC pass adds 7 (`roles.*`, `invites.*`, `members.remove`); S13 step 8 adds
    // `agent.run` (internal) and `inference.chat` (external); S13 step 9 adds
    // `workflow_traces.export` (internal); S20 adds the six `eval_climbs.*` (internal) and the
    // regrade path (`eval_runs.regrade`, internal); S19 Part C adds `eval_runs.report`, the
    // three `eval_audits.*`, the two `eval_findings.*` and `eval_runs.export` (all internal).
    // S13 session 3 adds the four map WRITE actions (`process_maps.create|update|publish|
    // retire`) so a tenant can author a map and have it validated; before this only the two
    // reads existed and the domain validator was unreachable through the API.
    // The external count moves exactly once, at step 8 — every other addition is internal.
    // #92 adds `card_types.list` (internal, read): 289 → 290; T0 adds 15 internal actions
    // (the organisation spine): 290 → 305; #139 P3.1 adds the twelve media actions: 305 → 317;
    // #161 P3 adds `decks.render` (internal, write): 317 → 318; #182 slice A adds the five
    // `youtube.*` actions (internal): 318 → 323; slice B adds `youtube.upload|privacy|retract`:
    // 323 → 326; the work store (#156) adds five internal actions
    // (`documents.publish`, `documents.request_publish`, the three `documents.revision_*`):
    // 326 → 331. #174 adds `media.generate_image` (external): the external count has moved a second
    // time, 15 → 16, because it is the first action that calls a service AND stores what it returned.
    // #173 adds `produce.speech` and `media.transcribe` (both external): 331 → 333, external 16 → 18.
    // They are the first actions whose request carries a DOCUMENT's bytes (multipart) and the first
    // whose artefact is UTF-8 text rather than base64 — both mechanisms live in the engine.
    // #160 adds `inference_endpoint.get|set` (both internal): internal 331 → 333; external stays 18.
    // T1 adds the 27 plan-spine actions (wbs/baselines/registers/dependencies/in_flight/
    // tranches/benefits/cadences/stakeholders), all internal: internal 333 → 360; external stays 18.
    // #170 adds the six `ops.*` reads (internal, read): 360 → 366. The external count stays at 18 —
    // they call the cluster API through `conveyor-ops`, not a declared external service.
    // #171 adds the three `ops.*` writes (internal, destructive): 366 → 369; T2 adds the eleven
    // decision-ladder actions (decision_policies.* 3, refinements.* 2, laya_configs.* 2,
    // ladder.record|evaluate|list|apply_draft 4), all internal: 369 → 380; external stays 18.
    // #245 adds `documents.preview` and `documents.return` (internal): 380 → 382.
    // #163 adds `produce.script` (internal): 382 → 383; external stays 18.
    // #172 adds the three host actions (internal; one destructive, two reads): 383 → 386;
    // external stays 18 — they call the host agent over ssh, not a declared external service.
    // #282 adds `approval_policies.list|get|set` (internal): 392 → 395; external stays 18.
    // T3 adds the six PM actions (all internal): 386 → 392.
    // #305 adds the fourteen MSP edit/read actions, all internal: 395 -> 409; external stays 18.
    // #154 adds `analyse.site` (internal, read): 409 -> 410; external stays 18.
    // #164 adds `analyse.video` (internal, read): 410 -> 411; external stays 18.
    // #303 adds `benefits.retire` and `tranches.retire` (internal): 411 -> 413; external stays 18.
    // #295 adds `cards.ledger_append` (write) and `cards.ledger_list` (read), both internal:
    // 413 -> 415; external stays 18.
    // T9 (#81) adds the twenty-six architecture actions, all internal: 415 -> 441; external
    // stays 18 (they read and write this tenant's own repository, never an external service).
    // #76 adds `tools.call` (internal): 441 -> 442; external stays 18.
    // #366 adds `sheets.export` (write) and `sheets.import` (read), both internal: 442 -> 444;
    // external stays 18 — the workbook is produced and parsed in this process.
    // #75 (T4) adds the four `coach.*` actions, all internal: 444 -> 448; external stays 18 —
    // the coach reads and writes this tenant's own rows and starts runs of its own processes.
    // T14 (#83) adds `toolkits.publish`, `tools.probe` and `tools.usage`, all internal:
    // 448 -> 451; external stays 18 — they read and write this tenant's own toolkit
    // catalogue, and the probe's destination is configuration, not a declared action.
    // #385 adds `architecture.maturity_list`, `architecture.skills_list` and
    // `architecture.board_list`, all internal reads: 451 -> 454; external stays 18.
    // T11 (#84) adds eight `metrics.*` actions, all internal: 454 -> 462; external stays 18.
    // T16 (#85) adds five `procedures.*` actions, all internal: 462 -> 467; external stays 18.
    // #450 moves the four V1 displays onto conveyor state (`artifacts.list` over the document
    // store, `billing.summary` over the ledger, `workers.list`/`providers.list` over the queue
    // and host registry) and retires `graphs.list` with the service it described: internal
    // 473 -> 477, external 18 -> 13. Every remaining external destination is a Rust service.
    // #462 adds `programmes.refresh` (internal, idempotent write): 477 -> 478; external stays 13 —
    // it applies the image's embedded programme seed to this tenant, never an external service.
    // #508 adds six internal actions (the three project transitions, `projects.baseline`,
    // `projects.programme_meta`, `tranches.authorise`): 478 -> 484; external stays 13.
    // #511 adds three internal actions (`programmes.baseline|baseline_approve|baselines_list`):
    // 484 -> 487; external stays 13.
    // #511's rework path adds two internal actions (`projects.charter|reopen`): 487 -> 489;
    // external stays 13.
    // #524 (U4) adds one internal action (`projects.close_request`, the programme's closure
    // request that opens the closure gate): 489 -> 490; external stays 13.
    // v1-w1c-4 adds the five `decision_options.*` actions (create/update/publish/refine/get),
    // all internal: 515 -> 520; external stays 14 — they author this tenant's own options.
    // #15 (S21 step 3) adds five internal actions (`prompt_recipes.create|get|list|activate|retire`):
    // 520 -> 525; external stays 14.
    // #560 (T14) adds five external reads — `scientific_stats.meta_analysis|confidence_interval|`
    // `trend` and `scientific_formal.translate|verify`: internal stays 495, external 13 -> 18.
    // #77 T5 adds one internal action (`proofs.render`, served through the same external
    // `/api/proofs` route): 606 -> 607; external stays 25.
    // #842 adds two internal actions (`feedback.create|list`, the tenant's platform feedback):
    // 607 -> 609; external stays 25.
    // #859 adds one internal action (`proofs.attest`): 609 -> 610; external stays 25.
    // #854 T16 adds the SOP batch intake (`procedures.ingest_batch`): 610 -> 611 internal.
    // #935 adds two internal actions (`cards.spec_get|spec_put`): 611 -> 613; external stays 25.
    // #958 adds one internal action (`procedures.convert_source`): 613 -> 614; external stays 25.
    // #976 adds one internal action (`tools.contract_check`, the contract-test instrument):
    // 614 -> 615; external stays 25.
    // T20 U1 (#1130) adds the six `positions.*` actions — create|update|close|get|list|chart,
    // all internal: 615 -> 621; external stays 25.
    // T20 U3 (#1141) adds the four `raci.*` actions — assign|revoke|list|matrix, all internal:
    // 621 -> 625; external stays 25.
    // T20 U2 (#1136) adds the eight seat-authority actions — positions.chain|escalate_for|
    // delegate|revoke_delegation and authority.grant|revoke|list|resolve, all internal:
    // 625 -> 633; external stays 25.
    // #1213 adds `architecture.waivers_list` (internal): 633 -> 634; external stays 25.
    // #1243 adds one internal action (`architecture.artifacts_retire`): 634 -> 635 internal;
    // external stays 25.
    // T20 U4 (#1169) adds the ten collaboration-layer actions — `collaboration.request|answer|
    // list`, `messages.open_thread|post|list|resolve` and `queues.position|working_set|team`,
    // all internal: 635 -> 645; external stays 25.
    // #1257 (U8) adds the four `portfolios.*` actions (internal): 645 -> 649; external stays 25.
    // #1259 (U2) adds two internal actions (`presence.list`, `runs.nudge`): 649 -> 651;
    // external stays 25.
    // #1258 adds two internal actions (`andon.state|andon.history`, the scoped cord's reads):
    // #1259 (U2) adds `presence.list` and `runs.nudge` (internal), on top of main's
    // workers.leases and #1308's coach.list/lessons.get/lessons.list: 658 internal + 25
    // external = 683. #1388 (U9) adds three internal actions — `incidents.list`,
    // `runbooks.mark` and `runbooks.list` — #1420 adds six internal `dev.*` composition
    // actions, and T13 (#1452) adds the internal `actions.available` read: 668 internal +
    // 25 external = 693. The action dump was regenerated from this same registry.
    // #1591 (T10, MSP U2) adds four internal actions — `governed_assets.bind_benefit`,
    // `governed_assets.unbind_benefit`, `benefits.dependency_add` and
    // `benefits.dependency_list`: 672 internal + 25 external = 697.
    // #1592 (T10, MSP U3) adds six internal programme-stream actions — `stream_create`,
    // `stream_list`, `stream_retire`, `project_assign`, `project_unassign`, `stream_matrix`:
    // 678 internal + 25 external = 703.
    // #1593 (T9, MSP U4) adds five internal architecture iteration actions — `iterations_create`,
    // `iterations_list`, `iterations_get`, `iterations_focus_set`, `iterations_focus_clear`:
    // 683 internal + 25 external = 708.
    // #1606 adds the internal `capability_agents.usage` report: 684 internal + 25 external = 709.
    // #1735 P3 adds three internal `benchmark_sandbox.*` tools, dispatched through the detached
    // handler: 733 -> 736 internal, 30 external; 766 total.
    // #1804 adds eight internal storyboard actions (`storyboards.*` seven and `vo_lines.set`)
    // #1725 (M5T) adds 14 internal actions (service_endpoint.*, produce.*,
    // analyse.inspect|assess|extract_frames, media.generate_video) and removes the external
    // inference_endpoint.get|set; #1693 adds the internal verify.command; main's review.* family
    // joins at the 2026-12-11 merge. The base `a2c2b72af4` is 821 internal + 37 external
    // (858). #1749 (M5V) adds 24 internal studio/media actions: 845 internal + 37 external
    // (882). Main's five net additions (`app_review.capture|start|report`, produce.blueprints,
    // produce.run; `tools.publish` replaces the internal `tool_authoring.publish`, net zero)
    // join at this merge: 850 internal + 37 external = 887. Main's later lanes add #2030's
    // internal service_endpoint.test, #1953/#1802's nine internal actions, #1976's internal
    // decks.animate, #1811's tools.publish rename (net zero) and #1979's seven internal blog
    // actions: 857 internal + 37 external = 894. #2188 adds the internal storyboards.export
    // read, #2122 the internal review.artifacts read, and #2318 (U1) the six §10.4 named
    // verbs: 865 internal + 37 external = 902. #2089 adds the internal
    // architecture.types_create and architecture.artifacts_delete at the 2026-12-12 merge:
    // 867 internal + 37 external = 904. #2331 (U2) adds the nine §10.4 production, benefits
    // and capabilities verbs (eight internal, one external) at this merge: 875 internal + 38
    // external = 913. #2276, #2345 and main's decks additions land together here, then #2347's
    // two internal `webdesign.*` actions, #2423's internal `proofs.catalogue`, the #2359 lane's
    // internal `run.gate` and `tools.progress` actions, the #2418 lane's three internal per-clip
    // studio operations (`studio.clip_regenerate|clip_renarrate|clip_voiceover`), #2416's
    // narration and audiobook actions, #2409's internal `media.inspect_app` action, #2588's nine
    // external `coding_workspaces.*` actions, conveyor#2568's two internal conversation
    // actions, and #2377's capability/domain, site, lead, email and book actions at the
    // 2026-12-15 merge. Counts regenerated by check-registry-invariants.py.
    // Batch A fold: the carrier's 1,545 actions (1,440 internal + 105 external) plus the
    // agent-plan round's three internal actions (authoring.promote_source,
    // tenant_services.slot_sync_list, tenant_services.slot_sync_replay).
    assert_eq!((internal, external), (1443, 105));
    println!(
        "registry: {} actions ({} internal, {} external), all consistent",
        registry.len(),
        internal,
        external
    );
}

// #2436: the analysis family also carries the three stored-analysis verbs; the analysis A/B
// scenario id is bound to compare_refuses_unstored_or_incomparable in analyse_actions.rs.
#[test]
fn the_analysis_family_is_the_twelve_declared_verbs() {
    let registry = assert_registry_consistent().expect("the compiled registry is consistent");
    let mut names: Vec<&str> = registry
        .names()
        .into_iter()
        .filter(|name| name.starts_with("analyse."))
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "analyse.app",
            "analyse.assess",
            "analyse.brand",
            "analyse.brand_extract",
            "analyse.compare",
            "analyse.content",
            "analyse.design_tokens",
            "analyse.environment",
            "analyse.extract_frames",
            "analyse.fixes_rank",
            "analyse.icp",
            "analyse.inspect",
            "analyse.ocr",
            "analyse.report",
            "analyse.report_pdf",
            "analyse.site",
            "analyse.video",
            "analyse.vision",
        ],
        "SPEC_V2 §10.4's six verbs, the S11 analysis actions, the stored-analysis verbs (#2436), the brand/ICP extraction verbs, and the demo-film design-tokens and environment probes (#2711)"
    );
}

/// Recompute the contract hash from the OpenAPI operation's own members. This is the
/// "$ref-resolved operation" leg of property (b).
fn hash_from_operation(operation: &Value) -> String {
    let canonical = json!({
        "name": operation["x-action-name"],
        "version": operation["x-action-version"],
        "kind": operation["x-action-kind"],
        "scopes": operation["x-action-scopes"],
        "idempotent": operation["x-action-idempotent"],
        "timeout_ms": operation["x-action-timeout-ms"],
        "effect": operation["x-action-effect"],
        "confirm": operation["x-action-confirm"],
        "tenancy": operation["x-action-tenancy"],
        "input": operation["requestBody"]["content"]["application/json"]["schema"]["properties"]["input"],
        "output": operation["responses"]["200"]["content"]["application/json"]["schema"]["properties"]["output"],
    });
    sha256_hex(&serde_json::to_vec(&canonical).expect("canonical JSON"))
}

#[test]
fn one_value_projects_three_identical_hashes() {
    let registry = registry();
    // S4-D6: the manifest is role-filtered — an action a role cannot call is absent — so the
    // sample set is every role, not the owner's alone. `studio.propose` declares the
    // machine-only `studio:propose` scope (M5V §9.1: "never a tenant viewer"), so it appears on
    // `Role::KataExecutor`'s manifest and nowhere else; a one-role sample would leave it
    // unprojected and the property unproven for it.
    let manifests: Vec<(Role, Vec<Value>)> = Role::ALL
        .into_iter()
        .map(|role| (role, registry.manifest(role)))
        .collect();
    for spec in registry.iter() {
        let hash = spec.spec_hash();
        for (role, manifest) in &manifests {
            let present = manifest
                .iter()
                .any(|entry| entry["name"] == spec.name.as_ref());
            assert_eq!(
                present,
                spec.permits(*role),
                "{} must appear on exactly the roles that hold its scopes ({role:?})",
                spec.name
            );
        }
        let entry = manifests
            .iter()
            .find_map(|(_, manifest)| {
                manifest
                    .iter()
                    .find(|entry| entry["name"] == spec.name.as_ref())
            })
            .unwrap_or_else(|| panic!("{} is not in any role's manifest", spec.name));
        assert_eq!(entry["spec_hash"], hash, "manifest hash for {}", spec.name);

        let operation = operation_json(spec);
        assert_eq!(
            operation["x-action-spec-hash"], hash,
            "operation hash for {}",
            spec.name
        );
        assert_eq!(
            hash_from_operation(&operation),
            hash,
            "the operation's own fields do not reproduce the hash for {}",
            spec.name
        );
        assert_eq!(
            operation["requestBody"]["content"]["application/json"]["schema"]["properties"]["input"],
            spec.input_schema()
        );
        assert_eq!(
            operation["responses"]["200"]["content"]["application/json"]["schema"]["properties"]["output"],
            spec.output_schema()
        );

        let tool = conveyor_actions::mcp::tool_json(spec);
        assert_eq!(
            tool["_meta"]["x-spec-hash"], hash,
            "MCP tool hash for {}",
            spec.name
        );
        assert_eq!(
            tool["inputSchema"],
            conveyor_actions::mcp::tool_input_schema(spec)
        );
        // The tool adds one argument to the action's own schema, and only where an approval is
        // bound to a target (@verify=DECIDE.13).
        let mut own = tool["inputSchema"].clone();
        let named = own["properties"]
            .as_object_mut()
            .and_then(|properties| properties.remove("_approval_id"));
        assert_eq!(
            named.is_some(),
            spec.approval_target.is_some(),
            "{}",
            spec.name
        );
        assert_eq!(own, spec.input_schema(), "{}", spec.name);
        assert_eq!(
            tool["outputSchema"],
            conveyor_actions::mcp::tool_output_schema(&spec.output_schema()),
            "the MCP tool outputSchema names the invocation envelope (or the problem document)"
        );
        assert_eq!(tool["outputSchema"]["type"], "object");
        assert_eq!(tool["name"], spec.mcp_name());
    }
}

#[tokio::test]
async fn schema_invalid_input_is_rfc_9457_with_populated_errors_and_never_a_500() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The gate's exact request: `{"input":{}}` misses user_id and role.
    let (status, body) = running
        .invoke(
            "members.set_role",
            "dev:alice",
            json!({}),
            Some("\"1\""),
            None,
            Some("rid-invalid"),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input");
    assert_eq!(body["status"], 422);
    let errors = body["errors"].as_array().expect("errors[] is populated");
    let fields: Vec<&str> = errors
        .iter()
        .filter_map(|error| error["field"].as_str())
        .collect();
    assert!(fields.contains(&"user_id"), "{fields:?}");
    assert!(fields.contains(&"role"), "{fields:?}");
    assert_eq!(
        body["instance"],
        "/api/actions/members.set_role/invocations"
    );

    // A wrong type is an error, not a 500 either.
    let (status, body) = running
        .invoke(
            "members.set_role",
            "dev:alice",
            json!({"user_id": 7, "role": "admin"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(body["errors"].as_array().is_some_and(|e| !e.is_empty()));

    // An unknown action is the fallback's `action-not-found`. `boards.create` is the
    // permanent example: S5-D5 says no such action exists (a project's board is created by
    // `projects.create`), so no later slice can make this name registered. `cards.move` was
    // the original choice and S05b registered it.
    let (status, body) = running
        .invoke("boards.create", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "action-not-found");

    // A stale precondition is 412 and names the current version.
    let (status, body) = running
        .invoke(
            "members.set_role",
            "dev:alice",
            json!({"user_id": seeded.user_id, "role": "admin"}),
            Some("\"99\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{body}");
    assert_eq!(body["type"], "precondition-failed");
    assert!(body["detail"].as_str().unwrap().contains('1'), "{body}");

    running.shutdown().await;
}

#[tokio::test]
async fn a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;

    // Bob's department, created inside dev-b's scope.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, bob.tenant)
        .await
        .expect("scope dev-b");
    let foreign_department: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO department (tenant_id, name) VALUES ($1, 'finance') RETURNING id",
    )
    .bind(bob.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert dev-b department");
    tx.commit().await.expect("commit");

    let running = support::Running::start(&pg).await;

    // Same for a foreign member: bob's user id must be absent inside dev-a.
    let (status, body) = running
        .invoke(
            "members.set_role",
            "dev:alice",
            json!({"user_id": bob.user_id, "role": "admin"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    // A foreign parent department must not reach the single-column FK.
    let (status, body) = running
        .invoke(
            "departments.create",
            "dev:alice",
            json!({"name": "engineering", "parent_id": foreign_department}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");

    // And nothing was written into dev-a. The count runs INSIDE dev-a's scope: under FORCE
    // RLS an unscoped count is 0 for every tenant, so an unscoped assertion would pass
    // whether or not the row was written — the exact vacuous check this replaces.
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope dev-a");
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM department")
        .fetch_one(&mut *tx)
        .await
        .expect("count departments in dev-a");
    tx.commit().await.expect("commit");
    assert_eq!(count.0, 0, "the foreign parent must not have created a row");

    running.shutdown().await;
}

/// Seed a machine principal (`kind = service`) holding the synthetic tenant-admin role.
///
/// `members.set_role` refuses `kata_executor` to a human, so the row is written directly — the
/// shape migration 0038 provisions for a connector's service account. This is the principal
/// whose role surface carries the machine-only `studio.propose`.
async fn seed_machine_executor(
    pg: &support::Pg,
    seeded: &support::Seeded,
    login: &str,
) -> uuid::Uuid {
    let subject = format!("dev:{login}");
    let user_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ($1, $2, $3, 'service')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET kind = excluded.kind
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(login)
    .fetch_one(&pg.owner)
    .await
    .expect("insert the machine executor");
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the machine membership");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'kata_executor')
         ON CONFLICT (tenant_id, user_id) DO UPDATE SET role = excluded.role",
    )
    .bind(seeded.tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the machine executor's membership");
    tx.commit().await.expect("commit the machine membership");
    user_id
}

#[tokio::test]
async fn the_manifest_is_role_filtered_and_answers_304_on_a_matching_etag() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let response = reqwest::Client::new()
        .get(format!("{}/api/actions", running.base()))
        .bearer_auth("dev:alice")
        .send()
        .await
        .expect("manifest");
    assert_eq!(response.status(), 200);
    let etag = response
        .headers()
        .get("etag")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .expect("the manifest carries an ETag");
    let body: Value = response.json().await.expect("manifest JSON");
    let owner: BTreeSet<String> = body["actions"]
        .as_array()
        .expect("actions[]")
        .iter()
        .map(|entry| entry["name"].as_str().expect("a manifest name").to_owned())
        .collect();
    // The owner's manifest is the admin role's exact surface — NOT every registered action.
    // `studio.propose` declares the machine-only `studio:propose` scope (M5V §9.1: an AI job
    // binding proposes, never a tenant viewer), so an owner who is a person must not see it.
    let admin_surface: BTreeSet<String> = registry()
        .permitted(Role::Admin)
        .map(|spec| spec.name.to_string())
        .collect();
    assert_eq!(
        owner, admin_surface,
        "an admin's manifest is exactly the admin surface"
    );
    assert!(
        !owner.contains("studio.propose"),
        "studio:propose belongs to a machine binding, never a tenant viewer: {owner:?}"
    );

    let second = reqwest::Client::new()
        .get(format!("{}/api/actions", running.base()))
        .bearer_auth("dev:alice")
        .header("if-none-match", &etag)
        .send()
        .await
        .expect("manifest 304");
    assert_eq!(second.status(), 304);

    // The machine-scope door, positively: the synthetic tenant-admin's manifest carries
    // `studio.propose`, and its surface is exactly the actions `KataExecutor` holds. A role
    // predicate that hid the action, or a route that ignored the session's role, fails here as
    // a concrete set mismatch rather than an unexplained absence.
    seed_machine_executor(&pg, &seeded, "svc").await;
    let response = reqwest::Client::new()
        .get(format!("{}/api/actions", running.base()))
        .bearer_auth("dev:svc")
        .send()
        .await
        .expect("machine manifest");
    assert_eq!(response.status(), 200);
    let machine_body: Value = response.json().await.expect("machine manifest JSON");
    let machine: BTreeSet<String> = machine_body["actions"]
        .as_array()
        .expect("actions[]")
        .iter()
        .map(|entry| entry["name"].as_str().expect("a manifest name").to_owned())
        .collect();
    let executor_surface: BTreeSet<String> = registry()
        .permitted(Role::KataExecutor)
        .map(|spec| spec.name.to_string())
        .collect();
    assert_eq!(
        machine, executor_surface,
        "the machine executor's manifest is exactly the KataExecutor surface"
    );
    assert!(
        machine.contains("studio.propose"),
        "studio.propose must be on the machine executor's manifest: {machine:?}"
    );

    running.shutdown().await;
}

/// CONTRACT §3: a creation returns `201` and the created representation's `ETag`, for S04's
/// actions as much as for S05's.
#[tokio::test]
async fn departments_create_answers_201_with_the_created_version_as_etag() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, headers, body) = running
        .invoke_full(
            "departments.create",
            "dev:alice",
            json!({"name": "Platform"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        headers.get("etag").map(String::as_str),
        Some("\"1\""),
        "{headers:?}"
    );
    assert_eq!(body["output"]["name"], "Platform");
    assert_eq!(body["output"]["version"], 1);

    running.shutdown().await;
}

/// CONTRACT §20 under the connector standard (S06d): a machine channel reaches the eval
/// instrument's read surface and **nothing that signs, starts, labels or exposes the held-out
/// split**.
///
/// This is stronger than the old `AGENT_TOOLS` assertion in the direction that matters now:
/// a tenant-admin can grant a machine an action through `channels.policy_set`, so "absent from
/// a list" is no longer enough. Every held-out action is asserted `machine_forbidden()`, which
/// no stored grant can override.
#[test]
fn no_eval_signoff_or_answer_key_action_is_machine_reachable() {
    let registry = assert_registry_consistent().expect("the compiled registry is consistent");
    let authority = conveyor_auth::ChannelAuthority::new("mcp", None, Default::default());

    /// The nine the slices' §5 admit: the instrument's read surface plus case authoring.
    const REACHABLE: [&str; 9] = [
        "eval_audits.get",
        "eval_cases.create",
        "eval_cases.list",
        "eval_findings.list",
        "eval_results.list",
        "eval_runs.get",
        "eval_runs.report",
        "evals.get",
        "evals.list",
    ];

    let mut eval_actions: Vec<&str> = Vec::new();
    for spec in registry.iter() {
        if !spec.name.starts_with("eval") {
            continue;
        }
        eval_actions.push(spec.name.as_ref());
        if REACHABLE.contains(&spec.name.as_ref()) {
            assert!(
                spec.permits_channel(&authority),
                "{} is one of the nine the slice admits and must be in the MCP default",
                spec.name
            );
            // The default is an elevation, not a lie: the machine's role must really hold the
            // scopes the action declares, or the tool would be listed and then refused.
            assert!(
                spec.permits(Role::KataExecutor),
                "{} is offered to the agent, so KataExecutor must hold its scopes ({:?})",
                spec.name,
                spec.scopes
            );
        } else {
            assert!(
                !spec.permits_channel(&authority),
                "{} must not be machine-reachable: a machine may read an eval but never sign one, \
                 start a run, or read a held-out trace",
                spec.name
            );
        }
    }
    assert_eq!(
        eval_actions.len(),
        42,
        "the eval surface is S19's 26 actions plus S20's six `eval_climbs.*`, the regrade path \
         (`eval_runs.regrade`), Part C's report (`eval_runs.report`) and the two one-shot \
         output grades the SOP judge uses (`eval_grades.create|get`, 0034): {eval_actions:?}"
    );

    // The floor: these must be refused even when a tenant-admin stores `allowed = true`.
    let widened = conveyor_auth::ChannelAuthority::new(
        "mcp",
        None,
        [("eval_signoffs.decide".to_owned(), true)]
            .into_iter()
            .collect(),
    );
    for name in [
        "eval_signoffs.request",
        "eval_signoffs.decide",
        "eval_runs.start",
        "eval_runs.cancel",
        "eval_results.get",
        "eval_results.label",
        "eval_runs.export",
        // S06d: the administration surfaces a connector can never hold, even by tenant grant.
        "roles.policy_set",
        "invites.create",
        "members.set_role",
        "departments.create",
        "webhooks.create",
        "boards.set_member",
        "secrets.get",
        "tenants.update_settings",
        "schedules.upsert",
        "catalogues.import",
        "jobs.retry",
        "workflows.publish",
    ] {
        let spec = registry.get(name).expect("registered");
        assert!(
            spec.machine_forbidden(),
            "{name} must be machine-forbidden, not merely absent from a default"
        );
        assert!(
            !spec.permits_channel(&widened),
            "{name} must stay refused even when a tenant grant names it"
        );
    }

    // A tenant-admin CAN widen the machine's action set through `channels.policy_set` — that is
    // the owner ruling — but only inside the floor. `round` is `evals:write`, which KataExecutor
    // holds, so a stored grant admits it; the sign-off stays out.
    let round = registry.get("eval_climbs.round").expect("registered");
    assert!(
        !round.permits_channel(&authority),
        "eval_climbs.round is not in the compiled MCP default"
    );
    let widened_round = conveyor_auth::ChannelAuthority::new(
        "mcp",
        None,
        [("eval_climbs.round".to_owned(), true)]
            .into_iter()
            .collect(),
    );
    assert!(
        round.permits_channel(&widened_round),
        "a stored grant may add an evals:write action"
    );

    // The scopes: approve is a person's, so the synthetic machine admin must not hold it — which
    // is what makes `eval_runs.start` and every sign-off unreachable by scope as well as by list.
    assert!(!conveyor_actions::Scope::EvalsApprove.granted_to(Role::KataExecutor));
    assert!(conveyor_actions::Scope::EvalsApprove.granted_to(Role::Admin));
    // …while the two the nine declare really are the machine's.
    assert!(conveyor_actions::Scope::EvalsRead.granted_to(Role::KataExecutor));
    assert!(conveyor_actions::Scope::EvalsWrite.granted_to(Role::KataExecutor));

    // No count literal: the agent surface must stay exactly the compiled default list, and every
    // default must be a registered action the floor admits (the assertions above prove that).
    assert_eq!(
        conveyor_actions::channel::MCP_DEFAULT_ACTIONS.len(),
        conveyor_actions::channel::MCP_DEFAULT_ACTIONS
            .iter()
            .collect::<BTreeSet<_>>()
            .len(),
        "the MCP default list must not repeat an action"
    );
    for name in conveyor_actions::channel::MCP_DEFAULT_ACTIONS {
        assert!(
            registry.get(name).is_some(),
            "the MCP default {name} is not a registered action"
        );
    }
}

/// S16 gate 5: the audit cannot edit what it audits. A compile-time registry assertion — the
/// slice's original SQL queried a column (`action_registry.scopes`) that does not exist.
#[test]
fn no_prompt_action_holds_processes_write() {
    for spec in conveyor_actions::registry()
        .iter()
        .filter(|spec| spec.name.starts_with("prompt_"))
    {
        assert!(
            !spec
                .scopes
                .contains(&conveyor_actions::Scope::ProcessesWrite),
            "{} audits processes and must not hold processes:write",
            spec.name
        );
    }
}

/// The tenant's meta-role × action matrix (SPEC_V2 §6.7) is tenant data behind the
/// organisation scopes: a read is `organisation:read`, the governance write is
/// `organisation:write`, and neither is destructive. The write follows the module's own
/// convention — no approval gate — because the matrix decides authority, it does not act.
#[test]
fn job_authority_actions_hold_the_organisation_scopes() {
    let registry = registry();

    let get = registry
        .get("job_authorities.get")
        .expect("job_authorities.get is registered");
    assert_eq!(get.scope_names(), vec!["organisation:read"]);
    assert_eq!(get.kind, ActionKind::Internal);
    assert_eq!(get.effect, conveyor_actions::Effect::Read);

    let set = registry
        .get("job_authorities.set")
        .expect("job_authorities.set is registered");
    assert_eq!(set.scope_names(), vec!["organisation:write"]);
    assert_eq!(set.kind, ActionKind::Internal);
    assert_eq!(set.effect, conveyor_actions::Effect::Write);
}

/// The coverage gate reads `docs/design/data/actions.json`, never a source grep: a spec built
/// through a helper (`chat_spec("completions.create")`) is invisible to a regex. This test is
/// the binding between the committed file and the compiled registry — regenerate with
/// `conveyor admin actions dump --json --out docs/design/data/actions.json`.
#[test]
fn committed_action_dump_matches_the_registry() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/design/data/actions.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let document: Value = serde_json::from_str(&raw).expect("actions.json is a JSON document");
    let committed: Vec<String> = document["actions"]
        .as_array()
        .expect("actions.json has an `actions` array")
        .iter()
        .map(|value| value.as_str().expect("every action is a string").to_owned())
        .collect();
    let mut expected: Vec<String> = registry().names().into_iter().map(str::to_owned).collect();
    expected.sort_unstable();
    assert_eq!(
        committed, expected,
        "docs/design/data/actions.json is stale; run \
         `conveyor admin actions dump --json --out docs/design/data/actions.json`"
    );
}

/// The register read accepts the bare filters the record harness sends.
///
/// Regression measured at the post-merge head: every input to `registers.list` was refused
/// 422 ("the input does not match the action schema"), which blocked the promotion replay and
/// every check that reads the register. The harness always sends a scope; a bare `{}` is
/// refused by the same rule the handler enforces (see `registers_list_schema_names_exactly_one_scope`).
#[test]
fn registers_list_accepts_its_filters() {
    let spec = registry()
        .get("registers.list")
        .expect("registers.list is registered");
    let schema = spec.input_schema();
    for input in [
        json!({"project_id": "01a1d039-0d24-7d16-ae52-4841e96ccfac"}),
        json!({"programme_id": "01a1d039-0d24-7d16-ae52-4841e96ccfac"}),
    ] {
        let errors = validate_input(&schema, &input);
        assert!(
            errors.is_empty(),
            "input {input} refused: {}",
            serde_json::to_string_pretty(&serde_json::to_value(&errors).unwrap_or_default())
                .unwrap_or_default()
        );
    }
}

/// Every recorded governance input still matches its action's schema.
///
/// The promotion journal is the replay source for the programme record. An action whose
/// schema starts refusing a recorded input breaks the replay without any test noticing —
/// the 2026-11-23 register regression did exactly that (`registers.list` refused every
/// filter, and the replay could not read the register back). This walks the committed
/// journal, validates each entry's input file against the action's input schema, and
/// fails with the action and file named.
#[test]
fn journal_inputs_match_their_action_schemas() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let journal = root.join("docs/evidence/record/journal.jsonl");
    let text = std::fs::read_to_string(&journal)
        .unwrap_or_else(|error| panic!("read {}: {error}", journal.display()));
    let mut checked = 0usize;
    let mut refused: Vec<String> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let entry: Value = serde_json::from_str(line)
            .unwrap_or_else(|error| panic!("journal line {}: {error}", index + 1));
        let Some(action) = entry.get("action").and_then(Value::as_str) else {
            // The first record is the journal header, not an act.
            continue;
        };
        let input_path = entry
            .get("input")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("journal line {}: {action} has no input path", index + 1));
        let path = root.join(input_path);
        let raw = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let mut input: Value = serde_json::from_str(&raw)
            .unwrap_or_else(|error| panic!("parse {}: {error}", path.display()));
        // The promotion replay resolves a `wbs.update` node from the entry's natural key
        // (`wbs-accept:<project id>:<title>`) and injects the id before invoking the action
        // (`scripts/promote-record.py`, `remap_payload`). The journal therefore stores the
        // human's input, not the resolved payload; the test supplies the placeholder the
        // replay would resolve, so the schema is still checked against every other field.
        if action == "wbs.update" && input.get("id").is_none() {
            input["id"] = json!("00000000-0000-0000-0000-000000000000");
        }
        // projects.reopen gained the measured `cost` and `scope` fields (conveyor#2633). The
        // journal keeps the recording-time input; the replay supplies the same labelled
        // historical note for an older row (`scripts/promote-record.py`, `remap_payload`), so
        // the schema is checked against every other field and the journal is never edited.
        if action == "projects.reopen" {
            let natural_key = entry
                .get("natural_key")
                .and_then(Value::as_str)
                .unwrap_or("project:reopen:<project id>");
            let blank = |input: &Value, field: &str| {
                input
                    .get(field)
                    .and_then(Value::as_str)
                    .is_none_or(|value| value.trim().is_empty())
            };
            if blank(&input, "cost") {
                input["cost"] = json!(format!(
                    "unmeasured: historical record replay of {natural_key}; the recorded reopen carried no measured cost"
                ));
            }
            if blank(&input, "scope") {
                input["scope"] = json!(format!(
                    "historical record replay of {natural_key}; the recorded reopen carried no scope"
                ));
            }
        }
        // The union renamed the lane's programme lessons register out of SPEC §D36's
        // `lessons.*` family; the journal keeps the recording-time name, and the schema the
        // replay actually sends is the merged action's (see `WIRE_ACTION` in
        // `scripts/promote-record.py`).
        let wire = match action {
            "lessons.propose" => "programme_lessons.propose",
            other => other,
        };
        let spec = registry()
            .get(wire)
            .unwrap_or_else(|| panic!("journal names unregistered action {action}"));
        let errors = validate_input(&spec.input_schema(), &input);
        if !errors.is_empty() {
            refused.push(format!(
                "{action} refuses {input_path}: {}",
                serde_json::to_string(&errors).unwrap_or_default()
            ));
        }
        checked += 1;
    }
    assert!(
        checked > 200,
        "expected the full journal (250 acts), validated {checked}"
    );
    assert!(
        refused.is_empty(),
        "{} recorded inputs are refused by their action schema:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

// ── schema/handler agreement: the input-contracts unit ─────────────────────────────────────
//
// Measured 2026-12-10 by the read-proof sweep (`docs/evidence/claims.json`): the sweep
// synthesises an input from each action's own served schema, and these handlers refused it
// 422 because the schema did not state a rule the handler enforces. The schema is the
// published contract; each test asserts it now carries the same rule as the handler.

fn input_schema_of(action: &str) -> Value {
    registry()
        .get(action)
        .unwrap_or_else(|| panic!("{action} is registered"))
        .input_schema()
}

// @verify=IC.1.1 conveyor#2192: the annotations.list schema names its one-of selector.
#[test]
fn annotations_list_schema_names_its_one_root() {
    let schema = input_schema_of("annotations.list");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "an unscoped annotations.list must be refused by the schema, not only the handler"
    );
    assert!(
        validate_input(
            &schema,
            &json!({"run_step_id": "00000000-0000-0000-0000-000000000001"})
        )
        .is_empty()
    );
    assert!(
        validate_input(
            &schema,
            &json!({"run_id": "00000000-0000-0000-0000-000000000002"})
        )
        .is_empty()
    );
}

// @verify=IC.1.2 conveyor#2192: the meetings.type_get schema names id or key.
#[test]
fn meetings_type_get_schema_names_id_or_key() {
    let schema = input_schema_of("meetings.type_get");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "meetings.type_get with neither id nor key must be refused by the schema"
    );
    assert!(
        validate_input(
            &schema,
            &json!({"id": "00000000-0000-0000-0000-000000000001"})
        )
        .is_empty()
    );
    assert!(validate_input(&schema, &json!({"key": "delivery"})).is_empty());
}

// @verify=IC.2.1 conveyor#2192: the metrics.usage schema carries the metering vocabulary.
#[test]
fn metrics_usage_level_is_the_closed_metering_vocabulary() {
    let schema = input_schema_of("metrics.usage");
    for level in [
        "tenant",
        "department",
        "programme",
        "project",
        "job",
        "run",
        "step",
        "call",
    ] {
        assert!(
            validate_input(&schema, &json!({"level": level})).is_empty(),
            "{level} is a metering level the handler parses, so the schema must accept it"
        );
    }
    assert!(
        !validate_input(&schema, &json!({"level": "verify-claims"})).is_empty(),
        "an unknown level must be refused by the schema, not only by the handler"
    );
}

// @verify=IC.2.2 conveyor#2192: the job_authorities.get schema carries the §6.7 role vocabulary.
#[test]
fn job_authorities_get_meta_role_is_the_closed_vocabulary() {
    let schema = input_schema_of("job_authorities.get");
    for role in ["pm", "coach", "kata", "delivery", "ops"] {
        assert!(
            validate_input(&schema, &json!({"meta_role": role})).is_empty(),
            "{role} is a §6.7 meta-role, so the schema must accept it"
        );
    }
    assert!(
        !validate_input(&schema, &json!({"meta_role": "verify-claims"})).is_empty(),
        "an unknown meta-role must be refused by the schema, not only by the handler"
    );
}

// @verify=IC.2.3 conveyor#2192: the positions.chart schema carries the scope-kind vocabulary.
#[test]
fn analyse_content_schema_requires_at_least_one_page() {
    let schema = input_schema_of("analyse.content");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "an analyse.content with no document_ids must be refused by the schema"
    );
    assert!(
        !validate_input(&schema, &json!({"document_ids": []})).is_empty(),
        "an empty page list must be refused by the schema, not only by the handler"
    );
    assert!(
        validate_input(
            &schema,
            &json!({"document_ids": ["00000000-0000-0000-0000-000000000001"]})
        )
        .is_empty()
    );
}

// @verify=CAD.6 conveyor#2276: the seven cadence-cycle and MSP-track verbs are registered and
// projected on both transports with the same input schema.
#[test]
fn the_seven_cadence_and_benefit_verbs_are_registered_and_projected() {
    let registry = assert_registry_consistent().expect("the compiled registry is consistent");
    for name in [
        "cadences.plan",
        "cadences.demo",
        "cadences.retro",
        "cadences.refine",
        "benefits.strategy",
        "benefits.realization_plan",
        "benefits.report",
    ] {
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is registered"));
        assert_eq!(spec.kind, ActionKind::Internal, "{name} is internal");
        let operation = operation_json(spec);
        let tool = conveyor_actions::mcp::tool_json(spec);
        assert_eq!(
            operation["requestBody"]["content"]["application/json"]["schema"]["properties"]["input"],
            spec.input_schema(),
            "{name}'s HTTP operation carries the spec's input schema"
        );
        assert_eq!(
            tool["inputSchema"],
            spec.input_schema(),
            "{name}'s MCP tool carries the same input schema"
        );
    }
}

#[test]
fn benefits_measurement_list_schema_requires_a_scope() {
    let schema = input_schema_of("benefits.measurement_list");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "a measurement_list with neither benefit_id nor programme_id must be refused by the schema"
    );
    let benefit = "00000000-0000-0000-0000-000000000001";
    let programme = "00000000-0000-0000-0000-000000000002";
    assert!(validate_input(&schema, &json!({"benefit_id": benefit})).is_empty());
    assert!(validate_input(&schema, &json!({"programme_id": programme})).is_empty());
    assert!(
        validate_input(
            &schema,
            &json!({"benefit_id": benefit, "programme_id": programme})
        )
        .is_empty(),
        "the handler accepts a programme read narrowed to one benefit"
    );
}

#[test]
fn blog_dossier_validate_schema_requires_document_or_toml() {
    let schema = input_schema_of("blog.dossier_validate");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "a dossier_validate with no dossier must be refused by the schema"
    );
    assert!(
        !validate_input(&schema, &json!({"dossier": {}})).is_empty(),
        "a DossierRef with neither document_id nor toml must be refused by the schema"
    );
    assert!(validate_input(&schema, &json!({"dossier": {"toml": "title = \"x\""}})).is_empty());
    assert!(
        validate_input(
            &schema,
            &json!({"dossier": {"document_id": "00000000-0000-0000-0000-000000000001"}})
        )
        .is_empty()
    );
}

#[test]
fn blog_metrics_schema_requires_a_blog_scope() {
    let schema = input_schema_of("blog.metrics");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "a tenant-wide blog.metrics must be refused by the schema, not only by the handler"
    );
    for field in ["project_id", "programme_id", "tranche_id"] {
        assert!(
            validate_input(
                &schema,
                &json!({field: "00000000-0000-0000-0000-000000000001"})
            )
            .is_empty(),
            "{field} is a scope the handler accepts, so the schema must accept it"
        );
    }
}

#[test]
fn capabilities_get_schema_names_exactly_one_selector() {
    let schema = input_schema_of("capabilities.get");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "capabilities.get with neither capability_id nor code must be refused by the schema"
    );
    assert!(
        validate_input(
            &schema,
            &json!({"capability_id": "00000000-0000-0000-0000-000000000001"})
        )
        .is_empty()
    );
    assert!(validate_input(&schema, &json!({"code": "CAP-1"})).is_empty());
    assert!(
        !validate_input(
            &schema,
            &json!({
                "capability_id": "00000000-0000-0000-0000-000000000001",
                "code": "CAP-1"
            })
        )
        .is_empty(),
        "the handler refuses both selectors, so the schema must too"
    );
}

#[test]
fn metrics_job_schema_requires_job_or_run() {
    let schema = input_schema_of("metrics.job");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "metrics.job with neither job_binding_id nor run_id must be refused by the schema"
    );
    assert!(
        validate_input(
            &schema,
            &json!({"job_binding_id": "00000000-0000-0000-0000-000000000001"})
        )
        .is_empty()
    );
    assert!(
        validate_input(
            &schema,
            &json!({"run_id": "00000000-0000-0000-0000-000000000002"})
        )
        .is_empty()
    );
}

#[test]
fn procedures_get_schema_names_exactly_one_selector() {
    let schema = input_schema_of("procedures.get");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "procedures.get with neither procedure_id nor key must be refused by the schema"
    );
    let id = "00000000-0000-0000-0000-000000000001";
    assert!(validate_input(&schema, &json!({"procedure_id": id})).is_empty());
    assert!(validate_input(&schema, &json!({"key": "delivery"})).is_empty());
    assert!(validate_input(&schema, &json!({"key": "delivery", "version": 2})).is_empty());
    assert!(
        !validate_input(&schema, &json!({"procedure_id": id, "version": 2})).is_empty(),
        "the handler refuses an exact version with an id, so the schema must too"
    );
    assert!(
        !validate_input(&schema, &json!({"procedure_id": id, "key": "delivery"})).is_empty(),
        "the handler refuses both selectors, so the schema must too"
    );
}

#[test]
fn process_maps_get_schema_names_id_or_key_with_project_type() {
    let schema = input_schema_of("process_maps.get");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "process_maps.get with neither map_id nor key must be refused by the schema"
    );
    let map = "00000000-0000-0000-0000-000000000001";
    let project_type = "00000000-0000-0000-0000-000000000002";
    assert!(validate_input(&schema, &json!({"map_id": map})).is_empty());
    assert!(
        validate_input(
            &schema,
            &json!({"key": "delivery", "project_type_id": project_type})
        )
        .is_empty()
    );
    assert!(
        !validate_input(&schema, &json!({"key": "delivery"})).is_empty(),
        "the handler requires project_type_id with a key, so the schema must too"
    );
    assert!(
        !validate_input(&schema, &json!({"map_id": map, "version": 2})).is_empty(),
        "the handler refuses an exact version with an id, so the schema must too"
    );
    assert!(
        !validate_input(&schema, &json!({"map_id": map, "key": "delivery"})).is_empty(),
        "the handler refuses both selectors, so the schema must too"
    );
}

#[test]
fn processes_get_schema_names_exactly_one_selector() {
    let schema = input_schema_of("processes.get");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "processes.get with neither process_id nor key must be refused by the schema"
    );
    let id = "00000000-0000-0000-0000-000000000001";
    assert!(validate_input(&schema, &json!({"process_id": id})).is_empty());
    assert!(validate_input(&schema, &json!({"key": "delivery"})).is_empty());
    assert!(validate_input(&schema, &json!({"key": "delivery", "version": 2})).is_empty());
    assert!(
        !validate_input(&schema, &json!({"process_id": id, "version": 2})).is_empty(),
        "the handler refuses an exact version with an id, so the schema must too"
    );
    assert!(
        !validate_input(&schema, &json!({"process_id": id, "key": "delivery"})).is_empty(),
        "the handler refuses both selectors, so the schema must too"
    );
}

#[test]
fn registers_list_schema_names_exactly_one_scope() {
    let schema = input_schema_of("registers.list");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "a register list with neither project_id nor programme_id must be refused by the schema"
    );
    let project = "00000000-0000-0000-0000-000000000001";
    let programme = "00000000-0000-0000-0000-000000000002";
    assert!(validate_input(&schema, &json!({"project_id": project})).is_empty());
    assert!(validate_input(&schema, &json!({"programme_id": programme})).is_empty());
    assert!(
        !validate_input(
            &schema,
            &json!({"project_id": project, "programme_id": programme})
        )
        .is_empty(),
        "the handler refuses a project and a programme scope together, so the schema must too"
    );
}

#[test]
fn trace_links_view_schema_names_exactly_one_root() {
    let schema = input_schema_of("trace_links.view");
    assert!(
        !validate_input(&schema, &json!({})).is_empty(),
        "trace_links.view with neither requirement_id nor run_id must be refused by the schema"
    );
    let requirement = "00000000-0000-0000-0000-000000000001";
    let run = "00000000-0000-0000-0000-000000000002";
    assert!(validate_input(&schema, &json!({"requirement_id": requirement})).is_empty());
    assert!(validate_input(&schema, &json!({"run_id": run})).is_empty());
    assert!(
        !validate_input(
            &schema,
            &json!({"requirement_id": requirement, "run_id": run})
        )
        .is_empty(),
        "the handler refuses both roots, so the schema must too"
    );
}

#[test]
fn inference_usage_report_group_by_is_the_closed_vocabulary() {
    let schema = input_schema_of("inference_usage.report");
    for group in [
        "day",
        "model",
        "caller_kind",
        "cache_status",
        "prompt_sha",
        "project",
        "department",
        "programme",
        "job",
        "run",
        "step",
    ] {
        assert!(
            validate_input(
                &schema,
                &json!({
                    "since": "2026-01-01T00:00:00Z",
                    "until": "2026-02-01T00:00:00Z",
                    "group_by": group
                })
            )
            .is_empty(),
            "{group} is a usage dimension the handler parses, so the schema must accept it"
        );
    }
    assert!(
        !validate_input(
            &schema,
            &json!({
                "since": "2026-01-01T00:00:00Z",
                "until": "2026-02-01T00:00:00Z",
                "group_by": "verify-claims"
            })
        )
        .is_empty(),
        "an unknown dimension must be refused by the schema, not only by the handler"
    );
}

#[test]
fn positions_chart_scope_kind_is_the_closed_vocabulary() {
    let schema = input_schema_of("positions.chart");
    for kind in [
        "tenant",
        "department",
        "portfolio",
        "value_stream",
        "programme",
        "tranche",
        "project",
        "team",
        "work_package",
        "capability",
    ] {
        assert!(
            validate_input(&schema, &json!({"scope_kind": kind})).is_empty(),
            "{kind} is a scope the handler parses, so the schema must accept it"
        );
    }
    assert!(
        !validate_input(&schema, &json!({"scope_kind": "verify-claims"})).is_empty(),
        "an unknown scope kind must be refused by the schema, not only by the handler"
    );
}
