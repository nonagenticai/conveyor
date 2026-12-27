#![forbid(unsafe_code)]
//! M7 retirement evidence — the caller probe matrix, the signed drop register and the live
//! absence probe (conveyor#2634; `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`).
//!
//! @verify=M7-CALLER-MATRIX every w2v-estate service and old application names its recorded live
//! caller, conveyor replacement, probe and typed probe result
//! @verify=M7-DROP-REGISTER a separate signed drop-register entry is recorded only after the
//! service's retirement probe has passed, naming the probe result and the owner's decision
//! @verify=M7-LIVE-ABSENCE a live absence probe of a retired destination records not-found and
//! closes its drop-register row, and `tools.probe` no longer walks the retired toolkit
//!
//! * [`tools.caller_matrix`] — reads the embedded `seed/caller-matrix.json` (one row per M1
//!   disposition-register w2v-estate service and old application) and resolves every row's probe
//!   live over HTTP. The `caller` column is the recorded live caller (the orchestrator or the old
//!   application), never the toolkit's destination alias; `probe_result` is the closed vocabulary
//!   `live | unreachable | unconfigured`.
//! * [`tools.drop_sign`] — validates the published owner decision, requires the latest recorded
//!   probe for the toolkit version to be `live` (`409 probe_not_passed` otherwise, writing
//!   nothing), then inserts the separate `tool_drop_entry` row and retires the toolkit in the same
//!   transaction.
//! * [`tools.drop_register`] — the read surface over the signed/closed drop entries.
//! * [`tools.absence_probe`] — one bounded GET against a retired destination; 404/410 or a
//!   transport failure records `not_found` and closes its drop entry, a 2xx is a typed refusal
//!   that leaves the entry signed, and an unset destination is a typed unconfigured refusal.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::probe::{probe_client, probe_health};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;
use crate::views::EmptyIn;

/// The reviewed caller matrix, embedded so the action cannot read a different file than the one
/// the pull request shows (`seed/tool_provenance.json` precedent).
const CALLER_MATRIX_SEED: &str = include_str!("../../../../seed/caller-matrix.json");

/// The closed vocabulary a probe result carries.
const PROBE_RESULTS: [&str; 3] = ["live", "unreachable", "unconfigured"];

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

// ── tools.caller_matrix ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct CallerMatrixSeed {
    version: u32,
    measured: String,
    rows: Vec<CallerMatrixSeedRow>,
}

#[derive(Debug, Deserialize)]
struct CallerMatrixSeedRow {
    register_id: String,
    surface: String,
    caller: String,
    replacement: String,
    toolkit: String,
    service: String,
    probe: String,
    #[serde(default)]
    evidence: Option<String>,
}

/// One row of the caller probe matrix.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct CallerMatrixRow {
    /// The M1 disposition-register row (or old-application row) this surface comes from.
    pub register_id: String,
    /// The w2v service or old application.
    pub surface: String,
    /// The recorded live caller — never the toolkit's destination alias.
    pub caller: String,
    /// The conveyor surface that replaces the caller's capability.
    pub replacement: String,
    /// The conveyor toolkit key the replacement rides.
    pub toolkit: String,
    /// The toolkit's destination service alias (`CONVEYOR_EXTERNAL_<SERVICE>_URL`).
    pub destination: String,
    /// The health path probed live.
    pub probe: String,
    /// `live | unreachable | unconfigured`.
    pub probe_result: String,
    /// The destination's HTTP status, when it answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<i32>,
    /// Wall-clock time the probe took.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<i64>,
    /// Why the probe is not `live`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The recorded evidence for the row's caller and replacement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

/// The caller matrix.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct CallerMatrixOut {
    /// The measurement date the embedded matrix records.
    pub measured: String,
    /// One resolved row per w2v-estate service and old application.
    pub rows: Vec<CallerMatrixRow>,
}

fn seed_invalid(reason: impl Into<String>) -> ActionError {
    let reason = reason.into();
    tracing::error!(%reason, "caller_matrix: invalid embedded seed");
    ActionError::internal()
}

/// Resolve the destination a caller-matrix probe dials: a catalogued service uses the tenant's
/// `tenant_service_endpoint` row (with the deployment env only for the strata standard
/// dependency); a non-catalogue service keeps its `CONVEYOR_EXTERNAL_<SERVICE>_URL` alias.
async fn caller_matrix_base(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    service: &str,
) -> Option<String> {
    let canonical = crate::service_endpoint::service::normalise(service);
    if crate::service_endpoint::service::lookup(canonical).is_none() {
        return crate::invoke::service_url(service);
    }
    let row = match crate::service_endpoint::registry::read_row(&mut *tx, tenant, canonical).await {
        Ok(row) => row,
        Err(error) => {
            tracing::warn!(%error, service = canonical, "caller matrix: read the tenant endpoint");
            None
        }
    };
    if let Some(base) = row
        .and_then(|row| row.destination_url)
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
    {
        return Some(base);
    }
    if crate::service_endpoint::service::reads_env(canonical) {
        return crate::service_endpoint::service::env_fallback_url(canonical);
    }
    None
}

