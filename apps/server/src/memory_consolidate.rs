//! `memory.consolidate` — derive one work-package digest and write it to `strata_rag` (S15).
//!
//! Enqueued on **run completion** and on memory-record lifecycle changes (owner decision
//! 2026-11-09; event-driven, no nightly sweep). The job:
//!
//! 1. takes a per-`(tenant, card)` advisory lock so two consolidations of one card cannot race,
//! 2. reads ALL active non-digest rows for the card (the canonical cumulative selector) and
//!    builds the deterministic digest (`work-package: <card_id>` header first — the header is
//!    what keeps strata's cross-source dedupe from collapsing two cards' identical notes),
//! 3. resolves the tenant's one memory store through `tenant_memory_store` under the store
//!    advisory lock (creating it on first use; never two root leaves),
//! 4. ingests the digest under `source_id = conveyor:work:<card>` and the `source_run` carried
//!    by the job payload (a retry reuses the same identity),
//! 5. writes the derived `kind='digest'` row (superseding the previous digest) and stamps the
//!    rendered rows in the same transaction,
//! 6. commits, then prunes every older run of that source — best-effort, after the commit.
//!
//! Replay/idempotency: the active rows' `content_hash` is stored in the digest meta; when the
//! newest active digest also records the `source_id`/`source_run` of an ingest and its hash
//! matches, there is nothing to ingest and no new digest row is written. The unchanged-memory
//! no-op still resolves the tenant's token, client and existing memory store read-only (never
//! creating a store) and performs one best-effort prune against the recorded ingested
//! `source_run`, so a transient prune failure is retried on the next consolidation; a missing
//! token, client or store only warns and the job still succeeds. A locally rebuilt digest (no
//! `source_run`) is ingested on the next consolidation. When no active rows remain, the stale
//! active digest is retired. The ingest call happens inside the caller's transaction, the same
//! deliberate cost `documents.ingest` records — the client timeout bounds the hold; the no-op
//! path ends its transaction before its best-effort prune.

use chrono::Utc;
use conveyor_actions::integrations::strata::{RAG_TOKEN_SECRET, Strata, StrataError};
use conveyor_actions::memory::store::{MemoryStoreResolveError, resolve_memory_store};
use conveyor_domain::TenantId;
use conveyor_domain::memory::{digest, digest_source_id, digest_source_run};
use conveyor_store as store;
use conveyor_store::secret::{SecretError, open_named_tx};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::worker::JobFailure;

