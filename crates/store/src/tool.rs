#![forbid(unsafe_code)]
//! The tool platform's rows (SPEC_V2 §11.8; issue #76, T13).
//!
//! What lives here and nothing else:
//!
//! * **resolution** — given a run and the canonical name `<toolkit>.<operation>`, find the one
//!   published tool version the run's binding pins, with the binding's effect ceiling and
//!   credential alias. A missing binding, toolkit, tool or version is `None`: the broker turns
//!   that into a typed `409 tool_not_ready` before any network call (§11.3 step 1).
//! * **the ledger** — one append-only `tool_call` row per call that reached a resolved tool. The
//!   row is written by the broker on the pool, after the handler transaction, so a rolled-back
//!   call still leaves its record.
//!
//! A run-scoped grant (one run) is more specific than a job-binding grant, so it wins when both
//! exist. The ceiling is data copied from the binding row; the broker compares ranks and never
//! infers an effect from an HTTP method.

use conveyor_domain::TenantId;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a tool row could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum ToolStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The run context a broker call is resolved against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunToolContext {
    /// The run the call belongs to (and the ledger's `run_id`).
    pub run_id: Uuid,
    /// The step, when the caller named one that belongs to this run.
    pub run_step_id: Option<Uuid>,
    /// The card, copied from the run for the ledger's convenience.
    pub card_id: Option<Uuid>,
    /// The durable binding this run pins, if any.
    pub job_binding_id: Option<Uuid>,
    /// The agent this run executes, if any — the third grant target (0138).
    pub capability_agent_id: Option<Uuid>,
}

/// One published tool version, resolved through a binding.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedTool {
    /// The `tool` row's id — the ledger's pin to this exact version.
    pub tool_id: Uuid,
    /// The toolkit version row the binding pins.
    pub toolkit_id: Uuid,
    /// The grant that made this tool callable (T15: the ledger names it).
    pub binding_id: Uuid,
    /// The toolkit's key (`coding`).
    pub toolkit_key: String,
    /// The toolkit's semantic version (not the row lock).
    pub toolkit_version: i64,
    /// The operation key inside the toolkit (`jobs.create`).
    pub tool_key: String,
    /// The closed schema the broker validates against before the destination call.
    pub input_schema: Value,
    /// The effect class stored as data on the tool version.
    pub effect: String,
    /// The tool version's idempotency policy (§11.3): required | optional | forbidden.
    pub idempotency: String,
    /// The tool's own timeout, in seconds.
    pub timeout_secs: i32,
    /// The result fields the broker redacts.
    pub redact: Value,
    /// The declared external action that dispatches the destination call.
    pub handler_action: String,
    /// The write verification declaration (§11.3); `{}` on a non-writing tool.
    pub verify: Value,
    /// The declared scope echo `{sent_field, echo_pointer, required}` (P7, #2359), or `null` when
    /// the tool declares none and the broker does not check the answer's scope.
    pub scope_echo: Value,
    /// The registered source an authored/BYO tool dispatches to (T15), when it has one.
    pub source_id: Option<Uuid>,
    /// `{kind, method, path}` or `{kind, mcp_tool}` for a registered source; `{}` otherwise.
    pub destination: Value,
    /// The binding's ceiling — it narrows the tool's effect and never raises it.
    pub effect_ceiling: String,
    /// The sealed credential alias the broker resolves (never shown to a job).
    pub credential_alias: Option<String>,
    /// The toolkit's auth adapter (`bearer | none | sealed-profile`). The broker refuses a
    /// binding with no `credential_alias` against a toolkit whose adapter is not `none`.
    pub auth_adapter: String,
    /// The binding's own `meta.namespace`, when it declares one (T7, #958).
    ///
    /// A cluster-destination toolkit (`ops`) binds one namespace per grant; the broker takes the
    /// namespace from here and overwrites the caller's copy after refusing a mismatch. Absent on
    /// every other toolkit and on a grant that never declared one.
    pub namespace: Option<String>,
}

/// Read the run a broker call is made for.
///
/// Returns `None` for a run outside the tenant or an unknown id; the broker refuses both with the
/// same `409 tool_not_ready` so an id probe cannot distinguish them.
pub async fn run_context(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<RunToolContext>, ToolStoreError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        card_id: Option<Uuid>,
        job_binding_id: Option<Uuid>,
        capability_agent_id: Option<Uuid>,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT id, card_id, job_binding_id, capability_agent_id \
           FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|row| RunToolContext {
        run_id: row.id,
        run_step_id: None,
        card_id: row.card_id,
        job_binding_id: row.job_binding_id,
        capability_agent_id: row.capability_agent_id,
    }))
}

/// Whether a step belongs to the run it is being recorded against.
pub async fn step_belongs_to_run(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    step_id: Uuid,
) -> Result<bool, ToolStoreError> {
    let found: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND id = $3")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .bind(step_id)
            .fetch_optional(conn)
            .await?;
    Ok(found.is_some())
}

const RESOLVED_COLUMNS: &str = "t.id AS tool_id, k.id AS toolkit_id, b.id AS binding_id, \
     k.key AS toolkit_key, k.toolkit_version, t.key AS tool_key, t.input_schema, t.effect, \
     t.idempotency, t.timeout_secs, t.redact, t.handler_action, t.verify, \
     COALESCE(t.scope_echo, 'null'::jsonb) AS scope_echo, t.source_id, \
     t.destination, b.effect_ceiling, b.credential_alias, k.auth_adapter, \
     b.meta->>'namespace' AS namespace";

#[derive(sqlx::FromRow)]
struct ResolvedRow {
    tool_id: Uuid,
    toolkit_id: Uuid,
    binding_id: Uuid,
    toolkit_key: String,
    toolkit_version: i64,
    tool_key: String,
    input_schema: Value,
    effect: String,
    idempotency: String,
    timeout_secs: i32,
    redact: Value,
    handler_action: String,
    verify: Value,
    scope_echo: Value,
    source_id: Option<Uuid>,
    destination: Value,
    effect_ceiling: String,
    credential_alias: Option<String>,
    auth_adapter: String,
    namespace: Option<String>,
}

