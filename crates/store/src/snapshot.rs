//! Read-only, public-safe snapshots of a tenant — the data the design site renders.
//!
//! Every query selects an explicit column list; `SELECT *` is never used, so a column added by a
//! later migration cannot leak into a public file by accident. The secret table is read for
//! **metadata only** (`name`, `scope`, timestamps) — never `ciphertext`, never `key_id`. User
//! rows carry a display name, never an email or an OIDC subject.
//!
//! The caller runs this inside one `BEGIN READ ONLY` transaction scoped to the tenant
//! ([`crate::begin_scoped`] + `SET TRANSACTION READ ONLY`), so the whole snapshot is one
//! consistent read and no statement can write.
//!
//! Postgres renders each row set with `jsonb_agg(to_jsonb(t) ORDER BY …)`: the JSONB text form
//! is normalised by the server, so the same rows produce the same bytes on every run. Any
//! ordering that matters is in the `ORDER BY`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::architecture as vocab;
use conveyor_domain::inference::UsageGroup;
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::architecture::{
    GateArtifact, GateArtifactEntry, GateArtifactType, GateContract, GateProfile, GateReview,
    GateWaiver, adopted_profile_rank, earlier_unaccepted_phase, evaluate_phase_gate,
    phase_node_status_blocks, preliminary_principles_check,
};
use crate::public_rows::{PUBLIC_CARD_TYPES, PublicScope, listed};

/// The six public files plus the data every file is built from.
#[derive(Debug)]
pub struct SnapshotData {
    /// `programme.json` data: the programme and project rows.
    pub programme: Value,
    /// `organisation.json` data: the organisation spine (empty before T0 lands).
    pub organisation: Value,
    /// `config.json` data: catalogue, capabilities, agents, procedures, prompts, schedules.
    pub config: Value,
    /// `work.json` data: boards, lists, cards, runs, approvals, comments, people, and each
    /// project's observed activity window.
    pub work: Value,
    /// `msp.json` data: the programme-definition records — benefit profiles, the benefits map,
    /// realization, stakeholder profiles, tranches and their reviews, baselines, cadence, WBS,
    /// registers and typed project dependencies.
    pub msp: Value,
    /// `artefacts.json` data: governed assets and document metadata.
    pub artefacts: Value,
    /// `architecture.json` data: the TOGAF ADM capability's rows — profiled standard, artefacts
    /// with their entries and links, contracts, the board, the compliance reviews and waivers,
    /// and the two assessment baselines.
    pub architecture: Value,
    /// `compliance.json` data: the compliance domain's rows — obligations, controls and their
    /// mapping, assessments, control tests, findings, CAPA actions and exceptions (#2983).
    pub compliance: Value,
    /// `ops.json` data: the incident cards the T7 lifecycle writes — service, severity, the four
    /// timestamps and the runbook/postmortem links. Never the triage narrative or the evidence:
    /// those are the operator's text, not the programme's public record.
    pub ops: Value,
    /// `measure.json` data: inference aggregates (no prompt or response bodies exist), including
    /// the per-project and per-card spend the delivery view reads.
    pub measure: Value,
    /// `delivery.json` data: each delivery unit's charter, immutable steps, the three gates and
    /// its closure (#782 P1). A unit with no issue reference or closure says `not recorded`.
    pub delivery: Value,
    /// `proofs.json` data: the recorded delivery-proof certificates, one row each with its
    /// subject, specification digest, theorem, verdict, trust, link grade, link evidence and
    /// certificate digest (#2423). SHA-256 values only — the certificate's Lean source and
    /// canonical facts stay out of the public pack.
    pub proofs: Value,
    /// The programme's health: tranche reconciliation, benefit transitions, unit counts and the
    /// published documents' provenance coverage (#782 P1).
    pub programme_health: Value,
    /// Secret **metadata** — never a value, never a key id.
    pub secrets: Value,
}

/// Build a JSON object from owned section values by moving them in.
///
/// `json!({"k": value})` converts every value through `to_value(&value)`, deep-copying the whole
/// row set; the snapshot assembly moves its sections instead (#4414). The `"key": value` spelling
/// is kept because the static acceptance markers in `docs/evidence/t10/plan.json` and
/// `scripts/ci/tests/t9_adm_phase_gate.sh` name these section lines verbatim.
macro_rules! section {
    ($($key:literal : $value:expr),* $(,)?) => {
        object(vec![$(($key, $value)),*])
    };
}

