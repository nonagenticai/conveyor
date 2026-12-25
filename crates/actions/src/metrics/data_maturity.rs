#![forbid(unsafe_code)]
//! C2 H3-D1 — the data maturity read model (`metrics.data_maturity`).
//!
//! Every one of the ten data-maturity dimensions is computed at read time from the current
//! rows: the embedded canonical catalogue (`data-entities/v2`), the tenant's governance,
//! quality, incident, master-data, lineage and C1 improvement rows, and the committed lineage
//! gap register. No level is stored and no maturity table or column exists (SPEC_V2 D37):
//! changing a governance row, rule, incident or baseline changes the next read's level.
//!
//! The model is exposed through the existing `metrics.*` family with the same read scope and
//! read-time-only contract as `metrics.maturity`; it does not replace the C0–C5 process
//! maturity (`metrics.maturity`) or the TOGAF architecture maturity (`architecture.maturity_*`).

use std::sync::OnceLock;

use conveyor_store as store;
use conveyor_store::data_governance::DataMaturityEvidence as StoreEvidence;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::control::store_error;
use crate::data_governance::coverage_tx;
use crate::invoke::{ActionError, HandlerCtx};

const CATALOGUE_JSON: &str =
    include_str!("../../../../docs/design/architecture/data-entities.json");
const LINEAGE_GAPS_JSON: &str =
    include_str!("../../../../docs/design/architecture/data-lineage-gaps.json");

/// The persistent stores outside the record DB that the inventory must name (roadmap H3-D3).
const REQUIRED_EXTERNAL_STORES: [&str; 7] = [
    "apps/research",
    "apps/licenses",
    "apps/inference-router",
    "apps/scientific",
    "strata",
    "minio",
    "served-record",
];

/// `metrics.data_maturity`'s input (no scope: the read covers the caller's tenant).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DataMaturityIn {}

/// One dimension's read-time level and the evidence it was computed from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DataMaturityDimensionOut {
    /// Stable dimension key (one of the ten roadmap dimensions).
    pub key: String,
    /// Human-readable dimension name.
    pub name: String,
    /// Computed level, 1 (initial) to 5 (optimised).
    pub level: u64,
    /// `initial | repeatable | defined | managed | optimised`.
    pub level_label: String,
    /// The row-derived evidence figures the level was computed from.
    pub evidence: Value,
    /// The rule that produced the level from the evidence.
    pub rule: String,
}

/// The computed ten-dimension data maturity profile.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DataMaturityOut {
    /// Always `read_time`: levels are computed on every call and never stored.
    pub mode: String,
    /// The five-level scale.
    pub scale: Vec<String>,
    /// Every dimension with its computed level and evidence.
    pub dimensions: Vec<DataMaturityDimensionOut>,
    /// The lowest dimension level (the weakest link).
    pub overall_level: u64,
    /// The key of the dimension at `overall_level`.
    pub weakest_dimension: String,
}

/// The row-derived evidence the ten dimension rules evaluate. Built fresh on every call from
/// `store::data_governance::data_maturity_evidence_tx`, the embedded catalogue and the lineage
/// gap register; never persisted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaturityEvidence {
    pub catalogue_tables: u64,
    pub catalogue_columns: u64,
    pub catalogue_tables_described: u64,
    pub catalogue_columns_described: u64,
    pub catalogue_tables_classified: u64,
    pub catalogue_columns_classified: u64,
    pub catalogue_tables_retained: u64,
    pub catalogue_columns_retained: u64,
    pub catalogue_tables_lifecycle_declared: u64,
    pub catalogue_tables_force_rls: u64,
    pub catalogue_tables_allowlisted: u64,
    pub catalogue_allowlist_reasoned: u64,
    pub catalogue_contexts: u64,
    pub catalogue_glossary_terms: u64,
    pub catalogue_external_stores: u64,
    pub catalogue_external_stores_complete: u64,
    pub catalogue_required_stores_present: u64,
    pub coverage_total: u64,
    pub coverage_governed: u64,
    pub coverage_owned: u64,
    pub coverage_classified: u64,
    pub coverage_retained: u64,
    pub ownership_rows: u64,
    pub ownership_approved: u64,
    pub classification_rows: u64,
    pub classification_approved: u64,
    pub retention_rows: u64,
    pub retention_approved: u64,
    pub quality_rules: u64,
    pub quality_rules_active: u64,
    pub quality_rules_systemic: u64,
    pub quality_rules_with_threshold: u64,
    pub quality_thresholds: u64,
    pub data_incidents: u64,
    pub data_incidents_open: u64,
    pub systemic_incidents: u64,
    pub systemic_incidents_linked_baseline: u64,
    pub systemic_incidents_linked_kata: u64,
    pub systemic_incidents_closed: u64,
    pub master_entities: u64,
    pub source_of_truth_rows: u64,
    pub crosswalk_rows: u64,
    pub crosswalk_approved: u64,
    pub improvement_baselines: u64,
    pub improvement_baseline_subjects: u64,
    pub trace_link_rows: u64,
    pub retention_review_refs: u64,
    pub access_review_refs: u64,
    pub lineage_gaps_total: u64,
    pub lineage_gaps_open: u64,
    pub lineage_gaps_closed: u64,
    pub lineage_gaps_named: u64,
}

