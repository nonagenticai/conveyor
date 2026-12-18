#![forbid(unsafe_code)]
//! Pure A2UI `@path` binding and data-model helpers over `serde_json::Value`.
//!
//! A2UI values bind to the surface data model through `{"@path": "/json/pointer"}`. The
//! resolution rules mirror the emitter/validator (`crates/actions/src/surface/validate.rs`):
//! pointers start with `/`, `/` names the whole data model, `~1` unescapes to `/` and `~0` to
//! `~`, objects are keyed by the token and arrays by a numeric index. Inputs write their bound
//! value back through [`set_path`]; a Button's `context` resolves its `@path` bindings against
//! the **current** data model at click time.
//!
//! No DOM, no Leptos: this module compiles on the host target and is unit-tested without a
//! browser (`cargo test -p conveyor-web --lib`). To apply a server `updateDataModel` envelope to
//! the renderer's reactive data model:
//!
//! ```ignore
//! data_model.update(|model| {
//!     let _ = bind::apply_data_model_patch(&envelope, &surface_id, model);
//! });
//! ```
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::fmt;

use serde_json::{Map, Value};

/// Why a JSON-pointer write or data-model patch could not be applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindError {
    /// The pointer is not rooted at `/` or is otherwise malformed.
    InvalidPointer(String),
    /// An array path segment is not a non-negative integer index.
    InvalidIndex(String),
    /// An array path segment addresses a slot beyond the end of the array.
    OutOfBounds(String),
    /// A path segment tried to descend into a scalar value.
    NotAContainer(String),
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPointer(pointer) => write!(f, "invalid data path {pointer:?}"),
            Self::InvalidIndex(token) => write!(f, "invalid array index {token:?}"),
            Self::OutOfBounds(pointer) => write!(f, "data path {pointer:?} is out of bounds"),
            Self::NotAContainer(token) => {
                write!(f, "data path segment {token:?} is not a container")
            }
        }
    }
}

impl std::error::Error for BindError {}

/// The A2UI path of a `{"@path": "/..."}` binding, or `None` for a literal or malformed value.
///
/// A binding must be an object carrying exactly the single `@path` key whose value is a string
/// (the validator rejects any other shape).
pub fn binding_path(value: &Value) -> Option<&str> {
    let map = value.as_object()?;
    if map.len() != 1 {
        return None;
    }
    map.get("@path")?.as_str()
}

/// Whether `value` is a well-formed `{"@path": "/..."}` binding.
pub fn is_binding(value: &Value) -> bool {
    binding_path(value).is_some()
}

/// Escape one RFC 6901 path token: `~` becomes `~0`, then `/` becomes `~1`.
pub fn escape_token(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

/// Unescape one RFC 6901 path token: `~1` becomes `/`, then `~0` becomes `~`.
pub fn unescape_token(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

/// Split a JSON pointer into unescaped tokens.
///
/// `"/"` is the A2UI whole-data-model pointer and yields an empty token list. A pointer that
/// does not begin with `/` is malformed (`None`).
pub fn pointer_tokens(pointer: &str) -> Option<Vec<String>> {
    let rest = pointer.strip_prefix('/')?;
    if rest.is_empty() {
        return Some(Vec::new());
    }
    Some(rest.split('/').map(unescape_token).collect())
}

/// Resolve a JSON pointer against a data model (read-only).
///
/// `"/"` resolves to the whole data model, matching the validator and the reference renderers.
pub fn resolve_path<'a>(data_model: &'a Value, pointer: &str) -> Option<&'a Value> {
    if pointer == "/" {
        return Some(data_model);
    }
    let tokens = pointer_tokens(pointer)?;
    let mut current = data_model;
    for token in tokens {
        current = match current {
            Value::Object(map) => map.get(token.as_str())?,
            Value::Array(items) => {
                if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                let index: usize = token.parse().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }
    Some(current)
}

/// Resolve one A2UI value against the data model.
///
/// A `{"@path": "/..."}` binding resolves to the value at that pointer (`None` when the path is
/// absent or malformed); any plain value is returned as itself.
pub fn resolve_value<'a>(value: &'a Value, data_model: &'a Value) -> Option<&'a Value> {
    match binding_path(value) {
        Some(pointer) => resolve_path(data_model, pointer),
        None => Some(value),
    }
}

/// Render a JSON scalar as text: strings as-is, numbers/bools by their JSON spelling, anything
/// else (null, arrays, objects) as the empty string.
pub fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

/// Interpret a JSON value as a boolean (`true` or the string `"true"`), as the reference
/// CheckBox renderer does.
pub fn value_to_bool(value: &Value) -> bool {
    match value {
        Value::Bool(flag) => *flag,
        Value::String(text) => text == "true",
        _ => false,
    }
}

/// Interpret a JSON value as a number (booleans are not numbers).
///
/// This is deliberately strict: numeric `TextField` inputs write JSON numbers through
/// `catalog::parse_numeric_input`, so a numeric string in the data model is a type mismatch,
/// not a number. Accepting one here would let a `Slider` bound to the same path silently read
/// a string the renderer never writes.
pub fn value_to_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
}

/// Interpret a JSON value as a list of selected option values.
pub fn value_to_string_list(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items
            .iter()
            .filter(|item| matches!(item, Value::String(_) | Value::Number(_) | Value::Bool(_)))
            .map(value_to_string)
            .collect(),
        _ => Vec::new(),
    }
}

