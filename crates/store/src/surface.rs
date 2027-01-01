//! Conversation surface readers (S2 2.2: pointer, not snapshot).
//!
//! The conversation surface is stored on a turn as a pointer only ([`SurfaceRef`]): the A2UI
//! document is re-emitted from the live rows at request time, so a canvas never shows a stale
//! copy. This module owns the SQL half of that rule — it reads the current pointer off the
//! conversation's turns and reads the live rows behind each of the eight surface kinds into
//! plain, emitter-shaped rows.
//!
//! **The emitters are not called here.** `conveyor-actions` depends on this crate (the edge is
//! one-way), so `conveyor_actions::surfaces::hydrate_surface_tx` maps these rows to the
//! emitter inputs and runs the pure `crate::surface::emit::*` functions. Keeping the SQL in this
//! module and the markup in the actions crate is what lets `crates/actions/src/surface` stay
//! pure (no SQL, no IO).
//!
//! Every reader is tenant-scoped by an explicit `tenant_id = $1` predicate in addition to the
//! caller's `begin_scoped` RLS transaction.

use conveyor_domain::TenantId;
use conveyor_domain::copilot::SurfaceRef;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The deterministic surface id shared by `surfaces.show` and every hydration caller:
/// `"{kind}:{subject_kind}:{subject_id}"` (for example `intake:project_request:<uuid>`).
///
/// The pointer is derived, never stored independently of its subject, so the same
/// `(kind, subject)` always names the same surface and a hydrated document's `surfaceId`
/// matches the turn meta's `surface_id`.
pub fn surface_id(kind: &str, subject_kind: &str, subject_id: Uuid) -> String {
    format!("{kind}:{subject_kind}:{subject_id}")
}

/// The validated pointer for a conversation surface over a subject row: the one constructor
/// `surfaces.show` and the orchestration actions share, so a pointer is never hand-built.
///
/// The surface kind must be one of the eight emitters and the subject kind one of the seven
/// conversation subject kinds; the caller checks the surface-kind vocabulary (owned by the
/// actions crate, which sits above this one) and this helper checks the subject vocabulary.
/// `None` means either vocabulary rejected the pointer.
pub fn surface_ref(kind: &str, subject_kind: &str, subject_id: Uuid) -> Option<SurfaceRef> {
    let kind = kind.trim();
    let subject_kind = subject_kind.trim();
    if kind.is_empty() || !crate::copilot::is_valid_subject_kind(subject_kind) {
        return None;
    }
    Some(SurfaceRef {
        surface_id: surface_id(kind, subject_kind, subject_id),
        kind: kind.to_owned(),
        subject_kind: subject_kind.to_owned(),
        subject_id,
    })
}

/// Why a surface read failed.
#[derive(Debug, thiserror::Error)]
pub enum SurfaceStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// A stored pointer no longer parses as a [`SurfaceRef`].
    #[error("the stored surface pointer is unreadable: {0}")]
    Vocabulary(String),
    /// The conversational roster could not be read.
    #[error("the conversational roster could not be read: {0}")]
    Roster(String),
}

/// The static table for one of the eight subject kinds (the same closed set migrations 0223
/// and 0241 check on `conversation.subject_kind`). No caller-supplied string reaches the SQL.
fn subject_table(kind: &str) -> Option<&'static str> {
    match kind {
        "project" => Some("project"),
        "programme" => Some("programme"),
        "portfolio" => Some("portfolio"),
        "card" => Some("card"),
        "approval" => Some("approval"),
        "meeting" => Some("meeting"),
        "project_request" => Some("project_request"),
        "authoring_intake" => Some("authoring_intake"),
        _ => None,
    }
}

/// True when `subject_kind` is one of the eight conversation subject kinds and its row exists
/// in the caller's tenant.
pub async fn subject_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
) -> Result<bool, SurfaceStoreError> {
    let Some(table) = subject_table(subject_kind) else {
        return Ok(false);
    };
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let exists: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(exists)
}

