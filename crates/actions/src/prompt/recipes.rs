#![forbid(unsafe_code)]
//! `prompt_recipes.create` · `.get` · `.list` · `.activate` · `.retire` · `.discard` · `.diff`
//! (S21 step 3, #15).
//!
//! A recipe version is immutable. `create` is the only way a version appears and it always
//! produces a `draft`; `activate` runs the deterministic prompt-audit gate, retires the key's
//! current active row and activates the target in one transaction; `retire` stops new runs
//! pinning a version without deleting its history; `discard` deletes a draft and nothing else.
//! A run resolves only an `active` row (`crate::prompt::resolve`), so the lifecycle is the gate.
//! `discard` is a destructive action: it hard-deletes a `draft` row, so the invoke boundary
//! requires an approved approval whose target is that exact recipe version (SPEC_V2 §11.4).
//!
//! Every mutation is authorized by `prompts:write` and audited by the ordinary
//! `action_invocation` row; no separate audit table exists. The selector is validated by the
//! store's canonical `validate_new_prompt`, not by the database: `prompt_section.selector` is an
//! object, but only the source knows whether `{kinds, limit, include_digest}` or `{query, top_k}`
//! is meaningful. The store reports the 0-based section index with each selector error.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::prompt::PromptSource;
use conveyor_domain::prompt_diff::{PromptDiff, diff_definitions};
use conveyor_store as store;
use conveyor_store::prompt::{PromptRecord, PromptStoreError};

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};
use crate::views::{Page, PageIn};

/// One section in a create request.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptSectionIn {
    /// 1-based position; unique within the recipe.
    pub position: i32,
    /// `system | process | capability | role | knowledge | memory | project_card`.
    pub source_kind: String,
    /// Whether a compile with no source refuses by name.
    #[serde(default)]
    pub required: bool,
    /// The literal text, for `system` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// The selection config for `knowledge` or `memory`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<Value>,
    /// The section's own character ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_chars: Option<u32>,
}

/// `prompt_recipes.create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptCreateIn {
    /// The recipe key (`^[a-z][a-z0-9_]*$`).
    pub key: String,
    /// The human title.
    pub title: String,
    /// The whole-prompt character ceiling; absent means unbounded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_chars: Option<u32>,
    /// The recipe's sections.
    pub sections: Vec<PromptSectionIn>,
}

/// `prompt_recipes.get`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptGetIn {
    /// The recipe key.
    pub key: String,
    /// An exact version; absent means the key's active version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i32>,
}

/// `prompt_recipes.list`'s input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PromptListIn {
    /// Restrict to one key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Restrict to one status (`draft | active | retired`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// CONTRACT §6's page envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `prompt_recipes.retire` and `.discard`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptVersionIn {
    /// The recipe key.
    pub key: String,
    /// The exact version.
    pub version: i32,
}

/// `prompt_recipes.activate`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptActivateIn {
    /// The recipe key.
    pub key: String,
    /// The exact version.
    pub version: i32,
    /// Activate despite high-confidence prompt-audit findings. When a blocking finding is
    /// overridden, the acknowledgement is recorded in an `audit_event`.
    #[serde(default)]
    pub acknowledge_findings: bool,
    /// Why this activation supersedes the key's current active version. Recorded on the retired
    /// row as its `deprecation_note` (trimmed; empty or whitespace is treated as absent; at most
    /// 2,000 characters after trimming).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecation_note: Option<String>,
}

/// `prompt_recipes.diff`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptDiffIn {
    /// The recipe key.
    pub key: String,
    /// The left-hand version.
    pub from_version: i32,
    /// The right-hand version.
    pub to_version: i32,
}

/// One section in a response.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptSectionOut {
    /// 1-based position.
    pub position: i32,
    /// The source kind, as stored.
    pub source_kind: String,
    /// Whether it is required.
    pub required: bool,
    /// The literal text, for `system`.
    pub template: String,
    /// The selection config.
    pub selector: Value,
    /// Its own character ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_chars: Option<u32>,
}

