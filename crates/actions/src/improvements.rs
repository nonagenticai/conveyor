#![forbid(unsafe_code)]
//! C1-D1 — the standing process-performance baseline action family (decision 0041, Option A).
//!
//! `improvements.baseline_upsert` appends the next version of a configuration subject's
//! process-performance baseline; `improvements.baseline_get` reads one version by id or the
//! latest version for a subject; `improvements.baseline_list` pages the recorded versions.
//!
//! The baseline is a versioned reference, not a stored metric (C1 plan §6, D37): it names the
//! instrument (eval version, benchmark suite or contract tool), the held-out split digest, the
//! noise band, the pinned configuration refs, the pinned `metric_threshold` (level, version) and
//! the reasoning/source evidence. A baseline version is never edited; re-recording a baseline
//! appends a new version. The actions declare the existing `kata:write`/`kata:read` scopes and
//! add no private path.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// `improvements.baseline_upsert` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineUpsertIn {
    /// One of role, job, process, procedure, prompt, tool.
    pub subject_kind: String,
    /// The configuration subject's reference in this tenant.
    pub subject_ref: String,
    /// `eval`, `benchmark` or `contract`.
    pub instrument_kind: String,
    /// The eval version id, when `instrument_kind = eval`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_version_id: Option<Uuid>,
    /// The benchmark suite or contract tool id, when `instrument_kind` is not `eval`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_id: Option<Uuid>,
    /// The instrument version string; required for benchmark and contract baselines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_version: Option<String>,
    /// The measured baseline value on the held-out split.
    pub baseline_measurement: f64,
    /// The noise band the baseline is compared within (>= 0).
    pub noise_band: f64,
    /// The held-out split digest the instrument locks.
    pub split_digest: String,
    /// The pinned configuration refs (a JSON object).
    pub pinned_refs: Value,
    /// The `metric_threshold` level (`C0`–`C5`) the baseline pins.
    pub threshold_level: String,
    /// The `metric_threshold` version at that level.
    pub threshold_version: i64,
    /// Why this baseline exists and how it was taken.
    pub reasoning: String,
    /// The source evidence refs (a JSON object).
    pub source_evidence: Value,
}

/// One recorded baseline version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineOut {
    /// The baseline row id.
    pub id: Uuid,
    /// The configuration subject kind.
    pub subject_kind: String,
    /// The configuration subject reference.
    pub subject_ref: String,
    /// The baseline version for the subject.
    pub version: i64,
    /// The instrument kind (`eval`, `benchmark` or `contract`).
    pub instrument_kind: String,
    /// The eval version id, when `instrument_kind = eval`.
    pub instrument_version_id: Option<Uuid>,
    /// The benchmark suite or contract tool id, when `instrument_kind` is not `eval`.
    pub instrument_id: Option<Uuid>,
    /// The instrument version string.
    pub instrument_version: Option<String>,
    /// The baseline measurement.
    pub baseline_measurement: f64,
    /// The noise band.
    pub noise_band: f64,
    /// The held-out split digest.
    pub split_digest: String,
    /// The pinned configuration refs.
    pub pinned_refs: Value,
    /// The pinned `metric_threshold` level.
    pub threshold_level: String,
    /// The pinned `metric_threshold` version.
    pub threshold_version: i64,
    /// Why this baseline exists and how it was taken.
    pub reasoning: String,
    /// The source evidence refs.
    pub source_evidence: Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// When the baseline version was recorded.
    pub created_at: DateTime<Utc>,
}

/// `improvements.baseline_get` input — name one of `id` or `subject_kind` + `subject_ref`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineGetIn {
    /// The baseline row id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// The configuration subject kind, with `subject_ref`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_kind: Option<String>,
    /// The configuration subject reference, with `subject_kind`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_ref: Option<String>,
    /// A named version for the subject; absent reads the latest version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// `improvements.baseline_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineListIn {
    /// Filter by configuration subject kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_kind: Option<String>,
    /// Filter by configuration subject reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_ref: Option<String>,
    /// Filter by instrument kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_kind: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