#[crate::action(
    name = "tools.caller_matrix",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_caller_matrix(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<CallerMatrixOut, ActionError> {
    let seed: CallerMatrixSeed = serde_json::from_str(CALLER_MATRIX_SEED).map_err(|error| {
        seed_invalid(format!(
            "the embedded caller matrix does not parse: {error}"
        ))
    })?;
    if seed.version != 1 {
        return Err(seed_invalid(format!(
            "the embedded caller matrix has version {}, not 1",
            seed.version
        )));
    }

    let mut seen: BTreeSet<String> = BTreeSet::new();
    for row in &seed.rows {
        for (name, value) in [
            ("register_id", &row.register_id),
            ("surface", &row.surface),
            ("caller", &row.caller),
            ("replacement", &row.replacement),
            ("toolkit", &row.toolkit),
            ("service", &row.service),
            ("probe", &row.probe),
        ] {
            if value.trim().is_empty() {
                return Err(seed_invalid(format!(
                    "row {:?} has an empty {name}",
                    row.register_id
                )));
            }
        }
        if !row.probe.starts_with('/') {
            return Err(seed_invalid(format!(
                "row {:?} probe {:?} is not a health path",
                row.register_id, row.probe
            )));
        }
        if row.caller == row.service || row.caller == row.toolkit {
            return Err(seed_invalid(format!(
                "row {:?} names the destination alias as the caller",
                row.register_id
            )));
        }
        if !seen.insert(row.register_id.clone()) {
            return Err(seed_invalid(format!(
                "row {:?} appears more than once",
                row.register_id
            )));
        }
    }

    let client = probe_client()?;
    let mut rows = Vec::with_capacity(seed.rows.len());
    for row in seed.rows {
        let destination = caller_matrix_base(&mut *tx, ctx.tenant, &row.service).await;
        let (probe_result, http_status, latency_ms, detail) = match destination {
            None => {
                let catalogued = crate::service_endpoint::service::lookup(&row.service).is_some();
                (
                    "unconfigured".to_owned(),
                    None,
                    None,
                    Some(if catalogued {
                        format!(
                            "no tenant registration exists for {:?}",
                            crate::service_endpoint::service::normalise(&row.service)
                        )
                    } else {
                        format!(
                            "CONVEYOR_EXTERNAL_{}_URL is not set",
                            row.service.to_ascii_uppercase()
                        )
                    }),
                )
            }
            Some(base) => {
                let answer = probe_health(&client, &base, &row.probe).await;
                if !PROBE_RESULTS.contains(&answer.outcome) {
                    return Err(ActionError::internal());
                }
                (
                    answer.outcome.to_owned(),
                    answer.http_status,
                    answer.latency_ms,
                    answer.detail,
                )
            }
        };
        rows.push(CallerMatrixRow {
            register_id: row.register_id,
            surface: row.surface,
            caller: row.caller,
            replacement: row.replacement,
            toolkit: row.toolkit,
            destination: row.service,
            probe: row.probe,
            probe_result,
            http_status,
            latency_ms,
            detail,
            evidence: row.evidence,
        });
    }
    Ok(CallerMatrixOut {
        measured: seed.measured,
        rows,
    })
}

// ── the drop register ───────────────────────────────────────────────────────────────────────

/// One signed (or closed) drop-register entry.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct DropEntry {
    /// The entry's id.
    pub id: Uuid,
    /// The dropped toolkit's callable prefix.
    pub toolkit_key: String,
    /// The dropped toolkit revision.
    pub toolkit_version: i64,
    /// The published owner decision that authorised the drop.
    pub decision_ref: Uuid,
    /// The passing probe result the signature rests on.
    pub probe_result: String,
    /// The destination's HTTP status at signing time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe_http_status: Option<i32>,
    /// When the entry was signed.
    pub signed_at: DateTime<Utc>,
    /// `signed | closed`.
    pub status: String,
    /// The absence probe's outcome (`not_found`) once closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absence_result: Option<String>,
    /// The destination's HTTP status during the absence probe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absence_http_status: Option<i32>,
    /// When the absence probe ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absence_probed_at: Option<DateTime<Utc>>,
    /// When the entry was closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<DateTime<Utc>>,
    /// The row lock.
    pub version: i64,
}