/// Run one `memory.consolidate` job.
///
/// The digest is CUMULATIVE: it covers every active non-digest row for the card (the canonical
/// selector), not only rows not yet stamped. An unchanged active set hashes to the same
/// `content_hash` as the newest active digest; only when that digest also records an ingest's
/// `source_run` is the job a no-op (no document, no new row; a best-effort prune retry against
/// the recorded `source_run` still runs).
pub async fn run(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    let card_id = payload
        .get("card_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent("memory.consolidate needs a card_id"))?;
    // The consolidation identity is carried by the payload so a retry writes the same source_run.
    // Payloads queued before the identity existed (and direct test calls) get a fresh one.
    let consolidation_id = payload
        .get("consolidation_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .or_else(|| {
            payload
                .get("source_run")
                .and_then(Value::as_str)
                .and_then(|raw| Uuid::parse_str(raw).ok())
        })
        .unwrap_or_else(Uuid::now_v7);
    let source_run = digest_source_run(consolidation_id);

    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    store::memory::lock_memory_consolidation_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;

    let as_of = Utc::now();
    let rows = store::memory::active_for_consolidation_tx(&mut tx, tenant, card_id, as_of)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    if rows.is_empty() {
        // Nothing active to consolidate: retire any still-active digest so the prompt and cold
        // recall cannot keep serving facts that are now excluded/expired/superseded.
        let retired = store::memory::retire_active_digest_tx(&mut tx, tenant, card_id, as_of)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        if retired.is_some() {
            tx.commit()
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        }
        return Ok(());
    }
    let digest = digest(card_id, &rows).map_err(|error| {
        JobFailure::permanent(format!(
            "memory.consolidate: cannot build a digest: {error}"
        ))
    })?;
    let previous_meta = store::memory::latest_digest_meta_tx(&mut tx, tenant, card_id, as_of)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    if let Some(ingested_run) = previous_meta.as_ref().and_then(|meta| {
        store::memory::ingested_digest_source_run(meta, card_id, &digest.content_hash)
    }) {
        // Unchanged active memory already ingested under a recorded source_run: the accumulated
        // digest covers it byte-for-byte. A locally rebuilt digest (no source_run) is not
        // ingested yet, so it falls through and is ingested now.
        //
        // The post-commit prune is best-effort, so an earlier run may have committed this digest
        // and then failed to prune an older strata run. Retry that prune against the recorded
        // source_run so the stale run cannot linger forever (recall would keep dropping its hits
        // as `digest_stale`). Every prerequisite is best-effort here: a missing token, client,
        // store or a failed prune only warns and the job still succeeds.
        let prerequisites = no_op_prune_prerequisites(&mut tx, tenant).await;
        // Nothing is retained on the no-op path (store resolution may cache an existing leaf;
        // the rollback discards it); end the transaction, releasing its tx-scoped advisory
        // locks, before the upstream HTTP call.
        let _ = tx.rollback().await;
        if let Some((token, client)) = prerequisites {
            let source_id = digest_source_id(card_id);
            if let Err(error) = client
                .prune_source(&token, tenant, &source_id, &ingested_run)
                .await
            {
                tracing::warn!(
                    %error,
                    %card_id,
                    "memory.consolidate: unchanged digest; best-effort prune retry failed"
                );
            }
        }
        return Ok(());
    }
    let context = store::memory::context_for_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;

    let token = match open_named_tx(&mut tx, tenant, RAG_TOKEN_SECRET).await {
        Ok(bytes) => String::from_utf8(bytes).map_err(|_| {
            JobFailure::permanent(format!(
                "memory.consolidate: {RAG_TOKEN_SECRET} is not a UTF-8 bearer token"
            ))
        })?,
        Err(SecretError::NotFound) => {
            return Err(JobFailure::permanent(format!(
                "memory.consolidate: this tenant has no {RAG_TOKEN_SECRET} secret"
            )));
        }
        Err(error) => {
            return Err(JobFailure::retryable(format!(
                "memory.consolidate: cannot read {RAG_TOKEN_SECRET}: {error}"
            )));
        }
    };
    let token = token.trim().to_owned();
    let client = Strata::from_env().ok_or_else(|| {
        JobFailure::permanent(
            "memory.consolidate: CONVEYOR_EXTERNAL_STRATA_RAG_URL is not configured",
        )
    })?;

    let store_id = resolve_memory_store(&mut tx, &client, &token, tenant, true)
        .await
        .map_err(store_failure)?
        .ok_or_else(|| {
            JobFailure::permanent("memory.consolidate: the tenant memory store could not be made")
        })?;
    let source_id = digest_source_id(card_id);
    let document = json!({
        "text": &digest.body,
        "source": "conveyor",
        "source_id": &source_id,
        "source_run": &source_run,
        "metadata": {
            "project_id": context.project_id,
            "card_id": card_id,
            "run_ids": context.run_ids,
            "capability_ids": context.capability_ids,
            "last_consolidated_at": as_of,
            "consolidation_id": consolidation_id,
            "rows_offered": digest.rows_offered,
            "rows_kept": digest.rows_kept,
            "truncated": digest.truncated,
            "content_hash": &digest.content_hash,
        },
    });
    let response = client
        .ingest_document(&token, tenant, store_id, &document)
        .await
        .map_err(strata_failure)?;
    verify_ingest_response(&response, &source_id, &source_run)?;

    store::memory::write_digest_with_provenance_tx(
        &mut tx,
        tenant,
        card_id,
        &digest,
        Some(&source_id),
        Some(&source_run),
    )
    .await
    .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;

    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;

    // Immutable documents: keep exactly the run just written, delete every older one. The DB
    // digest row is already committed, so a prune failure is best-effort and never rolls back or
    // fails the job: the next consolidation retries the prune with the recorded `source_run` —
    // on the ingest path after its commit, and on the unchanged-memory no-op path before it
    // returns. The ingest above is a precondition (strata refuses a prune whose `except_run`
    // carries no document, `empty_sync_run` measured 2026-11-09).
    if let Err(error) = client
        .prune_source(&token, tenant, &source_id, &source_run)
        .await
    {
        tracing::warn!(
            %error,
            %card_id,
            "memory.consolidate: digest committed; best-effort prune of the older run failed"
        );
    }
    Ok(())
}