/// The latest turn's `meta.surface` pointer for the conversation, or `None` when no turn has
/// shown a surface. Only the pointer is read; the document is never stored on the turn.
pub async fn current_surface_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<Option<SurfaceRef>, SurfaceStoreError> {
    let value: Option<Value> = sqlx::query_scalar(
        "SELECT meta->'surface'
           FROM conversation_turn
          WHERE tenant_id = $1
            AND conversation_id = $2
            AND meta ? 'surface'
            AND jsonb_typeof(meta->'surface') = 'object'
          ORDER BY seq DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_optional(&mut *conn)
    .await?;
    match value {
        None => Ok(None),
        Some(value) => serde_json::from_value::<SurfaceRef>(value)
            .map(Some)
            .map_err(|error| SurfaceStoreError::Vocabulary(error.to_string())),
    }
}

fn nonblank(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// The freshness window a surface action nonce is retained for (mirrors the API's 15-minute
/// stale timestamp window). A row older than this is pruned per conversation and may be reused.
pub const SURFACE_ACTION_NONCE_WINDOW_SECS: i64 = 15 * 60;

/// The outcome of admitting one surface action nonce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonceAdmission {
    /// The nonce was new in this conversation/surface/component and its row was inserted.
    Admitted,
    /// A row with the same composite key already exists inside the freshness window.
    Replayed,
}

/// Prune surface action nonces for one conversation that are older than the freshness window.
///
/// The delete is bounded to the conversation and the window (`created_at <= now() - window`),
/// so a conversation's table never grows without bound and an expired nonce becomes reusable.
pub async fn prune_surface_action_nonces_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<u64, SurfaceStoreError> {
    let result = sqlx::query(
        "DELETE FROM surface_action_nonce
          WHERE tenant_id = $1
            AND conversation_id = $2
            AND created_at <= now() - make_interval(secs => $3::double precision)",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .bind(SURFACE_ACTION_NONCE_WINDOW_SECS as f64)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Admit one surface action nonce in the caller's validation transaction.
///
/// The insert is wrapped in a savepoint: a concurrent duplicate raises SQLSTATE 23505, which
/// would abort a bare transaction. Rolling back to the savepoint maps that one error to
/// [`NonceAdmission::Replayed`] while leaving the surrounding transaction usable (so the
/// refusal can still be audited and committed). The composite unique key
/// `(tenant_id, conversation_id, surface_id, component_id, nonce)` is the authority — never a
/// read-then-write race.
pub async fn admit_surface_action_nonce_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    surface_id: &str,
    component_id: &str,
    nonce: &str,
) -> Result<NonceAdmission, SurfaceStoreError> {
    sqlx::query("SAVEPOINT surface_action_nonce_insert")
        .execute(&mut *conn)
        .await?;
    let inserted = sqlx::query(
        "INSERT INTO surface_action_nonce
             (tenant_id, conversation_id, surface_id, component_id, nonce)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .bind(surface_id)
    .bind(component_id)
    .bind(nonce)
    .execute(&mut *conn)
    .await;
    match inserted {
        Ok(_) => {
            sqlx::query("RELEASE SAVEPOINT surface_action_nonce_insert")
                .execute(&mut *conn)
                .await?;
            Ok(NonceAdmission::Admitted)
        }
        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
            sqlx::query("ROLLBACK TO SAVEPOINT surface_action_nonce_insert")
                .execute(&mut *conn)
                .await?;
            sqlx::query("RELEASE SAVEPOINT surface_action_nonce_insert")
                .execute(&mut *conn)
                .await?;
            Ok(NonceAdmission::Replayed)
        }
        Err(error) => Err(SurfaceStoreError::Database(error)),
    }
}

/// A route or absolute `http(s)` URL is the only link the surface validator admits; anything
/// else is dropped before it can reach an emitter (which validates again and would drop the
/// document). In particular `//host` and the backslash variant `/\host` (which browsers
/// normalise into a protocol-relative URL) are refused.
fn safe_url(value: Option<String>) -> Option<String> {
    let raw = value?;
    let trimmed = raw.trim();
    if url_is_allowed(trimmed) {
        Some(trimmed.to_owned())
    } else {
        None
    }
}

/// The URL allowlist, aligned with `conveyor_actions::surface::validate::url_is_allowed` and
/// the API's `open` route check: `http://…`, `https://…`, or a root-relative `/…` path that
/// does not begin with `//` or `/\`.
fn url_is_allowed(url: &str) -> bool {
    if url.is_empty()
        || url
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
    {
        return false;
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return true;
    }
    if let Some(rest) = url.strip_prefix('/') {
        return !rest.starts_with('/') && !rest.starts_with('\\');
    }
    false
}

fn output_title(value: &Value) -> Option<&str> {
    match value {
        Value::String(text) => Some(text.as_str()),
        Value::Object(map) => map
            .get("title")
            .or_else(|| map.get("name"))
            .and_then(Value::as_str),
        _ => None,
    }
}

fn output_note(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => map
            .get("note")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|note| !note.is_empty())
            .map(str::to_owned),
        _ => None,
    }
}

fn normalise_output_names(value: &Value) -> Vec<String> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(output_title)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The selected output names of an intake surface's submitted `outputs` context array.
///
/// The emitter binds `/outputs` as a list of `{name, selected}` rows; a row with
/// `"selected": false` is dropped. Plain strings and `{title, note}` rows are accepted too
/// (the same shapes `normalise_output_names` reads from a stored row). A malformed array is
/// a caller-facing detail string, never a silent drop.
pub fn selected_output_names(value: &Value) -> Result<Vec<String>, String> {
    let normalized =
        crate::project_request::normalize_outputs(value).map_err(|issue| issue.detail)?;
    Ok(normalized
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row.get("title").and_then(Value::as_str).map(str::to_owned))
        .collect())
}

// ── intake ──────────────────────────────────────────────────────────────────────────────

/// The live `project_request` row fields the `intake` emitter renders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntakeRow {
    /// The request objective.
    pub objective: String,
    /// `xs | s | m | l | xl`, when set.
    pub size_estimate: Option<String>,
    /// `low | moderate | high | unknown`, when set.
    pub complexity: Option<String>,
    /// `off | assist | approval | automatic`, when set.
    pub autonomy: Option<String>,
    /// The intermediate outputs requested so far.
    pub outputs: Vec<String>,
    /// `opened | clarifying | scoping | proposed | accepted | declined`.
    pub stage: String,
}

#[derive(sqlx::FromRow)]
struct IntakeRecord {
    objective: Option<String>,
    size_estimate: Option<String>,
    complexity: Option<String>,
    autonomy: Option<String>,
    outputs: Value,
    stage: String,
}

/// Read the `project_request` row behind an `intake` surface. The columns were added by
/// migration 0224 and are read directly here so this reader does not depend on another
/// module's evolving struct.
pub async fn read_intake_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_id: Uuid,
) -> Result<Option<IntakeRow>, SurfaceStoreError> {
    let row: Option<IntakeRecord> = sqlx::query_as(
        "SELECT objective, size_estimate, complexity, autonomy, outputs, stage
           FROM project_request
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(subject_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|row| IntakeRow {
        objective: row.objective.unwrap_or_default().trim().to_owned(),
        size_estimate: nonblank(row.size_estimate),
        complexity: nonblank(row.complexity),
        autonomy: nonblank(row.autonomy),
        outputs: normalise_output_names(&row.outputs),
        stage: row.stage,
    }))
}

// ── question ────────────────────────────────────────────────────────────────────────────

/// One answer field of a `question` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionFieldRow {
    /// Data-model / context key.
    pub key: String,
    /// Shown label.
    pub label: String,
    /// Optional placeholder.
    pub placeholder: Option<String>,
    /// Whether the field accepts multi-line text.
    pub multiline: bool,
}

/// The live rows behind a `question` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionRow {
    /// The question prompt.
    pub prompt: String,
    /// Optional supporting context.
    pub context: Option<String>,
    /// The answer fields, in order. A question without one offers no answer.
    pub fields: Vec<QuestionFieldRow>,
    /// The approval the answer decides, when the question is backed by a pending clarification
    /// approval. `None` means the surface is not answerable (the API refuses the answer with
    /// `invalid_context` rather than deciding the wrong approval).
    pub approval_id: Option<String>,
}

#[derive(sqlx::FromRow)]
struct ApprovalQuestionRecord {
    id: Uuid,
    run_id: Option<Uuid>,
    gate: String,
    kind: String,
    status: String,
    meta: Value,
}

#[derive(sqlx::FromRow)]
struct RequestQuestionRecord {
    objective: Option<String>,
    external_ref: String,
}

#[derive(sqlx::FromRow)]
struct ClarifyApprovalRecord {
    id: Uuid,
    meta: Value,
}