/// Read one tenant's snapshot. The caller owns the transaction and must set it read-only.
pub async fn snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<SnapshotData, sqlx::Error> {
    let tenant_id = tenant.as_uuid();

    let programme = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.name), '[]'::jsonb) FROM (
             SELECT id, portfolio_id, name, status, owner_user_id, shared_config, version,
                    created_at, updated_at
               FROM programme WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut projects = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key), '[]'::jsonb) FROM (
             SELECT p.id, p.key, p.name, p.description, p.status, p.programme_id,
                    p.tranche_id,
                    p.portfolio_id, p.project_type_code, p.phase_code, p.repo_url,
                    p.programme_stage, p.meta,
                    p.version, p.created_at, p.updated_at,
                    (SELECT count(*) FROM board b WHERE b.project_id = p.id) AS board_count,
                    (SELECT count(*) FROM board b JOIN card c ON c.board_id = b.id
                      WHERE b.project_id = p.id) AS card_count
               FROM project p WHERE p.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;

    let mut boards = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id, t.position, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, name, position, version, created_at
               FROM board WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut lists = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.board_id, t.position, t.id), '[]'::jsonb) FROM (
             SELECT id, board_id, name, position, kind, color, wip_limit, version
               FROM list WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut cards = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT c.id, c.board_id, c.list_id, c.card_type_id, c.feature_id, c.parent_card_id,
                    c.name,
                    c.position, c.due_at, c.archived_at, c.assignee_id,
                    -- `people` publishes the members; an assignee who is not one stays unnamed.
                    (SELECT u.display_name FROM app_user u
                       JOIN membership m ON m.user_id = u.id AND m.tenant_id = c.tenant_id
                      WHERE u.id = c.assignee_id LIMIT 1) AS assignee_name,
                    c.list_changed_at, c.created_by,
                    c.version, c.created_at, c.updated_at,
                    -- The plan seed's named keys only. `card.meta` is free-form JSONB and may
                    -- hold a person's text; the public payload never selects the whole object.
                    c.meta ->> 'unit_key' AS unit_key,
                    -- A rework package's typed keys; absent meta is SQL NULL, rendered as JSON
                    -- null, never as an empty string.
                    c.meta ->> 'rework_key' AS rework_key,
                    c.meta ->> 'rule' AS rule,
                    c.meta ->> 'severity' AS severity,
                    c.meta -> 'issue' AS issue,
                    c.meta ->> 'process_key' AS process_key,
                    c.meta ->> 'plan' AS plan,
                    -- A coach card repeats this card's title; published so a stored pack can be
                    -- checked by id.
                    c.meta ->> 'interrupted_card_id' AS interrupted_card_id
               FROM card c
              WHERE c.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // #1191 (SPEC_V2 §5.8, D69): each work package's spec travels with its card — the story,
    // its parsed Gherkin scenarios, the INVEST DoR and the derived DoD — so the public pack
    // carries exactly what `cards.spec_get` returns instead of a second projection.
    attach_work_package_specs(&mut *conn, tenant, &mut cards).await?;
    // Read after the rows it judges: a card or a project that becomes private between the two
    // reads is withheld.
    let public_scope = crate::public_rows::scope_tx(&mut *conn, tenant).await?;
    let card_types = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.code), '[]'::jsonb) FROM (
             SELECT id, code, label, definition, is_active, version
               FROM card_type WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut runs = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, card_id, project_id, status, attempt, error_class, process_id,
                    workflow_id, workflow_step_id, capability_id, capability_agent_id,
                    parent_run_id, step_id, depth, process_version, started_at, finished_at,
                    version, created_at, updated_at, scenario_keys,
                    work_package_spec_version
               FROM run WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut run_steps = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.run_id, t.position, t.attempt, t.id), '[]'::jsonb) FROM (
             SELECT id, run_id, process_step_id, position, attempt, action, status, node_id,
                    input_hash, output_hash, duration_ms, procedure_version, started_at,
                    finished_at, created_at, updated_at, scenario_keys
               FROM run_step WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // Each project's observed activity window — the actuals a Gantt bar is drawn from. Built from
    // events (cards and runs) rather than from `project.created_at`, so a bar starts when work
    // started, not when the row was inserted. A project with no event is absent here; the page
    // then shows its row without a bar rather than inventing one.
    let mut project_activity = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id), '[]'::jsonb) FROM (
             SELECT project_id, min(ts) AS started_at, max(ts) AS last_activity_at
               FROM (
                    SELECT b.project_id, c.created_at AS ts
                      FROM board b JOIN card c ON c.board_id = b.id AND c.tenant_id = b.tenant_id
                     WHERE b.tenant_id = $1
                    UNION ALL
                    SELECT b.project_id, c.list_changed_at
                      FROM board b JOIN card c ON c.board_id = b.id AND c.tenant_id = b.tenant_id
                     WHERE b.tenant_id = $1
                    UNION ALL
                    SELECT b.project_id, c.archived_at
                      FROM board b JOIN card c ON c.board_id = b.id AND c.tenant_id = b.tenant_id
                     WHERE b.tenant_id = $1 AND c.archived_at IS NOT NULL
                    UNION ALL
                    SELECT r.project_id, r.created_at FROM run r WHERE r.tenant_id = $1
                    UNION ALL
                    SELECT r.project_id, r.started_at
                      FROM run r WHERE r.tenant_id = $1 AND r.started_at IS NOT NULL
                    UNION ALL
                    SELECT r.project_id, r.finished_at
                      FROM run r WHERE r.tenant_id = $1 AND r.finished_at IS NOT NULL
               ) events
              WHERE project_id IS NOT NULL
              GROUP BY project_id
         ) t",
        tenant_id,
    )
    .await?;
    let mut approvals = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, run_id, card_id, project_id, gate, kind, status, required_decisions,
                    requested_by, expires_at, meta, version, created_at, updated_at
               FROM approval WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut approval_decisions = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT d.id, d.approval_id, d.approver_id, u.display_name AS approver_name,
                    d.decision, d.decided_by_kind, d.via, d.created_at
               FROM approval_decision d LEFT JOIN app_user u ON u.id = d.approver_id
              WHERE d.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut comments = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT c.id, c.card_id, c.author_id, u.display_name AS author_name,
                    c.edited_at, c.version, c.created_at, c.updated_at
               FROM comment c LEFT JOIN app_user u ON u.id = c.author_id
              WHERE c.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let people = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.display_name, t.id), '[]'::jsonb) FROM (
             SELECT u.id, u.display_name, u.kind, u.status
               FROM app_user u
              WHERE EXISTS (SELECT 1 FROM membership m
                             WHERE m.user_id = u.id AND m.tenant_id = $1)
         ) t",
        tenant_id,
    )
    .await?;

    let mut catalogue = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.kind, t.sort, t.code), '[]'::jsonb) FROM (
             SELECT id, kind, code, label, meta, sort, is_active, version
               FROM catalogue_entry WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut capabilities = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.code), '[]'::jsonb) FROM (
             SELECT id, code, label, description, status, kind, meta, version
               FROM capability WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut agents = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key), '[]'::jsonb) FROM (
             SELECT id, capability_id, key, status, role, model_ref, prompt_ref, params,
                    allowed_actions, max_iterations, timeout_secs, version
               FROM capability_agent WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut processes = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key, t.version), '[]'::jsonb) FROM (
             SELECT id, key, title, description, status, version, card_type_id, owner_user_id,
                    capability_id, list_kind, project_type_id, outputs, created_at, updated_at
               FROM process WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut process_steps = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.process_id, t.position), '[]'::jsonb) FROM (
             SELECT id, process_id, position, action, input_template, gate_kind, on_result,
                    max_attempts, kind, actor, capability_id, process_agent_id, procedure_id,
                    child_process_key, created_at, updated_at
               FROM process_step WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut procedures = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key, t.version), '[]'::jsonb) FROM (
             SELECT id, key, title, description, status, version, definition_of_ready,
                    definition_of_done, acceptance_criteria, inspection, outputs,
                    created_at, updated_at
               FROM procedure WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut prompts = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key, t.version), '[]'::jsonb) FROM (
             SELECT id, key, version, status, title
               FROM prompt WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut prompt_sections = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.prompt_id, t.position), '[]'::jsonb) FROM (
             SELECT id, prompt_id, position, source_kind, required, template
               FROM prompt_section WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut schedules = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.kind, t.name), '[]'::jsonb) FROM (
             SELECT id, kind, name, catch_up_policy, cron, timezone, enabled, next_run_at,
                    last_run_at, version
               FROM schedule WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;

    let mut assets = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.kind, t.key), '[]'::jsonb) FROM (
             SELECT id, kind, key, title, status, version, supersedes_id,
                    superseded_by_id, project_id, owner_user_id, phase_code, effort, reach,
                    impact, confidence, links, meta, created_at, updated_at
               FROM governed_asset WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // Only published, active outputs. The public snapshot is the one place a document leaves the
    // tenant, so the filter is the publication decision — never "every row that exists". The
    // projection is a white-list: id, owner, title and timestamps. A body, a content hash or free
    // metadata would be a second, unintended disclosure.
    let mut documents = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, card_id, kind, title, category, unit, publishable,
                    published_at, updated_at, created_at
               FROM document
              WHERE tenant_id = $1 AND published_at IS NOT NULL AND status = 'active'
         ) t",
        tenant_id,
    )
    .await?;

    // The metering totals. Money is never a stored ledger column (SPEC_V2 D52): `inference_call`
    // stores tokens and the cost is derived at read time from `commercial_price`, with the exact
    // formula `metrics.usage` and `inference_usage.report` use — a token-priced model by prompt
    // and completion tokens, a unit-priced model by `usage_units`. A call the price join cannot
    // price contributes NULL (zero to the sum) and is counted in `unpriced_calls`, mirroring
    // `metrics.usage`, so "no price" never renders as "free". `tool_cost_usd` is the
    // `tool_call` ledger's own recorded cost. Money is rounded to 6 decimals and stays a JSON
    // number in the snapshot (the per-project/per-card rows keep the report's decimal string).
    let inference_totals: Value = sqlx::query_scalar(
        "WITH priced AS (
             SELECT ic.prompt_tokens, ic.completion_tokens, ic.total_tokens, ic.cache_status,
                    ic.outcome,
                    CASE
                        WHEN p.model IS NULL THEN NULL
                        WHEN p.unit = 'token' THEN
                            (ic.prompt_tokens::numeric * p.input_usd_per_1m
                             + ic.completion_tokens::numeric * p.output_usd_per_1m) / 1000000
                        WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * p.unit_usd
                        ELSE NULL
                    END AS row_cost
               FROM inference_call ic
               LEFT JOIN commercial_price p
                      ON p.model = coalesce(ic.served_model, ic.model)
                     AND ((p.unit = 'token' AND ic.usage_unit IS NULL) OR p.unit = ic.usage_unit)
              WHERE ic.tenant_id = $1
         )
         SELECT jsonb_build_object(
             'calls', count(*),
             'prompt_tokens', COALESCE(sum(prompt_tokens), 0),
             'completion_tokens', COALESCE(sum(completion_tokens), 0),
             'total_tokens', COALESCE(sum(total_tokens), 0),
             'cache_hit_calls', COALESCE(sum((cache_status = 'hit')::int), 0),
             'cache_write_calls', COALESCE(sum((cache_status = 'write')::int), 0),
             'cache_miss_calls', COALESCE(sum((cache_status = 'miss')::int), 0),
             'unknown_cache_calls', COALESCE(sum((cache_status = 'unknown')::int), 0),
             'non_ok_calls', COALESCE(sum((outcome <> 'ok')::int), 0),
             'cost_usd', COALESCE(round(sum(row_cost), 6), 0),
             'unpriced_calls', count(*) - count(row_cost),
             'tool_cost_usd', (
                 SELECT COALESCE(round(sum(cost), 6), 0)
                   FROM tool_call WHERE tenant_id = $1
             )
         ) FROM priced",
    )
    .bind(tenant_id)
    .fetch_one(&mut *conn)
    .await?;
    let inference_by_model = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.model), '[]'::jsonb) FROM (
             SELECT model, count(*) AS calls, sum(prompt_tokens) AS prompt_tokens,
                    sum(completion_tokens) AS completion_tokens, sum(total_tokens) AS total_tokens,
                    COALESCE(sum((cache_status = 'hit')::int), 0) AS cache_hits
               FROM inference_call WHERE tenant_id = $1 GROUP BY model
         ) t",
        tenant_id,
    )
    .await?;
    let inference_by_caller = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.caller_kind), '[]'::jsonb) FROM (
             SELECT caller_kind, count(*) AS calls, sum(total_tokens) AS total_tokens
               FROM inference_call WHERE tenant_id = $1 GROUP BY caller_kind
         ) t",
        tenant_id,
    )
    .await?;

    // Secret NAMES can reveal tenants and integrations, so the public snapshot carries only an
    // aggregate: how many secrets exist, which scopes they occupy and when one last changed.
    let secrets: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
             'count', count(*),
             'scopes', COALESCE(jsonb_agg(DISTINCT scope), '[]'::jsonb),
             'last_rotated_at', max(updated_at)
         ) FROM secret WHERE tenant_id = $1",
    )
    .bind(tenant_id)
    .fetch_one(&mut *conn)
    .await?;

    // The MSP records (#305). Explicit columns: a later migration's column cannot leak in. The
    // actor ids are joined to a display name, matching the work section's convention.
    let mut benefit_profiles = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.reference, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, project_id, register_item_id, reference, description,
                    category, objectives, observable_outcome, kpis, baseline, target,
                    measurement_method, financial_value, cost, capabilities, preconditions,
                    risks, owner_job_id, benefit_owner_job_id, operational_area, status, version,
                    created_at, updated_at
               FROM benefit_profile WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut benefit_links = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.benefit_id, t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, output_ref, capability_ref, operational_outcome, benefit_id,
                    strategic_objective, kind, version, created_at
               FROM benefit_link WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // #1710: the three live-only surfaces the study's 2026-12-06 evidence had to read out of
    // band. Each is an additive section, so the public record carries them and the evidence
    // needs no supplementary live read. `benefit_dependency` is programme-level (its profiles
    // are the programme's); the binding follows its plan asset's project boundary below.
    let mut benefit_dependencies = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.benefit_key, t.depends_on_key), '[]'::jsonb) FROM (
             SELECT b.reference AS benefit_key, d.reference AS depends_on_key
               FROM benefit_dependency bd
               JOIN benefit_profile b ON b.id = bd.benefit_id
               JOIN benefit_profile d ON d.id = bd.depends_on_id
              WHERE bd.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut plan_bindings = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.plan_key, t.profile_key), '[]'::jsonb) FROM (
             SELECT a.key AS plan_key, p.reference AS profile_key, a.project_id
               FROM governed_asset_benefit_binding gb
               JOIN governed_asset a ON a.id = gb.governed_asset_id
               JOIN benefit_profile p ON p.id = gb.benefit_profile_id
              WHERE gb.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // An iteration carries its focus values (one per artefact type) inline; an absent focus row
    // is a blank cell and is reported as absent, never invented.
    let mut architecture_iterations = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_key, t.kind, t.ordinal), '[]'::jsonb) FROM (
             SELECT i.id, i.project_id, p.key AS project_key, i.kind, i.ordinal, i.title, i.version,
                    COALESCE((
                        SELECT jsonb_agg(jsonb_build_object(
                                   'artifact_type_key', at.key,
                                   'focus', f.focus)
                               ORDER BY at.key)
                          FROM architecture_iteration_focus f
                          JOIN artifact_type at ON at.id = f.artifact_type_id
                         WHERE f.tenant_id = i.tenant_id AND f.iteration_id = i.id
                    ), '[]'::jsonb) AS focus
               FROM architecture_iteration i
               JOIN project p ON p.id = i.project_id
              WHERE i.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut benefit_transitions = rows(
        &mut *conn,
        // The realization record carries the measured values its dates refer to: the latest
        // `baseline` reading and the latest `post` reading per benefit. A record with timestamps
        // but no values cannot be checked for variance (`transition_order`'s provable rule).
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.benefit_id, t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT t.id, t.benefit_id, t.baseline_measured_at, t.readiness, t.enacted_at,
                    t.post_measured_at, t.retired_at, t.evidence, t.version, t.created_at,
                    t.updated_at, b.actual_value AS baseline_value, p.actual_value AS post_value
               FROM benefit_transition t
               LEFT JOIN LATERAL (
                    SELECT m.actual_value FROM benefit_measurement m
                     WHERE m.tenant_id = t.tenant_id AND m.benefit_id = t.benefit_id
                       AND m.kind = 'baseline'
                     ORDER BY m.measured_at DESC, m.id DESC LIMIT 1
               ) b ON TRUE
               LEFT JOIN LATERAL (
                    SELECT m.actual_value FROM benefit_measurement m
                     WHERE m.tenant_id = t.tenant_id AND m.benefit_id = t.benefit_id
                       AND m.kind = 'post'
                     ORDER BY m.measured_at DESC, m.id DESC LIMIT 1
               ) p ON TRUE
              WHERE t.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut stakeholder_profiles = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.name, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, project_id, name, concerns, sensitivities, importance,
                    influence, interest, exposure, support_level, support_trend,
                    engagement_target, benefits, disbenefits, version, created_at, updated_at
               FROM stakeholder_profile WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut tranches = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.programme_id, t.number), '[]'::jsonb) FROM (
             SELECT t.id, t.programme_id, t.number, t.name, t.state, t.entry_criteria,
                    t.exit_criteria, t.baseline_ref, t.review_at, t.authorised_at,
                    t.authorisation_review_id, t.authorisation_approval_id,
                    (a.id IS NOT NULL AND a.status = 'approved' AND a.gate = 'tranche.reopen'
                     AND a.meta->>'target' = t.id::text) AS authorisation_approval_approved,
                    t.version, t.created_at, t.updated_at
               FROM programme_tranche t
               LEFT JOIN approval a
                 ON a.tenant_id = t.tenant_id AND a.id = t.authorisation_approval_id
              WHERE t.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut value_streams = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.portfolio_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, portfolio_id, key, name, status, owner_user_id, meta, version,
                    created_at, updated_at
               FROM value_stream WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut teams = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, key, name, status, meta, version, created_at, updated_at
               FROM team WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let tranche_teams = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.tranche_id, t.team_id, t.id), '[]'::jsonb) FROM (
             SELECT id, tranche_id, team_id, created_at
               FROM tranche_team WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut business_capabilities = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.portfolio_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, portfolio_id, parent_id, code AS key, label AS name, description, status,
                    meta, version, created_at, updated_at
               FROM capability WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut epics = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.portfolio_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, portfolio_id, key, name, description, state, value_stream_id, horizon,
                    business_case, funding_state, funded_cents, meta, version, created_at,
                    updated_at
               FROM epic WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut strategic_themes = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.portfolio_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, portfolio_id, key, name, description, status, meta, version, created_at,
                    updated_at
               FROM strategic_theme WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut value_stream_budgets = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.value_stream_id, t.id), '[]'::jsonb) FROM (
             SELECT id, value_stream_id, label, amount_cents, meta, version, created_at, updated_at
               FROM value_stream_budget WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut features = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.tranche_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, tranche_id, epic_id, team_id, key, name, description, enabler_kind,
                    status, meta, version, created_at, updated_at
               FROM feature WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let programme_streams = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.programme_id, t.code), '[]'::jsonb) FROM (
             SELECT id, programme_id, code, title, owner_job_id, retired_at, version
               FROM programme_stream WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let project_stream_memberships = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id), '[]'::jsonb) FROM (
             SELECT project_id, stream_id FROM project_stream_membership
              WHERE tenant_id = $1 AND effective_to IS NULL
         ) t",
        tenant_id,
    )
    .await?;
    let project_tranche_memberships = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id), '[]'::jsonb) FROM (
             SELECT project_id, tranche_id FROM project_tranche_membership
              WHERE tenant_id = $1 AND effective_to IS NULL
         ) t",
        tenant_id,
    )
    .await?;
    let mut tranche_reviews = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.tranche_id, t.reviewed_at, t.id), '[]'::jsonb) FROM (
             SELECT r.id, r.tranche_id, r.decision, r.evidence, r.document_id, r.reviewed_by,
                    u.display_name AS reviewer_name, r.reviewed_at, r.version
               FROM programme_tranche_review r
               LEFT JOIN app_user u ON u.id = r.reviewed_by
              WHERE r.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut programme_baselines = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.programme_id, t.kind, t.taken_at, t.id), '[]'::jsonb) FROM (
             SELECT b.id, b.programme_id, b.kind, b.snapshot, b.taken_at, b.taken_by,
                    ub.display_name AS taken_by_name, b.approved_by,
                    ua.display_name AS approved_by_name, b.version, b.created_at
               FROM programme_baseline b
               LEFT JOIN app_user ub ON ub.id = b.taken_by
               LEFT JOIN app_user ua ON ua.id = b.approved_by
              WHERE b.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut cadences = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.programme_id, t.kind, t.period, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, kind, period, tranche_id, starts_on, ends_on, state, meta,
                    version, created_at, updated_at
               FROM programme_cadence WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // The PI commitment half (#1595 P4): per-team objectives with planned/actual value, ROAM
    // risks and one confidence vote per team per PI. They travel beside `cadences` in `msp`,
    // because a PI is the cadence row they hang off.
    let mut pi_objectives = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.cadence_id, t.team_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, cadence_id, team_id, key, name, planned_value, actual_value, status,
                    meta, version, created_at, updated_at
               FROM pi_objective WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut pi_risks = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.cadence_id, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, cadence_id, team_id, key, description, roam, owner_user_id, mitigation,
                    meta, version, created_at, updated_at
               FROM pi_risk WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut pi_confidence_votes = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.cadence_id, t.team_id, t.id), '[]'::jsonb) FROM (
             SELECT id, cadence_id, team_id, vote, meta, version, created_at, updated_at
               FROM pi_confidence_vote WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // The cadence record's two satellites: the demo credits a cadence issued and the lessons its
    // retros raised. They travel beside `cadences` in `msp`; a credit names its cadence and a
    // lesson names its programme, so neither needs a programme column of its own.
    // The demo record IS the designed approval row at gate `cadences.demo` (ADR 0030 §4); the
    // legacy `programme_demo_credit` table is superseded and no longer read.
    let mut demo_credits = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
                    'id', a.id::text,
                    'cadence_id', a.meta->>'cadence_id',
                    'deliverable_id', a.meta->>'deliverable_id',
                    'evidence', COALESCE(a.meta->'evidence', '[]'::jsonb),
                    'credited_at', a.created_at,
                    'version', a.version)
                ORDER BY a.meta->>'cadence_id', a.meta->>'deliverable_id', a.id), '[]'::jsonb)
           FROM approval a
          WHERE a.tenant_id = $1 AND a.gate = 'cadences.demo'",
        tenant_id,
    )
    .await?;
    let mut lessons = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.programme_id, t.cadence_id, t.finding_key, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, cadence_id, finding_key, statement, evidence,
                    independent_count, state, source, meta, version, created_at, updated_at
               FROM lesson WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut wbs_nodes = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id, t.parent_id, t.position, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, parent_id, position::float8 AS position, kind, title, body,
                    status, acceptance, evidence, card_id, business_value, time_criticality,
                    risk_reduction, job_size, version, created_at, updated_at
               FROM wbs_node WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut wbs_dependencies = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.\"from\", t.\"to\", t.kind, t.id), '[]'::jsonb) FROM (
             SELECT id, from_node AS \"from\", to_node AS \"to\", kind, meta, created_at
               FROM wbs_dependency WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut project_baselines = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id, t.taken_at, t.id), '[]'::jsonb) FROM (
             SELECT b.id, b.project_id, b.kind, b.snapshot, b.taken_at, b.taken_by,
                    ub.display_name AS taken_by_name, b.approved_by,
                    ua.display_name AS approved_by_name, b.version, b.created_at
               FROM project_baseline b
               LEFT JOIN app_user ub ON ub.id = b.taken_by
               LEFT JOIN app_user ua ON ua.id = b.approved_by
              WHERE b.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut register_items = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id, t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, programme_id, kind, code, title, body, owner_job_id, status,
                    severity, probability, impact, response, review_at, links, baseline_ref, meta,
                    version, created_at, updated_at,
                    probability_after, impact_after, proximity_on, expected_value,
                    response_category, residual_note, action_owner_job_id, raised_on,
                    resolved_on, raised_by_job_id, category, change_item_id, resolution, lessons
               FROM project_register_item WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // §8.3 benefit evaluation: the measurements a profile is judged against. One row per reading
    // (baseline | interim | post), so the pack can compute a variance rather than trusting the two
    // nullable timestamps on `benefit_transition`.
    let mut benefit_measurements = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.benefit_id, t.measured_at, t.id), '[]'::jsonb) FROM (
             SELECT id, benefit_id, programme_id, tranche_id, kind, target_value, actual_value,
                    unit, method, measured_at, evidence
               FROM benefit_measurement WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut project_dependencies = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.from_project, t.to_project, t.kind, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, from_project, to_project, kind, status, meta, version,
                    created_at, updated_at
               FROM project_dependency WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;

    let adm_profiles = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key), '[]'::jsonb) FROM (
             SELECT id, key, name, phase_set, artifact_requirements, contract_kinds, status,
                    adopted_at, board_decision_id, version
               FROM adm_profile WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let artifact_standard = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.phase_code, t.plateau, t.position, t.key), '[]'::jsonb) FROM (
             SELECT id, key, name, artifact_kind, phase_code, plateau, mandatory, position
               FROM artifact_type WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_artifacts = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.phase_code, t.plateau, t.title, t.id), '[]'::jsonb) FROM (
             SELECT a.id, a.project_id, a.artifact_type_id, a.phase_code, a.plateau,
                    a.artifact_kind, a.title, a.status, a.artifact_version, a.change_initiative,
                    a.purpose, a.stakeholders, a.scope, a.document_id, a.contract_id, a.meta,
                    a.version, a.created_at, a.updated_at, a.supersedes_id, a.superseded_by_id,
                    COALESCE((SELECT jsonb_agg(jsonb_build_object(
                                         'id', e.id, 'tenant_id', e.tenant_id,
                                         'artifact_id', e.artifact_id, 'axis_a', e.axis_a,
                                         'axis_b', e.axis_b, 'value', e.value,
                                         'position', e.position, 'version', e.version,
                                         'created_at', e.created_at, 'updated_at', e.updated_at)
                                         ORDER BY e.position, e.axis_a, e.axis_b)
                                FROM architecture_artifact_entry e
                               WHERE e.tenant_id = a.tenant_id AND e.artifact_id = a.id),
                             '[]'::jsonb) AS entries
               FROM architecture_artifact a WHERE a.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_links = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.kind, t.from_artifact_id), '[]'::jsonb) FROM (
             SELECT id, from_artifact_id, to_artifact_id, kind, version
               FROM architecture_artifact_link WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_contracts = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.phase_code, t.kind, t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, kind, phase_code, title, body, enacting_actions,
                    terminal_reason, status, approval_id, approved_by, requested_by, approved_at,
                    supersedes_id, superseded_by_id,
                    COALESCE(body -> 'links', '{}'::jsonb) AS links,
                    COALESCE(body -> 'meta', '{}'::jsonb) AS meta,
                    version, created_at, updated_at
               FROM architecture_contract WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_reviews = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.reviewed_at DESC, t.project_id, t.id), '[]'::jsonb) FROM (
             SELECT r.id, r.project_id, r.contract_id, r.level, r.findings, r.evidence,
                    r.outcome, r.reviewed_by, u.display_name AS reviewed_by_name,
                    r.reviewed_at, r.version, r.created_at, r.updated_at
               FROM architecture_compliance_review r
               LEFT JOIN app_user u ON u.id = r.reviewed_by
              WHERE r.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_waivers = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.reassessment_at DESC, t.review_id, t.id), '[]'::jsonb) FROM (
             SELECT w.id, w.review_id, r.project_id, w.owner_user_id, u.display_name AS owner_name,
                    w.reason, w.cost_impact, w.risk_impact, w.reassessment_at,
                    CASE
                      WHEN w.status = 'closed' THEN 'closed'
                      WHEN w.status = 'expired' THEN 'expired'
                      WHEN w.reassessment_at <= now() THEN 'expired'
                      WHEN w.reassessment_at <= now() + interval '30 days' THEN 'expiring'
                      ELSE 'active'
                    END AS status,
                    w.version, w.created_at, w.updated_at
               FROM architecture_waiver w
               JOIN architecture_compliance_review r
                 ON r.tenant_id = w.tenant_id AND r.id = w.review_id
               LEFT JOIN app_user u ON u.id = w.owner_user_id
              WHERE w.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_board = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key), '[]'::jsonb) FROM (
             SELECT id, kind, key, name, charter, commissioning_authority, decision_limits,
                    members, status, version, created_at, updated_at
               FROM governance_body
              WHERE tenant_id = $1 AND kind = 'architecture_board'
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_maturity = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.assessed_at DESC, t.assessment_id, t.dimension), '[]'::jsonb) FROM (
             SELECT id, assessment_id, stage, dimension, score, assessed_at, evidence
               FROM architecture_maturity WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_skills = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.assessed_at DESC, t.role, t.category), '[]'::jsonb) FROM (
             SELECT id, assessment_id, role, job_key, category, proficiency, assessed_at, evidence
               FROM architecture_skill_assessment WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // #2983: board decisions are `approval` rows gated on a governance board, with the
    let mut architecture_phase_nodes = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id, t.position, t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, position::float8 AS position, title, status, evidence,
                    lower(meta->>'phase_code') AS phase_code, created_at, updated_at
               FROM wbs_node
              WHERE tenant_id = $1 AND kind = 'phase'
         ) t",
        tenant_id,
    )
    .await?;
    let mut architecture_maturity_plan = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id, t.position, t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, position::float8 AS position, title, status,
                    meta->>'assessment_id' AS assessment_id, created_at, updated_at
               FROM wbs_node
              WHERE tenant_id = $1 AND kind = 'milestone' AND meta ? 'assessment_id'
         ) t",
        tenant_id,
    )
    .await?;
    // PGST (#3338): the published content_hash of each model, so `phase_progress` applies the
    // same bound-model staleness check `advance_phase_tx` already applies. Internal only; the
    // rows are not published as a snapshot section.
    let model_publications = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('model_id', t.id, 'content_hash', t.content_hash)), '[]'::jsonb) FROM (
             SELECT m.id, r.content_hash
               FROM model m
               JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id
              WHERE m.tenant_id = $1 AND r.status = 'published'
         ) t",
        tenant_id,
    )
    .await?;

    // `approval_decision` rows that record them. Explicit columns only. A decision's note is what
    // a person typed, so it is not selected (#4599); the gate metadata follows the same rule as
    // `work.approvals`.
    let mut board_decisions = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at DESC, t.id DESC), '[]'::jsonb) FROM (
             SELECT a.id, a.gate, a.kind, a.status, a.required_decisions, a.requested_by,
                    a.expires_at, a.meta, a.version, a.created_at, a.updated_at,
                    COALESCE((SELECT jsonb_agg(jsonb_build_object(
                         'id', d.id, 'approver_id', d.approver_id,
                         'approver_name', u.display_name, 'decision', d.decision,
                         'decided_by_kind', d.decided_by_kind,
                         'created_at', d.created_at)
                       ORDER BY d.created_at, d.id)
                       FROM approval_decision d LEFT JOIN app_user u ON u.id = d.approver_id
                      WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id),
                    '[]'::jsonb) AS decisions
               FROM approval a
              WHERE a.tenant_id = $1
                AND a.gate IN ('architecture_board', 'design_board', 'board')
         ) t",
        tenant_id,
    )
    .await?;
    // #2983: the compliance domain's public record. Every query selects an explicit column list
    // like the rest of the snapshot; the programme boundary below filters the rows.
    let mut compliance_obligations = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.framework, t.clause, t.id), '[]'::jsonb) FROM (
             SELECT id, framework, clause, source_ref, title, statement, owner_user_id,
                    programme_id, project_id, review_at, status, version, created_at, updated_at
               FROM compliance_obligation WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_controls = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.title, t.id), '[]'::jsonb) FROM (
             SELECT id, title, description, owner_user_id, test_frequency, implementation_notes,
                    evidence, status, version, created_at, updated_at
               FROM compliance_control WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_control_obligations = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.control_id, t.obligation_id, t.id), '[]'::jsonb) FROM (
             SELECT id, control_id, obligation_id, version, created_at, updated_at
               FROM compliance_control_obligation WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_assessments = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.period_start DESC, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, project_id, period_start, period_end, criteria, status,
                    assessor_user_id, started_at, completed_at, version, created_at, updated_at
               FROM compliance_assessment WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_control_tests = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.assessment_id, t.control_id, t.id), '[]'::jsonb) FROM (
             SELECT id, assessment_id, control_id, result, evidence_ref, evidence_notes,
                    tested_by, tested_at, version, created_at, updated_at
               FROM compliance_control_test WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_findings = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.due_on ASC, t.id), '[]'::jsonb) FROM (
             SELECT id, assessment_id, control_id, title, description, severity, status,
                    owner_user_id, due_on, root_cause, closure_evidence, closed_by, closed_at,
                    version, created_at, updated_at
               FROM compliance_finding WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_capa_actions = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.due_on ASC, t.id), '[]'::jsonb) FROM (
             SELECT id, finding_id, description, owner_user_id, due_on, status, work_package_id,
                    card_id, evidence, verified_by, verified_at, version, created_at, updated_at
               FROM compliance_capa_action WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let mut compliance_exceptions = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.expires_on ASC, t.id), '[]'::jsonb) FROM (
             SELECT id, project_id, control_id, obligation_id, accepting_owner_user_id,
                    requested_by, reason, compensating_control, risk_level, expires_on, status,
                    approval_id, closure_evidence, closed_by, closed_at, version, created_at,
                    updated_at
               FROM compliance_exception WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // #1595 P9: the architectural runway's non-functional requirements, one typed row scoped to
    // exactly one programme, project or enabler feature.
    let mut nonfunctional_requirements = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.quality_attribute, t.key, t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, project_id, feature_id, key, name, description,
                    quality_attribute, target, measurement, status, meta, version,
                    created_at, updated_at
               FROM nonfunctional_requirement WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // The incident lifecycle (T7, SPEC_V2 §9.2). An incident is an ordinary `incident` card whose
    // `meta` carries the record — so the public section selects those named keys only, never the
    // whole object: `triage_narrative`, `mitigation` and `evidence` are the operator's text. The
    // runbook is a published procedure and the postmortem a governed asset; the id join gives the
    // reader the titles without a second file. The joins compare `::text` so a hand-edited meta
    // value that is not a uuid is a non-match, not a 500 on the public route.
    let mut incidents = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at, t.id), '[]'::jsonb) FROM (
             SELECT c.id, c.board_id, c.name, c.created_at, c.updated_at,
                    c.meta ->> 'service' AS service,
                    c.meta ->> 'severity' AS severity,
                    c.meta ->> 'detected_at' AS detected_at,
                    c.meta ->> 'triaged_at' AS triaged_at,
                    c.meta ->> 'mitigated_at' AS mitigated_at,
                    c.meta ->> 'resolved_at' AS resolved_at,
                    c.meta ->> 'runbook_procedure_id' AS runbook_procedure_id,
                    p.key AS runbook_key,
                    p.title AS runbook_title,
                    c.meta ->> 'postmortem_asset_id' AS postmortem_asset_id,
                    a.title AS postmortem_title
               FROM card c
               JOIN card_type ct ON ct.id = c.card_type_id AND ct.code = 'incident'
               LEFT JOIN procedure p
                      ON p.tenant_id = c.tenant_id
                     AND p.id::text = c.meta ->> 'runbook_procedure_id'
               LEFT JOIN governed_asset a
                      ON a.tenant_id = c.tenant_id
                     AND a.id::text = c.meta ->> 'postmortem_asset_id'
              WHERE c.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    // Test residue is not the programme's portfolio. The e2e/UI-proof rows named below created
    // projects in the live tenant with no marker; the public pack must neither count them as
    // programme projects nor let their boards, cards, runs, documents or architecture rows in.
    // They are listed under `programme.test_projects` with the reason, so the exclusion is
    // visible rather than silent. The authenticated API (`GET /api/projects`) is unaffected: an
    // operator still sees every row.
    //
    // Every section whose rows carry authored text and hang from nothing the filters below know.
    macro_rules! authored_rows {
        () => {
            [
                &mut catalogue,
                &mut capabilities,
                &mut agents,
                &mut processes,
                &mut process_steps,
                &mut procedures,
                &mut prompts,
                &mut prompt_sections,
                &mut schedules,
                &mut incidents,
                &mut assets,
                &mut benefit_profiles,
                &mut benefit_links,
                &mut benefit_transitions,
                &mut benefit_measurements,
                &mut stakeholder_profiles,
                &mut value_streams,
                &mut teams,
                &mut business_capabilities,
                &mut epics,
                &mut strategic_themes,
                &mut value_stream_budgets,
                &mut features,
                &mut cadences,
                &mut pi_objectives,
                &mut pi_risks,
                &mut pi_confidence_votes,
                &mut tranche_reviews,
                &mut demo_credits,
                &mut lessons,
                &mut wbs_dependencies,
                &mut register_items,
                &mut project_dependencies,
                &mut architecture_artifacts,
                &mut architecture_links,
                &mut architecture_contracts,
                &mut architecture_reviews,
                &mut architecture_waivers,
                &mut architecture_board,
                &mut architecture_maturity,
                &mut architecture_skills,
                &mut architecture_phase_nodes,
                &mut architecture_maturity_plan,
                &mut architecture_iterations,
                &mut nonfunctional_requirements,
                &mut compliance_obligations,
                &mut compliance_controls,
                &mut compliance_control_obligations,
                &mut compliance_assessments,
                &mut compliance_control_tests,
                &mut compliance_findings,
                &mut compliance_capa_actions,
                &mut compliance_exceptions,
            ]
        };
    }
    // #4599: a standalone project the record ties to a customer is not in the pack at all, not by
    // name, key or board. Its id is, so that a stored pack can be checked for text that names it.
    let customers: HashSet<String> = public_scope
        .customer_projects()
        .map(|id| id.to_string())
        .collect();
    let mut withheld_projects: Vec<&String> = customers.iter().collect();
    withheld_projects.sort_unstable();
    let withheld_projects = json!(withheld_projects);
    let mut tied = Tied {
        private: customers
            .iter()
            .cloned()
            .chain(public_scope.customer_records().map(|id| id.to_string()))
            .collect(),
        ..Tied::default()
    };
    // Two sections name these rows by key only.
    let row_keys: Vec<(String, String)> = [(&benefit_profiles, "reference"), (&assets, "key")]
        .into_iter()
        .flat_map(|(rows, key)| {
            rows.as_array()
                .into_iter()
                .flatten()
                .filter_map(move |row| {
                    Some((
                        row["id"].as_str()?.to_owned(),
                        row[key].as_str()?.to_owned(),
                    ))
                })
        })
        .collect();
    let customer_approvals = ids_where_row(&approvals, |row| in_ids(row, "project_id", &customers));
    let customer_boards = ids_where_row(&boards, |row| in_ids(row, "project_id", &customers));
    let customer_cards = ids_where_row(&cards, |row| in_ids(row, "board_id", &customer_boards));
    tied.private.extend(ids_where_row(&runs, |row| {
        in_ids(row, "card_id", &customer_cards)
    }));
    tied.private.extend(customer_boards);
    tied.private.extend(customer_cards);
    for rows in authored_rows!().into_iter().chain([
        &mut boards,
        &mut runs,
        &mut project_activity,
        &mut wbs_nodes,
        &mut project_baselines,
        &mut documents,
        &mut approvals,
        &mut plan_bindings,
    ]) {
        drop_rows_of(rows, &customers, &mut tied.private);
    }
    if let Some(rows) = project_dependencies.as_array_mut() {
        rows.retain(|row| {
            !in_ids(row, "from_project", &customers) && !in_ids(row, "to_project", &customers)
        });
    }
    let customer_keys: HashSet<String> = projects
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| in_ids(row, "id", &customers))
        .filter_map(|row| row["key"].as_str().map(str::to_owned))
        .collect();
    if let Some(rows) = projects.as_array_mut() {
        rows.retain(|row| !in_ids(row, "id", &customers));
        // A project declares what it depends on by key, not by id.
        for row in rows {
            if let Some(edges) = row
                .pointer_mut("/meta/depends_on")
                .and_then(Value::as_array_mut)
            {
                edges.retain(|edge| {
                    edge.as_str()
                        .or_else(|| edge["to"].as_str())
                        .is_none_or(|key| !customer_keys.contains(key.trim()))
                });
            }
        }
    }
    let mut test_projects: Vec<Value> = Vec::new();
    if let Some(rows) = projects.as_array_mut() {
        rows.retain(|row| match test_row_reason(row) {
            Some(reason) => {
                test_projects.push(json!({
                    "key": row.get("key").cloned().unwrap_or(Value::Null),
                    "name": row.get("name").cloned().unwrap_or(Value::Null),
                    "status": row.get("status").cloned().unwrap_or(Value::Null),
                    "reason": reason,
                }));
                false
            }
            None => true,
        });
    }
    // ⛔ The public pack is the TENANT'S PORTFOLIO (SPEC_V2 §5.1; owner brief 2026-11-21). Every
    // programme-bound project is public. A standalone project is public only when it is a real
    // change initiative: status `active`/`paused` AND it carries a board or a card. A standalone
    // draft, or a bare row with neither, is a session fixture — a proof, a scratch reproduction —
    // never portfolio work, and its boards, runs, comments and approvals are not the programme's
    // story. Filtered here, at the one snapshot
    // every public surface reads, so a future fixture cannot become a public row just by being
    // created. The authenticated API (`GET /api/projects`) is unaffected: an operator still sees
    // every row.
    let bound_projects = ids_where_row(&projects, |row| {
        let programme_bound = row.get("programme_id").is_some_and(|id| !id.is_null());
        let status = row
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let has_work = |key: &str| row.get(key).and_then(Value::as_i64).unwrap_or(0) > 0;
        in_portfolio(programme_bound, status)
            && (programme_bound || has_work("board_count") || has_work("card_count"))
    });
    retain_ids(&mut projects, "id", &bound_projects);
    // A programme project that holds leads stays, with its plan. `work_withheld` says that its other
    // rows carry text only when they are linked to that plan.
    tied.lead_projects = bound_projects
        .iter()
        .filter(|id| uuid::Uuid::parse_str(id).is_ok_and(|id| public_scope.is_lead_project(id)))
        .cloned()
        .collect();
    for row in projects.as_array_mut().into_iter().flatten() {
        if in_ids(row, "id", &tied.lead_projects) {
            row["work_withheld"] = Value::Bool(true);
        }
    }
    retain_ids(&mut project_activity, "project_id", &bound_projects);
    retain_ids(&mut boards, "project_id", &bound_projects);
    let bound_boards = ids_where(&boards, "id", |_| true);
    retain_ids(&mut lists, "board_id", &bound_boards);
    retain_ids(&mut cards, "board_id", &bound_boards);
    // An incident is a card: the same programme boundary decides whether it is the programme's
    // public record.
    retain_ids(&mut incidents, "board_id", &bound_boards);
    let bound_cards = ids_where(&cards, "id", |_| true);
    // #1927 (SPEC_V2 §5.1): the lowest level of the hierarchy is projected from the existing
    // `task_list`/`task` rows, so the public record and the board card can render a work
    // package's checklist. This runs after the programme boundary, so a fixture card's tasks
    // never enter the public pack. A card with no checklist carries an empty list, never an
    // invented task.
    attach_card_tasks(&mut *conn, tenant, &mut cards).await?;
    // Card text is published by allow-list (#4599): see [`crate::public_rows::scope_tx`].
    let withheld_cards = withhold_cards(&mut cards, &card_types, &public_scope);
    retain_ids(&mut runs, "project_id", &bound_projects);
    let bound_runs = ids_where(&runs, "id", |_| true);
    retain_ids(&mut run_steps, "run_id", &bound_runs);
    retain_ids(&mut comments, "card_id", &bound_cards);
    // The rows hanging from a withheld card keep their ids and states, so the counts hold; the
    // text they carry follows the card.
    let withheld_runs = ids_where_row(&runs, |row| {
        in_ids(row, "card_id", &withheld_cards)
            || (row["card_id"].is_null() && in_ids(row, "project_id", &tied.lead_projects))
    });
    blank_where(&mut runs, "id", &withheld_runs, "scenario_keys", || {
        json!([])
    });
    blank_where(
        &mut run_steps,
        "run_id",
        &withheld_runs,
        "scenario_keys",
        || json!([]),
    );
    // A run or step names its process, and a process names the card type it serves.
    for field in [
        "process_id",
        "workflow_id",
        "workflow_step_id",
        "capability_id",
        "capability_agent_id",
    ] {
        blank_where(&mut runs, "id", &withheld_runs, field, || Value::Null);
    }
    for field in ["process_step_id", "action"] {
        blank_where(&mut run_steps, "run_id", &withheld_runs, field, || {
            Value::Null
        });
    }
    blank_where(
        &mut comments,
        "card_id",
        &withheld_cards,
        "author_name",
        || Value::Null,
    );
    // An approval belongs to the programme when it names a bound project or hangs from a card
    // of one; a gate with neither parent is an orphan and is not public. The one exception is a
    // gate a public record CITES: a contract's approval is an `architecture_board` decision with
    // no project or card parent, and it is the contract's evidence — dropping it made every
    // contract unprovable from the public record. It is kept because it is cited, never because
    // it is parented, and its decisions follow through `bound_approvals`.
    let cited_approvals: std::collections::HashSet<String> = architecture_contracts
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.get("approval_id").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    // An `app_user` row can belong to anyone, and no constraint makes an approver, author or
    // reviewer a member. Only a member's name is public.
    let members = ids_where(&people, "id", |_| true);
    for (row_set, id, name) in [
        (&mut approval_decisions, "approver_id", "approver_name"),
        (&mut comments, "author_id", "author_name"),
        (&mut tranche_reviews, "reviewed_by", "reviewer_name"),
        (&mut programme_baselines, "taken_by", "taken_by_name"),
        (&mut project_baselines, "taken_by", "taken_by_name"),
        (&mut architecture_reviews, "reviewed_by", "reviewed_by_name"),
        (&mut architecture_waivers, "owner_user_id", "owner_name"),
    ] {
        name_members_only(row_set, id, name, &members);
    }
    for row_set in [&mut programme_baselines, &mut project_baselines] {
        name_members_only(row_set, "approved_by", "approved_by_name", &members);
    }
    for row in board_decisions.as_array_mut().into_iter().flatten() {
        name_members_only(
            &mut row["decisions"],
            "approver_id",
            "approver_name",
            &members,
        );
    }
    let public_cards = ids_where(&cards, "id", |id| {
        id.as_str().is_some_and(|id| !withheld_cards.contains(id))
    });
    // A plan node belongs to a published project; an edge needs both of its nodes. A node names
    // its card's work, and a child node is authored under its parent, so both follow the card.
    retain_ids(&mut wbs_nodes, "project_id", &bound_projects);
    let bound_nodes = ids_where(&wbs_nodes, "id", |_| true);
    retain_ids(&mut wbs_dependencies, "from", &bound_nodes);
    retain_ids(&mut wbs_dependencies, "to", &bound_nodes);
    // A published output is public because it belongs to the programme. A document with no
    // project is a tenant-level note the tenant chose to publish, and stays. An output of work the
    // pack does not describe is that work's. The output pages, the byte route and the live check
    // follow this same read.
    if let Some(rows) = documents.as_array_mut() {
        rows.retain(|row| {
            row.get("project_id")
                .and_then(Value::as_str)
                .is_none_or(|id| bound_projects.contains(id))
        });
    }
    let mut document_ids: Vec<uuid::Uuid> = ids_where(&documents, "id", |_| true)
        .iter()
        .filter_map(|id| uuid::Uuid::parse_str(id).ok())
        .collect();
    let withheld_documents =
        crate::public_rows::withheld_documents_tx(&mut *conn, tenant, &document_ids).await?;
    document_ids.retain(|id| !withheld_documents.contains(id));
    let public_documents: HashSet<String> = document_ids.iter().map(ToString::to_string).collect();
    retain_ids(&mut documents, "id", &public_documents);
    // Withheld work enters `private` before plan nodes are judged, so a node of a public card
    // that names a withheld card, run or document loses its text too.
    tied.private.extend(withheld_cards.iter().cloned());
    tied.private.extend(withheld_runs.iter().cloned());
    tied.private
        .extend(withheld_documents.iter().map(ToString::to_string));
    let withheld_nodes = withhold_plan_nodes(&mut wbs_nodes, &public_cards, &tied.private);
    tied.private.extend(withheld_nodes.iter().cloned());
    // The registers, benefits, requirements, stakeholder profiles, baselines and governed assets
    // carry authored text. A row with no project is programme-level and stays; the others follow
    // their project, as the documents do.
    for row_set in [
        &mut benefit_profiles,
        &mut nonfunctional_requirements,
        &mut stakeholder_profiles,
        &mut register_items,
        &mut project_baselines,
        &mut assets,
    ] {
        let outside = |row: &Value| {
            row["project_id"].is_string() && !in_ids(row, "project_id", &bound_projects)
        };
        tied.private.extend(ids_where_row(row_set, outside));
        if let Some(rows) = row_set.as_array_mut() {
            rows.retain(|row| !outside(row));
        }
    }
    // In a project that holds leads a row is public when it is linked to the plan: it names a plan
    // node, a baseline, a registered output or a described card, it is the contract of a plan
    // phase, or it names an architecture row that is linked so.
    let lead_boards = ids_where_row(&boards, |row| {
        in_ids(row, "project_id", &tied.lead_projects)
    });
    let lead_rows =
        |rows: &Value| ids_where_row(rows, |row| in_ids(row, "project_id", &tied.lead_projects));
    let mut linked = ids_where_row(&cards, |row| {
        in_ids(row, "board_id", &lead_boards) && in_ids(row, "id", &public_cards)
    });
    for rows in [&wbs_nodes, &project_baselines, &documents] {
        linked.extend(lead_rows(rows));
    }
    linked.retain(|id| !tied.private.contains(id));
    let phases: HashSet<(&str, &str)> = architecture_phase_nodes
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| in_ids(row, "id", &linked))
        .filter_map(|row| Some((row["project_id"].as_str()?, row["phase_code"].as_str()?)))
        .collect();
    linked.extend(ids_where_row(&architecture_contracts, |row| {
        row["project_id"]
            .as_str()
            .zip(row["phase_code"].as_str())
            .is_some_and(|phase| phases.contains(&phase))
    }));
    for rows in [
        &architecture_artifacts,
        &architecture_contracts,
        &architecture_reviews,
        &architecture_waivers,
    ] {
        let found = ids_where_row(rows, |row| {
            in_ids(row, "project_id", &tied.lead_projects) && names_any(row, &linked)
        });
        linked.extend(found);
    }
    tied.linked = linked;
    // A row that names withheld work is withheld, and so is a row that names that row. Plan
    // nodes are rows too. Each pass withholds at least one more row, so the loop ends.
    loop {
        let mut changed = false;
        for rows in authored_rows!() {
            changed |= withhold_tied(rows, &mut tied);
        }
        changed |= withhold_tied(&mut wbs_nodes, &mut tied);
        if !changed {
            break;
        }
    }
    // A checklist or work-package spec attached to a public card can name work that is only
    // withheld here (a withheld node, run, document or row beside leads); that derived text
    // follows the withheld row and carries nothing.
    for card in cards.as_array_mut().into_iter().flatten() {
        if card["withheld"] == true {
            continue;
        }
        if names_withheld(&card["task_lists"], &tied) {
            card["task_lists"] = json!([]);
        }
        if names_withheld(&card["spec"], &tied)
            && let Some(object) = card.as_object_mut()
        {
            object.remove("spec");
        }
    }
    // What follows is about rows, not only about the plan: a row that kept its text is a link too.
    for rows in authored_rows!() {
        tied.linked.extend(ids_where_row(rows, |row| {
            in_ids(row, "project_id", &tied.lead_projects) && row["withheld"] != true
        }));
    }
    // An approval follows the row it decides, never the other way round: its own id withholds
    // nothing.
    for row in approvals.as_array_mut().into_iter().flatten() {
        if let Some(verdict) = tied.verdict(row) {
            row["meta"] = json!({});
            verdict.mark(row);
        }
    }
    // These two sections name a benefit and its plan by key, not by id.
    let hidden_keys: HashSet<&str> = row_keys
        .iter()
        .filter(|(id, _)| tied.private.contains(id) || tied.unlinked.contains(id))
        .map(|(_, key)| key.as_str())
        .collect();
    for rows in [&mut plan_bindings, &mut benefit_dependencies] {
        if let Some(rows) = rows.as_array_mut() {
            rows.retain(|row| {
                ["plan_key", "profile_key", "benefit_key", "depends_on_key"]
                    .iter()
                    .all(|key| {
                        row[*key]
                            .as_str()
                            .is_none_or(|key| !hidden_keys.contains(key))
                    })
            });
        }
    }
    // A baseline is a frozen copy of rows, titles included; a copy follows its row.
    for baseline in project_baselines
        .as_array_mut()
        .into_iter()
        .chain(programme_baselines.as_array_mut())
        .flatten()
    {
        let beside_leads = in_ids(baseline, "project_id", &tied.lead_projects);
        withhold_copies(&mut baseline["snapshot"], &tied, beside_leads);
    }
    for row in [&mut projects, &mut tranches]
        .into_iter()
        .filter_map(Value::as_array_mut)
        .flatten()
    {
        withhold_mentions(row, &tied);
    }
    // Read before the approvals are cut to the published ones: the board decisions below are the
    // same rows without their parents, so they follow this verdict by id.
    let withheld_approvals = withhold_approval_meta(&mut approvals, &public_cards, &bound_projects);
    blank_where(
        &mut board_decisions,
        "id",
        &withheld_approvals,
        "meta",
        || json!({}),
    );
    if let Some(rows) = board_decisions.as_array_mut() {
        rows.retain(|row| !in_ids(row, "id", &customer_approvals));
    }
    if let Some(rows) = approvals.as_array_mut() {
        rows.retain(|row| {
            row.get("project_id")
                .and_then(Value::as_str)
                .is_some_and(|id| bound_projects.contains(id))
                || row
                    .get("card_id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| bound_cards.contains(id))
                || row
                    .get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| cited_approvals.contains(id))
        });
    }
    let bound_approvals = ids_where(&approvals, "id", |_| true);
    retain_ids(&mut approval_decisions, "approval_id", &bound_approvals);
    // The architecture rows follow the same programme boundary: an artefact, contract or
    // compliance review tied to a project outside the programme is not the public capability's
    // story; a row with no project is programme-level and stays (as documents do). A waiver hangs
    // from a review, so it follows the review's boundary.
    for row_set in [
        &mut architecture_artifacts,
        &mut architecture_contracts,
        &mut architecture_reviews,
    ] {
        if let Some(rows) = row_set.as_array_mut() {
            rows.retain(|row| {
                row.get("project_id")
                    .and_then(Value::as_str)
                    .is_none_or(|id| bound_projects.contains(id))
            });
        }
    }
    let bound_reviews = ids_where(&architecture_reviews, "id", |_| true);
    retain_ids(&mut architecture_waivers, "review_id", &bound_reviews);
    retain_ids(&mut architecture_phase_nodes, "project_id", &bound_projects);
    retain_ids(
        &mut architecture_maturity_plan,
        "project_id",
        &bound_projects,
    );
    // ADMP2.1/2.2 validation surface: the snapshot reports active architecture boards that are
    // still stubs and approved principles catalogues with no subject-bound board decision. This
    // gives the two validators a live reader instead of leaving them as helper-only functions.
    let architecture_board_problems: Vec<Value> =
        crate::architecture::active_architecture_board_problems_tx(&mut *conn, tenant)
            .await
            .map_err(|error| {
                sqlx::Error::Protocol(format!("architecture board problems: {error}"))
            })?
            .into_iter()
            .map(|(id, key, missing)| {
                json!({
                    "id": id.to_string(),
                    "key": key,
                    "missing": missing,
                })
            })
            .collect();
    let visible_artifacts: HashSet<String> = architecture_artifacts
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let principles_catalogs_missing_board_decision: Vec<String> =
        crate::architecture::principles_catalogs_missing_board_decision_tx(&mut *conn, tenant)
            .await
            .map_err(|error| {
                sqlx::Error::Protocol(format!("principles catalogue decisions: {error}"))
            })?
            .into_iter()
            .map(|id| id.to_string())
            .filter(|id| visible_artifacts.contains(id))
            .collect();
    // #2983: the compliance rows follow the same programme boundary. An obligation or assessment
    // with no project is programme-level and stays; a control is tenant-level (it carries no
    // project column) and stays; the mapping keeps only links whose two sides both stay; tests,
    // findings and CAPA actions follow their assessment/finding; an exception follows its named
    // project and its named obligation/control when it names one.
    for row_set in [&mut compliance_obligations, &mut compliance_assessments] {
        if let Some(rows) = row_set.as_array_mut() {
            rows.retain(|row| {
                row.get("project_id")
                    .and_then(Value::as_str)
                    .is_none_or(|id| bound_projects.contains(id))
            });
        }
    }
    let bound_obligations = ids_where(&compliance_obligations, "id", |_| true);
    let bound_assessments = ids_where(&compliance_assessments, "id", |_| true);
    let bound_controls = ids_where(&compliance_controls, "id", |_| true);
    if let Some(rows) = compliance_control_obligations.as_array_mut() {
        rows.retain(|row| {
            row.get("obligation_id")
                .and_then(Value::as_str)
                .is_some_and(|id| bound_obligations.contains(id))
                && row
                    .get("control_id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| bound_controls.contains(id))
        });
    }
    retain_ids(
        &mut compliance_control_tests,
        "assessment_id",
        &bound_assessments,
    );
    if let Some(rows) = compliance_findings.as_array_mut() {
        rows.retain(|row| {
            row.get("assessment_id")
                .and_then(Value::as_str)
                .is_none_or(|id| bound_assessments.contains(id))
        });
    }
    let bound_findings = ids_where(&compliance_findings, "id", |_| true);
    retain_ids(&mut compliance_capa_actions, "finding_id", &bound_findings);
    if let Some(rows) = compliance_exceptions.as_array_mut() {
        rows.retain(|row| {
            row.get("project_id")
                .and_then(Value::as_str)
                .is_none_or(|id| bound_projects.contains(id))
                && row
                    .get("obligation_id")
                    .and_then(Value::as_str)
                    .is_none_or(|id| bound_obligations.contains(id))
                && row
                    .get("control_id")
                    .and_then(Value::as_str)
                    .is_none_or(|id| bound_controls.contains(id))
        });
    }
    // #1710: the iterations follow their project's boundary (the column is NOT NULL); a plan
    // binding follows its plan asset's project and stays when the asset is programme-level,
    // exactly as documents and architecture rows do. The asset's project id is a filter only,
    // not part of the published row.
    retain_ids(&mut architecture_iterations, "project_id", &bound_projects);
    if let Some(rows) = plan_bindings.as_array_mut() {
        rows.retain(|row| {
            row.get("project_id")
                .and_then(Value::as_str)
                .is_none_or(|id| bound_projects.contains(id))
        });
        for row in rows.iter_mut() {
            if let Some(object) = row.as_object_mut() {
                object.remove("project_id");
            }
        }
    }

    // Per-project and per-card spend for the delivery view. The metering aggregate is the one
    // priced read (tokens stored, money derived); it is built AFTER the boundary so a filtered
    // project's calls cannot reach a public file. `cost_usd` stays a decimal string, exactly as
    // the usage report renders it — an unpriced model contributes zero and is counted in
    // `unpriced_calls`, never shown as free.
    let since = DateTime::<Utc>::UNIX_EPOCH;
    let until = Utc::now();
    let usage_entry = |row: conveyor_domain::inference::UsageRow| {
        json!({
            "calls": row.calls,
            "prompt_tokens": row.prompt_tokens,
            "completion_tokens": row.completion_tokens,
            "total_tokens": row.prompt_tokens + row.completion_tokens,
            "cost_usd": row.cost_usd,
            "priced_calls": row.priced_calls,
            "unpriced_calls": row.unpriced_calls,
        })
    };
    let usage_by_project: Vec<Value> =
        crate::inference::usage_rows_tx(&mut *conn, tenant, UsageGroup::Project, since, until)
            .await
            .map_err(inference_error)?
            .into_iter()
            .filter(|row| bound_projects.contains(&row.bucket))
            .map(|row| {
                let project_id = row.bucket.clone();
                let mut value = usage_entry(row);
                value["project_id"] = Value::String(project_id);
                value
            })
            .collect();
    let usage_by_card: Vec<Value> =
        crate::inference::usage_by_card_tx(&mut *conn, tenant, since, until)
            .await
            .map_err(inference_error)?
            .into_iter()
            .filter(|row| bound_cards.contains(&row.bucket))
            .map(|row| {
                let card_id = row.bucket.clone();
                let mut value = usage_entry(row);
                value["card_id"] = Value::String(card_id);
                value
            })
            .collect();

    // The derived read-model sections (issue #528, Part 4). Each is a pure function over rows
    // already loaded above and runs AFTER the portfolio boundary, so a derived row can never
    // name a project the pack does not publish. The row sections stay as they are; these answer
    // the questions an MSP/TOGAF reader asks of them.
    let benefit_realisation_section =
        benefit_realisation(&benefit_profiles, &benefit_transitions, &projects);
    let dependency_section = dependencies(&projects);
    let tranche_reconciliation_section =
        tranche_reconciliation(&tranches, &tranche_reviews, &projects);
    // P7: the PI attainment read over the already-loaded commitment rows, same arithmetic as
    // `metrics.predictability` — no stored metric row.
    let predictability_section = predictability(&cadences, &pi_objectives, &teams);
    let phase_progress_section = phase_progress(
        &projects,
        &adm_profiles,
        &artifact_standard,
        &architecture_artifacts,
        &architecture_contracts,
        &architecture_reviews,
        &architecture_waivers,
        &architecture_phase_nodes,
        &model_publications,
    );

    // The delivery record (SPEC_V2 §10.1, §10.5.9; #782 P1). A unit follows the same portfolio
    // boundary as every other section; its steps, gates and closure are read from their own
    // tables, never derived. A missing issue reference or closure is `not recorded`, never a
    // guessed value (P1.2).
    let mut delivery_units = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_key, t.id), '[]'::jsonb) FROM (
             SELECT d.id, d.project_id, p.key AS project_key, d.repo, d.lane, d.issue_ref,
                    d.status, d.gate_set, d.acceptance_command, d.version,
                    d.created_at, d.updated_at,
                    COALESCE((SELECT jsonb_agg(jsonb_build_object(
                         'step', s.step, 'evidence', s.evidence,
                         'recorded_by', s.recorded_by, 'recorded_at', s.created_at
                       ) ORDER BY s.created_at, s.id)
                       FROM development_step s
                      WHERE s.tenant_id = d.tenant_id AND s.development_project_id = d.id),
                     '[]'::jsonb) AS steps,
                    COALESCE((SELECT jsonb_agg(jsonb_build_object(
                         'gate', a.gate, 'status', a.status, 'requested_by', a.requested_by,
                         'expires_at', a.expires_at, 'created_at', a.created_at,
                         'decided_at', (SELECT max(ad.created_at) FROM approval_decision ad
                                         WHERE ad.tenant_id = a.tenant_id
                                           AND ad.approval_id = a.id)
                       ) ORDER BY a.gate)
                       FROM approval a
                      WHERE a.tenant_id = d.tenant_id AND a.project_id = d.project_id
                        AND a.kind = 'development'
                        AND a.gate IN ('review', 'merge', 'deploy')), '[]'::jsonb) AS gates,
                    (SELECT jsonb_build_object(
                         'lane', c.lane, 'pr_url', c.pr_url, 'ci_run_id', c.ci_run_id,
                         'ci_verdict', c.ci_verdict, 'merge_sha', c.merge_sha,
                         'deployed_digest', c.deployed_digest, 'live_check', c.live_check,
                         'closure', c.closure, 'closed_at', c.created_at,
                         'reviewer', COALESCE((SELECT u.display_name FROM app_user u
                                                 JOIN membership m ON m.user_id = u.id
                                                  AND m.tenant_id = c.tenant_id
                                                WHERE u.id = c.reviewer_id),
                                              CASE WHEN c.reviewer_id IS NOT NULL
                                                   THEN 'non-member' END)
                       )
                       FROM development_closure c
                      WHERE c.tenant_id = d.tenant_id
                        AND c.development_project_id = d.id) AS closure
               FROM development_project d
               JOIN project p ON p.id = d.project_id AND p.tenant_id = d.tenant_id
              WHERE d.tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    retain_ids(&mut delivery_units, "project_id", &bound_projects);
    if let Some(units) = delivery_units.as_array_mut() {
        for unit in units {
            if unit.get("issue_ref").is_none_or(Value::is_null) {
                unit["issue_ref"] = Value::String("not recorded".to_owned());
            }
            if unit.get("closure").is_none_or(Value::is_null) {
                unit["closure"] = Value::String("not recorded".to_owned());
            }
        }
    }
    withhold_tied(&mut delivery_units, &mut tied);

    // Provenance coverage over the published documents the pack actually carries (the same
    // rows as `documents`). Only counts are published; a document's meta never leaves the tenant.
    let provenance: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
             'documents', count(*),
             'with_source_commit', count(*) FILTER (
                 WHERE COALESCE(meta->>'source_commit', '') <> ''),
             'unrecorded', count(*) FILTER (
                 WHERE COALESCE(meta->>'source_commit', '') = '')
         ) FROM document
         WHERE tenant_id = $1 AND id = ANY($2::uuid[])",
    )
    .bind(tenant_id)
    .bind(&document_ids)
    .fetch_one(&mut *conn)
    .await?;

    let mut units_by_status: BTreeMap<String, u64> = BTreeMap::new();
    let mut unit_total = 0u64;
    for unit in delivery_units
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        unit_total += 1;
        let status = unit
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned();
        *units_by_status.entry(status).or_default() += 1;
    }
    let realised_benefits = benefit_realisation_section
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|row| row.get("state").and_then(Value::as_str) == Some("realised"))
        .count();
    let status_disagreements = benefit_realisation_section
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|row| {
            row.get("status_disagreement")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .count();
    // The governance consumer of the never-refused rule (§8.3): a gate with decided approvals
    // and zero rejections or recorded refusals is broken, not healthy. Read from the full
    // tenant ledgers (not the public boundary's approvals) so the public report names every
    // such gate.
    let governance_gates = rows(
        &mut *conn,
        "WITH refusals AS (
             SELECT gate, count(*)::bigint AS refused
               FROM gate_refusal WHERE tenant_id = $1 GROUP BY gate
         ), counts AS (
             SELECT gate,
                    count(*) FILTER (WHERE status = 'approved')::bigint AS approved,
                    count(*) FILTER (WHERE status = 'rejected')::bigint AS rejected,
                    count(*) FILTER (WHERE status IN ('approved', 'rejected'))::bigint AS decided
               FROM approval WHERE tenant_id = $1 GROUP BY gate
         ), gates AS (
             SELECT gate FROM counts UNION SELECT gate FROM refusals
         )
         SELECT COALESCE(jsonb_agg(jsonb_build_object(
                    'gate', g.gate,
                    'approved', COALESCE(c.approved, 0),
                    'rejected', COALESCE(c.rejected, 0),
                    'decided', COALESCE(c.decided, 0),
                    'refused', COALESCE(r.refused, 0),
                    'status', CASE WHEN COALESCE(c.decided, 0) > 0
                                     AND COALESCE(c.rejected, 0) = 0
                                     AND COALESCE(r.refused, 0) = 0
                                   THEN 'broken' ELSE 'ok' END)
                ORDER BY g.gate), '[]'::jsonb)
           FROM gates g
           LEFT JOIN counts c USING (gate)
           LEFT JOIN refusals r USING (gate)",
        tenant_id,
    )
    .await?;
    let broken_gates: Vec<Value> = governance_gates
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|row| row.get("status").and_then(Value::as_str) == Some("broken"))
        .filter_map(|row| row.get("gate").cloned())
        .collect();
    let programme_health = json!({
        "tranches": tranche_reconciliation_section.clone(),
        "benefits": {
            "profiles": benefit_profiles.as_array().map(Vec::len).unwrap_or(0),
            "transitions": benefit_transitions.as_array().map(Vec::len).unwrap_or(0),
            "realised": realised_benefits,
            "status_disagreements": status_disagreements,
        },
        "governance": {
            "gates": governance_gates,
            "broken_gates": broken_gates,
            "broken": broken_gates.len(),
        },
        "units": {"total": unit_total, "by_status": units_by_status},
        "provenance": provenance,
    });
    // #1112: the derived delivery progress every client reads (SPEC_V2 §10.5.9).
    let progress = crate::progress::work_progress(
        &mut *conn,
        tenant,
        &programme,
        &projects,
        &boards,
        &lists,
        &cards,
        &card_types,
        &runs,
        &tranches,
        &wbs_nodes,
    )
    .await?;

    // The programme hierarchy read model: tranche → project → work package, derived from the
    // bound project rows, the tranche rows, the active tranche memberships, the WBS nodes and
    // the progress section just computed.
    let hierarchy_section = crate::hierarchy::programme_hierarchy(
        &projects,
        &tranches,
        &project_tranche_memberships,
        &wbs_nodes,
        &progress,
    );

    // #1592: the stream × tranche matrix, read from the membership rows the same transaction
    // just selected. `project.meta.tranche` is deliberately not consulted.
    let stream_matrix_section = stream_matrix(
        &programme_streams,
        &tranches,
        &projects,
        &project_stream_memberships,
        &project_tranche_memberships,
    );

    // #2423: the recorded proof certificates, newest first. Explicit columns only — the
    // certificate's `lean_source` and `facts_canonical` bodies are deliberately absent, and the
    // digests they hash to travel in their place so a reader can re-derive them. The certificate
    // digest breaks a same-instant tie, so the order is deterministic without publishing the row
    // id the query would otherwise need.
    let mut proof_certificates = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.created_at DESC, t.certificate_sha256 DESC), '[]'::jsonb) FROM (
             SELECT subject_type, subject_id, spec_name, spec_sha256, theorem, verdict, trust,
                    link_grade, link, certificate_sha256, created_at
               FROM proof WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    withhold_tied(&mut proof_certificates, &mut tied);

    Ok(SnapshotData {
        programme: section! {
            "programme": programme,
            "projects": projects,
            "withheld_projects": withheld_projects,
            "test_projects": Value::Array(test_projects),
        },
        // T0: the organisation spine (§4) — industries, the placed departments, the job
        // catalogue with its latest release's anatomy flattened onto each row, releases and
        // bindings. Structural fields only (the publication privacy contract).
        organisation: crate::organisation::organisation_json_tx(&mut *conn, tenant).await?,
        config: section! {
            "catalogue": catalogue,
            "capabilities": capabilities,
            "capability_agents": agents,
            "processes": processes,
            "process_steps": process_steps,
            "procedures": procedures,
            "prompts": prompts,
            "prompt_sections": prompt_sections,
            "schedules": schedules,
        },
        work: section! {
            "progress": progress,
            "boards": boards,
            "lists": lists,
            "cards": cards,
            "card_types": card_types,
            "runs": runs,
            "run_steps": run_steps,
            "project_activity": project_activity,
            "approvals": approvals,
            "approval_decisions": approval_decisions,
            "comments": comments,
            "people": people,
        },
        msp: section! {
            "benefit_profiles": benefit_profiles,
            "benefit_links": benefit_links,
            "benefit_transitions": benefit_transitions,
            "benefit_measurements": benefit_measurements,
            "benefit_dependencies": benefit_dependencies,
            "plan_bindings": plan_bindings,
            "stakeholder_profiles": stakeholder_profiles,
            "tranches": tranches,
            "value_streams": value_streams,
            "teams": teams,
            "tranche_teams": tranche_teams,
            "business_capabilities": business_capabilities,
            "epics": epics,
            "strategic_themes": strategic_themes,
            "value_stream_budgets": value_stream_budgets,
            "features": features,
            "tranche_reviews": tranche_reviews,
            "programme_baselines": programme_baselines,
            "cadences": cadences,
            "pi_objectives": pi_objectives,
            "pi_risks": pi_risks,
            "pi_confidence_votes": pi_confidence_votes,
            "demo_credits": demo_credits,
            "lessons": lessons,
            "wbs_nodes": wbs_nodes,
            "wbs_dependencies": wbs_dependencies,
            "project_baselines": project_baselines,
            "register_items": register_items,
            "project_dependencies": project_dependencies,
            "benefit_realisation": benefit_realisation_section,
            "dependencies": dependency_section,
            "tranche_reconciliation": tranche_reconciliation_section,
            "predictability": predictability_section,
            "stream_matrix": stream_matrix_section,
            "hierarchy": hierarchy_section,
        },
        artefacts: section! {
            "governed_assets": assets,
            "documents": documents,
        },
        architecture: section! {
            "profiles": adm_profiles,
            "standard": artifact_standard,
            "artifacts": architecture_artifacts,
            "links": architecture_links,
            "contracts": architecture_contracts,
            "compliance_reviews": architecture_reviews,
            "waivers": architecture_waivers,
            "board": architecture_board,
            "board_decisions": board_decisions,
            "maturity": architecture_maturity,
            "skills": architecture_skills,
            "nonfunctional_requirements": nonfunctional_requirements,
            "phase_progress": phase_progress_section,
            "phase_nodes": architecture_phase_nodes,
            "maturity_plan": architecture_maturity_plan,
            "board_problems": Value::Array(architecture_board_problems),
            "principles_catalogs_missing_board_decision": Value::Array(
                principles_catalogs_missing_board_decision
                    .into_iter()
                    .map(Value::String)
                    .collect(),
            ),
            "iterations": architecture_iterations,
        },
        compliance: section! {
            "obligations": compliance_obligations,
            "controls": compliance_controls,
            "control_obligations": compliance_control_obligations,
            "assessments": compliance_assessments,
            "control_tests": compliance_control_tests,
            "findings": compliance_findings,
            "capa_actions": compliance_capa_actions,
            "exceptions": compliance_exceptions,
        },
        ops: section! {
            "incidents": incidents,
        },
        measure: section! {
            "inference": section! {
                "totals": inference_totals,
                "by_model": inference_by_model,
                "by_caller": inference_by_caller,
                "by_project": Value::Array(usage_by_project),
                "by_card": Value::Array(usage_by_card),
            },
            "note": Value::String(
                "tokens are stored; cost is derived by the app from the pinned price version \
                 and is not stored in the ledger. `totals`, `by_model` and `by_caller` are \
                 tenant-wide; `by_project` and `by_card` cover only the rows this snapshot \
                 publishes, so the differences are the boundary, not a missing call"
                    .to_owned(),
            ),
        },
        delivery: section! {
            "units": delivery_units,
        },
        proofs: section! {
            "certificates": proof_certificates,
        },
        programme_health,
        secrets: section! {
            "secrets": secrets,
        },
    })
}