/// Check that the ingest response names the document or the `source_run` we just wrote, so the
/// prune's `except_run` cannot be sent against a document the upstream did not confirm.
fn verify_ingest_response(
    response: &Value,
    source_id: &str,
    source_run: &str,
) -> Result<(), JobFailure> {
    let Some(object) = response.as_object() else {
        return Err(JobFailure::permanent(
            "memory.consolidate: the ingest response is not a JSON object",
        ));
    };
    let nested = object.get("document").and_then(Value::as_object);
    let field = |name: &str| response_field(object, nested, name);
    if let Some(value) = field("source_run")
        && value != source_run
    {
        return Err(JobFailure::permanent(format!(
            "memory.consolidate: the ingest response named source_run {value:?}, expected {source_run:?}"
        )));
    }
    if let Some(value) = field("source_id")
        && value != source_id
    {
        return Err(JobFailure::permanent(format!(
            "memory.consolidate: the ingest response named source_id {value:?}, expected {source_id:?}"
        )));
    }
    let names_run = field("source_run") == Some(source_run);
    let names_document = field("id").is_some_and(|value| !value.is_empty())
        || field("document_id").is_some_and(|value| !value.is_empty());
    if !names_run && !names_document {
        return Err(JobFailure::permanent(
            "memory.consolidate: the ingest response named neither the document nor its source_run",
        ));
    }
    Ok(())
}

fn response_field<'a>(
    object: &'a serde_json::Map<String, Value>,
    nested: Option<&'a serde_json::Map<String, Value>>,
    name: &str,
) -> Option<&'a str> {
    object.get(name).and_then(Value::as_str).or_else(|| {
        nested
            .and_then(|document| document.get(name))
            .and_then(Value::as_str)
    })
}

/// The token, client and existing memory store needed to retry a best-effort prune on the
/// unchanged-memory no-op path.
///
/// Never creates a store (`create_if_missing = false`); any missing prerequisite is logged as a
/// warning and yields `None`, because the no-op path must still succeed.
async fn no_op_prune_prerequisites(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Option<(String, Strata)> {
    let token = match open_named_tx(&mut *conn, tenant, RAG_TOKEN_SECRET).await {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(token) => token.trim().to_owned(),
            Err(_) => {
                tracing::warn!(
                    "memory.consolidate: no-op prune skipped: {RAG_TOKEN_SECRET} is not a UTF-8 \
                     bearer token"
                );
                return None;
            }
        },
        Err(SecretError::NotFound) => {
            tracing::warn!(
                "memory.consolidate: no-op prune skipped: this tenant has no {RAG_TOKEN_SECRET} \
                 secret"
            );
            return None;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                "memory.consolidate: no-op prune skipped: cannot read {RAG_TOKEN_SECRET}"
            );
            return None;
        }
    };
    let Some(client) = Strata::from_env() else {
        tracing::warn!(
            "memory.consolidate: no-op prune skipped: CONVEYOR_EXTERNAL_STRATA_RAG_URL is not \
             configured"
        );
        return None;
    };
    match resolve_memory_store(&mut *conn, &client, &token, tenant, false).await {
        Ok(Some(_store_id)) => Some((token, client)),
        Ok(None) => {
            tracing::warn!(
                "memory.consolidate: no-op prune skipped: the tenant has no memory store"
            );
            None
        }
        Err(error) => {
            tracing::warn!(
                %error,
                "memory.consolidate: no-op prune skipped: the tenant memory store could not be \
                 resolved"
            );
            None
        }
    }
}

/// A store-resolution failure as a job failure.
fn store_failure(error: MemoryStoreResolveError) -> JobFailure {
    match error {
        MemoryStoreResolveError::Memory(store::memory::MemoryStoreError::Database(error)) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        MemoryStoreResolveError::Memory(error) => {
            JobFailure::permanent(format!("memory.consolidate: {error}"))
        }
        MemoryStoreResolveError::Strata(error) => strata_failure(error),
    }
}

/// A strata error as a job failure: auth and protocol defects are permanent; transient transport,
/// 5xx and refusals (the documented retryable class) are retried.
fn strata_failure(error: StrataError) -> JobFailure {
    match error {
        StrataError::Unauthorized | StrataError::Protocol => {
            JobFailure::permanent(format!("memory.consolidate: {error}"))
        }
        StrataError::Unavailable => {
            JobFailure::permanent("memory.consolidate: strata_rag is not configured")
        }
        StrataError::Refused { .. }
        | StrataError::NotFound
        | StrataError::Server { .. }
        | StrataError::Transport(_) => {
            JobFailure::retryable(format!("memory.consolidate: {error}"))
        }
    }
}
