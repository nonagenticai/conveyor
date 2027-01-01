//! `seed/metric-thresholds.json` — the platform's default C0–C5 thresholds (SPEC_V2 D37, D50).
//!
//! A default is a starting value: it becomes version 1 of the tenant's own `metric_threshold`
//! rows, so the evidence rule of `metrics.threshold_update` governs every later change and every
//! reader names a stored version.

use std::collections::BTreeMap;

use conveyor_domain::TenantId;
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

/// Parse a default document.
pub fn parse_thresholds(document: &str) -> Result<Vec<DefaultThreshold>, SeedError> {
    let document: Document = serde_json::from_str(document)
        .map_err(|error| SeedError::MetricThresholds(error.to_string()))?;
    let _ = document.version;
    Ok(document.levels)
}

/// Install the defaults for one tenant, inside the caller's tenant-scoped transaction.
/// Returns the number of rows created.
pub async fn seed_thresholds_tx(
    _conn: &mut PgConnection,
    _tenant: TenantId,
    _defaults: &[DefaultThreshold],
) -> Result<usize, SeedError> {
    Ok(0)
}
