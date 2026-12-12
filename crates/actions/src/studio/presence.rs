#![forbid(unsafe_code)]
//! M5V W8 — presence: who is in this timeline, derived from the invocation log (§9.3).
//!
//! No presence table exists (§1.2): `studio.presence_report` is a read whose invocation row is
//! the heartbeat, called every 15 s while the studio screen is open and on focus. The invocation
//! row itself carries only the input hash, so [`super::timeline`]'s document reference is read
//! from the `audit_event` written in the same bookkeeping transaction
//! (`conveyor_store::actions::studio_presence_tx`). The log cannot carry the cursor or the
//! selection without a schema change, so v1 answers *who is here* and their last-seen instant;
//! cursor-level presence is the additive fallback of §1.2 and waits on an owner decision.
//!
//! `studio.presence_list` returns the distinct members of the caller's tenant whose heartbeat for
//! the document is younger than [`PRESENCE_TTL_SECONDS`]. Both actions resolve the document in
//! the caller's tenant before reading, so a cross-tenant id is the same typed `404` as any other
//! studio read (§9.5).

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store as store;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::timeline::timeline_record_tx;

/// How long one heartbeat stays visible (§9.3: 30 s, twice the 15 s report interval).
pub const PRESENCE_TTL_SECONDS: i64 = 30;

/// `studio.presence_report` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PresenceReportIn {
    /// The timeline document the caller is viewing.
    pub document_id: Uuid,
    /// The playhead the caller is looking at. v1's log cannot store it (§9.3); the member is
    /// accepted so a client can send the design's shape and ignored until the fallback table is
    /// decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor_ticks: Option<u64>,
    /// The clip/track selection the caller holds; accepted and ignored for the same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<Value>,
}

/// `studio.presence_report` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PresenceReportOut {
    /// When this heartbeat was recorded.
    pub seen_at: DateTime<Utc>,
}

/// One present member.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PresenceMemberOut {
    /// The member's `app_user.id`.
    pub user_id: Uuid,
    /// The display name (`app_user.display_name`, falling back to the email and then the id).
    pub name: String,
    /// The newest heartbeat instant inside the TTL.
    pub last_seen: DateTime<Utc>,
}

/// `studio.presence_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PresenceListIn {
    /// The timeline document whose viewers to list.
    pub document_id: Uuid,
}

/// `studio.presence_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PresenceListOut {
    /// The heartbeat TTL the list applies, in seconds.
    pub ttl_s: u64,
    /// The members with a fresh heartbeat, newest first.
    pub members: Vec<PresenceMemberOut>,
}

/// Record one presence heartbeat: the invocation row is the presence record (§9.3).
#[crate::action(
    name = "studio.presence_report",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_presence_report(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PresenceReportIn,
) -> Result<HandlerOutput<PresenceReportOut>, ActionError> {
    // The read is the tenant check: a document in another tenant is the same typed 404 a
    // timeline read answers (§9.5), and the engine records the heartbeat only on success.
    timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    Ok(HandlerOutput::ok(PresenceReportOut {
        seen_at: Utc::now(),
    }))
}

/// Who is in this timeline: distinct members with a heartbeat inside the TTL.
#[crate::action(
    name = "studio.presence_list",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_presence_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PresenceListIn,
) -> Result<HandlerOutput<PresenceListOut>, ActionError> {
    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let mut members = store::actions::studio_presence_tx(
        &mut *tx,
        ctx.tenant,
        record.id,
        PRESENCE_TTL_SECONDS,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, document = %record.id, "studio.presence_list: read the heartbeats");
        ActionError::internal()
    })?;
    // The SQL orders by actor for the DISTINCT ON; the wire orders by recency so the UI's first
    // row is the most recent heartbeat.
    members.sort_by(|left, right| {
        right
            .last_seen
            .cmp(&left.last_seen)
            .then_with(|| left.user_id.cmp(&right.user_id))
    });
    Ok(HandlerOutput::ok(PresenceListOut {
        ttl_s: u64::try_from(PRESENCE_TTL_SECONDS).unwrap_or(30),
        members: members
            .into_iter()
            .map(|row| PresenceMemberOut {
                user_id: row.user_id,
                name: row.name,
                last_seen: row.last_seen,
            })
            .collect(),
    }))
}
