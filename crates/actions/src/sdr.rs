#![forbid(unsafe_code)]
//! Wave E.1 — the conversational SDR local action family (merqi, ruling 26 local lift).
//!
//! Five actions over the existing transcript store and the existing lead qualification/handover
//! seam; no second conversation store, no outbound send, no external CRM:
//!
//! * `sdr.policy_set` / `sdr.policy_get` — the tenant's SDR conversation policy: the
//!   weighted-criteria qualification threshold, the channels the SDR accepts and the criterion
//!   keys the qualification loop requires. `no_outbound_send` is fixed true.
//! * `sdr.conversation_export` — exports one conversation and its ordered turns from the
//!   `conversation` / `conversation_turn` tables into one immutable `sdr_conversation_export`
//!   snapshot keyed by content hash; an identical replay writes nothing.
//! * `sdr.qualify` — the SDR qualification loop: validates the criteria against the tenant
//!   policy, scores them deterministically with the same formula as `lead.qualify`, refuses a
//!   suppressed address and writes both the reused `lead_qualification` row and an append-only
//!   `sdr_qualification` snapshot naming it.
//! * `sdr.handover` — the conversation→handover procedure: reuses the `lead.handover`
//!   behaviour (qualified band, recorded consent, unsuppressed address, active owner, one
//!   immutable `lead_handover` row per card, card meta/comment/event) and links it to the
//!   conversation in one `sdr_handover` record. It fails closed on a missing policy, an
//!   unqualified lead, missing consent or a suppressed address, and refuses a machine/agent
//!   principal naming itself as the handover owner (`sdr_self_approval`). No `approval` row is
//!   written or decided here and no outbound send is issued.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::cards::card_json;
use crate::board::events::{CARD_UPDATED, card_event};
use crate::board::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::lead::normalize_address;
use crate::lead_handover::{
    DEFAULT_THRESHOLD, LEAD_CARD_TYPES, MAX_CRITERIA, MAX_EVIDENCE, MAX_KEY, MAX_NOTE,
    QualificationCriterionIn,
};
use crate::spec::HandlerOutput;

/// The channel an SDR policy allows when the caller names none.
pub const DEFAULT_CHANNEL: &str = "web_chat";
/// The maximum number of channels one SDR policy may allow.
pub const MAX_CHANNELS: usize = 16;
/// The maximum length of one allowed channel name.
pub const MAX_CHANNEL_LEN: usize = 64;

/// `sdr.policy_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SdrPolicySetIn {
    /// The policy key; `default` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_key: Option<String>,
    /// The weighted-criteria qualification threshold, 0–100; defaults to 60.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualification_threshold: Option<u16>,
    /// Channels the SDR accepts; defaults to `["web_chat"]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_channels: Option<Vec<String>>,
    /// Criterion keys the qualification loop requires; defaults to none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_criteria: Option<Vec<String>>,
}

/// `sdr.policy_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SdrPolicyGetIn {
    /// The policy key; `default` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_key: Option<String>,
}

/// One SDR policy row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SdrPolicyOut {
    /// The policy row id.
    pub policy_id: Uuid,
    /// The policy key.
    pub policy_key: String,
    /// The qualification threshold, 0–100.
    pub qualification_threshold: u16,
    /// The channels the SDR accepts.
    pub allowed_channels: Vec<String>,
    /// The criterion keys the qualification loop requires.
    pub required_criteria: Vec<String>,
    /// The boundary invariant: always true; the SDR issues no outbound send.
    pub no_outbound_send: bool,
    /// The policy revision.
    pub version: i32,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last mutation instant.
    pub updated_at: DateTime<Utc>,
}

/// `sdr.conversation_export` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SdrConversationExportIn {
    /// The conveyor conversation id; supply exactly one of this and `external_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<Uuid>,
    /// The caller's external conversation id; supply exactly one of this and `conversation_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Export format: `json` (default) or `jsonl`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// One conversation export snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SdrConversationExportOut {
    /// The export receipt id.
    pub export_id: Uuid,
    /// The exported conversation.
    pub conversation_id: Uuid,
    /// The conversation's external id, when it has one.
    pub external_id: Option<String>,
    /// Hex SHA-256 of the canonical export payload.
    pub content_hash: String,
    /// `json` or `jsonl`.
    pub format: String,
    /// Number of turns in the export.
    pub turn_count: i32,
    /// The immutable export document (conversation plus ordered turns).
    pub payload: Value,
    /// When the snapshot was first recorded.
    pub created_at: DateTime<Utc>,
    /// `true` when an identical snapshot already existed and this call wrote nothing.
    pub deduplicated: bool,
}

