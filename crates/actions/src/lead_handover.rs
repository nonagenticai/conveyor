#![forbid(unsafe_code)]
//! M4 Wave D D4 — lead qualification and the one evidence-backed handover record.
//!
//! `lead.qualify` scores weighted criteria deterministically (`floor(100 * passed_weight /
//! total_weight)`), stores an append-only `lead_qualification` snapshot and refuses a suppressed
//! address. A `lead` card whose score reaches the threshold becomes a `crm_lead` card in the same
//! transaction: the same card, in the same lane, with one `card.updated` event. An unqualified
//! score never changes the card, and a card that is already a `crm_lead` stays one.
//! `lead.handover` requires a qualified, consented, unsuppressed lead and an active tenant-member
//! owner; it writes exactly one immutable `lead_handover` row, updates the card meta and adds a card
//! comment carrying the evidence. There is no outbound send, CRM sync or external transport in this
//! unit.
//!
//! An accepted handover also opens the sales path (#4769): a `crm_lead` card without a typed `lead`
//! row gets one in the same transaction, with the handover's owner as its accountable seat, and the
//! card fields `opportunity.create` reads. Whether and where a lead may be contacted is not read
//! from that row but from the card, through `store::lead_handover::lead_contact_tx`. The row holds
//! a copy of the email address. Nothing erases the stored address of an enquiry that became a card,
//! and so nothing erases this copy; the erasures in `lead_held` only reach an enquiry that has no
//! card yet.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_domain::Code;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::cards::card_json;
use crate::board::events::{CARD_UPDATED, card_event};
use crate::board::{invalid, store_error};
use crate::campaign::campaign_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::lead::normalize_address;
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The default qualification threshold when the caller does not pass one.
pub const DEFAULT_THRESHOLD: u16 = 60;
/// The maximum number of criteria one qualification rule may carry.
pub const MAX_CRITERIA: usize = 32;
/// The maximum length of a criterion key.
pub const MAX_KEY: usize = 128;
/// The maximum length of one piece of criterion evidence.
pub const MAX_EVIDENCE: usize = 2000;
/// The maximum length of a handover note.
pub const MAX_NOTE: usize = 4000;
/// Lead card types the qualification and handover actions serve.
pub const LEAD_CARD_TYPES: [&str; 2] = ["lead", "crm_lead"];

/// One weighted qualification criterion.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QualificationCriterionIn {
    /// The criterion's unique key.
    pub key: String,
    /// The criterion's weight, 1–100.
    pub weight: u16,
    /// Whether the lead passed this criterion.
    pub passed: bool,
    /// The evidence for the pass/fail decision.
    pub evidence: String,
}

/// `lead.qualify` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadQualifyIn {
    /// The lead or crm_lead card.
    pub card_id: Uuid,
    /// The weighted criteria; at least one.
    pub criteria: Vec<QualificationCriterionIn>,
    /// The score threshold, 0–100; defaults to 60.
    #[serde(default)]
    pub threshold: Option<u16>,
}

/// One qualification snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadQualificationOut {
    /// The qualification row id.
    pub qualification_id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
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
    /// The normalised address.
    pub address: String,
    /// The source.
    pub source: String,
    /// Whether consent to contact was recorded at qualification time.
    pub consent_to_contact: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// When the qualification was recorded.
    pub created_at: DateTime<Utc>,
}

/// `lead.qualification_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadQualificationGetIn {
    /// The lead card whose latest qualification is read.
    pub card_id: Uuid,
}

/// `lead.handover` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadHandoverIn {
    /// The lead card being handed over.
    pub card_id: Uuid,
    /// The active tenant member who owns the handover.
    pub owner_id: Uuid,
    /// A named qualification; omitted means the latest qualification for the card.
    #[serde(default)]
    pub qualification_id: Option<Uuid>,
    /// An optional handover note.
    #[serde(default)]
    pub note: Option<String>,
}

/// One handover record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadHandoverOut {
    /// The handover row id.
    pub handover_id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
    /// The qualification the handover snapshots.
    pub qualification_id: Uuid,
    /// The snapshot score.
    pub score: i16,
    /// The snapshot threshold.
    pub threshold: i16,
    /// The snapshot band.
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
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// When the handover was recorded.
    pub created_at: DateTime<Utc>,
    /// `true` when a repeat call returned the existing record without writing.
    pub deduplicated: bool,
}

