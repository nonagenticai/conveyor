//! When a project counts as finished for the work that waits on it.
//!
//! The start of a project (`crates/actions/src/programme.rs`) and the unattended driver
//! (`apps/server/src/tranche_driver.rs`) ask this one function, so the driver never tries a start
//! the start itself refuses for an unfinished prerequisite.

use chrono::{DateTime, Utc};
use conveyor_domain::project_meta;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::TenantId;
use crate::closure_review::closure_reviews_gap;
use crate::document::{DocumentStoreError, published_bodies_with_published_at_tx};

/// Whether a prerequisite project is FULLY DONE on the G8 standard: a `closed` row (not
/// `archived`), published closure reviews the close gate accepts, and no `unproven` or `held-open`
/// claim.
///
/// The reviews are read by [`closure_reviews_gap`], the close gate's own reading. A reopening time
/// that is no RFC 3339 time leaves the project unfinished: which reviews count is then unknown.
pub async fn project_fully_done_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    status: &str,
    meta: &Value,
) -> Result<bool, DocumentStoreError> {
    if status != "closed" {
        return Ok(false);
    }
    if meta
        .get("proof_status")
        .and_then(Value::as_str)
        .is_some_and(|value| value.to_lowercase().contains("unproven"))
    {
        return Ok(false);
    }
    if meta
        .get("acceptance_status")
        .and_then(Value::as_str)
        .is_some_and(|value| value.eq_ignore_ascii_case("held-open"))
    {
        return Ok(false);
    }
    let since = match meta.get(project_meta::REOPENED_AT) {
        None => None,
        Some(value) => match value
            .as_str()
            .and_then(|raw| raw.parse::<DateTime<Utc>>().ok())
        {
            Some(reopened_at) => Some(reopened_at),
            None => return Ok(false),
        },
    };
    let reviews =
        published_bodies_with_published_at_tx(conn, tenant, project_id, "closure-review").await?;
    Ok(!reviews.is_empty() && closure_reviews_gap(&reviews, since).is_none())
}