/// `sdr.qualify` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SdrQualifyIn {
    /// The conveyor conversation id; supply exactly one of this and `external_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<Uuid>,
    /// The caller's external conversation id; supply exactly one of this and `conversation_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// The lead card the conversation is qualified against; resolved from the conversation's
    /// card subject or `meta.lead_card_id` when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The policy key; `default` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_key: Option<String>,
    /// The weighted criteria; validated and scored deterministically.
    pub criteria: Vec<QualificationCriterionIn>,
}

/// One qualification-loop snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SdrQualificationOut {
    /// The SDR qualification snapshot id.
    pub sdr_qualification_id: Uuid,
    /// The reused `lead_qualification` row id.
    pub qualification_id: Uuid,
    /// The scored conversation.
    pub conversation_id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
    /// The policy row used.
    pub policy_id: Uuid,
    /// The policy key used.
    pub policy_key: String,
    /// The policy revision used.
    pub policy_version: i32,
    /// The weighted percentage score, 0–100.
    pub score: i16,
    /// The threshold the score was compared with.
    pub threshold: i16,
    /// `qualified` or `unqualified`.
    pub band: String,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot, keyed by criterion.
    pub evidence: Value,
    /// The normalised lead address.
    pub address: String,
    /// The lead source.
    pub source: String,
    /// Consent to contact recorded at qualification time.
    pub consent_to_contact: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Recording instant.
    pub created_at: DateTime<Utc>,
}

/// `sdr.handover` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SdrHandoverIn {
    /// The conveyor conversation id; supply exactly one of this and `external_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<Uuid>,
    /// The caller's external conversation id; supply exactly one of this and `conversation_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// The lead card; resolved from the conversation anchor or the qualification when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The active tenant member who owns the handover.
    pub owner_id: Uuid,
    /// A named SDR qualification; omitted means the conversation's latest snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sdr_qualification_id: Option<Uuid>,
    /// An optional handover note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One conversation→handover procedure record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SdrHandoverOut {
    /// The SDR handover procedure row id.
    pub sdr_handover_id: Uuid,
    /// The one immutable `lead_handover` row.
    pub lead_handover_id: Uuid,
    /// The conversation the handover came from.
    pub conversation_id: Uuid,
    /// The lead card handed over.
    pub card_id: Uuid,
    /// The SDR qualification snapshot used.
    pub sdr_qualification_id: Uuid,
    /// The reused `lead_qualification` row id.
    pub qualification_id: Uuid,
    /// The policy row in force.
    pub policy_id: Uuid,
    /// The snapshot score.
    pub score: i16,
    /// The snapshot threshold.
    pub threshold: i16,
    /// The snapshot band (always `qualified`).
    pub band: String,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot.
    pub evidence: Value,
    /// The normalised address.
    pub address: String,
    /// The source.
    pub source: String,
    /// The active tenant member who owns the handover.
    pub owner_id: Uuid,
    /// The optional handover note.
    pub note: Option<String>,
    /// The boundary invariant: always true; no outbound send was issued.
    pub no_outbound_send: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Recording instant.
    pub created_at: DateTime<Utc>,
    /// `true` when a repeat call returned the existing record without writing.
    pub deduplicated: bool,
}

fn recording_user(ctx: &HandlerCtx) -> Option<Uuid> {
    if ctx.actor_kind == "service" {
        None
    } else {
        Some(ctx.actor_id)
    }
}

fn invalid_rule(detail: impl Into<String>) -> ActionError {
    ActionError::new(422, "invalid_rule", detail)
}

fn is_lead_card(card_type_code: &str) -> bool {
    LEAD_CARD_TYPES.contains(&card_type_code)
}

fn resolve_policy_key(input: Option<&str>) -> Result<String, ActionError> {
    match input {
        None => Ok(store::sdr::DEFAULT_POLICY_KEY.to_owned()),
        Some(raw) => {
            let key = raw.trim();
            if key.is_empty() || key.chars().count() > MAX_KEY {
                return Err(invalid(
                    "policy_key",
                    "invalid_value",
                    format!("policy_key must be 1–{MAX_KEY} non-blank characters"),
                ));
            }
            Ok(key.to_owned())
        }
    }
}

fn string_array(value: &Value) -> Option<Vec<String>> {
    let Value::Array(items) = value else {
        return None;
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(item.as_str()?.to_owned());
    }
    Some(out)
}

fn policy_out(record: store::sdr::SdrPolicyRecord) -> Result<SdrPolicyOut, ActionError> {
    let qualification_threshold =
        u16::try_from(record.qualification_threshold).map_err(|_| ActionError::internal())?;
    let allowed_channels =
        string_array(&record.allowed_channels).ok_or_else(ActionError::internal)?;
    let required_criteria =
        string_array(&record.required_criteria).ok_or_else(ActionError::internal)?;
    Ok(SdrPolicyOut {
        policy_id: record.id,
        policy_key: record.policy_key,
        qualification_threshold,
        allowed_channels,
        required_criteria,
        no_outbound_send: record.no_outbound_send,
        version: record.version,
        created_by: record.created_by,
        created_at: record.created_at,
        updated_at: record.updated_at,
    })
}

