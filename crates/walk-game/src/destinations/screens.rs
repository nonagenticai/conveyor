//! The screen catalog (P6, F-UI5): every census route as a data-driven game screen.
//!
//! `data/screens.json` is the port of the JS client's 49 destinations
//! (`apps/walk/src/destinations/**`) into the game's screen model: a title and lede, the
//! read blocks the destination shows (action, input, columns), the primary write it owns,
//! and the floor the destination lives on (SPEC §4.1). The renderer (`screen`) is generic
//! over this data, so a screen is a data row, not a bespoke layout.
//!
//! Inputs carry two placeholders:
//! - `$name` — the path parameter `name` (`/runs/:run_id` → `$run_id`).
//! - `@<index>:<pointer>` — a JSON pointer into an earlier read's output, so a detail read
//!   can be keyed by the record the list above it selected.
//!
//! Everything here is native and tested: the catalog parses without the renderer, the path
//! matcher resolves literal and parameterised routes, and the input resolver is a pure
//! function. The wasm-only half is `screen` (the panel) and `state` (the async flows).

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

/// One table column: the header and the row property it reads (a dotted path).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Column {
    /// The header label.
    pub label: String,
    /// The row property (`metadata.name` walks nested objects).
    pub key: String,
}

/// One read block: an action (or a literal GET), its input and the table it feeds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ReadSpec {
    /// The action name (must exist in the frozen census), or empty for a `get` read.
    #[serde(default)]
    pub action: String,
    /// A literal `GET` path where the app contract has one (`/api/boards/$board_id`); the
    /// `$name` placeholders resolve from the path parameters.
    #[serde(default)]
    pub get: Option<String>,
    /// The input object; `{}` and placeholders are resolved before the call.
    #[serde(default)]
    pub input: Value,
    /// The block heading (empty for a single unnamed block).
    #[serde(default)]
    pub title: String,
    /// The table's columns (empty renders a JSON line instead of a table).
    #[serde(default)]
    pub columns: Vec<Column>,
}

impl ReadSpec {
    /// Whether the read is an action invocation (as opposed to a literal GET).
    pub fn is_action(&self) -> bool {
        !self.action.is_empty()
    }
}

/// Substitutes `$name` placeholders in a literal GET path; `None` when one is unresolvable.
pub fn resolve_path(path: &str, params: &BTreeMap<String, String>) -> Option<String> {
    let mut out = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(index) = rest.find('$') {
        out.push_str(&rest[..index]);
        let tail = &rest[index + 1..];
        let end = tail
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        out.push_str(params.get(name)?);
        rest = &tail[end..];
    }
    out.push_str(rest);
    Some(out)
}

/// The destination's primary write.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WriteSpec {
    /// The action name.
    pub action: String,
    /// The button's label.
    pub label: String,
    /// Whether the action carries an approval id (the confirmation gate).
    #[serde(default)]
    pub destructive: bool,
    /// The SSE topic template a successful write subscribes to; `$id` is the output's `id`.
    /// Default: `governed_asset:$id`.
    #[serde(default)]
    pub subscribe: Option<String>,
}

/// One destination screen.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScreenSpec {
    /// The census path (`/design/models/:model_id`).
    pub path: String,
    /// The screen's title.
    pub title: String,
    /// The one-sentence lede (may be empty).
    #[serde(default)]
    pub lede: String,
    /// The floor the destination lives on (SPEC §4.1; 0 = Strategic 2).
    #[serde(default)]
    pub level: Option<u32>,
    /// The read blocks, in display order.
    #[serde(default)]
    pub reads: Vec<ReadSpec>,
    /// The primary write, when the destination owns one.
    #[serde(default)]
    pub write: Option<WriteSpec>,
    /// A screen whose section is transported elsewhere (the honest gate); rendered when the
    /// screen has no reads.
    #[serde(default)]
    pub note: Option<String>,
    /// The generic action console: every manifest action, describable and invocable.
    #[serde(default)]
    pub console: bool,
}

#[derive(Deserialize)]
struct Document {
    #[allow(dead_code)]
    schema: u32,
    #[allow(dead_code)]
    source: String,
    screens: Vec<ScreenSpec>,
}

