//! The production family's one model transport.
//!
//! `produce.script` needs a model call *and* local work (the shot identity and the duration
//! budget) that no `HandlerRef::External` passthrough could do, so — exactly like `youtube.rs`
//! (#182) and `ingest.rs` — the call is a transport inside the action crate.
//!
//! `crates/api/tests/externals_declared.rs` and `scripts/check-egress.py` list this file by name,
//! because those lists are compared exactly: speaking HTTP from a handler bypasses the engine's
//! timeout, breaker, idempotency claim and audit row, so the exemption is a decision someone
//! made, not a detail. It was `produce.rs` until the family became a module directory; the
//! transport moved here so the allowlist can keep naming a file rather than a `mod.rs`.
//!
//! The model writes prose only. It does not decide which shot is which, how many there are, or
//! how long they run — see `super` for how the answer is bound back by id.

use std::time::Duration;

use serde::Deserialize;

use crate::ActionError;
use crate::invoke::service_url;

use super::ScriptIn;

/// The router's service key (`CONVEYOR_EXTERNAL_INFERENCE_URL`).
const SERVICE: &str = "inference";
/// The router's chat path — the same one `completions.create` declares.
const PATH: &str = "/api/chat/completions";
/// A script is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;

/// What the model is asked to return.
#[derive(Debug, Deserialize)]
pub(super) struct ModelAnswer {
    #[serde(default)]
    pub(super) storyline: String,
    #[serde(default)]
    pub(super) shots: Vec<ModelShot>,
}

#[derive(Debug, Deserialize)]
pub(super) struct ModelShot {
    pub(super) id: String,
    #[serde(default)]
    pub(super) description: String,
}

/// Ask the router for a storyline and one description per shot id.
pub(super) async fn ask_the_model(
    input: &ScriptIn,
    brief: &str,
    ids: &[&str],
    target_duration_ms: u32,
) -> Result<ModelAnswer, ActionError> {
    let base = service_url(SERVICE).ok_or_else(|| ActionError::unconfigured(SERVICE))?;
    let url = format!("{}{PATH}", base.trim_end_matches('/'));

    let id_list = ids.join(", ");
    let system = format!(
        "You write shot lists for short videos. Answer with a single JSON object and nothing \
         else: {{\"storyline\": \"<one paragraph>\", \"shots\": [{{\"id\": \"<id>\", \
         \"description\": \"<what the shot shows>\"}}]}}. The shots array must contain exactly \
         these ids, in this order: {id_list}. Each description is one sentence. Do not add, drop \
         or renumber a shot."
    );
    let user = format!(
        "Brief: {brief}\nTarget duration: {target_duration_ms}ms across {} shots.",
        ids.len()
    );

    let body = serde_json::json!({
        "model": input.model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ],
        "temperature": 0.2,
        "response_format": {"type": "json_object"}
    });

    // The exemption from the no-reqwest rule is this transport owning its own timeout and error
    // mapping, exactly as `youtube.rs` does.
    let response = reqwest::Client::new()
        .post(&url)
        .timeout(Duration::from_millis(u64::from(TIMEOUT_MS)))
        .json(&body)
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                ActionError::timeout("produce.script", TIMEOUT_MS)
            } else {
                ActionError::upstream_failed(SERVICE, 502)
            }
        })?;
    if !response.status().is_success() {
        return Err(ActionError::upstream_failed(
            SERVICE,
            response.status().as_u16(),
        ));
    }

    // OpenAI-shaped answer: the content is a JSON document the model wrote, not a field the router
    // models, so it is parsed from the string rather than from the envelope.
    let document: serde_json::Value = response
        .json()
        .await
        .map_err(|_| ActionError::upstream_failed(SERVICE, 502))?;
    answer_from_document(&document)
}

/// The model's answer from the router's OpenAI-shaped document.
///
/// A `length` finish is refused **before** the content is read: its visible tail can look like a complete
/// JSON document. 422, not 5xx — the workflow tick maps 5xx to `Deferred` and would re-buy the same capped
/// call.
fn answer_from_document(document: &serde_json::Value) -> Result<ModelAnswer, ActionError> {
    let choice = &document["choices"][0];
    if choice["finish_reason"].as_str() == Some("length") {
        return Err(ActionError::new(
            422,
            "inference-truncated",
            "produce.script: the router's answer was truncated at its token cap (finish_reason \
             \"length\"); refusing the partial document",
        ));
    }
    let content = choice["message"]["content"]
        .as_str()
        .ok_or_else(|| ActionError::upstream_failed(SERVICE, 502))?;
    serde_json::from_str::<ModelAnswer>(content)
        .map_err(|_| ActionError::upstream_failed(SERVICE, 502))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_truncated_answer_is_refused_before_it_is_parsed() {
        // The content is a complete-looking JSON document; only `finish_reason` says it was cut.
        let document = serde_json::json!({
            "choices": [{
                "finish_reason": "length",
                "message": {"content": "{\"storyline\": \"a walk\", \"shots\": []}"}
            }]
        });
        // The premise: on its own the content parses as a complete document, so only `finish_reason` can
        // tell it was cut.
        let content = document["choices"][0]["message"]["content"]
            .as_str()
            .unwrap();
        serde_json::from_str::<ModelAnswer>(content).expect("the content alone parses");
        let error = answer_from_document(&document).unwrap_err();
        assert_eq!(error.status, 422);
        assert_eq!(error.code, "inference-truncated");
    }

    #[test]
    fn a_complete_answer_parses() {
        let document = serde_json::json!({
            "choices": [{
                "finish_reason": "stop",
                "message": {"content":
                    "{\"storyline\": \"a walk\", \"shots\": [{\"id\": \"s1\", \"description\": \"a\"}]}"}
            }]
        });
        let answer = answer_from_document(&document).unwrap();
        assert_eq!(answer.storyline, "a walk");
        assert_eq!(answer.shots.len(), 1);
        assert_eq!(answer.shots[0].description, "a");
    }
}
