#![forbid(unsafe_code)]
//! The `coverage.*` read family — `coverage.census`, `coverage.read`, `coverage.diff` (local
//! source; preflight pending; live-pending).
//!
//! The family is **read-only** and makes no new table. It projects the tenant's own project,
//! programme, tranche and architecture rows (`crates/store/src/coverage.rs`) beside three
//! committed repository snapshots embedded at compile time with `include_str!` (never read from
//! the filesystem at runtime):
//!
//! * `docs/plans/merqi/M5T/programme-coverage-snapshot-2026-12-22.json` — the committed
//!   snapshot of the programme coverage record (per-project declared /
//!   recorded status);
//! * `docs/plans/merqi/M5T/coverage-register.json` — the M5T legacy-estate coverage register;
//! * `docs/design/architecture/data-entities.json` — the canonical table catalogue.
//!
//! The served-action census is read live from `crate::registry::registry()` (the compiled action
//! registry), so it cannot drift from what the service actually serves.
//!
//! **Honesty rules.** `coverage.diff` compares declared tenant state with the embedded record and
//! reports only counts it actually observed; it never invents a figure. A project missing from
//! the record is `unrecorded`, a record project missing in the tenant is `missing_in_tenant`, and
//! entry/exit criteria are reported as declared plus `unmeasured` because no criterion evaluator
//! exists on the served record. Empty results carry explicit `empty` and `unmeasured` fields.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::store_error;
use crate::invoke::{ActionError, HandlerCtx};

const COVERAGE_RECORD_JSON: &str =
    include_str!("../../../docs/plans/merqi/M5T/programme-coverage-snapshot-2026-12-22.json");
const COVERAGE_REGISTER_JSON: &str =
    include_str!("../../../docs/plans/merqi/M5T/coverage-register.json");
const DATA_ENTITIES_JSON: &str =
    include_str!("../../../docs/design/architecture/data-entities.json");

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn parsed(
    cell: &'static OnceLock<Result<Value, ()>>,
    raw: &'static str,
) -> Result<&'static Value, ActionError> {
    match cell.get_or_init(|| serde_json::from_str(raw).map_err(|_| ())) {
        Ok(value) => Ok(value),
        Err(()) => {
            tracing::error!("embedded coverage snapshot is not valid JSON");
            Err(ActionError::internal())
        }
    }
}

fn coverage_record() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    parsed(&PARSED, COVERAGE_RECORD_JSON)
}

fn coverage_register() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    parsed(&PARSED, COVERAGE_REGISTER_JSON)
}

fn data_entities() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    parsed(&PARSED, DATA_ENTITIES_JSON)
}

fn snapshot_hashes() -> CoverageSnapshotRefOut {
    CoverageSnapshotRefOut {
        coverage_record_sha256: sha256_hex(COVERAGE_RECORD_JSON.as_bytes()),
        coverage_register_sha256: sha256_hex(COVERAGE_REGISTER_JSON.as_bytes()),
        data_entities_sha256: sha256_hex(DATA_ENTITIES_JSON.as_bytes()),
    }
}

fn record_project<'a>(record: &'a Value, key: &str) -> Option<&'a Value> {
    record
        .get("projects")
        .and_then(Value::as_array)?
        .iter()
        .find(|entry| entry.get("key").and_then(Value::as_str) == Some(key))
}

fn string_field(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn string_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn label_counts(rows: &[store::coverage::LabelCountRow]) -> Vec<LabelCountOut> {
    rows.iter()
        .map(|row| LabelCountOut {
            label: row.label.clone(),
            count: row.count,
        })
        .collect()
}

// ── shared output views ──────────────────────────────────────────────────────────────────

/// The hashes of the three committed snapshots the family projects.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageSnapshotRefOut {
    /// SHA-256 of the embedded `docs/plans/merqi/M5T/programme-coverage-snapshot-2026-12-22.json`.
    pub coverage_record_sha256: String,
    /// SHA-256 of the embedded `docs/plans/merqi/M5T/coverage-register.json`.
    pub coverage_register_sha256: String,
    /// SHA-256 of the embedded `docs/design/architecture/data-entities.json`.
    pub data_entities_sha256: String,
}