fn default_answer_fields() -> Vec<QuestionFieldRow> {
    vec![QuestionFieldRow {
        key: "answer".to_owned(),
        label: "Answer".to_owned(),
        placeholder: None,
        multiline: true,
    }]
}

/// The answer fields a clarification names in `meta.missing_fields` (the request fields
/// `approve` requires: `objective`, `outputs`, `size_estimate`, `complexity`, `autonomy`,
/// `stage`).
fn question_fields_from_meta(meta: &Value) -> Vec<QuestionFieldRow> {
    let mut fields: Vec<QuestionFieldRow> = Vec::new();
    if let Some(items) = meta.get("missing_fields").and_then(Value::as_array) {
        for item in items {
            let Some(name) = item.as_str().map(str::trim).filter(|name| !name.is_empty()) else {
                continue;
            };
            fields.push(QuestionFieldRow {
                key: name.to_owned(),
                label: name.replace('_', " "),
                placeholder: None,
                multiline: name == "objective",
            });
        }
    }
    fields
}

/// Read the `question` surface's live rows.
///
/// * `approval` subject — the approval row itself: prompt from `meta.description`, supporting
///   context from `meta.proposed_answer`/status, fields from `meta.missing_fields`; the answer
///   carries that approval's id.
/// * `project_request` subject — the latest pending `project_request.clarify` approval opened
///   for the request (kind/gate `project_request.clarify`, `meta.project_request_id`,
///   `meta.missing_fields`, `meta.description`). When one exists the prompt/fields come from
///   it and `approval_id` is that approval, so the answer decides it. When none exists the
///   surface stays a valid question without `approval_id` (not answerable rather than
///   answerable against the wrong row).
pub async fn read_question_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
) -> Result<Option<QuestionRow>, SurfaceStoreError> {
    match subject_kind {
        "approval" => {
            let row: Option<ApprovalQuestionRecord> = sqlx::query_as(
                "SELECT id, run_id, gate, kind, status, meta
                   FROM approval
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            let description = row
                .meta
                .get("description")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty());
            let prompt = description
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{} ({})", row.gate, row.kind));
            let proposed_answer = row
                .meta
                .get("proposed_answer")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty());
            // An answer approves the gate, so a refused one has no field to answer in.
            let refusal = question_refusal(&row.gate, description, &row.status, row.run_id);
            let refused = refusal.is_some();
            let context = refusal.or_else(|| {
                Some(match proposed_answer {
                    Some(answer) => format!("Proposed answer: {answer}"),
                    None => format!("Status: {}", row.status),
                })
            });
            let mut fields = question_fields_from_meta(&row.meta);
            if refused {
                fields.clear();
            } else if fields.is_empty() {
                fields = default_answer_fields();
            }
            Ok(Some(QuestionRow {
                prompt,
                context,
                fields,
                approval_id: (!refused).then(|| row.id.to_string()),
            }))
        }
        "project_request" => {
            let row: Option<RequestQuestionRecord> = sqlx::query_as(
                "SELECT objective, external_ref
                   FROM project_request
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            let objective = nonblank(row.objective);
            let clarify: Option<ClarifyApprovalRecord> = sqlx::query_as(
                "SELECT id, meta
                   FROM approval
                  WHERE tenant_id = $1
                    AND kind = 'project_request.clarify'
                    AND status = 'pending'
                    AND meta->>'project_request_id' = $2::text
                  ORDER BY created_at DESC, id DESC
                  LIMIT 1",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let fallback_prompt = match &objective {
                Some(objective) => format!("Clarify the project request: {objective}"),
                None => format!("Clarify the project request {}", row.external_ref.trim()),
            };
            match clarify {
                Some(approval) => {
                    let prompt = approval
                        .meta
                        .get("description")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|text| !text.is_empty())
                        .map(str::to_owned)
                        .unwrap_or(fallback_prompt);
                    let mut fields = question_fields_from_meta(&approval.meta);
                    if fields.is_empty() {
                        fields = default_answer_fields();
                    }
                    let context =
                        objective.map(|objective| format!("Request objective: {objective}"));
                    Ok(Some(QuestionRow {
                        prompt,
                        context,
                        fields,
                        approval_id: Some(approval.id.to_string()),
                    }))
                }
                None => Ok(Some(QuestionRow {
                    prompt: fallback_prompt,
                    context: objective.map(|objective| format!("Request objective: {objective}")),
                    fields: default_answer_fields(),
                    approval_id: None,
                })),
            }
        }
        _ => Ok(None),
    }
}

// ── definition ──────────────────────────────────────────────────────────────────────────

/// One narrative section of the `definition` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionSectionRow {
    /// Section heading.
    pub title: String,
    /// Section body text.
    pub body: String,
}

/// One governed asset supporting the `definition` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionAssetRow {
    /// Asset title.
    pub title: String,
    /// Asset kind.
    pub kind: String,
    /// Asset status.
    pub status: String,
    /// Optional route or https link.
    pub url: Option<String>,
}

/// One intermediate output of the `definition` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionOutputRow {
    /// Output title.
    pub title: String,
    /// Optional note.
    pub note: Option<String>,
}

/// The live rows behind a `definition` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefinitionRow {
    /// Surface heading.
    pub title: String,
    /// Optional executive summary.
    pub summary: Option<String>,
    /// Narrative sections.
    pub sections: Vec<DefinitionSectionRow>,
    /// Supporting governed assets.
    pub assets: Vec<DefinitionAssetRow>,
    /// Optional WBS summary.
    pub wbs_summary: Option<String>,
    /// The outputs the definition commits to.
    pub outputs: Vec<DefinitionOutputRow>,
    /// Optional pending `project_request.definition` approval id.
    pub approval_id: Option<String>,
}

#[derive(sqlx::FromRow)]
struct AssetRecord {
    title: String,
    kind: String,
    status: String,
    url: Option<String>,
}

