#![forbid(unsafe_code)]
//! Enquiry limits and the held enquiries a person reviews (#4595).
//!
//! `lead.capture` holds an enquiry over a soft limit instead of refusing it. A held enquiry is a
//! `lead_held_enquiry` row, never a card: everything downstream starts from a card or its event,
//! so nothing can run for it. `lead.held_list` shows the undecided ones and `lead.held_decide`
//! lets a person release them (they become leads) or dismiss them (address and content are
//! erased). Undecided enquiries are never deleted automatically.
//!
//! The soft limits are tenant settings (`tenant.settings -> lead_intake`). The held ceilings are
//! constants: they protect the database, not a tenant's workload.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::lead::{Enquiry, EnquiryContent, lock_intake, record_enquiry};
use crate::spec::HandlerOutput;
use crate::views::PageIn;

/// The `tenant.settings` key that holds the soft limits.
pub const LEAD_INTAKE_SETTINGS_KEY: &str = "lead_intake";
/// Default enquiries per address that go straight through in a rolling 24 hours.
pub const DEFAULT_PER_ADDRESS_DAILY: i64 = 5;
/// Default enquiries per source that go straight through in a rolling 24 hours.
pub const DEFAULT_PER_SOURCE_DAILY: i64 = 100;
/// Default enquiries per tenant that go straight through in a rolling 24 hours.
pub const DEFAULT_PER_TENANT_DAILY: i64 = 200;
/// The highest value a tenant may set for any soft limit.
pub const MAX_DAILY_LIMIT: i64 = 1_000;
/// Undecided held enquiries one source may have, so one flooded form cannot block the others.
pub const HELD_CEILING_PER_SOURCE: i64 = 1_000;
/// Undecided held enquiries one tenant may have.
pub const HELD_CEILING_PER_TENANT: i64 = 2_500;
/// The most enquiries one decision may name.
pub const MAX_DECISION_IDS: usize = 50;

/// The soft limits in force for a tenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IntakeLimits {
    /// Enquiries per address in a rolling 24 hours before the next is held.
    pub per_address_daily: i64,
    /// Enquiries per source in a rolling 24 hours before the next is held.
    pub per_source_daily: i64,
    /// Enquiries per tenant in a rolling 24 hours before the next is held.
    pub per_tenant_daily: i64,
}

/// Read the soft limits from `tenant.settings -> lead_intake`.
///
/// A missing, non-integer or out-of-range (1–1000) value falls back to that limit's default, so a
/// mistake in the settings can neither switch protection off nor hold every enquiry.
pub fn parse_intake_limits(tenant_settings: &Value) -> IntakeLimits {
    let config = tenant_settings.get(LEAD_INTAKE_SETTINGS_KEY);
    let read = |key: &str, default: i64| {
        let Some(value) = config.and_then(|config| config.get(key)) else {
            return default;
        };
        match value.as_i64() {
            Some(limit) if (1..=MAX_DAILY_LIMIT).contains(&limit) => limit,
            _ => {
                tracing::warn!(
                    key,
                    "lead_intake: invalid limit in tenant settings; default used"
                );
                default
            }
        }
    };
    IntakeLimits {
        per_address_daily: read("per_address_daily", DEFAULT_PER_ADDRESS_DAILY),
        per_source_daily: read("per_source_daily", DEFAULT_PER_SOURCE_DAILY),
        per_tenant_daily: read("per_tenant_daily", DEFAULT_PER_TENANT_DAILY),
    }
}

pub(crate) async fn intake_limits_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<IntakeLimits, ActionError> {
    let settings = store::actions::tenant_get(&mut *tx, tenant)
        .await
        .map_err(|error| store_error(error, action))?
        .map(|row| row.settings)
        .unwrap_or(Value::Null);
    Ok(parse_intake_limits(&settings))
}

/// Which soft limit the next enquiry would pass, if any. The caller holds the intake lock.
///
/// Captures that came from a release are not counted: a person clearing the review list must not
/// cause the next real enquiry to be held.
pub(crate) async fn limit_reached_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    enquiry: &Enquiry,
    action: &str,
) -> Result<Option<&'static str>, ActionError> {
    let limits = intake_limits_tx(&mut *tx, tenant, action).await?;
    let (address, source, total): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE address = $2),
                count(*) FILTER (WHERE source = $3),
                count(*)
           FROM lead_capture
          WHERE tenant_id = $1
            AND held_enquiry_id IS NULL
            AND created_at > now() - interval '24 hours'",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.address)
    .bind(&enquiry.source)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(if address >= limits.per_address_daily {
        Some("address_limit")
    } else if source >= limits.per_source_daily {
        Some("source_limit")
    } else if total >= limits.per_tenant_daily {
        Some("tenant_limit")
    } else {
        None
    })
}