impl From<ResolvedRow> for ResolvedTool {
    fn from(row: ResolvedRow) -> Self {
        Self {
            tool_id: row.tool_id,
            toolkit_id: row.toolkit_id,
            binding_id: row.binding_id,
            toolkit_key: row.toolkit_key,
            toolkit_version: row.toolkit_version,
            tool_key: row.tool_key,
            input_schema: row.input_schema,
            effect: row.effect,
            idempotency: row.idempotency,
            timeout_secs: row.timeout_secs,
            redact: row.redact,
            handler_action: row.handler_action,
            verify: row.verify,
            scope_echo: row.scope_echo,
            source_id: row.source_id,
            destination: row.destination,
            effect_ceiling: row.effect_ceiling,
            credential_alias: row.credential_alias,
            auth_adapter: row.auth_adapter,
            namespace: row.namespace,
        }
    }
}

/// Resolve a canonical tool name through the run's grants.
///
/// Only a **published** toolkit and a **published** tool resolve; a draft or retired version is
/// indistinguishable from a missing one, which is what makes retirement safe (§11.9). The grants
/// rank run-scoped first, then job-scoped, then agent-scoped: the most specific grant wins for the
/// same toolkit, and an agent grant is the durable default a project-kind run can always see.
pub async fn resolve(
    conn: &mut PgConnection,
    tenant: TenantId,
    run: &RunToolContext,
    toolkit_key: &str,
    tool_key: &str,
) -> Result<Option<ResolvedTool>, ToolStoreError> {
    let sql = format!(
        "SELECT {RESOLVED_COLUMNS}
           FROM tool_binding b
           JOIN toolkit k ON k.id = b.toolkit_id AND k.tenant_id = b.tenant_id
           JOIN tool t ON t.toolkit_id = k.id AND t.tenant_id = k.tenant_id
          WHERE b.tenant_id = $1
            AND b.enabled
            AND (b.run_id = $2
                 OR (b.job_binding_id IS NOT NULL AND b.job_binding_id = $3)
                 OR (b.capability_agent_id IS NOT NULL AND b.capability_agent_id = $4))
            AND k.key = $5
            AND k.status = 'published'
            AND t.key = $6
            AND t.status = 'published'
            AND (cardinality(b.tool_keys) = 0 OR t.key = ANY (b.tool_keys))
          ORDER BY (CASE WHEN b.run_id = $2 THEN 0
                         WHEN b.job_binding_id IS NOT NULL AND b.job_binding_id = $3 THEN 1
                         ELSE 2 END),
                   b.created_at DESC
          LIMIT 1"
    );
    let row: Option<ResolvedRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run.run_id)
        .bind(run.job_binding_id)
        .bind(run.capability_agent_id)
        .bind(toolkit_key)
        .bind(tool_key)
        .fetch_optional(conn)
        .await?;
    Ok(row.map(ResolvedTool::from))
}

/// Resolve every published tool the run's grants make callable.
///
/// This is the projection's source (SPEC_V2 §4.5: "the curated list of tools bound to this job,
/// with their closed schemas"). Unlike [`resolve`], it is not scoped to one canonical name; unlike
/// a per-toolkit read, it applies the same grant rule, so a run-scoped grant wins over a
/// job-binding grant for the same toolkit. The binding's ceiling travels with the row: the caller
/// filters ranks for the model's list, and the broker re-checks at call time.
pub async fn bound_tools(
    conn: &mut PgConnection,
    tenant: TenantId,
    run: &RunToolContext,
) -> Result<Vec<ResolvedTool>, ToolStoreError> {
    let sql = format!(
        "SELECT DISTINCT ON (k.key, t.key) {RESOLVED_COLUMNS}
           FROM tool_binding b
           JOIN toolkit k ON k.id = b.toolkit_id AND k.tenant_id = b.tenant_id
           JOIN tool t ON t.toolkit_id = k.id AND t.tenant_id = k.tenant_id
          WHERE b.tenant_id = $1
            AND b.enabled
            AND (b.run_id = $2
                 OR (b.job_binding_id IS NOT NULL AND b.job_binding_id = $3)
                 OR (b.capability_agent_id IS NOT NULL AND b.capability_agent_id = $4))
            AND k.status = 'published'
            AND t.status = 'published'
            AND (cardinality(b.tool_keys) = 0 OR t.key = ANY (b.tool_keys))
          ORDER BY k.key, t.key,
                   (CASE WHEN b.run_id = $2 THEN 0
                         WHEN b.job_binding_id IS NOT NULL AND b.job_binding_id = $3 THEN 1
                         ELSE 2 END),
                   b.created_at DESC"
    );
    let rows: Vec<ResolvedRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run.run_id)
        .bind(run.job_binding_id)
        .bind(run.capability_agent_id)
        .fetch_all(conn)
        .await?;
    Ok(rows.into_iter().map(ResolvedTool::from).collect())
}

/// One call to write into the ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewToolCall<'a> {
    /// The run, when the call belongs to one.
    pub run_id: Option<Uuid>,
    /// The step, when the call belongs to one.
    pub run_step_id: Option<Uuid>,
    /// The card, copied from the run.
    pub card_id: Option<Uuid>,
    /// The exact tool version row.
    pub tool_id: Uuid,
    /// The grant that authorised the call (T15: binding-scoped BYO discovery is auditable).
    pub binding_id: Option<Uuid>,
    /// The canonical name the caller used.
    pub tool_key: &'a str,
    /// The toolkit key.
    pub toolkit_key: &'a str,
    /// The pinned toolkit version.
    pub toolkit_version: i64,
    /// The SHA-256 of the validated input.
    pub input_hash: &'a str,
    /// `ok | precondition_failed | check_failed | pending | backend_error | refused`.
    pub status: &'a str,
    /// The destination's HTTP status, when it answered.
    pub http_status: Option<i32>,
    /// Wall-clock latency of the destination call.
    pub latency_ms: i32,
    /// Bytes sent.
    pub request_bytes: Option<i32>,
    /// Bytes received.
    pub response_bytes: Option<i32>,
    /// Metered cost, when the tool spends.
    pub cost: Option<Decimal>,
    /// A short class the caller can branch on.
    pub error_class: Option<&'a str>,
    /// The error text (already redacted).
    pub error_message: Option<&'a str>,
    /// The long-operation resume token, written only on a `pending` row (§11.3).
    pub resume_token: Option<&'a str>,
    /// The input a call refused before dispatch carried, after the tool's declared redaction and
    /// the broker's size cap; `None` on every row that reached its destination.
    pub input: Option<&'a Value>,
}