/// `lead.handover_get` input — name one of `handover_id` or `card_id`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadHandoverGetIn {
    /// The handover row id.
    #[serde(default)]
    pub handover_id: Option<Uuid>,
    /// The lead card id.
    #[serde(default)]
    pub card_id: Option<Uuid>,
}

/// `lead.handover_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadHandoverListIn {
    /// Filter by owner.
    #[serde(default)]
    pub owner_id: Option<Uuid>,
    /// Filter by lead card.
    #[serde(default)]
    pub card_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

fn qualification_out(record: store::lead_handover::QualificationRecord) -> LeadQualificationOut {
    LeadQualificationOut {
        qualification_id: record.id,
        card_id: record.card_id,
        score: record.score,
        threshold: record.threshold,
        band: record.band,
        criteria: record.criteria,
        evidence: record.evidence,
        address: record.address,
        source: record.source,
        consent_to_contact: record.consent_to_contact,
        created_by: record.created_by,
        created_at: record.created_at,
    }
}

fn handover_out(
    record: store::lead_handover::HandoverRecord,
    deduplicated: bool,
) -> LeadHandoverOut {
    LeadHandoverOut {
        handover_id: record.id,
        card_id: record.card_id,
        qualification_id: record.qualification_id,
        score: record.score,
        threshold: record.threshold,
        band: record.band,
        criteria: record.criteria,
        evidence: record.evidence,
        address: record.address,
        source: record.source,
        owner_id: record.owner_id,
        note: record.note,
        created_by: record.created_by,
        created_at: record.created_at,
        deduplicated,
    }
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

/// Resolve the lead's normalised address, source and consent. The address is required and
/// must be a valid email address; a missing source becomes `unknown`.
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

/// Score weighted criteria and return the criteria/evidence snapshots and band.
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

/// The outcome of one weighted rule, ready to record.
pub(crate) struct ScoredRule {
    pub(crate) score: i16,
    pub(crate) threshold: i16,
    pub(crate) band: String,
    pub(crate) criteria: Value,
    pub(crate) evidence: Value,
}

/// Record one qualification and, when it is qualified, make a `lead` card a `crm_lead` card.
///
/// `lead.qualify` and `sdr.qualify` both record through here. The card row stays locked until the
/// caller commits, so of two concurrent qualifications only one converts the card.
pub(crate) async fn record_qualification_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    rule: ScoredRule,
    action: &str,
) -> Result<store::lead_handover::QualificationRecord, ActionError> {
    // The type comes before the card lock: creating it can wait for another transaction that is
    // creating it too, and that one may want this card.
    let crm_lead = if rule.band == store::lead_handover::BAND_QUALIFIED {
        Some(crm_lead_type_tx(&mut *tx, ctx, action).await?)
    } else {
        None
    };
    if !store::card::lock_card_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::resource_not_found("card"));
    }
    let card = require_lead_card(&mut *tx, ctx, card_id, action).await?;
    let (address, source, consent_to_contact) =
        resolve_lead_facts(&mut *tx, ctx, card_id, action).await?;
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
    let record = store::lead_handover::insert_qualification_tx(
        &mut *tx,
        ctx.tenant,
        &store::lead_handover::NewQualification {
            card_id,
            score: rule.score,
            threshold: rule.threshold,
            band: rule.band.as_str(),
            criteria: rule.criteria,
            evidence: rule.evidence,
            address: &address,
            source: &source,
            consent_to_contact,
            created_by: recording_user(ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;

    if let Some(crm_lead) = crm_lead
        && card.card_type_code != store::campaign::LEAD_CARD_TYPE_CODE
    {
        let updated = store::card::set_card_type_tx(
            &mut *tx,
            ctx.tenant,
            card_id,
            crm_lead,
            card.card.version,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "card_conflict",
                "the card changed while the qualification was being recorded",
            )
        })?;
        card_event(
            &mut *tx,
            ctx,
            &updated,
            CARD_UPDATED,
            json!({
                "card_id": card_id,
                "changed": ["card_type_code"],
                "qualification_id": record.id,
                "qualification_band": record.band,
            }),
            card_json(&updated),
            card_json(&card),
        )
        .await?;
    }
    Ok(record)
}