struct ComputedDimension {
    key: &'static str,
    name: &'static str,
    level: u64,
    rule: &'static str,
    evidence: Value,
}

fn catalogue() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    match PARSED.get_or_init(|| serde_json::from_str(CATALOGUE_JSON).map_err(|_| ())) {
        Ok(value) => Ok(value),
        Err(_) => Err(ActionError::internal()),
    }
}

fn lineage_gaps() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    match PARSED.get_or_init(|| serde_json::from_str(LINEAGE_GAPS_JSON).map_err(|_| ())) {
        Ok(value) => Ok(value),
        Err(_) => Err(ActionError::internal()),
    }
}

fn non_blank(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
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

fn in_vocabulary(value: Option<&Value>, vocabulary: &[String]) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|code| vocabulary.iter().any(|item| item == code))
}

fn to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

fn apply_catalogue(evidence: &mut MaturityEvidence, catalogue: &Value) {
    let classifications = string_list(catalogue.get("classifications"));
    let retention_classes = string_list(catalogue.get("retention_classes"));
    let lifecycle_classes = string_list(catalogue.get("lifecycle_classes"));
    let allowlist = catalogue
        .get("tenancy_allowlist")
        .and_then(Value::as_object);
    evidence.catalogue_contexts = catalogue
        .get("contexts")
        .and_then(Value::as_object)
        .map_or(0, |contexts| contexts.len() as u64);
    evidence.catalogue_glossary_terms = catalogue
        .get("glossary")
        .and_then(Value::as_array)
        .map_or(0, |terms| terms.len() as u64);

    let mut tables = 0u64;
    let mut columns = 0u64;
    let mut tables_described = 0u64;
    let mut columns_described = 0u64;
    let mut tables_classified = 0u64;
    let mut columns_classified = 0u64;
    let mut tables_retained = 0u64;
    let mut columns_retained = 0u64;
    let mut lifecycle_declared = 0u64;
    let mut force_rls = 0u64;
    let mut allowlisted = 0u64;
    let mut allowlist_reasoned = 0u64;

    for entry in catalogue
        .get("entities")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        tables += 1;
        let lifecycle_ok = in_vocabulary(entry.get("lifecycle_class"), &lifecycle_classes);
        let table_classified = in_vocabulary(entry.get("classification"), &classifications);
        let table_retained = in_vocabulary(entry.get("retention_class"), &retention_classes);
        if lifecycle_ok {
            lifecycle_declared += 1;
        }
        if table_classified {
            tables_classified += 1;
        }
        if table_retained {
            tables_retained += 1;
        }
        if non_blank(entry.get("definition"))
            && non_blank(entry.get("glossary_term"))
            && non_blank(entry.get("owner"))
            && table_classified
            && table_retained
            && lifecycle_ok
        {
            tables_described += 1;
        }
        match entry.get("tenancy").and_then(Value::as_str).unwrap_or("") {
            "force" => force_rls += 1,
            "none" => {
                allowlisted += 1;
                let table = entry.get("table").and_then(Value::as_str).unwrap_or("");
                if allowlist
                    .and_then(|map| map.get(table))
                    .and_then(Value::as_str)
                    .is_some_and(|reason| !reason.trim().is_empty())
                {
                    allowlist_reasoned += 1;
                }
            }
            _ => {}
        }
        for column in entry
            .get("columns")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            columns += 1;
            let column_classified = in_vocabulary(column.get("classification"), &classifications);
            let column_retained = in_vocabulary(column.get("retention_class"), &retention_classes);
            if column_classified {
                columns_classified += 1;
            }
            if column_retained {
                columns_retained += 1;
            }
            if non_blank(column.get("definition"))
                && non_blank(column.get("glossary_term"))
                && non_blank(column.get("owner"))
                && column_classified
                && column_retained
            {
                columns_described += 1;
            }
        }
    }

    let mut external_stores = 0u64;
    let mut external_complete = 0u64;
    let mut required_present = 0u64;
    for entry in catalogue
        .get("external_stores")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        external_stores += 1;
        let complete = ["owner", "boundary", "retention_class", "access_path"]
            .iter()
            .all(|field| non_blank(entry.get(*field)));
        if complete {
            external_complete += 1;
        }
        if let Some(name) = entry.get("store").and_then(Value::as_str)
            && REQUIRED_EXTERNAL_STORES.contains(&name)
            && complete
        {
            required_present += 1;
        }
    }

    evidence.catalogue_tables = tables;
    evidence.catalogue_columns = columns;
    evidence.catalogue_tables_described = tables_described;
    evidence.catalogue_columns_described = columns_described;
    evidence.catalogue_tables_classified = tables_classified;
    evidence.catalogue_columns_classified = columns_classified;
    evidence.catalogue_tables_retained = tables_retained;
    evidence.catalogue_columns_retained = columns_retained;
    evidence.catalogue_tables_lifecycle_declared = lifecycle_declared;
    evidence.catalogue_tables_force_rls = force_rls;
    evidence.catalogue_tables_allowlisted = allowlisted;
    evidence.catalogue_allowlist_reasoned = allowlist_reasoned;
    evidence.catalogue_external_stores = external_stores;
    evidence.catalogue_external_stores_complete = external_complete;
    evidence.catalogue_required_stores_present = required_present;
}

