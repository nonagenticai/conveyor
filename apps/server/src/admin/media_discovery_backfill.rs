#![forbid(unsafe_code)]
//! `conveyor admin media-discovery-backfill` — seed the canonical `media_discovery` BYO service
//! for existing tenants that only carry the legacy sealed `licence.token`.
//!
//! Contract v2 makes `media_discovery` a canonical BYO catalogue service: its destination is the
//! tenant's `tenant_service_endpoint` row (`destination_url`) and its credential is the sealed
//! `media_discovery.token`. A tenant provisioned before that change has only `licence.token`, so
//! this operator command, for every tenant holding a sealed `licence.token` and missing the
//! `media_discovery` row or secret, inserts the row (`https://media-discovery.internal`, format
//! `native`, settings `{}`) and seals the raw licence bearer (unwrapping a `{"token": …}`
//! envelope) as `media_discovery.token`, writing one outbox event and one `audit_event` row per
//! changed tenant.
//!
//! Idempotent: a second run sees the row and secret and changes nothing. `--dry-run` reports the
//! planned changes and writes nothing. The token value is never printed or logged.

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The destination seeded for a backfilled `media_discovery` row.
pub const DESTINATION_URL: &str = "https://media-discovery.internal";
/// The catalogue format of `media_discovery`.
pub const API_FORMAT: &str = "native";
/// The legacy sealed secret the backfill reads.
pub const LICENCE_TOKEN_SECRET: &str = "licence.token";
/// The canonical sealed secret the backfill writes.
pub const MEDIA_DISCOVERY_TOKEN_SECRET: &str = "media_discovery.token";
/// The canonical catalogue service key.
pub const SERVICE: &str = "media_discovery";

/// What one tenant's backfill did (never a token).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TenantOutcome {
    /// The tenant slug.
    pub tenant: String,
    /// Whether the `media_discovery` row was inserted (or would be in a dry run).
    pub row_inserted: bool,
    /// Whether `media_discovery.token` was sealed (or would be in a dry run).
    pub secret_sealed: bool,
    /// Why nothing changed, when nothing changed; never a token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped_reason: Option<String>,
}

/// The full backfill report (never a token).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BackfillReport {
    /// Whether this was a dry run (no row, secret or event was written).
    pub dry_run: bool,
    /// Tenants inspected.
    pub tenants_scanned: usize,
    /// Tenants whose `media_discovery` row was inserted.
    pub rows_inserted: usize,
    /// Tenants whose `media_discovery.token` was sealed.
    pub secrets_sealed: usize,
    /// Tenants left unchanged.
    pub skipped: usize,
    /// One outcome per tenant.
    pub tenants: Vec<TenantOutcome>,
}

/// The raw bearer a sealed licence value carries: raw text, or the licences API's
/// `{"token": "…", …}` envelope. Returns `None` for an empty or unusable value.
pub fn licence_bearer(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8(bytes.to_vec()).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if trimmed.starts_with('{') {
        let document: Value = serde_json::from_str(trimmed).ok()?;
        document
            .get("token")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .map(str::to_owned)?
    } else {
        trimmed.to_owned()
    };
    if candidate.is_empty() || !candidate.bytes().all(|byte| byte.is_ascii_graphic()) {
        return None;
    }
    Some(candidate)
}

/// Backfill `media_discovery` for every tenant holding a sealed `licence.token`.
///
/// With `dry_run` nothing is written (no row, no secret, no audit event).
pub async fn run(pool: &PgPool, dry_run: bool) -> Result<BackfillReport, String> {
    let tenants: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, slug FROM tenant ORDER BY slug")
        .fetch_all(pool)
        .await
        .map_err(|error| format!("list tenants: {error}"))?;
    let mut report = BackfillReport {
        dry_run,
        ..BackfillReport::default()
    };
    for (raw_id, slug) in tenants {
        report.tenants_scanned += 1;
        let tenant = TenantId::from_uuid(raw_id)
            .map_err(|_| format!("tenant {slug:?}: unusable (nil) id"))?;
        let outcome = backfill_tenant(pool, tenant, &slug, dry_run).await?;
        if outcome.row_inserted {
            report.rows_inserted += 1;
        }
        if outcome.secret_sealed {
            report.secrets_sealed += 1;
        }
        if !outcome.row_inserted && !outcome.secret_sealed {
            report.skipped += 1;
        }
        report.tenants.push(outcome);
    }
    Ok(report)
}