/// Build a JSON object from owned section values by moving them in.
fn object(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::with_capacity(entries.len());
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

/// The inference store's only error is a database refusal; the snapshot's error type is the same.
fn inference_error(error: crate::inference::InferenceStoreError) -> sqlx::Error {
    match error {
        crate::inference::InferenceStoreError::Database(inner) => inner,
    }
}

/// The public project keys by row id. A derived section names a project by key: the key is the
/// reader's name for it, and an id would dangle outside the tenant.
/// The two e2e/UI-proof projects that predate the `meta.test_row` marker.
const LEGACY_TEST_PROJECT_KEYS: [&str; 2] = [
    "AAA-UI-PROOF-285-2026-11-19T07-3-2",
    "AAA-UI-PROOF-285-2026-11-19T07-4",
];

/// Whether a project may be in the public portfolio: bound to a programme, or in flight. A
/// standalone project also needs a board or a card, which every project with a card has.
pub(crate) fn in_portfolio(programme_bound: bool, status: &str) -> bool {
    programme_bound || matches!(status, "active" | "paused")
}

/// Why a project row is test residue, or `None` when it is a real project.
fn test_row_reason(row: &Value) -> Option<&'static str> {
    let key = row.get("key").and_then(Value::as_str).unwrap_or_default();
    let marked = row
        .get("meta")
        .and_then(Value::as_object)
        .and_then(|meta| meta.get("test_row"))
        .and_then(Value::as_bool)
        == Some(true);
    test_project_reason(key, marked)
}

