//! `seed/metric-thresholds.json` — the platform's default C0–C5 thresholds (SPEC_V2 D37, D50).
//!
//! A default is a starting value: it becomes version 1 of the tenant's own `metric_threshold`
//! rows, so the evidence rule of `metrics.threshold_update` governs every later change and every
//! reader names a stored version.

use std::collections::BTreeMap;

use conveyor_domain::TenantId;
use conveyor_domain::metrics::{MaturityLevel, validate_threshold};
use serde::Deserialize;
use sqlx::PgConnection;

use crate::seed::SeedError;

/// The checked-in default document.
pub const METRIC_THRESHOLDS: &str = include_str!("../../../seed/metric-thresholds.json");

/// One level's default minimums.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultThreshold {
    /// `C0` … `C5`.
    pub level: String,
    /// The named evidence metric → its minimum.
    pub metrics: BTreeMap<String, f64>,
    /// Where the values come from: the calibration or the specification that states them.
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    levels: Vec<DefaultThreshold>,
}

/// The defaults this build ships.
pub fn platform_thresholds() -> Result<Vec<DefaultThreshold>, SeedError> {
    parse_thresholds(METRIC_THRESHOLDS)
}

/// Parse a default document. Every level carries usable minimums and names its source, and the
/// levels run from C0 upwards without a gap, because the ladder stops at the first missing one.
pub fn parse_thresholds(document: &str) -> Result<Vec<DefaultThreshold>, SeedError> {
    let document: Document = serde_json::from_str(document)
        .map_err(|error| SeedError::MetricThresholds(error.to_string()))?;
    if document.version != 1 {
        return Err(SeedError::MetricThresholds(format!(
            "unsupported version {}",
            document.version
        )));
    }
    if document.levels.len() > MaturityLevel::ALL.len() {
        return Err(SeedError::MetricThresholds(
            "more levels than the ladder has".to_owned(),
        ));
    }
    for (default, expected) in document.levels.iter().zip(MaturityLevel::ALL) {
        let level = validate_threshold(&default.level, &default.metrics)
            .map_err(SeedError::MetricThresholds)?;
        if level != expected {
            return Err(SeedError::MetricThresholds(format!(
                "level {} where {} is expected",
                level.as_str(),
                expected.as_str()
            )));
        }
        if default.source.trim().is_empty() {
            return Err(SeedError::MetricThresholds(format!(
                "level {} names no source for its values",
                level.as_str()
            )));
        }
    }
    Ok(document.levels)
}

/// Install the defaults for one tenant, inside the caller's tenant-scoped transaction.
/// Returns the number of rows created.
///
/// Only a tenant without any threshold row gets them: a tenant that configured one level has
/// its own ladder, and a default must not complete it. The insert names version 1 and yields to
/// an existing one, so a value the tenant writes at the same moment is never superseded.
pub async fn seed_thresholds_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    defaults: &[DefaultThreshold],
) -> Result<usize, SeedError> {
    if defaults.is_empty() {
        return Ok(0);
    }
    let configured: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM metric_threshold WHERE tenant_id = $1)")
            .bind(tenant.as_uuid())
            .fetch_one(&mut *conn)
            .await?;
    if configured {
        return Ok(0);
    }
    let mut created = 0;
    for default in defaults {
        let metrics = serde_json::to_value(&default.metrics)
            .map_err(|error| SeedError::MetricThresholds(error.to_string()))?;
        let inserted = sqlx::query(
            "INSERT INTO metric_threshold (tenant_id, level, version, metrics, note)
             VALUES ($1, $2, 1, $3, $4)
             ON CONFLICT (tenant_id, level, version) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(&default.level)
        .bind(&metrics)
        .bind(format!("platform default: {}", default.source.trim()))
        .execute(&mut *conn)
        .await?
        .rows_affected();
        created += usize::from(inserted > 0);
    }
    Ok(created)
}