/// A recipe version in a response.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptOut {
    /// The recipe key.
    pub key: String,
    /// The version.
    pub version: i32,
    /// `draft | active | retired`.
    pub status: String,
    /// The human title.
    pub title: String,
    /// The sections, in position order.
    pub sections: Vec<PromptSectionOut>,
    /// The whole-prompt character ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_chars: Option<u32>,
    /// The row id of the version that replaced this retired row, when a successor superseded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<Uuid>,
    /// Why this version was retired, recorded when a successor superseded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecation_note: Option<String>,
}

/// One catalogue row in `prompt_recipes.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PromptSummaryOut {
    /// The recipe key.
    pub key: String,
    /// The version.
    pub version: i32,
    /// The human title.
    pub title: String,
    /// `draft | active | retired`.
    pub status: String,
    /// When the version was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
    /// The row id of the version that replaced this retired row, when a successor superseded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<Uuid>,
    /// Why this version was retired, recorded when a successor superseded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecation_note: Option<String>,
}

/// Create the next version of a key as a draft.
#[crate::action(
    name = "prompt_recipes.create",
    version = 1,
    kind = "internal",
    scopes = ["prompts:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_recipes_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptCreateIn,
) -> Result<HandlerOutput<PromptOut>, ActionError> {
    if !valid_key(&input.key) {
        return Err(invalid(
            "key",
            "invalid_value",
            "a recipe key is lower-case ASCII letters, digits and underscores, starting with a letter",
        ));
    }
    if input.title.trim().is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if input.sections.is_empty() {
        return Err(invalid(
            "sections",
            "required",
            "a recipe needs at least one section",
        ));
    }
    if input.budget_chars == Some(0) {
        return Err(invalid(
            "budget_chars",
            "invalid_value",
            "a character ceiling must be at least 1",
        ));
    }
    if input
        .budget_chars
        .is_some_and(|budget| budget > i32::MAX as u32)
    {
        return Err(invalid(
            "budget_chars",
            "invalid_value",
            "a character ceiling must be at most 2147483647",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut sections = Vec::with_capacity(input.sections.len());
    for (index, section) in input.sections.into_iter().enumerate() {
        if section.position < 1 {
            return Err(invalid(
                &format!("sections[{index}].position"),
                "invalid_value",
                "position starts at 1",
            ));
        }
        if !seen.insert(section.position) {
            return Err(invalid(
                &format!("sections[{index}].position"),
                "duplicate",
                "two sections share a position",
            ));
        }
        sections.push(section_of(section, index)?);
    }
    let record = store::prompt::create_prompt_tx(
        &mut *tx,
        ctx.tenant,
        &store::prompt::NewPrompt {
            key: input.key,
            title: input.title.trim().to_owned(),
            budget_chars: input.budget_chars,
            sections,
        },
    )
    .await
    .map_err(|error| recipe_error(error, "prompt_recipes.create"))?;
    Ok(HandlerOutput::created(prompt_out(&record)))
}

/// One version by key, or the key's active version.
#[crate::action(
    name = "prompt_recipes.get",
    version = 1,
    kind = "internal",
    scopes = ["prompts:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_recipes_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptGetIn,
) -> Result<PromptOut, ActionError> {
    let record =
        store::prompt::get_prompt_by_key_tx(&mut *tx, ctx.tenant, &input.key, input.version)
            .await
            .map_err(|error| recipe_error(error, "prompt_recipes.get"))?
            .ok_or_else(not_found)?;
    Ok(prompt_out(&record))
}

/// One page of catalogue rows.
#[crate::action(
    name = "prompt_recipes.list",
    version = 1,
    kind = "internal",
    scopes = ["prompts:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_recipes_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptListIn,
) -> Result<Page<PromptSummaryOut>, ActionError> {
    let status = input.status.as_deref().map(parse_status).transpose()?;
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let limit = store::actions::clamp_limit(input.page.limit);
    // One extra row decides whether a next page exists; it is not returned.
    let mut rows = store::prompt::list_prompts_tx(
        &mut *tx,
        ctx.tenant,
        input.key.as_deref(),
        status,
        cursor
            .as_ref()
            .map(|(key, version)| (key.as_str(), *version)),
        limit + 1,
    )
    .await
    .map_err(|error| recipe_error(error, "prompt_recipes.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(cursor_of)
    } else {
        None
    };
    Ok(Page {
        items: rows
            .into_iter()
            .map(|row| PromptSummaryOut {
                key: row.key,
                version: row.version,
                title: row.title,
                status: row.status,
                created_at: row.created_at,
                updated_at: row.updated_at,
                superseded_by: row.superseded_by,
                deprecation_note: row.deprecation_note,
            })
            .collect(),
        next_cursor,
    })
}

/// The most overridden findings embedded in one acknowledgement `audit_event`.
///
/// The event details are capped at [`store::audit::MAX_DETAILS_BYTES`] (8 KiB); every finding
/// embeds a 64-character digest and a location, so ~55+ findings overflow the cap and would turn
/// a valid activation into a 500. The event carries the first 20 findings plus the total and the
/// omitted count, and stops early when the serialized details approach the cap.
const ACKNOWLEDGED_FINDINGS_LIMIT: usize = 20;

/// The character ceiling on a trimmed `deprecation_note` passed to `prompt_recipes.activate`.
///
/// The note records why one version superseded another: a short paragraph, not a document. The
/// cap matches the other 2,000-character input caps in this crate
/// (`studio::proposal::MAX_INTENT_CHARS`) and bounds the retired row's stored text and every
/// response that returns it. Counted in characters (`chars().count()`), not UTF-8 bytes, so
/// non-ASCII notes are not penalised.
const MAX_DEPRECATION_NOTE_CHARS: usize = 2_000;

/// Activate one version, retiring the key's current active version in the same transaction.
///
/// The deterministic prompt-audit gate runs over the exact target version first. A high
/// confidence finding refuses with `422 prompt_audit_findings` unless `acknowledge_findings`
/// is true; an overridden block writes an `audit_event` naming the findings it overrode.
#[crate::action(
    name = "prompt_recipes.activate",
    version = 1,
    kind = "internal",
    scopes = ["prompts:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_recipes_activate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptActivateIn,
) -> Result<HandlerOutput<PromptOut>, ActionError> {
    if let Some(note) = input.deprecation_note.as_deref().map(str::trim)
        && !note.is_empty()
        && note.chars().count() > MAX_DEPRECATION_NOTE_CHARS
    {
        return Err(invalid(
            "deprecation_note",
            "too_long",
            format!("a deprecation note must be at most {MAX_DEPRECATION_NOTE_CHARS} characters"),
        ));
    }
    let target = store::prompt::get_prompt_tx(&mut *tx, ctx.tenant, &input.key, input.version)
        .await
        .map_err(|error| recipe_error(error, "prompt_recipes.activate"))?
        .ok_or_else(not_found)?;
    if target.status == "active" {
        return Err(recipe_error(
            PromptStoreError::AlreadyActive,
            "prompt_recipes.activate",
        ));
    }
    let check = crate::prompt_audit::audits::recipe_check(&target);
    let blocking: Vec<_> = check
        .findings
        .iter()
        .filter(|finding| finding.confidence == "high")
        .collect();
    if check.blocking && !input.acknowledge_findings {
        let errors = blocking
            .iter()
            .map(|finding| FieldError {
                field: section_field(&target, &finding.location),
                code: finding.pattern.clone(),
                detail: format!("{}: {}", finding.location, finding.why_obsolete),
            })
            .collect();
        let locations: Vec<&str> = blocking
            .iter()
            .map(|finding| finding.location.as_str())
            .collect();
        return Err(ActionError::new(
            422,
            "prompt_audit_findings",
            format!(
                "the recipe has high-confidence prompt-audit findings at {}; fix them, or activate with acknowledge_findings=true",
                locations.join(", ")
            ),
        )
        .with_errors(errors));
    }
    if check.blocking && input.acknowledge_findings {
        let total = blocking.len();
        let mut findings: Vec<Value> = Vec::new();
        for finding in blocking.iter().take(ACKNOWLEDGED_FINDINGS_LIMIT) {
            findings.push(json!({
                "location": finding.location,
                "pattern": finding.pattern,
                "confidence": finding.confidence,
                "section_sha256": section_sha_for(&target, &finding.location).unwrap_or_default(),
            }));
            let candidate = json!({
                "key": input.key,
                "version": input.version,
                "findings_total": total,
                "findings_omitted": total - findings.len(),
                "findings": &findings,
            });
            if serde_json::to_vec(&candidate)
                .is_ok_and(|bytes| bytes.len() > store::audit::MAX_DETAILS_BYTES)
            {
                findings.pop();
                break;
            }
        }
        let omitted = total - findings.len();
        let mut entry = store::AuditEntry::service("prompt_recipes.activate", "ok");
        entry.actor_id = Some(ctx.actor_id);
        entry.actor_kind = ctx.actor_kind.clone();
        entry.request_id = ctx.request_id.clone();
        entry.resource_type = Some("prompt".to_owned());
        entry.resource_id = Some(target.id);
        entry.details = json!({
            "key": input.key,
            "version": input.version,
            "findings_total": total,
            "findings_omitted": omitted,
            "findings": findings,
        });
        store::audit::record(&mut *tx, ctx.tenant, &entry)
            .await
            .map_err(|error| {
                tracing::error!(%error, "record the prompt-audit acknowledgement");
                ActionError::internal()
            })?;
    }
    let record = store::prompt::activate_prompt_tx(
        &mut *tx,
        ctx.tenant,
        &input.key,
        input.version,
        input.deprecation_note.as_deref(),
    )
    .await
    .map_err(|error| recipe_error(error, "prompt_recipes.activate"))?;
    Ok(HandlerOutput::ok(prompt_out(&record)))
}

/// Retire one version. A retired pin stays readable; a new run may not resolve it.
#[crate::action(
    name = "prompt_recipes.retire",
    version = 1,
    kind = "internal",
    scopes = ["prompts:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_recipes_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptVersionIn,
) -> Result<HandlerOutput<PromptOut>, ActionError> {
    let record = store::prompt::retire_prompt_tx(&mut *tx, ctx.tenant, &input.key, input.version)
        .await
        .map_err(|error| recipe_error(error, "prompt_recipes.retire"))?;
    Ok(HandlerOutput::ok(prompt_out(&record)))
}

/// `prompt_recipes.discard`'s approval target: the recipe version the gate authorises, computed
/// from the input alone. The version is part of the target so an approval for one version can
/// never authorise deleting another.
fn target_prompt_recipes_discard(input: &PromptVersionIn) -> Result<String, String> {
    Ok(format!("prompt/{}/{}", input.key, input.version))
}

/// Delete a `draft` version. Active and retired versions are refused with `409`.
///
/// The handler hard-deletes a `prompt` row (`discard_prompt_tx`), so this is a destructive
/// action (SPEC_V2 §11.4): the invoke boundary requires an approved approval whose `meta.target`
/// is `prompt/{key}/{version}`. Only a `draft` can be deleted — active and retired versions are
/// refused `409 prompt.not_draft`, so catalogue history and every version a run can pin survive,
/// and an applied finding keeps its row (`applied_prompt_id` is `ON DELETE SET NULL`). The gate
/// itself is the engine's (`enforce_destructive_gate`): policy default `required` /
/// `forbidden`, evidence or an explicit audited waiver on `approvals.request`, and the
/// requester's own decision refused by the store.
#[crate::action(
    name = "prompt_recipes.discard",
    version = 1,
    kind = "internal",
    scopes = ["prompts:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_prompt_recipes_discard",
)]
async fn prompt_recipes_discard(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptVersionIn,
) -> Result<HandlerOutput<PromptOut>, ActionError> {
    let record = store::prompt::discard_prompt_tx(&mut *tx, ctx.tenant, &input.key, input.version)
        .await
        .map_err(|error| recipe_error(error, "prompt_recipes.discard"))?;
    Ok(HandlerOutput::ok(prompt_out(&record)))
}

/// Compare two versions of one recipe.
#[crate::action(
    name = "prompt_recipes.diff",
    version = 1,
    kind = "internal",
    scopes = ["prompts:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn prompt_recipes_diff(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PromptDiffIn,
) -> Result<PromptDiff, ActionError> {
    let from = store::prompt::get_prompt_tx(&mut *tx, ctx.tenant, &input.key, input.from_version)
        .await
        .map_err(|error| recipe_error(error, "prompt_recipes.diff"))?
        .ok_or_else(not_found)?;
    let to = store::prompt::get_prompt_tx(&mut *tx, ctx.tenant, &input.key, input.to_version)
        .await
        .map_err(|error| recipe_error(error, "prompt_recipes.diff"))?
        .ok_or_else(not_found)?;
    Ok(diff_definitions(&from.definition, &to.definition))
}

fn valid_key(key: &str) -> bool {
    let mut bytes = key.bytes();
    matches!(bytes.next(), Some(first) if first.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

fn section_of(
    section: PromptSectionIn,
    index: usize,
) -> Result<store::prompt::NewPromptSection, ActionError> {
    let field = |name: &str| format!("sections[{index}].{name}");
    let source = PromptSource::parse(&section.source_kind).ok_or_else(|| {
        invalid(
            &field("source_kind"),
            "invalid_value",
            "unknown section source kind",
        )
    })?;
    let template = section.template.unwrap_or_default();
    if source == PromptSource::System && template.trim().is_empty() {
        return Err(invalid(
            &field("template"),
            "required",
            "a system section must carry its text",
        ));
    }
    if source != PromptSource::System && !template.trim().is_empty() {
        return Err(invalid(
            &field("template"),
            "invalid_value",
            "only a system section carries template text",
        ));
    }
    // The selector itself is validated once, by the store's `validate_new_prompt`; only the
    // section's budget bounds are action-level checks.
    let selector = section.selector.unwrap_or_else(|| json!({}));
    if section.budget_chars == Some(0) {
        return Err(invalid(
            &field("budget_chars"),
            "invalid_value",
            "a budget must be greater than 0",
        ));
    }
    if section
        .budget_chars
        .is_some_and(|budget| budget > i32::MAX as u32)
    {
        return Err(invalid(
            &field("budget_chars"),
            "invalid_value",
            "a budget must be at most 2147483647",
        ));
    }
    Ok(store::prompt::NewPromptSection {
        position: section.position,
        source,
        required: section.required,
        template,
        selector,
        budget_chars: section.budget_chars,
    })
}

/// The 0-based index into `sections` of the section named by a `recipe:` finding location.
fn section_index(record: &PromptRecord, location: &str) -> Option<usize> {
    let position = location.rsplit_once('#')?.1.parse::<i32>().ok()?;
    record
        .definition
        .sections
        .iter()
        .position(|section| section.position == position)
}

fn section_field(record: &PromptRecord, location: &str) -> String {
    match section_index(record, location) {
        Some(index) => format!("sections[{index}]"),
        None => "sections".to_owned(),
    }
}

fn section_sha_for(record: &PromptRecord, location: &str) -> Option<String> {
    let section = record
        .definition
        .sections
        .get(section_index(record, location)?)?;
    Some(crate::spec::sha256_hex(section.template.as_bytes()))
}

fn prompt_out(record: &store::prompt::PromptRecord) -> PromptOut {
    PromptOut {
        key: record.definition.key.clone(),
        version: record.definition.version,
        status: record.status.clone(),
        title: record.definition.title.clone(),
        sections: record
            .definition
            .sections
            .iter()
            .map(|section| PromptSectionOut {
                position: section.position,
                source_kind: section.source.as_str().to_owned(),
                required: section.required,
                template: section.template.clone(),
                selector: section.selector.clone(),
                budget_chars: section.budget_chars,
            })
            .collect(),
        budget_chars: record.definition.budget_chars,
        superseded_by: record.superseded_by,
        deprecation_note: record.deprecation_note.clone(),
    }
}

/// The cursor a `prompt_recipes.list` page hands back: `["<key>", version]`.
///
/// The listing's sort key is `(key ASC, version DESC)`, and a key gains versions while a client
/// pages, so the pair — not the key alone — is what makes the cursor stable.
pub(crate) fn cursor_of(record: &store::prompt::PromptSummary) -> String {
    serde_json::to_string(&(record.key.as_str(), record.version))
        .unwrap_or_else(|_| String::from("[]"))
}

/// Decode a `prompt_recipes.list` cursor.
pub(crate) fn decode_cursor(cursor: Option<&str>) -> Result<Option<(String, i32)>, ActionError> {
    let Some(raw) = cursor else {
        return Ok(None);
    };
    let pair = serde_json::from_str::<(String, i32)>(raw).map_err(|_| invalid_cursor())?;
    if pair.0.is_empty() || pair.1 < 1 {
        return Err(invalid_cursor());
    }
    Ok(Some(pair))
}

fn invalid_cursor() -> ActionError {
    invalid(
        "cursor",
        "invalid_cursor",
        "a prompt cursor is the [key, version] pair the last page returned",
    )
}

fn parse_status(raw: &str) -> Result<&'static str, ActionError> {
    match raw {
        "draft" => Ok("draft"),
        "active" => Ok("active"),
        "retired" => Ok("retired"),
        _ => Err(invalid(
            "status",
            "invalid_value",
            "status is draft, active or retired",
        )),
    }
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn not_found() -> ActionError {
    ActionError::new(404, "prompt.not_found", "no prompt version in this tenant")
}

fn recipe_error(error: PromptStoreError, action: &str) -> ActionError {
    match error {
        PromptStoreError::NotFound => not_found(),
        PromptStoreError::AlreadyActive => ActionError::new(
            409,
            "prompt.already_active",
            "the version is already active",
        ),
        PromptStoreError::AlreadyRetired => ActionError::new(
            409,
            "prompt.already_retired",
            "the version is already retired",
        ),
        PromptStoreError::DraftExists { key, version } => ActionError::new(
            409,
            "prompt.draft_exists",
            format!(
                "{key} already has a draft at version {version}; activate or discard it before creating the next version"
            ),
        ),
        PromptStoreError::NotDraft(status) => ActionError::new(
            409,
            "prompt.not_draft",
            format!("only a draft version can be discarded; this version is {status}"),
        ),
        PromptStoreError::Conflict => ActionError::new(
            409,
            "prompt.conflict",
            "a concurrent write won the race; read the catalogue and retry",
        ),
        PromptStoreError::Selector(error) => match error.section_index {
            Some(index) => invalid(
                &format!("sections[{index}].selector"),
                "invalid_value",
                error.message,
            ),
            None => invalid("selector", "invalid_value", error.message),
        },
        PromptStoreError::NoSections => invalid(
            "sections",
            "required",
            "a recipe needs at least one section",
        ),
        PromptStoreError::BudgetOutOfRange { .. } => invalid(
            "budget_chars",
            "invalid_value",
            "a character ceiling must be at most 2147483647",
        ),
        PromptStoreError::DuplicateSection { kind, position } => invalid(
            "sections",
            "duplicate",
            format!("section {position} repeats a {kind} section; a recipe may carry at most one"),
        ),
        PromptStoreError::UnknownSource { .. } | PromptStoreError::Memory(_) => {
            ActionError::internal()
        }
        PromptStoreError::Db(error) => {
            tracing::error!(%error, action, "the prompt catalogue write failed");
            ActionError::internal()
        }
    }
}