/// [`test_row_reason`] from the project's key and whether its `meta.test_row` is true.
pub(crate) fn test_project_reason(key: &str, marked: bool) -> Option<&'static str> {
    if marked {
        return Some("meta.test_row is true");
    }
    if LEGACY_TEST_PROJECT_KEYS.contains(&key) {
        return Some("a known pre-marker e2e project key");
    }
    // The benchmark producer's host project is plumbing for one run's cards, keyed
    // `benchmark-{run.id}`. The marker above is the contract; this key rule is the bridge for
    // the hosts created before the producer marked them (#1705) and for any run that started
    // before the deploy.
    if key
        .strip_prefix("benchmark-")
        .is_some_and(|id| uuid::Uuid::parse_str(id).is_ok())
    {
        return Some("the benchmark producer's pre-marker host project key");
    }
    None
}

fn project_key_by_id(projects: &Value) -> HashMap<String, String> {
    projects
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some((
                        row.get("id")?.as_str()?.to_owned(),
                        row.get("key")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `msp.benefit_realisation`: one entry per benefit profile, sorted by reference.
///
/// The arithmetic is `spine::benefit_realization_tx`'s, applied to the rows already loaded: the
/// profile's `baseline.value` first, then the first transition's `evidence.baseline_value`; the
/// post value is the latest transition's `evidence.post_value`; the delta is post minus baseline.
/// A profile whose baseline is missing, a placeholder or non-numeric is NOT measured — it is
/// `unbaselined`, whatever a transition row claims, so the gap is visible instead of implied.
fn benefit_realisation(profiles: &Value, transitions: &Value, projects: &Value) -> Value {
    let project_keys = project_key_by_id(projects);
    let mut by_benefit: HashMap<&str, Vec<&Value>> = HashMap::new();
    for transition in transitions
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        if let Some(id) = transition.get("benefit_id").and_then(Value::as_str) {
            by_benefit.entry(id).or_default().push(transition);
        }
    }
    let mut entries: Vec<(&str, &str, Value)> = profiles
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|profile| {
            let id = profile
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let reference = profile
                .get("reference")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let rows = by_benefit.get(id).cloned().unwrap_or_default();
            let baseline_json = profile.get("baseline").filter(|value| !value.is_null());
            let raw_baseline = baseline_json
                .and_then(|baseline| baseline.get("value"))
                .and_then(Value::as_f64)
                .or_else(|| baseline_json.and_then(Value::as_f64))
                .or_else(|| {
                    rows.iter().find_map(|transition| {
                        transition
                            .get("evidence")
                            .and_then(|evidence| evidence.get("baseline_value"))
                            .and_then(Value::as_f64)
                    })
                });
            // A baseline is a placeholder when no numeric value exists anywhere (the seeded
            // profiles carry a qualitative "not measured …" string) or when the row says so.
            // The explicit flag WINS over a stray number: a placeholder is not a measurement,
            // so it contributes neither a state nor a delta.
            let placeholder = raw_baseline.is_none()
                || baseline_json
                    .and_then(|baseline| baseline.get("placeholder"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
            let baseline_value = if placeholder { None } else { raw_baseline };
            let baseline_measured_at = baseline_json
                .and_then(|baseline| baseline.get("measured_at"))
                .filter(|value| !value.is_null())
                .cloned()
                .or_else(|| {
                    rows.iter().find_map(|transition| {
                        transition
                            .get("baseline_measured_at")
                            .filter(|value| !value.is_null())
                            .cloned()
                    })
                })
                .unwrap_or(Value::Null);
            let post_value = rows.iter().rev().find_map(|transition| {
                transition
                    .get("post_value")
                    .and_then(Value::as_f64)
                    .or_else(|| {
                        transition.get("evidence").and_then(|evidence| {
                            evidence
                                .get("post_value")
                                .or_else(|| evidence.get("post"))
                                .and_then(Value::as_f64)
                        })
                    })
            });
            let delta = match (baseline_value, post_value) {
                (Some(baseline), Some(post)) => Some(post - baseline),
                _ => None,
            };
            let enacted = |transition: &&Value| {
                transition
                    .get("enacted_at")
                    .is_some_and(|value| !value.is_null())
            };
            let retired = |transition: &&Value| {
                transition
                    .get("retired_at")
                    .is_some_and(|value| !value.is_null())
            };
            // A post reading is the realisation. `retired_at` records the legacy practice's
            // retirement, not the benefit's: a benefit whose old practice is retired and whose
            // post reading exists is realised, and the retired state is reserved for a benefit
            // retired without a realised reading.
            let realised = rows.iter().any(|transition| {
                let post_at = transition
                    .get("post_measured_at")
                    .is_some_and(|value| !value.is_null());
                let post_column = transition.get("post_value").is_some_and(Value::is_number);
                let post_evidence = transition.get("evidence").is_some_and(|evidence| {
                    evidence.get("post_value").and_then(Value::as_f64).is_some()
                        || evidence.get("post").and_then(Value::as_f64).is_some()
                });
                post_at && (post_column || post_evidence)
            });
            let state = if realised {
                "realised"
            } else if rows.iter().any(retired) {
                "retired"
            } else if rows.iter().any(enacted) {
                "transitioned"
            } else if baseline_value.is_some() {
                // A dormant transition row (no `enacted_at`) leaves the benefit baselined.
                "baselined"
            } else {
                "unbaselined"
            };
            let transitions: Vec<Value> = rows
                .iter()
                .map(|transition| {
                    json!({
                        "baseline_measured_at": transition
                            .get("baseline_measured_at")
                            .cloned()
                            .unwrap_or(Value::Null),
                        "enacted_at": transition.get("enacted_at").cloned().unwrap_or(Value::Null),
                        "post_measured_at": transition
                            .get("post_measured_at")
                            .cloned()
                            .unwrap_or(Value::Null),
                        "retired_at": transition.get("retired_at").cloned().unwrap_or(Value::Null),
                        "evidence": transition.get("evidence").cloned().unwrap_or(Value::Null),
                    })
                })
                .collect();
            let project = profile
                .get("project_id")
                .and_then(Value::as_str)
                .and_then(|id| project_keys.get(id))
                .map(|key| Value::String(key.clone()))
                .unwrap_or(Value::Null);
            let profile_status = profile
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let status_disagreement =
                !conveyor_domain::spine::benefit_status_agrees(profile_status, state);
            let entry = json!({
                "reference": reference,
                "profile_status": profile_status,
                "status_disagreement": status_disagreement,
                "project": project,
                "baseline": {
                    "value": baseline_value,
                    "measured_at": baseline_measured_at,
                    "placeholder": placeholder,
                },
                "target": profile.get("target").cloned().unwrap_or(Value::Null),
                "measurement_method": profile
                    .get("measurement_method")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
                // The seeded profile records its owner role in `operational_area`.
                "owner_role": profile
                    .get("operational_area")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
                "transitions": transitions,
                "latest_post": post_value,
                "delta": delta,
                "state": state,
            });
            (reference, id, entry)
        })
        .collect();
    entries.sort_by(|left, right| left.0.cmp(right.0).then_with(|| left.1.cmp(right.1)));
    Value::Array(entries.into_iter().map(|(_, _, entry)| entry).collect())
}

/// The typed kinds `project_dependency` accepts. A declared edge with any other kind stays
/// untyped: the snapshot never invents a kind.
const DEPENDENCY_KINDS: [&str; 4] = ["blocks", "needs", "supersedes", "informs"];

/// A declared edge: `(from, to, kind, typed)`.
type DependencyEdge = (String, String, Option<String>, bool);

/// `msp.dependencies`: the programme's DECLARED edges — each project's `meta.depends_on`, not the
/// `project_dependency` rows. A string is an untyped edge (`kind: null, typed: false`); an object
/// may carry `{to, kind}` but its kind counts only when it is one `project_dependency` accepts.
/// Unknown targets and cycles are published, never fatal: they are the record's condition.
fn dependencies(projects: &Value) -> Value {
    let rows = projects.as_array().map(Vec::as_slice).unwrap_or_default();
    let known: BTreeSet<&str> = rows
        .iter()
        .filter_map(|project| project.get("key").and_then(Value::as_str))
        .collect();
    let mut edges: BTreeSet<DependencyEdge> = BTreeSet::new();
    for project in rows {
        let Some(from) = project.get("key").and_then(Value::as_str) else {
            continue;
        };
        let Some(items) = project
            .get("meta")
            .and_then(|meta| meta.get("depends_on"))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for item in items {
            let (to, kind) = match item {
                Value::String(text) => (text.trim(), None),
                Value::Object(_) => {
                    let Some(to) = item.get("to").and_then(Value::as_str) else {
                        continue;
                    };
                    let kind = item
                        .get("kind")
                        .and_then(Value::as_str)
                        .filter(|kind| DEPENDENCY_KINDS.contains(kind))
                        .map(str::to_owned);
                    (to.trim(), kind)
                }
                _ => continue,
            };
            if to.is_empty() {
                continue;
            }
            let typed = kind.is_some();
            edges.insert((from.to_owned(), to.to_owned(), kind, typed));
        }
    }
    let mut counts: BTreeMap<&str, u64> = DEPENDENCY_KINDS.iter().map(|kind| (*kind, 0)).collect();
    let mut untyped = 0u64;
    for (_, _, kind, _) in &edges {
        match kind {
            Some(kind) => *counts.entry(kind.as_str()).or_default() += 1,
            None => untyped += 1,
        }
    }
    let unknown: BTreeSet<(String, String)> = edges
        .iter()
        .filter(|(_, to, _, _)| !known.contains(to.as_str()))
        .map(|(from, to, _, _)| (from.clone(), to.clone()))
        .collect();
    let edges_json: Vec<Value> = edges
        .iter()
        .map(
            |(from, to, kind, typed)| json!({"from": from, "to": to, "kind": kind, "typed": typed}),
        )
        .collect();
    let unknown_targets: Vec<Value> = unknown
        .iter()
        .map(|(from, to)| json!({"from": from, "to": to}))
        .collect();
    let cycles = dependency_cycles(&known, &edges);
    json!({
        "edges": edges_json,
        "counts": {
            "blocks": counts["blocks"],
            "needs": counts["needs"],
            "supersedes": counts["supersedes"],
            "informs": counts["informs"],
        },
        "untyped": untyped,
        "unknown_targets": unknown_targets,
        "cycles": cycles,
    })
}

/// The strongly connected components of the declared graph that contain a cycle (an SCC of more
/// than one node, or one node with a self-edge). Kosaraju, iterating nodes and neighbours in
/// sorted order, so the output is identical on every run.
fn dependency_cycles(nodes: &BTreeSet<&str>, edges: &BTreeSet<DependencyEdge>) -> Vec<Vec<String>> {
    let mut adjacency: BTreeMap<&str, Vec<&str>> =
        nodes.iter().map(|node| (*node, Vec::new())).collect();
    let mut reverse: BTreeMap<&str, Vec<&str>> =
        nodes.iter().map(|node| (*node, Vec::new())).collect();
    for (from, to, _, _) in edges {
        if !nodes.contains(to.as_str()) {
            continue;
        }
        if let Some(neighbours) = adjacency.get_mut(from.as_str()) {
            neighbours.push(to.as_str());
        }
        if let Some(neighbours) = reverse.get_mut(to.as_str()) {
            neighbours.push(from.as_str());
        }
    }
    for neighbours in adjacency.values_mut() {
        neighbours.sort_unstable();
        neighbours.dedup();
    }
    for neighbours in reverse.values_mut() {
        neighbours.sort_unstable();
        neighbours.dedup();
    }
    // First pass: finish order on the graph.
    let mut visited: BTreeSet<&str> = BTreeSet::new();
    let mut finish: Vec<&str> = Vec::new();
    for start in nodes {
        if visited.contains(*start) {
            continue;
        }
        visited.insert(*start);
        let mut stack: Vec<(&str, usize)> = vec![(*start, 0)];
        while let Some((node, position)) = stack.pop() {
            let neighbours = &adjacency[node];
            if position < neighbours.len() {
                stack.push((node, position + 1));
                let next = neighbours[position];
                if visited.insert(next) {
                    stack.push((next, 0));
                }
            } else {
                finish.push(node);
            }
        }
    }
    // Second pass: components on the reversed graph, in reverse finish order.
    let mut assigned: BTreeSet<&str> = BTreeSet::new();
    let mut cycles: Vec<Vec<String>> = Vec::new();
    for start in finish.into_iter().rev() {
        if !assigned.insert(start) {
            continue;
        }
        let mut component: Vec<&str> = Vec::new();
        let mut stack = vec![start];
        while let Some(node) = stack.pop() {
            component.push(node);
            for &neighbour in &reverse[node] {
                if assigned.insert(neighbour) {
                    stack.push(neighbour);
                }
            }
        }
        let self_loop = component.len() == 1 && adjacency[component[0]].contains(&component[0]);
        if component.len() > 1 || self_loop {
            component.sort_unstable();
            cycles.push(component.into_iter().map(str::to_owned).collect());
        }
    }
    cycles.sort();
    cycles
}

/// `msp.stream_matrix`: the streams × tranches cells with their current projects, plus every
/// project missing an active stream or tranche membership.
///
/// The membership rows decide; `project.meta.tranche` is the declared legacy value and is
/// deliberately never read here. A retired stream keeps its column and its cells are empty
/// unless a project still holds an active membership on it (which the assignment rules prevent).
fn stream_matrix(
    streams: &Value,
    tranches: &Value,
    projects: &Value,
    stream_memberships: &Value,
    tranche_memberships: &Value,
) -> Value {
    fn pairs(value: &Value, column: &str) -> HashMap<String, String> {
        value
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .filter_map(|row| {
                let project = row.get("project_id")?.as_str()?;
                let target = row.get(column)?.as_str()?;
                Some((project.to_owned(), target.to_owned()))
            })
            .collect()
    }
    fn project_ref(project: &Value) -> Value {
        json!({
            "id": project.get("id").cloned().unwrap_or(Value::Null),
            "key": project.get("key").cloned().unwrap_or(Value::Null),
            "name": project.get("name").cloned().unwrap_or(Value::Null),
            "programme_id": project.get("programme_id").cloned().unwrap_or(Value::Null),
            "status": project.get("status").cloned().unwrap_or(Value::Null),
        })
    }
    let stream_of = pairs(stream_memberships, "stream_id");
    let tranche_of = pairs(tranche_memberships, "tranche_id");
    let streams = streams.as_array().map(Vec::as_slice).unwrap_or_default();
    let tranches = tranches.as_array().map(Vec::as_slice).unwrap_or_default();
    let projects = projects.as_array().map(Vec::as_slice).unwrap_or_default();
    let mut cells: Vec<Value> = Vec::new();
    for stream in streams {
        let (Some(stream_id), Some(programme_id)) = (
            stream.get("id").and_then(Value::as_str),
            stream.get("programme_id").and_then(Value::as_str),
        ) else {
            continue;
        };
        for tranche in tranches {
            if tranche.get("programme_id").and_then(Value::as_str) != Some(programme_id) {
                continue;
            }
            let Some(tranche_id) = tranche.get("id").and_then(Value::as_str) else {
                continue;
            };
            let in_cell: Vec<Value> = projects
                .iter()
                .filter(|project| {
                    let Some(id) = project.get("id").and_then(Value::as_str) else {
                        return false;
                    };
                    project.get("programme_id").and_then(Value::as_str) == Some(programme_id)
                        && stream_of.get(id).map(String::as_str) == Some(stream_id)
                        && tranche_of.get(id).map(String::as_str) == Some(tranche_id)
                })
                .map(project_ref)
                .collect();
            cells.push(json!({
                "stream_id": stream_id,
                "tranche_id": tranche_id,
                "projects": in_cell,
            }));
        }
    }
    let unassigned: Vec<Value> = projects
        .iter()
        .filter(|project| {
            let Some(id) = project.get("id").and_then(Value::as_str) else {
                return false;
            };
            !stream_of.contains_key(id) || !tranche_of.contains_key(id)
        })
        .map(project_ref)
        .collect();
    json!({
        "streams": streams,
        "tranches": tranches,
        "cells": cells,
        "unassigned": unassigned,
    })
}

/// `msp.tranche_reconciliation`: one entry per tranche, sorted by number. A tranche is
/// `authorised` when its own row links the review that authorised it, or links an approved
/// `tranche.reopen` approval naming it (`authorisation_approval_approved`); the latest review's
/// `continue` is the fallback for seed-era rows that carry no link. A closed project in a
/// tranche with no authorisation is a flag, not a correction — the snapshot reports it.
/// The final tranche's own review decides `close` (the programme's end), which is not an
/// unauthorisation: reading it as one flagged every completed programme.
fn tranche_reconciliation(tranches: &Value, reviews: &Value, projects: &Value) -> Value {
    let mut latest_review: HashMap<&str, &Value> = HashMap::new();
    for review in reviews.as_array().map(Vec::as_slice).unwrap_or_default() {
        let Some(tranche_id) = review.get("tranche_id").and_then(Value::as_str) else {
            continue;
        };
        let replace = latest_review
            .get(tranche_id)
            .is_none_or(|current| row_is_later(review, current, "reviewed_at"));
        if replace {
            latest_review.insert(tranche_id, review);
        }
    }
    let projects = projects.as_array().map(Vec::as_slice).unwrap_or_default();
    let mut entries: Vec<(i64, String, Value)> = tranches
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|tranche| {
            let number = tranche
                .get("number")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            let programme = tranche
                .get("programme_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let id = tranche
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let review = latest_review.get(id).copied();
            let approval_authorised = tranche
                .get("authorisation_approval_id")
                .is_some_and(|value| !value.is_null())
                && tranche
                    .get("authorisation_approval_approved")
                    .and_then(Value::as_bool)
                    == Some(true);
            let authorised = tranche
                .get("authorisation_review_id")
                .is_some_and(|value| !value.is_null())
                || approval_authorised
                || review
                    .and_then(|review| review.get("decision"))
                    .and_then(Value::as_str)
                    == Some("continue");
            let mut total = 0u64;
            let mut closed = 0u64;
            let mut archived = 0u64;
            let mut paused = 0u64;
            let mut draft = 0u64;
            for project in projects {
                let same_programme =
                    project.get("programme_id").and_then(Value::as_str) == Some(programme);
                let in_tranche = project
                    .get("meta")
                    .and_then(|meta| meta.get("tranche"))
                    .and_then(tranche_number)
                    == Some(number);
                if !(same_programme && in_tranche) {
                    continue;
                }
                total += 1;
                match project.get("status").and_then(Value::as_str) {
                    Some("closed") => closed += 1,
                    Some("archived") => archived += 1,
                    Some("paused") => paused += 1,
                    Some("draft") => draft += 1,
                    _ => {}
                }
            }
            // #2253: `active` is the in-flight count, not only the `active` status. A paused or
            // draft project is neither closed nor archived, so it is in flight; leaving it out of
            // every bucket made the total and the active count contradict each other.
            let active = total.saturating_sub(closed + archived);
            let mut flags: Vec<&str> = Vec::new();
            if review.is_none() && !approval_authorised {
                flags.push("review_missing");
            }
            if !authorised && closed > 0 {
                flags.push("projects_closed_before_authorisation");
            }
            let review_value = review
                .map(|review| {
                    json!({
                        "decision": review.get("decision").cloned().unwrap_or(Value::Null),
                        "decided_at": review.get("reviewed_at").cloned().unwrap_or(Value::Null),
                    })
                })
                .unwrap_or(Value::Null);
            let entry = json!({
                "number": number,
                "declared_state": tranche.get("state").cloned().unwrap_or(Value::Null),
                "authorisation_approval_id": tranche
                    .get("authorisation_approval_id")
                    .cloned()
                    .unwrap_or(Value::Null),
                "authorisation_approval_approved": approval_authorised,
                "review": review_value,
                "authorised": authorised,
                "projects": {
                    "total": total,
                    "active": active,
                    "paused": paused,
                    "draft": draft,
                    "closed": closed,
                    "archived": archived,
                },
                "flags": flags,
            });
            (number, programme.to_owned(), entry)
        })
        .collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    Value::Array(entries.into_iter().map(|(_, _, entry)| entry).collect())
}

/// `msp.predictability`: one entry per PI cadence, with its per-team objective totals and the
/// attainment ratio. The arithmetic is `metrics.predictability`'s: attainment is actual ÷
/// planned over the measured objectives only; with no denominator it is null, never zero.
fn predictability(cadences: &Value, pi_objectives: &Value, teams: &Value) -> Value {
    let team_key: HashMap<&str, &str> = teams
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|team| {
            Some((
                team.get("id")?.as_str()?,
                team.get("key").and_then(Value::as_str).unwrap_or_default(),
            ))
        })
        .collect();
    // (cadence_id, team_id) → [objectives, measured, planned, measured planned, actual].
    let mut totals: BTreeMap<(&str, &str), [i64; 5]> = BTreeMap::new();
    for objective in pi_objectives
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let Some(cadence_id) = objective.get("cadence_id").and_then(Value::as_str) else {
            continue;
        };
        let Some(team_id) = objective.get("team_id").and_then(Value::as_str) else {
            continue;
        };
        let planned = objective
            .get("planned_value")
            .and_then(Value::as_i64)
            .unwrap_or_default();
        let actual = objective.get("actual_value").and_then(Value::as_i64);
        let entry = totals.entry((cadence_id, team_id)).or_default();
        entry[0] += 1;
        entry[2] += planned;
        if let Some(actual) = actual {
            entry[1] += 1;
            entry[3] += planned;
            entry[4] += actual;
        }
    }
    let ratio = |actual: i64, measured_planned: i64, measured: i64| {
        if measured == 0 || measured_planned == 0 {
            Value::Null
        } else {
            json!(actual as f64 / measured_planned as f64)
        }
    };
    let mut pis: Vec<Value> = cadences
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|cadence| cadence.get("kind").and_then(Value::as_str) == Some("pi"))
        .map(|cadence| {
            let cadence_id = cadence
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut rows: Vec<(&str, [i64; 5])> = totals
                .iter()
                .filter(|((id, _), _)| *id == cadence_id)
                .map(|((_, team_id), values)| (*team_id, *values))
                .collect();
            rows.sort_by_key(|(team_id, _)| team_key.get(*team_id).copied().unwrap_or_default());
            let mut objective_count = 0i64;
            let mut measured_count = 0i64;
            let mut planned_value = 0i64;
            let mut measured_planned_value = 0i64;
            let mut actual_value = 0i64;
            let mut team_rows: Vec<Value> = Vec::with_capacity(rows.len());
            for (team_id, values) in rows {
                objective_count += values[0];
                measured_count += values[1];
                planned_value += values[2];
                measured_planned_value += values[3];
                actual_value += values[4];
                team_rows.push(json!({
                    "team_id": team_id,
                    "team_key": team_key.get(team_id).copied().unwrap_or_default(),
                    "objective_count": values[0],
                    "measured_objective_count": values[1],
                    "planned_value": values[2],
                    "actual_value": (values[1] > 0).then_some(values[4]),
                    "attainment": ratio(values[4], values[3], values[1]),
                }));
            }
            json!({
                "cadence_id": cadence_id,
                "period": cadence.get("period").cloned().unwrap_or(Value::Null),
                "starts_on": cadence.get("starts_on").cloned().unwrap_or(Value::Null),
                "ends_on": cadence.get("ends_on").cloned().unwrap_or(Value::Null),
                "objective_count": objective_count,
                "measured_objective_count": measured_count,
                "planned_value": (objective_count > 0).then_some(planned_value),
                "actual_value": (measured_count > 0).then_some(actual_value),
                "attainment": ratio(actual_value, measured_planned_value, measured_count),
                "teams": team_rows,
            })
        })
        .collect();
    pis.sort_by(|left, right| {
        let left_start = left.get("starts_on").and_then(Value::as_str);
        let right_start = right.get("starts_on").and_then(Value::as_str);
        left_start
            .is_none()
            .cmp(&right_start.is_none())
            .then_with(|| left_start.cmp(&right_start))
            .then_with(|| {
                left.get("period")
                    .and_then(Value::as_str)
                    .cmp(&right.get("period").and_then(Value::as_str))
            })
            .then_with(|| {
                left.get("cadence_id")
                    .and_then(Value::as_str)
                    .cmp(&right.get("cadence_id").and_then(Value::as_str))
            })
    });
    Value::Array(pis)
}