async fn definition_assets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project: Option<Uuid>,
    programme: Option<Uuid>,
    request: Option<Uuid>,
) -> Result<Vec<DefinitionAssetRow>, SurfaceStoreError> {
    let rows: Vec<AssetRecord> = sqlx::query_as(
        "SELECT g.title, g.kind, g.status,
                COALESCE(NULLIF(btrim(g.meta->>'url'), ''),
                         NULLIF(btrim(g.links->>'url'), '')) AS url
           FROM governed_asset g
          WHERE g.tenant_id = $1
            AND g.status <> 'archived'
            AND (
                ($2::uuid IS NOT NULL AND g.project_id = $2)
             OR ($3::uuid IS NOT NULL AND (g.links->>'programme_id' = $3::text
                                           OR g.meta->>'programme_id' = $3::text))
             OR ($4::uuid IS NOT NULL AND (g.links->>'project_request_id' = $4::text
                                           OR g.meta->>'project_request_id' = $4::text
                                           OR g.links->>'request_id' = $4::text
                                           OR g.meta->>'request_id' = $4::text))
            )
          ORDER BY g.updated_at DESC, g.id
          LIMIT 50",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(programme)
    .bind(request)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DefinitionAssetRow {
            title: row.title,
            kind: row.kind,
            status: row.status,
            url: safe_url(row.url),
        })
        .collect())
}

async fn definition_wbs_summary_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project: Option<Uuid>,
) -> Result<Option<String>, SurfaceStoreError> {
    let Some(project_id) = project else {
        return Ok(None);
    };
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok((count > 0).then(|| format!("{count} WBS nodes")))
}

/// The pending `project_request.definition` approval linked to a request, newest first.
///
/// The linkage is the request alone (`meta.project_request_id` or `meta.request_id`): a
/// project/programme subject resolves its originating request first (see
/// [`definition_request_for_scope_tx`]), so an approval that merely shares a `project_id` with
/// a sibling request's approval can never be read as this request's.
async fn definition_approval_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request: Option<Uuid>,
) -> Result<Option<String>, SurfaceStoreError> {
    let Some(request) = request else {
        return Ok(None);
    };
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id
           FROM approval
          WHERE tenant_id = $1
            AND kind = 'project_request.definition'
            AND status = 'pending'
            AND (meta->>'project_request_id' = $2::text OR meta->>'request_id' = $2::text)
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(request)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id.map(|id| id.to_string()))
}

/// The request that became `scope_kind`/`scope_id`, so a post-promote `project` or `programme`
/// subject can list the definition assets and approval the request owns.
///
/// A scope can have several linked requests; resolution is deterministic across all of them:
/// a request with a pending `project_request.definition` approval wins first, then the newest
/// linked request (`updated_at DESC, id DESC`), so an older request's pending approval is never
/// hidden behind a newer request with none (CD-5.9). A `project_request` subject is resolved
/// directly by that request (see [`read_definition_tx`]), never through this scope lookup.
async fn definition_request_for_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope_kind: &str,
    scope_id: Uuid,
) -> Result<Option<Uuid>, SurfaceStoreError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT r.id
           FROM project_request r
          WHERE r.tenant_id = $1
            AND (
                (r.scope_kind = $2 AND r.scope_id = $3)
             OR ($2 = 'project' AND r.project_id = $3)
            )
          ORDER BY EXISTS (
              SELECT 1
                FROM approval a
               WHERE a.tenant_id = r.tenant_id
                 AND a.kind = 'project_request.definition'
                 AND a.status = 'pending'
                 AND (a.meta->>'project_request_id' = r.id::text
                      OR a.meta->>'request_id' = r.id::text)
          ) DESC,
          r.updated_at DESC,
          r.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(scope_kind)
    .bind(scope_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id)
}

/// Void the pending `project_request.definition` approval of a request (a revision supersedes
/// the previous draft). Returns the voided approval id when one was pending.
pub async fn void_pending_definition_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
) -> Result<Option<Uuid>, SurfaceStoreError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE approval
            SET status = 'voided', version = version + 1, updated_at = now()
          WHERE tenant_id = $1
            AND id = (
                SELECT id
                  FROM approval
                 WHERE tenant_id = $1
                   AND kind = 'project_request.definition'
                   AND status = 'pending'
                   AND (meta->>'project_request_id' = $2 OR meta->>'request_id' = $2)
                 ORDER BY created_at DESC, id DESC
                 LIMIT 1
            )
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(request_id.to_string())
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id)
}

fn definition_outputs_from_json(value: &Value) -> Vec<DefinitionOutputRow> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let mut outputs = Vec::new();
    for item in items {
        if let Some(title) = output_title(item).map(str::trim).filter(|t| !t.is_empty()) {
            outputs.push(DefinitionOutputRow {
                title: title.to_owned(),
                note: output_note(item),
            });
        }
    }
    outputs
}

#[derive(sqlx::FromRow)]
struct RequestDefinitionRecord {
    objective: Option<String>,
    outputs: Value,
    project_id: Option<Uuid>,
}

#[derive(sqlx::FromRow)]
struct ProjectDefinitionRecord {
    name: String,
    description: String,
}

#[derive(sqlx::FromRow)]
struct ProjectDefinitionDeliverable {
    name: String,
    description: String,
}

#[derive(sqlx::FromRow)]
struct ProgrammeDefinitionRecord {
    name: String,
}

