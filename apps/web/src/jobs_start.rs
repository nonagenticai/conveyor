//! The Jobs screen's Start run action: which action and payload a binding starts with.
//!
//! This module carries no DOM and no client: it compiles on the host target too, so the
//! whole Start run path is exercised without a browser (`apps/web/tests/jobs_start.rs`).
//! `screens/jobs.rs` renders the controls and calls [`start_run`] with its invoker.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::future::Future;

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
pub fn start_notice(result: Result<Value, String>) -> String {
    match result {
        Ok(output) => format!("Run {} started.", field_text(&output, "id")),
        Err(error) => error,
    }
}

/// Run the Start run control's whole action: choose the action and payload, invoke it, and
/// format the resulting notice. On success the notice names the returned run id; on refusal
/// the server's detail is returned unchanged.
pub async fn start_run<F, Fut>(
    invoke: F,
    card: &str,
    binding: &Value,
    expected_hash: &str,
) -> Result<String, String>
where
    F: FnOnce(&'static str, Value) -> Fut,
    Fut: Future<Output = Result<Value, String>>,
{
    let (action, input) = start_request(binding, card, expected_hash);
    match invoke(action, input).await {
        Ok(output) => Ok(start_notice(Ok(output))),
        Err(error) => Err(start_notice(Err(error))),
    }
}
