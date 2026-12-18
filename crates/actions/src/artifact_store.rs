#![forbid(unsafe_code)]
//! `documents.store_artifact` — fetch a coding job's stored report artifact, verify its bytes
//! against the terminal result's artifact manifest sha256, and store the unchanged JSON as a
//! tenant document outside agent context (conveyor#3061).
//!
//! This is a composed action: the destination is the coding service's artifact transport
//! (`POST /api/jobs/artifacts`), the digest check is against the job result's manifest
//! (`sha256(body)` must equal `result...duplication.artifact.sha256`), and the document is
//! written through the one document byte writer (`documents::actions::create_from_bytes`).
//! No `HandlerRef::External` passthrough can express that composition because it must hash the
//! exact response bytes before parsing or storing them — the JSON re-serialisation an external
//! call performs would not reproduce the manifest digest.
//!
//! Fail-closed rules:
//! * the artifact must be a valid JSON object;
//! * its sha256 must equal the terminal result manifest's sha256 (mismatch → 502, no document);
//! * more than [`MAX_UPLOAD_BYTES`] (10 MiB) is refused with `413 payload_too_large`, never
//!   truncated or partially stored.
//!
//! The returned metadata is normalised for the `code_duplication_analysis` evidence meta:
//! `resolved_commit` is recorded only when it is a 40- or 64-hex commit SHA (otherwise null with
//! `commit_provenance: "client_head"`), and a budget-exhausted or incomplete `/6` discovery is
//! never reported as complete or exhaustive (`complete: false`, `sampling.exhaustive: false`).

use std::time::Duration;

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, canonical_category_slot, create_from_bytes};
use crate::documents::{MAX_UPLOAD_BYTES, invalid};
use crate::invoke::{ActionError, HandlerCtx, TENANT_HEADER, bearer_from_secret, service_url};

/// The registered action name.
const ACTION: &str = "documents.store_artifact";
/// The coding service alias and its environment-key name (`CONVEYOR_EXTERNAL_CODING_URL`).
const SERVICE: &str = "coding";
/// The sealed per-tenant credential the coding service accepts as a bearer, when present.
const CODING_TOKEN_SECRET: &str = "coding.token";
/// The bounded deadline for each coding request (terminal status and artifact fetch).
const HTTP_TIMEOUT: Duration = Duration::from_secs(60);
const HTTP_TIMEOUT_MS: u32 = 60_000;

/// Input for `documents.store_artifact`.
///
/// Mirrors the process-level store contract used by the duplication live proof:
/// `{job_id, kind: "duplication_report", title, category: "evidence", project_id?, card_id?}`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreArtifactIn {
    /// The terminal coding job id whose report artifact is stored.
    pub job_id: String,
    /// The artifact kind; `duplication_report` is the stored complete duplication report.
    pub kind: String,
    /// The display title of the stored evidence document.
    pub title: String,
    /// The output-standard slot (`evidence` for duplication reports).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// The owning project, when the document belongs to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The owning card, when the evidence is attached to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// Output of `documents.store_artifact`: the stored document identity plus the normalised