/// Read the `definition` surface's live rows: the request/project/programme itself, the governed
/// assets linked to it, the WBS count, its outputs and any pending definition approval.
pub async fn read_definition_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
) -> Result<Option<DefinitionRow>, SurfaceStoreError> {
    match subject_kind {
        "project_request" => {
            let row: Option<RequestDefinitionRecord> = sqlx::query_as(
                "SELECT objective, outputs, project_id
                   FROM project_request
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            let objective = nonblank(row.objective);
            let title = objective
                .clone()
                .unwrap_or_else(|| "Project request definition".to_owned());
            let sections = objective
                .clone()
                .map(|body| {
                    vec![DefinitionSectionRow {
                        title: "Objective".to_owned(),
                        body,
                    }]
                })
                .unwrap_or_default();
            let outputs = definition_outputs_from_json(&row.outputs);
            // Request-scoped assets: only the governed assets linked to this request
            // (`links.project_request_id` / `meta.project_request_id` or `request_id`), never
            // every asset of a project the request happens to name. A request linked to a
            // project can share that `project_id` with a sibling request, so passing the project
            // column here would leak the sibling's assets onto this request-scoped surface (the
            // same rule the request-links-only approval lookup follows).
            let assets =
                definition_assets_tx(&mut *conn, tenant, None, None, Some(subject_id)).await?;
            let wbs_summary = definition_wbs_summary_tx(&mut *conn, tenant, row.project_id).await?;
            let approval_id =
                definition_approval_id_tx(&mut *conn, tenant, Some(subject_id)).await?;
            Ok(Some(DefinitionRow {
                title,
                summary: objective,
                sections,
                assets,
                wbs_summary,
                outputs,
                approval_id,
            }))
        }
        "project" => {
            let row: Option<ProjectDefinitionRecord> = sqlx::query_as(
                "SELECT name, description FROM project WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            let deliverables: Vec<ProjectDefinitionDeliverable> = sqlx::query_as(
                "SELECT name, description FROM project_deliverable
                  WHERE tenant_id = $1 AND project_id = $2
                  ORDER BY created_at, id",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_all(&mut *conn)
            .await?;
            let outputs = deliverables
                .into_iter()
                .map(|deliverable| DefinitionOutputRow {
                    title: deliverable.name,
                    note: nonblank(Some(deliverable.description)),
                })
                .collect();
            // A promoted project lists the definition assets and approval its originating request
            // owns (those rows link by `project_request_id`, not by the project column).
            let request_id =
                definition_request_for_scope_tx(&mut *conn, tenant, "project", subject_id).await?;
            let assets =
                definition_assets_tx(&mut *conn, tenant, Some(subject_id), None, request_id)
                    .await?;
            let wbs_summary =
                definition_wbs_summary_tx(&mut *conn, tenant, Some(subject_id)).await?;
            let approval_id = definition_approval_id_tx(&mut *conn, tenant, request_id).await?;
            Ok(Some(DefinitionRow {
                title: row.name,
                summary: nonblank(Some(row.description)),
                sections: Vec::new(),
                assets,
                wbs_summary,
                outputs,
                approval_id,
            }))
        }
        "programme" => {
            let row: Option<ProgrammeDefinitionRecord> =
                sqlx::query_as("SELECT name FROM programme WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(subject_id)
                    .fetch_optional(&mut *conn)
                    .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            // A promoted programme lists the definition assets and approval its originating
            // request owns, alongside any asset linking the programme directly.
            let request_id =
                definition_request_for_scope_tx(&mut *conn, tenant, "programme", subject_id)
                    .await?;
            let assets =
                definition_assets_tx(&mut *conn, tenant, None, Some(subject_id), request_id)
                    .await?;
            let approval_id = definition_approval_id_tx(&mut *conn, tenant, request_id).await?;
            Ok(Some(DefinitionRow {
                title: row.name,
                summary: None,
                sections: Vec::new(),
                assets,
                wbs_summary: None,
                outputs: Vec::new(),
                approval_id,
            }))
        }
        _ => Ok(None),
    }
}

// ── meeting ─────────────────────────────────────────────────────────────────────────────

/// One agenda item of the `meeting` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgendaItemRow {
    /// Item title.
    pub title: String,
    /// `open` or `closed`.
    pub status: String,
    /// Optional outcome summary.
    pub resolution: Option<String>,
}

/// One recorded position of the `meeting` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeetingPositionRow {
    /// Attendee label.
    pub attendee: String,
    /// The stance recorded.
    pub stance: String,
    /// Optional rationale.
    pub note: Option<String>,
}

/// The live rows behind a `meeting` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeetingRow {
    /// Meeting title (the meeting card's name).
    pub title: String,
    /// `scheduled | live | closed | cancelled`.
    pub status: String,
    /// The meeting id.
    pub meeting_id: Option<String>,
    /// Agenda items in order.
    pub agenda: Vec<AgendaItemRow>,
    /// Positions recorded so far.
    pub positions: Vec<MeetingPositionRow>,
}

#[derive(sqlx::FromRow)]
struct MeetingHeadRecord {
    id: Uuid,
    status: String,
    card_name: String,
}

#[derive(sqlx::FromRow)]
struct AgendaItemRecord {
    resolved_kind: String,
    resolved_id: Uuid,
    outcome: Option<String>,
    is_closed: bool,
    approval_gate: Option<String>,
    approval_description: Option<String>,
}

#[derive(sqlx::FromRow)]
struct MeetingPositionRecord {
    participant_kind: String,
    participant_id: Uuid,
    stance: String,
    rationale: String,
    user_label: Option<String>,
}

/// Read the `meeting` surface's live rows: the meeting itself, its agenda and live positions.
pub async fn read_meeting_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_id: Uuid,
) -> Result<Option<MeetingRow>, SurfaceStoreError> {
    let head: Option<MeetingHeadRecord> = sqlx::query_as(
        "SELECT m.id, m.status, c.name AS card_name
           FROM meeting m
           JOIN card c ON c.id = m.card_id AND c.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(subject_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(head) = head else {
        return Ok(None);
    };
    let agenda_rows: Vec<AgendaItemRecord> = sqlx::query_as(
        "SELECT a.resolved_kind,
                a.resolved_id,
                a.outcome,
                (a.closed_at IS NOT NULL) AS is_closed,
                ap.gate AS approval_gate,
                ap.meta->>'description' AS approval_description
           FROM meeting_agenda_item a
           LEFT JOIN approval ap
             ON ap.tenant_id = a.tenant_id
            AND ap.id = a.resolved_id
            AND a.resolved_kind = 'approval'
          WHERE a.tenant_id = $1 AND a.meeting_id = $2
          ORDER BY a.sequence, a.id",
    )
    .bind(tenant.as_uuid())
    .bind(subject_id)
    .fetch_all(&mut *conn)
    .await?;
    let agenda = agenda_rows
        .into_iter()
        .map(|item| {
            let description = item
                .approval_description
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty());
            let gate = item
                .approval_gate
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty());
            let title = description
                .or(gate)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{} {}", item.resolved_kind, item.resolved_id));
            let outcome = nonblank(item.outcome);
            let resolution = outcome
                .as_ref()
                .map(|outcome| format!("Outcome: {outcome}"));
            AgendaItemRow {
                title,
                status: if item.is_closed { "closed" } else { "open" }.to_owned(),
                resolution,
            }
        })
        .collect();
    let position_rows: Vec<MeetingPositionRecord> = sqlx::query_as(
        "SELECT p.participant_kind,
                p.participant_id,
                p.stance,
                p.rationale,
                COALESCE(NULLIF(BTRIM(u.display_name), ''), u.email) AS user_label
           FROM meeting_position p
           LEFT JOIN app_user u
             ON u.id = p.participant_id AND p.participant_kind = 'app_user'
          WHERE p.tenant_id = $1 AND p.meeting_id = $2 AND p.superseded_at IS NULL
          ORDER BY p.recorded_at, p.id",
    )
    .bind(tenant.as_uuid())
    .bind(subject_id)
    .fetch_all(&mut *conn)
    .await?;
    let positions = position_rows
        .into_iter()
        .map(|position| {
            let attendee = nonblank(position.user_label).unwrap_or_else(|| {
                format!("{}:{}", position.participant_kind, position.participant_id)
            });
            MeetingPositionRow {
                attendee,
                stance: position.stance,
                note: nonblank(Some(position.rationale)),
            }
        })
        .collect();
    let title = nonblank(Some(head.card_name)).unwrap_or_else(|| "Meeting".to_owned());
    Ok(Some(MeetingRow {
        title,
        status: head.status,
        meeting_id: Some(head.id.to_string()),
        agenda,
        positions,
    }))
}