/// A `meta.tranche` value is a number in the seed and may be a numeric string in a hand edit.
fn tranche_number(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
}

/// Whether `candidate` is later than `current` by a timestamp field, breaking a tie by row id.
fn row_is_later(candidate: &Value, current: &Value, timestamp: &str) -> bool {
    let candidate_at = candidate
        .get(timestamp)
        .and_then(Value::as_str)
        .unwrap_or_default();
    let current_at = current
        .get(timestamp)
        .and_then(Value::as_str)
        .unwrap_or_default();
    candidate_at > current_at
        || (candidate_at == current_at
            && candidate
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                > current
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default())
}

/// The live delivery contract's own order — `approved_at DESC NULLS LAST, id DESC`, as
/// `live_delivery_contract_tx` reads it (not `created_at`).
fn delivery_contract_is_later(candidate: &Value, current: &Value) -> bool {
    let candidate_at = candidate.get("approved_at").and_then(Value::as_str);
    let current_at = current.get("approved_at").and_then(Value::as_str);
    let candidate_id = candidate
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let current_id = current
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match (candidate_at, current_at) {
        (Some(a), Some(b)) => a > b || (a == b && candidate_id > current_id),
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => candidate_id > current_id,
    }
}

/// Parse a JSON timestamp rendered by `to_jsonb(timestamptz)`.
fn gate_timestamp(value: Option<&Value>) -> Option<DateTime<Utc>> {
    let raw = value?.as_str()?;
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|stamp| stamp.with_timezone(&Utc))
}

