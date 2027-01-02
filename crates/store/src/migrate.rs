//! Migrations and the role assertions around them.
//!
//! ⚠️ The path is `sqlx::migrate!("../../migrations")` **on purpose**: the macro resolves
//! against the *defining crate's* manifest directory (`crates/store`), so a bare
//! `"./migrations"` would silently mean `crates/store/migrations` — an empty embedded set
//! and a server that starts against a schema it never applied. The unit test below pins the
//! embedded set to the migrations that exist:
//! `[(1, "platform"), (2, "domain"), (3, "action registry"), (4, "board"),
//!   (5, "control plane"), (7, "requirements"), (8, "s08 portfolio"), (9, "s08 models"),
//!   (10, "s08 retention")]`. Version 6 is reserved for S06a, which ships no migration of
//! its own.
//!
//! `migrate` is the only entry point: it asserts the runtime role exists and is
//! unprivileged (the agent pattern's `DO` block swallowed `insufficient_privilege`, so a
//! migration could pass with no runtime role and every GRANT was a no-op), runs the
//! embedded migrations, then re-applies the runtime grants.
//!
//! ⚠️ **Every migration must be expand/contract** — backward-compatible with the immediately
//! prior release. The runtime migrator ([`runtime_migrator`]) takes its tolerance from the one
//! rule table in `conveyor_domain::development::APPLIED_VERSION_RULES`, so an application-only
//! rollback can bring the prior release up against the newer schema (issue #669). That
//! tolerance is only sound under the expand/contract obligation: a non-additive migration (a
//! rename, a drop, a narrowing type change) forbids an application-only rollback and requires
//! a restore-based rollback through the gated ops path. See `migrations/README.md`; the typed
//! boundary is `conveyor_domain::development::RollbackBoundary`.

use conveyor_domain::development::{AppliedVersionCase, applied_version_tolerated};
use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};

/// The embedded migrations, from the workspace root `migrations/`.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// The migrator [`migrate`] runs: the same embedded set, with the tolerance for applied
/// versions this binary does not embed read from
/// `conveyor_domain::development::APPLIED_VERSION_RULES` (the row for
/// [`AppliedVersionCase::NewerThanEmbedded`]).
///
/// Without the tolerance, `sqlx` fails closed with `VersionMissing(version)` when the database
/// carries a migration a newer release applied (sqlx-core 0.9's
/// `validate_applied_migrations`). An application-only rollback — the prior image started
/// against the newer schema — would then never reach Ready (issue #669). With it, the older
/// release starts and ignores *newer* applied versions.
///
/// This does **not** weaken checksum validation: a version this binary does embed whose
/// checksum changed is still refused with `VersionMismatch` (`sqlx` checks that in its apply
/// loop, which `ignore_missing` does not skip — the table's
/// [`AppliedVersionCase::EmbeddedChecksumChanged`] row is the recorded reason it stays that
/// way). It is only safe because every migration is expand/contract (module docs and
/// `migrations/README.md`).
pub fn runtime_migrator() -> Migrator {
    let mut migrator = Migrator::with_migrations(MIGRATOR.iter().cloned().collect());
    // One decision, read from the rule table rather than written here: the deployment actions
    // and the tolerance suite read the same rows.
    migrator.set_ignore_missing(applied_version_tolerated(
        AppliedVersionCase::NewerThanEmbedded,
    ));
    migrator
}

/// The role every request runs as. Created by `scripts/db-roles.sql`, never by a migration.
pub const RUNTIME_ROLE: &str = "conveyor_runtime";

/// `scripts/grants-runtime.sql`, re-applied after every migration run.
pub const RUNTIME_GRANTS_SQL: &str = include_str!("../../../scripts/grants-runtime.sql");