/// The id of the tenant's `crm_lead` card type, created when the tenant has none yet.
async fn crm_lead_type_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
) -> Result<Uuid, ActionError> {
    let code = Code::parse(store::campaign::LEAD_CARD_TYPE_CODE).map_err(|error| {
        tracing::error!(%error, action, "parse the crm_lead card type code");
        ActionError::internal()
    })?;
    store::board::ensure_card_type_tx(
        &mut *tx,
        ctx.tenant,
        &store::board::NewCardType::new(code, "CRM lead"),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "ensure the crm_lead card type");
        ActionError::internal()
    })?;
    let card_type = store::board::get_card_type_by_code_tx(
        &mut *tx,
        ctx.tenant,
        store::campaign::LEAD_CARD_TYPE_CODE,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "read the crm_lead card type");
        ActionError::internal()
    })?
    .ok_or_else(ActionError::internal)?;
    Ok(card_type.id)
}

/// Score and qualify a lead card.
#[crate::action(
    name = "lead.qualify",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_qualify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadQualifyIn,
) -> Result<HandlerOutput<LeadQualificationOut>, ActionError> {
    let action = "lead.qualify";
    let threshold = input.threshold.unwrap_or(DEFAULT_THRESHOLD);
    let (score, threshold, band, criteria, evidence) = score_criteria(&input.criteria, threshold)?;
    let record = record_qualification_tx(
        &mut *tx,
        &ctx,
        input.card_id,
        ScoredRule {
            score,
            threshold,
            band,
            criteria,
            evidence,
        },
        action,
    )
    .await?;
    Ok(HandlerOutput::created(qualification_out(record)))
}

/// Read the latest qualification for a lead card.
#[crate::action(
    name = "lead.qualification_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_qualification_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadQualificationGetIn,
) -> Result<HandlerOutput<LeadQualificationOut>, ActionError> {
    let record = store::lead_handover::latest_qualification_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, "lead.qualification_get"))?
        .ok_or_else(|| ActionError::resource_not_found("such qualification"))?;
    Ok(HandlerOutput::ok(qualification_out(record)))
}

fn handover_comment(record: &store::lead_handover::HandoverRecord) -> String {
    let evidence = serde_json::to_string(&record.evidence).unwrap_or_else(|_| "{}".to_owned());
    format!(
        "Lead handed over to manual sales: score {}/{}, band {}, source {}, address {}, owner {}.\nEvidence: {}\nNote: {}",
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

/// The address and source of a lead that may be contacted: consent is recorded and neither its
/// address nor the recorded one is suppressed. The recorded values stand in for missing ones.
async fn contactable_lead_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    recorded_address: &str,
    recorded_source: &str,
    action: &str,
) -> Result<(String, String), ActionError> {
    let facts = store::lead_handover::lead_facts_tx(&mut *tx, ctx.tenant, card_id)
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
    let raw_address = facts.address.as_deref().unwrap_or(recorded_address);
    let address = normalize_address(raw_address).map_err(|_| {
        ActionError::new(
            422,
            "invalid_address",
            "the lead address is not a valid email address",
        )
    })?;
    if store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, &address)
        .await
        .map_err(|error| store_error(error, action))?
        || (recorded_address != address
            && store::lead_handover::is_suppressed_tx(&mut *tx, ctx.tenant, recorded_address)
                .await
                .map_err(|error| store_error(error, action))?)
    {
        return Err(ActionError::new(
            409,
            "lead_suppressed",
            "the lead address is on the suppression list",
        ));
    }
    let source = facts
        .source
        .map(|source| source.trim().to_owned())
        .filter(|source| !source.is_empty())
        .unwrap_or_else(|| recorded_source.to_owned());
    Ok((address, source))
}

/// Whether a card is a CRM lead that sales cannot open yet, because it has no typed `lead` row.
async fn lacks_typed_lead_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card: &store::card::CardRecord,
    action: &str,
) -> Result<bool, ActionError> {
    if card.card_type_code != store::campaign::LEAD_CARD_TYPE_CODE {
        return Ok(false);
    }
    let lead = store::campaign::get_lead_by_card_tx(&mut *tx, ctx.tenant, card.card.id)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(lead.is_none())
}