async fn backfill_tenant(
    pool: &PgPool,
    tenant: TenantId,
    slug: &str,
    dry_run: bool,
) -> Result<TenantOutcome, String> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| format!("tenant {slug:?}: begin transaction: {error}"))?;

    // The legacy bearer: the tenant must hold a sealed licence.token.
    let licence = match store::secret::open_named_tx(&mut tx, tenant, LICENCE_TOKEN_SECRET).await {
        Ok(bytes) => Some(bytes),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => {
            return Err(format!(
                "tenant {slug:?}: open {LICENCE_TOKEN_SECRET}: {error}"
            ));
        }
    };
    let Some(licence) = licence else {
        let _ = tx.rollback().await;
        return Ok(TenantOutcome {
            tenant: slug.to_owned(),
            row_inserted: false,
            secret_sealed: false,
            skipped_reason: Some(format!("no sealed {LICENCE_TOKEN_SECRET}")),
        });
    };
    let Some(bearer) = licence_bearer(&licence) else {
        let _ = tx.rollback().await;
        return Ok(TenantOutcome {
            tenant: slug.to_owned(),
            row_inserted: false,
            secret_sealed: false,
            skipped_reason: Some(format!("{LICENCE_TOKEN_SECRET} carries no usable bearer")),
        });
    };

    let has_row: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM tenant_service_endpoint
                         WHERE tenant_id = $1 AND service = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(SERVICE)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| format!("tenant {slug:?}: read the media_discovery row: {error}"))?;
    let has_secret: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM secret WHERE tenant_id = $1 AND name = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(MEDIA_DISCOVERY_TOKEN_SECRET)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| format!("tenant {slug:?}: read the media_discovery secret: {error}"))?;

    if has_row && has_secret {
        let _ = tx.rollback().await;
        return Ok(TenantOutcome {
            tenant: slug.to_owned(),
            row_inserted: false,
            secret_sealed: false,
            skipped_reason: Some("already backfilled".to_owned()),
        });
    }

    let row_inserted = !has_row;
    let secret_sealed = !has_secret;
    if dry_run {
        let _ = tx.rollback().await;
        return Ok(TenantOutcome {
            tenant: slug.to_owned(),
            row_inserted,
            secret_sealed,
            skipped_reason: None,
        });
    }

    if row_inserted {
        sqlx::query(
            "INSERT INTO tenant_service_endpoint
                (tenant_id, service, destination_url, api_format, settings)
             VALUES ($1, $2, $3, $4, '{}'::jsonb)
             ON CONFLICT (tenant_id, service) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(SERVICE)
        .bind(DESTINATION_URL)
        .bind(API_FORMAT)
        .execute(&mut *tx)
        .await
        .map_err(|error| format!("tenant {slug:?}: insert the media_discovery row: {error}"))?;
    }
    if secret_sealed {
        store::secret::create_secret_tx(
            &mut tx,
            tenant,
            MEDIA_DISCOVERY_TOKEN_SECRET,
            bearer.as_bytes(),
            "tenant",
        )
        .await
        .map_err(|error| {
            format!("tenant {slug:?}: seal {MEDIA_DISCOVERY_TOKEN_SECRET}: {error}")
        })?;
    }
    let audit = store::NewEvent {
        topic: format!("tenant_service_endpoint:{}", tenant.as_uuid()),
        event_type: "service_endpoint.backfill".to_owned(),
        aggregate_type: "tenant_service_endpoint".to_owned(),
        aggregate_id: tenant.as_uuid(),
        payload: json!({
            "service": SERVICE,
            "destination_url": DESTINATION_URL,
            "api_format": API_FORMAT,
            "row_inserted": row_inserted,
            "token_sealed": secret_sealed,
            "source_secret": LICENCE_TOKEN_SECRET,
        }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut tx, tenant, &audit)
        .await
        .map_err(|error| format!("tenant {slug:?}: append the backfill audit event: {error}"))?;
    let mut audit_row = store::audit::AuditEntry::service("service_endpoint.backfill", "ok");
    audit_row.resource_type = Some("tenant_service_endpoint".to_owned());
    audit_row.resource_id = Some(tenant.as_uuid());
    audit_row.details = json!({
        "service": SERVICE,
        "destination_url": DESTINATION_URL,
        "api_format": API_FORMAT,
        "row_inserted": row_inserted,
        "token_sealed": secret_sealed,
    });
    store::audit::record(&mut tx, tenant, &audit_row)
        .await
        .map_err(|error| format!("tenant {slug:?}: record the backfill audit row: {error}"))?;
    tx.commit()
        .await
        .map_err(|error| format!("tenant {slug:?}: commit the backfill: {error}"))?;

    Ok(TenantOutcome {
        tenant: slug.to_owned(),
        row_inserted,
        secret_sealed,
        skipped_reason: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_licence_bearer_is_raw_or_unwrapped_from_the_envelope() {
        assert_eq!(licence_bearer(b"raw-bearer").as_deref(), Some("raw-bearer"));
        assert_eq!(
            licence_bearer(br#"{"token":"enveloped-bearer","expires_at":"2030-01-01T00:00:00Z"}"#)
                .as_deref(),
            Some("enveloped-bearer")
        );
        assert_eq!(licence_bearer(br#"{"expires_at":"later"}"#), None);
        assert_eq!(licence_bearer(b"   "), None);
        assert_eq!(licence_bearer(b"bad token"), None);
    }
}
