#![forbid(unsafe_code)]
//! `memory.recall` — hot rows first, then the semantic digest derived from them.
//!
//! Hot rows are the record. A cold hit can never replace a hot row: the digest is derived, so
//! "hot wins" is structural — the two are returned in separate lists, hot first. A cold lookup is
//! optional: an unreachable strata degrades to hot rows plus a warning, never to an error and
//! never to a silent empty answer.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::TenantId;
use conveyor_domain::memory::{digest_source_id, rows_content_hash};
use conveyor_store::parent::{Parent, ParentError, ensure_parent_tx};

use conveyor_store::memory::{
    MemoryStoreError, active_for_consolidation_tx, hot_for_card_tx, latest_digest_meta_tx,
};

use crate::integrations::strata::{RAG_TOKEN_SECRET, Strata, StrataError};
use crate::integrations::strata_dependency::{
    StrataDependencyError, StrataService, resolve_strata_dependency,
};
use crate::invoke::{ActionError, HandlerCtx};
use crate::memory::MemoryOut;
use crate::memory::store::{MemoryStoreResolveError, resolve_memory_store};
use crate::spec::HandlerOutput;

/// Rows returned when the caller names no limit.
const DEFAULT_LIMIT: i64 = 50;
/// The largest limit the action accepts.
const MAX_LIMIT: i64 = 200;
/// How many requests one cold lookup may send to strata. One is the norm; a retry only happens
/// when older-run digest documents still ranked inside the requested `top_k` and hid the
/// current-run hits.
const MAX_COLD_ATTEMPTS: u32 = 4;
/// The largest `top_k` a cold retry may request from strata (four times [`MAX_LIMIT`]). Older
/// digest documents may linger until pruned, so the retry doubles `top_k`, but this cap bounds
/// the upstream work a dense stale corpus can force on one recall.
const MAX_COLD_TOP_K: i64 = 800;

/// `memory.recall`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecallIn {
    /// The work package (the card).
    pub card_id: Uuid,
    /// When present, also search the consolidated digest for this card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// How many hot rows and cold hits to return (default 50, maximum 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// `memory.recall`'s output. `hot` is the record; `cold` is the derived digest.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecallOut {
    /// The work package.
    pub card_id: Uuid,
    /// Hot rows, newest first.
    pub hot: Vec<MemoryOut>,
    /// Semantic hits filtered to the card's current digest: only hits whose `source_id` and
    /// `source_run` match the current digest row and the live active memory are returned.
    pub cold: Vec<Value>,
    /// True when the card's current digest had to shorten or drop rows to fit its byte cap.
    #[serde(default)]
    pub truncated: bool,
    /// True when a cold query was issued and the semantic half could not be searched.
    pub degraded: bool,
    /// Diagnostics for the semantic half, populated only when a cold `query` was issued: a
    /// `digest_stale` warning when stale cold hits were dropped, when the current digest has not
    /// been ingested yet, or when the card has no current digest matching the live active memory,
    /// and the detail of why strata was unavailable when `degraded` is true. With no query, this
    /// is empty.
    pub warnings: Vec<String>,
}