/// One label/count bucket.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LabelCountOut {
    /// The bucket label.
    pub label: String,
    /// Number of rows in the bucket.
    pub count: i64,
}

/// One action family and the number of served actions it carries.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageFamilyCountOut {
    /// `<resource>` before the dot.
    pub family: String,
    /// Served actions in the family.
    pub count: i64,
}

/// Architecture-artefact counts for one project.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageArchitectureCountsOut {
    /// Total artefacts.
    pub total: i64,
    /// `approved` artefacts.
    pub approved: i64,
    /// `draft` artefacts.
    pub draft: i64,
    /// `in_review` artefacts.
    pub in_review: i64,
    /// Other statuses.
    pub other: i64,
}

/// The latest review of one tranche.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageTrancheReviewOut {
    /// Review row id.
    pub id: String,
    /// `continue | pause | stop | close`.
    pub decision: String,
    /// When reviewed.
    pub reviewed_at: DateTime<Utc>,
    /// Published review document, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Review evidence keys (never invented; only the keys the stored evidence carries).
    pub evidence_keys: Vec<String>,
}

// ── coverage.census ──────────────────────────────────────────────────────────────────────

/// `coverage.census` input: optionally one programme.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CoverageCensusIn {
    /// Restrict the tenant project/tranche census to one programme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
}

/// The served-action census.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageActionCensusOut {
    /// Total served actions in the compiled registry.
    pub total: i64,
    /// Number of action families.
    pub family_count: i64,
    /// Per-family counts, sorted by family.
    pub families: Vec<CoverageFamilyCountOut>,
}

/// The embedded table-catalogue census.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageTableCensusOut {
    /// Tables in the canonical catalogue.
    pub total: i64,
    /// Contexts in the catalogue.
    pub contexts: i64,
    /// Catalogue schema version, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<String>,
}

/// The embedded M5T coverage-register summary.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageRegisterSummaryOut {
    /// Register schema.
    pub schema: String,
    /// Number of register rows.
    pub row_count: i64,
    /// Rows by `kind`.
    pub by_kind: Vec<LabelCountOut>,
    /// Rows by `owner.kind`.
    pub by_owner_kind: Vec<LabelCountOut>,
    /// Recorded source snapshot path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_snapshot: Option<String>,
    /// Recorded source snapshot hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
}

/// The tenant project/tranche census.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageTenantCensusOut {
    /// Programme filter, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<String>,
    /// Non-hidden projects in scope.
    pub projects_total: i64,
    /// Projects whose `meta` declares `measured_status`.
    pub projects_with_measured_status: i64,
    /// Projects whose `meta` carries no `measured_status`.
    pub projects_without_measured_status: i64,
    /// Projects grouped by `project.status`.
    pub by_project_status: Vec<LabelCountOut>,
    /// Tranches grouped by `programme_tranche.state`.
    pub by_tranche_state: Vec<LabelCountOut>,
    /// True when no project and no tranche exists in scope.
    pub empty: bool,
}

/// `coverage.census` — the served action/table catalogue beside the tenant rows and register.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageCensusOut {
    /// Always `read_time`.
    pub mode: String,
    /// Embedded snapshot hashes.
    pub snapshots: CoverageSnapshotRefOut,
    /// Served-action census.
    pub actions: CoverageActionCensusOut,
    /// Canonical table-catalogue census.
    pub tables: CoverageTableCensusOut,
    /// Embedded M5T coverage-register summary.
    pub register: CoverageRegisterSummaryOut,
    /// Tenant project/tranche census.
    pub tenant: CoverageTenantCensusOut,
    /// True when the tenant scope is empty (the catalogue census is always present).
    pub empty: bool,
    /// Honest explanation of what was measured.
    pub notes: Vec<String>,
}

