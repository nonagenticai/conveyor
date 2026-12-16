#![forbid(unsafe_code)]
//! `capability_domains.list` · `.update` — the tenant's capability-domain vocabulary (#2377).
//!
//! `list` ensures the nine seeded domains exist and returns them in code order, so a caller never
//! has to know the seed order. `update` renames one domain's label under `If-Match`; the code is
//! identity and is not editable.

use sqlx::PgConnection;

use conveyor_store as store;

use crate::capability::{
    CapabilityDomainListIn, CapabilityDomainUpdateIn, DomainOut, invalid, store_error,
};
use crate::control::{etag_of, require_precondition_with};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One domain row as the wire returns it.
fn domain_out(record: &store::capability_domain::DomainRecord) -> DomainOut {
    DomainOut {
        id: record.id,
        code: record.code.clone(),
        label: record.label.clone(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The tenant's capability domains, seeded on first read and ordered by code.
#[crate::action(
    name = "capability_domains.list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capability_domains_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: CapabilityDomainListIn,
) -> Result<Vec<DomainOut>, ActionError> {
    let mut rows = store::capability_domain::ensure_capability_domains_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, "capability_domains.list", "capability domain"))?;
    rows.sort_by(|left, right| left.code.cmp(&right.code));
    Ok(rows.iter().map(domain_out).collect())
}

/// Rename one capability domain's label. `If-Match` is required and a stale one answers `412`
/// with the current document.
#[crate::action(
    name = "capability_domains.update",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capability_domains_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityDomainUpdateIn,
) -> Result<HandlerOutput<DomainOut>, ActionError> {
    let action = "capability_domains.update";
    // Read the current row so a stale `If-Match` can answer with the representation the caller
    // should now be looking at. There is no get-by-id store function, so read the domain list.
    let current = store::capability_domain::list_capability_domains_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action, "capability domain"))?
        .into_iter()
        .find(|row| row.id == input.domain_id)
        .ok_or_else(|| ActionError::resource_not_found("capability domain"))?;
    let expected = require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(domain_out(&current)).unwrap_or(serde_json::Value::Null),
    )?;

    let label = input.label.trim();
    if label.is_empty() {
        return Err(invalid("label", "required", "must not be empty"));
    }

    let record = match store::capability_domain::update_capability_domain_tx(
        &mut *tx,
        ctx.tenant,
        input.domain_id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        label,
    )
    .await
    {
        Ok(record) => record,
        Err(store::capability::CapabilityStoreError::VersionMismatch { current: moved }) => {
            // The row moved between our read and the store's lock. Nothing was written; re-read
            // so the `412` still carries the current representation (CONTRACT §3).
            let latest = store::capability_domain::list_capability_domains_tx(&mut *tx, ctx.tenant)
                .await
                .map_err(|error| store_error(error, action, "capability domain"))?
                .into_iter()
                .find(|row| row.id == input.domain_id);
            return match latest {
                Some(row) => Err(ActionError::precondition_with(
                    serde_json::to_value(domain_out(&row)).unwrap_or(serde_json::Value::Null),
                    format!(
                        "{action}: the capability domain is at version {moved}, not the version \
                         the caller supplied"
                    ),
                )),
                None => Err(ActionError::resource_not_found("capability domain")),
            };
        }
        Err(error) => return Err(store_error(error, action, "capability domain")),
    };
    Ok(HandlerOutput::ok(domain_out(&record)).with_etag(etag_of(record.version)))
}