/// The committed catalog, parsed. A malformed file yields no screens, never a panic.
pub fn load() -> Vec<ScreenSpec> {
    parse(include_str!("../../data/screens.json"))
}

/// Parses a catalog document.
pub fn parse(text: &str) -> Vec<ScreenSpec> {
    serde_json::from_str::<Document>(text)
        .map(|document| document.screens)
        .unwrap_or_default()
}

/// The screen an instance path names, with its path parameters.
///
/// A literal segment must match; a `:name` segment captures one segment. An instance with the
/// wrong segment count is not a match. Literal rows win over parameterised ones when both
/// match (`/evals/benchmarks` before `/evals/:eval_id`), so the catalog's order is irrelevant.
pub fn match_path<'a>(
    screens: &'a [ScreenSpec],
    instance: &str,
) -> Option<(&'a ScreenSpec, BTreeMap<String, String>)> {
    let parts: Vec<&str> = instance.trim_matches('/').split('/').collect();
    let mut best: Option<(&ScreenSpec, BTreeMap<String, String>)> = None;
    let mut best_literals = 0;
    for screen in screens {
        let pattern: Vec<&str> = screen.path.trim_matches('/').split('/').collect();
        if pattern.len() != parts.len() {
            continue;
        }
        let mut params = BTreeMap::new();
        let mut literals = 0;
        let mut matched = true;
        for (pattern_segment, part) in pattern.iter().zip(parts.iter()) {
            if let Some(name) = pattern_segment.strip_prefix(':') {
                if part.is_empty() {
                    matched = false;
                    break;
                }
                params.insert(name.to_string(), (*part).to_string());
            } else if pattern_segment == part {
                literals += 1;
            } else {
                matched = false;
                break;
            }
        }
        if matched && (best.is_none() || literals > best_literals) {
            best = Some((screen, params));
            best_literals = literals;
        }
    }
    best
}

/// Resolves a read input: substitutes `$param` strings and `@<index>:<pointer>` against the
/// outputs already fetched. An unresolvable pointer yields `None` — the read is skipped, never
/// invoked with a fabricated input.
pub fn resolve_input(
    input: &Value,
    params: &BTreeMap<String, String>,
    outputs: &[Option<&Value>],
) -> Option<Value> {
    match input {
        Value::String(text) => {
            if let Some(name) = text.strip_prefix('$') {
                params.get(name).map(|value| Value::String(value.clone()))
            } else if let Some(rest) = text.strip_prefix('@') {
                let (index, pointer) = rest.split_once(':')?;
                let index: usize = index.parse().ok()?;
                let root = outputs.get(index)?.as_ref()?;
                root.pointer(pointer).cloned()
            } else {
                Some(Value::String(text.clone()))
            }
        }
        Value::Array(items) => {
            let mut resolved = Vec::with_capacity(items.len());
            for item in items {
                resolved.push(resolve_input(item, params, outputs)?);
            }
            Some(Value::Array(resolved))
        }
        Value::Object(map) => {
            let mut resolved = serde_json::Map::with_capacity(map.len());
            for (key, value) in map {
                resolved.insert(key.clone(), resolve_input(value, params, outputs)?);
            }
            Some(Value::Object(resolved))
        }
        other => Some(other.clone()),
    }
}

/// The rows an action output renders: `items` when present, an array as-is, a single object as
/// one row. A scalar has no rows.
pub fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(array) = value.as_array() {
        return array.iter().collect();
    }
    if value.is_object() {
        return vec![value];
    }
    Vec::new()
}