/// Failures of the `migrate` path.
#[derive(Debug, thiserror::Error)]
pub enum StoreMigrateError {
    /// The runtime role does not exist, so every grant would be a no-op.
    #[error(
        "role {0} does not exist: run scripts/db-roles.sql as a superuser before migrating \
         (a migration must not create it — that is how a swallowed error hides)"
    )]
    RuntimeRoleMissing(String),
    /// The runtime role is more powerful than the isolation model allows.
    #[error(
        "role {0} must be NOSUPERUSER NOBYPASSRLS: a superuser or BYPASSRLS role reads every \
         tenant and FORCE ROW LEVEL SECURITY cannot stop it"
    )]
    RuntimeRolePrivileged(String),
    /// `pg_roles` could not be read.
    #[error("reading pg_roles: {0}")]
    Database(#[from] sqlx::Error),
    /// A migration failed.
    #[error("applying migrations: {0}")]
    Migrate(#[from] MigrateError),
}

/// Assert `role` exists with `rolsuper = false AND rolbypassrls = false`.
pub async fn assert_runtime_role(pool: &PgPool, role: &str) -> Result<(), StoreMigrateError> {
    let attrs: Option<(bool, bool)> =
        sqlx::query_as("SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = $1")
            .bind(role)
            .fetch_optional(pool)
            .await?;
    match attrs {
        None => Err(StoreMigrateError::RuntimeRoleMissing(role.to_owned())),
        Some((false, false)) => Ok(()),
        Some(_) => Err(StoreMigrateError::RuntimeRolePrivileged(role.to_owned())),
    }
}

/// Re-apply the runtime grants. A table added by a later migration is otherwise invisible
/// to `conveyor_runtime`. Idempotent, and the GRANT-before-REVOKE order inside the script is
/// what keeps `audit_event`, `event` and `action_invocation` append-only and `tenant` /
/// `app_user` undeletable.
pub async fn apply_runtime_grants(pool: &PgPool) -> Result<(), StoreMigrateError> {
    sqlx::raw_sql(RUNTIME_GRANTS_SQL).execute(pool).await?;
    Ok(())
}

/// The one migration entry point: assert the runtime role, apply the embedded migrations
/// (tolerating newer applied versions — see [`runtime_migrator`]), re-apply the grants. Never
/// called implicitly by `serve` (CONTRACT §10).
pub async fn migrate(pool: &PgPool) -> Result<(), StoreMigrateError> {
    assert_runtime_role(pool, RUNTIME_ROLE).await?;
    runtime_migrator().run(pool).await?;
    apply_runtime_grants(pool).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runtime_migrator_embeds_the_same_set_and_tolerates_newer_applied_versions() {
        let embedded: Vec<(i64, String)> = MIGRATOR
            .iter()
            .map(|m| (m.version, m.description.to_string()))
            .collect();
        let runtime = runtime_migrator();
        let runtime_set: Vec<(i64, String)> = runtime
            .iter()
            .map(|m| (m.version, m.description.to_string()))
            .collect();
        assert_eq!(
            runtime_set, embedded,
            "the runtime migrator must carry the same embedded set as MIGRATOR; a second \
             sqlx::migrate! path is how the two drift"
        );
        assert_eq!(
            runtime.ignore_missing,
            applied_version_tolerated(AppliedVersionCase::NewerThanEmbedded),
            "runtime_migrator() must take its tolerance from APPLIED_VERSION_RULES, not a \
             literal: an application-only rollback dies on VersionMissing without it (issue #669)"
        );
        assert!(
            !MIGRATOR.ignore_missing,
            "the control used by the store integration test keeps sqlx's fail-closed default"
        );
    }

    #[test]
    fn the_applied_version_rule_table_is_the_single_tolerance_decision() {
        use conveyor_domain::development::APPLIED_VERSION_RULES;

        assert!(
            applied_version_tolerated(AppliedVersionCase::NewerThanEmbedded),
            "the prior release must tolerate an applied version it does not embed"
        );
        assert!(
            !applied_version_tolerated(AppliedVersionCase::EmbeddedChecksumChanged),
            "the tolerance must not mask an edited applied migration (VersionMismatch)"
        );
        assert_eq!(
            APPLIED_VERSION_RULES.len(),
            2,
            "a new applied-version case needs its row, and its reader, in this table"
        );
        for rule in APPLIED_VERSION_RULES {
            assert!(
                !rule.reason.trim().is_empty(),
                "every rule row records why it tolerates or refuses: {:?}",
                rule.case
            );
        }
    }

    #[test]
    fn embedded_migrations_are_exactly_the_s0_set() {
        let embedded: Vec<(i64, String)> = MIGRATOR
            .iter()
            .map(|m| (m.version, m.description.to_string()))
            .collect();
        assert_eq!(
            embedded,
            vec![
                (1, "platform".to_owned()),
                (2, "domain".to_owned()),
                // sqlx renders the file name's underscore as a space in the description.
                (3, "action registry".to_owned()),
                (4, "board".to_owned()),
                (5, "control plane".to_owned()),
                // The gap at 6 is deliberate: 0006 is reserved for S06a, which ships no
                // migration of its own (the signed channel reuses `approval.callback_url`).
                (7, "requirements".to_owned()),
                (8, "s08 portfolio".to_owned()),
                (9, "s08 models".to_owned()),
                (10, "s08 retention".to_owned()),
                // S00 day 2's table verdicts, executed: seven tables the inventory measured as unused.
                (11, "drop unused tables".to_owned()),
                // The FKs and indexes the three orphan retention rules needed.
                (12, "retention chain".to_owned()),
                // S09: document, secret, repository, project_repository.
                (13, "documents".to_owned()),
                // S09 Lane A: the webhook signing secret's key id (sealed under the tenant KEK).
                (14, "webhook secret seal".to_owned()),
                // S11: procedure, procedure_step, run_step, and `run.procedure_id`/`run.inputs`.
                (15, "s11 procedure".to_owned()),
                // One draft per (tenant, key) — the draft twin of 0015's published index.
                (16, "procedure draft".to_owned()),
                // `procedure.lock_version`: If-Match needs a counter that changes on edit.
                (17, "procedure lock version".to_owned()),
                // S10: conversation, conversation_turn, and one pending proposal per turn.
                (18, "copilot".to_owned()),
                // S13: `workflow`, `run.workflow_id` and the four `run_step` trace columns.
                (19, "s13 workflow".to_owned()),
                // S15: the capability aggregate, its executor config, knowledge binding, relations
                // and hot work-package memory; the 17 catalogue capabilities move here.
                (20, "capability".to_owned()),
                // S11's D22 revisit: the two forward-reference `run` columns; 0020 adds their FKs.
                (21, "s11 run capability".to_owned()),
                // S11: `kata_executor`, the synthetic tenant-admin membership role (CCR 5).
                (22, "s11 kata executor role".to_owned()),
                // S06c: the card-less live project-execution index and the approval project index.
                (23, "s06c mcp tasks".to_owned()),
                // S16: the inference ledger, the prompt audit and its findings.
                (24, "s16 inference audit".to_owned()),
                // S17: the four benchmark tables (SPEC D24). 0024 stays S16's.
                (25, "s17 benchmark".to_owned()),
                // S19: the eval instrument (SPEC D25) and S20's climb state (D26), plus the
                // `approval.eval_id` sign-off column and its partial unique index (CCR 5,
                // approved by the owner 2026-11-09).
                (26, "s19 eval".to_owned()),
                // S15: the FKs 0021 could not declare (0021 runs after 0020 on a fresh database).
                (27, "run capability fks".to_owned()),
                // RBAC: the tenant role policy, invites, platform admins, and the retirement of
                // the `owner` membership role (George 2026-11-09).
                (28, "rbac provisioning".to_owned()),
                // S20: the climb's final report. `eval_climb` itself shipped in 0026; this is the
                // one column the loop state cannot derive (CONTRACT-CHANGE REQUEST, 2026-11-09).
                (29, "s20 eval climb report".to_owned()),
                // S13 (D27): the prompt catalogue — `prompt` + `prompt_section`, one active
                // version per (tenant, key). Was missing from this list while the file was
                // already embedded; the same lane updated `s07_schema`, not this assertion.
                (30, "prompt catalogue".to_owned()),
                // S21 step 1: the per-section/per-prompt character budget and the `role` source
                // kind (slice S21 §4.4, §3.2).
                (31, "s21 prompt budget".to_owned()),
                // S21 step 2: the declared step outputs the plan projection validates (slice §6).
                (32, "s21 plan outputs".to_owned()),
                // D23's amendment (S19 §9): the `eval` caller kind and `inference_call.eval_run_id`,
                // so an eval's own model calls are attributable to the eval run.
                (33, "d23 eval caller".to_owned()),
                // S18 steps 1/3/4: the subject version a run measured, the produced timestamp on a
                // case, and the improvement verdict on the candidate run.
                (34, "s18 kata arm".to_owned()),
                // S13 (process model): procedure→process, the SOP `procedure` table, `process_map`,
                // the run tree, step kinds/actors, capability kinds/agent roles, `run_step.judge`
                // and the bus cursor (0035_process_tree.sql).
                (35, "process tree".to_owned()),
                // S19 (owner ruling 2026-11-09): the one-shot per-output grade the SOP's
                // `inspection.kind='eval'` uses (0036_s19_output_grade.sql).
                (36, "s19 output grade".to_owned()),
                // S13 (W5): the run tree's workflow step — a workflow parent's procedure node
                // starts its child from a `run_step`, not a `process_step`
                // (0037_run_tree_workflow_step.sql).
                (37, "run tree workflow step".to_owned()),
                // S06d: open connector kinds, per-channel action grants, the multicast dispatch
                // ledger, and the `service` decider kind (0038_s06d_connector_standard.sql).
                (38, "s06d connector standard".to_owned()),
                // #70: the text-output columns on `document` — `body`, `card_id`, `publishable`
                // and their two indexes (0039_document_outputs.sql).
                (39, "document outputs".to_owned()),
                // T0: the organisation spine — industry and the department placement, job
                // catalogue, immutable release, binding, the card/run pins, and the
                // decision-ladder tables (0040_organisation.sql, SPEC_V2 §4, §10.3, §12 T0).
                (40, "organisation".to_owned()),
                // #144 (ADR 0007 §Decision 3–4): `runner_run` — one row per dispatched attempt —
                // and `runner_artefact`, the manifest a polled result is checked against.
                (41, "runner".to_owned()),
                // #156: the work store — provenance, the publish request, promoted
                // `category`/`unit`, and the attachment kind on `document`
                // (0042_document_workflow.sql).
                (42, "document workflow".to_owned()),
                // #160: the tenant's registered inference destination
                // (0043_tenant_inference_endpoint.sql).
                (43, "tenant inference endpoint".to_owned()),
                // #72 (T1): the plan spine rows and their actions (0044_plan_spine.sql).
                (44, "plan spine".to_owned()),
                // #46: the commercial-equivalent price per model, the price side of the
                // read-time cost derivation (0045_commercial_price.sql).
                (45, "commercial price".to_owned()),
                // #73 (T2): the decision ladder's rungs, answer, option-set version, the three
                // version pins, the actor and the approval link (0046_decision_ladder.sql).
                (46, "decision ladder".to_owned()),
                // #265: the non-token surfaces' unit and per-unit rate on the catalogue, and the
                // call's own usage_unit/usage_units on the ledger (0047_media_price.sql).
                (47, "media price".to_owned()),
                // #172 (T7): the hosts conveyor may reach, and what each may be asked for
                // (0048_host_registry.sql, SPEC_V2 §10.4.1). A platform fact — no tenant column.
                (48, "host registry".to_owned()),
                (49, "pm job".to_owned()),
                (50, "approval policies".to_owned()),
                // #305: the durable tranche-review record — the decision and the evidence a
                // review was taken on (0051_tranche_review.sql).
                (51, "tranche review".to_owned()),
                // #303: the governed retirement path for benefit profiles and tranches
                // (0052_benefit_retire.sql).
                (52, "benefit retire".to_owned()),
                // #295 (ADR 0008): the per-card append-only claim/fact ledger
                // (0053_card_ledger.sql).
                (53, "card ledger".to_owned()),
                // #81 (T9): the eleven TOGAF ADM tables (0054_architecture.sql).
                (54, "architecture".to_owned()),
                // #76 (T13): the tool platform — toolkit, tool, tool_binding and the append-only
                // tool_call ledger (0055_tool_platform.sql, SPEC_V2 §11.8).
                (55, "tool platform".to_owned()),
                // #82 (T10): the lesson, the demo credit and the tranche authorisation record
                // (0056_cadence_tranche.sql).
                (56, "cadence tranche".to_owned()),
                // #75 (T4): the kanban coach — the interruption record with its per-signature
                // open index, and the append-only remedy (0057_coach.sql, SPEC_V2 §6.2).
                (57, "coach".to_owned()),
                // #413: SPEC §10.3's PDDL action text on procedure and process_step (the table
                // 0035 renamed from procedure_step), and the card's WBS node pin.
                (58, "data model gaps".to_owned()),
                // T11 (#84): the versioned C0–C5 threshold configuration and the billing
                // reconciliation record (0059_metrics.sql, SPEC_V2 §7.5, §15.1 D37/D50/D52).
                (59, "metrics".to_owned()),
                // T16 (#85): the derived SOP/process provenance, the executable PDDL state and
                // the publication approval (0060_procedure_ingestion.sql, SPEC_V2 §5.6; the PKO
                // tables are deliberately absent — owner decision 2026-11-19, knowledge in strata).
                (60, "procedure ingestion".to_owned()),
                // #508: the contract's requester, recorded at request time and never rewritten
                // (0061_contract_requester.sql, SPEC_V2 §8.1 — the approver must differ).
                (61, "contract requester".to_owned()),
                // S21 step 3 (#15): the draft recipe lifecycle, the section selector and the
                // memory source kind (0062_s21_prompt_selection.sql, ADR 0009).
                (62, "s21 prompt selection".to_owned()),
                // #579: the async invocation record, so a caller behind the CDN's ~100 s cap
                // can submit and poll instead of holding one response open
                // (0063_async_invocation.sql). Adopted from main unchanged: production has
                // applied this checksum, so its bytes never change.
                (63, "async invocation".to_owned()),
                // T17 (#87): the tenant asset authoring intake, drafts, review gate and the
                // one-published-row-per-(kind, key) catalogue (0064_authoring.sql, SPEC_V2 §5.7).
                (64, "authoring".to_owned()),
                // T19 (#606): the decision forum — meeting types, meetings, agenda items,
                // attendance, positions and the participant extension (0065_meetings.sql,
                // SPEC_V2 §6.8, D66).
                (65, "meetings".to_owned()),
                // T5 (#77): the kata's record, its six Gets and its held-out measurement
                // (0066_kata.sql, SPEC_V2 §6.3, §9.3–§9.4).
                (66, "kata".to_owned()),
                // T5 P2–P4 (#77): the open-time measurability gate, the pinned pre-kata
                // procedure version, and the append-only revert and adoption evidence
                // (0067_kata_gate.sql).
                (67, "kata gate".to_owned()),
                // T6: the development charter, its immutable step evidence, the closure record,
                // the one-pending development gate index and the approval-policy auto-merge terms.
                (68, "development project".to_owned()),
                // T8 (#79): the lesson lifecycle — the independent-evidence CHECK, the proposer/
                // reviewer record and the governed-asset source draft promotion
                // (0069_lesson_lifecycle.sql, SPEC_V2 §7.6, §10.3, §10.4, §12 T8, D36).
                (69, "lesson lifecycle".to_owned()),
                // T15 (#86): the tool_draft governed-asset kind, the registered tool sources, the
                // binding-scoped subset, the ledger's binding pin, the promotion record and the
                // publication quorum (0070_tool_authoring.sql, SPEC_V2 §11.3–§11.6, D42/D43/D50).
                (70, "tool authoring".to_owned()),
                // S21 step 10 (#656): the authored option set and the policy's `fire_when`
                // (0071_ladder_option_sets.sql, SPEC_V2 §7.2, §7.3). Main's row stays verbatim;
                // #526's 0103 evolves the tables into the lane's model.
                (71, "ladder option sets".to_owned()),
                // S21 step 10 (#656): the authored option set and the policy's fire_when
                // (0071_ladder_option_sets.sql, SPEC_V2 §7.2, §7.3).
                (72, "tool meta".to_owned()),
                (73, "meeting bindings".to_owned()),
                // S21 step 11 (#697): the release knowledge layers the compiler resolves
                // (0074_organisation_layers.sql, SPEC_V2 §4.1).
                (74, "organisation layers".to_owned()),
                // T18-3c (#630): the run pins the executor kind it was created with
                // (0075_run_executor_kind.sql, SPEC_V2 §10.5.2).
                (75, "run executor kind".to_owned()),
                // Delivery proofs (#744): the re-checkable gate evidence
                // (0076_lean_proof.sql, SPEC_V2 §5.3/§5.4).
                (76, "lean proof".to_owned()),
                // #779: the issue that carries a delivery unit (0077_development_issue_ref.sql).
                (77, "development issue ref".to_owned()),
                // T13 (#778): the published tool a waiting step is rebound onto
                // (0078_process_step_tool_pin.sql, SPEC_V2 §11.6 item 3).
                (78, "process step tool pin".to_owned()),
                // Delivery proofs (#836): the unit-ledger subject type
                // (0079_lean_proof_unit_ledger.sql).
                (79, "lean proof unit ledger".to_owned()),
                // ── The lane's reserved block (0080+), after main's 0066–0078; the block's SQL is unchanged, only its version
                // moved. The kata union (the lane's candidate/propagation records and
                // pre-registration fields on main's 0066/0067) sits at 94, after the block,
                // because main took 70.
                // #842 (main): the tenant's feedback about the platform, its triage columns
                // and the tenant-isolation policy (0080_feedback.sql).
                (80, "feedback".to_owned()),
                // #859 (main): the unit proof policy the engine derives facts under
                // (0081_unit_proof_policy.sql).
                (81, "unit proof policy".to_owned()),
                // v1-p82-2 (#526): `programme_cadence.state` becomes a closed set
                // (0082_cadence_state.sql, SPEC_V2 §8.2).
                (82, "cadence state".to_owned()),
                // v1-p5-3 (#526): a change's impact block is an object carrying at least one of
                // scope/schedule/cost/risk (0083_change_impact_keys.sql, SPEC_V2 §5.5).
                (83, "change impact keys".to_owned()),
                // v1-p82-3 (#526): `programme.shared_config` — the programme's shared values and
                // the keys it locks against per-project override
                // (0085_programme_shared_config.sql, SPEC_V2 §8.2).
                (85, "programme shared config".to_owned()),
                // v1-w1c-3 (#526): an L1 decision names the verified `laya.classify`
                // invocation behind its answer and the request/response hashes it was
                // verified against (0086_ladder_laya_provenance.sql, SPEC_V2 §7.2).
                (86, "ladder laya provenance".to_owned()),
                // (0088): a register row belongs to a project OR a programme, and carries its
                // next review date and response (0088_programme_risk_register.sql, SPEC_V2
                // §8.3–§8.4).
                (88, "programme risk register".to_owned()),
                // (0089): the baseline/interim/post readings a benefit's evaluation reads, and
                // the seven programme strategy/plan asset kinds
                // (0089_benefit_measurement.sql, SPEC_V2 §8.3).
                (89, "benefit measurement".to_owned()),
                // SPEC_V2 §11.3 (T13, v1-w4a-5): a call that exceeds the tool's own
                // `timeout_secs` is `pending`; the resume token travels with the pending row
                // (0090_tool_call_resume.sql).
                (90, "tool call resume".to_owned()),
                // SPEC_V2 §6.2 (T4, v1-p6-5): an interruption records which input opened it —
                // a failed run, a WIP breach, a stale lease, a gate timeout or a board event
                // (0091_coach_interruption_trigger.sql).
                (91, "coach interruption trigger".to_owned()),
                // (0092_benefit_measurement_typed.sql): the typed baseline/interim/post readings
                // a benefit's evaluation reads.
                (92, "benefit measurement typed".to_owned()),
                // (0093_approval_policy_approver_kind.sql): who may decide a gate, as tenant data.
                (93, "approval policy approver kind".to_owned()),
                // #526 (the kata union): the lane's candidate and propagation records on main's
                // kata loop — the columns the coach/ops/architecture `kata_candidate_id`s need —
                // and the pre-registration fields (0094_kata_union.sql).
                (94, "kata union".to_owned()),
                // #526 (v1-w1b-5): the tenant's meta-role × action authority matrix; an absent
                // row is the compiled §6.7 default (0095_job_authority.sql).
                (95, "job authority".to_owned()),
                // #526 (v1-w1a-5): the run kind, and the CHECK that a job run carries its binding
                // and release pin (0096_run_kind.sql).
                (96, "run kind".to_owned()),
                // #526 (v1-p5-5): the work-package card CHECK and the job-run card CHECK
                // (0097_work_package_card.sql).
                (97, "work package card".to_owned()),
                // #526 (v1-p55-1): the declared register links shape and its default
                // (0098_register_links_shape.sql).
                (98, "register links shape".to_owned()),
                // #526 (v1-p101-1): the decision row's run/step links (0099_step_decisions.sql).
                (99, "step decisions".to_owned()),
                // #526 (v1-p102-1): the laya config default and its hard-budget check
                // (0100_laya_timeout_default.sql).
                (100, "laya timeout default".to_owned()),
                // #526 (v1-p61-2): the status_report governed-asset kind
                // (0101_status_report_asset_kind.sql).
                (101, "status report asset kind".to_owned()),
                // #526 (§8.1, owner tailoring 2026-11-24): the ADM phases E–H in the artefact
                // standard, so a phase-E/F/H requirement can resolve to a typed row
                // (0102_phase_e_h_artifacts.sql).
                (102, "phase e h artifacts".to_owned()),
                // #526 (v1-w1c-4): the option-set union on main's 0071 — the set's origin and
                // lifecycle, one 1-based entry store with criteria, per-entry tenant
                // refinements, and the decision's set/refinement pins
                // (0103_ladder_option_set_union.sql, SPEC_V2 §7.2). The lane-only 0087 is
                // retired; production never applied it.
                (103, "ladder option set union".to_owned()),
                // #526 (v1-w1c-6): the knowledge-retrieval ledger behind the flow's pack-hit
                // rate (0104_knowledge_retrieval_ledger.sql, SPEC_V2 §11.9).
                (104, "knowledge retrieval ledger".to_owned()),
                // #526 (v1-w4b-5): the refusal ledger behind the "gate that never refused"
                // flag (0105_gate_refusal_ledger.sql, SPEC_V2 §7.5).
                (105, "gate refusal ledger".to_owned()),
                // #526 (v1-s07-1): the terminal `expired` status behind
                // `project_request.timeout` (0106_project_request_expired.sql, S06 §5.3).
                (106, "project request expired".to_owned()),
                // #526 (architecture findings): the adoption FK/CHECK and the one-outcome
                // phase-H index (0107_architecture_integrity.sql).
                (107, "architecture integrity".to_owned()),
                // T4 spot-audit (2026-11-27): the repair for a `continue` review that closed a
                // tranche without copying its date onto `programme_tranche.review_at`
                // (0108_tranche_review_at.sql).
                (108, "tranche review at".to_owned()),
                // v1-w1a-2 (#526): the release's layered kind store — base → industry →
                // department archetype → department → job — and `department.archetype`
                // (0109_release_layers.sql, renumbered from 0080 because main's #842 took 80;
                // SPEC_V2 §4.1).
                (109, "release layers".to_owned()),
                // v1-w4a-2 (#526): the write tool's declared verification path on the version
                // it was published with (0110_tool_verify.sql, renumbered from 0081 because
                // main's #859 took 81; SPEC_V2 §11.3).
                (110, "tool verify".to_owned()),
                // v1-p93-1 (#962): the instrument digest a run measured on the run itself
                // (0111_eval_run_instrument_digest.sql; SPEC_V2 §9.3).
                (111, "eval run instrument digest".to_owned()),
                // #935 (SPEC_V2 §5.8, D69): the work-package spec — one per card, with the
                // story, Gherkin feature and INVEST readiness (0112_work_package_spec.sql,
                // renumbered from 0111 because main's #962 took 111 at the merge).
                (112, "work package spec".to_owned()),
                // conveyor#975 (D45): the kata loop's own tenant and the coached tenant a kata
                // pins as a reference (0113_kata_tenant.sql, SPEC_V2 §6.3).
                // Renumbered above #962's 0111 and, at the merge, #935's 0112; the SQL is
                // unchanged.
                (113, "kata tenant".to_owned()),
                // #972 (CONTRACT §17, owner ruling 2026-11-29): the agent loop's wall-clock
                // ceiling is 1200 s, and the table's CHECK is the database's copy of it
                // (0114_agent_timeout_bound.sql, renumbered at the merge above #975's 0113).
                (114, "agent timeout bound".to_owned()),
                // v1-tr6 (#959): the composed-output body cap raised to 1 MiB. Adopted at 115 with
                // the EXACT bytes production's ledger applied (0115_document_body_size_1m.sql,
                // checksum-matched) — that lane's image applied it before the lane merged, and an
                // applied migration is never edited (migrations/README.md; #1037).
                (115, "document body size 1m".to_owned()),
                // v1-p119-1 (#976): the contract-test instrument class and its textual threshold
                // (0116_kata_contract_instrument.sql, renumbered from 0115 at the #1037 collision;
                // SPEC_V2 §11.9).
                (116, "kata contract instrument".to_owned()),
                // #1090 (SPEC_V2 §8.1): the Phase C data/application artefact types, seeded
                // non-mandatory until the profile v4 and its rework evidence exist
                // (0117_phase_c_artifacts.sql).
                (117, "phase c artifacts".to_owned()),
                // #1103: the Phase B Business Use Case and Process Flow diagram types
                // (0118_phase_b_notation_artifacts.sql).
                (118, "phase b notation artifacts".to_owned()),
                // #1130 (T20 U1, SPEC_V2 §4.7): the position graph — the seat rows, their
                // authority and delegation rows, and the one `chain_of_command` ancestry view
                // (0119_organisation_position.sql, renumbered above #1103's 0118 at the merge).
                (119, "organisation position".to_owned()),
                // #1099 (§5.8's execution binding): the run's scenario plan and the spec version
                // it pinned, and each attempt's own keys (0120_run_scenario_binding.sql,
                // renumbered at the merge above #1130's 0119).
                (120, "run scenario binding".to_owned()),
                // #1141 (T20 U3, SPEC_V2 §4.7 D72): the RACI assignment surface — the per-subject
                // letters over the position graph, the exactly-one-accountable partial index and
                // the tenant-isolation policy (0121_organisation_raci.sql, renumbered at this
                // integration merge above #1099's 0120).
                (121, "organisation raci".to_owned()),
                // T20 U4 (#1169): the collaboration layer.
                (122, "collaboration".to_owned()),
                // #1257 (U8, SPEC_V2 D78): the first-class portfolio — the row, the
                // `portfolio_id` memberships on programme and project with their backfill, and
                // the portfolio position scope (0123_portfolio_hierarchy.sql, renumbered above
                // #1169's 0122 at this merge).
                (123, "portfolio hierarchy".to_owned()),
                // #1257 (U8, D78 expand/contract): the default portfolio for a writer that
                // does not name one (0124_portfolio_default.sql).
                (124, "portfolio default".to_owned()),
                // #1258 (SPEC_V2 D78): the andon cord's scope — `scope_kind`/`scope_id` on
                // `andon_state`, today's row backfilled to the tenant scope, and the one row
                // per (tenant, kind, scope row) index (0125_andon_scope.sql, renumbered above
                // #1257's 0123/0124 at this rebase).
                (125, "andon scope".to_owned()),
                // #1212: the served record's version, snapshot and refresh outbox (renumbered
                // above #1258's 0125 at this merge).
                (126, "record snapshot".to_owned()),
                // #1313: the last tranche's terminal close — the review vocabulary gains
                // `close`, applied by the store only to the last tranche (0127_tranche_close.sql).
                (127, "tranche close".to_owned()),
                // conveyor#1259 P3 (D78 §4): the pause-inject-resume nudge — one row per
                // `runs.nudge` call, `pending` -> `injected` at the executor's step boundary,
                // with the tenant-isolation policy (0128_run_nudge.sql, renumbered above
                // #1313's 0127 at this integration merge).
                (128, "run nudge".to_owned()),
                (129, "card hot index archive exclusion".to_owned()),
                // #1388 (U9 P2, SPEC_V2 §9.2): the marker that makes a published procedure a
                // runbook (0130_runbook_marker.sql).
                (130, "runbook marker".to_owned()),
                // conveyor#1495: a terminal run's stored counters reclassify its cases
                // (0131_benchmark_run_counts_backfill.sql).
                (131, "benchmark run counts backfill".to_owned()),
                // #1460 (CR.2): the review's published document link
                // (0132_tranche_review_document.sql, renumbered above conveyor#1495's 0131 at
                // this integration merge).
                (132, "tranche review document".to_owned()),
                // #1567 (T13): the rendered standards pages of a record version, stored by the
                // record worker and served before the baked pack (0133_record_page.sql,
                // renumbered above main's 0131/0132 at this integration merge).
                (133, "record page".to_owned()),
                // conveyor#1575 P3/P4.2: the typed architecture.* actions a contract declares it
                // enacts, and the terminal reason of a superseded contract with no successor
                // (0134_architecture_contract_invariants.sql).
                (134, "architecture contract invariants".to_owned()),
                // #1590 (T10, MSP U1): the guide's risk/issue assurance fields on the one
                // register (0135_register_msp_depth.sql, renumbered above conveyor#1575's 0134
                // at this integration merge).
                (135, "register msp depth".to_owned()),
                // #1591 (T10, MSP U2): the six plan kinds, the plan↔profile binding and the
                // benefit-on-benefit dependency edge (0136_benefit_plan_structures.sql).
                (136, "benefit plan structures".to_owned()),
                // conveyor#1577: a converted BPMN gateway carries the outcomes its model
                // declares (0137_process_step_routing.sql; 0135-0136 are the #1590 lane's).
                (137, "process step routing".to_owned()),
                // conveyor#1606: the agent becomes `tool_binding`'s third target and the dead
                // `capability_agent.toolset` slot is dropped (0138_tool_binding_agent_target.sql).
                (138, "tool binding agent target".to_owned()),
                // conveyor#1622: the same terminal-reason backfill, run per tenant under the
                // tenant GUC so FORCE RLS admits the rows
                // (0139_architecture_terminal_reason_rls.sql, renumbered above main's 0138).
                (139, "architecture terminal reason rls".to_owned()),
                // #1592 (T10, MSP U3): programme streams and the project stream/tranche
                // membership history (0140_programme_streams.sql, renumbered above main's 0139
                // at this integration merge).
                (140, "programme streams".to_owned()),
                // #1593 (T9, MSP U4): the programme-stage column and the architecture iteration
                // focus matrix (0141_project_stage_iterations.sql, renumbered above main's 0139
                // at this integration merge).
                (141, "project stage iterations".to_owned()),
                // conveyor#1644: the 0141 stage backfill repeated per tenant under the tenant
                // GUC, because its UPDATE ran without one and FORCE RLS matched zero rows
                // (0142_project_stage_backfill_rls.sql).
                (142, "project stage backfill rls".to_owned()),
                // conveyor#1660: the inference refusal ledger — the upstream `status_code` and
                // its four-class `cause` on the existing `inference_call` row
                // (0143_inference_refusal_ledger.sql).
                (143, "inference refusal ledger".to_owned()),
                // #1595 P2 (SAFe 6.0, SPEC_V2 §8.2 D79): the value stream, persistent team,
                // tranche↔team membership, the tranche's name and a project's tranche, plus the
                // value_stream/tranche/team position scopes (0144_safe_levels.sql, renumbered at
                // S13 above main's 0143).
                (144, "safe levels".to_owned()),
                // #1595 P3 (SAFe 6.0, SPEC_V2 §8.2 D79): business capabilities, epics, features,
                // the story→feature link and the capability disambiguation
                // (0145_safe_work_items.sql).
                (145, "safe work items".to_owned()),
                // #1595 P4 (SAFe 6.0, SPEC_V2 §8.2 D79): the cadence's ART, timebox and
                // release kind; PI objectives, ROAM risks and confidence votes
                // (0146_safe_cadence.sql).
                (146, "safe cadence".to_owned()),
                // #1595 P5 (SAFe 6.0, SPEC_V2 §8.2 D79): strategic themes, value-stream
                // budgets and the epic's horizon, business case and funding guardrail rows
                // (0147_safe_portfolio_governance.sql).
                (147, "safe portfolio governance".to_owned()),
                // #1595 P9 (SAFe 6.0, SPEC_V2 §8.2 D79): the architectural runway —
                // non-functional requirements scoped to exactly one programme, project or
                // enabler feature (0148_safe_runway.sql).
                (148, "safe runway".to_owned()),
                // #1595 P8 (SAFe 6.0, SPEC_V2 §8.2 D79): the global approval-gate vocabulary,
                // its auto-register trigger and the approval.gate foreign key
                // (0149_gate_kind.sql).
                (149, "gate kind".to_owned()),
                // #1735 P1: the benchmark case session's ref on the measured case; the comment
                // records the owner's 2026-12-06 test-material exception (0150_benchmark_case_session.sql).
                (150, "benchmark case session".to_owned()),
                // #1720 B08.7: the nullable (prompt_sha256, model_ref) provenance pair on an
                // agent step; in-flight runs stay NULL, never backfilled (0151_run_step_provenance.sql).
                (151, "run step provenance".to_owned()),
                // #1444 P2: the estate's dependency/endpoint health registry — a platform fact
                // with no tenant_id, no RLS and no seeded rows (0152_dependency_registry.sql;
                // renumbered from 0151 when main's run_step_provenance took that version).
                (152, "dependency registry".to_owned()),
                // conveyor#1692: BPMN 2.0 becomes the model layer's third language
                // (0153_bpmn_model_language.sql, renumbered above main's 0152_dependency_registry.sql).
                (153, "bpmn model language".to_owned()),
                // #1804: the versioned storyboard panel board, its tenant-scoped assets, scenes,
                // panels and byte-exact voice-over lines (0154_storyboard.sql; renumbered above
                // main's 0152/0153).
                (154, "storyboard".to_owned()),
                // conveyor#1820 U2: the tenant music library and the run's one attached bed
                // (0155_music_track.sql).
                (155, "music track".to_owned()),
                // conveyor#1821 (W2V gap U3): the needs-review queue — one open item per
                // (tenant, run) and the once-only 24-hour reminder stamp (0156_review_item.sql).
                (156, "review item".to_owned()),
                // conveyor#1725 P6 (M5T): the per-tenant service endpoint registry — one
                // destination per (tenant, service), the inference row copied, and the
                // rolling-deploy compatibility view (0157_tenant_service_endpoint.sql; renumbered
                // above main's 0156 at the 2026-12-09 merge; CR-M5T-007).
                (157, "tenant service endpoint".to_owned()),
                // conveyor#1725 P6 (M5T): the contract step — the compatibility view and the
                // retired single-purpose table are dropped (0158_drop_tenant_inference_view.sql).
                (158, "drop tenant inference view".to_owned()),
                // #1822 U4: timecoded annotations on run stages — the author, the optional
                // millisecond timecode and the open -> applied | dismissed lifecycle
                // (0159_run_annotation.sql; renumbered above main's 0157/0158 at the 2026-12-09 merge).
                (159, "run annotation".to_owned()),
                // conveyor#1942 P3: the producer's note persisted on the measured case
                // (0160_benchmark_case_note.sql; renumbered from 0159 above main's
                // 0159_run_annotation.sql at the 2026-12-10 merge).
                (160, "benchmark case note".to_owned()),
                // conveyor#1953 U5: storyboard branches — the hidden child project columns, the
                // branch link (root, base, head) and the recorded three-way merge
                // (0161_storyboard_branch.sql; renumbered above main's 0160_benchmark_case_note.sql
                // at the 2026-12-10 merge).
                (161, "storyboard branch".to_owned()),
                // conveyor#2030 (M5T CR-M5T-008): the closed provider settings a tenant
                // registers with a service destination (0162_tenant_service_endpoint_settings.sql;
                // renumbered from 0161 above main's 0161_storyboard_branch.sql at the merge).
                (162, "tenant service endpoint settings".to_owned()),
                // conveyor#2070: #2047's widening of tenant_service_endpoint's destination check
                // could not be an edit to the already-applied 0157 (its checksum is in the live
                // ledger); it ships as this new expand step (0163_tenant_service_endpoint_http_carry.sql;
                // renumbered from 0162 above main's 0162_tenant_service_endpoint_settings.sql at the
                // 2026-12-10 merge).
                (163, "tenant service endpoint http carry".to_owned()),
                // conveyor#2042 P1: the turn ceiling is the estate's 32
                // (0164_capability_max_iterations_32.sql; 0161-0163 are on main).
                (164, "capability max iterations 32".to_owned()),
                // #1992 W2V gap U6: a mobile-app screen capture bound to one store document and
                // the running -> complete review that scores it (0165_app_review.sql; renumbered
                // from 0164 after conveyor#2042 took 0164 on main).
                (165, "app review".to_owned()),
                // #1811: the publication gate's approval_policy row moves from the old key
                // `tool_authoring.publish` to the documented `tools.publish`
                // (0166_tools_publish_gate.sql; renumbered from 0164 behind main's
                // 0164_capability_max_iterations_32 and 0165_app_review set; the ledger
                // is gapless, so no buffer number is possible).
                (166, "tools publish gate".to_owned()),
                // #1979 R09: the typed evidence ledger — blog_claim, blog_artefact,
                // blog_open_question, blog_article_evidence and blog_review, each tenant-RLS'd
                // with a dossier identity in its unique key (0167_blog_evidence.sql; renumbered
                // from 0165 above main's 0165_app_review and 0166_tools_publish_gate at the
                // 2026-12-11 merge).
                (167, "blog evidence".to_owned()),
                // conveyor#2014: the UML class and sequence diagram types, non-mandatory at
                // C/HLD, backfilled for every existing tenant (0168_uml_class_sequence_artifacts.sql).
                (168, "uml class sequence artifacts".to_owned()),
                // conveyor#2312: a published tool version may carry the action's 1,200 s budget;
                // 0055's CHECK capped it at 300 and refused a default-step image_gen call
                // (0169_tool_timeout_bound.sql).
                (169, "tool timeout bound".to_owned()),
                // conveyor#2090 (LIFE.2): the transition's own typed baseline/post values,
                // written from the measurement readings (0170_benefit_transition_typed_values.sql;
                // renumbered from 0169 above main's 0169_tool_timeout_bound.sql at the
                // 2026-12-12 merge).
                (170, "benefit transition typed values".to_owned()),
                // conveyor#2090 (LIFE.12): the cadence that planned a WBS item, so a later PI
                // does not re-select it (0171_wbs_node_planned_cadence.sql; renumbered above the
                // same 0169-0170 set).
                (171, "wbs node planned cadence".to_owned()),
                // conveyor#2092 (TOOL.8): a published toolkit version is immutable — the
                // database refuses a rewrite of its defining columns, so a changed manifest is
                // a new `toolkit_version`, never an edit (0172_toolkit_publication_immutable.sql;
                // renumbered above the same 0169-0171 set).
                (172, "toolkit publication immutable".to_owned()),
                // conveyor#2335 C5: a certificate records how its statement links to the thing
                // it is about, and a gate can require stronger evidence than `assumed`
                // (0173_proof_link_grade.sql; renumbered above main's 0170-0172 at the
                // 2026-12-12 merge).
                (173, "proof link grade".to_owned()),
                // conveyor#2359 P4: the per-step fail-closed gate's `run_step_gate` verdict table
                // (0174_run_step_gate.sql; renumbered from 0173 above main's 0173_proof_link_grade
                // at the 2026-12-13 merge).
                (174, "run step gate".to_owned()),
                // conveyor#2359 P5: a tool declares a timeout class resolved into the existing
                // `timeout_secs` column at publish (0175_tool_timeout_class.sql).
                (175, "tool timeout class".to_owned()),
                // conveyor#2359 P7: a tool's declared scope echo is verified before redaction
                // (0176_tool_scope_echo.sql).
                (176, "tool scope echo".to_owned()),
                // conveyor#2359 P8: a repeatedly refused credential alias is quarantined
                // (0177_tool_credential_health.sql).
                (177, "tool credential health".to_owned()),
                // conveyor#2359 P6: the agent loop's liveness beat, read by the run-level
                // overdue sweep (0178_run_progress_overdue.sql; 0176 stays reserved for P7).
                (178, "run progress overdue".to_owned()),
                // #2443 P1: the usage ledger for non-model spend
                // (0179_usage_event.sql; renumbered from 0174 above main's
                // 0174_run_step_gate at the 2026-12-13 merge).
                (179, "usage event".to_owned()),
                // conveyor#2412: a schema-refused tool call leaves one ledger row carrying the
                // redacted, capped input the agent sent (0180_tool_call_refused_input.sql;
                // renumbered from 0179 at this merge over main's usage event).
                (180, "tool call refused input".to_owned()),
                // conveyor#2416: project-scoped verbatim narration phrases, acting direction,
                // pronunciation proposals and the accepted lexicon (0181_narration.sql;
                // renumbered from 0180 above main's 0180_tool_call_refused_input at the
                // 2026-12-14 merge).
                (181, "narration".to_owned()),
                // conveyor#2603: a schedule is identified by (tenant_id, kind, name) and carries
                // a stored catch-up policy (0182_schedule_identity.sql; renumbered above main's
                // 0181_narration at the 2026-12-14 merge).
                (182, "schedule identity".to_owned()),
                // conveyor#2604: legacy `meta.depends_on` is backfilled to typed `blocks`
                // `project_dependency` edges (0183_project_dependency_backfill.sql).
                (183, "project dependency backfill".to_owned()),
                // conveyor#2607: the worker's liveness heartbeat row, read by `/health/ready`
                // (0184_worker_heartbeat.sql).
                (184, "worker heartbeat".to_owned()),
                // conveyor#2634 (merqi M7): recorded toolkit probes and the separate signed
                // drop-register entry the live absence probe closes
                // (0185_tool_retirement.sql; renumbered from 0181 at this merge over main's
                // 0182–0184).
                (185, "tool retirement".to_owned()),
                // conveyor#2568 (owner plan U3): the external-source columns on `conversation`
                // (0186_conversation_external.sql; renumbered from 0182 over main's
                // 0182_schedule_identity .. 0185_tool_retirement at this merge).
                (186, "conversation external".to_owned()),
                // conveyor#2377 (D12): one capability definition — portfolio, parent and domain on
                // the aggregate, with every `business_capability` row copied in
                // (0187_capability_merge.sql; renumbered above main's 0186 at the
                // 2026-12-15 merge).
                (187, "capability merge".to_owned()),
                // conveyor#2377 (D12, P3): the nine per-tenant domains, a required `domain_id`
                // and the action patterns a capability covers
                // (0188_capability_domain_patterns.sql).
                (188, "capability domain patterns".to_owned()),
                // conveyor#2377 (D12, P4): the autonomy ceiling per capability with an optional
                // programme override (0189_capability_autonomy.sql).
                (189, "capability autonomy".to_owned()),
                // conveyor#2377 (D12, P5): the tenant halt row the invoke boundary reads before
                // any effect (0190_tenant_halt.sql).
                (190, "tenant halt".to_owned()),
                // conveyor#2377 (D12, U3): the site publish ledger (`site.publish` / `site.verify`)
                // (0191_site_publish.sql).
                (191, "site publish".to_owned()),
                // conveyor#2377 (D12, U3): lead capture dedupe and caps (`lead.capture`)
                // (0192_lead_capture.sql).
                (192, "lead capture".to_owned()),
                // conveyor#2377 (D12, U3): the governed Microsoft 365 sender config (`email.send`)
                // (0193_email_sender.sql).
                (193, "email sender".to_owned()),
                // conveyor#2377 (D12, U3): server-side recipient suppression (`email.send`)
                // (0194_email_suppression.sql).
                (194, "email suppression".to_owned()),
                // conveyor#2377 (D12, U3): the email send ledger, alignment record and the
                // `email_send` usage kind (0195_email_send.sql).
                (195, "email send".to_owned()),
                // conveyor#2377 (D12, U2): the book campaign catalogue — eight language editions
                // per product and the idempotent asset-import manifest
                // (0196_book_catalog.sql).
                (196, "book catalog".to_owned()),
                // conveyor#2377 (D12, U2): book requests, one-time download tokens, audiobook
                // events, email log and interview tokens (0197_book_requests_downloads.sql).
                (197, "book requests downloads".to_owned()),
                // conveyor#2377 (D12, U2): `card.start_at`, the 40-day follow-up step's trigger
                // (0198_book_followup.sql).
                (198, "book followup".to_owned()),
                // conveyor#2377 (D12, U2): coaching conversations and sessions over the existing
                // chat channel, plus the coaching turn flags (0199_book_coaching.sql).
                (199, "book coaching".to_owned()),
                // conveyor#2779 P3: the M8 strategy + brand capability — strategy sets, claims,
                // brand facts and brand identity (0200_strategy_capability.sql).
                (200, "strategy capability".to_owned()),
                // conveyor#2689: the PI materialiser writes the typed `card.wbs_node_id` link and
                // a partial unique index refuses a second card for the same deliverable
                // (0201_card_wbs_node_unique.sql; main's 0201 head).
                (201, "card wbs node unique".to_owned()),
                // conveyor#2433 M5A: storyboard authoring — board-scoped assets, panel images,
                // named snapshots and the panel/scene event feed (0202_storyboard_authoring.sql;
                // shifted after main's 0201_card_wbs_node_unique at the 2026-12-17 merge).
                (202, "storyboard authoring".to_owned()),
                // conveyor#2439: child-project ordering and project deliverables
                // (0203_project_lifecycle.sql).
                (203, "project lifecycle".to_owned()),
                // conveyor#2417: the run trace's checkpoint version — `runs.checkpoints.edit`
                // addresses a `run_step` row's recorded output with `If-Match`
                // (0204_run_step_version.sql).
                (204, "run step version".to_owned()),
                // conveyor#2671: the knowledge workbench's recorded read models — the run
                // context manifest, memory-record validity/exclusions and source passages/packs
                // (0205_knowledge_read_models.sql).
                (205, "knowledge read models".to_owned()),
                // conveyor#2784 (C2 data governance and management, H2-D1/H2-D2): the master
                // entity register, source-of-truth matrix and tenant-scoped identity crosswalk
                // (0206_master_data.sql).
                (206, "master data".to_owned()),
                // conveyor#2719 (AS-06.3): the contract request's purpose, scope and review date
                // (0207_architecture_contract_metadata.sql).
                (207, "architecture contract metadata".to_owned()),
                // conveyor#2719 (AS-31/AS-33): campaign, lead and sales-transition rows
                // (0208_campaign_lead_sales.sql).
                (208, "campaign lead sales".to_owned()),
                // conveyor#2679: task ownership, workflow status and blocker text
                // (0209_task_owner_status_blocker.sql; gapless after the 0201..0208 set).
                (209, "task owner status blocker".to_owned()),
                // conveyor#2782 (C2 H1-D1): data ownership, classification and retention policy
                // rows with their closed vocabularies (0210_data_governance.sql; renumbered from
                // 0202 at the 2026-12-17 batch merge).
                (210, "data governance".to_owned()),
                // conveyor#2782 (C2 H1-D2; DA-R10): data quality rules, versioned thresholds
                // and data incidents (0211_data_quality.sql). No metric table is added (D37).
                (211, "data quality".to_owned()),
                // M4 Wave D D4 (#2916): lead qualification snapshots and the one-per-card
                // handover record (0212_lead_qualification_handover.sql).
                (212, "lead qualification handover".to_owned()),
                // conveyor#2434: the tenant music library's lifecycle — category, description,
                // sniffed container, duration/bytes, attestor and soft retire
                // (0213_music_library_lifecycle.sql; renumbered from 0187 at the 2026-12-17
                // batch merge, after the 0210-0212 data-governance migrations).
                (213, "music library lifecycle".to_owned()),
                // conveyor#2441 (P3): the early-access signup queue — intake, Telegram and
                // super-admin decisions, provisioning steps and the additive P5 removal/retention
                // columns (0214_signup_approvals.sql; renumbered from 0202 over main's
                // 0202_storyboard_authoring .. 0213_music_library_lifecycle at the 2026-12-17
                // merge).
                (214, "signup approvals".to_owned()),
                // #2983: the governance & compliance domain — obligations, controls, assessments,
                // control tests, findings, CAPA actions, exceptions — plus waiver closure
                // evidence/actor and policy review metadata on the existing policy tables
                // (0215_governance_compliance.sql; renumbered from 0203 over main's 0202..0213 at
                // the 2026-12-17 merge).
                (215, "governance compliance".to_owned()),
                // conveyor#2984: the durable wait step kind that polls a named idempotent read
                // action until its output status is terminal (0216_process_step_wait_kind.sql;
                // renumbered after main's 0202-0215 set at the 2026-12-17 merge).
                (216, "process step wait kind".to_owned()),
                (217, "prompt audit identity".to_owned()),
                // Prompt-management plan Unit 2: finding application records who applied it, when
                // and the draft version it created (0218_prompt_finding_apply.sql; renumbered
                // from 0215 at the 2026-12-18 merge).
                (218, "prompt finding apply".to_owned()),
                // Prompt-management plan Unit 3: inference_call.call_role and the audit-exclusion
                // index predicate (0219_inference_call_call_role.sql; renumbered from 0216 at
                // the 2026-12-18 merge).
                (219, "inference call call role".to_owned()),
                // Prompt-management plan Unit 4: catalogue listing index and version lineage
                // (0220_prompt_catalogue_hardening.sql; renumbered from 0217 at the 2026-12-18
                // merge).
                (220, "prompt catalogue hardening".to_owned()),
                // Prompt-management plan Unit 5: a prompt recipe version is an eval subject
                // (0221_eval_prompt_subject.sql; renumbered from 0218 at the 2026-12-18 merge).
                (221, "eval prompt subject".to_owned()),
                // S1 conversation surface: the conversation's subject anchor (subject_kind +
                // subject_id, set together or both NULL) and seat binding (position_id)
                // (0223_conversation_surface.sql; renumbered from 0217 per conveyor#3044/#3045,
                // whose memory lane takes 0217-0222).
                (223, "conversation surface".to_owned()),
                // S1 intake: project_request conversation link, requester, objective, size,
                // complexity, autonomy, outputs, stage and promoted-scope columns
                // (0224_project_request_intake.sql; renumbered from 0218).
                (224, "project request intake".to_owned()),
                // S1 D-C: the nullable autonomy ceiling on programme and project
                // (0225_autonomy_ceiling.sql; renumbered from 0219).
                (225, "autonomy ceiling".to_owned()),
                // Memory-system defect fixes, renumbered 0226-0231 over main's 0217-0225:
                // active-record supersession index (0226), prune FK safety (0227), tenant memory
                // store (0228), memory provenance (0229), lesson integrity (0230), read-model
                // indexes (0231).
                (226, "active memory".to_owned()),
                (227, "prune fk safety".to_owned()),
                (228, "tenant memory store".to_owned()),
                (229, "memory provenance".to_owned()),
                (230, "lesson integrity".to_owned()),
                (231, "read model indexes".to_owned()),
                // conveyor#3209 P1: the tenant service registry's v2 fields, the nullable
                // strata destination, and the legacy inference/laya row + credential copy
                // (0232_tenant_service_endpoint_v2.sql).
                (232, "tenant service endpoint v2".to_owned()),
                // C-U2 (R-17, owner decision 2026-12-20): the optional trace_link.meta JSONB
                // citation metadata column, added with the eight new trace end types
                // (0233_trace_link_meta.sql).
                (233, "trace link meta".to_owned()),
                // T17 (#3138): publish materialisation provenance, `asset_template`, `tool_request`
                // (renumbered to 0234 over the #3147 0232 and #3148 0233 wave-1 migrations).
                (234, "authoring materialisation".to_owned()),
                // conveyor#3209 P2: the provider-slot sync outbox, last-pushed state and the
                // endpoint trigger that enqueues a pending update (0235_slot_sync_outbox.sql;
                // renumbered from 0234 over main's 0234_authoring_materialisation.sql at the
                // 2026-12-21 merge).
                (235, "slot sync outbox".to_owned()),
                // T6 (conveyor#3177): the GitHub channel's tenant-scoped fact rows — issues,
                // branches, pull requests, check runs, merges and their append-only history
                // (0236_github_channel.sql; renumbered from 0234 over main's
                // 0234_authoring_materialisation.sql and again to 0236 over main's
                // 0235_slot_sync_outbox.sql at the readiness-batch merge).
                (236, "github channel".to_owned()),
                // S16 deferred contract step (prompt-management follow-up): the `prompt_ref`
                // pin-shape CHECK, added NOT VALID so historical and prior-release rows stay
                // schema-valid while new rows must name `<key>@<version>` or NULL
                // (renumbered to 0237 over main's 0235_slot_sync_outbox.sql and 0236_github_channel.sql
                // at the 2026-12-21 merge).
                (237, "inference call prompt ref shape".to_owned()),
                // Prompt-management follow-up: context manifests anchored to a conversation turn,
                // an eval run or a prompt audit beside the run anchor, with tenant-composite
                // anchor FKs and per-case eval slot attribution on the call rows
                // (renumbered to 0238 over main's 0236_github_channel.sql at the 2026-12-21 merge).
                (238, "context manifest anchors".to_owned()),
                // scaffold: 0239_authoring_sources.sql
                (239, "authoring sources".to_owned()),
                // scaffold: 0240_authoring_questions.sql
                (240, "authoring questions".to_owned()),
                // scaffold: 0241_authoring_classify.sql
                (241, "authoring classify".to_owned()),
                // scaffold: 0242_portfolio_recommendations.sql
                (242, "portfolio recommendations".to_owned()),
                // scaffold: 0243_erp_register.sql
                (243, "erp register".to_owned()),
                // scaffold: 0244_retire_in_use.sql
                (244, "retire in use".to_owned()),
                // scaffold: 0245_outbox_idempotency.sql
                (245, "outbox idempotency".to_owned()),
                // scaffold: 0246_release_withdraw.sql
                (246, "release withdraw".to_owned()),
                // Wave E (owner-lifted ruling 26, 2026-12-22 local build-out):
                // 0247_sales_pipeline.sql — sales pipeline, company/contact, G5 link,
                // opportunity, deal, sales_step tables.
                (247, "sales pipeline".to_owned()),
                // 0248_sdr_conversation.sql — conversational SDR policy, conversation export,
                // qualification and handover link tables.
                (248, "sdr conversation".to_owned()),
                // 0249_gtm_engine.sql — GTM engine plan, cadence, loop run, step and measurement
                // tables.
                (249, "gtm engine".to_owned()),
                // 0250_improvement_baseline.sql — C1-D1 #3342 improvement_baseline table
                // (owner chose Option A 2026-12-22).
                (250, "improvement baseline".to_owned()),
                // Session 21 (2026-12-22 local build-out): A3 lineage closure, A4 data maturity
                // improvement, Wave E.3 proposals/pricing/contracts, C2 demand sequences,
                // campaign diagnostics, typed CRM lead links and Wave E.5 locale catalogue.
                (251, "lineage gap closure".to_owned()),
                (252, "data maturity improvement".to_owned()),
                (253, "proposals pricing contracts".to_owned()),
                (254, "demand sequences".to_owned()),
                (255, "campaign diagnostics".to_owned()),
                (256, "crm typed links".to_owned()),
                (257, "locale catalog".to_owned()),
                // Session 23 (2026-12-22 local build-out): campaign programme budget and
                // crossing approval (0258), ICP/persona/segment + strategy artefacts +
                // campaign management lifecycle (0259).
                (258, "campaign budget".to_owned()),
                (259, "icp gtm campaign management".to_owned()),
                // Session 23 (2026-12-22 local build-out, second batch): pricing/template/acceptance
                // (0260), campaign performance report + QC read + discovery record (0261), chart
                // extent on artifact_type (0263) and validator-deep composite document FKs +
                // append-only guards (0264).
                (260, "pricing acceptance".to_owned()),
                (261, "campaign performance discovery".to_owned()),
                (263, "artifact type chart extent".to_owned()),
                (264, "icp document composite fks and append only".to_owned()),
                // Latest validator-deep follow-up: tenant-composite document FKs on the 0260
                // tables and board/list FKs on discovery_record.
                (
                    265,
                    "tenant composite document and board list fks".to_owned()
                ),
                (266, "campaign budget fk and role check".to_owned()),
                // conveyor#3334 (post-rollout contract drop): delete the legacy BYO endpoint
                // alias rows (`inference`/`llm`/`laya`) and their legacy secret names, keeping
                // the canonical `llm_medium`/`decision_model` rows and secrets
                // (0267_tenant_service_endpoint_contract_drop.sql; main's number kept at the
                // 2026-12-23 merge; the lane's old 0267/0268 moved to 0282/0283).
                (267, "tenant service endpoint contract drop".to_owned()),
                // T6 (conveyor#3326): the tenant-scoped per-repository development gate set —
                // protected paths, required checks and the explicit auto-merge policy
                // (0268_dev_gate_set.sql; main's number kept at the 2026-12-23 merge).
                (268, "dev gate set".to_owned()),
                // conveyor#3501: the toolkit broker and published tool row carry
                // media.generate_image's 1,500 s budget (0269_tool_timeout_bound_1500.sql).
                (269, "tool timeout bound 1500".to_owned()),
                // conveyor#3532: existing published media.generate_image tool rows kept their
                // pre-0269 timeout because publish is content-idempotent; backfill them to
                // 1,500 s (0270_tool_row_timeout_backfill.sql; main's number kept at the
                // 2026-12-24 merge).
                (270, "tool row timeout backfill".to_owned()),
                // conveyor#3538: 0270 matched zero rows because `tool` is FORCE RLS and the
                // migration role carries no tenant GUC; re-apply under NO FORCE/FORCE
                // (0271_tool_row_timeout_backfill_rls.sql).
                (271, "tool row timeout backfill rls".to_owned()),
                // conveyor#3533 P2: a change to a slot-synced `<service>.token` secret enqueues
                // slot sync (0272_slot_sync_secret_trigger.sql).
                (272, "slot sync secret trigger".to_owned()),
                // conveyor#3517: price the Jeveration image surface at $0.04 per image
                // (0273_jeveration_price.sql).
                (273, "jeveration price".to_owned()),
                // Prompt-management follow-up: active `project_tranche_membership` rows
                // backfilled from pre-existing `project.tranche_id` assignments
                // (0274_project_tranche_membership_backfill.sql).
                (274, "project tranche membership backfill".to_owned()),
                // Prompt preparation policy (0275_prompt_prepare_policy.sql).
                (275, "prompt prepare policy".to_owned()),
                // Prompt compaction inference-call role (0276_prompt_compaction_call_role.sql).
                (276, "prompt compaction call role".to_owned()),
                // Signup removal lifecycle SECURITY DEFINER delete helpers
                // (0277_tenant_removal.sql).
                (277, "tenant removal".to_owned()),
                // conveyor#3563: generalise the published tool timeout backfill beyond
                // media.generate_image to every action whose budget moved
                // (0278_tool_row_timeout_backfill_general.sql; renumbered from 0272 over main's
                // 0272-0277 at the 2026-12-24 merges).
                (278, "tool row timeout backfill general".to_owned()),
                // conveyor#3563: the capability_agent timeout bound moves with MAX_TIMEOUT_SECS
                // to 1,500 s (0279_capability_agent_timeout_bound_1500.sql).
                (279, "capability agent timeout bound 1500".to_owned()),
                // conveyor#3153 (P3): the tenant-scoped waiver/PDCA review calendar
                // (0280_waiver_review_calendar.sql; originally 0269 at the 2026-12-23 merges,
                // shifted over main's later blocks to 0282 at the 2026-12-24 sixth merge over
                // main's 0274-0279).
                (280, "waiver review calendar".to_owned()),
                // conveyor#3159 (C-U4, absorbs DU1): tenant-composite scope anchors on
                // `model`, `strategy_set` and `campaign` (0281_strategy_architecture_join.sql).
                (281, "strategy architecture join".to_owned()),
                // conveyor#3111 (WP-14, BA1.3): the three Phase B Business-layer artifact_type
                // rows — business_footprint, functional_decomposition, value_stream_stages
                // (0282_phase_b_business_artifact_types.sql).
                (282, "phase b business artifact types".to_owned()),
                // conveyor#3339 (WFK.1–WFK.2): the architecture review calendar's waiver
                // reference becomes a tenant-composite FK
                // (0283_waiver_review_calendar_tenant_fk.sql).
                (283, "waiver review calendar tenant fk".to_owned()),
                // conveyor#3165 (DU4, R-15): the retired duplicate `business_capability` table
                // is dropped by a contract migration after one release with no reader; the
                // merged `capability` aggregate is the one capability definition
                // (0284_drop_business_capability.sql).
                (284, "drop business capability".to_owned()),
                // Phase D Technology Architecture artifact types (ADM-D-GAP-01/02; migration
                // 0285_phase_d_technology_artifact_types.sql).
                (285, "phase d technology artifact types".to_owned()),
                // WP-2 / WP-3 seeds: the two remaining UML diagram families, the thirteen
                // ArchiMate 3.2 standard viewpoints and the two Preliminary catalog types
                // (0286_architecture_standard_diagram_types.sql).
                (286, "architecture standard diagram types".to_owned()),
                // conveyor#3154 (WP-2 P2): the skill assessment job_catalogue link and the
                // runtime owner role on both assessment tables
                // (0287_skill_assessment_links.sql).
                (287, "skill assessment links".to_owned()),
                // conveyor#3151 (C-U1, absorbs DU2): the seven tenant-editable default capability
                // domains and the 9→7 remap
                // (0288_capability_domain_vocabulary.sql).
                (288, "capability domain vocabulary".to_owned()),
                // GTM G3: the append-only tenant-scoped read model for direct `produce.qc`
                // invocation verdicts/findings/evidence (0289_produce_qc_result.sql).
                (289, "produce qc result".to_owned()),
                // Lane migrations renumbered 0247–0260 over main's 0239–0246 at the 2026-12-23 merge.
                // R1 of the research capability (conveyor#3423): the tenant research profile,
                // its immutable versioned definitions and the project pin
                // (0290_research_profile.sql).
                (290, "research profile".to_owned()),
                // R2 of the research capability (conveyor#3423): the research source, the
                // versioned lockable protocol and the versioned sealable corpus with its
                // members (0291_research_protocol_corpus.sql).
                (291, "research protocol corpus".to_owned()),
                // R3 of the research capability (conveyor#3423): the evidence spine — the
                // hash-pinned evidence location, the typed observation, the typed claim and
                // the claim->evidence link (0292_research_evidence.sql).
                (292, "research evidence".to_owned()),
                // R4 of the research capability (conveyor#3423): the PRISMA screening kernel —
                // assignments, blinded decisions, conflicts and adjudication, computed flow,
                // the auto-exclusion policy and score stream, the completion snapshot and the
                // duplicate-cluster proposal/resolution tables (0293_research_screening.sql).
                (293, "research screening".to_owned()),
                // R5 of the research capability (conveyor#3423): the content-addressed
                // analysis specification, the append-only analysis run and its manifest
                // (0294_research_analysis.sql).
                (294, "research analysis".to_owned()),
                // R6 of the research capability (conveyor#3423): the prepared output snapshot,
                // the compiled hash-pinned documents and the publication gate
                // (0295_research_output.sql).
                (295, "research output".to_owned()),
                // R7 of the research capability (conveyor#3423): the terminology mapping of a
                // mapping claim — the legal research profile's structured cross-vocabulary link
                // (0296_research_terminology_mapping.sql).
                (296, "research terminology mapping".to_owned()),
                // R8 of the research capability (conveyor#3423): the research tools'
                // proposal-only stores — the search strategy, the extraction proposal and the
                // appraisal draft (0297_research_tools.sql).
                (297, "research tools".to_owned()),
                // R9-A of the research capability (conveyor#3423): the strategy_claim consumer
                // link to accepted research claims and evidence (0298_research_consumers.sql).
                (298, "research consumers".to_owned()),
                // R9-B of the research capability (conveyor#3423): the apps/scientific
                // evidence-review compatibility primitives — the import batch and its records,
                // and the sealed export bundle over a published output
                // (0299_research_compat.sql).
                (299, "research compat".to_owned()),
                // R12 of the research capability (conveyor#3423): the remaining
                // evidence-review compatibility primitives — the immutable evidence spine
                // snapshot and the recorded dedupe pass (0300_research_compat_gaps.sql).
                (300, "research compat gaps".to_owned()),
                // R13-A of the research capability (conveyor#3423): the capability-pack
                // primitive — one append-only tenant row per installed pack
                // (0301_research_packs.sql).
                (301, "research packs".to_owned()),
                // R13-B of the research capability (conveyor#3423): the search execution
                // record — one append-only run per executed search strategy
                // (0302_research_search_run.sql).
                (302, "research search run".to_owned()),
                // R13-C of the research capability (conveyor#3423): the wider analysis method
                // vocabulary — diagnostic accuracy, decision tree, Markov cohort and experiment
                // engines (0303_research_analysis_methods.sql).
                (303, "research analysis methods".to_owned()),
                // R14-B of the research capability (conveyor#3423): the AHTAPol healthcare
                // depth — cost-effectiveness, budget-impact and rate-meta engines
                // (0304_research_analysis_methods_2.sql).
                (304, "research analysis methods 2".to_owned()),
                // R15-D of the research capability (conveyor#3423): the brand-fact citation
                // link and the ordinary (non-canonical) guideline registry
                // (0305_research_brand_guideline.sql).
                (305, "research brand guideline".to_owned()),
                // R16-0 of the research capability (conveyor#3423): department names are unique
                // per industry rather than per tenant, so a research template installs over an
                // HTA tenant that shares a department name (0306_department_industry_name.sql).
                (306, "department industry name".to_owned()),
                // R16-0 of the research capability (conveyor#3423): the dedupe cluster row is
                // append-only at the trigger too, while UPDATE stays granted for its FOR UPDATE
                // resolution lock (0307_dedupe_cluster_append_only.sql).
                (307, "dedupe cluster append only".to_owned()),
                // R16-A of the research capability (conveyor#3423): widen the source-kind and
                // screening-decision vocabularies to the profile vocabularies and `uncertain`
                // (0308_research_vocabularies.sql).
                (308, "research vocabularies".to_owned()),
                // R16-A of the research capability (conveyor#3423): the probabilistic analysis
                // method and the EtD / model-structure appraisal frameworks
                // (0309_research_analysis_psa_appraisal.sql).
                (309, "research analysis psa appraisal".to_owned()),
                // R16-A of the research capability (conveyor#3423): mapping validity interval
                // and licence/display class (0310_research_terminology_mapping_metadata.sql).
                (310, "research terminology mapping metadata".to_owned()),
                // R16-A of the research capability (conveyor#3423): job catalogue keys are
                // unique per industry rather than per tenant (0311_job_industry_key.sql).
                (311, "job industry key".to_owned()),
                // R16 audit fix: a reopened screening conflict clears its prior unblinding
                // record so a fresh unblinding can proceed (0312_research_screening_conflict_reopen.sql).
                (312, "research screening conflict reopen".to_owned()),
                // R16 audit fix: runtime DELETE is revoked on the research parent rows and the
                // immutable version rows refuse DELETE so no cascade removes history
                // (0313_research_immutable_parent_delete.sql).
                (313, "research immutable parent delete".to_owned()),
                // R19-A audit fix: the research lifecycle and settlement state machines are
                // enforced at the database (protocol/profile lifecycle triggers, frozen
                // settlement stamps) and the import record carries the `rights_denied`
                // quarantine reason (0314_research_r19_guards.sql).
                (314, "research r19 guards".to_owned()),
                // R20-AUDIT-15: the database gate guards verify the named approval is an
                // approved research.observation.accept / research.claim.accept /
                // research.output.publish gate on the acceptance and publication transitions
                // (0315_research_r20_gate_guards.sql).
                (315, "research r20 gate guards".to_owned()),
                // R20-A (conveyor#3423): per-(action x use_basis) content-rights grants
                // (0316_research_rights_grant.sql).
                (316, "research rights grant".to_owned()),
                // R20-C (conveyor#3423): analysis use_mode and the append-only diagnostic
                // decision (0317_research_diagnostic_decision.sql).
                (317, "research diagnostic decision".to_owned()),
                // R20-D (conveyor#3423): withdraw/supersede states, the successor link and the
                // widened output lifecycle (0318_research_output_withdraw.sql).
                (318, "research output withdraw".to_owned()),
                // R20-P (conveyor#3423): the extraction-acceptance and appraisal-judgement
                // outcome rows of the two human-only phase gates
                // (0319_research_acceptance_gates.sql).
                (319, "research acceptance gates".to_owned()),
                // R20-Q (conveyor#3423): the append-only Chain-of-Verification pass record
                // (0320_research_verification_run.sql).
                (320, "research verification run".to_owned()),
                // R20-I (conveyor#3423): the optional release pin (system, release) on both
                // sides of a terminology mapping (0321_research_terminology_release_pin.sql).
                (321, "research terminology release pin".to_owned()),
                // R20-O (conveyor#3423): the rich ProposalBundle fields on the extraction
                // proposal and appraisal draft rows (0322_research_proposal_bundle.sql).
                (322, "research proposal bundle".to_owned()),
                // R20-M (conveyor#3423): the append-only field-provenance row with typed
                // absence and completeness claims (0323_research_field_provenance.sql).
                (323, "research field provenance".to_owned()),
                // R20-N (conveyor#3423): the half-open valid-time and knowledge-time intervals
                // on claims, observations and ordinary guidelines (0324_research_bitemporal.sql).
                (324, "research bitemporal".to_owned()),
                // R20-G (conveyor#3423): the ResearchObject study grouping and its
                // included-only, citation-preconditioned members (0325_research_object.sql).
                (325, "research object".to_owned()),
                // R20-K (conveyor#3423): the source authority-verification level and the
                // append-only surveillance check record (0326_research_source_surveillance.sql).
                (326, "research source surveillance".to_owned()),
                // R20-H + R20-J (conveyor#3423): the evidence-synthesis depth and the
                // survival/economic method vocabulary
                // (0327_research_synthesis_survival_methods.sql).
                (327, "research synthesis survival methods".to_owned()),
                // Session-12 deep-validation fix (conveyor#3423): the output guard froze the
                // publication fields in the immutable snapshot tuple
                // (0328_research_output_guard_publication_fix.sql).
                (328, "research output guard publication fix".to_owned()),
                // copilot turn idempotency key (conveyor#3765, 0329_turn_client_key.sql).
                (329, "turn client key".to_owned()),
                // Owner direction 2026-12-25: the sales-acceptance → ERP invoice bridge; an
                // `erp_invoice` may record the accepted `sales_contract_acceptance` it was
                // generated from (0330_sales_acceptance_invoice_bridge.sql, renumbered from
                // 0290 after #3728 reserved 0290 and the research lane took 0290-0328).
                (330, "sales acceptance invoice bridge".to_owned()),
                // conveyor#3728: the approved `tranche.reopen` gate that re-authorised a tranche
                // through the governed `tranches.reopen` action, renumbered from 0290 to 0329 over
                // the research lane's 0290-0328 at the 2026-12-26 batch-3 merge, then to 0331 over
                // main's 0329_turn_client_key at the 2026-12-26 origin/main merge
                // (0331_tranche_reopen.sql).
                (331, "tranche reopen".to_owned()),
                // conveyor#3835 (ADR 0043 / A4 gap `surface-wbs-dependency`): typed WBS-to-WBS
                // `needs` dependency edges (0332_wbs_dependency.sql).
                (332, "wbs dependency".to_owned()),
                // Surface action replay containment (#3766 P5/P8): the tenant-scoped nonce
                // store with its composite unique key and RLS
                // (0333_surface_action_nonce.sql; renumbered above the carrier's 0332 at the
                // 2026-12-28 Batch A fold).
                (333, "surface action nonce".to_owned()),
                // conveyor#3770: the recommendation evidence fingerprint, computed time and
                // acceptance attribution columns on portfolio_recommendation
                // (0334_portfolio_recommendation_truth.sql).
                (334, "portfolio recommendation truth".to_owned()),
                // #3771 P8: queued-media promotion provenance and claim/lease columns
                // (0335_authoring_promote_provenance.sql).
                (335, "authoring promote provenance".to_owned()),
                // conveyor#3772: operator list/replay of failed slot_sync_outbox rows — replay
                // attribution, fold link, skip_reason, attempt/replay history, the failed partial
                // index and the (tenant, service) advisory lock on enqueue
                // (0336_slot_sync_replay.sql).
                (336, "slot sync replay".to_owned()),
                // conveyor#3769 P6: the capability_agent timeout bound moves 60 s above the
                // 1,500 s tool ceiling to 1,560 s
                // (0337_capability_agent_timeout_bound_1560.sql).
                (337, "capability agent timeout bound 1560".to_owned()),
                // ADR 0043 / status overview 2026-12-27 C1 (conveyor#4371 Batch B finding 3):
                // `run.started_by` records the run's starter so a run-scoped delivery gate
                // refuses that person's decision (0338_run_started_by.sql).
                (338, "run started by".to_owned()),
                // conveyor#4675: one active Telegram binding per bot identity, globally
                // (0339_telegram_bot_identity.sql).
                (339, "telegram bot identity".to_owned()),
                // conveyor#4595: enquiries over a soft limit are held for review
                // (0340_lead_held_enquiry.sql).
                (340, "lead held enquiry".to_owned()),
                // conveyor#4618: an undecided held enquiry expires after 90 days
                // (0342_lead_held_enquiry_expiry.sql).
                (342, "lead held enquiry expiry".to_owned()),
                // RQ-13 (MSP-3): a new campaign needs its programme and project, and neither can
                // be removed; rows from before 0281 stay usable
                // (0345_campaign_anchor_guard.sql; renumbered from 0340).
                (345, "campaign anchor guard".to_owned()),
                // conveyor#4773: erase one website prospect's personal data on request
                // (0349_lead_erasure.sql; 0346-0348 belong to other lanes).
                (349, "lead erasure".to_owned()),
            ],
            "the embedded migration set is {embedded:?}; a wrong sqlx::migrate! path or a \
             file outside the set changes it"
        );
    }

    #[test]
    fn runtime_grants_grant_before_revoking_the_immutable_and_anchor_rows() {
        let sql = RUNTIME_GRANTS_SQL;
        let grant = sql
            .find("GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES")
            .expect("the schema-wide GRANT is what makes a later table visible");
        let revoke = sql
            .find("REVOKE UPDATE, DELETE ON audit_event")
            .expect("audit_event must be revoked after the grant");
        assert!(
            grant < revoke,
            "the schema-wide GRANT must come BEFORE the audit_event revoke, or the grant \
             re-grants UPDATE/DELETE and the append-only guarantee silently disappears"
        );
        for narrow in [
            "REVOKE UPDATE ON event FROM conveyor_runtime",
            "REVOKE UPDATE ON action_invocation FROM conveyor_runtime",
            "REVOKE DELETE ON tenant, app_user FROM conveyor_runtime",
        ] {
            let at = sql
                .find(narrow)
                .unwrap_or_else(|| panic!("{narrow:?} is missing from the runtime grants"));
            assert!(
                grant < at,
                "{narrow:?} must come AFTER the schema-wide GRANT, or the grant re-grants it"
            );
        }
        assert!(
            !sql.contains("REVOKE DELETE ON event"),
            "event.prune needs DELETE on event; only UPDATE is revoked"
        );
        assert!(
            sql.contains("REVOKE ALL ON _sqlx_migrations"),
            "the migration ledger is not application data"
        );
    }
}
