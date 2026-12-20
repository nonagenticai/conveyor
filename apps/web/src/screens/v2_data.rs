//! Shared readers for the V2 destination screens.
//!
//! An action output is either a bare array or a `{items: [...]}` page. The screens read both
//! through one pair of helpers, so a list and a page cannot drift into two renderers.

use serde_json::Value;

use crate::api::{ApiError, Client, InvokeOptions};

/// The rows of an action output: `{items: [...]}` (a page) or a bare array.
pub fn rows(value: &Value) -> Vec<Value> {
    value
        .get("items")
        .and_then(Value::as_array)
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
/// [`read_rows`]. The cursor travels as the flattened `cursor` input field (`PageIn`).
pub async fn read_all_rows(
    client: &Client,
    name: &str,
    input: Value,
) -> Result<Vec<Value>, ApiError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut body = input;
    for _ in 0..READ_ALL_MAX_PAGES {
        match cursor.as_deref() {
            Some(cursor) if !cursor.is_empty() => {
                body["cursor"] = Value::String(cursor.to_owned());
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
        all.extend(rows(&invocation.output));
        cursor = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}