/// `coverage.census` — read the served action and table catalogue plus tenant coverage rows.
#[crate::action(
    name = "coverage.census",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coverage_census(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoverageCensusIn,
) -> Result<CoverageCensusOut, ActionError> {
    let action = "coverage.census";
    if let Some(programme_id) = input.programme_id {
        let programme =
            store::coverage::get_coverage_programme_tx(&mut *tx, ctx.tenant, programme_id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("programme"))?;
        let _ = programme.id;
    }

    let mut families: BTreeMap<String, i64> = BTreeMap::new();
    let mut action_total = 0i64;
    for spec in crate::registry::registry().iter() {
        let family = spec.name.split('.').next().unwrap_or("unknown").to_owned();
        *families.entry(family).or_insert(0) += 1;
        action_total += 1;
    }
    let family_rows: Vec<CoverageFamilyCountOut> = families
        .into_iter()
        .map(|(family, count)| CoverageFamilyCountOut { family, count })
        .collect();

    let entities = data_entities()?;
    let tables = CoverageTableCensusOut {
        total: entities
            .get("entities")
            .and_then(Value::as_array)
            .map(|rows| i64::try_from(rows.len()).unwrap_or(i64::MAX))
            .unwrap_or(0),
        contexts: entities
            .get("contexts")
            .and_then(Value::as_object)
            .map(|rows| i64::try_from(rows.len()).unwrap_or(i64::MAX))
            .unwrap_or(0),
        schema_version: entities
            .get("schema_version")
            .and_then(Value::as_str)
            .map(str::to_owned),
    };

    let register = coverage_register()?;
    let schema = register
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let rows = register
        .get("rows")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut by_kind: BTreeMap<String, i64> = BTreeMap::new();
    let mut by_owner_kind: BTreeMap<String, i64> = BTreeMap::new();
    for row in rows {
        if let Some(kind) = row.get("kind").and_then(Value::as_str) {
            *by_kind.entry(kind.to_owned()).or_insert(0) += 1;
        }
        if let Some(owner_kind) = row
            .get("owner")
            .and_then(|owner| owner.get("kind"))
            .and_then(Value::as_str)
        {
            *by_owner_kind.entry(owner_kind.to_owned()).or_insert(0) += 1;
        }
    }
    let register_out = CoverageRegisterSummaryOut {
        schema,
        row_count: i64::try_from(rows.len()).unwrap_or(i64::MAX),
        by_kind: label_counts_from(by_kind),
        by_owner_kind: label_counts_from(by_owner_kind),
        source_snapshot: register
            .get("source")
            .and_then(|source| source.get("snapshot"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        source_sha256: register
            .get("source")
            .and_then(|source| source.get("sha256"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    };

    let project_status =
        store::coverage::project_status_counts_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let tranche_state =
        store::coverage::tranche_state_counts_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let measured =
        store::coverage::measured_status_counts_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let tenant_empty = measured.total == 0 && tranche_state.is_empty();
    let mut notes = vec![
        "served actions are counted from the compiled action registry at read time".to_owned(),
        "coverage register and table catalogue are committed snapshots embedded at compile \
         time; no filesystem read happens at runtime"
            .to_owned(),
    ];
    if tenant_empty {
        notes.push(
            "no project or tranche rows exist in this tenant scope; the tenant census is empty"
                .to_owned(),
        );
    }
    if measured.without_measured_status > 0 {
        notes.push(format!(
            "{} project(s) carry no declared meta.measured_status",
            measured.without_measured_status
        ));
    }

    Ok(CoverageCensusOut {
        mode: "read_time".to_owned(),
        snapshots: snapshot_hashes(),
        actions: CoverageActionCensusOut {
            total: action_total,
            family_count: i64::try_from(family_rows.len()).unwrap_or(i64::MAX),
            families: family_rows,
        },
        tables,
        register: register_out,
        tenant: CoverageTenantCensusOut {
            programme_id: input.programme_id.map(|id| id.to_string()),
            projects_total: measured.total,
            projects_with_measured_status: measured.with_measured_status,
            projects_without_measured_status: measured.without_measured_status,
            by_project_status: label_counts(&project_status),
            by_tranche_state: label_counts(&tranche_state),
            empty: tenant_empty,
        },
        empty: tenant_empty,
        notes,
    })
}

fn label_counts_from(map: BTreeMap<String, i64>) -> Vec<LabelCountOut> {
    map.into_iter()
        .map(|(label, count)| LabelCountOut { label, count })
        .collect()
}

// ── coverage.read ────────────────────────────────────────────────────────────────────────

/// `coverage.read` input: one project of the tenant.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CoverageReadIn {
    /// The project to read.
    pub project_id: Uuid,
}

/// The tenant-declared project state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageDeclaredProjectOut {
    /// Project id.
    pub id: String,
    /// Tenant-unique key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// `project.status`.
    pub status: String,
    /// Delivery phase, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_code: Option<String>,
    /// `meta.measured_status`, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measured_status: Option<String>,
    /// `meta.plan`, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// Programme placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<String>,
    /// Programme display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_name: Option<String>,
    /// Programme autonomy ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_autonomy_ceiling: Option<String>,
    /// Tranche placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_id: Option<String>,
    /// Tranche number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_number: Option<i32>,
    /// Tranche name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_name: Option<String>,
    /// Tranche state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_state: Option<String>,
}

/// The embedded coverage-record entry for a project, when one exists.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageRecordEntryOut {
    /// Whether the embedded record carries this project key.
    pub found: bool,
    /// Recorded `status`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Recorded `project_status`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_status: Option<String>,
    /// Recorded `seed_status`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_status: Option<String>,
    /// Recorded tranche number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche: Option<i64>,
    /// Recorded plan path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// Recorded gap statement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<String>,
    /// Recorded proof marker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
    /// Recorded evidence paths.
    pub evidence: Vec<String>,
    /// Recorded `measured` counts document, when present.
    #[serde(default)]
    pub measured: Value,
}

/// `coverage.read` — one project's declared state read beside the embedded coverage record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageReadOut {
    /// Always `read_time`.
    pub mode: String,
    /// Embedded snapshot hashes.
    pub snapshots: CoverageSnapshotRefOut,
    /// The tenant-declared project row and its tranche/programme placement.
    pub declared: CoverageDeclaredProjectOut,
    /// The embedded coverage-record entry, absent when the key has none.
    pub record: CoverageRecordEntryOut,
    /// `meta.tranche` as declared, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_meta_tranche: Option<i64>,
    /// Architecture-artefact counts of the project, when any artefact exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub architecture: Option<CoverageArchitectureCountsOut>,
    /// Latest review of the project's tranche, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_tranche_review: Option<CoverageTrancheReviewOut>,
    /// Sources that could not be measured for this project (explicit, never invented).
    pub unmeasured: Vec<String>,
    /// True when neither an embedded record entry nor any evidence row exists.
    pub empty: bool,
    /// Honest notes.
    pub notes: Vec<String>,
}