/// PGST (#3338): the reason a phase's mandatory approved artefact is stale, matching the
/// refusal `advance_phase_tx` returns through `assert_bound_models_current_tx`.
fn stale_bound_artifact_refusal(
    artifact_ids: &[String],
    artifacts: &[GateArtifact],
    published_hashes: &HashMap<String, String>,
) -> Option<(String, String)> {
    for artifact_id in artifact_ids {
        let Some(artifact) = artifacts
            .iter()
            .find(|artifact| &artifact.id == artifact_id)
        else {
            continue;
        };
        let Some(model_raw) = artifact
            .meta
            .get("model_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|model| !model.is_empty())
        else {
            continue;
        };
        let graph_hash = artifact
            .meta
            .get("graph_hash")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let published = published_hashes.get(&model_raw.to_ascii_lowercase());
        let current_ok = published.is_some_and(|hash| !graph_hash.is_empty() && hash == graph_hash);
        if current_ok {
            continue;
        }
        let current = match published {
            Some(hash) => format!(" (the published content_hash is now {hash})"),
            None => " (the model has no published revision)".to_owned(),
        };
        let detail = format!(
            "the approved artefact {artifact_id} is bound to model {model_raw} at graph hash \
             {graph_hash:?}, which is no longer the published revision{current}"
        );
        return Some(("architecture_artifact_model_stale".to_owned(), detail));
    }
    None
}

/// `architecture.phase_progress`: one entry per project that declares `meta.adm_phase`, has a
/// contract or carries phase nodes, sorted by project key. Phases `a..h` are always listed;
/// `preliminary` is listed when declared (case-insensitively) or when the project carries a
/// preliminary phase node. A cell is `evidenced` ONLY when the ONE phase-gate rule
/// (`evaluate_phase_gate`, shared with `advance_phase_tx`) is satisfied AND — when the project
/// carries phase nodes — the phase's own node (when present) is accepted and no earlier node is
/// non-accepted (open or cancelled), so no later phase is reported evidenced ahead of its gate.
/// `next_required` is the first phase the gate would refuse. PGST (#3338): a phase whose
/// mandatory approved artefact binds a model whose published content_hash has moved past the
/// artefact's graph_hash is `not-evidenced` with the same `architecture_artifact_model_stale`
/// code `architecture.phases_advance` returns.
#[allow(clippy::too_many_arguments)]
fn phase_progress(
    projects: &Value,
    profiles: &Value,
    standard: &Value,
    artifacts: &Value,
    contracts: &Value,
    reviews: &Value,
    waivers: &Value,
    phase_nodes: &Value,
    model_publications: &Value,
) -> Value {
    let published_hashes: HashMap<String, String> = model_publications
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some((
                row.get("model_id")?.as_str()?.to_ascii_lowercase(),
                row.get("content_hash")?.as_str()?.to_owned(),
            ))
        })
        .collect();
    let standard_rows: Vec<GateArtifactType> = standard
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some(GateArtifactType {
                key: row.get("key")?.as_str()?.to_owned(),
                phase_code: row.get("phase_code")?.as_str()?.to_owned(),
                plateau: row.get("plateau")?.as_str()?.to_owned(),
                mandatory: row
                    .get("mandatory")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        })
        .collect();
    let type_keys: HashMap<String, String> = standard
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some((
                row.get("id")?.as_str()?.to_owned(),
                row.get("key")?.as_str()?.to_owned(),
            ))
        })
        .collect();
    let artifacts_rows: Vec<GateArtifact> = artifacts
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some(GateArtifact {
                id: row.get("id")?.as_str()?.to_owned(),
                project_id: row
                    .get("project_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                phase_code: row.get("phase_code")?.as_str()?.to_owned(),
                status: row
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                type_key: row
                    .get("artifact_type_id")
                    .and_then(Value::as_str)
                    .and_then(|id| type_keys.get(id).cloned()),
                meta: row.get("meta").cloned().unwrap_or(Value::Null),
                supersedes_id: row
                    .get("supersedes_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                superseded_by_id: row
                    .get("superseded_by_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                created_at: gate_timestamp(row.get("created_at")),
                entries: row
                    .get("entries")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(|entry| {
                                Some(GateArtifactEntry {
                                    axis_a: entry.get("axis_a")?.as_str()?.to_owned(),
                                    axis_b: entry
                                        .get("axis_b")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    value: entry.get("value").cloned().unwrap_or(Value::Null),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            })
        })
        .collect();
    let contracts_rows: Vec<GateContract> = contracts
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some(GateContract {
                id: row.get("id")?.as_str()?.to_owned(),
                project_id: row.get("project_id")?.as_str()?.to_owned(),
                kind: row.get("kind")?.as_str()?.to_owned(),
                phase_code: row.get("phase_code")?.as_str()?.to_owned(),
                status: row.get("status")?.as_str()?.to_owned(),
                approved_at: gate_timestamp(row.get("approved_at")),
                created_at: gate_timestamp(row.get("created_at")),
            })
        })
        .collect();
    let reviews_rows: Vec<GateReview> = reviews
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some(GateReview {
                id: row.get("id")?.as_str()?.to_owned(),
                project_id: row.get("project_id")?.as_str()?.to_owned(),
                contract_id: row.get("contract_id")?.as_str()?.to_owned(),
                level: row.get("level")?.as_str()?.to_owned(),
                has_outcome: row.get("outcome").is_some_and(|outcome| !outcome.is_null()),
                reviewed_at: gate_timestamp(row.get("reviewed_at")),
            })
        })
        .collect();
    let waiver_rows: Vec<GateWaiver> = waivers
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            Some(GateWaiver {
                review_id: row.get("review_id")?.as_str()?.to_owned(),
                // The query renders a soon-to-expire unexpired waiver as `expiring`; both
                // `active` and `expiring` are unexpired, matching advance_phase_tx's
                // `status = 'active' AND reassessment_at > now()`.
                active: matches!(
                    row.get("status").and_then(Value::as_str),
                    Some("active") | Some("expiring")
                ),
            })
        })
        .collect();
    // The same tie-break as `ADOPTED_PROFILE_ORDER` in `architecture.rs`:
    // adopted_at DESC NULLS LAST, version DESC, id DESC. Multiple adopted profiles are allowed;
    // callers name one with profile_key, and without a key the newest adopted profile governs.
    let profile = profiles
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|row| row.get("status").and_then(Value::as_str) == Some("adopted"))
        .max_by(|left, right| {
            let key = |row: &Value| {
                adopted_profile_rank(
                    gate_timestamp(row.get("adopted_at")),
                    row.get("version").and_then(Value::as_i64).unwrap_or(0),
                    row.get("id").and_then(Value::as_str).unwrap_or_default(),
                )
            };
            key(left).cmp(&key(right))
        })
        .map(|row| GateProfile {
            artifact_requirements: row
                .get("artifact_requirements")
                .cloned()
                .unwrap_or_else(|| json!({})),
            contract_kinds: row
                .get("contract_kinds")
                .cloned()
                .unwrap_or_else(|| json!({})),
        });
    let mut phase_node_by_key: HashMap<(String, String), &Value> = HashMap::new();
    let mut projects_with_nodes: HashSet<&str> = HashSet::new();
    for node in phase_nodes
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let Some(project) = node.get("project_id").and_then(Value::as_str) else {
            continue;
        };
        projects_with_nodes.insert(project);
        let phase_code = node
            .get("phase_code")
            .and_then(Value::as_str)
            .map(|code| code.trim().to_ascii_lowercase())
            .filter(|code| vocab::is_phase(code))
            .or_else(|| {
                let title = node.get("title").and_then(Value::as_str)?;
                let lower = title.trim().to_ascii_lowercase();
                let code = lower.strip_prefix("phase ")?.trim().to_owned();
                vocab::is_phase(&code).then_some(code)
            });
        if let Some(code) = phase_code {
            phase_node_by_key
                .entry((project.to_owned(), code))
                .or_insert(node);
        }
    }
    let mut contract_by_phase: HashMap<(String, String), &Value> = HashMap::new();
    // The Phase-G gate reads the project's live DELIVERY contract, whichever phase that contract
    // names (`live_delivery_contract_tx`; the live rows name `f`). Keying the review by the
    // contract's own phase_code left every G/H cell unevidenced (conveyor#1575).
    let mut delivery_contract_by_project: HashMap<&str, &Value> = HashMap::new();
    let mut projects_with_contracts: HashSet<&str> = HashSet::new();
    for contract in contracts.as_array().map(Vec::as_slice).unwrap_or_default() {
        let (Some(project), Some(phase)) = (
            contract.get("project_id").and_then(Value::as_str),
            contract.get("phase_code").and_then(Value::as_str),
        ) else {
            continue;
        };
        projects_with_contracts.insert(project);
        if contract.get("status").and_then(Value::as_str) != Some("live") {
            continue;
        }
        if contract.get("kind").and_then(Value::as_str) == Some("delivery_contract") {
            let replace = delivery_contract_by_project
                .get(project)
                .is_none_or(|current| delivery_contract_is_later(contract, current));
            if replace {
                delivery_contract_by_project.insert(project, contract);
            }
        }
        let key = (project.to_owned(), phase.to_owned());
        let replace = contract_by_phase
            .get(&key)
            .is_none_or(|current| row_is_later(contract, current, "created_at"));
        if replace {
            contract_by_phase.insert(key, contract);
        }
    }
    let mut review_by_contract: HashMap<&str, &Value> = HashMap::new();
    for review in reviews.as_array().map(Vec::as_slice).unwrap_or_default() {
        let Some(contract_id) = review.get("contract_id").and_then(Value::as_str) else {
            continue;
        };
        let replace = review_by_contract
            .get(contract_id)
            .is_none_or(|current| row_is_later(review, current, "reviewed_at"));
        if replace {
            review_by_contract.insert(contract_id, review);
        }
    }
    let mut entries: Vec<(&str, Value)> = Vec::new();
    for project in projects.as_array().map(Vec::as_slice).unwrap_or_default() {
        let Some(key) = project.get("key").and_then(Value::as_str) else {
            continue;
        };
        let Some(id) = project.get("id").and_then(Value::as_str) else {
            continue;
        };
        let declared_phase = project
            .get("meta")
            .and_then(|meta| meta.get("adm_phase"))
            .and_then(Value::as_str)
            .map(|phase| phase.trim().to_ascii_lowercase())
            .filter(|phase| !phase.is_empty());
        let has_contract = projects_with_contracts.contains(id);
        let has_nodes = projects_with_nodes.contains(id);
        if declared_phase.is_none() && !has_contract && !has_nodes {
            continue;
        }
        let mut order: Vec<&str> = Vec::new();
        if declared_phase.as_deref() == Some("preliminary")
            || phase_node_by_key.contains_key(&(id.to_owned(), "preliminary".to_owned()))
        {
            order.push("preliminary");
        }
        order.extend(["a", "b", "c", "d", "e", "f", "g", "h"]);
        let node_statuses: Vec<(String, String)> = phase_node_by_key
            .iter()
            .filter(|((project, _), _)| project.as_str() == id)
            .map(|((_, phase), node)| {
                (
                    phase.clone(),
                    node.get("status")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                )
            })
            .collect();
        let mut phases: Vec<Value> = Vec::new();
        let mut next_required = Value::Null;
        for phase in order {
            let phase_key = (id.to_owned(), phase.to_owned());
            let node = phase_node_by_key.get(&phase_key).copied();
            let gate_result = evaluate_phase_gate(
                phase,
                id,
                profile.as_ref(),
                &standard_rows,
                &artifacts_rows,
                &contracts_rows,
                &reviews_rows,
                &waiver_rows,
            );
            // The ONE Preliminary principles rule (shared with advance_phase_tx) runs over the
            // same artefact rows and entries, so the snapshot cell and the advance agree.
            let gate_result = if phase == "preliminary" {
                match preliminary_principles_check(id, &artifacts_rows) {
                    Ok(()) => gate_result,
                    Err(refusal) => Err(refusal),
                }
            } else {
                gate_result
            };
            let node_present = node.is_some();
            let node_accepted = node.is_some_and(|node| {
                node.get("status")
                    .and_then(Value::as_str)
                    .is_some_and(|status| !phase_node_status_blocks(status))
            });
            let earlier_blocked = earlier_unaccepted_phase(phase, &node_statuses).is_some();
            // An earlier non-accepted node blocks even when this phase's own node row is
            // absent (legacy/partial node sets); the zero-node baseline stays unblocked because
            // earlier_unaccepted_phase is false when no nodes exist.
            let node_blocks = earlier_blocked || (node_present && !node_accepted);
            // PGST (#3338): the snapshot cell and `architecture.phases_advance` agree on a
            // model-bound stale mandatory artefact.
            let stale_refusal = match &gate_result {
                Ok(satisfied) => stale_bound_artifact_refusal(
                    &satisfied.artifact_ids,
                    &artifacts_rows,
                    &published_hashes,
                ),
                Err(_) => None,
            };
            let evidenced = gate_result.is_ok() && stale_refusal.is_none() && !node_blocks;
            let refusal = match &gate_result {
                Err(refusal) => Some((refusal.code().to_owned(), refusal.detail())),
                Ok(_) if stale_refusal.is_some() => stale_refusal,
                Ok(_) if node_present && !node_accepted => Some((
                    "architecture_phase_not_accepted".to_owned(),
                    format!(
                        "the phase node is {}",
                        node.and_then(|node| node.get("status"))
                            .and_then(Value::as_str)
                            .unwrap_or("not accepted")
                    ),
                )),
                Ok(_) if earlier_blocked => Some((
                    "architecture_phase_out_of_order".to_owned(),
                    "an earlier phase node is not accepted".to_owned(),
                )),
                Ok(_) => None,
            };
            if !evidenced && next_required.is_null() {
                next_required = Value::String(phase.to_owned());
            }
            // G and H are gated by the live delivery contract and its review; A–F by the
            // contract the phase itself names.
            let contract = if phase == "g" || phase == "h" {
                delivery_contract_by_project.get(id).copied()
            } else {
                contract_by_phase.get(&phase_key).copied()
            };
            let compliance = contract
                .and_then(|contract| contract.get("id").and_then(Value::as_str))
                .and_then(|contract_id| review_by_contract.get(contract_id))
                .map(|review| {
                    json!({
                        "outcome": review.get("outcome").cloned().unwrap_or(Value::Null),
                        "reviewed_at": review.get("reviewed_at").cloned().unwrap_or(Value::Null),
                    })
                });
            let node_json = node
                .map(|node| {
                    json!({
                        "id": node.get("id").cloned().unwrap_or(Value::Null),
                        "status": node.get("status").cloned().unwrap_or(Value::Null),
                        "evidence": node.get("evidence").cloned().unwrap_or(Value::Null),
                    })
                })
                .unwrap_or(Value::Null);
            let (refusal_code, refusal_detail) = match refusal {
                Some((code, detail)) => (Value::String(code), Value::String(detail)),
                None => (Value::Null, Value::Null),
            };
            phases.push(json!({
                "phase": phase,
                "state": if evidenced { "evidenced" } else { "not-evidenced" },
                "contract": contract
                    .map(|contract| json!({
                        "id": contract.get("id").cloned().unwrap_or(Value::Null),
                        "kind": contract.get("kind").cloned().unwrap_or(Value::Null),
                        "status": contract.get("status").cloned().unwrap_or(Value::Null),
                    }))
                    .unwrap_or(Value::Null),
                "compliance": compliance.unwrap_or(Value::Null),
                "node": node_json,
                "refusal": refusal_code,
                "refusal_detail": refusal_detail,
            }));
        }
        let declared = declared_phase
            .as_deref()
            .map(|phase| {
                json!({
                    "adm_phase": phase,
                    "programme_stage": project
                        .get("programme_stage")
                        .cloned()
                        .unwrap_or(Value::Null),
                })
            })
            .unwrap_or(Value::Null);
        entries.push((
            key,
            json!({
                "project": key,
                "declared": declared,
                "phases": phases,
                "next_required": next_required,
            }),
        ));
    }
    entries.sort_by(|left, right| left.0.cmp(right.0));
    Value::Array(entries.into_iter().map(|(_, entry)| entry).collect())
}