impl From<store::tool_retirement::DropEntryRow> for DropEntry {
    fn from(row: store::tool_retirement::DropEntryRow) -> Self {
        Self {
            id: row.id,
            toolkit_key: row.toolkit_key,
            toolkit_version: row.toolkit_version,
            decision_ref: row.decision_ref,
            probe_result: row.probe_result,
            probe_http_status: row.probe_http_status,
            signed_at: row.signed_at,
            status: row.status,
            absence_result: row.absence_result,
            absence_http_status: row.absence_http_status,
            absence_probed_at: row.absence_probed_at,
            closed_at: row.closed_at,
            version: row.version,
        }
    }
}

/// `tools.drop_sign`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct DropSignIn {
    /// The toolkit's callable prefix.
    pub toolkit_key: String,
    /// The version to drop; absent = the latest version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit_version: Option<i64>,
    /// The published owner decision that authorises the drop.
    pub decision_ref: Uuid,
}

#[crate::action(
    name = "tools.drop_sign",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_drop_sign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DropSignIn,
) -> Result<DropEntry, ActionError> {
    let key = input.toolkit_key.trim();
    if key.is_empty() {
        return Err(invalid(
            "toolkit_key",
            "invalid_value",
            "toolkit_key must not be blank",
        ));
    }
    // The owner decision must be a published decision document in this tenant, exactly like
    // `tools.retire`: a drop is an owner act, never an anonymous write (`usage.rs`).
    let authorised =
        store::tool_retirement::decision_is_published(&mut *tx, ctx.tenant, input.decision_ref)
            .await
            .map_err(|error| {
                tracing::error!(%error, "drop_sign: read the owner decision");
                ActionError::internal()
            })?;
    if !authorised {
        return Err(ActionError::new(
            422,
            "decision_ref_invalid",
            "decision_ref must name a published decision document in this tenant",
        ));
    }
    let toolkit = match input.toolkit_version {
        Some(version) => {
            store::tool::toolkit_by_key_version(&mut *tx, ctx.tenant, key, version).await
        }
        None => store::tool::latest_toolkit(&mut *tx, ctx.tenant, key).await,
    }
    .map_err(|error| {
        tracing::error!(%error, "drop_sign: read the toolkit");
        ActionError::internal()
    })?
    .ok_or_else(|| {
        ActionError::new(
            404,
            "toolkit_not_found",
            format!("no toolkit {key:?} at that version"),
        )
    })?;
    if toolkit.status == "retired" {
        return Err(ActionError::new(
            409,
            "toolkit_already_retired",
            format!(
                "toolkit {:?} version {} is already retired",
                toolkit.key, toolkit.toolkit_version
            ),
        ));
    }
    let existing = store::tool_retirement::drop_entry_by_version(
        &mut *tx,
        ctx.tenant,
        &toolkit.key,
        toolkit.toolkit_version,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "drop_sign: read the drop entry");
        ActionError::internal()
    })?;
    if existing.is_some() {
        return Err(ActionError::new(
            409,
            "drop_already_signed",
            format!(
                "toolkit {:?} version {} already has a signed drop entry",
                toolkit.key, toolkit.toolkit_version
            ),
        ));
    }
    // A drop is signed only after the retirement probe has passed: the latest recorded probe for
    // this toolkit version must be `live`, and no refusal writes a row or retires the service.
    let probe = store::tool_retirement::latest_probe(
        &mut *tx,
        ctx.tenant,
        &toolkit.key,
        toolkit.toolkit_version,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "drop_sign: read the recorded probe");
        ActionError::internal()
    })?;
    let Some(probe) = probe else {
        return Err(ActionError::new(
            409,
            "probe_not_passed",
            format!(
                "toolkit {:?} version {} has no recorded probe; run tools.probe before signing \
                 its drop entry",
                toolkit.key, toolkit.toolkit_version
            ),
        ));
    };
    if probe.probe != "live" {
        return Err(ActionError::new(
            409,
            "probe_not_passed",
            format!(
                "toolkit {:?} version {} last probed {:?}, not live; its drop entry is refused",
                toolkit.key, toolkit.toolkit_version, probe.probe
            ),
        ));
    }

    let entry = store::tool_retirement::insert_drop_entry(
        &mut *tx,
        ctx.tenant,
        &store::tool_retirement::NewDropEntry {
            toolkit_id: toolkit.id,
            toolkit_key: &toolkit.key,
            toolkit_version: toolkit.toolkit_version,
            decision_ref: input.decision_ref,
            probe_result: &probe.probe,
            probe_http_status: probe.http_status,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "drop_sign: insert the drop entry");
        ActionError::internal()
    })?;
    store::tool::disable_bindings(&mut *tx, ctx.tenant, toolkit.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "drop_sign: disable the bindings");
            ActionError::internal()
        })?;
    store::tool::set_toolkit_status(&mut *tx, ctx.tenant, toolkit.id, "retired")
        .await
        .map_err(|error| {
            tracing::error!(%error, "drop_sign: retire the toolkit");
            ActionError::internal()
        })?;
    Ok(entry.into())
}

