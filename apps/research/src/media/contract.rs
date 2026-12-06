//! The captured media-discovery contract, and the check that this service still serves it.
//!
//! The capture was taken from the reference `media-discovery` service; see
//! `contract/media/README.md` and `contract/media/manifest.json`.
//!
//! The document is served verbatim from the capture, and what is checked is the part a rewrite can
//! actually drift on: the set of operations. Every operation in the lock must be routed, and no
//! route may exist that the lock does not name. Prose (summaries, descriptions, tags) is not
//! compared: it is copied from the capture, not regenerated from the code, so comparing it to
//! itself would prove nothing.

use std::collections::BTreeSet;

/// The captured OpenAPI 3.1 document (23 operations, 20 paths, 19 schemas).
pub const LOCK_JSON: &str = include_str!("../../contract/media/openapi.lock.json");

/// The operations this port serves that the reference does not serve.
///
/// The capture is taken from the reference service and is **never** regenerated from the
/// implementation — a lock regenerated from the code cannot fail for the reason the check exists
/// (`contract/media/capture.sh`). So a genuine addition cannot be expressed by rewriting the lock.
/// It is declared here instead, and [`check`] subtracts this list before comparing: a route served
/// that is in neither the lock nor this list still fails, and a declared extension that is not
/// actually served fails too.
///
/// #1674 adds these five because the conveyor's action engine cannot dispatch a path-parameter
/// route (`HandlerRef` has no templating, and a GET carries no body): each is the body-carrying
/// twin of a reference GET, and each reference GET stays served.
pub const EXTENSIONS: &[(&str, &str)] = &[
    ("POST", "/api/items/lookup"),
    ("POST", "/api/items/related"),
    ("POST", "/api/items/transcript"),
    ("POST", "/api/collections/lookup"),
    ("POST", "/api/score/report"),
];

/// The captured document plus one declared extension operation, ready to serve.
///
/// The extended document is what `/openapi.json` answers: a document that omitted a route the
/// service serves would be wrong for every client that generates from it.
pub fn extended_lock() -> serde_json::Value {
    let mut document = match lock() {
        Ok(document) => document,
        Err(_) => return serde_json::Value::Null,
    };
    let Some(paths) = document
        .get_mut("paths")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return document;
    };
    for (method, path) in EXTENSIONS {
        let entry = paths
            .entry((*path).to_owned())
            .or_insert_with(|| serde_json::json!({}));
        if let Some(object) = entry.as_object_mut() {
            object.insert(
                method.to_ascii_lowercase(),
                serde_json::json!({
                    "operationId": extension_operation_id(path),
                    "summary": "The by-id read with the id in the request body (#1674)",
                    "description": "The body-carrying twin of the reference's path-parameter read. \
                                    It exists so an action engine with no path templating can reach \
                                    the same row; the path route stays served.",
                    "requestBody": {
                        "required": true,
                        "content": { "application/json": { "schema": { "type": "object" } } }
                    },
                    "responses": {
                        "200": { "description": "The same document the path route answers" },
                        "404": { "description": "No row for this tenant" }
                    }
                }),
            );
        }
    }
    document
}

/// A stable `operationId` for an extension path: `/api/items/lookup` → `itemsLookup`.
fn extension_operation_id(path: &str) -> String {
    let mut id = String::new();
    for (index, segment) in path.split('/').filter(|part| !part.is_empty()).enumerate() {
        if segment == "api" && index == 0 {
            continue;
        }
        let mut chars = segment.chars();
        if let Some(first) = chars.next() {
            id.extend(first.to_uppercase());
            id.push_str(chars.as_str());
        }
    }
    id
}

/// The HTTP methods a path item may carry, in OpenAPI's own spelling.
const METHODS: [&str; 7] = ["get", "put", "post", "delete", "options", "head", "patch"];

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("the embedded contract is not valid JSON: {0}")]
    Unreadable(#[from] serde_json::Error),
    #[error("the served routes drifted from the capture: {0}")]
    Drifted(String),
    #[error("a declared extension is not served: {0}")]
    UnservedExtension(String),
}

/// Parse the captured document.
pub fn lock() -> Result<serde_json::Value, LockError> {
    Ok(serde_json::from_str(LOCK_JSON)?)
}

/// `"METHOD path"` for every operation in a document, sorted so every message is deterministic.
pub fn operations(document: &serde_json::Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(paths) = document.get("paths").and_then(serde_json::Value::as_object) else {
        return out;
    };
    for (path, item) in paths {
        let Some(item) = item.as_object() else {
            continue;
        };
        for method in METHODS {
            if item.contains_key(method) {
                out.insert(format!("{} {path}", method.to_ascii_uppercase()));
            }
        }
    }
    out
}

/// The declared route set as `"METHOD path"`, with axum's `{param}` spelling normalised to the
/// OpenAPI `{param}` spelling (the two agree today; this keeps the comparison from depending on it).
pub fn route_set(routes: &[(&str, &str)]) -> BTreeSet<String> {
    routes
        .iter()
        .map(|(method, path)| format!("{} {}", method.to_ascii_uppercase(), path.replace(':', "{")))
        .collect()
}

/// Compare the implementation with the capture, reporting both directions of the difference.
///
/// The comparison is on the **reference portion**: the served set minus [`EXTENSIONS`] against the
/// lock. A declared extension that is not served is its own failure, so the declaration cannot rot
/// into a comment.
pub fn check(routes: &[(&str, &str)]) -> Result<(), LockError> {
    let locked = operations(&lock()?);
    let served = route_set(routes);
    let extensions = route_set(EXTENSIONS);

    if let Some(unserved) = extensions.difference(&served).next() {
        return Err(LockError::UnservedExtension(unserved.clone()));
    }

    let reference_portion: BTreeSet<String> = served.difference(&extensions).cloned().collect();
    let missing: Vec<_> = locked.difference(&reference_portion).cloned().collect();
    let extra: Vec<_> = reference_portion.difference(&locked).cloned().collect();
    if missing.is_empty() && extra.is_empty() {
        return Ok(());
    }

    let mut message = String::new();
    if !missing.is_empty() {
        message.push_str(&format!(
            "\n  in the capture, not served ({}):\n    {}",
            missing.len(),
            missing.join("\n    ")
        ));
    }
    if !extra.is_empty() {
        message.push_str(&format!(
            "\n  served, not in the capture ({}):\n    {}",
            extra.len(),
            extra.join("\n    ")
        ));
    }
    Err(LockError::Drifted(message))
}
