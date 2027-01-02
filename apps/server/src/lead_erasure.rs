#![forbid(unsafe_code)]
//! `lead.erase.finish` — what an erasure cannot do inside its database transaction (#4773).
//!
//! Each kind of work is tried on its own and closed only when it succeeded, so one service that is
//! down does not hold up the others and the receipt keeps showing what is still open. The job ends
//! in a failure while anything is open, and the queue tries again. Every step may run twice.
//!
//! The log holds ids and counts only.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::integrations::strata::Strata;
use conveyor_actions::integrations::strata_dependency::{StrataService, resolve_strata_dependency};
use conveyor_actions::memory::store::resolve_memory_store;
use conveyor_bus::{Bus, DEAD_STREAM, GROUP_PROCESS, GROUP_TOOL, stream_for};
use conveyor_domain::TenantId;
use conveyor_domain::memory::digest_source_id;
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::worker::JobFailure;

/// Where the receipt copy is stored: ids, counts and times, so that the erasures made after a
/// backup can be repeated when that backup is restored.
pub fn receipt_key(tenant: TenantId, erasure: Uuid) -> String {
    // Under the object store's one key scheme (`tenant/<tenant>/...`); a key outside it is refused
    // before it reaches the store, so the copy was never written (#4773).
    format!(
        "{}/{}/lead-erasures/{erasure}.json",
        conveyor_actions::storage::TENANT_PREFIX,
        tenant.as_uuid()
    )
}