/// `coverage.read` — read one project's declared and recorded coverage state.
#[crate::action(
    name = "coverage.read",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coverage_read(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoverageReadIn,
) -> Result<CoverageReadOut, ActionError> {
    let action = "coverage.read";
    let project = store::coverage::get_coverage_project_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let record_value = coverage_record()?;
    let entry = record_project(record_value, &project.key);
    let mut unmeasured = Vec::new();
    let record = match entry {
        Some(entry) => CoverageRecordEntryOut {
            found: true,
            status: string_field(entry, "status"),
            project_status: string_field(entry, "project_status"),
            seed_status: string_field(entry, "seed_status"),
            tranche: entry.get("tranche").and_then(Value::as_i64),
            plan: string_field(entry, "plan"),
            gap: string_field(entry, "gap"),
            proof: string_field(entry, "proof"),
            evidence: string_list(entry, "evidence"),
            measured: entry.get("measured").cloned().unwrap_or(Value::Null),
        },
        None => {
            unmeasured.push(format!(
                "coverage_record: no embedded record entry for project key {:?}",
                project.key
            ));
            CoverageRecordEntryOut {
                found: false,
                status: None,
                project_status: None,
                seed_status: None,
                tranche: None,
                plan: None,
                gap: None,
                proof: None,
                evidence: Vec::new(),
                measured: Value::Null,
            }
        }
    };
    let declared_measured = project
        .meta
        .get("measured_status")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if declared_measured.is_none() {
        unmeasured
            .push("declared.measured_status: project meta carries no measured_status".to_owned());
    }
    let declared_meta_tranche = project.meta.get("tranche").and_then(Value::as_i64);
    let architecture_rows =
        store::coverage::project_architecture_counts_tx(&mut *tx, ctx.tenant, &[project.id])
            .await
            .map_err(|error| store_error(error, action))?;
    let architecture = architecture_rows
        .first()
        .map(|row| CoverageArchitectureCountsOut {
            total: row.total,
            approved: row.approved,
            draft: row.draft,
            in_review: row.in_review,
            other: row.other,
        });
    if architecture.is_none() {
        unmeasured.push(
            "architecture_artifacts: no architecture artefact rows for this project".to_owned(),
        );
    }
    let latest_tranche_review = match project.tranche_id {
        Some(tranche_id) => {
            store::coverage::latest_tranche_reviews_tx(&mut *tx, ctx.tenant, &[tranche_id])
                .await
                .map_err(|error| store_error(error, action))?
                .into_iter()
                .next()
                .map(review_out)
        }
        None => None,
    };
    if latest_tranche_review.is_none() {
        unmeasured.push(
            "tranche_review: no recorded tranche review evidence for this project's tranche"
                .to_owned(),
        );
    }
    let empty = !record.found && architecture.is_none() && latest_tranche_review.is_none();
    let mut notes = vec![
        "declared state is the tenant project row; recorded state is the embedded coverage \
         snapshot; neither is rewritten"
            .to_owned(),
    ];
    if let Some(declared) = declared_measured.as_deref()
        && let Some(recorded) = record.status.as_deref()
        && declared != recorded
    {
        notes.push(format!(
            "declared measured_status {declared:?} differs from recorded status {recorded:?}"
        ));
    }
    Ok(CoverageReadOut {
        mode: "read_time".to_owned(),
        snapshots: snapshot_hashes(),
        declared: CoverageDeclaredProjectOut {
            id: project.id.to_string(),
            key: project.key.clone(),
            name: project.name.clone(),
            status: project.status.clone(),
            phase_code: project.phase_code.clone(),
            measured_status: declared_measured,
            plan: project
                .meta
                .get("plan")
                .and_then(Value::as_str)
                .map(str::to_owned),
            programme_id: project.programme_id.map(|id| id.to_string()),
            programme_name: project.programme_name.clone(),
            programme_autonomy_ceiling: project.programme_autonomy_ceiling.clone(),
            tranche_id: project.tranche_id.map(|id| id.to_string()),
            tranche_number: project.tranche_number,
            tranche_name: project.tranche_name.clone(),
            tranche_state: project.tranche_state.clone(),
        },
        record,
        declared_meta_tranche,
        architecture,
        latest_tranche_review,
        unmeasured,
        empty,
        notes,
    })
}

