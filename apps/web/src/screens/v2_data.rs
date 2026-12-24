//! Shared readers for the V2 destination screens.
//!
//! An action output is either a bare array or a `{items: [...]}` page. The screens read both
//! through one pair of helpers, so a list and a page cannot drift into two renderers.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::api::{ApiError, Client, InvokeOptions};

// ── the server-derived work.progress (SPEC_V2 §10.5.9) ───────────────────────────────────────

/// One level of the snapshot-derived `work.progress`: the server's exact integer counts. The
/// client renders them as returned; it never derives a completion count or a percentage.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct ProgressLevel {
    #[serde(default)]
    pub done: i64,
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub execution: ProgressExecution,
    #[serde(default)]
    pub scenarios: ProgressScenarios,
    #[serde(default)]
    pub specs: ProgressSpecs,
    #[serde(default)]
    pub unproven: i64,
    #[serde(default)]
    pub inconsistent: i64,
}

/// The run counts at a level: execution evidence, never completion.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct ProgressExecution {
    #[serde(default)]
    pub queued: i64,
    #[serde(default)]
    pub running: i64,
    #[serde(default)]
    pub succeeded: i64,
    #[serde(default)]
    pub failed: i64,
    #[serde(default)]
    pub cancelled: i64,
}

/// The §5.8 acceptance scenarios evidenced at a level.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct ProgressScenarios {
    #[serde(default)]
    pub evidenced: i64,
    #[serde(default)]
    pub total: i64,
}

/// The work packages carrying a valid §5.8 spec at a level.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct ProgressSpecs {
    #[serde(default)]
    pub authored: i64,
    #[serde(default)]
    pub total: i64,
}

/// The whole `work.progress` document: the portfolio entry and a map keyed by id per level.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct WorkProgress {
    #[serde(default)]
    pub portfolio: ProgressLevel,
    #[serde(default)]
    pub programme: HashMap<String, ProgressLevel>,
    #[serde(default)]
    pub tranche: HashMap<String, ProgressLevel>,
    #[serde(default)]
    pub project: HashMap<String, ProgressLevel>,
    #[serde(default)]
    pub card: HashMap<String, ProgressLevel>,
}

/// The one text a progress line renders: the server's exact integers and no percentage. A level
/// with no root work package says "no work packages", never 0% or 100%.
pub fn progress_text(level: &ProgressLevel) -> String {
    if level.state == "empty" || level.total == 0 {
        return "no work packages".to_owned();
    }
    format!(
        "{}/{} work packages · state {} · scenarios {}/{} · execution queued {} running {} succeeded {} failed {} cancelled {} · {} done_unproven · {} inconsistent · specs {}/{}",
        level.done,
        level.total,
        level.state,
        level.scenarios.evidenced,
        level.scenarios.total,
        level.execution.queued,
        level.execution.running,
        level.execution.succeeded,
        level.execution.failed,
        level.execution.cancelled,
        level.unproven,
        level.inconsistent,
        level.specs.authored,
        level.specs.total,
    )
}

/// The rows of an action output: `{items: [...]}` (a page), `{rows: [...]}` (a report envelope)
/// or a bare array.
pub fn rows(value: &Value) -> Vec<Value> {
    value
        .get("items")
        .and_then(Value::as_array)
        .or_else(|| value.get("rows").and_then(Value::as_array))
        .or_else(|| value.as_array())
        .cloned()
        .unwrap_or_default()
}

/// A string field, or `—` when absent or not a string.
pub fn text(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "—".to_owned())
}

/// An integer field, or 0 when absent or not an integer.
pub fn int(row: &Value, key: &str) -> i64 {
    row.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// The number of items in an array field.
pub fn count(row: &Value, key: &str) -> usize {
    row.get(key)
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0)
}

/// Invoke one read action and return its rows. The caller gates on `has_action` first.
pub async fn read_rows(client: &Client, name: &str, input: Value) -> Result<Vec<Value>, ApiError> {
    let invocation = client.invoke(name, input, InvokeOptions::default()).await?;
    Ok(rows(&invocation.output))
}

/// The most pages one screen follows before it stops; a full page is 200 rows.
const READ_ALL_MAX_PAGES: usize = 50;

/// Every page of one list action, following `next_cursor` so a screen never silently truncates
/// at the 200-row page ceiling (SPEC_V2 §10.5.5). A caller that wants a single page uses
/// [`read_rows`]. The cursor travels as the flattened `cursor` input field (`PageIn`). A
/// repeated cursor stops the walk instead of looping on a broken page envelope.
pub async fn read_all_rows(
    client: &Client,
    name: &str,
    input: Value,
) -> Result<Vec<Value>, ApiError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen = HashSet::new();
    let mut body = input;
    for _ in 0..READ_ALL_MAX_PAGES {
        match cursor.as_deref() {
            Some(next) if !next.is_empty() => {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                body["cursor"] = Value::String(next.to_owned());
            }
            _ => {
                if let Some(object) = body.as_object_mut() {
                    object.remove("cursor");
                }
            }
        }
        let invocation = client
            .invoke(name, body.clone(), InvokeOptions::default())
            .await?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        all.extend(rows(&invocation.output));
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}

/// Every page of a non-action GET list route whose envelope is `{items, next_cursor}` and
/// whose cursor query parameter is `cursor` (`/api/projects?limit=200`,
/// `/api/boards/{id}/cards?limit=200`). Same page bound and repeated-cursor guard as
/// [`read_all_rows`]; the path must already carry its query string.
pub async fn get_all_pages(client: &Client, path: &str) -> Result<Vec<Value>, ApiError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen = HashSet::new();
    for _ in 0..READ_ALL_MAX_PAGES {
        let url = match cursor.as_deref() {
            Some(next) if !next.is_empty() => {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                format!("{path}&cursor={next}")
            }
            _ => path.to_owned(),
        };
        let value = client.get(&url).await?;
        let next = value
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        all.extend(rows(&value));
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}

/// Every page of one list action, parsed into `T` row by row. Same bounded cursor walk and
/// repeated-cursor guard as [`read_all_rows`]; for screens whose typed row deserializer already
/// exists. Envelopes that do not carry `items` (or a bare array) are not handled — use
/// [`read_all_rows`] for those.
pub async fn read_all_items<T: serde::de::DeserializeOwned>(
    client: &Client,
    name: &str,
    input: Value,
) -> Result<Vec<T>, ApiError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen = HashSet::new();
    let mut body = input;
    for _ in 0..READ_ALL_MAX_PAGES {
        match cursor.as_deref() {
            Some(next) if !next.is_empty() => {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                body["cursor"] = Value::String(next.to_owned());
            }
            _ => {
                if let Some(object) = body.as_object_mut() {
                    object.remove("cursor");
                }
            }
        }
        let invocation = client
            .invoke(name, body.clone(), InvokeOptions::default())
            .await?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        for row in rows(&invocation.output) {
            all.push(
                serde_json::from_value(row)
                    .map_err(|error| ApiError::Network(format!("{name}: {error}")))?,
            );
        }
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}