/// Append one ledger row and return its id.
///
/// The broker calls this on the pool, not inside the handler transaction: a failed call must
/// still leave its record (§11.3 step 7).
pub async fn insert_call(
    conn: &mut PgConnection,
    tenant: TenantId,
    call: &NewToolCall<'_>,
) -> Result<Uuid, ToolStoreError> {
    let id: (Uuid,) = sqlx::query_as(
        "INSERT INTO tool_call (tenant_id, run_id, run_step_id, card_id, tool_id, binding_id,
                                tool_key, toolkit_key, toolkit_version, input_hash, status,
                                http_status, latency_ms, request_bytes, response_bytes, cost,
                                error_class, error_message, resume_token, input)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17,
                 $18, $19, $20)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(call.run_id)
    .bind(call.run_step_id)
    .bind(call.card_id)
    .bind(call.tool_id)
    .bind(call.binding_id)
    .bind(call.tool_key)
    .bind(call.toolkit_key)
    .bind(call.toolkit_version)
    .bind(call.input_hash)
    .bind(call.status)
    .bind(call.http_status)
    .bind(call.latency_ms)
    .bind(call.request_bytes)
    .bind(call.response_bytes)
    .bind(call.cost)
    .bind(call.error_class)
    .bind(call.error_message)
    .bind(call.resume_token)
    .bind(call.input)
    .fetch_one(&mut *conn)
    .await?;
    // #2443 P1: meter the tool call in the same transaction. The unit's own id is the subject, so
    // the `usage_event_unit_key` constraint makes a replay a no-op.
    crate::usage::record_usage_tx(
        &mut *conn,
        tenant,
        crate::usage::TOOL_CALL,
        &id.0.to_string(),
        1,
    )
    .await?;
    Ok(id.0)
}

/// One `pending` call as the status tool sees it.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PendingToolCall {
    /// The ledger row (also the status tool's evidence).
    pub id: Uuid,
    /// The run the call was made for.
    pub run_id: Option<Uuid>,
    /// The step, when the call named one.
    pub run_step_id: Option<Uuid>,
    /// The exact tool version the pending call pinned.
    pub tool_id: Uuid,
    /// The canonical name the caller used.
    pub tool_key: String,
    /// The toolkit key.
    pub toolkit_key: String,
    /// The SHA-256 of the original input.
    pub input_hash: String,
}