fn review_out(row: store::coverage::TrancheReviewRow) -> CoverageTrancheReviewOut {
    let mut evidence_keys: Vec<String> = row
        .evidence
        .as_object()
        .map(|object| object.keys().cloned().collect())
        .unwrap_or_default();
    evidence_keys.sort();
    CoverageTrancheReviewOut {
        id: row.id.to_string(),
        decision: row.decision,
        reviewed_at: row.reviewed_at,
        document_id: row.document_id.map(|id| id.to_string()),
        evidence_keys,
    }
}

// ── coverage.diff ────────────────────────────────────────────────────────────────────────

/// `coverage.diff` input: one programme and optionally one tranche.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CoverageDiffIn {
    /// The programme whose tranches/projects are compared.
    pub programme_id: Uuid,
    /// Restrict the comparison to one tranche of the programme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_id: Option<Uuid>,
}

/// One project compared between tenant declaration and the embedded record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageDiffProjectOut {
    /// Project id.
    pub project_id: String,
    /// Project key.
    pub key: String,
    /// Project name.
    pub name: String,
    /// `project.status` declared in the tenant.
    pub declared_project_status: String,
    /// `meta.measured_status` declared in the tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_measured_status: Option<String>,
    /// `project_status` recorded in the embedded record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_project_status: Option<String>,
    /// `status` recorded in the embedded record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_status: Option<String>,
    /// `seed_status` recorded in the embedded record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_seed_status: Option<String>,
    /// `match | differs | unrecorded`.
    pub verdict: String,
    /// Recorded evidence paths.
    pub evidence: Vec<String>,
}