/// evidence metadata the duplication process writes into its composed evidence document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StoreArtifactOut {
    /// The stored document id (same as `document_id`).
    pub id: String,
    /// The stored document id.
    pub document_id: String,
    /// The verified sha256 of the fetched bytes, lowercase hex.
    pub sha256: String,
    /// The byte length of the stored artifact.
    pub bytes: u64,
    /// The stored content type (`application/json`).
    pub content_type: String,
    /// The artifact format (e.g. `coding.duplication/6`).
    #[serde(default)]
    pub format: Value,
    /// The artifact engine identity.
    #[serde(default)]
    pub engine: Value,
    /// Flattened engine name for process templates that declare scalar outputs.
    #[serde(default)]
    pub engine_name: Value,
    /// Flattened engine version for process templates that declare scalar outputs.
    #[serde(default)]
    pub engine_version: Value,
    /// Flattened engine contract for process templates that declare scalar outputs.
    #[serde(default)]
    pub engine_contract: Value,
    /// The duplication mode (`bounded` | `exhaustive`), when reported.
    #[serde(default)]
    pub mode: Option<String>,
    /// Whether the artifact and discovery are both complete and not budget-exhausted.
    pub complete: bool,
    /// Alias of `complete` (the manifest payload's completeness, normalised).
    pub artifact_complete: bool,
    /// Whether this is a complete exhaustive discovery.
    pub exhaustive: bool,
    /// The artifact's own truncation flag, passed through.
    #[serde(default)]
    pub truncated: Value,
    /// Truncation reasons, defaulting to an empty array when absent.
    pub truncation_reasons: Value,
    /// Typed truncation details, defaulting to an empty array when absent.
    pub truncation_details: Value,
    /// Projected sampling with `exhaustive` normalised to false on incomplete/budget results.
    pub sampling: Value,
    /// The `/6` discovery object, when present.
    #[serde(default)]
    pub discovery: Value,
    /// `discovery.complete`, when present.
    #[serde(default)]
    pub discovery_complete: Option<bool>,
    /// `discovery.budget_exhausted` (false when absent).
    pub discovery_budget_exhausted: bool,
    /// `discovery.cursor`, when the discovery is resumable.
    #[serde(default)]
    pub discovery_cursor: Option<String>,
    /// The `/6` delivery retention object, when present.
    #[serde(default)]
    pub delivery: Value,
    /// Coverage partition.
    #[serde(default)]
    pub coverage: Value,
    /// Flattened coverage.complete for process templates that declare scalar outputs.
    #[serde(default)]
    pub coverage_complete: Value,
    /// Effective options.
    #[serde(default)]
    pub options: Value,
    /// Per-kind totals.
    #[serde(default)]
    pub by_kind: Value,
    /// Per-kind/granularity/role totals.
    #[serde(default)]
    pub by_kind_detail: Value,
    /// Gate verdict, when a threshold was configured.
    #[serde(default)]
    pub gate: Value,
    /// Manifest cluster count.
    #[serde(default)]
    pub clusters: Value,
    /// Manifest location count.
    #[serde(default)]
    pub locations: Value,
    /// Manifest compressed byte count.
    #[serde(default)]
    pub compressed_bytes: Value,
    /// Manifest uncompressed byte count.
    #[serde(default)]
    pub uncompressed_bytes: Value,
    /// The validated resolved source commit SHA, or null when no SHA was resolved.
    #[serde(default)]
    pub resolved_commit: Option<String>,
    /// `job_result` when a real SHA was resolved, otherwise `client_head`.
    pub commit_provenance: String,
}

/// Fetch the terminal coding job status via `POST /api/jobs/status`.
async fn fetch_status(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    job_id: &str,
    tenant: &str,
) -> Result<Value, ActionError> {
    let url = format!("{base}/api/jobs/status");
    let mut request = client
        .post(&url)
        .header(TENANT_HEADER, tenant)
        .json(&json!({"id": job_id}));
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|error| transport_error("terminal status", &error))?;
    let status = response.status();
    if !status.is_success() {
        return Err(status_error(status.as_u16()));
    }
    let bytes = read_capped(response, MAX_UPLOAD_BYTES, "terminal status").await?;
    serde_json::from_slice(&bytes).map_err(|_| {
        ActionError::new(
            502,
            "artifact_invalid",
            "the coding terminal job document is not valid JSON",
        )
    })
}

/// Fetch the exact artifact bytes via `POST /api/jobs/artifacts`.
async fn fetch_artifact(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    job_id: &str,
    kind: &str,
    tenant: &str,
) -> Result<Vec<u8>, ActionError> {
    let url = format!("{base}/api/jobs/artifacts");
    let mut request = client
        .post(&url)
        .header(TENANT_HEADER, tenant)
        .json(&json!({"id": job_id, "kind": kind}));
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|error| transport_error("artifact fetch", &error))?;
    let status = response.status();
    if !status.is_success() {
        return Err(status_error(status.as_u16()));
    }
    if let Some(len) = response.content_length()
        && len > MAX_UPLOAD_BYTES as u64
    {
        return Err(too_large(len));
    }
    read_capped(response, MAX_UPLOAD_BYTES, "duplication artifact").await
}