/// The `id`s of the rows whose `key` field satisfies `keep`.
///
/// The snapshot's sections are `jsonb_agg` arrays of row objects, so the scope filter is a set
/// operation over the rendered values rather than a second `WHERE` on every query: the ids a
/// section carries are already the ids the dependent sections name.
fn ids_where(value: &Value, key: &str, keep: impl Fn(&Value) -> bool) -> HashSet<String> {
    value
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get(key).is_some_and(&keep))
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// The `id`s of the rows that satisfy a whole-row predicate — for a boundary that reads more than
/// one field (`programme_id`, `status`, `board_count`, `card_count`).
fn ids_where_row(value: &Value, keep: impl Fn(&Value) -> bool) -> HashSet<String> {
    value
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter(|row| keep(row))
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Keep only the rows whose `key` field names one of `ids`.
fn retain_ids(value: &mut Value, key: &str, ids: &HashSet<String>) {
    if let Some(rows) = value.as_array_mut() {
        rows.retain(|row| {
            row.get(key)
                .and_then(Value::as_str)
                .is_some_and(|id| ids.contains(id))
        });
    }
}

/// The approval gates whose `meta` the public pack may carry (#4599). `meta` is free-form: it can
/// hold a requester's description and an action's whole input. A gate not named here publishes
/// its state and decisions, never its metadata.
const PUBLIC_APPROVAL_GATES: &str = include_str!("public_approval_gates.txt");

/// The publication rule the pack stamps on every row file. `scripts/ci/check-public-pack.py`
/// refuses a stored pack without it, so a file written before the rule cannot be published again.
pub const PUBLIC_PROJECTION: &str = "public-projection/v1";

/// Replace every card the pack may not describe with a structural row, and return their ids.
/// [`crate::public_rows::scope_tx`] decides.
///
/// A withheld row carries ids and `archived_at` only. It stays in the section because the card
/// counts, the derived progress and the open-card close check read the rows, not the names. Its
/// `card_type_id` stays only when the type is reviewed: the close check excludes start cards and
/// the progress reads delivery cards by it. A type nobody reviewed is not named.
fn withhold_cards(cards: &mut Value, card_types: &Value, scope: &PublicScope) -> HashSet<String> {
    let public_types: HashSet<String> = ids_where(card_types, "code", |code| {
        code.as_str()
            .is_some_and(|code| listed(PUBLIC_CARD_TYPES, code))
    });
    let withheld = ids_where(cards, "id", |id| {
        !id.as_str()
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
            .is_some_and(|id| scope.describes_card(id))
    });
    let field = |row: &Value, key: &str| row.get(key).and_then(Value::as_str).map(str::to_owned);
    for row in cards.as_array_mut().into_iter().flatten() {
        if field(row, "id").is_some_and(|id| withheld.contains(&id)) {
            let kept = |key: &str| row.get(key).cloned().unwrap_or(Value::Null);
            let card_type = field(row, "card_type_id").filter(|id| public_types.contains(id));
            let structural = json!({
                "id": kept("id"),
                "board_id": kept("board_id"),
                "list_id": kept("list_id"),
                "card_type_id": card_type,
                "parent_card_id": kept("parent_card_id"),
                "archived_at": kept("archived_at"),
                "name": Value::Null,
                "task_lists": Vec::<Value>::new(),
                "withheld": true,
            });
            *row = structural;
        } else if row["interrupted_card_id"].is_null()
            && let Some(object) = row.as_object_mut()
        {
            object.remove("interrupted_card_id");
        }
    }
    withheld
}

/// Empty the free-form `meta` of every approval the pack may not describe, and return their ids:
/// one at a gate outside [`PUBLIC_APPROVAL_GATES`], one [`withhold_tied`] withheld, and one whose
/// card or project the pack does not describe. A `cards.*` gate describes its target by
/// title and often names the card in `meta` only, so it is published only when the row names a
/// card the pack does describe.
fn withhold_approval_meta(
    approvals: &mut Value,
    public_cards: &HashSet<String>,
    bound_projects: &HashSet<String>,
) -> HashSet<String> {
    let mut withheld = HashSet::new();
    for row in approvals.as_array_mut().into_iter().flatten() {
        let gate = row.get("gate").and_then(Value::as_str).unwrap_or_default();
        let known = |key: &str, ids: &HashSet<String>| {
            row.get(key)
                .and_then(Value::as_str)
                .is_none_or(|id| ids.contains(id))
        };
        let public = listed(PUBLIC_APPROVAL_GATES, gate)
            && known("card_id", public_cards)
            && known("project_id", bound_projects)
            && row["withheld"] != true
            && (!gate.starts_with("cards.") || names_any(row, public_cards));
        if !public {
            if let Some(id) = row.get("id").and_then(Value::as_str) {
                withheld.insert(id.to_owned());
            }
            row["meta"] = json!({});
        }
    }
    withheld
}

/// The word that stands for a person who is not a member of the tenant.
/// `check-public-pack.py` and the closure's `reviewer` hold the same word.
const NON_MEMBER: &str = "non-member";

/// Replace the name in `row[name]` with [`NON_MEMBER`] unless `row[id]` is a member. A row that
/// names nobody is left as it is.
fn name_members_only(rows: &mut Value, id: &str, name: &str, members: &HashSet<String>) {
    for row in rows.as_array_mut().into_iter().flatten() {
        if row[name].is_string() && !in_ids(row, id, members) {
            row[name] = Value::String(NON_MEMBER.to_owned());
        }
    }
}

/// The ids that decide which authored rows the pack may carry (#4599).
#[derive(Default)]
struct Tied {
    /// Withheld work: customer projects and records, cards, runs, plan nodes, documents, and every
    /// row that names one of them.
    private: HashSet<String>,
    /// Rows of a project that holds leads without a link to its plan, and rows that hang from one.
    unlinked: HashSet<String>,
    /// The plan of the projects that hold leads, and what is linked to it.
    linked: HashSet<String>,
    /// The programme projects that hold leads.
    lead_projects: HashSet<String>,
}

/// Remove the rows of the given projects, and record their ids.
fn drop_rows_of(rows: &mut Value, projects: &HashSet<String>, removed: &mut HashSet<String>) {
    let of_project = |row: &Value| in_ids(row, "project_id", projects);
    removed.extend(ids_where_row(rows, of_project));
    if let Some(rows) = rows.as_array_mut() {
        rows.retain(|row| !of_project(row));
    }
}

/// Why a row carries no text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// It names withheld work.
    Private,
    /// It belongs beside leads and has no link to the plan.
    Unlinked,
}

