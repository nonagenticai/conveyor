//! The closed RFC 6902 subset the editor emits (§4.6), and the local mirror the UI applies
//! optimistically while the revision is in flight.
//!
//! Every edit is one operation on the timeline body's JSON path. The server re-validates the
//! resulting `studio.timeline/1` body before it writes, so the local apply exists only to keep
//! the panel responsive; a refusal is shown verbatim and the head is re-read.

use serde::Serialize;
use serde_json::Value;

/// One operation exactly as `studio.timeline_apply` accepts it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PatchOp {
    pub op: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl PatchOp {
    pub fn add(path: impl Into<String>, value: Value) -> Self {
        Self {
            op: "add".to_owned(),
            path: path.into(),
            value: Some(value),
            from: None,
        }
    }

    pub fn replace(path: impl Into<String>, value: Value) -> Self {
        Self {
            op: "replace".to_owned(),
            path: path.into(),
            value: Some(value),
            from: None,
        }
    }

    pub fn remove(path: impl Into<String>) -> Self {
        Self {
            op: "remove".to_owned(),
            path: path.into(),
            value: None,
            from: None,
        }
    }

    pub fn test(path: impl Into<String>, value: Value) -> Self {
        Self {
            op: "test".to_owned(),
            path: path.into(),
            value: Some(value),
            from: None,
        }
    }
}

fn tokens(path: &str) -> Vec<&str> {
    path.trim_start_matches('/')
        .split('/')
        .filter(|token| !token.is_empty())
        .collect()
}

/// The path's parent (`/tracks/0/clips/1/transform` → `/tracks/0/clips/1`).
pub fn parent_path(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    parts.pop()?;
    if parts.is_empty() {
        None
    } else {
        Some(format!("/{}", parts.join("/")))
    }
}

/// The value at a pointer, or `None` when a member is absent.
pub fn value_at<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = root;
    for token in tokens(path) {
        current = match current {
            Value::Object(map) => map.get(token)?,
            Value::Array(items) => items.get(token.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

fn add_tokens(current: &mut Value, tokens: &[&str], value: Value) -> bool {
    if tokens.is_empty() {
        *current = value;
        return true;
    }
    let token = tokens[0];
    match current {
        Value::Object(map) => {
            if tokens.len() == 1 {
                map.insert(token.to_owned(), value);
                true
            } else {
                map.get_mut(token)
                    .map(|child| add_tokens(child, &tokens[1..], value))
                    .unwrap_or(false)
            }
        }
        Value::Array(items) => {
            if tokens.len() == 1 {
                if token == "-" {
                    items.push(value);
                    true
                } else if let Ok(index) = token.parse::<usize>() {
                    if index <= items.len() {
                        items.insert(index, value);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else if let Ok(index) = token.parse::<usize>() {
                items
                    .get_mut(index)
                    .map(|child| add_tokens(child, &tokens[1..], value))
                    .unwrap_or(false)
            } else {
                false
            }
        }
        _ => false,
    }
}

fn set_tokens(current: &mut Value, tokens: &[&str], value: Value) -> bool {
    if tokens.is_empty() {
        *current = value;
        return true;
    }
    let token = tokens[0];
    match current {
        Value::Object(map) => {
            if tokens.len() == 1 {
                if map.contains_key(token) {
                    map.insert(token.to_owned(), value);
                    true
                } else {
                    false
                }
            } else {
                map.get_mut(token)
                    .map(|child| set_tokens(child, &tokens[1..], value))
                    .unwrap_or(false)
            }
        }
        Value::Array(items) => {
            let Ok(index) = token.parse::<usize>() else {
                return false;
            };
            if tokens.len() == 1 {
                if let Some(slot) = items.get_mut(index) {
                    *slot = value;
                    true
                } else {
                    false
                }
            } else {
                items
                    .get_mut(index)
                    .map(|child| set_tokens(child, &tokens[1..], value))
                    .unwrap_or(false)
            }
        }
        _ => false,
    }
}

fn remove_tokens(current: &mut Value, tokens: &[&str]) -> Option<Value> {
    if tokens.is_empty() {
        return None;
    }
    let token = tokens[0];
    match current {
        Value::Object(map) => {
            if tokens.len() == 1 {
                map.remove(token)
            } else {
                map.get_mut(token)
                    .and_then(|child| remove_tokens(child, &tokens[1..]))
            }
        }
        Value::Array(items) => {
            let index = token.parse::<usize>().ok()?;
            if tokens.len() == 1 {
                if index < items.len() {
                    Some(items.remove(index))
                } else {
                    None
                }
            } else {
                items
                    .get_mut(index)
                    .and_then(|child| remove_tokens(child, &tokens[1..]))
            }
        }
        _ => None,
    }
}

/// Apply one operation to the local body. A `test` is the server's guard rail and changes
/// nothing; a failed local apply is not reported, because the head re-read is the authority.
pub fn apply_local(body: &mut Value, operation: &PatchOp) {
    let tokens = tokens(&operation.path);
    match operation.op.as_str() {
        "add" => {
            if let Some(value) = operation.value.clone() {
                add_tokens(body, &tokens, value);
            }
        }
        "replace" => {
            if let Some(value) = operation.value.clone() {
                set_tokens(body, &tokens, value);
            }
        }
        "remove" => {
            remove_tokens(body, &tokens);
        }
        _ => {}
    }
}