async fn read_capped(
    mut response: reqwest::Response,
    cap: usize,
    label: &str,
) -> Result<Vec<u8>, ActionError> {
    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                let next = body.len().saturating_add(chunk.len());
                if next > cap {
                    return Err(ActionError::new(
                        413,
                        "payload_too_large",
                        format!(
                            "the {label} is {next} bytes; the cap is {cap}; it is refused, \
                             never truncated"
                        ),
                    ));
                }
                body.extend_from_slice(&chunk);
            }
            Ok(None) => break,
            Err(error) => return Err(transport_error(label, &error)),
        }
    }
    Ok(body)
}

fn too_large(len: u64) -> ActionError {
    ActionError::new(
        413,
        "payload_too_large",
        format!(
            "the duplication artifact is {len} bytes; the cap is {MAX_UPLOAD_BYTES}; it is \
             refused, never truncated"
        ),
    )
}

fn transport_error(label: &str, error: &reqwest::Error) -> ActionError {
    if error.is_timeout() {
        ActionError::timeout(ACTION, HTTP_TIMEOUT_MS)
    } else {
        tracing::warn!(%error, label, "the coding service could not be reached");
        ActionError::upstream_unreachable(SERVICE)
    }
}

fn status_error(status: u16) -> ActionError {
    let cause = conveyor_domain::inference::classify_upstream_status(Some(status));
    match status {
        408 | 425 | 429 => ActionError::upstream_throttled(SERVICE, status),
        s if s >= 500 => ActionError::upstream_failed(SERVICE, s),
        s => ActionError::external_refused(SERVICE, s, cause.as_str()),
    }
}

/// Extract the duplication family result from a terminal coding job document.
fn duplication_report<'a>(job: &'a Value, job_id: &str) -> Result<&'a Value, ActionError> {
    if let Some(status) = job.get("status").and_then(Value::as_str)
        && status != "succeeded"
    {
        return Err(ActionError::new(
            409,
            "job_not_succeeded",
            format!("coding job {job_id} is {status}, not a terminal succeeded job"),
        ));
    }
    let result = job
        .get("result")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "duplication_report_missing",
                format!("coding job {job_id} carries no result object"),
            )
        })?;
    for analysis in result
        .get("analysis")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for family in analysis
            .get("families")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if family.get("family").and_then(Value::as_str) != Some("duplication") {
                continue;
            }
            if let Some(duplication) = family.get("duplication").filter(|value| value.is_object()) {
                return Ok(duplication);
            }
        }
    }
    Err(ActionError::new(
        409,
        "duplication_report_missing",
        format!("coding job {job_id} carries no duplication family report"),
    ))
}

fn hex_digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn valid_manifest_sha(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (trimmed.len() == 64 && trimmed.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| trimmed.to_ascii_lowercase())
}

/// A resolved commit is recorded only when it is a full 40- or 64-hex commit SHA; a branch or
/// tag name is never relabelled as a resolved commit.
fn valid_commit_sha(value: &str) -> Option<String> {
    let trimmed = value.trim();
    ((trimmed.len() == 40 || trimmed.len() == 64)
        && trimmed.bytes().all(|byte| byte.is_ascii_hexdigit()))
    .then(|| trimmed.to_ascii_lowercase())
}

fn pick(artifact: &Value, duplication: &Value, key: &str) -> Value {
    match artifact.get(key) {
        Some(value) if !value.is_null() => value.clone(),
        _ => duplication.get(key).cloned().unwrap_or(Value::Null),
    }
}