/// One cell's text from a row: a dotted path, values rendered plainly, objects as compact
/// JSON. Missing values read as an em dash — the JS tables' own "no value" glyph.
pub fn cell(row: &Value, key: &str) -> String {
    let mut current = row;
    for segment in key.split('.').filter(|segment| !segment.is_empty()) {
        let Some(next) = current.get(segment) else {
            return "—".to_string();
        };
        current = next;
    }
    match current {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Null => "—".to_string(),
        Value::Array(_) | Value::Object(_) => {
            let text = current.to_string();
            if text.chars().count() > 80 {
                format!("{}…", text.chars().take(79).collect::<String>())
            } else {
                text
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_catalog_carries_every_census_route_once() {
        let screens = load();
        assert_eq!(screens.len(), 59, "one screen per census route");
        let mut paths: Vec<&str> = screens.iter().map(|screen| screen.path.as_str()).collect();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), 59, "every path appears once");
    }

    #[test]
    fn every_screen_is_renderable() {
        for screen in load() {
            assert!(!screen.title.is_empty(), "{}: no title", screen.path);
            assert!(screen.level.is_some(), "{}: no level", screen.path);
            for read in &screen.reads {
                assert!(
                    read.is_action() != read.get.is_some(),
                    "{}: a read is exactly one of action/get",
                    screen.path
                );
                if let Some(get) = &read.get {
                    assert!(
                        get.starts_with("/api/"),
                        "{}: {get} is not an api path",
                        screen.path
                    );
                }
                for column in &read.columns {
                    assert!(
                        !column.key.is_empty(),
                        "{}: a column has no key",
                        screen.path
                    );
                }
            }
            if let Some(write) = &screen.write {
                assert!(!write.action.is_empty(), "{}: empty write", screen.path);
                assert!(
                    !write.label.is_empty(),
                    "{}: write has no label",
                    screen.path
                );
            }
        }
    }

    #[test]
    fn the_parameterised_routes_resolve_and_literal_rows_win() {
        let screens = load();
        let (screen, params) = match_path(&screens, "/runs/abc-123").unwrap();
        assert_eq!(screen.path, "/runs/:run_id");
        assert_eq!(params.get("run_id").map(String::as_str), Some("abc-123"));
        // A literal route beats the sibling parameter row.
        let (screen, params) = match_path(&screens, "/evals/benchmarks").unwrap();
        assert_eq!(screen.path, "/evals/benchmarks");
        assert!(params.is_empty());
        // The parent route still matches its own path.
        assert_eq!(match_path(&screens, "/runs").unwrap().0.path, "/runs");
        assert!(match_path(&screens, "/no-such-route").is_none());
        assert!(match_path(&screens, "/").is_some());
    }

    #[test]
    fn the_input_placeholders_resolve() {
        let params: BTreeMap<String, String> = [
            ("id".to_string(), "run-9".to_string()),
            ("board_id".to_string(), "b-1".to_string()),
        ]
        .into_iter()
        .collect();
        let first = json!({ "items": [{ "id": "model-1" }] });
        let outputs = vec![Some(&first)];
        assert_eq!(
            resolve_input(
                &json!({ "id": "$id", "page": { "limit": 50 } }),
                &params,
                &outputs
            ),
            Some(json!({ "id": "run-9", "page": { "limit": 50 } }))
        );
        assert_eq!(
            resolve_input(&json!({ "model_id": "@0:/items/0/id" }), &params, &outputs),
            Some(json!({ "model_id": "model-1" }))
        );
        // An unresolved pointer refuses the whole input: the read is skipped.
        assert_eq!(
            resolve_input(&json!({ "model_id": "@1:/items/0/id" }), &params, &outputs),
            None
        );
        assert_eq!(
            resolve_input(&json!({ "id": "$missing" }), &params, &outputs),
            None
        );
        assert_eq!(
            resolve_path("/api/boards/$board_id/cards", &params),
            Some("/api/boards/b-1/cards".to_string())
        );
        assert_eq!(
            resolve_path("/api/boards/$board_id", &params),
            Some("/api/boards/b-1".to_string())
        );
        assert_eq!(resolve_path("/api/boards/$other", &params), None);
    }

    #[test]
    fn rows_and_cells_follow_the_js_tables() {
        let page = json!({ "items": [{ "metadata": { "name": "pod-1" }, "n": 3 }], "total": 1 });
        let listed = rows(&page);
        assert_eq!(listed.len(), 1);
        assert_eq!(cell(listed[0], "metadata.name"), "pod-1");
        assert_eq!(cell(listed[0], "n"), "3");
        assert_eq!(cell(listed[0], "absent"), "—");
        assert_eq!(rows(&json!({ "id": "x" })).len(), 1);
        assert_eq!(rows(&json!(["a", "b"])).len(), 2);
        assert!(rows(&json!("scalar")).is_empty());
    }
}