fn apply_lineage_gaps(evidence: &mut MaturityEvidence, gaps: &Value) {
    let mut total = 0u64;
    let mut open = 0u64;
    let mut closed = 0u64;
    let mut named = 0u64;
    for gap in gaps
        .get("gaps")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        total += 1;
        let status = gap.get("status").and_then(Value::as_str).unwrap_or("");
        match status {
            "closed" => closed += 1,
            "open" => open += 1,
            _ => {}
        }
        let status_valid = matches!(status, "open" | "closed");
        let closed_has_evidence = status != "closed" || non_blank(gap.get("evidence"));
        if non_blank(gap.get("owner"))
            && non_blank(gap.get("detail"))
            && status_valid
            && closed_has_evidence
        {
            named += 1;
        }
    }
    evidence.lineage_gaps_total = total;
    evidence.lineage_gaps_open = open;
    evidence.lineage_gaps_closed = closed;
    evidence.lineage_gaps_named = named;
}

fn from_store(row: &StoreEvidence) -> MaturityEvidence {
    MaturityEvidence {
        ownership_rows: to_u64(row.ownership_rows),
        ownership_approved: to_u64(row.ownership_approved),
        classification_rows: to_u64(row.classification_rows),
        classification_approved: to_u64(row.classification_approved),
        retention_rows: to_u64(row.retention_rows),
        retention_approved: to_u64(row.retention_approved),
        quality_rules: to_u64(row.quality_rules),
        quality_rules_active: to_u64(row.quality_rules_active),
        quality_rules_systemic: to_u64(row.quality_rules_systemic),
        quality_rules_with_threshold: to_u64(row.quality_rules_with_threshold),
        quality_thresholds: to_u64(row.quality_thresholds),
        data_incidents: to_u64(row.data_incidents),
        data_incidents_open: to_u64(row.data_incidents_open),
        systemic_incidents: to_u64(row.systemic_incidents),
        systemic_incidents_linked_baseline: to_u64(row.systemic_incidents_linked_baseline),
        systemic_incidents_linked_kata: to_u64(row.systemic_incidents_linked_kata),
        systemic_incidents_closed: to_u64(row.systemic_incidents_closed),
        master_entities: to_u64(row.master_entities),
        source_of_truth_rows: to_u64(row.source_of_truth_rows),
        crosswalk_rows: to_u64(row.crosswalk_rows),
        crosswalk_approved: to_u64(row.crosswalk_approved),
        improvement_baselines: to_u64(row.improvement_baselines),
        improvement_baseline_subjects: to_u64(row.improvement_baseline_subjects),
        trace_link_rows: to_u64(row.trace_link_rows),
        retention_review_refs: to_u64(row.retention_review_refs),
        access_review_refs: to_u64(row.access_review_refs),
        ..MaturityEvidence::default()
    }
}