/// The pending call a resume token names, when the token is live.
pub async fn pending_call_by_token(
    conn: &mut PgConnection,
    tenant: TenantId,
    resume_token: &str,
) -> Result<Option<PendingToolCall>, ToolStoreError> {
    let row: Option<PendingToolCall> = sqlx::query_as(
        "SELECT id, run_id, run_step_id, tool_id, tool_key, toolkit_key, input_hash
           FROM tool_call
          WHERE tenant_id = $1 AND resume_token = $2 AND status = 'pending'",
    )
    .bind(tenant.as_uuid())
    .bind(resume_token)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// The ledger for one run, oldest first — the read side of P2.1's assertion.
#[derive(Debug, sqlx::FromRow)]
pub struct ToolCallRow {
    /// The ledger row.
    pub id: Uuid,
    /// The run it was made for.
    pub run_id: Option<Uuid>,
    /// The tool version it pinned.
    pub tool_id: Uuid,
    /// The grant the call was authorised by.
    pub binding_id: Option<Uuid>,
    /// The canonical name the caller used.
    pub tool_key: String,
    /// The toolkit key.
    pub toolkit_key: String,
    /// The pinned toolkit version.
    pub toolkit_version: i64,
    /// The input hash.
    pub input_hash: String,
    /// The call's terminal status.
    pub status: String,
    /// The destination's HTTP status.
    pub http_status: Option<i32>,
    /// Latency in milliseconds.
    pub latency_ms: i32,
    /// The grant's credential alias, when the call was authorised by a binding.
    pub credential_alias: Option<String>,
    /// The run step's returned evidence, when the call recorded one (T18-3c).
    pub evidence: Option<Value>,
    /// The failure class, when the call failed.
    pub error_class: Option<String>,
    /// The failure message, when the call failed.
    pub error_message: Option<String>,
    /// The input a refused call carried (redacted, capped); `None` for a dispatched call.
    pub input: Option<Value>,
    /// When the call was recorded — the ledger cursor's first component.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Every call recorded for one run, oldest first.
pub async fn calls_for_run(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<ToolCallRow>, ToolStoreError> {
    let rows: Vec<ToolCallRow> = sqlx::query_as(
        "SELECT c.id, c.run_id, c.tool_id, c.binding_id, c.tool_key, c.toolkit_key,
                c.toolkit_version, c.input_hash, c.status, c.http_status, c.latency_ms,
                c.created_at, b.credential_alias, s.output AS evidence, c.error_class, c.error_message,
                c.input
           FROM tool_call c
           LEFT JOIN tool_binding b
                  ON b.id = c.binding_id AND b.tenant_id = c.tenant_id
           LEFT JOIN run_step s
                  ON s.id = c.run_step_id AND s.tenant_id = c.tenant_id
          WHERE c.tenant_id = $1 AND c.run_id = $2
          ORDER BY c.created_at ASC, c.id ASC",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// Every call recorded against one tool version, for the zero-use and health reports (§11.9).
pub async fn calls_for_tool(
    conn: &mut PgConnection,
    tenant: TenantId,
    tool_id: Uuid,
    limit: i64,
) -> Result<Vec<ToolCallRow>, ToolStoreError> {
    let rows: Vec<ToolCallRow> = sqlx::query_as(
        "SELECT c.id, c.run_id, c.tool_id, c.binding_id, c.tool_key, c.toolkit_key,
                c.toolkit_version, c.input_hash, c.status, c.http_status, c.latency_ms,
                c.created_at, b.credential_alias, s.output AS evidence, c.error_class, c.error_message,
                c.input
           FROM tool_call c
           LEFT JOIN tool_binding b
                  ON b.id = c.binding_id AND b.tenant_id = c.tenant_id
           LEFT JOIN run_step s
                  ON s.id = c.run_step_id AND s.tenant_id = c.tenant_id
          WHERE c.tenant_id = $1 AND c.tool_id = $2
          ORDER BY c.created_at DESC, c.id DESC
          LIMIT $3",
    )
    .bind(tenant.as_uuid())
    .bind(tool_id)
    .bind(limit)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

// ── T14 (#83): the estate import wave, its probes and the zero-use report ─────────────────────
//
// A published toolkit version is an immutable row set: `toolkit` + its `tool` rows. A change in
// the manifest's content inserts the next `toolkit_version`; it never updates a published row.
// The only in-place transition is status (draft → published → retired), which is what makes a
// draft unbound and a retirement safe: `resolve` requires `status = 'published'` on both.

/// One toolkit version.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ToolkitRow {
    /// The row.
    pub id: Uuid,
    /// The callable prefix (`coding`).
    pub key: String,
    /// The version this row pins.
    pub toolkit_version: i64,
    /// The destination service alias (`coding`).
    pub service: String,
    /// The human title.
    pub title: String,
    /// Who owns the toolkit.
    pub owner: String,
    /// `draft | published | retired`.
    pub status: String,
    /// `bearer | none | sealed-profile`.
    pub auth_adapter: String,
    /// The licence app, when the toolkit is licence-gated.
    pub licence_app: Option<String>,
    /// Free-form data; carries `content_hash` and `health_path`.
    pub meta: Value,
    /// The version row's creation time — the catalogue cursor's first component.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// One tool row of a toolkit version.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ToolRow {
    /// The row.
    pub id: Uuid,
    /// The version it belongs to.
    pub toolkit_id: Uuid,
    /// The operation key inside the toolkit.
    pub key: String,
    /// The registry action the broker dispatches.
    pub handler_action: String,
    /// `read | write | spend | destructive`.
    pub effect: String,
    /// `draft | published | retired`.
    pub status: String,
    /// The closed input schema (a copy of the action's, taken at publish time).
    pub input_schema: Value,
    /// The closed output schema (a copy of the action's, taken at publish time).
    pub output_schema: Option<Value>,
    /// `required | optional | forbidden`.
    pub idempotency: String,
    /// The result fields the broker redacts.
    pub redact: Value,
    /// The verification declaration (`{"verification": "<tool key>"}`) or an empty object.
    pub meta: Value,
    /// The row's creation time — the catalogue cursor's first component.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A toolkit version to insert.
pub struct NewToolkit<'a> {
    /// The callable prefix.
    pub key: &'a str,
    /// The next version for this key.
    pub toolkit_version: i64,
    /// The human title.
    pub title: &'a str,
    /// The destination service alias.
    pub service: &'a str,
    /// `bearer | none | sealed-profile`.
    pub auth_adapter: &'a str,
    /// The licence app, when gated.
    pub licence_app: Option<&'a str>,
    /// Who owns the toolkit.
    pub owner: &'a str,
    /// `draft | published`.
    pub status: &'a str,
    /// `content_hash` and `health_path`.
    pub meta: &'a Value,
}

/// A tool row to insert under a toolkit version.
pub struct NewTool<'a> {
    /// The toolkit version.
    pub toolkit_id: Uuid,
    /// The operation key.
    pub key: &'a str,
    /// The registry action.
    pub handler_action: &'a str,
    /// The closed input schema copied from the action.
    pub input_schema: &'a Value,
    /// The closed output schema copied from the action.
    pub output_schema: &'a Value,
    /// The write verification declaration (§11.3); `{}` on a non-writing tool.
    pub verify: &'a Value,
    /// The declared scope echo `{sent_field, echo_pointer, required}` (P7, #2359), or JSON `null`
    /// when the tool declares none.
    pub scope_echo: &'a Value,
    /// The effect class copied from the action.
    pub effect: &'a str,
    /// `required | optional | forbidden`.
    pub idempotency: &'a str,
    /// 1..=1200.
    pub timeout_secs: i32,
    /// The declared timeout class (`fast | standard | slow`), or `None` when the manifest declared
    /// none and `timeout_secs` came from the action's own budget (P5, #2359).
    pub timeout_class: Option<&'a str>,
    /// The result fields the broker redacts.
    pub redact: &'a Value,
    /// The verification declaration, or an empty object.
    pub meta: &'a Value,
}

/// The newest version of one toolkit key, whatever its status.
pub async fn latest_toolkit(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<ToolkitRow>, ToolStoreError> {
    let row: Option<ToolkitRow> = sqlx::query_as(
        "SELECT id, key, toolkit_version, service, title, owner, status, auth_adapter,
                licence_app, meta, created_at
           FROM toolkit
          WHERE tenant_id = $1 AND key = $2
          ORDER BY toolkit_version DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// Every published toolkit version, oldest key first.
pub async fn published_toolkits(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ToolkitRow>, ToolStoreError> {
    let rows: Vec<ToolkitRow> = sqlx::query_as(
        "SELECT id, key, toolkit_version, service, title, owner, status, auth_adapter,
                licence_app, meta, created_at
           FROM toolkit
          WHERE tenant_id = $1 AND status = 'published'
          ORDER BY key, toolkit_version",
    )
    .bind(tenant.as_uuid())
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// One toolkit version by id.
pub async fn toolkit_by_id(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ToolkitRow>, ToolStoreError> {
    let row: Option<ToolkitRow> = sqlx::query_as(
        "SELECT id, key, toolkit_version, service, title, owner, status, auth_adapter,
                licence_app, meta, created_at
           FROM toolkit
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// Insert one toolkit version and return its id.
pub async fn insert_toolkit(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit: &NewToolkit<'_>,
) -> Result<Uuid, ToolStoreError> {
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              licence_app, owner, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit.key)
    .bind(toolkit.toolkit_version)
    .bind(toolkit.title)
    .bind(toolkit.service)
    .bind(toolkit.auth_adapter)
    .bind(toolkit.licence_app)
    .bind(toolkit.owner)
    .bind(toolkit.status)
    .bind(toolkit.meta)
    .fetch_one(conn)
    .await?;
    Ok(id)
}

/// Insert one tool row and return its id.
pub async fn insert_tool(
    conn: &mut PgConnection,
    tenant: TenantId,
    tool: &NewTool<'_>,
) -> Result<Uuid, ToolStoreError> {
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, output_schema, effect,
                           idempotency, timeout_secs, timeout_class, redact, meta, handler_action,
                           verify, scope_echo, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
                 NULLIF($14, 'null'::jsonb), 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(tool.toolkit_id)
    .bind(tool.key)
    .bind(tool.input_schema)
    .bind(tool.output_schema)
    .bind(tool.effect)
    .bind(tool.idempotency)
    .bind(tool.timeout_secs)
    .bind(tool.timeout_class)
    .bind(tool.redact)
    .bind(tool.meta)
    .bind(tool.handler_action)
    .bind(tool.verify)
    .bind(tool.scope_echo)
    .fetch_one(conn)
    .await?;
    Ok(id)
}

/// Move one toolkit version's status (`draft` → `published` → `retired`).
pub async fn set_toolkit_status(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    status: &str,
) -> Result<(), ToolStoreError> {
    sqlx::query(
        "UPDATE toolkit SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(status)
    .execute(conn)
    .await?;
    Ok(())
}

/// Every tool row of one toolkit version, key order.
pub async fn tools_of(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_id: Uuid,
) -> Result<Vec<ToolRow>, ToolStoreError> {
    let rows: Vec<ToolRow> = sqlx::query_as(
        "SELECT id, toolkit_id, key, handler_action, effect, status, input_schema,
                output_schema, idempotency, redact, meta, created_at
           FROM tool
          WHERE tenant_id = $1 AND toolkit_id = $2
          ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// Disable every binding of one toolkit version, marking the ones this probe turned off.
///
/// The marker matters: a binding an operator disabled by hand must not be re-enabled by a
/// later green probe. Returns the number of bindings this call disabled.
pub async fn disable_bindings(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_id: Uuid,
) -> Result<u64, ToolStoreError> {
    let done = sqlx::query(
        "UPDATE tool_binding
            SET enabled = false,
                meta = meta || jsonb_build_object('probe_disabled', true),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND toolkit_id = $2 AND enabled",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .execute(conn)
    .await?
    .rows_affected();
    Ok(done)
}

/// Re-enable only the bindings a failed probe disabled, clearing the marker.
pub async fn reenable_probe_disabled(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_id: Uuid,
) -> Result<u64, ToolStoreError> {
    let done = sqlx::query(
        "UPDATE tool_binding
            SET enabled = true,
                meta = meta - 'probe_disabled',
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND toolkit_id = $2
            AND NOT enabled
            AND meta @> '{\"probe_disabled\": true}'::jsonb",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .execute(conn)
    .await?
    .rows_affected();
    Ok(done)
}

/// One toolkit version by key and semantic version.
pub async fn toolkit_by_key_version(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    toolkit_version: i64,
) -> Result<Option<ToolkitRow>, ToolStoreError> {
    let row: Option<ToolkitRow> = sqlx::query_as(
        "SELECT id, key, toolkit_version, service, title, owner, status, auth_adapter,
                licence_app, meta, created_at
           FROM toolkit
          WHERE tenant_id = $1 AND key = $2 AND toolkit_version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(toolkit_version)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// The release snapshot of one job binding, when the run pins one.
///
/// The second authorising row (§11.1): the release's operation grant lives inside the snapshot
/// the binding pinned, so the broker reads it from here before it dispatches a tool.
pub async fn release_snapshot_for_binding(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_binding_id: Uuid,
) -> Result<Option<Value>, ToolStoreError> {
    let snapshot: Option<Value> = sqlx::query_scalar(
        "SELECT release_snapshot FROM job_binding WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(job_binding_id)
    .fetch_optional(conn)
    .await?;
    Ok(snapshot)
}

/// One row of the per-tool usage report (§11.9): a published tool version and its metrics in a
/// window, computed from the `tool_call` ledger (never from a process counter).
#[derive(Clone, Debug)]
pub struct ToolUsageRow {
    /// The toolkit key.
    pub toolkit_key: String,
    /// The operation key.
    pub tool_key: String,
    /// The toolkit's owner — who is asked about a zero-use tool.
    pub owner: String,
    /// The pinned version the calls were made against.
    pub toolkit_version: i64,
    /// In-window non-refused calls.
    pub calls: i64,
    /// The newest in-window call, when there is one.
    pub last_call_at: Option<chrono::DateTime<chrono::Utc>>,
    /// In-window calls whose status is `ok`.
    pub ok_calls: i64,
    /// The 95th-percentile latency (nearest-rank, milliseconds) of the in-window calls; `None`
    /// when there are no calls.
    pub p95_latency_ms: Option<f64>,
    /// The sum of `tool_call.cost` over the in-window calls (0 when there are none).
    pub total_cost: f64,
    /// `error_class` counts over the in-window calls (empty when there are none).
    pub error_classes: std::collections::BTreeMap<String, i64>,
}

/// The SQL row behind [`ToolUsageRow`] before the error-class breakdown is joined in.
#[derive(Clone, Debug, sqlx::FromRow)]
struct ToolUsageBaseRow {
    toolkit_key: String,
    tool_key: String,
    owner: String,
    toolkit_version: i64,
    calls: i64,
    last_call_at: Option<chrono::DateTime<chrono::Utc>>,
    ok_calls: i64,
    p95_latency_ms: Option<f64>,
    total_cost: f64,
}

/// One tool's error-class count in the window.
#[derive(Clone, Debug, sqlx::FromRow)]
struct ToolErrorClassRow {
    toolkit_key: String,
    tool_key: String,
    toolkit_version: i64,
    error_class: String,
    calls: i64,
}

/// Every published tool version with its in-window ledger metrics, zero-use rows included.
///
/// Only non-refused calls inside the window count: a refused call never reached a destination,
/// so it contributes to no count, latency, error class or cost.
pub async fn usage_since(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<ToolUsageRow>, ToolStoreError> {
    let base: Vec<ToolUsageBaseRow> = sqlx::query_as(
        "SELECT k.key AS toolkit_key, t.key AS tool_key, k.owner, k.toolkit_version,
                count(c.id)::bigint AS calls,
                max(c.created_at) AS last_call_at,
                count(c.id) FILTER (WHERE c.status = 'ok')::bigint AS ok_calls,
                (percentile_disc(0.95) WITHIN GROUP (ORDER BY c.latency_ms)
                    FILTER (WHERE c.id IS NOT NULL))::float8 AS p95_latency_ms,
                COALESCE(sum(c.cost), 0)::float8 AS total_cost
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
           LEFT JOIN tool_call c
                  ON c.tool_id = t.id AND c.tenant_id = t.tenant_id
                 AND c.created_at >= $2 AND c.created_at <= now()
                 AND c.status <> 'refused'
          WHERE t.tenant_id = $1 AND t.status = 'published' AND k.status = 'published'
          GROUP BY k.key, t.key, k.owner, k.toolkit_version, t.id
          ORDER BY k.key, t.key, k.toolkit_version",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .fetch_all(&mut *conn)
    .await?;
    let mut rows: Vec<ToolUsageRow> = base
        .into_iter()
        .map(|row| ToolUsageRow {
            toolkit_key: row.toolkit_key,
            tool_key: row.tool_key,
            owner: row.owner,
            toolkit_version: row.toolkit_version,
            calls: row.calls,
            last_call_at: row.last_call_at,
            ok_calls: row.ok_calls,
            p95_latency_ms: row.p95_latency_ms,
            total_cost: row.total_cost,
            error_classes: std::collections::BTreeMap::new(),
        })
        .collect();
    let classes: Vec<ToolErrorClassRow> = sqlx::query_as(
        "SELECT k.key AS toolkit_key, t.key AS tool_key, k.toolkit_version,
                c.error_class AS error_class, count(*)::bigint AS calls
           FROM tool_call c
           JOIN tool t ON t.id = c.tool_id AND t.tenant_id = c.tenant_id
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE c.tenant_id = $1 AND c.created_at >= $2 AND c.created_at <= now()
            AND c.status <> 'refused' AND c.error_class IS NOT NULL
            AND t.status = 'published' AND k.status = 'published'
          GROUP BY k.key, t.key, k.toolkit_version, c.error_class
          ORDER BY k.key, t.key, k.toolkit_version, c.error_class",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .fetch_all(&mut *conn)
    .await?;
    for row in &mut rows {
        for class in &classes {
            if class.toolkit_key == row.toolkit_key
                && class.tool_key == row.tool_key
                && class.toolkit_version == row.toolkit_version
            {
                row.error_classes
                    .insert(class.error_class.clone(), class.calls);
            }
        }
    }
    Ok(rows)
}

// ── #557: bindings and the catalogue reads ──────────────────────────────────────────────────
//
// A binding is a tenant-scoped grant to one job binding or one run, pinned to a toolkit version.
// Its ceiling narrows the tool's effect and never raises it; the action validates the rank and
// the broker checks it again at the call. The catalogue reads expose only published rows: a
// draft or retired version is indistinguishable from a missing one, exactly like `resolve`.

/// One tool-binding row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BindingRow {
    /// The row.
    pub id: Uuid,
    /// The durable job binding, when this is a job grant.
    pub job_binding_id: Option<Uuid>,
    /// The run, when this is a one-off grant.
    pub run_id: Option<Uuid>,
    /// The agent, when this grant follows every run the agent executes.
    pub capability_agent_id: Option<Uuid>,
    /// The pinned toolkit version.
    pub toolkit_id: Uuid,
    /// The toolkit key (joined from `toolkit`).
    pub toolkit_key: String,
    /// The toolkit's semantic version (joined from `toolkit`).
    pub toolkit_version: i64,
    /// `read | write | spend | destructive`.
    pub effect_ceiling: String,
    /// The sealed credential alias.
    pub credential_alias: Option<String>,
    /// The per-minute rate limit.
    pub rate_limit_per_min: Option<i32>,
    /// Whether the grant is live.
    pub enabled: bool,
    /// Free-form data; records `probe_disabled` and `retired_by`.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// Creation time (the keyset cursor's first component).
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A binding to insert. Exactly one of `job_binding_id`/`run_id`/`capability_agent_id` is set; the
/// table CHECK enforces it again.
pub struct NewBinding<'a> {
    /// The durable job binding.
    pub job_binding_id: Option<Uuid>,
    /// The one-off run.
    pub run_id: Option<Uuid>,
    /// The agent every run it executes is granted the toolkit for.
    pub capability_agent_id: Option<Uuid>,
    /// The pinned toolkit version.
    pub toolkit_id: Uuid,
    /// The ceiling (`read | write | spend | destructive`).
    pub effect_ceiling: &'a str,
    /// The sealed credential alias.
    pub credential_alias: Option<&'a str>,
    /// The per-minute rate limit.
    pub rate_limit_per_min: Option<i32>,
    /// The Kubernetes namespace this grant binds its cluster-destination tools to (T7, #958).
    /// Stored as `meta.namespace`; the broker refuses a caller that names another one.
    pub namespace: Option<&'a str>,
}

/// Insert one binding and return its row.
pub async fn insert_binding(
    conn: &mut PgConnection,
    tenant: TenantId,
    binding: &NewBinding<'_>,
) -> Result<BindingRow, ToolStoreError> {
    // `meta` starts empty at create; a declared namespace is merged in as the one member, which
    // is exactly `meta || {"namespace": …}` while no other meta exists (T7, #958).
    let meta = match binding.namespace {
        Some(namespace) => serde_json::json!({ "namespace": namespace }),
        None => serde_json::json!({}),
    };
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO tool_binding (tenant_id, job_binding_id, run_id, capability_agent_id,
                                   toolkit_id, effect_ceiling, credential_alias,
                                   rate_limit_per_min, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(binding.job_binding_id)
    .bind(binding.run_id)
    .bind(binding.capability_agent_id)
    .bind(binding.toolkit_id)
    .bind(binding.effect_ceiling)
    .bind(binding.credential_alias)
    .bind(binding.rate_limit_per_min)
    .bind(&meta)
    .fetch_one(&mut *conn)
    .await?;
    binding_by_id(conn, tenant, id)
        .await?
        .ok_or(ToolStoreError::Database(sqlx::Error::RowNotFound))
}

/// One binding by id, tenant-scoped.
pub async fn binding_by_id(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<BindingRow>, ToolStoreError> {
    let row = sqlx::query_as(
        "SELECT b.id, b.job_binding_id, b.run_id, b.capability_agent_id, b.toolkit_id,
                k.key AS toolkit_key, k.toolkit_version, b.effect_ceiling,
                b.credential_alias, b.rate_limit_per_min, b.enabled, b.meta, b.version,
                b.created_at
           FROM tool_binding b
           JOIN toolkit k ON k.id = b.toolkit_id AND k.tenant_id = b.tenant_id
          WHERE b.tenant_id = $1 AND b.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// One keyset page of grants in one tenant, newest first. The filters are exact ids; `enabled`
/// narrows to live or disabled grants. The row carries the `meta` a probe writes, so a reader can
/// tell a hand-retired grant from one a failed probe disabled. `cursor` is the `(created_at, id)`
/// of the last row of the previous page.
#[allow(clippy::too_many_arguments)]
pub async fn bindings_list(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_binding_id: Option<Uuid>,
    run_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
    enabled: Option<bool>,
    cursor: Option<(chrono::DateTime<chrono::Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<BindingRow>, ToolStoreError> {
    let (at, id) = match cursor {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    let rows = sqlx::query_as(
        "SELECT b.id, b.job_binding_id, b.run_id, b.capability_agent_id, b.toolkit_id,
                k.key AS toolkit_key, k.toolkit_version, b.effect_ceiling,
                b.credential_alias, b.rate_limit_per_min, b.enabled, b.meta, b.version,
                b.created_at
           FROM tool_binding b
           JOIN toolkit k ON k.id = b.toolkit_id AND k.tenant_id = b.tenant_id
          WHERE b.tenant_id = $1
            AND ($2::uuid IS NULL OR b.job_binding_id = $2)
            AND ($3::uuid IS NULL OR b.run_id = $3)
            AND ($4::uuid IS NULL OR b.capability_agent_id = $4)
            AND ($5::bool IS NULL OR b.enabled = $5)
            AND ($6::timestamptz IS NULL OR (b.created_at, b.id) < ($6::timestamptz, $7::uuid))
          ORDER BY b.created_at DESC, b.id DESC
          LIMIT $8",
    )
    .bind(tenant.as_uuid())
    .bind(job_binding_id)
    .bind(run_id)
    .bind(capability_agent_id)
    .bind(enabled)
    .bind(at)
    .bind(id)
    .bind(limit)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// The full new state of a binding. The action computes it from the current row, so a nullable
/// credential or rate can be cleared without a second patch shape.
pub struct BindingUpdate<'a> {
    /// The new ceiling (narrowed by the action).
    pub effect_ceiling: &'a str,
    /// The new credential alias.
    pub credential_alias: Option<&'a str>,
    /// The new per-minute rate.
    pub rate_limit_per_min: Option<i32>,
    /// Whether the grant is live.
    pub enabled: bool,
}

/// Update a binding at an expected version. `None` means the row is stale or gone.
pub async fn update_binding(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    update: &BindingUpdate<'_>,
) -> Result<Option<BindingRow>, ToolStoreError> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        "UPDATE tool_binding
            SET effect_ceiling = $4,
                credential_alias = $5,
                rate_limit_per_min = $6,
                enabled = $7,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected)
    .bind(update.effect_ceiling)
    .bind(update.credential_alias)
    .bind(update.rate_limit_per_min)
    .bind(update.enabled)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some((id,)) => binding_by_id(conn, tenant, id).await,
        None => Ok(None),
    }
}

/// Retire a binding at an expected version, recording the actor. `None` means stale or gone.
pub async fn retire_binding(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    actor: &str,
) -> Result<Option<BindingRow>, ToolStoreError> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        "UPDATE tool_binding
            SET enabled = false,
                meta = meta || jsonb_build_object('retired_by', $4::text),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected)
    .bind(actor)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some((id,)) => binding_by_id(conn, tenant, id).await,
        None => Ok(None),
    }
}

/// One published tool with its toolkit context.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PublishedToolRow {
    /// The tool row.
    pub tool_id: Uuid,
    /// The pinned toolkit version row.
    pub toolkit_id: Uuid,
    /// The toolkit key.
    pub toolkit_key: String,
    /// The toolkit's semantic version.
    pub toolkit_version: i64,
    /// The operation key.
    pub tool_key: String,
    /// The human summary, when the action declares one.
    pub summary: Option<String>,
    /// The closed input schema.
    pub input_schema: Value,
    /// The closed output schema.
    pub output_schema: Option<Value>,
    /// `read | write | spend | destructive`.
    pub effect: String,
    /// `required | optional | forbidden`.
    pub idempotency: String,
    /// The tool's timeout, in seconds.
    pub timeout_secs: i32,
    /// The result fields the broker redacts.
    pub redact: Value,
    /// The verification declaration, or an empty object.
    pub meta: Value,
    /// `published` (the only status this read returns).
    pub status: String,
    /// The row's creation time (the cursor's first component).
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// One page of published tools, newest first.
pub async fn published_tools_page(
    conn: &mut PgConnection,
    tenant: TenantId,
    after: Option<(chrono::DateTime<chrono::Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<PublishedToolRow>, ToolStoreError> {
    let (at, id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    let rows = sqlx::query_as(
        "SELECT t.id AS tool_id, k.id AS toolkit_id, k.key AS toolkit_key,
                k.toolkit_version, t.key AS tool_key, t.summary, t.input_schema,
                t.output_schema, t.effect, t.idempotency, t.timeout_secs, t.redact, t.meta,
                t.status, t.created_at
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1 AND k.status = 'published' AND t.status = 'published'
            AND ($2::timestamptz IS NULL OR (t.created_at, t.id) < ($2::timestamptz, $3::uuid))
          ORDER BY t.created_at DESC, t.id DESC
          LIMIT $4",
    )
    .bind(tenant.as_uuid())
    .bind(at)
    .bind(id)
    .bind(limit)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// One published tool by canonical name, optionally pinned to a toolkit version.
pub async fn published_tool(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_key: &str,
    tool_key: &str,
    toolkit_version: Option<i64>,
) -> Result<Option<PublishedToolRow>, ToolStoreError> {
    let row = sqlx::query_as(
        "SELECT t.id AS tool_id, k.id AS toolkit_id, k.key AS toolkit_key,
                k.toolkit_version, t.key AS tool_key, t.summary, t.input_schema,
                t.output_schema, t.effect, t.idempotency, t.timeout_secs, t.redact, t.meta,
                t.status, t.created_at
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1 AND k.key = $2 AND t.key = $3
            AND k.status = 'published' AND t.status = 'published'
            AND ($4::bigint IS NULL OR k.toolkit_version = $4)
          ORDER BY k.toolkit_version DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_key)
    .bind(tool_key)
    .bind(toolkit_version)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// One page of toolkit versions, newest first.
pub async fn toolkits_page(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    after: Option<(chrono::DateTime<chrono::Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ToolkitRow>, ToolStoreError> {
    let (at, id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    let rows = sqlx::query_as(
        "SELECT id, key, toolkit_version, service, title, owner, status, auth_adapter,
                licence_app, meta, created_at
           FROM toolkit
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5",
    )
    .bind(tenant.as_uuid())
    .bind(status)
    .bind(at)
    .bind(id)
    .bind(limit)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// The ledger read's optional filters.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolCallFilter<'a> {
    /// Only this run's calls.
    pub run_id: Option<Uuid>,
    /// Only this tool version's calls.
    pub tool_id: Option<Uuid>,
    /// Only this terminal status.
    pub status: Option<&'a str>,
}

/// One page of the call ledger, newest first.
pub async fn calls_page(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &ToolCallFilter<'_>,
    after: Option<(chrono::DateTime<chrono::Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ToolCallRow>, ToolStoreError> {
    let (at, id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    let rows = sqlx::query_as(
        "SELECT c.id, c.run_id, c.tool_id, c.binding_id, c.tool_key, c.toolkit_key,
                c.toolkit_version, c.input_hash, c.status, c.http_status, c.latency_ms,
                c.created_at, b.credential_alias, s.output AS evidence, c.error_class, c.error_message,
                c.input
           FROM tool_call c
           LEFT JOIN tool_binding b
                  ON b.id = c.binding_id AND b.tenant_id = c.tenant_id
           LEFT JOIN run_step s
                  ON s.id = c.run_step_id AND s.tenant_id = c.tenant_id
          WHERE c.tenant_id = $1
            AND ($2::uuid IS NULL OR c.run_id = $2)
            AND ($3::uuid IS NULL OR c.tool_id = $3)
            AND ($4::text IS NULL OR c.status = $4)
            AND ($5::timestamptz IS NULL OR (c.created_at, c.id) < ($5::timestamptz, $6::uuid))
          ORDER BY c.created_at DESC, c.id DESC
          LIMIT $7",
    )
    .bind(tenant.as_uuid())
    .bind(filter.run_id)
    .bind(filter.tool_id)
    .bind(filter.status)
    .bind(at)
    .bind(id)
    .bind(limit)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// One published tool's recorded contract — what a contract instrument names (v1-p119-1, #976).
///
/// The contract is the destination action's declared output schema, copied onto the tool version
/// at publish. It is read by `tools.contract_check` (by canonical name) and by `kata.open` (by
/// id, the contract a kata opens against), never inferred from a call.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ContractTool {
    /// The `tool` row's id — what a kata's `instrument_id` pins.
    pub tool_id: Uuid,
    /// The toolkit's key (`coding`).
    pub toolkit_key: String,
    /// The operation key inside the toolkit (`jobs.create`).
    pub tool_key: String,
    /// The recorded output contract; `None` on a tool published without one.
    pub output_schema: Option<Value>,
}

/// One published tool's contract by row id.
pub async fn contract_tool_by_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tool_id: Uuid,
) -> Result<Option<ContractTool>, ToolStoreError> {
    let row: Option<ContractTool> = sqlx::query_as(
        "SELECT t.id AS tool_id, k.key AS toolkit_key, t.key AS tool_key, t.output_schema
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1
            AND t.id = $2
            AND t.status = 'published'
            AND k.status = 'published'",
    )
    .bind(tenant.as_uuid())
    .bind(tool_id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// One published tool's contract by canonical name (`<toolkit>.<operation>`).
pub async fn contract_tool_by_name_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_key: &str,
    tool_key: &str,
) -> Result<Option<ContractTool>, ToolStoreError> {
    let row: Option<ContractTool> = sqlx::query_as(
        "SELECT t.id AS tool_id, k.key AS toolkit_key, t.key AS tool_key, t.output_schema
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1
            AND k.key = $2
            AND t.key = $3
            AND t.status = 'published'
            AND k.status = 'published'",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_key)
    .bind(tool_key)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}