/// Recall a work package's memory.
#[crate::action(
    name = "memory.recall",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_recall(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryRecallIn,
) -> Result<HandlerOutput<MemoryRecallOut>, ActionError> {
    let action = "memory.recall";
    let limit = input.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    ensure_parent_tx(&mut *tx, ctx.tenant, Parent::Card, input.card_id)
        .await
        .map_err(|error| match error {
            ParentError::NotFound { .. } => ActionError::resource_not_found("such card"),
            _ => ActionError::internal(),
        })?;

    let hot: Vec<MemoryOut> = hot_for_card_tx(&mut *tx, ctx.tenant, input.card_id, limit)
        .await
        .map_err(memory_error)?
        .into_iter()
        .map(MemoryOut::from)
        .collect();
    let as_of = Utc::now();
    let digest_meta = latest_digest_meta_tx(&mut *tx, ctx.tenant, input.card_id, as_of)
        .await
        .map_err(memory_error)?;
    let truncated = if digest_meta
        .as_ref()
        .and_then(|meta| meta.get("truncated"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        digest_truncation_is_current(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            digest_meta.as_ref(),
            as_of,
        )
        .await
        .map_err(memory_error)?
    } else {
        false
    };

    let mut cold = Vec::new();
    let mut warnings = Vec::new();
    let mut degraded = false;

    if let Some(query) = input
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
    {
        match resolve_cold_client(&mut *tx, &ctx).await {
            Ok(client) => {
                let identity = cold_identity(
                    &mut *tx,
                    ctx.tenant,
                    input.card_id,
                    digest_meta.as_ref(),
                    as_of,
                )
                .await
                .map_err(memory_error)?;
                match search_cold_hits(&client, &ctx, input.card_id, query, &identity, limit).await
                {
                    Ok((hits, dropped)) => {
                        cold = hits;
                        if dropped > 0 {
                            warnings.push(format!(
                                "digest_stale: dropped {dropped} stale cold hit(s); the digest \
                                 does not match the current live memory"
                            ));
                        }
                        match identity {
                            ColdIdentityState::Current(_) => {}
                            ColdIdentityState::NotIngested => warnings.push(
                                "digest_stale: the current digest has not been ingested yet; cold \
                                 hits cannot be served"
                                    .to_owned(),
                            ),
                            ColdIdentityState::NoCurrentDigest if dropped == 0 => warnings.push(
                                "digest_stale: the card has no current digest matching the live \
                                 active memory; cold hits cannot be served"
                                    .to_owned(),
                            ),
                            ColdIdentityState::NoCurrentDigest => {}
                        }
                    }
                    Err(ColdError::Unauthorized(detail)) => {
                        return Err(ActionError::new(
                            502,
                            "upstream_failed",
                            format!("{action}: {detail}"),
                        ));
                    }
                    Err(ColdError::Dependency(detail)) => {
                        return Err(ActionError::new(
                            503,
                            "strata_dependency_unavailable",
                            format!("{action}: {detail}"),
                        ));
                    }
                    Err(ColdError::Unavailable(detail)) => {
                        degraded = true;
                        warnings.push(detail);
                    }
                }
            }
            Err(ColdError::Unauthorized(detail)) => {
                return Err(ActionError::new(
                    502,
                    "upstream_failed",
                    format!("{action}: {detail}"),
                ));
            }
            Err(ColdError::Dependency(detail)) => {
                return Err(ActionError::new(
                    503,
                    "strata_dependency_unavailable",
                    format!("{action}: {detail}"),
                ));
            }
            Err(ColdError::Unavailable(detail)) => {
                degraded = true;
                warnings.push(detail);
            }
        }
    }

    Ok(HandlerOutput::ok(MemoryRecallOut {
        card_id: input.card_id,
        hot,
        cold,
        truncated,
        degraded,
        warnings,
    }))
}

/// The live digest a cold hit must match: the card's canonical `source_id` and the
/// `source_run` recorded on the newest digest row.
struct ColdIdentity {
    source_id: String,
    source_run: String,
}

/// True when the newest digest's recorded `truncated` flag belongs to a digest whose
/// `content_hash` still matches the live active rows (the same hash check the prompt selector
/// uses). A digest left stale by a later exclude, supersede, expire or edit must not report the
/// old row's truncation as the current memory's state.
async fn digest_truncation_is_current(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    digest_meta: Option<&Value>,
    as_of: DateTime<Utc>,
) -> Result<bool, MemoryStoreError> {
    let Some(meta) = digest_meta else {
        return Ok(false);
    };
    let Some(recorded) = meta.get("content_hash").and_then(Value::as_str) else {
        return Ok(false);
    };
    let rows = active_for_consolidation_tx(&mut *tx, tenant, card_id, as_of).await?;
    if rows.is_empty() {
        return Ok(false);
    }
    Ok(rows_content_hash(&rows) == recorded)
}

/// The state of the card's newest active digest against the live hot-row state.
enum ColdIdentityState {
    /// A digest matches the live active rows and has been ingested: cold hits can be served
    /// against its recorded `source_run`.
    Current(ColdIdentity),
    /// A digest matches the live active rows by content hash but has not been ingested yet (no
    /// recorded `source_run`), so no cold hit can be current.
    NotIngested,
    /// There is no current digest matching the live active rows.
    NoCurrentDigest,
}

/// Validate cold hits against the current digest row and the live hot-row state.
///
/// [`ColdIdentityState::NoCurrentDigest`] means there is no digest that reflects the live
/// active rows: every cold hit is stale. A digest matches the live state only when its metadata
/// carries the card's canonical `source_id`, a `source_run`, and the `content_hash` of the
/// active rows now; a digest whose content hash matches but that has no recorded `source_run`
/// is [`ColdIdentityState::NotIngested`].
async fn cold_identity(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    digest_meta: Option<&Value>,
    as_of: DateTime<Utc>,
) -> Result<ColdIdentityState, MemoryStoreError> {
    let Some(meta) = digest_meta else {
        return Ok(ColdIdentityState::NoCurrentDigest);
    };
    let rows = active_for_consolidation_tx(&mut *tx, tenant, card_id, as_of).await?;
    if rows.is_empty() {
        return Ok(ColdIdentityState::NoCurrentDigest);
    }
    // The digest's recorded content hash is the hash of the active rows (`digest()` records the
    // same `rows_content_hash`); computing it directly avoids building a full digest body just
    // to validate a cold hit.
    let current_hash = rows_content_hash(&rows);
    let source_id = digest_source_id(card_id);
    let Some(source_run) =
        conveyor_store::memory::ingested_digest_source_run(meta, card_id, &current_hash)
    else {
        let matching_hash =
            meta.get("content_hash").and_then(Value::as_str) == Some(current_hash.as_str());
        let matching_source =
            meta.get("source_id").and_then(Value::as_str) == Some(source_id.as_str());
        let no_source_run = meta
            .get("source_run")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty);
        return Ok(if matching_hash && matching_source && no_source_run {
            ColdIdentityState::NotIngested
        } else {
            ColdIdentityState::NoCurrentDigest
        });
    };
    Ok(ColdIdentityState::Current(ColdIdentity {
        source_id,
        source_run,
    }))
}