/// A project present in the embedded record for the tranche but absent from the tenant scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageDiffRecordedOnlyOut {
    /// Record key.
    pub key: String,
    /// Recorded name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Recorded `project_status`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_status: Option<String>,
    /// Recorded `status`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// One tranche's declared/computed difference.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageDiffTrancheOut {
    /// Tranche id.
    pub tranche_id: String,
    /// Tranche number.
    pub number: i32,
    /// Tranche name.
    pub name: String,
    /// Declared `programme_tranche.state`.
    pub declared_state: String,
    /// Declared entry criteria.
    pub entry_criteria: Value,
    /// Declared exit criteria.
    pub exit_criteria: Value,
    /// Declared review date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_at: Option<DateTime<Utc>>,
    /// Latest recorded review, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_review: Option<CoverageTrancheReviewOut>,
    /// Tenant projects placed in this tranche, compared with the embedded record.
    pub projects: Vec<CoverageDiffProjectOut>,
    /// Embedded-record projects for this tranche number absent from the tenant.
    pub recorded_only: Vec<CoverageDiffRecordedOnlyOut>,
    /// Tenant projects in scope.
    pub declared_count: i64,
    /// Embedded-record projects with this tranche number.
    pub recorded_count: i64,
    /// Projects whose declared and recorded project status match.
    pub matched_count: i64,
    /// Projects whose declared and recorded project status differ.
    pub differed_count: i64,
    /// Tenants projects absent from the embedded record.
    pub unrecorded_count: i64,
    /// Embedded-record projects absent from the tenant scope.
    pub missing_in_tenant_count: i64,
    /// Always `unmeasured`: no criterion evaluator exists on the served record.
    pub criteria_evaluation: String,
    /// Explicit gaps for this tranche.
    pub unmeasured: Vec<String>,
    /// Honest notes.
    pub notes: Vec<String>,
}

/// `coverage.diff` — declared vs computed/recorded tranche difference, never an invented figure.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageDiffOut {
    /// Always `read_time`.
    pub mode: String,
    /// Embedded snapshot hashes.
    pub snapshots: CoverageSnapshotRefOut,
    /// The programme read.
    pub programme_id: String,
    /// Programme name.
    pub programme_name: String,
    /// Programme status.
    pub programme_status: String,
    /// Programme autonomy ceiling, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_autonomy_ceiling: Option<String>,
    /// Optional tranche filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_id: Option<String>,
    /// One entry per tranche in scope.
    pub tranches: Vec<CoverageDiffTrancheOut>,
    /// Tenant projects of the programme with no tranche placement.
    pub projects_without_tranche: Vec<String>,
    /// Total declared projects across the returned tranches.
    pub declared_count: i64,
    /// Total recorded projects across the returned tranches.
    pub recorded_count: i64,
    /// Total matched projects.
    pub matched_count: i64,
    /// Total differed projects.
    pub differed_count: i64,
    /// Total unrecorded tenant projects.
    pub unrecorded_count: i64,
    /// Total recorded-only projects.
    pub missing_in_tenant_count: i64,
    /// True when no tranche or project is in scope.
    pub empty: bool,
    /// Explicit unmeasured dimensions.
    pub unmeasured: Vec<String>,
    /// Honest notes.
    pub notes: Vec<String>,
}

