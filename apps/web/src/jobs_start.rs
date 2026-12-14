//! The Jobs screen's Start run decision: which action and payload a binding starts with.
//!
//! This module carries no DOM and no client: it compiles on the host target too, so the
//! action choice and the notice are unit-tested without a browser (`cargo test -p conveyor-web
//! --lib`). `screens/jobs.rs` renders the controls and calls these helpers.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::fmt::Display;

use serde_json::{Value, json};

fn field_text(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or("—")
        .to_owned()
}

/// The action and payload the Start run control sends for one binding.
///
/// A `procedure` binding executes only through `process_runs.start`; the procedure executor
/// refuses a plain `runs.create` run. Every other binding keeps `runs.create`. The operator's
/// expected hash wins when given; otherwise a procedure start carries the binding's own pin.
pub fn start_request(binding: &Value, card: &str, expected_hash: &str) -> (&'static str, Value) {
    let binding_id = field_text(binding, "id");
    let procedure = binding.get("executor_kind").and_then(Value::as_str) == Some("procedure");
    if !procedure {
        let mut input = json!({ "card_id": card, "job_binding_id": binding_id });
        if !expected_hash.is_empty() {
            input["release_hash"] = json!(expected_hash);
        }
        return ("runs.create", input);
    }
    let mut input = json!({ "card_id": card, "job_binding_id": binding_id });
    if let Some(process_id) = binding
        .get("process_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    {
        input["process_id"] = json!(process_id);
    } else if let Some(process_key) = binding
        .get("process_key")
        .and_then(Value::as_str)
        .filter(|key| !key.is_empty())
    {
        input["process_key"] = json!(process_key);
    }
    let hash = if !expected_hash.is_empty() {
        Some(expected_hash)
    } else {
        binding
            .get("release_hash")
            .and_then(Value::as_str)
            .filter(|hash| !hash.is_empty())
    };
    if let Some(hash) = hash {
        input["release_hash"] = json!(hash);
    }
    ("process_runs.start", input)
}

/// Turn the Start run invocation's result into the operator-facing notice.
///
/// A success names the returned run id; a refusal shows the server's own detail and never
/// reports a run started.
pub fn start_notice<E: Display>(result: Result<Value, E>) -> String {
    match result {
        Ok(output) => format!("Run {} started.", field_text(&output, "id")),
        Err(error) => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=JB3.1 — a procedure binding starts through `process_runs.start` carrying the
    /// card, the binding's process and the release hash, and names the returned run id.
    #[test]
    fn start_run_uses_process_runs_start() {
        let binding = json!({
            "id": "11111111-1111-1111-1111-111111111111",
            "executor_kind": "procedure",
            "process_id": "22222222-2222-2222-2222-222222222222",
            "release_hash": "a".repeat(64),
        });
        let (action, input) = start_request(&binding, "card-1", "");
        assert_eq!(action, "process_runs.start");
        assert_eq!(input["card_id"], "card-1");
        assert_eq!(
            input["job_binding_id"],
            "11111111-1111-1111-1111-111111111111"
        );
        assert_eq!(input["process_id"], "22222222-2222-2222-2222-222222222222");
        assert_eq!(input["release_hash"], json!("a".repeat(64)));
        let notice = start_notice(Ok(json!({ "id": "run-77" })));
        assert_eq!(notice, "Run run-77 started.");
    }

    /// @verify=JB3.2 — a non-procedure binding still starts through `runs.create` with the
    /// card and binding id.
    #[test]
    fn start_run_keeps_runs_create_for_plain_binding() {
        let binding = json!({
            "id": "33333333-3333-3333-3333-333333333333",
            "executor_kind": "internal_agent",
            "capability_agent_id": "44444444-4444-4444-4444-444444444444",
            "release_hash": "b".repeat(64),
        });
        let (action, input) = start_request(&binding, "card-2", "");
        assert_eq!(action, "runs.create");
        assert_eq!(input["card_id"], "card-2");
        assert_eq!(
            input["job_binding_id"],
            "33333333-3333-3333-3333-333333333333"
        );
        assert!(input.get("process_id").is_none());
    }

    /// @verify=JB3.3 — a 409 refusal from `process_runs.start` shows the server's detail and
    /// never reports a run started.
    #[test]
    fn start_run_shows_refusal() {
        let notice = start_notice(Err(
            "conflict: the binding pins another release [job_binding_stale]".to_owned(),
        ));
        assert!(
            notice.contains("the binding pins another release"),
            "{notice}"
        );
        assert!(!notice.contains("started"), "{notice}");
        assert!(!notice.starts_with("Run "), "{notice}");
    }
}