fn hit_is_current(hit: &Value, identity: &ColdIdentity) -> bool {
    let source_id = hit.get("source_id").and_then(Value::as_str).or_else(|| {
        hit.get("metadata")
            .and_then(|metadata| metadata.get("source_id"))
            .and_then(Value::as_str)
    });
    let source_run = hit.get("source_run").and_then(Value::as_str).or_else(|| {
        hit.get("metadata")
            .and_then(|metadata| metadata.get("source_run"))
            .and_then(Value::as_str)
    });
    source_id == Some(identity.source_id.as_str())
        && source_run == Some(identity.source_run.as_str())
}

enum ColdError {
    /// The tenant's credential is wrong; never degrade silently.
    Unauthorized(String),
    /// The licence bundle-token dependency is unavailable; a typed error, not a degradation.
    Dependency(String),
    /// Strata is unconfigured/unreachable/empty; the hot half still answers.
    Unavailable(String),
}

/// The resolved strata endpoint for one cold lookup: the tenant's token, the client and the
/// tenant's memory store id. Resolved once per recall so a retry does not re-read the secret or
/// re-resolve the store.
struct ColdClient {
    strata: Strata,
    token: String,
    store_id: Uuid,
}

async fn resolve_cold_client(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
) -> Result<ColdClient, ColdError> {
    let dependency =
        resolve_strata_dependency(&mut *tx, ctx.tenant, StrataService::Rag, Some(ctx.actor_id))
            .await
            .map_err(|error| match &error {
                StrataDependencyError::MintFailed { .. } => {
                    ColdError::Dependency(error.to_string())
                }
                StrataDependencyError::Database { .. } => {
                    ColdError::Unavailable("the strata token could not be read".to_owned())
                }
                _ => ColdError::Unavailable(format!("{error}; the digest was not searched")),
            })?;
    let strata = Strata::from_base(&dependency.base_url)
        .ok_or_else(|| ColdError::Unavailable("strata_rag is not configured".to_owned()))?
        .with_actor(dependency.actor);
    let token = dependency.token;

    let store_id = resolve_memory_store(&mut *tx, &strata, &token, ctx.tenant, false)
        .await
        .map_err(|error| match error {
            MemoryStoreResolveError::Memory(error) => ColdError::Unavailable(format!(
                "the tenant memory store could not be resolved: {error}"
            )),
            MemoryStoreResolveError::Strata(error) => map_strata(error),
        })?;
    let Some(store_id) = store_id else {
        return Err(ColdError::Unavailable(
            "this tenant has no memory store yet; nothing has been consolidated".to_owned(),
        ));
    };

    Ok(ColdClient {
        strata,
        token,
        store_id,
    })
}