/// `coverage.diff` — compare tenant-declared state with the embedded coverage record.
#[crate::action(
    name = "coverage.diff",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coverage_diff(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoverageDiffIn,
) -> Result<CoverageDiffOut, ActionError> {
    let action = "coverage.diff";
    let programme =
        store::coverage::get_coverage_programme_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("programme"))?;
    let tranches = store::coverage::list_coverage_tranches_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.tranche_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if input.tranche_id.is_some() && tranches.is_empty() {
        return Err(ActionError::resource_not_found("tranche"));
    }
    let projects = store::coverage::list_coverage_projects_tx(
        &mut *tx,
        ctx.tenant,
        None,
        Some(input.programme_id),
        input.tranche_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let all_programme_projects = if input.tranche_id.is_some() {
        store::coverage::list_coverage_projects_tx(
            &mut *tx,
            ctx.tenant,
            None,
            Some(input.programme_id),
            None,
        )
        .await
        .map_err(|error| store_error(error, action))?
    } else {
        projects.clone()
    };
    let projects_without_tranche: Vec<String> = all_programme_projects
        .iter()
        .filter(|row| row.tranche_id.is_none())
        .map(|row| row.key.clone())
        .collect();
    let tranche_ids: Vec<Uuid> = tranches.iter().map(|row| row.id).collect();
    let reviews = store::coverage::latest_tranche_reviews_tx(&mut *tx, ctx.tenant, &tranche_ids)
        .await
        .map_err(|error| store_error(error, action))?;
    let review_by_tranche: BTreeMap<Uuid, store::coverage::TrancheReviewRow> = reviews
        .into_iter()
        .map(|row| (row.tranche_id, row))
        .collect();
    let record_value = coverage_record()?;
    let record_projects = record_value
        .get("projects")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let mut tranche_out = Vec::with_capacity(tranches.len());
    let mut total_declared = 0i64;
    let mut total_recorded = 0i64;
    let mut total_matched = 0i64;
    let mut total_differed = 0i64;
    let mut total_unrecorded = 0i64;
    let mut total_missing = 0i64;
    for tranche in &tranches {
        let declared_projects: Vec<&store::coverage::CoverageProjectRow> = projects
            .iter()
            .filter(|project| project.tranche_id == Some(tranche.id))
            .collect();
        let declared_keys: Vec<&str> = declared_projects
            .iter()
            .map(|project| project.key.as_str())
            .collect();
        let recorded_entries: Vec<&Value> = record_projects
            .iter()
            .filter(|entry| {
                entry.get("tranche").and_then(Value::as_i64) == Some(i64::from(tranche.number))
            })
            .collect();
        let recorded_keys: Vec<String> = recorded_entries
            .iter()
            .filter_map(|entry| entry.get("key").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
        let mut compared = Vec::with_capacity(declared_projects.len());
        let mut matched = 0i64;
        let mut differed = 0i64;
        let mut unrecorded = 0i64;
        for project in &declared_projects {
            let entry = recorded_entries
                .iter()
                .find(|entry| {
                    entry.get("key").and_then(Value::as_str) == Some(project.key.as_str())
                })
                .copied();
            let declared_measured = project
                .meta
                .get("measured_status")
                .and_then(Value::as_str)
                .map(str::to_owned);
            match entry {
                None => {
                    unrecorded += 1;
                    compared.push(CoverageDiffProjectOut {
                        project_id: project.id.to_string(),
                        key: project.key.clone(),
                        name: project.name.clone(),
                        declared_project_status: project.status.clone(),
                        declared_measured_status: declared_measured,
                        recorded_project_status: None,
                        recorded_status: None,
                        recorded_seed_status: None,
                        verdict: "unrecorded".to_owned(),
                        evidence: Vec::new(),
                    });
                }
                Some(entry) => {
                    let recorded_project_status = string_field(entry, "project_status");
                    let recorded_status = string_field(entry, "status");
                    let recorded_seed_status = string_field(entry, "seed_status");
                    let status_match =
                        recorded_project_status.as_deref() == Some(project.status.as_str());
                    let measured_match =
                        match (declared_measured.as_deref(), recorded_status.as_deref()) {
                            (Some(declared), Some(recorded)) => declared == recorded,
                            _ => true,
                        };
                    let verdict = if status_match && measured_match {
                        matched += 1;
                        "match"
                    } else {
                        differed += 1;
                        "differs"
                    };
                    compared.push(CoverageDiffProjectOut {
                        project_id: project.id.to_string(),
                        key: project.key.clone(),
                        name: project.name.clone(),
                        declared_project_status: project.status.clone(),
                        declared_measured_status: declared_measured,
                        recorded_project_status,
                        recorded_status,
                        recorded_seed_status,
                        verdict: verdict.to_owned(),
                        evidence: string_list(entry, "evidence"),
                    });
                }
            }
        }
        let mut recorded_only = Vec::new();
        for entry in recorded_entries.iter().copied() {
            let Some(key) = entry.get("key").and_then(Value::as_str) else {
                continue;
            };
            if !declared_keys.contains(&key) {
                recorded_only.push(CoverageDiffRecordedOnlyOut {
                    key: key.to_owned(),
                    name: string_field(entry, "name"),
                    project_status: string_field(entry, "project_status"),
                    status: string_field(entry, "status"),
                });
            }
        }
        let declared_count = i64::try_from(declared_projects.len()).unwrap_or(i64::MAX);
        let recorded_count = i64::try_from(recorded_keys.len()).unwrap_or(i64::MAX);
        let missing_in_tenant = i64::try_from(recorded_only.len()).unwrap_or(i64::MAX);
        let mut unmeasured = vec![
            "entry_criteria_evaluation: no measured entry-criterion evaluator exists on the served \
             record"
                .to_owned(),
            "exit_criteria_evaluation: no measured exit-criterion evaluator exists on the served \
             record"
                .to_owned(),
        ];
        if unrecorded > 0 {
            unmeasured.push(format!(
                "{unrecorded} declared project(s) have no embedded coverage-record entry"
            ));
        }
        if missing_in_tenant > 0 {
            unmeasured.push(format!(
                "{missing_in_tenant} embedded-record project(s) are absent from the tenant scope"
            ));
        }
        let latest_review = review_by_tranche.get(&tranche.id).cloned().map(review_out);
        if latest_review.is_none() {
            unmeasured
                .push("tranche_review: no review evidence recorded for this tranche".to_owned());
        }
        let notes = if declared_count == 0 && recorded_count == 0 {
            vec!["no declared project and no embedded-record project is in this tranche".to_owned()]
        } else {
            vec![
                "declared projects are tenant rows; recorded projects are the embedded coverage \
                 snapshot compared by tranche number; counts are observed, never invented"
                    .to_owned(),
            ]
        };
        total_declared += declared_count;
        total_recorded += recorded_count;
        total_matched += matched;
        total_differed += differed;
        total_unrecorded += unrecorded;
        total_missing += missing_in_tenant;
        tranche_out.push(CoverageDiffTrancheOut {
            tranche_id: tranche.id.to_string(),
            number: tranche.number,
            name: tranche.name.clone(),
            declared_state: tranche.state.clone(),
            entry_criteria: tranche.entry_criteria.clone(),
            exit_criteria: tranche.exit_criteria.clone(),
            review_at: tranche.review_at,
            latest_review,
            projects: compared,
            recorded_only,
            declared_count,
            recorded_count,
            matched_count: matched,
            differed_count: differed,
            unrecorded_count: unrecorded,
            missing_in_tenant_count: missing_in_tenant,
            criteria_evaluation: "unmeasured".to_owned(),
            unmeasured,
            notes,
        });
    }
    let empty = tranche_out.is_empty() && projects_without_tranche.is_empty();
    let mut unmeasured = vec![
        "entry_and_exit_criteria: criteria are declared on the tranche and not machine-evaluated"
            .to_owned(),
    ];
    if tranche_out.is_empty() {
        unmeasured.push("tranches: no tranche rows exist in this programme scope".to_owned());
    }
    let mut notes = vec![
        "a difference compares declared tenant state with the embedded coverage record and never \
         invents a figure"
            .to_owned(),
    ];
    if !projects_without_tranche.is_empty() {
        notes.push(format!(
            "{} programme project(s) carry no tranche placement and are listed separately",
            projects_without_tranche.len()
        ));
    }
    Ok(CoverageDiffOut {
        mode: "read_time".to_owned(),
        snapshots: snapshot_hashes(),
        programme_id: programme.id.to_string(),
        programme_name: programme.name,
        programme_status: programme.status,
        programme_autonomy_ceiling: programme.autonomy_ceiling,
        tranche_id: input.tranche_id.map(|id| id.to_string()),
        tranches: tranche_out,
        projects_without_tranche,
        declared_count: total_declared,
        recorded_count: total_recorded,
        matched_count: total_matched,
        differed_count: total_differed,
        unrecorded_count: total_unrecorded,
        missing_in_tenant_count: total_missing,
        empty,
        unmeasured,
        notes,
    })
}