/// Give a handed-over CRM lead its typed `lead` row, unless it has one.
///
/// `lead.handover` and `sdr.handover` both call this, holding the card's handover lock and after
/// checking consent and suppression. The accountable seat is the owner the handover names; when
/// that person is no longer an active member there is no seat, and the call is refused. The address
/// goes into the row and not into a card field, so this step adds one copy of it and not two.
pub(crate) async fn ensure_typed_lead_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card: &store::card::CardRecord,
    handover: &store::lead_handover::HandoverRecord,
    address: &str,
    source: &str,
    action: &str,
) -> Result<(), ActionError> {
    if !lacks_typed_lead_tx(&mut *tx, ctx, card, action).await? {
        return Ok(());
    }
    if !store::lead_handover::is_active_member_tx(&mut *tx, ctx.tenant, handover.owner_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::new(
            422,
            "owner_not_member",
            "the handover's owner is not an active member of this tenant, so the lead has no \
             accountable seat",
        ));
    }
    let fields = store::campaign::ensure_lead_fields_tx(&mut *tx, ctx.tenant, card.card.board_id)
        .await
        .map_err(|error| campaign_error(error, action))?;
    for (name, content) in [
        ("accountable_seat", json!(handover.owner_id.to_string())),
        ("qualified", json!(true)),
    ] {
        let field_id = fields
            .get(name)
            .copied()
            .ok_or_else(ActionError::internal)?;
        store::campaign::set_lead_field_tx(&mut *tx, ctx.tenant, card.card.id, field_id, &content)
            .await
            .map_err(|error| campaign_error(error, action))?;
    }
    store::campaign::insert_lead_tx(
        &mut *tx,
        ctx.tenant,
        &store::campaign::NewLead {
            campaign_id: None,
            card_id: card.card.id,
            name: card.name.clone(),
            email: Some(address.to_owned()),
            source: source.to_owned(),
            accountable_seat: handover.owner_id,
            consent_to_contact: true,
            qualification: json!({
                "qualified": true,
                "score": handover.score,
                "threshold": handover.threshold,
                "qualification_id": handover.qualification_id,
                "handover_id": handover.id,
            }),
        },
    )
    .await
    .map_err(|error| campaign_error(error, action))?;
    Ok(())
}

/// Add the typed `lead` row to a card that was handed over earlier without one.
///
/// Time has passed since that handover, so the latest qualification has to be a qualified one.
/// A card that has its row is left alone, whatever its latest score.
pub(crate) async fn complete_handover_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card: &store::card::CardRecord,
    handover: &store::lead_handover::HandoverRecord,
    address: &str,
    source: &str,
    action: &str,
) -> Result<(), ActionError> {
    if !lacks_typed_lead_tx(&mut *tx, ctx, card, action).await? {
        return Ok(());
    }
    let latest = store::lead_handover::latest_qualification_tx(&mut *tx, ctx.tenant, card.card.id)
        .await
        .map_err(|error| store_error(error, action))?;
    if let Some(latest) = latest
        && latest.band != store::lead_handover::BAND_QUALIFIED
    {
        return Err(ActionError::new(
            409,
            "lead_unqualified",
            format!(
                "the lead's latest score is {} against a threshold of {}; qualify it again to \
                 open it for sales",
                latest.score, latest.threshold
            ),
        ));
    }
    ensure_typed_lead_tx(tx, ctx, card, handover, address, source, action).await
}