/// `tools.drop_register`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct DropRegisterIn {
    /// Only entries for this toolkit key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit_key: Option<String>,
    /// Only entries in this state (`signed | closed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The drop register.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct DropRegisterOut {
    /// Signed and closed drop entries, newest first.
    pub entries: Vec<DropEntry>,
}

#[crate::action(
    name = "tools.drop_register",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_drop_register(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DropRegisterIn,
) -> Result<DropRegisterOut, ActionError> {
    if let Some(status) = input.status.as_deref()
        && !matches!(status, "signed" | "closed")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be signed or closed",
        ));
    }
    let rows = store::tool_retirement::drop_entries(
        &mut *tx,
        ctx.tenant,
        input.toolkit_key.as_deref(),
        input.status.as_deref(),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "drop_register: read the drop entries");
        ActionError::internal()
    })?;
    Ok(DropRegisterOut {
        entries: rows.into_iter().map(DropEntry::from).collect(),
    })
}

// ── tools.absence_probe ─────────────────────────────────────────────────────────────────────

/// `tools.absence_probe`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct AbsenceProbeIn {
    /// The toolkit key of the signed drop-register entry.
    pub toolkit_key: String,
}

#[crate::action(
    name = "tools.absence_probe",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_absence_probe(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AbsenceProbeIn,
) -> Result<DropEntry, ActionError> {
    let key = input.toolkit_key.trim();
    if key.is_empty() {
        return Err(invalid(
            "toolkit_key",
            "invalid_value",
            "toolkit_key must not be blank",
        ));
    }
    let entry = store::tool_retirement::latest_drop_entry(&mut *tx, ctx.tenant, key)
        .await
        .map_err(|error| {
            tracing::error!(%error, "absence_probe: read the drop entry");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                404,
                "drop_entry_not_found",
                format!("no signed drop entry exists for toolkit {key:?}"),
            )
        })?;
    if entry.status == "closed" {
        // Idempotent: a closed entry already carries its absence proof.
        return Ok(entry.into());
    }
    let toolkit = store::tool::toolkit_by_id(&mut *tx, ctx.tenant, entry.toolkit_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "absence_probe: read the retired toolkit");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                404,
                "toolkit_not_found",
                format!("the dropped toolkit {key:?} is no longer present"),
            )
        })?;
    let health_path = toolkit
        .meta
        .get("health_path")
        .and_then(Value::as_str)
        .unwrap_or("/health")
        .to_owned();
    let Some(base) = crate::invoke::service_url(&toolkit.service) else {
        return Err(ActionError::new(
            409,
            "destination_unconfigured",
            format!(
                "CONVEYOR_EXTERNAL_{}_URL is not set; the retired destination's absence cannot be \
                 probed",
                toolkit.service.to_ascii_uppercase()
            ),
        ));
    };
    let client = probe_client()?;
    let answer = probe_health(&client, &base, &health_path).await;
    match answer.http_status {
        // 404/410 — or a transport failure, when the destination no longer answers at all — is
        // the live observation that the service is absent.
        Some(404) | Some(410) | None => {}
        Some(status) if (200..300).contains(&status) => {
            return Err(ActionError::new(
                409,
                "destination_still_serving",
                format!(
                    "the retired destination {:?} answered {status}; absence is not proven",
                    toolkit.service
                ),
            ));
        }
        Some(status) => {
            return Err(ActionError::new(
                409,
                "absence_not_proven",
                format!(
                    "the retired destination {:?} answered {status}; expected 404, 410 or a \
                     transport failure",
                    toolkit.service
                ),
            ));
        }
    }
    let closed = store::tool_retirement::close_drop_entry(
        &mut *tx,
        ctx.tenant,
        entry.id,
        "not_found",
        answer.http_status,
        Utc::now(),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "absence_probe: close the drop entry");
        ActionError::internal()
    })?
    .ok_or_else(ActionError::internal)?;
    Ok(closed.into())
}