async fn query_cold_hits(
    client: &ColdClient,
    ctx: &HandlerCtx,
    card_id: Uuid,
    query: &str,
    top_k: i64,
) -> Result<Vec<Value>, ColdError> {
    let body = json!({
        "query": query,
        "top_k": top_k,
        "leaf_ids": [client.store_id],
        "source_ids": [digest_source_id(card_id)],
    });
    match client.strata.query(&client.token, ctx.tenant, &body).await {
        Ok(Value::Array(hits)) => Ok(hits),
        Ok(_) => Err(ColdError::Unavailable(
            "strata answered a non-array result".to_owned(),
        )),
        Err(error) => Err(map_strata(error)),
    }
}

/// Search the digest and keep only hits that match the current identity, retrying with a larger
/// `top_k` when older-run digest documents fill the requested page and hide current-run hits.
///
/// When there is no current identity to match (not ingested / no current digest), every hit is
/// stale, so a retry cannot find current hits and the first response is examined as-is. Returns
/// the current hits truncated to `limit` and the count of stale hits dropped from the final
/// examined result set.
async fn search_cold_hits(
    client: &ColdClient,
    ctx: &HandlerCtx,
    card_id: Uuid,
    query: &str,
    identity: &ColdIdentityState,
    limit: i64,
) -> Result<(Vec<Value>, usize), ColdError> {
    let mut top_k = limit;
    let mut attempts = 0_u32;
    loop {
        attempts += 1;
        let hits = query_cold_hits(client, ctx, card_id, query, top_k).await?;
        let retrieved = hits.len();
        let kept: Vec<Value> = hits
            .into_iter()
            .filter(|hit| match identity {
                ColdIdentityState::Current(identity) => hit_is_current(hit, identity),
                ColdIdentityState::NotIngested | ColdIdentityState::NoCurrentDigest => false,
            })
            .collect();
        let enough = (kept.len() as i64) >= limit;
        let exhausted = (retrieved as i64) < top_k;
        let current_identity = matches!(identity, ColdIdentityState::Current(_));
        if enough
            || exhausted
            || !current_identity
            || attempts >= MAX_COLD_ATTEMPTS
            || top_k >= MAX_COLD_TOP_K
        {
            let dropped = retrieved - kept.len();
            let cold = kept.into_iter().take(limit as usize).collect();
            return Ok((cold, dropped));
        }
        top_k = (top_k * 2).min(MAX_COLD_TOP_K);
    }
}

fn map_strata(error: StrataError) -> ColdError {
    match error {
        StrataError::Unauthorized => ColdError::Unauthorized(error.to_string()),
        other => ColdError::Unavailable(format!("the digest was not searched: {other}")),
    }
}

fn memory_error(error: MemoryStoreError) -> ActionError {
    match error {
        MemoryStoreError::Database(error) => {
            tracing::error!(%error, "memory.recall: database read failed");
            ActionError::internal()
        }
        other => ActionError::new(500, "internal", format!("memory.recall: {other}")),
    }
}