/// Hand a qualified, consented, unsuppressed lead to a named active owner.
#[crate::action(
    name = "lead.handover",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_handover(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadHandoverIn,
) -> Result<HandlerOutput<LeadHandoverOut>, ActionError> {
    let action = "lead.handover";
    let lock_key = format!("lead:handover:{}:{}", ctx.tenant.as_uuid(), input.card_id);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(lock_key.as_str())
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "lead.handover: acquire advisory lock");
            ActionError::internal()
        })?;

    let card = require_lead_card(&mut *tx, &ctx, input.card_id, action).await?;
    if let Some(existing) =
        store::lead_handover::get_handover_by_card_tx(&mut *tx, ctx.tenant, input.card_id)
            .await
            .map_err(|error| store_error(error, action))?
    {
        // A handover from before #4769 has no typed lead; a repeat adds it, under today's checks.
        if lacks_typed_lead_tx(&mut *tx, &ctx, &card, action).await? {
            let (address, source) = contactable_lead_tx(
                &mut *tx,
                &ctx,
                input.card_id,
                &existing.address,
                &existing.source,
                action,
            )
            .await?;
            complete_handover_tx(&mut *tx, &ctx, &card, &existing, &address, &source, action)
                .await?;
        }
        return Ok(HandlerOutput::ok(handover_out(existing, true)));
    }

    let qualification = match input.qualification_id {
        Some(qualification_id) => {
            store::lead_handover::get_qualification_tx(&mut *tx, ctx.tenant, qualification_id)
                .await
                .map_err(|error| store_error(error, action))?
                .filter(|qualification| qualification.card_id == input.card_id)
                .ok_or_else(|| ActionError::resource_not_found("such qualification"))?
        }
        None => store::lead_handover::latest_qualification_tx(&mut *tx, ctx.tenant, input.card_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "lead_not_qualified",
                    "the lead has no qualification record",
                )
            })?,
    };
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

    let (address, source) = contactable_lead_tx(
        &mut *tx,
        &ctx,
        input.card_id,
        &qualification.address,
        &qualification.source,
        action,
    )
    .await?;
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
    let created_by = recording_user(&ctx);
    let handover = store::lead_handover::insert_handover_tx(
        &mut *tx,
        ctx.tenant,
        &store::lead_handover::NewHandover {
            card_id: input.card_id,
            qualification_id: qualification.id,
            score: qualification.score,
            threshold: qualification.threshold,
            band: qualification.band.as_str(),
            criteria: qualification.criteria.clone(),
            evidence: qualification.evidence.clone(),
            address: &address,
            source: &source,
            owner_id: input.owner_id,
            note: note.as_deref(),
            created_by,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;

    ensure_typed_lead_tx(&mut *tx, &ctx, &card, &handover, &address, &source, action).await?;

    let mut meta = card.meta.clone();
    let object = meta.as_object_mut().ok_or_else(ActionError::internal)?;
    object.insert("lead_handover_id".to_owned(), json!(handover.id));
    object.insert("qualification_score".to_owned(), json!(qualification.score));
    object.insert("qualification_band".to_owned(), json!(qualification.band));
    object.insert("handover_owner_id".to_owned(), json!(input.owner_id));
    object.insert("handover_at".to_owned(), json!(handover.created_at));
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

    let comment = handover_comment(&handover);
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
            "qualification_band": qualification.band,
            "handover_owner_id": input.owner_id,
        }),
        card_json(&updated),
        card_json(&card),
    )
    .await?;

    Ok(HandlerOutput::created(handover_out(handover, false)))
}

/// Read one handover by id or card id.
#[crate::action(
    name = "lead.handover_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_handover_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadHandoverGetIn,
) -> Result<HandlerOutput<LeadHandoverOut>, ActionError> {
    let record = match (input.handover_id, input.card_id) {
        (Some(handover_id), None) => {
            store::lead_handover::get_handover_tx(&mut *tx, ctx.tenant, handover_id)
                .await
                .map_err(|error| store_error(error, "lead.handover_get"))?
        }
        (None, Some(card_id)) => {
            store::lead_handover::get_handover_by_card_tx(&mut *tx, ctx.tenant, card_id)
                .await
                .map_err(|error| store_error(error, "lead.handover_get"))?
        }
        _ => {
            return Err(invalid(
                "handover_id",
                "invalid_value",
                "name exactly one of handover_id or card_id",
            ));
        }
    }
    .ok_or_else(|| ActionError::resource_not_found("such handover"))?;
    Ok(HandlerOutput::ok(handover_out(record, false)))
}

/// One page of handover records, newest first.
#[crate::action(
    name = "lead.handover_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_handover_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadHandoverListIn,
) -> Result<Page<LeadHandoverOut>, ActionError> {
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::lead_handover::list_handovers_tx(
        &mut *tx,
        ctx.tenant,
        input.card_id,
        input.owner_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, "lead.handover_list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows
            .into_iter()
            .map(|row| handover_out(row, false))
            .collect(),
        next_cursor,
    })
}