/// A stored held enquiry: its id, when it was received, and whether it was already held.
pub(crate) struct Held {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub already_held: bool,
}

/// Find an undecided held enquiry with identical content.
pub(crate) async fn find_identical_held_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    enquiry: &Enquiry,
    content_sha256: &str,
    action: &str,
) -> Result<Option<Held>, ActionError> {
    let row: Option<(Uuid, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, created_at
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND source = $2 AND status = 'held' AND content_sha256 = $3
          ORDER BY id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.source)
    .bind(content_sha256)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(row.map(|(id, created_at)| Held {
        id,
        created_at,
        already_held: true,
    }))
}

/// Hold one enquiry for review, or refuse it at the ceiling. The caller holds the intake lock.
///
/// The refusal says plainly that nothing was recorded and names no limit, count or window: a
/// website may show it to the sender as it is.
pub(crate) async fn hold_enquiry_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    enquiry: &Enquiry,
    content_sha256: &str,
    reason: &str,
    action: &str,
) -> Result<Held, ActionError> {
    let (source, total): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE source = $2), count(*)
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held'",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.source)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if source >= HELD_CEILING_PER_SOURCE || total >= HELD_CEILING_PER_TENANT {
        tracing::warn!(
            tenant = %tenant.as_uuid(),
            held_for_source = source,
            held_for_tenant = total,
            "lead.capture: the held-enquiry ceiling is reached; the enquiry was not recorded"
        );
        return Err(ActionError::new(
            429,
            "enquiry_not_recorded",
            "this enquiry was not recorded; please try again later or contact us another way",
        ));
    }
    let content = serde_json::to_value(&enquiry.content).map_err(|_| ActionError::internal())?;
    let (id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO lead_held_enquiry
             (tenant_id, source, reason, address, content, content_sha256)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(&enquiry.source)
    .bind(reason)
    .bind(&enquiry.address)
    .bind(content)
    .bind(content_sha256)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(Held {
        id,
        created_at,
        already_held: false,
    })
}

/// One undecided held enquiry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldEnquiryOut {
    /// The held enquiry id.
    pub id: Uuid,
    /// The sender's address. It is not verified.
    pub address: String,
    /// The source the enquiry came from.
    pub source: String,
    /// The sender's name, or the address when none was given.
    pub name: String,
    /// The message.
    pub message: String,
    /// Why it was held: `address_limit`, `source_limit` or `tenant_limit`.
    pub reason: String,
    /// When it was received.
    pub created_at: DateTime<Utc>,
}

/// `lead.held_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldEnquiriesOut {
    /// The undecided enquiries, oldest first.
    pub items: Vec<HeldEnquiryOut>,
    /// The cursor for the next page, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// How many enquiries wait for a decision.
    pub held_total: i64,
    /// How many may wait before new ones over a limit are refused.
    pub held_ceiling: i64,
    /// The soft limits in force for this tenant.
    pub limits: IntakeLimits,
}