fn level_label(level: u64) -> &'static str {
    match level {
        1 => "initial",
        2 => "repeatable",
        3 => "defined",
        4 => "managed",
        _ => "optimised",
    }
}

/// Compute the ten dimensions from the evidence. Pure: the same evidence always yields the
/// same levels, and different evidence can move any level.
fn computed_dimensions(evidence: &MaturityEvidence) -> Vec<ComputedDimension> {
    let tables = evidence.catalogue_tables;
    let columns = evidence.catalogue_columns;
    let catalogue_complete = tables > 0
        && evidence.catalogue_tables_described == tables
        && evidence.catalogue_columns_described == columns;
    let governance_complete =
        evidence.coverage_total > 0 && evidence.coverage_governed == evidence.coverage_total;
    let approved_governance_rows = evidence.ownership_approved > 0
        && evidence.classification_approved > 0
        && evidence.retention_approved > 0;
    let external_complete = evidence.catalogue_external_stores > 0
        && evidence.catalogue_external_stores_complete == evidence.catalogue_external_stores
        && evidence.catalogue_required_stores_present == REQUIRED_EXTERNAL_STORES.len() as u64;
    let gaps_named = evidence.lineage_gaps_total > 0
        && evidence.lineage_gaps_named == evidence.lineage_gaps_total;
    let tenancy_gate_complete = tables > 0
        && evidence.catalogue_tables_force_rls + evidence.catalogue_tables_allowlisted == tables
        && evidence.catalogue_allowlist_reasoned == evidence.catalogue_tables_allowlisted;

    let mut dims = Vec::with_capacity(10);

    // 1. Data architecture and modelling.
    let (level, rule) = if tables == 0 {
        (1, "no catalogued tables: the model is absent")
    } else if catalogue_complete && evidence.catalogue_contexts > 0 {
        if approved_governance_rows && governance_complete && evidence.quality_rules > 0 {
            (
                4,
                "complete column-level catalogue in bounded contexts with approved governance \
                 rows, full coverage and configured quality rules",
            )
        } else {
            (
                3,
                "canonical catalogue covers every table and column with definitions, glossary \
                 terms, owners, classifications and retention classes",
            )
        }
    } else if evidence.catalogue_tables_described > 0 {
        (
            2,
            "catalogue exists but at least one table or column lacks authored metadata",
        )
    } else {
        (1, "no described catalogue tables")
    };
    dims.push(ComputedDimension {
        key: "data_architecture_and_modelling",
        name: "Data architecture and modelling",
        level,
        rule,
        evidence: json!({
            "tables": tables,
            "columns": columns,
            "tables_described": evidence.catalogue_tables_described,
            "columns_described": evidence.catalogue_columns_described,
            "contexts": evidence.catalogue_contexts,
            "approved_governance_rows": approved_governance_rows,
            "governance_complete": governance_complete,
            "quality_rules": evidence.quality_rules,
        }),
    });

    // 2. Metadata management.
    let (level, rule) = if tables == 0 {
        (1, "no catalogue: metadata management is absent")
    } else if !catalogue_complete || evidence.catalogue_glossary_terms == 0 {
        (
            2,
            "catalogue exists but the column dictionary or glossary coverage is incomplete",
        )
    } else if approved_governance_rows && external_complete {
        (
            4,
            "column dictionary and glossary complete on every table and column, approved \
             governance rows exist and the external-store inventory is complete",
        )
    } else {
        (
            3,
            "column dictionary and glossary complete on every table and column of the canonical \
             catalogue",
        )
    };
    dims.push(ComputedDimension {
        key: "metadata_management",
        name: "Metadata management",
        level,
        rule,
        evidence: json!({
            "tables_described": evidence.catalogue_tables_described,
            "columns_described": evidence.catalogue_columns_described,
            "glossary_terms": evidence.catalogue_glossary_terms,
            "external_stores": evidence.catalogue_external_stores,
            "external_stores_complete": evidence.catalogue_external_stores_complete,
            "approved_governance_rows": approved_governance_rows,
        }),
    });

    // 3. Data governance and ownership.
    let any_governance_artifact = tables > 0
        || evidence.ownership_rows > 0
        || evidence.classification_rows > 0
        || evidence.retention_rows > 0;
    let level = if !any_governance_artifact {
        1
    } else if catalogue_complete && governance_complete && evidence.quality_rules > 0 {
        if approved_governance_rows && evidence.quality_rules_with_threshold > 0 {
            4
        } else {
            3
        }
    } else {
        2
    };
    let rule = match level {
        1 => "no ownership, classification or retention artefact exists",
        2 => "governance artefact is partial or coverage and rules are not enforced",
        3 => "complete governance coverage declared and quality rules exist for the core case",
        _ => {
            "approved ownership, classification and retention rows with coverage complete and \
              rules carrying versioned thresholds"
        }
    };
    dims.push(ComputedDimension {
        key: "data_governance_and_ownership",
        name: "Data governance and ownership",
        level,
        rule,
        evidence: json!({
            "ownership_rows": evidence.ownership_rows,
            "ownership_approved": evidence.ownership_approved,
            "classification_rows": evidence.classification_rows,
            "classification_approved": evidence.classification_approved,
            "retention_rows": evidence.retention_rows,
            "retention_approved": evidence.retention_approved,
            "coverage_total": evidence.coverage_total,
            "coverage_governed": evidence.coverage_governed,
            "quality_rules": evidence.quality_rules,
            "quality_rules_with_threshold": evidence.quality_rules_with_threshold,
        }),
    });

    // 4. Data lineage and provenance.
    let level = if evidence.lineage_gaps_total == 0 && evidence.trace_link_rows == 0 {
        1
    } else if gaps_named && evidence.trace_link_rows > 0 {
        if evidence.lineage_gaps_open == 0 && evidence.lineage_gaps_closed > 0 {
            4
        } else {
            3
        }
    } else {
        2
    };
    let rule = match level {
        1 => "no lineage ledger or gap register exists",
        2 => "lineage evidence exists but is partial, unrecorded or not queryable end to end",
        3 => {
            "lineage read model queries recorded edges and the gap register names every gap \
              with an owner and detail"
        }
        _ => {
            "lineage read model queries recorded edges and every listed gap is closed with \
              evidence"
        }
    };
    dims.push(ComputedDimension {
        key: "data_lineage_and_provenance",
        name: "Data lineage and provenance",
        level,
        rule,
        evidence: json!({
            "trace_link_rows": evidence.trace_link_rows,
            "gaps_total": evidence.lineage_gaps_total,
            "gaps_open": evidence.lineage_gaps_open,
            "gaps_closed": evidence.lineage_gaps_closed,
            "gaps_named": evidence.lineage_gaps_named,
        }),
    });

    // 5. Master and reference data.
    let level = if evidence.master_entities == 0
        && evidence.source_of_truth_rows == 0
        && evidence.crosswalk_rows == 0
    {
        1
    } else if evidence.master_entities > 0 && evidence.source_of_truth_rows > 0 {
        if evidence.crosswalk_rows > 0 && evidence.crosswalk_approved > 0 {
            4
        } else {
            3
        }
    } else {
        2
    };
    let rule = match level {
        1 => "no master entity register, source-of-truth matrix or crosswalk exists",
        2 => "master-data artefacts exist but are partial",
        3 => "master entity register and source-of-truth matrix are recorded",
        _ => {
            "master entity register and source-of-truth matrix are recorded and approved \
              cross-system identity crosswalk rows exist"
        }
    };
    dims.push(ComputedDimension {
        key: "master_and_reference_data",
        name: "Master and reference data",
        level,
        rule,
        evidence: json!({
            "master_entities": evidence.master_entities,
            "source_of_truth_rows": evidence.source_of_truth_rows,
            "crosswalk_rows": evidence.crosswalk_rows,
            "crosswalk_approved": evidence.crosswalk_approved,
        }),
    });

    // 6. Data quality.
    let level = if evidence.quality_rules == 0
        && evidence.quality_thresholds == 0
        && evidence.data_incidents == 0
    {
        1
    } else if evidence.quality_rules > 0
        && evidence.quality_thresholds > 0
        && evidence.quality_rules_with_threshold > 0
    {
        if evidence.quality_rules_systemic > 0 && evidence.quality_rules_active > 0 {
            if evidence.improvement_baselines > 0 && evidence.systemic_incidents_linked_baseline > 0
            {
                5
            } else {
                4
            }
        } else {
            3
        }
    } else {
        2
    };
    let rule = match level {
        1 => "no data quality rule, threshold or incident exists",
        2 => "quality rules, thresholds or incidents exist but are partial or unenforced",
        3 => "quality rules carry versioned thresholds measured read time from rows",
        4 => "active systemic rules with thresholds exist and their breaches record incidents",
        _ => "a systemic breach is linked to a C1 improvement baseline, closing the measured loop",
    };
    dims.push(ComputedDimension {
        key: "data_quality",
        name: "Data quality",
        level,
        rule,
        evidence: json!({
            "quality_rules": evidence.quality_rules,
            "quality_rules_active": evidence.quality_rules_active,
            "quality_rules_systemic": evidence.quality_rules_systemic,
            "quality_rules_with_threshold": evidence.quality_rules_with_threshold,
            "quality_thresholds": evidence.quality_thresholds,
            "data_incidents": evidence.data_incidents,
            "data_incidents_open": evidence.data_incidents_open,
            "systemic_incidents_linked_baseline": evidence.systemic_incidents_linked_baseline,
        }),
    });

    // 7. Security, tenancy and classification.
    let level = if tables == 0 {
        1
    } else if evidence.catalogue_tables_classified == tables
        && evidence.catalogue_columns_classified == columns
        && tenancy_gate_complete
    {
        if evidence.classification_approved > 0 && evidence.access_review_refs > 0 {
            4
        } else {
            3
        }
    } else if evidence.catalogue_tables_classified > 0 || evidence.classification_rows > 0 {
        2
    } else {
        1
    };
    let rule = match level {
        1 => "no tenant scope or classification exists",
        2 => "classification or tenancy coverage is partial",
        3 => {
            "every table and column is classified and tenancy is enforced or allowlisted with \
              a reason"
        }
        _ => {
            "approved classification rows and an assurance-calendar access review reference \
              exist over the enforced tenancy boundary"
        }
    };
    dims.push(ComputedDimension {
        key: "security_tenancy_and_classification",
        name: "Security, tenancy and classification",
        level,
        rule,
        evidence: json!({
            "tables": tables,
            "columns": columns,
            "tables_classified": evidence.catalogue_tables_classified,
            "columns_classified": evidence.catalogue_columns_classified,
            "tables_force_rls": evidence.catalogue_tables_force_rls,
            "tables_allowlisted": evidence.catalogue_tables_allowlisted,
            "allowlist_reasoned": evidence.catalogue_allowlist_reasoned,
            "classification_approved": evidence.classification_approved,
            "access_review_refs": evidence.access_review_refs,
        }),
    });

    // 8. Lifecycle and retention.
    let level = if tables == 0 {
        1
    } else if evidence.catalogue_tables_lifecycle_declared == tables
        && evidence.catalogue_tables_retained == tables
        && evidence.catalogue_columns_retained == columns
    {
        if evidence.retention_approved > 0 && evidence.retention_review_refs > 0 {
            4
        } else {
            3
        }
    } else if evidence.catalogue_tables_lifecycle_declared > 0
        || evidence.catalogue_tables_retained > 0
        || evidence.retention_rows > 0
    {
        2
    } else {
        1
    };
    let rule = match level {
        1 => "no lifecycle class or retention policy exists",
        2 => "lifecycle or retention coverage is partial",
        3 => "every table and column declares a lifecycle class and retention class",
        _ => {
            "approved retention policies with enforcing paths and assurance-calendar retention \
              review references exist over the declared lifecycle classes"
        }
    };
    dims.push(ComputedDimension {
        key: "lifecycle_and_retention",
        name: "Lifecycle and retention",
        level,
        rule,
        evidence: json!({
            "tables": tables,
            "columns": columns,
            "tables_lifecycle_declared": evidence.catalogue_tables_lifecycle_declared,
            "tables_retained": evidence.catalogue_tables_retained,
            "columns_retained": evidence.catalogue_columns_retained,
            "retention_rows": evidence.retention_rows,
            "retention_approved": evidence.retention_approved,
            "retention_review_refs": evidence.retention_review_refs,
        }),
    });

    // 9. Integration and dissemination.
    let level = if evidence.catalogue_external_stores == 0 {
        1
    } else if external_complete && catalogue_complete && gaps_named {
        if evidence.lineage_gaps_open == 0 && evidence.trace_link_rows > 0 {
            4
        } else {
            3
        }
    } else {
        2
    };
    let rule = match level {
        1 => "no external store is inventoried",
        2 => "external-store inventory is partial or incomplete",
        3 => {
            "every required external store is inventoried with owner, boundary, retention \
              class and access path and provenance gaps are named"
        }
        _ => {
            "every external store is inventoried and provenance has no open gap over recorded \
              edges"
        }
    };
    dims.push(ComputedDimension {
        key: "integration_and_dissemination",
        name: "Integration and dissemination",
        level,
        rule,
        evidence: json!({
            "external_stores": evidence.catalogue_external_stores,
            "external_stores_complete": evidence.catalogue_external_stores_complete,
            "required_stores_present": evidence.catalogue_required_stores_present,
            "lineage_gaps_open": evidence.lineage_gaps_open,
            "trace_link_rows": evidence.trace_link_rows,
        }),
    });

    // 10. Measurement and improvement.
    let any_loop = evidence.improvement_baselines > 0
        || evidence.quality_thresholds > 0
        || evidence.systemic_incidents > 0
        || evidence.data_incidents > 0;
    let level = if !any_loop {
        1
    } else if evidence.quality_rules_with_threshold > 0 && evidence.improvement_baselines > 0 {
        if evidence.systemic_incidents > 0 && evidence.systemic_incidents_linked_baseline > 0 {
            if evidence.systemic_incidents_closed > 0 && evidence.systemic_incidents_linked_kata > 0
            {
                5
            } else {
                4
            }
        } else {
            3
        }
    } else {
        2
    };
    let rule = match level {
        1 => "no measured loop exists",
        2 => "thresholds or incidents exist without a pinned improvement baseline",
        3 => "quality thresholds and a C1 improvement baseline exist",
        4 => "a systemic incident is linked to the C1 improvement baseline",
        _ => {
            "the systemic incident linked to the baseline is closed through the improvement \
              kata and the read model is recomputed from rows"
        }
    };
    dims.push(ComputedDimension {
        key: "measurement_and_improvement",
        name: "Measurement and improvement",
        level,
        rule,
        evidence: json!({
            "quality_rules_with_threshold": evidence.quality_rules_with_threshold,
            "improvement_baselines": evidence.improvement_baselines,
            "improvement_baseline_subjects": evidence.improvement_baseline_subjects,
            "systemic_incidents": evidence.systemic_incidents,
            "systemic_incidents_linked_baseline": evidence.systemic_incidents_linked_baseline,
            "systemic_incidents_linked_kata": evidence.systemic_incidents_linked_kata,
            "systemic_incidents_closed": evidence.systemic_incidents_closed,
        }),
    });

    dims
}