// ── approval ────────────────────────────────────────────────────────────────────────────

/// Why a gate may not be decided: an approved change covers the ids its question names, so a
/// `change` gate without that question is not offered (anchor #4725). A new gate is the way forward
/// only for a pending gate that no run waits on: it would not resume the run.
fn question_refusal(
    gate: &str,
    question: Option<&str>,
    status: &str,
    run_id: Option<Uuid>,
) -> Option<String> {
    if gate.trim() != "change" || question.is_some_and(|text| !text.trim().is_empty()) {
        return None;
    }
    let mut refusal =
        "The question of this gate is missing, so it cannot be decided here.".to_owned();
    if status == "pending" && run_id.is_none() {
        refusal.push_str(" Request a new gate for the same change with a description.");
    }
    Some(refusal)
}

/// The live `approval` row behind an `approval` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalRow {
    /// The approval subject line.
    pub subject: String,
    /// The approval kind.
    pub kind: String,
    /// The decision the approver is asked to take.
    pub required_decision: String,
    /// Optional supporting detail.
    pub detail: Option<String>,
    /// The approval id carried in the action context.
    pub approval_id: Option<String>,
    /// Why the approval may not be decided, when it may not.
    pub refusal: Option<String>,
}

#[derive(sqlx::FromRow)]
struct ApprovalSurfaceRecord {
    id: Uuid,
    run_id: Option<Uuid>,
    gate: String,
    kind: String,
    status: String,
    meta: Value,
}

/// Read the `approval` surface's live row.
pub async fn read_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_id: Uuid,
) -> Result<Option<ApprovalRow>, SurfaceStoreError> {
    let row: Option<ApprovalSurfaceRecord> = sqlx::query_as(
        "SELECT id, run_id, gate, kind, status, meta
           FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(subject_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let description = row
        .meta
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let refusal = question_refusal(&row.gate, description.as_deref(), &row.status, row.run_id);
    let gate = row.gate.trim().to_owned();
    let kind = row.kind.trim().to_owned();
    let subject = description.unwrap_or_else(|| {
        if gate.is_empty() {
            kind.clone()
        } else {
            format!("{gate} gate")
        }
    });
    let proposed_answer = row
        .meta
        .get("proposed_answer")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let required_decision =
        proposed_answer.unwrap_or_else(|| format!("Decide the {gate} gate ({kind})"));
    let mut detail = format!("status: {}", row.status.trim());
    if let Some(target) = row
        .meta
        .get("target")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        detail.push_str(&format!("; target: {target}"));
    }
    Ok(Some(ApprovalRow {
        subject,
        kind,
        required_decision,
        detail: Some(detail),
        approval_id: Some(row.id.to_string()),
        refusal,
    }))
}

// ── outputs ─────────────────────────────────────────────────────────────────────────────

/// One deliverable of the `outputs` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliverableRow {
    /// Deliverable title.
    pub title: String,
    /// Optional kind.
    pub kind: Option<String>,
    /// Lifecycle status.
    pub status: String,
    /// Optional note.
    pub note: Option<String>,
    /// Optional route or https link.
    pub url: Option<String>,
}

/// The live rows behind an `outputs` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutputsRow {
    /// Surface heading.
    pub title: String,
    /// The deliverables in order.
    pub deliverables: Vec<DeliverableRow>,
}

#[derive(sqlx::FromRow)]
struct ProjectNameRecord {
    name: String,
}

#[derive(sqlx::FromRow)]
struct DeliverableSqlRecord {
    name: String,
    kind: String,
    status: String,
    description: String,
    meta: Value,
}

#[derive(sqlx::FromRow)]
struct RequestOutputsRecord {
    objective: Option<String>,
    outputs: Value,
}

fn outputs_deliverables(value: &Value) -> Vec<DeliverableRow> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let mut deliverables = Vec::new();
    for item in items {
        if let Some(title) = output_title(item).map(str::trim).filter(|t| !t.is_empty()) {
            let kind = match item {
                Value::Object(map) => map
                    .get("kind")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned),
                _ => None,
            };
            let url = match item {
                Value::Object(map) => {
                    safe_url(map.get("url").and_then(Value::as_str).map(str::to_owned))
                }
                _ => None,
            };
            deliverables.push(DeliverableRow {
                title: title.to_owned(),
                kind,
                status: "expected".to_owned(),
                note: output_note(item),
                url,
            });
        }
    }
    deliverables
}