/// List the enquiries held for review, oldest first.
#[crate::action(
    name = "lead.held_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_held_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageIn,
) -> Result<HandlerOutput<HeldEnquiriesOut>, ActionError> {
    let action = "lead.held_list";
    let limit = store::actions::clamp_limit(input.limit);
    let after = match input.cursor.as_deref() {
        None => None,
        Some(raw) => Some(Uuid::parse_str(raw).map_err(|_| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows: Vec<(Uuid, String, String, Value, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, address, source, content, reason, created_at
           FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held' AND ($2::uuid IS NULL OR id > $2)
          ORDER BY id
          LIMIT $3",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(after)
    .bind(limit + 1)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(|row| row.0.to_string())
    } else {
        None
    };
    let held_total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lead_held_enquiry WHERE tenant_id = $1 AND status = 'held'",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let mut items = Vec::with_capacity(rows.len());
    for (id, address, source, content, reason, created_at) in rows {
        let content: EnquiryContent =
            serde_json::from_value(content).map_err(|_| ActionError::internal())?;
        items.push(HeldEnquiryOut {
            id,
            address,
            source,
            name: content.name,
            message: content.message,
            reason,
            created_at,
        });
    }
    Ok(HandlerOutput::ok(HeldEnquiriesOut {
        items,
        next_cursor,
        held_total,
        held_ceiling: HELD_CEILING_PER_TENANT,
        limits: intake_limits_tx(&mut *tx, ctx.tenant, action).await?,
    }))
}

/// What a person decides about held enquiries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HeldDecision {
    /// Record the enquiry as a lead.
    Release,
    /// Erase the enquiry's address and content.
    Dismiss,
}

/// `lead.held_decide` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldDecideIn {
    /// The held enquiries to decide, 1 to 50.
    pub ids: Vec<Uuid>,
    /// `release` makes each one a lead; `dismiss` erases its address and content for good.
    pub decision: HeldDecision,
}

/// One decided enquiry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldDecidedOut {
    /// The held enquiry id.
    pub id: Uuid,
    /// `released` or `dismissed`.
    pub status: String,
    /// The lead card a released enquiry is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// `lead.held_decide` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HeldDecideOut {
    /// The decided enquiries. Repeating the same decision returns the first result.
    pub items: Vec<HeldDecidedOut>,
}

/// Release held enquiries as leads, or dismiss them. Only a person may decide.
#[crate::action(
    name = "lead.held_decide",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_held_decide(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: HeldDecideIn,
) -> Result<HandlerOutput<HeldDecideOut>, ActionError> {
    let action = "lead.held_decide";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "person_required",
            "only a person may release or dismiss a held enquiry",
        ));
    }
    // Ordered and unique, so an enquiry named twice is decided once and older ones come first.
    let ids: BTreeSet<Uuid> = input.ids.iter().copied().collect();
    if ids.is_empty() || ids.len() > MAX_DECISION_IDS {
        return Err(invalid(
            "ids",
            "invalid_value",
            format!("name 1–{MAX_DECISION_IDS} held enquiries"),
        ));
    }
    lock_intake(&mut *tx, ctx.tenant).await?;

    let wanted = match input.decision {
        HeldDecision::Release => "released",
        HeldDecision::Dismiss => "dismissed",
    };
    let mut items = Vec::with_capacity(ids.len());
    for id in ids {
        #[derive(sqlx::FromRow)]
        struct Row {
            status: String,
            address: Option<String>,
            source: String,
            content: Option<Value>,
            card_id: Option<Uuid>,
            created_at: DateTime<Utc>,
        }
        let row: Row = sqlx::query_as(
            "SELECT status, address, source, content, card_id, created_at
               FROM lead_held_enquiry
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such held enquiry"))?;
        if row.status == wanted {
            items.push(HeldDecidedOut {
                id,
                status: row.status,
                card_id: row.card_id,
            });
            continue;
        }
        if row.status != "held" {
            return Err(ActionError::new(
                409,
                "enquiry_already_decided",
                format!("held enquiry {id} was already {}", row.status),
            ));
        }
        let card_id = match input.decision {
            HeldDecision::Dismiss => None,
            HeldDecision::Release => {
                let (Some(address), Some(content)) = (row.address, row.content) else {
                    return Err(ActionError::internal());
                };
                let content: EnquiryContent =
                    serde_json::from_value(content).map_err(|_| ActionError::internal())?;
                let enquiry = Enquiry {
                    address,
                    source: row.source,
                    content,
                };
                let recorded =
                    record_enquiry(&mut *tx, &ctx, enquiry, Some((id, row.created_at))).await?;
                Some(recorded.card.card.id)
            }
        };
        sqlx::query(
            "UPDATE lead_held_enquiry
                SET status = $3, card_id = $4, decided_by = $5, decided_at = now(),
                    address = NULL, content = NULL, content_sha256 = NULL
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(id)
        .bind(wanted)
        .bind(card_id)
        .bind(ctx.actor_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        items.push(HeldDecidedOut {
            id,
            status: wanted.to_owned(),
            card_id,
        });
    }
    Ok(HandlerOutput::ok(HeldDecideOut { items }))
}