/// Build the read model output from one freshly read evidence snapshot.
pub(crate) fn build_output(evidence: &MaturityEvidence) -> DataMaturityOut {
    let computed = computed_dimensions(evidence);
    let mut overall_level = 5u64;
    let mut weakest_dimension = String::new();
    let mut dimensions = Vec::with_capacity(computed.len());
    for dimension in computed {
        if dimension.level < overall_level || weakest_dimension.is_empty() {
            overall_level = dimension.level;
            weakest_dimension = dimension.key.to_owned();
        }
        dimensions.push(DataMaturityDimensionOut {
            key: dimension.key.to_owned(),
            name: dimension.name.to_owned(),
            level: dimension.level,
            level_label: level_label(dimension.level).to_owned(),
            evidence: dimension.evidence,
            rule: dimension.rule.to_owned(),
        });
    }
    DataMaturityOut {
        mode: "read_time".to_owned(),
        scale: vec![
            "L1 initial".to_owned(),
            "L2 repeatable".to_owned(),
            "L3 defined".to_owned(),
            "L4 managed".to_owned(),
            "L5 optimised".to_owned(),
        ],
        dimensions,
        overall_level,
        weakest_dimension,
    }
}

/// `metrics.data_maturity` — the ten data-maturity dimension levels recomputed from rows at read
/// time (H3-D1). Nothing is stored: every call reads the current catalogue, governance, quality,
/// incident, master-data, lineage and C1 improvement rows and evaluates the level rules.
#[crate::action(
    name = "metrics.data_maturity",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn metrics_data_maturity(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: DataMaturityIn,
) -> Result<DataMaturityOut, ActionError> {
    let stored = store::data_governance::data_maturity_evidence_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    let coverage = coverage_tx(&mut *tx, ctx.tenant, ctx.action).await?;
    let mut evidence = from_store(&stored);
    evidence.coverage_total = coverage.total;
    evidence.coverage_governed = coverage.governed;
    evidence.coverage_owned = coverage.owned;
    evidence.coverage_classified = coverage.classified;
    evidence.coverage_retained = coverage.retained;
    apply_catalogue(&mut evidence, catalogue()?);
    apply_lineage_gaps(&mut evidence, lineage_gaps()?);
    Ok(build_output(&evidence))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_evidence() -> MaturityEvidence {
        MaturityEvidence {
            catalogue_tables: 3,
            catalogue_columns: 30,
            catalogue_tables_described: 3,
            catalogue_columns_described: 30,
            catalogue_tables_classified: 3,
            catalogue_columns_classified: 30,
            catalogue_tables_retained: 3,
            catalogue_columns_retained: 30,
            catalogue_tables_lifecycle_declared: 3,
            catalogue_tables_force_rls: 2,
            catalogue_tables_allowlisted: 1,
            catalogue_allowlist_reasoned: 1,
            catalogue_contexts: 2,
            catalogue_glossary_terms: 8,
            catalogue_external_stores: 7,
            catalogue_external_stores_complete: 7,
            catalogue_required_stores_present: 7,
            coverage_total: 3,
            coverage_governed: 3,
            coverage_owned: 3,
            coverage_classified: 3,
            coverage_retained: 3,
            master_entities: 19,
            source_of_truth_rows: 11,
            lineage_gaps_total: 4,
            lineage_gaps_open: 2,
            lineage_gaps_closed: 2,
            lineage_gaps_named: 4,
            ..MaturityEvidence::default()
        }
    }

    #[test]
    fn data_mat_1_levels_are_recomputed_from_evidence_not_stored() {
        let base = base_evidence();
        let first = build_output(&base);
        let second = build_output(&base);
        assert_eq!(first.dimensions.len(), 10);
        assert_eq!(first.mode, "read_time");
        let keys: Vec<&str> = first
            .dimensions
            .iter()
            .map(|dimension| dimension.key.as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "data_architecture_and_modelling",
                "metadata_management",
                "data_governance_and_ownership",
                "data_lineage_and_provenance",
                "master_and_reference_data",
                "data_quality",
                "security_tenancy_and_classification",
                "lifecycle_and_retention",
                "integration_and_dissemination",
                "measurement_and_improvement",
            ]
        );
        assert_eq!(first.dimensions, second.dimensions, "pure over evidence");
        let level = |output: &DataMaturityOut, key: &str| {
            output
                .dimensions
                .iter()
                .find(|dimension| dimension.key == key)
                .map(|dimension| dimension.level)
                .expect("dimension")
        };
        // Without tenant rows the governance/quality/measurement dimensions stay low.
        assert_eq!(level(&first, "data_governance_and_ownership"), 2);
        assert_eq!(level(&first, "data_quality"), 1);
        assert_eq!(level(&first, "measurement_and_improvement"), 1);
        assert_eq!(level(&first, "lifecycle_and_retention"), 3);
        assert_eq!(level(&first, "security_tenancy_and_classification"), 3);
        assert_eq!(level(&first, "integration_and_dissemination"), 3);

        // Adding rows changes the next computation without storing any level.
        let mut with_rows = base.clone();
        with_rows.ownership_approved = 1;
        with_rows.classification_approved = 1;
        with_rows.retention_approved = 1;
        with_rows.quality_rules = 1;
        with_rows.quality_rules_active = 1;
        with_rows.quality_rules_systemic = 1;
        with_rows.quality_rules_with_threshold = 1;
        with_rows.quality_thresholds = 1;
        with_rows.improvement_baselines = 1;
        let raised = build_output(&with_rows);
        assert_eq!(level(&raised, "data_governance_and_ownership"), 4);
        assert_eq!(level(&raised, "data_quality"), 4);
        assert_eq!(level(&raised, "measurement_and_improvement"), 3);
        assert_ne!(first.dimensions, raised.dimensions);
    }
}
