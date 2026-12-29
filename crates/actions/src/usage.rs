//! The usage-ledger drain: send un-drained `usage_event` rows to the billing shim.
//!
//! conveyor#2443 P1. The ledger is written by `store::usage` in the caller's transaction; this
//! module is the one writer that moves those rows to the billing shim through the declared
//! `billing.rollup` destination (`/api/usage/rollup`, `CONVEYOR_EXTERNAL_BILLING_SHIM_URL`).
//!
//! The send and the `drained_at` mark share one transaction: the rows are claimed with
//! `FOR UPDATE SKIP LOCKED`, each is POSTed, and it is marked drained before commit. A refused
//! send rolls the transaction back, so the row stays un-drained for a later run (at-least-once;
//! the shim dedupes on `subject`). Model units are never selected — they live in `inference_call`.

use conveyor_domain::TenantId;
use conveyor_store as store;
use sqlx::PgPool;

/// Why a drain did not complete.
#[derive(Debug, thiserror::Error)]
pub enum DrainError {
    /// The scoped transaction, the claim, or the mark failed; the rows stay un-drained.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// No billing shim destination is configured, so nothing can be sent.
    #[error("CONVEYOR_EXTERNAL_BILLING_SHIM_URL is not set; usage events stay undrained")]
    Unconfigured,
    /// The shim answered non-2xx for one event; the transaction rolls back.
    #[error("the billing shim refused a usage event: HTTP {status}")]
    Refused {
        /// The shim's status code.
        status: u16,
    },
    /// The HTTP call itself failed; the transaction rolls back.
    #[error("billing shim transport: {0}")]
    Transport(#[from] reqwest::Error),
}

/// Send every un-drained `usage_event` row for `tenant`, returning how many were sent.
pub async fn drain(pool: &PgPool, tenant: TenantId) -> Result<usize, DrainError> {
    let Some(base) = crate::invoke::service_url("billing_shim") else {
        return Err(DrainError::Unconfigured);
    };
    let url = format!("{}/api/usage/rollup", base.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(DrainError::Transport)?;

    let mut tx = store::begin_scoped(pool, tenant).await?;
    let events = store::usage::undrained_for_update_tx(&mut tx, tenant).await?;
    let mut sent = 0usize;
    for event in &events {
        let body = serde_json::json!({
            "tenant_id": tenant.as_uuid(),
            "kind": &event.kind,
            "subject": &event.subject,
            "quantity": event.quantity,
        });
        let response = client.post(&url).json(&body).send().await?;
        if !response.status().is_success() {
            return Err(DrainError::Refused {
                status: response.status().as_u16(),
            });
        }
        store::usage::mark_drained_tx(&mut tx, tenant, event.id).await?;
        sent += 1;
    }
    tx.commit().await?;
    Ok(sent)
}