fn baseline_out(row: store::improvements::BaselineRecord) -> BaselineOut {
    BaselineOut {
        id: row.id,
        subject_kind: row.subject_kind,
        subject_ref: row.subject_ref,
        version: row.version,
        instrument_kind: row.instrument_kind,
        instrument_version_id: row.instrument_version_id,
        instrument_id: row.instrument_id,
        instrument_version: row.instrument_version,
        baseline_measurement: row.baseline_measurement,
        noise_band: row.noise_band,
        split_digest: row.split_digest,
        pinned_refs: row.pinned_refs,
        threshold_level: row.threshold_level,
        threshold_version: row.threshold_version,
        reasoning: row.reasoning,
        source_evidence: row.source_evidence,
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn recording_user(ctx: &HandlerCtx) -> Option<Uuid> {
    if ctx.actor_kind == "service" {
        None
    } else {
        Some(ctx.actor_id)
    }
}

fn validate_subject_kind(kind: &str) -> Result<&str, ActionError> {
    if store::improvements::SUBJECT_KINDS.contains(&kind) {
        Ok(kind)
    } else {
        Err(invalid(
            "subject_kind",
            "invalid_value",
            format!(
                "subject_kind must be one of {}",
                store::improvements::SUBJECT_KINDS.join(", ")
            ),
        ))
    }
}

fn validate_instrument_kind(kind: &str) -> Result<&str, ActionError> {
    if store::improvements::INSTRUMENT_KINDS.contains(&kind) {
        Ok(kind)
    } else {
        Err(invalid(
            "instrument_kind",
            "invalid_value",
            format!(
                "instrument_kind must be one of {}",
                store::improvements::INSTRUMENT_KINDS.join(", ")
            ),
        ))
    }
}

/// Append the next version of a configuration subject's baseline.
#[crate::action(
    name = "improvements.baseline_upsert",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn improvements_baseline_upsert(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BaselineUpsertIn,
) -> Result<HandlerOutput<BaselineOut>, ActionError> {
    let action = "improvements.baseline_upsert";
    let subject_kind = validate_subject_kind(input.subject_kind.trim())?.to_owned();
    let subject_ref = input.subject_ref.trim();
    if subject_ref.is_empty() {
        return Err(invalid("subject_ref", "required", "must not be empty"));
    }
    let instrument_kind = validate_instrument_kind(input.instrument_kind.trim())?.to_owned();
    if !input.baseline_measurement.is_finite() {
        return Err(invalid(
            "baseline_measurement",
            "invalid_value",
            "must be a finite number",
        ));
    }
    if !(input.noise_band.is_finite() && input.noise_band >= 0.0) {
        return Err(invalid(
            "noise_band",
            "invalid_value",
            "must be a finite number >= 0",
        ));
    }
    let split_digest = input.split_digest.trim();
    if split_digest.is_empty() {
        return Err(invalid("split_digest", "required", "must not be empty"));
    }
    if !input.pinned_refs.is_object() {
        return Err(invalid(
            "pinned_refs",
            "invalid_value",
            "must be a JSON object",
        ));
    }
    if !input.source_evidence.is_object() {
        return Err(invalid(
            "source_evidence",
            "invalid_value",
            "must be a JSON object",
        ));
    }
    let threshold_level = input.threshold_level.trim();
    if !store::improvements::THRESHOLD_LEVELS.contains(&threshold_level) {
        return Err(invalid(
            "threshold_level",
            "invalid_value",
            format!(
                "threshold_level must be one of {}",
                store::improvements::THRESHOLD_LEVELS.join(", ")
            ),
        ));
    }
    if input.threshold_version < 1 {
        return Err(invalid(
            "threshold_version",
            "invalid_value",
            "must be a positive metric_threshold version",
        ));
    }
    let reasoning = input.reasoning.trim();
    if reasoning.is_empty() {
        return Err(invalid("reasoning", "required", "must not be empty"));
    }

    let (instrument_version_id, instrument_id, instrument_version) = match instrument_kind.as_str()
    {
        "eval" => {
            let Some(version_id) = input.instrument_version_id else {
                return Err(invalid(
                    "instrument_version_id",
                    "required",
                    "an eval baseline names the eval_version id",
                ));
            };
            if input.instrument_id.is_some() {
                return Err(invalid(
                    "instrument_id",
                    "invalid_value",
                    "an eval baseline names instrument_version_id, not instrument_id",
                ));
            }
            if input.instrument_version.is_some() {
                return Err(invalid(
                    "instrument_version",
                    "invalid_value",
                    "an eval baseline pins instrument_version_id, not instrument_version",
                ));
            }
            let Some(row) = store::improvements::eval_version_baseline_instrument_tx(
                &mut *tx, ctx.tenant, version_id,
            )
            .await
            .map_err(|error| store_error(error, action))?
            else {
                return Err(invalid(
                    "instrument_version_id",
                    "not_found",
                    "no eval version with that id in this tenant",
                ));
            };
            let Some(sha) = row.split_sha256 else {
                return Err(invalid(
                    "instrument_version_id",
                    "invalid_value",
                    "the eval version's held-out split is not locked",
                ));
            };
            if !sha.eq_ignore_ascii_case(split_digest) {
                return Err(invalid(
                    "split_digest",
                    "invalid_value",
                    "split_digest must equal the eval version's locked split_sha256",
                ));
            }
            (Some(version_id), None, None)
        }
        "benchmark" => {
            let Some(suite_id) = input.instrument_id else {
                return Err(invalid(
                    "instrument_id",
                    "required",
                    "a benchmark baseline names its suite in instrument_id",
                ));
            };
            if input.instrument_version_id.is_some() {
                return Err(invalid(
                    "instrument_version_id",
                    "invalid_value",
                    "a benchmark baseline names instrument_id, not instrument_version_id",
                ));
            }
            let version = input
                .instrument_version
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    invalid(
                        "instrument_version",
                        "required",
                        "a benchmark baseline records the suite's dataset revision",
                    )
                })?
                .to_owned();
            let Some(row) = store::improvements::benchmark_suite_baseline_instrument_tx(
                &mut *tx, ctx.tenant, suite_id,
            )
            .await
            .map_err(|error| store_error(error, action))?
            else {
                return Err(invalid(
                    "instrument_id",
                    "not_found",
                    "no benchmark suite with that id in this tenant",
                ));
            };
            if !row.seed_sha256.eq_ignore_ascii_case(split_digest) {
                return Err(invalid(
                    "split_digest",
                    "invalid_value",
                    "split_digest must equal the benchmark suite's locked seed_sha256",
                ));
            }
            (None, Some(suite_id), Some(version))
        }
        "contract" => {
            let Some(tool_id) = input.instrument_id else {
                return Err(invalid(
                    "instrument_id",
                    "required",
                    "a contract baseline names the published tool in instrument_id",
                ));
            };
            if input.instrument_version_id.is_some() {
                return Err(invalid(
                    "instrument_version_id",
                    "invalid_value",
                    "a contract baseline names instrument_id, not instrument_version_id",
                ));
            }
            let version = input
                .instrument_version
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    invalid(
                        "instrument_version",
                        "required",
                        "a contract baseline records the contract's version",
                    )
                })?
                .to_owned();
            match store::improvements::published_tool_contract_tx(&mut *tx, ctx.tenant, tool_id)
                .await
                .map_err(|error| store_error(error, action))?
            {
                None => {
                    return Err(invalid(
                        "instrument_id",
                        "not_found",
                        "no published tool with that id in this tenant",
                    ));
                }
                Some(false) => {
                    return Err(ActionError::new(
                        409,
                        "contract_missing",
                        "the named tool records no output contract, so there is nothing to \
                         measure",
                    ));
                }
                Some(true) => {}
            }
            (None, Some(tool_id), Some(version))
        }
        _ => return Err(ActionError::internal()),
    };

    if !store::improvements::metric_threshold_exists_tx(
        &mut *tx,
        ctx.tenant,
        threshold_level,
        input.threshold_version,
    )
    .await
    .map_err(|error| store_error(error, action))?
    {
        return Err(invalid(
            "threshold_version",
            "not_found",
            format!(
                "no metric_threshold row for level {threshold_level} version {}",
                input.threshold_version
            ),
        ));
    }

    let record = store::improvements::upsert_baseline_tx(
        &mut *tx,
        ctx.tenant,
        &store::improvements::NewBaseline {
            subject_kind: &subject_kind,
            subject_ref,
            instrument_kind: &instrument_kind,
            instrument_version_id,
            instrument_id,
            instrument_version: instrument_version.as_deref(),
            baseline_measurement: input.baseline_measurement,
            noise_band: input.noise_band,
            split_digest,
            pinned_refs: input.pinned_refs,
            threshold_level,
            threshold_version: input.threshold_version,
            reasoning,
            source_evidence: input.source_evidence,
            created_by: recording_user(&ctx),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;

    Ok(HandlerOutput::created(baseline_out(record)))
}

/// Read one baseline version by id, or the latest/named version for a subject.
#[crate::action(
    name = "improvements.baseline_get",
    version = 1,
    kind = "internal",
    scopes = ["kata:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn improvements_baseline_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BaselineGetIn,
) -> Result<HandlerOutput<BaselineOut>, ActionError> {
    let action = "improvements.baseline_get";
    let BaselineGetIn {
        id,
        subject_kind,
        subject_ref,
        version,
    } = input;
    let row = match (id, subject_kind, subject_ref, version) {
        (Some(id), None, None, None) => {
            store::improvements::get_baseline_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
        }
        (None, Some(kind), Some(reference), version) => {
            let kind = validate_subject_kind(kind.trim())?;
            let reference = reference.trim();
            if reference.is_empty() {
                return Err(invalid("subject_ref", "required", "must not be empty"));
            }
            if let Some(version) = version
                && version < 1
            {
                return Err(invalid(
                    "version",
                    "invalid_value",
                    "must be a positive baseline version",
                ));
            }
            store::improvements::get_baseline_by_subject_tx(
                &mut *tx, ctx.tenant, kind, reference, version,
            )
            .await
            .map_err(|error| store_error(error, action))?
        }
        (Some(_), _, _, _) => {
            return Err(invalid(
                "id",
                "invalid_value",
                "name either id or subject_kind with subject_ref, not both",
            ));
        }
        _ => {
            return Err(invalid(
                "id",
                "required",
                "name id or subject_kind and subject_ref",
            ));
        }
    }
    .ok_or_else(|| ActionError::resource_not_found("such baseline"))?;
    Ok(HandlerOutput::ok(baseline_out(row)))
}

/// One page of baseline versions, newest first.
#[crate::action(
    name = "improvements.baseline_list",
    version = 1,
    kind = "internal",
    scopes = ["kata:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn improvements_baseline_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BaselineListIn,
) -> Result<Page<BaselineOut>, ActionError> {
    let action = "improvements.baseline_list";
    let subject_kind = input
        .subject_kind
        .as_deref()
        .map(str::trim)
        .map(|kind| validate_subject_kind(kind).map(str::to_owned))
        .transpose()?;
    let subject_ref = input
        .subject_ref
        .as_deref()
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .map(str::to_owned);
    if input.subject_ref.is_some() && subject_ref.is_none() {
        return Err(invalid(
            "subject_ref",
            "invalid_value",
            "must not be blank when present",
        ));
    }
    let instrument_kind = input
        .instrument_kind
        .as_deref()
        .map(str::trim)
        .map(|kind| validate_instrument_kind(kind).map(str::to_owned))
        .transpose()?;
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::improvements::list_baselines_tx(
        &mut *tx,
        ctx.tenant,
        subject_kind.as_deref(),
        subject_ref.as_deref(),
        instrument_kind.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(baseline_out).collect(),
        next_cursor,
    })
}