/// Read the `outputs` surface's live rows: a project's deliverables (`project_deliverable`), a
/// request's requested outputs, or a promoted programme's outputs.
///
/// A programme's outputs stay on its linked request (`scope_kind = 'programme' AND scope_id =
/// <programme>`) after promotion, so the programme arm resolves that request deterministically
/// (pending-first then newest, via [`definition_request_for_scope_tx`]) and returns its
/// `outputs` as expected deliverables. An existing programme with no linked request (or empty
/// outputs) returns `Some` with an empty deliverable list, matching the project arm; only an
/// absent programme row returns `None`.
pub async fn read_outputs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
) -> Result<Option<OutputsRow>, SurfaceStoreError> {
    match subject_kind {
        "project" => {
            let project: Option<ProjectNameRecord> =
                sqlx::query_as("SELECT name FROM project WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(subject_id)
                    .fetch_optional(&mut *conn)
                    .await?;
            let Some(project) = project else {
                return Ok(None);
            };
            let rows: Vec<DeliverableSqlRecord> = sqlx::query_as(
                "SELECT name, kind, status, description, meta
                   FROM project_deliverable
                  WHERE tenant_id = $1 AND project_id = $2
                  ORDER BY created_at, id",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_all(&mut *conn)
            .await?;
            let deliverables = rows
                .into_iter()
                .map(|row| DeliverableRow {
                    title: row.name,
                    kind: nonblank(Some(row.kind)),
                    status: row.status,
                    note: nonblank(Some(row.description)),
                    url: safe_url(
                        row.meta
                            .get("url")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                    ),
                })
                .collect();
            Ok(Some(OutputsRow {
                title: project.name,
                deliverables,
            }))
        }
        "project_request" => {
            let row: Option<RequestOutputsRecord> = sqlx::query_as(
                "SELECT objective, outputs
                   FROM project_request
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            Ok(Some(OutputsRow {
                title: nonblank(row.objective).unwrap_or_else(|| "Deliverables".to_owned()),
                deliverables: outputs_deliverables(&row.outputs),
            }))
        }
        "programme" => {
            let programme: Option<ProgrammeDefinitionRecord> =
                sqlx::query_as("SELECT name FROM programme WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(subject_id)
                    .fetch_optional(&mut *conn)
                    .await?;
            let Some(programme) = programme else {
                return Ok(None);
            };
            // A promoted programme's outputs stay on the request that became it; resolve that
            // linked request pending-first then newest (the same rule the definition surface
            // uses) instead of inventing programme-level rows.
            let request_id =
                definition_request_for_scope_tx(&mut *conn, tenant, "programme", subject_id)
                    .await?;
            let outputs = match request_id {
                Some(request_id) => {
                    let row: Option<RequestOutputsRecord> = sqlx::query_as(
                        "SELECT objective, outputs
                           FROM project_request
                          WHERE tenant_id = $1 AND id = $2",
                    )
                    .bind(tenant.as_uuid())
                    .bind(request_id)
                    .fetch_optional(&mut *conn)
                    .await?;
                    row.map_or(Value::Null, |row| row.outputs)
                }
                None => Value::Null,
            };
            Ok(Some(OutputsRow {
                title: programme.name,
                deliverables: outputs_deliverables(&outputs),
            }))
        }
        _ => Ok(None),
    }
}

// ── progress ────────────────────────────────────────────────────────────────────────────

/// One work item of the `progress` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressItemRow {
    /// Work item title.
    pub title: String,
    /// Status.
    pub status: String,
    /// Optional detail.
    pub detail: Option<String>,
}

/// The live rows behind a `progress` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProgressRow {
    /// Surface heading.
    pub title: String,
    /// The work items in order.
    pub items: Vec<ProgressItemRow>,
    /// Optional route or https link.
    pub open_url: Option<String>,
}

#[derive(sqlx::FromRow)]
struct ProjectProgressRecord {
    name: String,
    status: String,
}

#[derive(sqlx::FromRow)]
struct ProgrammeProgressRecord {
    name: String,
    status: String,
}

#[derive(sqlx::FromRow)]
struct ProgressDeliverableRecord {
    name: String,
    status: String,
    description: String,
}

#[derive(sqlx::FromRow)]
struct RequestProgressRecord {
    objective: Option<String>,
    stage: String,
    external_ref: String,
}

/// Read the `progress` surface's live rows for a project, a project request or a programme.
///
/// * `project` — the project's `project_deliverable` rows (title, status, description), falling
///   back to one `Current phase` item carrying the project status when it has no deliverables;
///   `open_url` is `/projects/{id}`.
/// * `programme` — the programme's projects (`project.programme_id = id`, ordered by
///   `created_at, id`) as the work items, falling back to one `Current phase` item carrying the
///   programme status when it has no child projects (the same fallback shape as the project
///   arm); `open_url` is `/portfolio/{id}` (`apps/web/src/app.rs` route
///   `/portfolio/:programme_id`). Only an absent programme row returns `None`.
/// * `project_request` — the stored intake stage as one `Intake stage` item; `open_url` is
///   `None`.
pub async fn read_progress_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
) -> Result<Option<ProgressRow>, SurfaceStoreError> {
    match subject_kind {
        "project" => {
            let project: Option<ProjectProgressRecord> =
                sqlx::query_as("SELECT name, status FROM project WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(subject_id)
                    .fetch_optional(&mut *conn)
                    .await?;
            let Some(project) = project else {
                return Ok(None);
            };
            let rows: Vec<ProgressDeliverableRecord> = sqlx::query_as(
                "SELECT name, status, description
                   FROM project_deliverable
                  WHERE tenant_id = $1 AND project_id = $2
                  ORDER BY created_at, id",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_all(&mut *conn)
            .await?;
            let mut items: Vec<ProgressItemRow> = rows
                .into_iter()
                .map(|row| ProgressItemRow {
                    title: row.name,
                    status: row.status,
                    detail: nonblank(Some(row.description)),
                })
                .collect();
            if items.is_empty() {
                items.push(ProgressItemRow {
                    title: "Current phase".to_owned(),
                    status: project.status.clone(),
                    detail: None,
                });
            }
            Ok(Some(ProgressRow {
                title: project.name,
                items,
                open_url: Some(format!("/projects/{subject_id}")),
            }))
        }
        "programme" => {
            let programme: Option<ProgrammeProgressRecord> = sqlx::query_as(
                "SELECT name, status FROM programme WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(programme) = programme else {
                return Ok(None);
            };
            let rows: Vec<ProjectProgressRecord> = sqlx::query_as(
                "SELECT name, status
                   FROM project
                  WHERE tenant_id = $1 AND programme_id = $2
                  ORDER BY created_at, id",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_all(&mut *conn)
            .await?;
            let mut items: Vec<ProgressItemRow> = rows
                .into_iter()
                .map(|row| ProgressItemRow {
                    title: row.name,
                    status: row.status,
                    detail: None,
                })
                .collect();
            if items.is_empty() {
                items.push(ProgressItemRow {
                    title: "Current phase".to_owned(),
                    status: programme.status.clone(),
                    detail: None,
                });
            }
            Ok(Some(ProgressRow {
                title: programme.name,
                items,
                open_url: Some(format!("/portfolio/{subject_id}")),
            }))
        }
        "project_request" => {
            let row: Option<RequestProgressRecord> = sqlx::query_as(
                "SELECT objective, stage, external_ref
                   FROM project_request
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(row) = row else {
                return Ok(None);
            };
            Ok(Some(ProgressRow {
                title: nonblank(row.objective)
                    .unwrap_or_else(|| format!("Request {}", row.external_ref.trim())),
                items: vec![ProgressItemRow {
                    title: "Intake stage".to_owned(),
                    status: row.stage,
                    detail: None,
                }],
                open_url: None,
            }))
        }
        _ => Ok(None),
    }
}

// ── agent roster ────────────────────────────────────────────────────────────────────────

/// One conversational position of the `agent_roster` surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RosterPositionRow {
    /// The position id (UUID string).
    pub position_id: String,
    /// Position title.
    pub title: String,
    /// Optional job key.
    pub job_key: Option<String>,
    /// Optional scope label.
    pub scope: Option<String>,
}

/// The live rows behind an `agent_roster` surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentRosterRow {
    /// Surface heading.
    pub title: String,
    /// The tenant's askable positions, in order.
    pub positions: Vec<RosterPositionRow>,
}

/// Read the tenant's conversational positions (`store::copilot::conversational_positions_tx`).
pub async fn read_agent_roster_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<AgentRosterRow, SurfaceStoreError> {
    let agents = crate::copilot::conversational_positions_tx(&mut *conn, tenant)
        .await
        .map_err(|error| match error {
            crate::copilot::SeatError::Database(error) => SurfaceStoreError::Database(error),
            other => SurfaceStoreError::Roster(other.to_string()),
        })?;
    Ok(AgentRosterRow {
        title: "Agents".to_owned(),
        positions: agents
            .into_iter()
            .map(|agent| RosterPositionRow {
                position_id: agent.position_id.to_string(),
                title: agent.title,
                job_key: Some(agent.job_key),
                scope: Some(match agent.scope.id {
                    Some(id) => format!("{}:{id}", agent.scope.kind),
                    None => agent.scope.kind,
                }),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_surface_id_is_kind_subject_kind_and_id() {
        let id = Uuid::nil();
        assert_eq!(
            surface_id("intake", "project_request", id),
            format!("intake:project_request:{id}")
        );
    }

    #[test]
    fn the_shared_surface_ref_validates_the_subject_vocabulary() {
        let id = Uuid::nil();
        let pointer = surface_ref("definition", "project_request", id).expect("a valid pointer");
        assert_eq!(
            pointer.surface_id,
            format!("definition:project_request:{id}")
        );
        assert_eq!(pointer.kind, "definition");
        assert_eq!(pointer.subject_kind, "project_request");
        assert_eq!(pointer.subject_id, id);
        assert!(surface_ref("definition", "not_a_subject", id).is_none());
        assert!(surface_ref("  ", "project_request", id).is_none());
    }

    #[test]
    fn outputs_normalise_strings_and_objects() {
        let value = json!([
            "Business case",
            {"title": "Delivery plan", "note": "one page"},
            {"name": "Runbook"},
            {"unrelated": true},
            "",
        ]);
        assert_eq!(
            normalise_output_names(&value),
            vec!["Business case", "Delivery plan", "Runbook"]
        );
        assert_eq!(
            definition_outputs_from_json(&value),
            vec![
                DefinitionOutputRow {
                    title: "Business case".to_owned(),
                    note: None,
                },
                DefinitionOutputRow {
                    title: "Delivery plan".to_owned(),
                    note: Some("one page".to_owned()),
                },
                DefinitionOutputRow {
                    title: "Runbook".to_owned(),
                    note: None,
                },
            ]
        );
    }

    #[test]
    fn selected_output_names_keeps_only_the_selected_rows() {
        let value = json!([
            "Business case",
            {"name": "Delivery plan", "selected": true},
            {"name": "Dropped", "selected": false},
            {"title": "Runbook"}
        ]);
        assert_eq!(
            selected_output_names(&value),
            Ok(vec![
                "Business case".to_owned(),
                "Delivery plan".to_owned(),
                "Runbook".to_owned()
            ])
        );
        assert_eq!(selected_output_names(&json!([])), Ok(Vec::new()));
        assert!(selected_output_names(&json!("not-an-array")).is_err());
        assert!(selected_output_names(&json!([{"selected": true}])).is_err());
        assert!(selected_output_names(&json!([{"name": "A", "selected": "yes"}])).is_err());
    }

    #[test]
    fn outputs_deliverables_marks_requested_outputs_expected() {
        let value = json!([
            "Business case",
            {"title": "Delivery plan", "note": "one page", "kind": "document"},
            {"name": "Runbook"},
        ]);
        assert_eq!(
            outputs_deliverables(&value),
            vec![
                DeliverableRow {
                    title: "Business case".to_owned(),
                    kind: None,
                    status: "expected".to_owned(),
                    note: None,
                    url: None,
                },
                DeliverableRow {
                    title: "Delivery plan".to_owned(),
                    kind: Some("document".to_owned()),
                    status: "expected".to_owned(),
                    note: Some("one page".to_owned()),
                    url: None,
                },
                DeliverableRow {
                    title: "Runbook".to_owned(),
                    kind: None,
                    status: "expected".to_owned(),
                    note: None,
                    url: None,
                },
            ]
        );
    }

    #[test]
    fn unsafe_urls_are_dropped() {
        assert_eq!(
            safe_url(Some("/projects/1".to_owned())),
            Some("/projects/1".to_owned())
        );
        assert_eq!(
            safe_url(Some("https://example.com/a".to_owned())),
            Some("https://example.com/a".to_owned())
        );
        assert_eq!(
            safe_url(Some("http://example.com/a".to_owned())),
            Some("http://example.com/a".to_owned())
        );
        assert_eq!(safe_url(Some("javascript:alert(1)".to_owned())), None);
        assert_eq!(safe_url(Some("//evil.example/x".to_owned())), None);
        assert_eq!(safe_url(Some("/\\evil.example/x".to_owned())), None);
        assert_eq!(safe_url(Some("/a b".to_owned())), None);
        assert_eq!(safe_url(Some("".to_owned())), None);
        assert_eq!(safe_url(None), None);
    }

    #[test]
    fn only_the_eight_subject_tables_are_whitelisted() {
        for kind in [
            "project",
            "programme",
            "portfolio",
            "card",
            "approval",
            "meeting",
            "project_request",
            "authoring_intake",
        ] {
            assert!(subject_table(kind).is_some(), "{kind}");
        }
        assert!(subject_table("drop table").is_none());
        assert!(subject_table("").is_none());
    }
}