fn object_with_keys(value: Value, keys: &[&str]) -> Value {
    let mut map = match value {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    for key in keys {
        map.entry((*key).to_owned()).or_insert(Value::Null);
    }
    Value::Object(map)
}

fn normalise_metadata(
    artifact: &Value,
    duplication: &Value,
    provenance: &Value,
) -> NormalisedMetadata {
    let manifest = duplication.get("artifact").cloned().unwrap_or(Value::Null);
    let format = pick(artifact, duplication, "format");
    let engine = object_with_keys(
        pick(artifact, duplication, "engine"),
        &["name", "version", "contract"],
    );
    let engine_name = engine.get("name").cloned().unwrap_or(Value::Null);
    let engine_version = engine.get("version").cloned().unwrap_or(Value::Null);
    let engine_contract = engine.get("contract").cloned().unwrap_or(Value::Null);
    let mode = pick(artifact, duplication, "mode")
        .as_str()
        .map(str::to_owned);
    let discovery = pick(artifact, duplication, "discovery");
    let discovery_present = discovery.is_object();
    let discovery_complete = discovery.get("complete").and_then(Value::as_bool);
    let budget_exhausted = discovery
        .get("budget_exhausted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let cursor = discovery
        .get("cursor")
        .and_then(Value::as_str)
        .filter(|cursor| !cursor.trim().is_empty())
        .map(str::to_owned);
    let delivery = pick(artifact, duplication, "delivery");
    let coverage = object_with_keys(pick(artifact, duplication, "coverage"), &["complete"]);
    let coverage_complete = coverage.get("complete").cloned().unwrap_or(Value::Null);
    let options = pick(artifact, duplication, "options");
    let by_kind = pick(artifact, duplication, "by_kind");
    let by_kind_detail = pick(artifact, duplication, "by_kind_detail");
    let gate = pick(artifact, duplication, "gate");
    let truncated = pick(artifact, duplication, "truncated");
    let truncation_reasons = match pick(artifact, duplication, "truncation_reasons") {
        Value::Null => json!([]),
        value => value,
    };
    let truncation_details = match pick(artifact, duplication, "truncation_details") {
        Value::Null => json!([]),
        value => value,
    };

    let raw_complete = manifest
        .get("complete")
        .and_then(Value::as_bool)
        .or_else(|| artifact.get("complete").and_then(Value::as_bool))
        .unwrap_or(false);
    let discovery_ok = if discovery_present {
        discovery_complete == Some(true)
    } else {
        true
    };
    let complete = raw_complete && discovery_ok && !budget_exhausted;

    let mut sampling = match pick(artifact, duplication, "sampling") {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    let raw_exhaustive = sampling
        .get("exhaustive")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let exhaustive = if discovery_present {
        raw_exhaustive
            && mode.as_deref() == Some("exhaustive")
            && discovery_complete == Some(true)
            && !budget_exhausted
    } else {
        raw_exhaustive && complete
    };
    sampling.insert("exhaustive".to_owned(), json!(exhaustive));
    let sampling = Value::Object(sampling);

    let raw_resolved = provenance.get("resolved_commit").and_then(Value::as_str);
    let resolved_commit = raw_resolved.and_then(valid_commit_sha);
    let commit_provenance = if resolved_commit.is_some() {
        provenance
            .get("commit_provenance")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .unwrap_or("job_result")
            .to_owned()
    } else {
        "client_head".to_owned()
    };

    NormalisedMetadata {
        format,
        engine,
        engine_name,
        engine_version,
        engine_contract,
        mode,
        complete,
        exhaustive,
        truncated,
        truncation_reasons,
        truncation_details,
        sampling,
        discovery,
        discovery_complete,
        discovery_budget_exhausted: budget_exhausted,
        discovery_cursor: cursor,
        delivery,
        coverage,
        coverage_complete,
        options,
        by_kind,
        by_kind_detail,
        gate,
        clusters: manifest.get("clusters").cloned().unwrap_or(Value::Null),
        locations: manifest.get("locations").cloned().unwrap_or(Value::Null),
        compressed_bytes: manifest
            .get("compressed_bytes")
            .cloned()
            .unwrap_or(Value::Null),
        uncompressed_bytes: manifest
            .get("uncompressed_bytes")
            .cloned()
            .unwrap_or(Value::Null),
        resolved_commit,
        commit_provenance,
    }
}

struct NormalisedMetadata {
    format: Value,
    engine: Value,
    engine_name: Value,
    engine_version: Value,
    engine_contract: Value,
    mode: Option<String>,
    complete: bool,
    exhaustive: bool,
    truncated: Value,
    truncation_reasons: Value,
    truncation_details: Value,
    sampling: Value,
    discovery: Value,
    discovery_complete: Option<bool>,
    discovery_budget_exhausted: bool,
    discovery_cursor: Option<String>,
    delivery: Value,
    coverage: Value,
    coverage_complete: Value,
    options: Value,
    by_kind: Value,
    by_kind_detail: Value,
    gate: Value,
    clusters: Value,
    locations: Value,
    compressed_bytes: Value,
    uncompressed_bytes: Value,
    resolved_commit: Option<String>,
    commit_provenance: String,
}

/// Fetch one coding job's stored report artifact, verify its exact bytes against the terminal
/// result manifest's sha256, and store the unchanged JSON as an `application/json` document.
#[crate::action(
    name = "documents.store_artifact",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "integrations:read", "secrets:read"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn store_artifact(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StoreArtifactIn,
) -> Result<StoreArtifactOut, ActionError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if input.job_id.trim().is_empty() {
        return Err(invalid("job_id", "required", "must not be empty"));
    }
    if input.kind != "duplication_report" {
        return Err(invalid(
            "kind",
            "invalid_value",
            "only duplication_report is supported",
        ));
    }
    let category = canonical_category_slot(store::document::normalize_slot(
        input.category.clone(),
        None,
    ))?;
    let (project_id, card_id) =
        resolve_owner(&mut *tx, &ctx, input.project_id, input.card_id).await?;

    // The sealed coding credential, when the tenant has one; absence is not a refusal (the
    // coding actions declare `auth: None` and the live fixture/stub may be unauthenticated).
    let bearer = match store::secret::open_named_tx(&mut *tx, ctx.tenant, CODING_TOKEN_SECRET).await
    {
        Ok(bytes) => bearer_from_secret(bytes),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => {
            tracing::warn!(%error, action = ACTION, "open the coding credential");
            None
        }
    };

    let base = service_url(SERVICE).ok_or_else(|| ActionError::unconfigured(SERVICE))?;
    let base = base.trim_end_matches('/');
    let client = reqwest::Client::builder()
        .timeout(HTTP_TIMEOUT)
        .build()
        .map_err(|_| ActionError::internal())?;
    let tenant = ctx.tenant.to_string();

    let job = fetch_status(&client, base, bearer.as_deref(), &input.job_id, &tenant).await?;
    let duplication = duplication_report(&job, &input.job_id)?;
    let manifest_sha = duplication
        .get("artifact")
        .and_then(|artifact| artifact.get("sha256"))
        .and_then(Value::as_str)
        .and_then(valid_manifest_sha)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "artifact_manifest_missing",
                format!(
                    "coding job {} carries no valid duplication artifact manifest sha256",
                    input.job_id
                ),
            )
        })?;

    let bytes = fetch_artifact(
        &client,
        base,
        bearer.as_deref(),
        &input.job_id,
        &input.kind,
        &tenant,
    )
    .await?;
    let computed = hex_digest(&bytes);
    if computed != manifest_sha {
        return Err(ActionError::new(
            502,
            "artifact_sha256_mismatch",
            format!(
                "duplication artifact sha256 mismatch: fetched bytes hash {computed}, terminal \
                 result manifest says {manifest_sha}; refusing to store the artifact"
            ),
        ));
    }
    let artifact: Value = serde_json::from_slice(&bytes).map_err(|_| {
        ActionError::new(
            502,
            "artifact_invalid",
            "the fetched duplication artifact is not valid JSON",
        )
    })?;
    if !artifact.is_object() {
        return Err(ActionError::new(
            502,
            "artifact_invalid",
            "the fetched duplication artifact is not a JSON object",
        ));
    }
    let provenance = job
        .get("result")
        .and_then(|result| result.get("provenance"))
        .cloned()
        .unwrap_or(Value::Null);
    let meta_fields = normalise_metadata(&artifact, duplication, &provenance);

    let mut meta = Map::new();
    meta.insert("artifact_sha256".to_owned(), json!(computed.as_str()));
    meta.insert("artifact_bytes".to_owned(), json!(bytes.len() as u64));
    meta.insert("coding_job_id".to_owned(), json!(input.job_id.as_str()));
    meta.insert("artifact_kind".to_owned(), json!(input.kind.as_str()));
    meta.insert("format".to_owned(), meta_fields.format.clone());
    meta.insert("engine".to_owned(), meta_fields.engine.clone());
    meta.insert("mode".to_owned(), json!(meta_fields.mode.clone()));
    meta.insert("complete".to_owned(), json!(meta_fields.complete));
    meta.insert("exhaustive".to_owned(), json!(meta_fields.exhaustive));
    meta.insert(
        "resolved_commit".to_owned(),
        json!(meta_fields.resolved_commit.clone()),
    );
    meta.insert(
        "commit_provenance".to_owned(),
        json!(meta_fields.commit_provenance.clone()),
    );
    meta.insert("discovery".to_owned(), meta_fields.discovery.clone());
    meta.insert(
        "discovery_complete".to_owned(),
        json!(meta_fields.discovery_complete),
    );
    meta.insert(
        "discovery_budget_exhausted".to_owned(),
        json!(meta_fields.discovery_budget_exhausted),
    );
    meta.insert(
        "discovery_cursor".to_owned(),
        json!(meta_fields.discovery_cursor.clone()),
    );
    meta.insert("sampling".to_owned(), meta_fields.sampling.clone());
    meta.insert("truncated".to_owned(), meta_fields.truncated.clone());
    meta.insert(
        "truncation_reasons".to_owned(),
        meta_fields.truncation_reasons.clone(),
    );
    meta.insert(
        "truncation_details".to_owned(),
        meta_fields.truncation_details.clone(),
    );

    let (created, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION,
            title,
            content_type: "application/json",
            kind: "document",
            project_id,
            card_id,
            parent_document_id: None,
            category,
            unit: None,
            meta: Some(Value::Object(meta)),
        },
        bytes.clone(),
    )
    .await?;
    if created.content_hash.as_deref() != Some(computed.as_str()) {
        return Err(ActionError::new(
            409,
            "artifact_store_hash_mismatch",
            format!(
                "the stored document content_hash {:?} does not equal the verified artifact \
                 sha256 {computed}",
                created.content_hash
            ),
        ));
    }

    let document_id = created.id.clone();
    Ok(StoreArtifactOut {
        id: document_id.clone(),
        document_id,
        sha256: computed,
        bytes: bytes.len() as u64,
        content_type: "application/json".to_owned(),
        format: meta_fields.format,
        engine: meta_fields.engine,
        engine_name: meta_fields.engine_name,
        engine_version: meta_fields.engine_version,
        engine_contract: meta_fields.engine_contract,
        mode: meta_fields.mode,
        complete: meta_fields.complete,
        artifact_complete: meta_fields.complete,
        exhaustive: meta_fields.exhaustive,
        truncated: meta_fields.truncated,
        truncation_reasons: meta_fields.truncation_reasons,
        truncation_details: meta_fields.truncation_details,
        sampling: meta_fields.sampling,
        discovery: meta_fields.discovery,
        discovery_complete: meta_fields.discovery_complete,
        discovery_budget_exhausted: meta_fields.discovery_budget_exhausted,
        discovery_cursor: meta_fields.discovery_cursor,
        delivery: meta_fields.delivery,
        coverage: meta_fields.coverage,
        coverage_complete: meta_fields.coverage_complete,
        options: meta_fields.options,
        by_kind: meta_fields.by_kind,
        by_kind_detail: meta_fields.by_kind_detail,
        gate: meta_fields.gate,
        clusters: meta_fields.clusters,
        locations: meta_fields.locations,
        compressed_bytes: meta_fields.compressed_bytes,
        uncompressed_bytes: meta_fields.uncompressed_bytes,
        resolved_commit: meta_fields.resolved_commit,
        commit_provenance: meta_fields.commit_provenance,
    })
}

async fn resolve_owner(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Option<Uuid>,
    card_id: Option<Uuid>,
) -> Result<(Option<Uuid>, Option<Uuid>), ActionError> {
    match (project_id, card_id) {
        (Some(project), Some(card)) => {
            let card_project = store::document::card_project_tx(conn, ctx.tenant, card)
                .await
                .map_err(|error| crate::control::store_error(error, ACTION))?
                .ok_or_else(|| ActionError::resource_not_found("such card"))?;
            if card_project != project {
                return Err(ActionError::resource_not_found("such card in this project"));
            }
            Ok((Some(project), Some(card)))
        }
        (Some(project), None) => Ok((Some(project), None)),
        (None, Some(card)) => {
            let card_project = store::document::card_project_tx(conn, ctx.tenant, card)
                .await
                .map_err(|error| crate::control::store_error(error, ACTION))?
                .ok_or_else(|| ActionError::resource_not_found("such card"))?;
            Ok((Some(card_project), Some(card)))
        }
        (None, None) => Ok((None, None)),
    }
}