fn validate_literal_list(
    field: &str,
    values: Vec<String>,
    max_items: usize,
    max_len: usize,
    allow_empty: bool,
) -> Result<Vec<String>, ActionError> {
    if !allow_empty && values.is_empty() {
        return Err(invalid(
            field,
            "invalid_value",
            "must contain at least one value",
        ));
    }
    if values.len() > max_items {
        return Err(invalid(
            field,
            "invalid_value",
            format!("at most {max_items} values are allowed"),
        ));
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(values.len());
    for raw in values {
        let value = raw.trim().to_owned();
        if value.is_empty() || value.chars().count() > max_len {
            return Err(invalid(
                field,
                "invalid_value",
                format!("each value must be 1–{max_len} non-blank characters"),
            ));
        }
        if !seen.insert(value.clone()) {
            return Err(invalid(
                field,
                "duplicate",
                format!("value {value:?} appears more than once"),
            ));
        }
        out.push(value);
    }
    Ok(out)
}

async fn require_policy(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    policy_key: &str,
    action: &str,
) -> Result<store::sdr::SdrPolicyRecord, ActionError> {
    store::sdr::get_policy_tx(&mut *tx, ctx.tenant, policy_key)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "sdr_policy_missing",
                format!(
                    "no SDR policy {policy_key:?} exists in this tenant; the SDR loop fails \
                     closed before any record"
                ),
            )
        })
}

fn copilot_error(error: store::copilot::CopilotStoreError, action: &str) -> ActionError {
    match error {
        store::copilot::CopilotStoreError::Database(error) => store_error(error, action),
        store::copilot::CopilotStoreError::Parent(parent) => {
            crate::control::parent_error(parent, action)
        }
        _ => ActionError::internal(),
    }
}

async fn resolve_conversation(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    conversation_id: Option<Uuid>,
    external_id: Option<&str>,
    action: &str,
) -> Result<store::copilot::Conversation, ActionError> {
    match (conversation_id, external_id.map(str::trim)) {
        (Some(id), None) => store::copilot::conversation(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| copilot_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("conversation")),
        (None, Some(raw)) => {
            if raw.is_empty() {
                return Err(invalid("external_id", "required", "must not be empty"));
            }
            store::copilot::conversation_by_external_id(&mut *tx, ctx.tenant, raw)
                .await
                .map_err(|error| copilot_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("conversation"))
        }
        _ => Err(invalid(
            "conversation_id",
            "invalid_value",
            "supply exactly one of conversation_id or external_id",
        )),
    }
}

/// Resolve the lead card: an explicit `card_id`, then the conversation's card subject or
/// `meta.lead_card_id`, then the qualification's card when the conversation is unanchored.
fn resolve_conversation_card(
    conversation: &store::copilot::Conversation,
    card_id: Option<Uuid>,
    qualification_card_id: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    if let Some(card_id) = card_id {
        return Ok(card_id);
    }
    if conversation.subject_kind.as_deref() == Some("card")
        && let Some(subject_id) = conversation.subject_id
    {
        return Ok(subject_id);
    }
    if let Some(raw) = conversation
        .meta
        .get("lead_card_id")
        .and_then(Value::as_str)
        && let Ok(id) = Uuid::parse_str(raw)
    {
        return Ok(id);
    }
    if let Some(card_id) = qualification_card_id {
        return Ok(card_id);
    }
    Err(ActionError::new(
        409,
        "sdr_conversation_unanchored",
        "the conversation names no lead card: pass card_id or anchor the conversation to a card \
         subject",
    ))
}

async fn require_lead_card(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    action: &str,
) -> Result<store::card::CardRecord, ActionError> {
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if !is_lead_card(&record.card_type_code) {
        return Err(ActionError::new(
            422,
            "not_a_lead",
            "the card must be of type lead or crm_lead",
        ));
    }
    Ok(record)
}

async fn resolve_lead_facts(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    action: &str,
) -> Result<(String, String, bool), ActionError> {
    let facts = store::lead_handover::lead_facts_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let raw_address = facts.address.ok_or_else(|| {
        ActionError::new(
            422,
            "lead_address_required",
            "the lead has no email address to qualify or hand over",
        )
    })?;
    let address = normalize_address(&raw_address).map_err(|_| {
        ActionError::new(
            422,
            "invalid_address",
            "the lead address is not a valid email address",
        )
    })?;
    let source = facts
        .source
        .map(|source| source.trim().to_owned())
        .filter(|source| !source.is_empty())
        .unwrap_or_else(|| "unknown".to_owned());
    Ok((address, source, facts.consent_to_contact))
}