impl Verdict {
    /// `check-public-pack.py` reads the marks: it applies the same rule to the stored rows.
    fn mark(self, row: &mut Value) {
        row["withheld"] = Value::Bool(true);
        if self == Verdict::Unlinked {
            row["unlinked"] = Value::Bool(true);
        }
    }
}

impl Tied {
    /// Whether the row must be without text, and why.
    fn verdict(&self, row: &Value) -> Option<Verdict> {
        self.verdict_beside(row, in_ids(row, "project_id", &self.lead_projects))
    }

    fn verdict_beside(&self, row: &Value, beside_leads: bool) -> Option<Verdict> {
        if names_any(row, &self.private) {
            Some(Verdict::Private)
        } else if (beside_leads || names_any(row, &self.unlinked)) && !names_any(row, &self.linked)
        {
            Some(Verdict::Unlinked)
        } else {
            None
        }
    }
}

/// Withhold every row that has a [`Verdict`], and record its id so that the rows naming it follow.
/// Answers whether there was one.
fn withhold_tied(rows: &mut Value, tied: &mut Tied) -> bool {
    let mut changed = false;
    for row in rows.as_array_mut().into_iter().flatten() {
        if row["withheld"] == true {
            continue;
        }
        let Some(verdict) = tied.verdict(row) else {
            continue;
        };
        withhold_row(row);
        verdict.mark(row);
        let ids = match verdict {
            Verdict::Private => &mut tied.private,
            Verdict::Unlinked => &mut tied.unlinked,
        };
        if let Some(id) = row["id"].as_str() {
            ids.insert(id.to_owned());
        }
        changed = true;
    }
    changed
}

/// Withhold the copied rows inside a baseline's snapshot as [`withhold_tied`] withholds the rows
/// themselves. A copy whose row is gone cannot be looked up, so in a baseline of a project that
/// holds leads each copy needs its own link; the copied plan is the plan.
fn withhold_copies(value: &mut Value, tied: &Tied, beside_leads: bool) {
    match value {
        Value::Array(items) => {
            for item in items.iter_mut().filter(|item| item.is_object()) {
                if let Some(verdict) = tied.verdict_beside(item, beside_leads) {
                    withhold_row(item);
                    verdict.mark(item);
                }
            }
            items.retain(|item| !item.is_string() || !tells_of(item, tied));
        }
        Value::Object(fields) => {
            for (key, field) in fields.iter_mut() {
                if tells_of(field, tied) && field.is_string() {
                    *field = Value::Null;
                } else {
                    withhold_copies(field, tied, beside_leads && key != "wbs");
                }
            }
        }
        _ => {}
    }
}

/// Remove from a project's row what names withheld work: a string, or one entry of an object or
/// list. The row itself is public.
fn withhold_mentions(row: &mut Value, tied: &Tied) {
    for (key, field) in row.as_object_mut().into_iter().flatten() {
        if key == "id" {
            continue;
        }
        match field {
            Value::Object(entries) => entries.retain(|_, entry| !names_withheld(entry, tied)),
            Value::Array(entries) => entries.retain(|entry| !names_withheld(entry, tied)),
            _ if names_withheld(field, tied) => *field = Value::Null,
            _ => {}
        }
    }
}

fn names_withheld(value: &Value, tied: &Tied) -> bool {
    names_any(value, &tied.private) || names_any(value, &tied.unlinked)
}

/// Whether the value names withheld work and is more than the bare id.
fn tells_of(value: &Value, tied: &Tied) -> bool {
    !is_bare_id(value) && names_withheld(value, tied)
}

fn is_bare_id(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| text.len() == 36 && uuid::Uuid::parse_str(text).is_ok())
}

/// Withhold every plan node whose card the pack does not describe, every node that names one of
/// the `private` ids, and every node below one, and return their ids.
fn withhold_plan_nodes(
    nodes: &mut Value,
    public_cards: &HashSet<String>,
    private: &HashSet<String>,
) -> HashSet<String> {
    let mut withheld = ids_where_row(nodes, |row| {
        (row["card_id"].is_string() && !in_ids(row, "card_id", public_cards))
            || names_any(row, private)
    });
    // Each pass can only add ids, so the loop ends after at most one pass per node.
    loop {
        let below = ids_where_row(nodes, |row| in_ids(row, "parent_id", &withheld));
        let before = withheld.len();
        withheld.extend(below);
        if withheld.len() == before {
            break;
        }
    }
    for row in nodes.as_array_mut().into_iter().flatten() {
        if in_ids(row, "id", &withheld) {
            withhold_row(row);
            row["withheld"] = Value::Bool(true);
        }
    }
    withheld
}

/// Empty every field of a row except ids, dates, states and numbers. The row stays, so the counts
/// hold. `check-public-pack.py` holds the same list of kept fields.
fn withhold_row(row: &mut Value) {
    for (key, value) in row.as_object_mut().into_iter().flatten() {
        let kept = matches!(
            key.as_str(),
            "id" | "status" | "state" | "decision" | "kind" | "severity" | "phase_code"
        ) || key.ends_with("_id")
            || key.ends_with("_at")
            || is_bare_id(value);
        match value {
            _ if kept => {}
            Value::String(_) => *value = Value::Null,
            Value::Array(items) => items.clear(),
            Value::Object(inner) => inner.clear(),
            _ => {}
        }
    }
}

/// Whether `row[key]` is one of `ids`.
fn in_ids(row: &Value, key: &str, ids: &HashSet<String>) -> bool {
    row.get(key)
        .and_then(Value::as_str)
        .is_some_and(|id| ids.contains(id))
}

/// Whether any string or object key inside `value`, at any depth, holds one of `ids`.
fn names_any(value: &Value, ids: &HashSet<String>) -> bool {
    let text_names = |text: &str| {
        !ids.is_empty()
            && crate::public_rows::ids_in(text).any(|id| {
                let mut buffer = uuid::Uuid::encode_buffer();
                ids.contains(&*id.hyphenated().encode_lower(&mut buffer))
            })
    };
    match value {
        Value::String(text) => text_names(text),
        Value::Array(items) => items.iter().any(|item| names_any(item, ids)),
        Value::Object(fields) => fields
            .iter()
            .any(|(key, item)| text_names(key) || names_any(item, ids)),
        _ => false,
    }
}

/// Set `field` to a neutral value on the rows whose `key` names one of `ids`.
fn blank_where(
    value: &mut Value,
    key: &str,
    ids: &HashSet<String>,
    field: &str,
    neutral: impl Fn() -> Value,
) {
    for row in value.as_array_mut().into_iter().flatten() {
        if row
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|id| ids.contains(id))
        {
            row[field] = neutral();
        }
    }
}

/// Attach each card's work-package spec to the public `work.cards` payload (#1191).
///
/// The shape mirrors `cards.spec_get`: the story clauses, the authored `feature`, the INVEST
/// `dor`, the parsed scenarios (each with its stable key and its `@verify` id) and one derived
/// DoD row per scenario. The parsed form and the DoD are the one projection the application
/// uses — `conveyor_domain::work_package_spec::validate` and this crate's `verified_dod_tx`
/// over the approved `card_done` evidence — never a second parser. A stored spec the domain
/// validator refuses is omitted, not republished raw: the write path already refuses it, so an
/// invalid row is a defect to fix rather than a payload to guess at.
async fn attach_work_package_specs(
    conn: &mut PgConnection,
    tenant: TenantId,
    cards: &mut Value,
) -> Result<(), sqlx::Error> {
    let Some(card_rows) = cards.as_array_mut() else {
        return Ok(());
    };
    let specs = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.card_id), '[]'::jsonb) FROM (
             SELECT card_id, story_persona, story_action, story_benefit, feature, dor, version
               FROM work_package_spec WHERE tenant_id = $1
         ) t",
        tenant.as_uuid(),
    )
    .await?;
    let Some(specs) = specs.as_array() else {
        return Ok(());
    };
    if specs.is_empty() {
        return Ok(());
    }
    let mut by_card: HashMap<uuid::Uuid, Value> = HashMap::new();
    for spec in specs {
        let Some(card_id) = spec
            .get("card_id")
            .and_then(Value::as_str)
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        else {
            continue;
        };
        let input = conveyor_domain::work_package_spec::WorkPackageSpecIn {
            story_persona: text(spec, "story_persona"),
            story_action: text(spec, "story_action"),
            story_benefit: text(spec, "story_benefit"),
            feature: text(spec, "feature"),
            dor: spec.get("dor").cloned().unwrap_or(Value::Null),
        };
        let scenarios = match conveyor_domain::work_package_spec::validate(&input) {
            Ok(scenarios) => scenarios,
            Err(error) => {
                tracing::warn!(
                    card = %card_id,
                    %error,
                    "the public snapshot omits a stored work-package spec the validator refuses"
                );
                continue;
            }
        };
        let meta =
            crate::approval::approved_card_gate_meta_tx(&mut *conn, tenant, card_id, "card_done")
                .await?;
        let source = meta
            .as_ref()
            .and_then(|meta| meta.get("evidence_source"))
            .and_then(Value::as_str);
        let evidence: Vec<Value> = meta
            .as_ref()
            .and_then(|meta| meta.get("evidence"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let dod = crate::work_package_spec::verified_dod_tx(
            &mut *conn, tenant, card_id, &scenarios, &evidence,
        )
        .await?;
        // The served row states how its evidence was obtained (`executed` from a run,
        // `asserted` by a person), exactly as the action's `DodRowOut.source` does; only a
        // verified row has evidence to source. P4 reads this record.
        let mut dod = json!(dod);
        if let Some(source) = source {
            for row in dod.as_array_mut().into_iter().flatten() {
                if row.get("verified").and_then(Value::as_bool) == Some(true)
                    && let Some(object) = row.as_object_mut()
                {
                    object.insert("source".to_owned(), Value::String(source.to_owned()));
                }
            }
        }
        let published = json!({
            "story": {
                "persona": input.story_persona,
                "action": input.story_action,
                "benefit": input.story_benefit,
            },
            "feature": input.feature,
            "dor": input.dor,
            "scenarios": scenarios,
            "dod": dod,
            "version": spec.get("version").cloned().unwrap_or(Value::Null),
        });
        by_card.insert(card_id, published);
    }
    for card in card_rows {
        let Some(card_id) = card
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        else {
            continue;
        };
        if let Some(spec) = by_card.remove(&card_id) {
            card["spec"] = spec;
        }
    }
    Ok(())
}

/// Attach each card's checklists (#1927), from the existing `task_list`/`task` rows.
///
/// One query over the tenant's checklists, grouped by card: every card carries `task_lists`
/// (empty when it has none), each list carries `id`/`name`/`position` and its tasks in
/// `(position, id)` order with their `done` state. The projection selects only the fields the
/// record and the board render — never the whole row — and never invents a task.
async fn attach_card_tasks(
    conn: &mut PgConnection,
    tenant: TenantId,
    cards: &mut Value,
) -> Result<(), sqlx::Error> {
    let by_card = rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_object_agg(t.card_id::text, t.task_lists), '{}'::jsonb) FROM (
             SELECT tl.card_id,
                    jsonb_agg(
                        jsonb_build_object(
                            'id', tl.id,
                            'name', tl.name,
                            'position', tl.position,
                            'hide_completed', tl.hide_completed,
                            'show_on_front', tl.show_on_front,
                            'tasks', COALESCE(
                                (SELECT jsonb_agg(
                                            jsonb_build_object(
                                                'id', t.id,
                                                'name', t.name,
                                                'done', t.done,
                                                'position', t.position
                                            )
                                            ORDER BY t.position, t.id
                                        )
                                   FROM task t
                                  WHERE t.task_list_id = tl.id
                                    AND t.tenant_id = tl.tenant_id),
                                '[]'::jsonb
                            )
                        )
                        ORDER BY tl.position, tl.id
                    ) AS task_lists
               FROM task_list tl
              WHERE tl.tenant_id = $1
              GROUP BY tl.card_id
         ) t",
        tenant.as_uuid(),
    )
    .await?;
    let Some(card_rows) = cards.as_array_mut() else {
        return Ok(());
    };
    for card in card_rows {
        let lists = card
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| by_card.get(id))
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        card["task_lists"] = lists;
    }
    Ok(())
}

/// One stored text column, as a string; a missing or null column is empty, never a guess.
fn text(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// One `jsonb_agg` query: a single jsonb value, bound to the tenant.
async fn rows(
    conn: &mut PgConnection,
    sql: &'static str,
    tenant_id: uuid::Uuid,
) -> Result<Value, sqlx::Error> {
    sqlx::query_scalar::<_, Value>(sql)
        .bind(tenant_id)
        .fetch_one(&mut *conn)
        .await
}