/// Resolve a value bound to `@path` (or a literal) and return it as display text.
pub fn resolve_string(value: &Value, data_model: &Value) -> String {
    resolve_value(value, data_model)
        .map(value_to_string)
        .unwrap_or_default()
}

/// Resolve a value bound to `@path` (or a literal) as a boolean.
pub fn resolve_bool(value: &Value, data_model: &Value) -> bool {
    resolve_value(value, data_model)
        .map(value_to_bool)
        .unwrap_or(false)
}

/// Resolve a value bound to `@path` (or a literal) as a number.
pub fn resolve_number(value: &Value, data_model: &Value) -> Option<f64> {
    resolve_value(value, data_model).and_then(value_to_number)
}

/// Resolve a value bound to `@path` (or a literal) as a list of selected option values.
pub fn resolve_string_list(value: &Value, data_model: &Value) -> Vec<String> {
    resolve_value(value, data_model)
        .map(value_to_string_list)
        .unwrap_or_default()
}

/// Recursively resolve every `@path` binding inside a JSON value against the data model.
///
/// Arrays resolve element-wise and objects resolve member-wise. An unresolved binding becomes
/// JSON `null`. A binding is an object carrying only `@path`; an object with extra keys is
/// treated as a plain container (the validator rejects such a binding at emit time).
pub fn resolve_owned(value: &Value, data_model: &Value) -> Value {
    match value {
        Value::Object(map) => {
            if let Some(pointer) = binding_path(value) {
                return resolve_path(data_model, pointer)
                    .cloned()
                    .unwrap_or(Value::Null);
            }
            let mut resolved = Map::with_capacity(map.len());
            for (key, item) in map {
                resolved.insert(key.clone(), resolve_owned(item, data_model));
            }
            Value::Object(resolved)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| resolve_owned(item, data_model))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Resolve a Button's `action.event.context` object against the **current** data model.
///
/// Every `@path` binding in the context (including nested objects and arrays) is resolved
/// against `data_model` at click time, so a value typed into a bound field after render is seen
/// by the action.
pub fn resolve_context(context: &Value, data_model: &Value) -> Value {
    resolve_owned(context, data_model)
}

fn array_index(token: &str) -> Result<usize, BindError> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(BindError::InvalidIndex(token.to_owned()));
    }
    token
        .parse::<usize>()
        .map_err(|_| BindError::InvalidIndex(token.to_owned()))
}