/// Do the open follow-up work of one erasure.
pub async fn finish(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    let erasure = payload
        .get("erasure_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent("lead.erase.finish needs an erasure_id"))?;
    let db = |error: sqlx::Error| JobFailure::retryable(format!("database: {error}"));

    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let ids = store::lead_erasure::erased_ids_tx(&mut tx, tenant, erasure)
        .await
        .map_err(db)?;
    store::lead_erasure::clear_late_replies_tx(&mut tx, tenant, &ids)
        .await
        .map_err(db)?;
    let open = store::lead_erasure::open_followups_tx(&mut tx, tenant, erasure)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;

    let mut by_kind: BTreeMap<String, Vec<(Uuid, String)>> = BTreeMap::new();
    for (id, kind, reference) in open {
        by_kind.entry(kind).or_default().push((id, reference));
    }
    let mut failures: Vec<String> = Vec::new();
    for (kind, work) in by_kind {
        // The stream is read once for all its entries; everything else is one step per reference.
        let steps: Vec<Vec<(Uuid, String)>> = if kind == "event_stream" {
            vec![work]
        } else {
            work.into_iter().map(|item| vec![item]).collect()
        };
        for step in steps {
            let done: Vec<Uuid> = step.iter().map(|(id, _)| *id).collect();
            let reference = step.first().map_or("", |(_, reference)| reference.as_str());
            let result = match kind.as_str() {
                "event_stream" => clear_streams(tenant, &ids, &step).await,
                "file" => remove_file(pool, tenant, reference).await,
                "knowledge" => clear_knowledge(pool, tenant, reference).await,
                "receipt_copy" => store_receipt(pool, tenant, erasure).await,
                other => Err(format!("unknown follow-up {other}")),
            };
            match result {
                Ok(()) => store::lead_erasure::close_followups(pool, tenant, &done)
                    .await
                    .map_err(db)?,
                Err(error) => failures.push(format!("{kind}: {error}")),
            }
        }
    }
    if failures.is_empty() {
        tracing::info!(tenant = %tenant, %erasure, "lead.erase.finish");
        return Ok(());
    }
    failures.dedup();
    Err(JobFailure::retryable(format!(
        "lead.erase.finish: {}",
        failures.join("; ")
    )))
}

/// Delete the person's entries from the event streams: the events that were deleted, and older
/// entries that name one of the erased records. The message about the erasure itself stays.
async fn clear_streams(
    tenant: TenantId,
    ids: &[Uuid],
    step: &[(Uuid, String)],
) -> Result<(), String> {
    let url = crate::bus_relay::redis_url().ok_or("REDIS_URL is not set")?;
    let bus = Bus::connect(&url)
        .await
        .map_err(|error| error.to_string())?;
    let events: BTreeSet<String> = step
        .iter()
        .filter_map(|(_, reference)| reference.strip_prefix("event:"))
        .map(str::to_owned)
        .collect();
    let records: Vec<String> = ids.iter().map(Uuid::to_string).collect();
    let erased = |text: &str| {
        let envelope: Option<Value> = serde_json::from_str(text).ok();
        let field = |name: &str| {
            envelope
                .as_ref()
                .and_then(|envelope| envelope.get(name))
                .and_then(Value::as_str)
        };
        if field("topic") == Some("lead.erased") {
            return false;
        }
        field("id").is_some_and(|id| events.contains(id))
            || records.iter().any(|record| text.contains(record.as_str()))
    };
    let tenant_id = tenant.as_uuid();
    for stream in [
        stream_for(tenant_id, GROUP_PROCESS),
        stream_for(tenant_id, GROUP_TOOL),
        DEAD_STREAM.to_owned(),
    ] {
        bus.delete_matching(&stream, erased)
            .await
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Remove one file from object storage.
async fn remove_file(pool: &PgPool, tenant: TenantId, reference: &str) -> Result<(), String> {
    if let Some(document) = reference.strip_prefix("document:") {
        return crate::worker::document_purge(pool, tenant, &json!({"document_id": document}))
            .await
            .map_err(|error| error.to_string());
    }
    let key = reference
        .strip_prefix("object:")
        .ok_or("the reference names no file")?;
    let objects = Objects::from_env().ok_or("object storage is not configured")?;
    objects.delete(key).await.map_err(|error| error.to_string())
}

/// Replace the card's digest in the knowledge service with an empty one and remove every older
/// version. The service refuses to remove the last version of a source, so a neutral one stays.
async fn clear_knowledge(pool: &PgPool, tenant: TenantId, reference: &str) -> Result<(), String> {
    let card = reference
        .strip_prefix("card:")
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or("the reference names no card")?;
    let text = |error: &dyn std::fmt::Display| error.to_string();
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| text(&error))?;
    store::memory::lock_memory_consolidation_tx(&mut tx, tenant, card)
        .await
        .map_err(|error| text(&error))?;
    let dependency = resolve_strata_dependency(&mut tx, tenant, StrataService::Rag, None)
        .await
        .map_err(|error| text(&error))?;
    let client = Strata::from_base(&dependency.base_url)
        .ok_or("the knowledge service address is malformed")?
        .with_actor(dependency.actor);
    let token = dependency.token;
    let Some(store_id) = resolve_memory_store(&mut tx, &client, &token, tenant, false)
        .await
        .map_err(|error| text(&error))?
    else {
        return Err("the tenant's knowledge store was not found".to_owned());
    };
    let source_id = digest_source_id(card);
    let source_run = Uuid::now_v7().to_string();
    client
        .ingest_document(
            &token,
            tenant,
            store_id,
            &json!({
                "text": format!("work-package: {card}\nErased on request."),
                "source": "conveyor",
                "source_id": &source_id,
                "source_run": &source_run,
                "metadata": {"card_id": card, "erased": true},
            }),
        )
        .await
        .map_err(|error| text(&error))?;
    client
        .prune_source(&token, tenant, &source_id, &source_run)
        .await
        .map_err(|error| text(&error))?;
    tx.commit().await.map_err(|error| text(&error))
}

/// Store the receipt outside the database.
async fn store_receipt(pool: &PgPool, tenant: TenantId, erasure: Uuid) -> Result<(), String> {
    let objects = Objects::from_env().ok_or("object storage is not configured")?;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| error.to_string())?;
    let receipt: Value = sqlx::query_scalar(
        "SELECT to_jsonb(e) || jsonb_build_object('items', coalesce((
                    SELECT jsonb_agg(jsonb_build_array(i.place, i.row_id, i.outcome)
                                     ORDER BY i.place, i.row_id)
                      FROM lead_erasure_item i
                     WHERE i.tenant_id = e.tenant_id AND i.erasure_id = e.id), '[]'::jsonb))
           FROM lead_erasure e WHERE e.tenant_id = $1 AND e.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(erasure)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| error.to_string())?;
    tx.commit().await.map_err(|error| error.to_string())?;
    objects
        .put(
            &receipt_key(tenant, erasure),
            receipt.to_string().into_bytes().into(),
        )
        .await
        .map_err(|error| error.to_string())
}
