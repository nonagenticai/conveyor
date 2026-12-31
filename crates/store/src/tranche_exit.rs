//! When a project counts as finished for the work that waits on it.
//!
//! The start of a project (`crates/actions/src/programme.rs`) and the unattended driver
//! (`apps/server/src/tranche_driver.rs`) ask this one function, so the driver never tries a start
//! the start itself refuses for an unfinished prerequisite.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::TenantId;
use crate::document::{DocumentStoreError, published_bodies_tx};

/// Whether a prerequisite project is FULLY DONE on the G8 standard: a `closed` row (not
/// `archived`), a published `closure-review` with no open item, and no `unproven` or `held-open`
/// claim.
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
    let reviews = published_bodies_tx(conn, tenant, project_id, "closure-review").await?;
    if reviews.is_empty() {
        return Ok(false);
    }
    for (_, _, body) in reviews {
        if !closure_review_open_items(&body)
            .is_some_and(|items| closure_review_items_are_none(&items))
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The lines of a closure review's `## Open items` section, blank lines and HTML comments removed;
/// `None` when the section is absent.
///
/// The extraction mirrors `scripts/ci/tests/closure_reviews.sh`'s `open_items` awk: the section
/// starts at a line beginning `## Open items` and ends at the next level-two heading.
pub fn closure_review_open_items(body: &str) -> Option<Vec<String>> {
    let mut inside = false;
    let mut items = Vec::new();
    for line in body.lines() {
        if !inside {
            if line.starts_with("## Open items") {
                inside = true;
            }
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("<!--") {
            continue;
        }
        items.push(trimmed.to_owned());
    }
    inside.then_some(items)
}

/// Whether the section records no open item: empty, or the one closed-set form.
///
/// The same set `closure_reviews.sh`'s `is_none` accepts — `none`, `no open items`, or `None.`,
/// case-insensitive, with an optional trailing period. One closed-set line beside any other text is
/// open: the review's own words decide, not a token somewhere in the section.
pub fn closure_review_items_are_none(items: &[String]) -> bool {
    match items {
        [] => true,
        [only] => {
            let normalised = only
                .trim()
                .trim_end_matches('.')
                .trim()
                .to_ascii_lowercase();
            normalised == "none" || normalised == "no open items"
        }
        _ => false,
    }
}