fn descend_or_insert<'a>(current: &'a mut Value, token: &str) -> Result<&'a mut Value, BindError> {
    match current {
        Value::Object(map) => {
            let entry = map
                .entry(token.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            if !entry.is_object() && !entry.is_array() {
                *entry = Value::Object(Map::new());
            }
            Ok(entry)
        }
        Value::Array(items) => {
            let index = array_index(token)?;
            if index < items.len() {
                if !items[index].is_object() && !items[index].is_array() {
                    items[index] = Value::Object(Map::new());
                }
                Ok(&mut items[index])
            } else if index == items.len() {
                items.push(Value::Object(Map::new()));
                items
                    .last_mut()
                    .ok_or_else(|| BindError::OutOfBounds(token.to_owned()))
            } else {
                Err(BindError::OutOfBounds(token.to_owned()))
            }
        }
        _ => Err(BindError::NotAContainer(token.to_owned())),
    }
}

/// Write `value` at a JSON pointer in the data model (RFC 6901, arrays by numeric index).
///
/// * `"/"` replaces the whole data model.
/// * Objects gain missing keys as nested objects; arrays accept an existing index, or append
///   when the index equals the current length. A gap beyond the end is [`BindError::OutOfBounds`].
/// * Escaping: tokens are unescaped (`~1` → `/`, `~0` → `~`) before use.
pub fn set_path(data_model: &mut Value, pointer: &str, value: Value) -> Result<(), BindError> {
    if pointer == "/" {
        *data_model = value;
        return Ok(());
    }
    let tokens =
        pointer_tokens(pointer).ok_or_else(|| BindError::InvalidPointer(pointer.to_owned()))?;
    if tokens.is_empty() {
        *data_model = value;
        return Ok(());
    }
    if !data_model.is_object() && !data_model.is_array() {
        *data_model = Value::Object(Map::new());
    }
    let (last, parents) = tokens
        .split_last()
        .ok_or_else(|| BindError::InvalidPointer(pointer.to_owned()))?;
    let mut current = data_model;
    for token in parents {
        current = descend_or_insert(current, token)?;
    }
    match current {
        Value::Object(map) => {
            map.insert(last.clone(), value);
            Ok(())
        }
        Value::Array(items) => {
            let index = array_index(last)?;
            if index < items.len() {
                items[index] = value;
                Ok(())
            } else if index == items.len() {
                items.push(value);
                Ok(())
            } else {
                Err(BindError::OutOfBounds(pointer.to_owned()))
            }
        }
        _ => Err(BindError::NotAContainer(last.clone())),
    }
}

/// A parsed `updateDataModel` patch.
#[derive(Clone, Debug, PartialEq)]
pub struct DataModelUpdate {
    /// The surface the update targets, when the envelope names one.
    pub surface_id: Option<String>,
    /// The JSON pointer to write (`"/"` when the envelope omits `path`).
    pub path: String,
    /// The value written at `path`.
    pub value: Value,
}

/// Parse an A2UI `updateDataModel` envelope (or a bare `updateDataModel` body).
///
/// Accepts the upstream `{version, updateDataModel: {surfaceId, path?, value}}` shape and the
/// shared-contract alias `{surfaceId, dataModel}` the validator accepts; an omitted `path`
/// means the whole data model (`"/"`). Returns `Ok(None)` when `envelope` is not an
/// `updateDataModel` carrying a value, and [`BindError::InvalidPointer`] for a malformed path.
pub fn parse_data_model_update(envelope: &Value) -> Result<Option<DataModelUpdate>, BindError> {
    let Some(object) = envelope.as_object() else {
        return Ok(None);
    };
    let body = match object.get("updateDataModel") {
        Some(Value::Object(body)) => body,
        Some(_) => return Ok(None),
        None => {
            let looks_like_body = object.contains_key("surfaceId")
                || object.contains_key("value")
                || object.contains_key("dataModel");
            if !looks_like_body {
                return Ok(None);
            }
            object
        }
    };
    let path = match body.get("path") {
        Some(Value::String(path)) => {
            if !path.starts_with('/') {
                return Err(BindError::InvalidPointer(path.clone()));
            }
            path.clone()
        }
        Some(other) => return Err(BindError::InvalidPointer(other.to_string())),
        None => "/".to_owned(),
    };
    let value = match body.get("value") {
        Some(value) => value.clone(),
        None => match body.get("dataModel") {
            Some(value) => value.clone(),
            None => return Ok(None),
        },
    };
    let surface_id = body
        .get("surfaceId")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(Some(DataModelUpdate {
        surface_id,
        path,
        value,
    }))
}