/// Score weighted criteria with the same deterministic formula as `lead.qualify`:
/// `floor(100 * passed_weight / total_weight)`.
fn score_criteria(
    criteria: &[QualificationCriterionIn],
    threshold: u16,
) -> Result<(i16, i16, String, Value, Value), ActionError> {
    if criteria.is_empty() {
        return Err(invalid_rule("at least one criterion is required"));
    }
    if criteria.len() > MAX_CRITERIA {
        return Err(invalid_rule(format!(
            "at most {MAX_CRITERIA} criteria are allowed"
        )));
    }
    if threshold > 100 {
        return Err(invalid_rule("threshold must be between 0 and 100"));
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut total: i64 = 0;
    let mut passed: i64 = 0;
    let mut criteria_json = Vec::with_capacity(criteria.len());
    let mut evidence_map = serde_json::Map::new();
    for criterion in criteria {
        let key = criterion.key.trim();
        if key.is_empty() || key.chars().count() > MAX_KEY {
            return Err(invalid_rule(format!(
                "criterion keys must be 1–{MAX_KEY} non-blank characters"
            )));
        }
        if !seen.insert(key.to_owned()) {
            return Err(invalid_rule(format!("criterion key {key:?} is duplicated")));
        }
        if !(1..=100).contains(&criterion.weight) {
            return Err(invalid_rule(format!(
                "criterion {key:?} weight must be between 1 and 100"
            )));
        }
        let evidence = criterion.evidence.trim();
        if evidence.is_empty() || evidence.chars().count() > MAX_EVIDENCE {
            return Err(invalid_rule(format!(
                "criterion {key:?} must carry evidence of 1–{MAX_EVIDENCE} characters"
            )));
        }
        total += i64::from(criterion.weight);
        if criterion.passed {
            passed += i64::from(criterion.weight);
        }
        criteria_json.push(json!({
            "key": key,
            "weight": criterion.weight,
            "passed": criterion.passed,
            "evidence": evidence,
        }));
        evidence_map.insert(key.to_owned(), Value::String(evidence.to_owned()));
    }
    let score = ((100 * passed) / total) as i16;
    let threshold = threshold as i16;
    let band = if score >= threshold {
        store::lead_handover::BAND_QUALIFIED
    } else {
        store::lead_handover::BAND_UNQUALIFIED
    };
    Ok((
        score,
        threshold,
        band.to_owned(),
        Value::Array(criteria_json),
        Value::Object(evidence_map),
    ))
}

async fn acquire_lock(tx: &mut PgConnection, key: &str) -> Result<(), ActionError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "sdr: acquire advisory lock");
            ActionError::internal()
        })?;
    Ok(())
}

