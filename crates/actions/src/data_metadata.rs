#![forbid(unsafe_code)]
//! Metadata management reads: `data.catalog_get|list`, `data.glossary_get|list` (conveyor#2781).
//!
//! The catalogue is the repository's canonical `docs/design/architecture/data-entities.json`
//! (`data-entities/v2`: tables, columns, glossary, lifecycle classes and external-store
//! inventory), embedded at build time so a deployment carries the served document without the
//! checkout. Every read returns the same embedded document the drift gate checks; no fixture and
//! no private endpoint.

use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

const CATALOGUE_JSON: &str = include_str!("../../../docs/design/architecture/data-entities.json");

fn catalogue() -> Result<&'static Value, ActionError> {
    static PARSED: OnceLock<Result<Value, ()>> = OnceLock::new();
    match PARSED.get_or_init(|| serde_json::from_str(CATALOGUE_JSON).map_err(|_| ())) {
        Ok(value) => Ok(value),
        Err(_) => Err(ActionError::internal()),
    }
}

fn entities(catalogue: &Value) -> &[Value] {
    catalogue
        .get("entities")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn glossary_terms(catalogue: &Value) -> &[Value] {
    catalogue
        .get("glossary")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn selected(entry: &Value, field: &str, filter: &Option<String>) -> bool {
    match filter
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(expected) => entry.get(field).and_then(Value::as_str) == Some(expected),
        None => true,
    }
}

/// Filter for `data.catalog_list`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct CatalogListIn {
    /// Bounded context to include; every context when omitted.
    #[serde(default)]
    pub context: Option<String>,
    /// Declared lifecycle class to include; every class when omitted.
    #[serde(default)]
    pub lifecycle_class: Option<String>,
    /// Classification to include; every classification when omitted.
    #[serde(default)]
    pub classification: Option<String>,
    /// Retention class to include; every class when omitted.
    #[serde(default)]
    pub retention_class: Option<String>,
}

/// Select one table for `data.catalog_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CatalogGetIn {
    /// The table name from the catalogue.
    pub table: String,
}

/// Filter for `data.glossary_list`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct GlossaryListIn {
    /// Case-insensitive term or definition substring; every term when omitted.
    #[serde(default)]
    pub query: Option<String>,
}

/// Select one glossary term for `data.glossary_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GlossaryGetIn {
    /// The glossary term to read.
    pub term: String,
}

/// List the catalogued tables with their metadata and column counts.
///
/// `data.catalog_list` — one table per row, with the derived physical facts and authored
/// definition, lifecycle class, owner, classification and retention class.
#[crate::action(
    name = "data.catalog_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_catalog_list(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: CatalogListIn,
) -> Result<HandlerOutput<Value>, ActionError> {
    let catalogue = catalogue()?;
    let mut tables = Vec::new();
    for entry in entities(catalogue) {
        if !selected(entry, "context", &input.context)
            || !selected(entry, "lifecycle_class", &input.lifecycle_class)
            || !selected(entry, "classification", &input.classification)
            || !selected(entry, "retention_class", &input.retention_class)
        {
            continue;
        }
        let mut row = serde_json::Map::new();
        for key in [
            "table",
            "context",
            "lifecycle_class",
            "definition",
            "glossary_term",
            "owner",
            "classification",
            "retention_class",
            "core",
        ] {
            if let Some(value) = entry.get(key) {
                row.insert(key.to_owned(), value.clone());
            }
        }
        row.insert(
            "column_count".to_owned(),
            json!(
                entry
                    .get("columns")
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len)
            ),
        );
        tables.push(Value::Object(row));
    }
    Ok(HandlerOutput::ok(json!({
        "schema_version": catalogue.get("schema_version"),
        "lifecycle_classes": catalogue.get("lifecycle_classes"),
        "classifications": catalogue.get("classifications"),
        "retention_classes": catalogue.get("retention_classes"),
        "external_stores": catalogue.get("external_stores"),
        "tables": tables,
    })))
}

/// Read one table with its columns, definitions and glossary terms.
///
/// `data.catalog_get`.
#[crate::action(
    name = "data.catalog_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_catalog_get(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: CatalogGetIn,
) -> Result<HandlerOutput<Value>, ActionError> {
    let catalogue = catalogue()?;
    match entities(catalogue)
        .iter()
        .find(|entry| entry.get("table").and_then(Value::as_str) == Some(input.table.as_str()))
    {
        Some(entry) => Ok(HandlerOutput::ok(entry.clone())),
        None => Err(ActionError::resource_not_found(&format!(
            "catalogue table {:?}",
            input.table
        ))),
    }
}

/// List the glossary terms with their definitions, owners and stewards.
///
/// `data.glossary_list`.
#[crate::action(
    name = "data.glossary_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_glossary_list(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: GlossaryListIn,
) -> Result<HandlerOutput<Value>, ActionError> {
    let catalogue = catalogue()?;
    let query = input
        .query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    let mut terms = Vec::new();
    for entry in glossary_terms(catalogue) {
        if let Some(query) = query.as_deref() {
            let term = entry
                .get("term")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_lowercase();
            let definition = entry
                .get("definition")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_lowercase();
            if !term.contains(query) && !definition.contains(query) {
                continue;
            }
        }
        terms.push(entry.clone());
    }
    Ok(HandlerOutput::ok(json!({
        "schema_version": catalogue.get("schema_version"),
        "terms": terms,
    })))
}

/// Read one glossary term.
///
/// `data.glossary_get`.
#[crate::action(
    name = "data.glossary_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_glossary_get(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: GlossaryGetIn,
) -> Result<HandlerOutput<Value>, ActionError> {
    let catalogue = catalogue()?;
    match glossary_terms(catalogue)
        .iter()
        .find(|entry| entry.get("term").and_then(Value::as_str) == Some(input.term.as_str()))
    {
        Some(entry) => Ok(HandlerOutput::ok(entry.clone())),
        None => Err(ActionError::resource_not_found(&format!(
            "glossary term {:?}",
            input.term
        ))),
    }
}