/// Apply a parsed `updateDataModel` patch to a data model.
pub fn apply_data_model_update(
    data_model: &mut Value,
    update: &DataModelUpdate,
) -> Result<(), BindError> {
    set_path(data_model, &update.path, update.value.clone())
}

/// Apply an `updateDataModel` envelope to the data model signal's value.
///
/// Returns `Ok(true)` when the envelope applied, `Ok(false)` when it is not an
/// `updateDataModel` or names a different surface, and [`BindError`] when the pointer is
/// malformed or out of bounds.
pub fn apply_data_model_patch(
    envelope: &Value,
    expected_surface_id: &str,
    data_model: &mut Value,
) -> Result<bool, BindError> {
    let Some(update) = parse_data_model_update(envelope)? else {
        return Ok(false);
    };
    if let Some(surface_id) = &update.surface_id
        && surface_id.as_str() != expected_surface_id
    {
        return Ok(false);
    }
    apply_data_model_update(data_model, &update)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn resolves_nested_objects_arrays_and_escaped_tokens() {
        let model = json!({
            "objective": "Ship it",
            "nested": {"deep": {"value": 42}},
            "items": [{"name": "one"}, {"name": "two"}],
            "a/b": "slash",
            "m~n": "tilde",
        });
        assert_eq!(resolve_path(&model, "/objective"), Some(&json!("Ship it")));
        assert_eq!(resolve_path(&model, "/nested/deep/value"), Some(&json!(42)));
        assert_eq!(resolve_path(&model, "/items/1/name"), Some(&json!("two")));
        assert_eq!(resolve_path(&model, "/a~1b"), Some(&json!("slash")));
        assert_eq!(resolve_path(&model, "/m~0n"), Some(&json!("tilde")));
        assert_eq!(resolve_path(&model, "/"), Some(&model));
        assert_eq!(resolve_path(&model, "/missing"), None);
        assert_eq!(resolve_path(&model, "/items/9"), None);
        assert_eq!(resolve_path(&model, "/items/x"), None);
        assert_eq!(resolve_path(&model, "no-leading-slash"), None);
        assert_eq!(resolve_path(&model, "/objective/deeper"), None);
    }

    #[test]
    fn escapes_and_unescapes_rfc6901_tokens() {
        assert_eq!(escape_token("a/b~c"), "a~1b~0c");
        assert_eq!(unescape_token("a~1b~0c"), "a/b~c");
        assert_eq!(
            pointer_tokens("/a~1b/c"),
            Some(vec!["a/b".to_owned(), "c".to_owned()])
        );
        assert_eq!(pointer_tokens("/"), Some(Vec::new()));
        assert_eq!(pointer_tokens("relative"), None);
    }

    #[test]
    fn binding_path_requires_the_exact_single_key_shape() {
        assert_eq!(binding_path(&json!({"@path": "/x"})), Some("/x"));
        assert_eq!(binding_path(&json!({"@path": "/x", "extra": 1})), None);
        assert_eq!(binding_path(&json!({"@path": 5})), None);
        assert_eq!(binding_path(&json!("literal")), None);
        assert!(is_binding(&json!({"@path": "/x"})));
        assert!(!is_binding(&json!("literal")));
    }

    #[test]
    fn resolve_value_handles_bindings_literals_and_missing_paths() {
        let model = json!({"x": "bound"});
        assert_eq!(
            resolve_value(&json!({"@path": "/x"}), &model),
            Some(&json!("bound"))
        );
        assert_eq!(resolve_value(&json!({"@path": "/nope"}), &model), None);
        assert_eq!(
            resolve_value(&json!("literal"), &model),
            Some(&json!("literal"))
        );
    }

    #[test]
    fn scalar_conversions_match_the_renderer_contract() {
        assert_eq!(value_to_string(&json!("text")), "text");
        assert_eq!(value_to_string(&json!(3)), "3");
        assert_eq!(value_to_string(&json!(true)), "true");
        assert_eq!(value_to_string(&json!(null)), "");
        assert_eq!(value_to_string(&json!({})), "");
        assert!(value_to_bool(&json!(true)));
        assert!(value_to_bool(&json!("true")));
        assert!(!value_to_bool(&json!(false)));
        assert!(!value_to_bool(&json!("false")));
        assert_eq!(value_to_number(&json!(1.5)), Some(1.5));
        assert_eq!(value_to_number(&json!(true)), None);
        assert_eq!(value_to_number(&json!("2")), None);
        assert_eq!(
            value_to_string_list(&json!(["a", 2, true, null, {"x": 1}])),
            vec!["a".to_owned(), "2".to_owned(), "true".to_owned()]
        );
        assert_eq!(
            value_to_string_list(&json!("not-a-list")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn resolve_helpers_follow_bindings_or_literals() {
        let model = json!({
            "name": "Ada",
            "agree": true,
            "amount": 7.5,
            "choice": ["m"],
        });
        assert_eq!(resolve_string(&json!({"@path": "/name"}), &model), "Ada");
        assert_eq!(resolve_string(&json!("literal"), &model), "literal");
        assert_eq!(resolve_string(&json!({"@path": "/missing"}), &model), "");
        assert!(resolve_bool(&json!({"@path": "/agree"}), &model));
        assert!(!resolve_bool(&json!({"@path": "/missing"}), &model));
        assert_eq!(
            resolve_number(&json!({"@path": "/amount"}), &model),
            Some(7.5)
        );
        assert_eq!(resolve_number(&json!({"@path": "/missing"}), &model), None);
        assert_eq!(
            resolve_string_list(&json!({"@path": "/choice"}), &model),
            vec!["m".to_owned()]
        );
        assert_eq!(
            resolve_string_list(&json!(["a", "b"]), &model),
            vec!["a".to_owned(), "b".to_owned()]
        );
    }

    #[test]
    fn resolve_context_resolves_bindings_at_click_time() {
        let context = json!({
            "objective": {"@path": "/objective"},
            "nested": {"answer": {"@path": "/answer"}},
            "list": [{"@path": "/n"}],
            "literal": "fixed",
            "missing": {"@path": "/absent"},
        });
        let first = json!({"objective": "first", "answer": "a1", "n": 1});
        let resolved = resolve_context(&context, &first);
        assert_eq!(
            resolved,
            json!({
                "objective": "first",
                "nested": {"answer": "a1"},
                "list": [1],
                "literal": "fixed",
                "missing": null,
            })
        );
        let second = json!({"objective": "edited", "answer": "a2", "n": 2});
        assert_eq!(
            resolve_context(&context, &second)["objective"],
            json!("edited")
        );
    }

    #[test]
    fn set_path_writes_objects_new_parents_and_escaped_keys() {
        let mut model = json!({"objective": "", "nested": {}});
        set_path(&mut model, "/objective", json!("Ship it")).unwrap();
        assert_eq!(model["objective"], json!("Ship it"));
        set_path(&mut model, "/nested/deep/value", json!(5)).unwrap();
        assert_eq!(model["nested"]["deep"]["value"], json!(5));
        set_path(&mut model, "/new/parent", json!(true)).unwrap();
        assert_eq!(model["new"]["parent"], json!(true));
        set_path(&mut model, "/a~1b", json!("slash")).unwrap();
        assert_eq!(model["a/b"], json!("slash"));
        set_path(&mut model, "/m~0n", json!("tilde")).unwrap();
        assert_eq!(model["m~n"], json!("tilde"));
        assert_eq!(
            set_path(&mut model, "bad", json!(1)),
            Err(BindError::InvalidPointer("bad".to_owned()))
        );
    }

    #[test]
    fn set_path_writes_arrays_by_numeric_index() {
        let mut model = json!({"outputs": [{"selected": false}, {"selected": true}]});
        set_path(&mut model, "/outputs/1/selected", json!(false)).unwrap();
        assert_eq!(model["outputs"][1]["selected"], json!(false));
        set_path(&mut model, "/outputs/2", json!({"selected": true})).unwrap();
        assert_eq!(model["outputs"].as_array().unwrap().len(), 3);
        assert_eq!(model["outputs"][2]["selected"], json!(true));
        assert_eq!(
            set_path(&mut model, "/outputs/9", json!({})),
            Err(BindError::OutOfBounds("/outputs/9".to_owned()))
        );
        assert_eq!(
            set_path(&mut model, "/outputs/x", json!({})),
            Err(BindError::InvalidIndex("x".to_owned()))
        );
    }

    #[test]
    fn set_path_root_replaces_the_whole_model() {
        let mut model = json!({"a": 1});
        set_path(&mut model, "/", json!({"b": 2})).unwrap();
        assert_eq!(model, json!({"b": 2}));
    }

    #[test]
    fn parses_upstream_and_alias_update_data_model_shapes() {
        let upstream = json!({
            "version": "1.0",
            "updateDataModel": {"surfaceId": "s-1", "path": "/objective", "value": "Ship"},
        });
        let update = parse_data_model_update(&upstream).unwrap().unwrap();
        assert_eq!(update.surface_id.as_deref(), Some("s-1"));
        assert_eq!(update.path, "/objective");
        assert_eq!(update.value, json!("Ship"));

        let root_default = json!({
            "version": "1.0",
            "updateDataModel": {"surfaceId": "s-1", "value": {"a": 1}},
        });
        let update = parse_data_model_update(&root_default).unwrap().unwrap();
        assert_eq!(update.path, "/");

        let alias = json!({
            "version": "1.0",
            "updateDataModel": {"surfaceId": "s-1", "dataModel": {"whole": true}},
        });
        let update = parse_data_model_update(&alias).unwrap().unwrap();
        assert_eq!(update.path, "/");
        assert_eq!(update.value, json!({"whole": true}));

        let bare = json!({"surfaceId": "s-1", "path": "/x", "value": 1});
        let update = parse_data_model_update(&bare).unwrap().unwrap();
        assert_eq!(update.path, "/x");

        assert_eq!(
            parse_data_model_update(&json!({"version": "1.0"})).unwrap(),
            None
        );
        assert_eq!(
            parse_data_model_update(&json!({
                "version": "1.0",
                "updateDataModel": {"surfaceId": "s-1", "path": "bad", "value": 1},
            })),
            Err(BindError::InvalidPointer("bad".to_owned()))
        );
    }

    #[test]
    fn applies_data_model_patches_for_the_matching_surface_only() {
        let mut model = json!({"objective": "", "nested": {"count": 0}});
        let patch = json!({
            "version": "1.0",
            "updateDataModel": {"surfaceId": "s-1", "path": "/objective", "value": "Ship"},
        });
        assert_eq!(apply_data_model_patch(&patch, "s-1", &mut model), Ok(true));
        assert_eq!(model["objective"], json!("Ship"));

        let other = json!({
            "version": "1.0",
            "updateDataModel": {"surfaceId": "s-2", "path": "/objective", "value": "Ignored"},
        });
        assert_eq!(apply_data_model_patch(&other, "s-1", &mut model), Ok(false));
        assert_eq!(model["objective"], json!("Ship"));

        let alias = json!({
            "version": "1.0",
            "updateDataModel": {"surfaceId": "s-1", "dataModel": {"fresh": true}},
        });
        assert_eq!(apply_data_model_patch(&alias, "s-1", &mut model), Ok(true));
        assert_eq!(model, json!({"fresh": true}));

        let create = json!({"version": "1.0", "createSurface": {"surfaceId": "s-1"}});
        assert_eq!(
            apply_data_model_patch(&create, "s-1", &mut model),
            Ok(false)
        );
    }
}