/// Create or update the tenant's SDR conversation policy.
#[crate::action(
    name = "sdr.policy_set",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sdr_policy_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SdrPolicySetIn,
) -> Result<HandlerOutput<SdrPolicyOut>, ActionError> {
    let action = "sdr.policy_set";
    let policy_key = resolve_policy_key(input.policy_key.as_deref())?;
    let threshold = input.qualification_threshold.unwrap_or(DEFAULT_THRESHOLD);
    if threshold > 100 {
        return Err(invalid(
            "qualification_threshold",
            "invalid_value",
            "must be between 0 and 100",
        ));
    }
    let threshold = i16::try_from(threshold).map_err(|_| ActionError::internal())?;
    let channels = match input.allowed_channels {
        Some(values) => validate_literal_list(
            "allowed_channels",
            values,
            MAX_CHANNELS,
            MAX_CHANNEL_LEN,
            false,
        )?,
        None => vec![DEFAULT_CHANNEL.to_owned()],
    };
    let required = match input.required_criteria {
        Some(values) => {
            validate_literal_list("required_criteria", values, MAX_CRITERIA, MAX_KEY, true)?
        }
        None => Vec::new(),
    };
    let allowed_channels_json = Value::Array(channels.iter().cloned().map(Value::String).collect());
    let required_criteria_json =
        Value::Array(required.iter().cloned().map(Value::String).collect());
    let record = store::sdr::upsert_policy_tx(
        &mut *tx,
        ctx.tenant,
        &store::sdr::NewSdrPolicy {
            policy_key: &policy_key,
            qualification_threshold: threshold,
            allowed_channels: &allowed_channels_json,
            required_criteria: &required_criteria_json,
            created_by: recording_user(&ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(policy_out(record)?))
}

/// Read the tenant's SDR conversation policy.
#[crate::action(
    name = "sdr.policy_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sdr_policy_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SdrPolicyGetIn,
) -> Result<HandlerOutput<SdrPolicyOut>, ActionError> {
    let action = "sdr.policy_get";
    let policy_key = resolve_policy_key(input.policy_key.as_deref())?;
    let record = store::sdr::get_policy_tx(&mut *tx, ctx.tenant, &policy_key)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such policy"))?;
    Ok(HandlerOutput::ok(policy_out(record)?))
}

/// Export one conversation and its ordered turns into an immutable content-hashed snapshot.
#[crate::action(
    name = "sdr.conversation_export",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sdr_conversation_export(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SdrConversationExportIn,
) -> Result<HandlerOutput<SdrConversationExportOut>, ActionError> {
    let action = "sdr.conversation_export";
    let conversation = resolve_conversation(
        &mut *tx,
        &ctx,
        input.conversation_id,
        input.external_id.as_deref(),
        action,
    )
    .await?;
    let format = match input.format.as_deref().map(str::trim) {
        None => "json",
        Some("json") => "json",
        Some("jsonl") => "jsonl",
        Some(_) => {
            return Err(invalid("format", "invalid_value", "must be json or jsonl"));
        }
    };
    let turns = store::sdr::all_conversation_turns_tx(&mut *tx, ctx.tenant, conversation.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let turn_count = i32::try_from(turns.len()).map_err(|_| ActionError::internal())?;
    let conversation_json = json!({
        "id": conversation.id,
        "external_id": &conversation.external_id,
        "channel": &conversation.channel,
        "external_customer_ref": &conversation.external_customer_ref,
        "subject_kind": &conversation.subject_kind,
        "subject_id": conversation.subject_id,
        "position_id": conversation.position_id,
        "title": &conversation.title,
        "status": &conversation.status,
        "meta": &conversation.meta,
        "created_at": conversation.created_at,
        "updated_at": conversation.updated_at,
    });
    let turn_json = |turn: &store::copilot::Turn| {
        json!({
            "id": turn.id,
            "seq": turn.seq,
            "role": &turn.role,
            "body": &turn.body,
            "meta": &turn.meta,
            "trace_id": &turn.trace_id,
            "created_at": turn.created_at,
        })
    };
    let payload = if format == "jsonl" {
        let mut lines = Vec::with_capacity(turns.len());
        for turn in &turns {
            let line = serde_json::to_string(&turn_json(turn)).map_err(ActionError::serialize)?;
            lines.push(Value::String(line));
        }
        json!({
            "format": "jsonl",
            "conversation": conversation_json,
            "lines": lines,
        })
    } else {
        let turns_json: Vec<Value> = turns.iter().map(turn_json).collect();
        json!({
            "format": "json",
            "conversation": conversation_json,
            "turns": turns_json,
        })
    };
    let bytes = serde_json::to_vec(&payload).map_err(ActionError::serialize)?;
    let digest = Sha256::digest(&bytes);
    let content_hash: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    let created_by = recording_user(&ctx);
    let (record, deduplicated) = store::sdr::insert_or_replay_export_tx(
        &mut *tx,
        ctx.tenant,
        &store::sdr::NewSdrExport {
            conversation_id: conversation.id,
            content_hash: &content_hash,
            format,
            turn_count,
            payload: &payload,
            created_by,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let out = SdrConversationExportOut {
        export_id: record.id,
        conversation_id: record.conversation_id,
        external_id: conversation.external_id,
        content_hash: record.content_hash,
        format: record.format,
        turn_count: record.turn_count,
        payload: record.payload,
        created_at: record.created_at,
        deduplicated,
    };
    if deduplicated {
        Ok(HandlerOutput::ok(out))
    } else {
        Ok(HandlerOutput::created(out))
    }
}

/// Run the SDR qualification loop for one conversation's lead card under the tenant policy.
///
/// Writes the reused `lead_qualification` row and an append-only `sdr_qualification` snapshot.
/// Refuses a missing policy (`sdr_policy_missing`), a channel the policy does not allow
/// (`sdr_channel_not_allowed`), a conversation with no lead card
/// (`sdr_conversation_unanchored`), an invalid or policy-incomplete rule (`invalid_rule`) and a
/// suppressed address (`lead_suppressed`) before writing any row.
#[crate::action(
    name = "sdr.qualify",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sdr_qualify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SdrQualifyIn,
) -> Result<HandlerOutput<SdrQualificationOut>, ActionError> {
    let action = "sdr.qualify";
    let policy_key = resolve_policy_key(input.policy_key.as_deref())?;
    let policy = require_policy(&mut *tx, &ctx, &policy_key, action).await?;
    let conversation = resolve_conversation(
        &mut *tx,
        &ctx,
        input.conversation_id,
        input.external_id.as_deref(),
        action,
    )
    .await?;
    let card_id = resolve_conversation_card(&conversation, input.card_id, None)?;
    require_lead_card(&mut *tx, &ctx, card_id, action).await?;
    let channels = string_array(&policy.allowed_channels).ok_or_else(ActionError::internal)?;
    if !channels
        .iter()
        .any(|channel| channel == &conversation.channel)
    {
        return Err(ActionError::new(
            409,
            "sdr_channel_not_allowed",
            format!(
                "channel {:?} is not allowed by SDR policy {:?}",
                conversation.channel, policy.policy_key
            ),
        ));
    }
    let threshold =
        u16::try_from(policy.qualification_threshold).map_err(|_| ActionError::internal())?;
    let (score, threshold, band, criteria, evidence) = score_criteria(&input.criteria, threshold)?;
    let required = string_array(&policy.required_criteria).ok_or_else(ActionError::internal)?;
    let present: BTreeSet<String> = input
        .criteria
        .iter()
        .map(|criterion| criterion.key.trim().to_owned())
        .collect();
    for key in &required {
        if !present.contains(key.as_str()) {
            return Err(invalid_rule(format!(
                "the SDR policy {:?} requires criterion {key:?}",
                policy.policy_key
            )));
        }
    }
    let (address, source, consent_to_contact) =
        resolve_lead_facts(&mut *tx, &ctx, card_id, action).await?;
    if store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, &address)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::new(
            409,
            "lead_suppressed",
            "the lead address is on the suppression list",
        ));
    }
    let created_by = recording_user(&ctx);
    let lead_qualification = store::lead_handover::insert_qualification_tx(
        &mut *tx,
        ctx.tenant,
        &store::lead_handover::NewQualification {
            card_id,
            score,
            threshold,
            band: band.as_str(),
            criteria,
            evidence,
            address: &address,
            source: &source,
            consent_to_contact,
            created_by,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let sdr_qualification = store::sdr::insert_sdr_qualification_tx(
        &mut *tx,
        ctx.tenant,
        &store::sdr::NewSdrQualification {
            conversation_id: conversation.id,
            card_id,
            policy_id: policy.id,
            policy_version: policy.version,
            lead_qualification_id: lead_qualification.id,
            score: lead_qualification.score,
            threshold: lead_qualification.threshold,
            band: lead_qualification.band.as_str(),
            criteria: &lead_qualification.criteria,
            evidence: &lead_qualification.evidence,
            consent_to_contact: lead_qualification.consent_to_contact,
            created_by,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(SdrQualificationOut {
        sdr_qualification_id: sdr_qualification.id,
        qualification_id: lead_qualification.id,
        conversation_id: conversation.id,
        card_id,
        policy_id: policy.id,
        policy_key: policy.policy_key,
        policy_version: sdr_qualification.policy_version,
        score: sdr_qualification.score,
        threshold: sdr_qualification.threshold,
        band: sdr_qualification.band,
        criteria: sdr_qualification.criteria,
        evidence: sdr_qualification.evidence,
        address,
        source,
        consent_to_contact: sdr_qualification.consent_to_contact,
        created_by,
        created_at: sdr_qualification.created_at,
    }))
}

fn handover_comment(
    record: &store::lead_handover::HandoverRecord,
    conversation_id: Uuid,
    sdr_qualification_id: Uuid,
) -> String {
    let evidence = serde_json::to_string(&record.evidence).unwrap_or_else(|_| "{}".to_owned());
    format!(
        "SDR conversation {conversation_id} handed over to manual sales (SDR qualification \
         {sdr_qualification_id}): score {}/{}, band {}, source {}, address {}, owner {}.\n\
         Evidence: {}\nNote: {}",
        record.score,
        record.threshold,
        record.band,
        record.source,
        record.address,
        record.owner_id,
        evidence,
        record.note.as_deref().unwrap_or("none"),
    )
}

fn handover_out(
    sdr: &store::sdr::SdrHandoverRecord,
    lead: &store::lead_handover::HandoverRecord,
    deduplicated: bool,
) -> SdrHandoverOut {
    SdrHandoverOut {
        sdr_handover_id: sdr.id,
        lead_handover_id: lead.id,
        conversation_id: sdr.conversation_id,
        card_id: sdr.card_id,
        sdr_qualification_id: sdr.sdr_qualification_id,
        qualification_id: lead.qualification_id,
        policy_id: sdr.policy_id,
        score: lead.score,
        threshold: lead.threshold,
        band: lead.band.clone(),
        criteria: lead.criteria.clone(),
        evidence: lead.evidence.clone(),
        address: lead.address.clone(),
        source: lead.source.clone(),
        owner_id: lead.owner_id,
        note: lead.note.clone(),
        no_outbound_send: sdr.no_outbound_send,
        created_by: sdr.created_by.or(lead.created_by),
        created_at: sdr.created_at,
        deduplicated,
    }
}

/// Run the conversation→handover procedure, reusing the `lead.handover` record and rules.
#[crate::action(
    name = "sdr.handover",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sdr_handover(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SdrHandoverIn,
) -> Result<HandlerOutput<SdrHandoverOut>, ActionError> {
    let action = "sdr.handover";
    let conversation = resolve_conversation(
        &mut *tx,
        &ctx,
        input.conversation_id,
        input.external_id.as_deref(),
        action,
    )
    .await?;
    let tenant_key = ctx.tenant.as_uuid();
    acquire_lock(
        &mut *tx,
        &format!("sdr:handover:{tenant_key}:{}", conversation.id),
    )
    .await?;

    let existing_sdr =
        store::sdr::get_sdr_handover_by_conversation_tx(&mut *tx, ctx.tenant, conversation.id)
            .await
            .map_err(|error| store_error(error, action))?;

    let qualification = match existing_sdr.as_ref() {
        Some(existing) => store::sdr::get_sdr_qualification_tx(
            &mut *tx,
            ctx.tenant,
            existing.sdr_qualification_id,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .filter(|record| record.conversation_id == conversation.id)
        .ok_or_else(ActionError::internal)?,
        None => match input.sdr_qualification_id {
            Some(id) => store::sdr::get_sdr_qualification_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .filter(|record| record.conversation_id == conversation.id)
                .ok_or_else(|| ActionError::resource_not_found("such qualification"))?,
            None => store::sdr::latest_sdr_qualification_tx(&mut *tx, ctx.tenant, conversation.id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| {
                    ActionError::new(
                        409,
                        "sdr_not_qualified",
                        "the conversation has no SDR qualification record",
                    )
                })?,
        },
    };
    let anchored_card =
        resolve_conversation_card(&conversation, input.card_id, Some(qualification.card_id))?;
    if anchored_card != qualification.card_id {
        return Err(invalid(
            "card_id",
            "invalid_value",
            "the lead card does not match the SDR qualification's card",
        ));
    }
    acquire_lock(
        &mut *tx,
        &format!("lead:handover:{tenant_key}:{}", qualification.card_id),
    )
    .await?;
    let card = require_lead_card(&mut *tx, &ctx, qualification.card_id, action).await?;
    let policy = store::sdr::get_policy_by_id_tx(&mut *tx, ctx.tenant, qualification.policy_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "sdr_policy_missing",
                "the qualification's SDR policy no longer exists; the handover fails closed",
            )
        })?;

    // All fail-closed checks run before the existing-record replay, the link path and the create
    // path: no handover is returned or linked while the lead is unqualified, without consent,
    // suppressed, the owner is not an active member, or the principal names itself as owner.
    if qualification.band != store::lead_handover::BAND_QUALIFIED {
        return Err(ActionError::new(
            409,
            "lead_unqualified",
            format!(
                "the lead scored {} against a threshold of {}",
                qualification.score, qualification.threshold
            ),
        ));
    }
    let lead_qualification = store::lead_handover::get_qualification_tx(
        &mut *tx,
        ctx.tenant,
        qualification.lead_qualification_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .filter(|record| record.card_id == qualification.card_id)
    .ok_or_else(|| ActionError::resource_not_found("such qualification"))?;
    if lead_qualification.band != store::lead_handover::BAND_QUALIFIED {
        return Err(ActionError::new(
            409,
            "lead_unqualified",
            format!(
                "the lead scored {} against a threshold of {}",
                lead_qualification.score, lead_qualification.threshold
            ),
        ));
    }
    let facts = store::lead_handover::lead_facts_tx(&mut *tx, ctx.tenant, qualification.card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if !facts.consent_to_contact {
        return Err(ActionError::new(
            409,
            "lead_consent_required",
            "consent_to_contact is not recorded true for this lead",
        ));
    }
    let raw_address = facts
        .address
        .unwrap_or_else(|| lead_qualification.address.clone());
    let address = normalize_address(&raw_address).map_err(|_| {
        ActionError::new(
            422,
            "invalid_address",
            "the lead address is not a valid email address",
        )
    })?;
    if store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, &address)
        .await
        .map_err(|error| store_error(error, action))?
        || (lead_qualification.address != address
            && store::lead_handover::is_suppressed_tx(
                &mut *tx,
                ctx.tenant,
                &lead_qualification.address,
            )
            .await
            .map_err(|error| store_error(error, action))?)
    {
        return Err(ActionError::new(
            409,
            "lead_suppressed",
            "the lead address is on the suppression list",
        ));
    }
    if ctx.actor_kind != "user" && input.owner_id == ctx.actor_id {
        return Err(ActionError::new(
            409,
            "sdr_self_approval",
            "the SDR acting principal cannot name itself as the handover owner; an independent \
             active tenant member owns the handover",
        ));
    }
    if !store::lead_handover::is_active_member_tx(&mut *tx, ctx.tenant, input.owner_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::new(
            422,
            "owner_not_member",
            "owner_id is not an active member of this tenant",
        ));
    }
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|note| !note.is_empty())
        .map(str::to_owned);
    if note
        .as_ref()
        .is_some_and(|note| note.chars().count() > MAX_NOTE)
    {
        return Err(ActionError::new(
            422,
            "note_too_long",
            format!("note must be at most {MAX_NOTE} characters"),
        ));
    }
    let source = facts
        .source
        .map(|source| source.trim().to_owned())
        .filter(|source| !source.is_empty())
        .unwrap_or_else(|| lead_qualification.source.clone());
    let created_by = recording_user(&ctx);

    if let Some(existing_sdr) = existing_sdr {
        let existing_lead = store::lead_handover::get_handover_tx(
            &mut *tx,
            ctx.tenant,
            existing_sdr.lead_handover_id,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(ActionError::internal)?;
        return Ok(HandlerOutput::ok(handover_out(
            &existing_sdr,
            &existing_lead,
            true,
        )));
    }

    // The one immutable handover row may already exist (a direct `lead.handover`); it can be
    // linked only when it snapshots this SDR qualification's lead qualification.
    if let Some(existing_lead) =
        store::lead_handover::get_handover_by_card_tx(&mut *tx, ctx.tenant, qualification.card_id)
            .await
            .map_err(|error| store_error(error, action))?
    {
        if existing_lead.qualification_id != qualification.lead_qualification_id {
            return Err(ActionError::new(
                409,
                "sdr_handover_conflict",
                "the existing lead handover does not reference the SDR qualification's lead \
                 qualification",
            ));
        }
        let existing_note = existing_lead.note.clone();
        let linked = store::sdr::insert_sdr_handover_tx(
            &mut *tx,
            ctx.tenant,
            &store::sdr::NewSdrHandover {
                conversation_id: conversation.id,
                card_id: qualification.card_id,
                sdr_qualification_id: qualification.id,
                lead_qualification_id: qualification.lead_qualification_id,
                lead_handover_id: existing_lead.id,
                owner_id: existing_lead.owner_id,
                policy_id: policy.id,
                note: existing_note.as_deref(),
                created_by,
            },
        )
        .await
        .map_err(|error| store_error(error, action))?;
        return Ok(HandlerOutput::ok(handover_out(
            &linked,
            &existing_lead,
            true,
        )));
    }

    let handover = store::lead_handover::insert_handover_tx(
        &mut *tx,
        ctx.tenant,
        &store::lead_handover::NewHandover {
            card_id: qualification.card_id,
            qualification_id: lead_qualification.id,
            score: lead_qualification.score,
            threshold: lead_qualification.threshold,
            band: lead_qualification.band.as_str(),
            criteria: lead_qualification.criteria.clone(),
            evidence: lead_qualification.evidence.clone(),
            address: &address,
            source: &source,
            owner_id: input.owner_id,
            note: note.as_deref(),
            created_by,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let sdr_handover_record = store::sdr::insert_sdr_handover_tx(
        &mut *tx,
        ctx.tenant,
        &store::sdr::NewSdrHandover {
            conversation_id: conversation.id,
            card_id: qualification.card_id,
            sdr_qualification_id: qualification.id,
            lead_qualification_id: lead_qualification.id,
            lead_handover_id: handover.id,
            owner_id: input.owner_id,
            policy_id: policy.id,
            note: note.as_deref(),
            created_by,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;

    let mut meta = card.meta.clone();
    let object = meta.as_object_mut().ok_or_else(ActionError::internal)?;
    object.insert("lead_handover_id".to_owned(), json!(handover.id));
    object.insert(
        "qualification_score".to_owned(),
        json!(lead_qualification.score),
    );
    object.insert(
        "qualification_band".to_owned(),
        json!(lead_qualification.band.clone()),
    );
    object.insert("handover_owner_id".to_owned(), json!(input.owner_id));
    object.insert("handover_at".to_owned(), json!(handover.created_at));
    object.insert("sdr_handover_id".to_owned(), json!(sdr_handover_record.id));
    object.insert("sdr_qualification_id".to_owned(), json!(qualification.id));
    object.insert("sdr_conversation_id".to_owned(), json!(conversation.id));
    let updated =
        store::card::set_card_meta_tx(&mut *tx, ctx.tenant, card.card.id, &meta, card.card.version)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "card_conflict",
                    "the card changed while the handover was being recorded",
                )
            })?;

    let comment = handover_comment(&handover, conversation.id, qualification.id);
    store::comment::insert_comment_tx(
        &mut *tx,
        ctx.tenant,
        &store::comment::NewComment {
            card_id: card.card.id,
            author_id: created_by,
            body: comment,
        },
    )
    .await
    .map_err(|error| match error {
        store::comment::CommentStoreError::Database(error) => store_error(error, action),
        store::comment::CommentStoreError::Parent(_) => ActionError::resource_not_found("card"),
    })?;

    card_event(
        &mut *tx,
        &ctx,
        &updated,
        CARD_UPDATED,
        json!({
            "card_id": card.card.id,
            "handover_id": handover.id,
            "sdr_handover_id": sdr_handover_record.id,
            "qualification_band": lead_qualification.band,
            "handover_owner_id": input.owner_id,
        }),
        card_json(&updated),
        card_json(&card),
    )
    .await?;

    Ok(HandlerOutput::created(handover_out(
        &sdr_handover_record,
        &handover,
        false,
    )))
}
