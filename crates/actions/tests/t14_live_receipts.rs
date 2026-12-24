//! T14's live-gate receipts (finding `v1-w3c-2`; SPEC_V2 §12 T14).
//!
//! The gate's four clauses are live-estate measurements, not unit tests. What this test can do —
//! and what makes the receipts durable — is refuse the repository when a published toolkit lacks
//! its probe or its one recorded live call, or when the scale, zero-use or outage receipts stop
//! travelling with the code. The evidence is checked in under `docs/evidence/t14/live/`; the
//! 2026-11-26 directory holds this gate run, the 2026-11-25 files beside it hold the scale and
//! outage drill.
//!
//! A later gate run is filed under **its own date** and never rewrites an old directory: a toolkit
//! published after 2026-11-26 (webscraper, #1672) is proved by the run that measured it, while the
//! six toolkits published on 2026-11-26 keep their rows there. The gate is per published toolkit,
//! not per date.
//!
//! A toolkit is "published" exactly as the manifest declares it; a draft toolkit is outside the
//! clause (the gate names published toolkits).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use conveyor_actions::toolkits::{ToolkitManifest, manifests};
use serde_json::{Value, json};

const OUTAGE_PROBE: &str = "32-probe-outage-2.json";

fn live_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/t14/live")
}

/// Every dated gate run, newest first. A new measurement is filed under its own date; an older
/// directory is never rewritten, so the per-toolkit clause is satisfied by the run that measured
/// that toolkit (webscraper 2026-12-06, the first six 2026-11-26).
///
/// A run is either a catalogue probe (`01-probe.json`) or one toolkit's recorded call
/// (`14-call-<key>.json`): an internal toolkit's serve-route receipt (#2312) is filed under its
/// own date and has no catalogue probe beside it.
fn dated_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(live_dir())
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", live_dir().display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_dir()
                && (path.join("01-probe.json").exists()
                    || std::fs::read_dir(path).is_ok_and(|entries| {
                        entries.filter_map(|entry| entry.ok()).any(|entry| {
                            entry.file_name().to_string_lossy().starts_with("14-call-")
                                && entry
                                    .path()
                                    .extension()
                                    .is_some_and(|extension| extension == "json")
                        })
                    }))
        })
        .collect();
    dirs.sort();
    dirs.reverse();
    dirs
}

/// A receipt older runs legitimately lack. Absent is `None`; a file that is present but unreadable
/// or unparseable still panics — a corrupt receipt must never read as a pass.
fn read_json_if_present(path: &Path) -> Option<serde_json::Value> {
    path.exists().then(|| read_json(path))
}

fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()))
}

fn non_empty(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

fn ok_str(doc: &Value, key: &str) -> bool {
    doc.get(key).is_some_and(non_empty)
}

fn ok_pos_int(doc: &Value, key: &str) -> bool {
    doc.get(key).and_then(Value::as_i64).is_some_and(|n| n > 0)
}

fn ok_num(doc: &Value, key: &str) -> bool {
    doc.get(key).and_then(Value::as_f64).is_some()
}

fn ok_pos_num(doc: &Value, key: &str) -> bool {
    doc.get(key)
        .and_then(Value::as_f64)
        .is_some_and(|n| n > 0.0)
}

fn external_add(problems: &mut Vec<String>, key: &str, message: impl Into<String>) {
    problems.push(format!(
        "published external toolkit {key:?}: {}",
        message.into()
    ));
}

fn expected_external_tool(key: &str) -> Option<&'static str> {
    Some(match key {
        "coding" => "coding.jobs_create",
        "discovery" => "discovery.search",
        "image_gen" => "image_gen.generate",
        "media_discovery" => "media_discovery.search",
        "retrieval" => "retrieval.query",
        "scientific" => "scientific.meta_analysis",
        "speech" => "speech.synthesize",
        "transcription" => "transcription.transcribe",
        "webscraper" => "webscraper.url_fetch",
        "unlimited_svg" => "unlimited_svg.generate",
        "lean4" => "lean4.check",
        "github" => "github.issues_get",
        "jeveration" => "jeveration.text_to_image",
        _ => return None,
    })
}

fn refusal_reason(doc: &Value) -> Option<String> {
    if let Some(error) = doc.get("error") {
        let benign =
            error.is_null() || error.as_bool() == Some(false) || error.as_str() == Some("");
        if !benign {
            return Some(format!("error field {error}"));
        }
    }
    if let Some(status) = doc.get("status").and_then(Value::as_str)
        && matches!(
            status.to_ascii_lowercase().as_str(),
            "error" | "failed" | "failure" | "refused" | "denied" | "rejected"
        )
    {
        return Some(format!("status {status:?}"));
    }
    if let Some(kind) = doc.get("type").and_then(Value::as_str) {
        let lower = kind.to_ascii_lowercase();
        if lower.contains("refus") || lower.contains("error") {
            return Some(format!("type {kind:?}"));
        }
    }
    None
}

fn external_success_problems(answer: &Value, key: &str, problems: &mut Vec<String>) {
    match key {
        "coding" => {
            for field in ["id", "kind", "status"] {
                if !ok_str(answer, field) {
                    external_add(problems, key, format!("destination answer has no {field}"));
                }
            }
        }
        "discovery" => {
            if !answer.get("results").is_some_and(Value::is_array) {
                external_add(problems, key, "destination answer has no results list");
            }
            if !answer
                .get("total")
                .and_then(Value::as_i64)
                .is_some_and(|total| total >= 0)
            {
                external_add(
                    problems,
                    key,
                    "destination answer has no non-negative total",
                );
            }
            for field in ["sources_queried", "sources_failed"] {
                if !answer.get(field).is_some_and(Value::is_array) {
                    external_add(
                        problems,
                        key,
                        format!("destination answer has no {field} list"),
                    );
                }
            }
        }
        "image_gen" => {
            let data = answer.get("data").and_then(Value::as_array);
            match data {
                Some(data) if !data.is_empty() => {
                    let first = &data[0];
                    if !ok_str(first, "b64_json") {
                        external_add(problems, key, "generated image data has no b64_json");
                    }
                    for field in ["width", "height"] {
                        if !ok_pos_int(first, field) {
                            external_add(
                                problems,
                                key,
                                format!("generated image data has no positive {field}"),
                            );
                        }
                    }
                }
                _ => external_add(
                    problems,
                    key,
                    "destination answer has no generated image data",
                ),
            }
            if !answer
                .get("document")
                .is_some_and(|document| ok_str(document, "content_type"))
            {
                external_add(
                    problems,
                    key,
                    "destination answer has no stored document content_type",
                );
            }
            if !ok_str(answer, "output_format") {
                external_add(problems, key, "destination answer has no output_format");
            }
        }
        "media_discovery" => {
            if !answer
                .get("total")
                .and_then(Value::as_i64)
                .is_some_and(|total| total >= 0)
            {
                external_add(
                    problems,
                    key,
                    "destination answer has no non-negative total",
                );
            }
            for field in [
                "results",
                "sources_failed",
                "sources_queried",
                "sources_skipped",
                "sources_unknown",
            ] {
                if !answer.get(field).is_some_and(Value::is_array) {
                    external_add(
                        problems,
                        key,
                        format!("destination answer has no {field} list"),
                    );
                }
            }
            if !answer
                .get("search_time_ms")
                .and_then(Value::as_f64)
                .is_some_and(|ms| ms >= 0.0)
            {
                external_add(problems, key, "destination answer has no search_time_ms");
            }
        }
        "retrieval" => {
            if !answer.get("results").is_some_and(Value::is_array) {
                external_add(problems, key, "destination answer has no results list");
            }
            let routing_ok = answer
                .get("routing")
                .is_some_and(|routing| ok_str(routing, "mode_used"));
            if !routing_ok {
                external_add(problems, key, "destination answer has no routing.mode_used");
            }
            if !answer
                .get("timings_ms")
                .and_then(Value::as_object)
                .is_some_and(|timings| !timings.is_empty())
            {
                external_add(problems, key, "destination answer has no timings_ms");
            }
        }
        "scientific" => {
            for field in ["pooled_effect", "ci_lower", "ci_upper"] {
                if !ok_num(answer, field) {
                    external_add(
                        problems,
                        key,
                        format!("destination answer has no numeric {field}"),
                    );
                }
            }
            if !ok_str(answer, "method") {
                external_add(problems, key, "destination answer has no method");
            }
            if !answer
                .get("study_weights")
                .and_then(Value::as_array)
                .is_some_and(|weights| !weights.is_empty())
            {
                external_add(problems, key, "destination answer has no study_weights");
            }
        }
        "speech" => {
            if !ok_str(answer, "audio_base64") {
                external_add(problems, key, "destination answer has no audio_base64");
            }
            if !ok_pos_num(answer, "duration_sec") {
                external_add(
                    problems,
                    key,
                    "destination answer has no positive duration_sec",
                );
            }
            if !ok_str(answer, "format") {
                external_add(problems, key, "destination answer has no audio format");
            }
            if !answer
                .get("document")
                .is_some_and(|document| ok_str(document, "content_type"))
            {
                external_add(
                    problems,
                    key,
                    "destination answer has no stored audio document content_type",
                );
            }
        }
        "transcription" => {
            if !ok_str(answer, "text") {
                external_add(problems, key, "destination answer has no transcript text");
            }
            if !answer
                .get("document")
                .is_some_and(|document| ok_str(document, "content_type"))
            {
                external_add(
                    problems,
                    key,
                    "destination answer has no transcript document content_type",
                );
            }
            if !answer
                .get("usage")
                .and_then(Value::as_object)
                .is_some_and(|usage| !usage.is_empty())
            {
                external_add(problems, key, "destination answer has no usage");
            }
        }
        "webscraper" => {
            if answer.get("status").and_then(Value::as_str) != Some("completed") {
                external_add(
                    problems,
                    key,
                    format!(
                        "destination answer status is {:?}, not 'completed'",
                        answer.get("status")
                    ),
                );
            }
            if answer.get("error").is_some_and(|error| !error.is_null()) {
                external_add(problems, key, "destination answer carries an error");
            }
            if !["html_content", "text_content", "markdown_content"]
                .iter()
                .any(|field| ok_str(answer, field))
            {
                external_add(problems, key, "destination answer has no page content");
            }
            if !ok_str(answer, "url") {
                external_add(problems, key, "destination answer has no url");
            }
            let status_200 = answer
                .get("metadata")
                .and_then(|metadata| metadata.get("status_code"))
                .and_then(Value::as_i64)
                == Some(200);
            if !status_200 {
                external_add(
                    problems,
                    key,
                    "destination answer has no metadata.status_code 200",
                );
            }
        }
        "unlimited_svg" => {
            if !answer
                .get("svg")
                .and_then(Value::as_str)
                .is_some_and(|svg| svg.starts_with("<svg"))
            {
                external_add(problems, key, "destination answer is not an SVG document");
            }
            if !ok_pos_int(answer, "bytes") {
                external_add(problems, key, "destination answer has no positive bytes");
            }
            if !ok_pos_num(answer, "seconds") {
                external_add(problems, key, "destination answer has no positive seconds");
            }
            let svg_document = answer
                .get("document")
                .and_then(|document| document.get("content_type"))
                .and_then(Value::as_str)
                == Some("image/svg+xml");
            if !svg_document {
                external_add(
                    problems,
                    key,
                    "destination answer has no image/svg+xml document",
                );
            }
        }
        "lean4" => {
            if answer.get("valid").and_then(Value::as_bool) != Some(true) {
                external_add(
                    problems,
                    key,
                    "destination answer does not carry valid: true",
                );
            }
            if !ok_str(answer, "stdout") {
                external_add(problems, key, "destination answer has no stdout");
            }
            if !answer.get("diagnostics").is_some_and(Value::is_array) {
                external_add(problems, key, "destination answer has no diagnostics list");
            }
        }
        "github" => {
            if !ok_pos_int(answer, "number") {
                external_add(
                    problems,
                    key,
                    "destination answer has no GitHub issue number",
                );
            }
            if !ok_str(answer, "title") {
                external_add(
                    problems,
                    key,
                    "destination answer has no GitHub issue title",
                );
            }
            if !ok_str(answer, "state") {
                external_add(
                    problems,
                    key,
                    "destination answer has no GitHub issue state",
                );
            }
        }
        "jeveration" => {
            if !ok_str(answer, "image_b64") {
                external_add(
                    problems,
                    key,
                    "destination answer has no base64 rendered image",
                );
            }
            for field in ["width", "height"] {
                if !ok_pos_int(answer, field) {
                    external_add(
                        problems,
                        key,
                        format!("destination answer has no positive {field}"),
                    );
                }
            }
            match answer.get("document") {
                Some(document) if document.is_object() => {
                    if document.get("content_type").and_then(Value::as_str) != Some("image/png") {
                        external_add(
                            problems,
                            key,
                            "destination answer has no stored image/png document",
                        );
                    }
                    if !ok_str(document, "id") {
                        external_add(
                            problems,
                            key,
                            "destination answer has no stored document id",
                        );
                    }
                }
                _ => external_add(
                    problems,
                    key,
                    "destination answer has no stored image document",
                ),
            }
            if !answer
                .get("seed")
                .and_then(Value::as_i64)
                .is_some_and(|seed| seed >= 0)
            {
                external_add(problems, key, "destination answer has no non-negative seed");
            }
        }
        _ => external_add(
            problems,
            key,
            "gate mapping declares no destination-answer contract for this toolkit",
        ),
    }
}

fn external_request_problems(
    manifest: &ToolkitManifest,
    answer: &Value,
    req: &Value,
    payload: &Value,
    problems: &mut Vec<String>,
) {
    let key = manifest.key.as_str();
    let declared_tools: BTreeSet<&str> = manifest
        .tools
        .iter()
        .map(|tool| tool.key.as_str())
        .collect();
    let declared_names: BTreeSet<String> = declared_tools
        .iter()
        .map(|tool| format!("{key}.{tool}"))
        .collect();
    let expected = expected_external_tool(key);
    match expected {
        Some(expected) if declared_names.contains(expected) => {}
        _ => {
            external_add(
                problems,
                key,
                format!("gate mapping declares no valid expected tool for toolkit {key:?}"),
            );
            return;
        }
    }
    if req.get("tool").is_some() {
        let tool = req.get("tool").and_then(Value::as_str);
        if !ok_str(req, "tool") {
            external_add(problems, key, "recorded request names an empty tool");
        } else if let Some(tool) = tool {
            if !declared_names.contains(tool) {
                external_add(
                    problems,
                    key,
                    format!(
                        "recorded request names tool {tool:?}, which is not a tool of toolkit {key:?}"
                    ),
                );
            } else if Some(tool) != expected {
                external_add(
                    problems,
                    key,
                    format!("recorded request names tool {tool:?}, not the recorded {expected:?}"),
                );
            }
        }
        if !ok_str(req, "run_id") {
            external_add(problems, key, "recorded request names no run_id");
        }
    }
    match key {
        "coding" => {
            if !ok_str(payload, "kind") {
                external_add(problems, key, "recorded request has no jobs kind");
            } else if payload.get("kind") != answer.get("kind") {
                external_add(
                    problems,
                    key,
                    format!(
                        "recorded request kind {:?} does not match answer kind {:?}",
                        payload.get("kind"),
                        answer.get("kind")
                    ),
                );
            }
            if !payload
                .get("input")
                .and_then(Value::as_object)
                .is_some_and(|input| !input.is_empty())
            {
                external_add(
                    problems,
                    key,
                    "recorded request carries no coding job input",
                );
            }
        }
        "discovery" => {
            if !ok_str(payload, "query") {
                external_add(problems, key, "recorded request carries no discovery query");
            }
        }
        "image_gen" => {
            if !ok_str(payload, "prompt") {
                external_add(problems, key, "recorded request carries no image prompt");
            }
        }
        "media_discovery" => {
            if !ok_str(payload, "query") {
                external_add(
                    problems,
                    key,
                    "recorded request carries no media search query",
                );
            }
        }
        "retrieval" => {
            if !ok_str(payload, "query") {
                external_add(problems, key, "recorded request carries no retrieval query");
            }
        }
        "scientific" => {
            if !payload
                .get("studies")
                .and_then(Value::as_array)
                .is_some_and(|studies| !studies.is_empty())
            {
                external_add(
                    problems,
                    key,
                    "recorded request carries no meta-analysis studies",
                );
            }
        }
        "speech" => {
            if !ok_str(payload, "text") {
                external_add(problems, key, "recorded request carries no speech text");
            }
        }
        "transcription" => {
            if !ok_str(payload, "document") {
                external_add(problems, key, "recorded request names no source document");
            }
        }
        "webscraper" => {
            let url = payload.get("url").and_then(Value::as_str);
            match url {
                Some(url) if !url.trim().is_empty() => {
                    let wanted = url.trim_end_matches('/');
                    let answer_url = answer
                        .get("url")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim_end_matches('/');
                    let final_url = answer
                        .get("final_url")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim_end_matches('/');
                    if wanted != answer_url && wanted != final_url {
                        external_add(
                            problems,
                            key,
                            format!(
                                "recorded request url {url:?} does not match the answer url {:?}",
                                answer.get("url")
                            ),
                        );
                    }
                }
                _ => external_add(problems, key, "recorded request carries no scrape url"),
            }
        }
        "unlimited_svg" => {
            if !ok_str(payload, "document") {
                external_add(problems, key, "recorded request names no source document");
            }
        }
        "lean4" => {
            if !ok_str(payload, "source") {
                external_add(problems, key, "recorded request carries no Lean source");
            }
        }
        "jeveration" => {
            if !ok_str(payload, "prompt") {
                external_add(problems, key, "recorded request carries no image prompt");
            }
            if let Some(seed) = payload.get("seed") {
                match seed.as_i64() {
                    Some(seed) if seed >= 0 => {
                        if let Some(answer_seed) = answer.get("seed").and_then(Value::as_i64)
                            && answer_seed != seed
                        {
                            external_add(
                                problems,
                                key,
                                format!(
                                    "recorded request seed {seed} does not match answer seed {answer_seed}"
                                ),
                            );
                        }
                    }
                    _ => external_add(
                        problems,
                        key,
                        "recorded request seed is not a non-negative integer",
                    ),
                }
            }
        }
        "github" => {
            let op = payload.get("op").and_then(Value::as_str);
            match op {
                Some(op) if declared_tools.contains(op) => {
                    let expected_key =
                        expected.and_then(|name| name.split_once('.').map(|(_, tool)| tool));
                    if Some(op) != expected_key {
                        external_add(
                            problems,
                            key,
                            format!(
                                "recorded request op {op:?} is not the recorded tool {expected:?}"
                            ),
                        );
                    }
                }
                _ => external_add(
                    problems,
                    key,
                    format!("recorded request op {op:?} is not a declared tool of toolkit {key:?}"),
                ),
            }
            if !ok_str(payload, "repo") {
                external_add(problems, key, "recorded request names no repository");
            }
            match payload.get("issue_number").and_then(Value::as_i64) {
                Some(issue) if issue > 0 => {
                    if let Some(number) = answer.get("number").and_then(Value::as_i64)
                        && number != issue
                    {
                        external_add(
                            problems,
                            key,
                            format!(
                                "recorded request issue_number {issue} does not match answer number {number}"
                            ),
                        );
                    }
                }
                _ => external_add(problems, key, "recorded request names no issue_number"),
            }
        }
        _ => {}
    }
}

fn external_receipt_problems(
    manifest: &ToolkitManifest,
    receipt: &Value,
    request: Option<&Value>,
    envelope: Option<&Value>,
) -> Vec<String> {
    let key = manifest.key.as_str();
    let mut problems = Vec::new();
    let receipt_object = receipt.as_object();
    if !receipt_object.is_some_and(|object| !object.is_empty()) {
        external_add(
            &mut problems,
            key,
            "live-call receipt is not a non-empty JSON object",
        );
        return problems;
    }
    let mut answer = receipt;
    let is_envelope = receipt.get("output").is_some_and(Value::is_object)
        && (receipt.get("request_id").is_some() || receipt.get("duration_ms").is_some());
    if is_envelope {
        if let Some(reason) = refusal_reason(receipt) {
            external_add(
                &mut problems,
                key,
                format!("live-call receipt is an error/refusal envelope ({reason})"),
            );
        }
        if !receipt.get("request_id").is_some_and(non_empty) {
            external_add(&mut problems, key, "envelope carries no engine request_id");
        }
        if !receipt.get("duration_ms").is_some_and(ok_value_num) {
            external_add(&mut problems, key, "envelope carries no engine duration_ms");
        }
        answer = &receipt["output"];
    } else if let Some(reason) = refusal_reason(receipt) {
        external_add(
            &mut problems,
            key,
            format!("live-call receipt is an error/refusal document ({reason})"),
        );
    }
    if !answer.as_object().is_some_and(|object| !object.is_empty()) {
        external_add(
            &mut problems,
            key,
            "destination answer is not a non-empty JSON object",
        );
        return problems;
    }
    if let Some(envelope) = envelope {
        if !envelope.is_object() {
            external_add(
                &mut problems,
                key,
                "companion envelope is not a JSON object",
            );
        } else {
            let has_id = envelope.get("request_id").is_some_and(non_empty)
                || envelope.get("tool_call_id").is_some_and(non_empty);
            if !has_id {
                external_add(
                    &mut problems,
                    key,
                    "companion envelope names no request_id or tool_call_id",
                );
            }
            if !envelope.get("duration_ms").is_some_and(ok_value_num) {
                external_add(
                    &mut problems,
                    key,
                    "companion envelope carries no duration_ms",
                );
            }
        }
    }
    let Some(request) = request else {
        external_add(
            &mut problems,
            key,
            "matching recorded request input (-input.json) is missing",
        );
        return problems;
    };
    if !request.as_object().is_some_and(|object| !object.is_empty()) {
        external_add(
            &mut problems,
            key,
            "recorded request input is not a non-empty JSON object",
        );
        return problems;
    }
    let req = if request.get("input").is_some_and(Value::is_object) {
        &request["input"]
    } else {
        request
    };
    let payload = if req.get("input").is_some_and(Value::is_object) {
        &req["input"]
    } else {
        req
    };
    if !payload.as_object().is_some_and(|object| !object.is_empty()) {
        external_add(
            &mut problems,
            key,
            "recorded request carries no input payload",
        );
        return problems;
    }
    external_success_problems(answer, key, &mut problems);
    external_request_problems(manifest, answer, req, payload, &mut problems);
    problems
}

fn ok_value_num(value: &Value) -> bool {
    value.as_f64().is_some()
}

fn external_call_problems(manifest: &ToolkitManifest, day: &Path) -> Vec<String> {
    let key = manifest.key.as_str();
    let receipt_path = day.join(format!("14-call-{key}.json"));
    let non_empty_file = std::fs::metadata(&receipt_path)
        .map(|metadata| metadata.len() > 0)
        .unwrap_or(false);
    if !non_empty_file {
        return vec![format!(
            "published external toolkit {key:?} has no non-empty live-call receipt \
             14-call-{key}.json in {}",
            day.display()
        )];
    }
    let receipt: Value = match std::fs::read_to_string(&receipt_path)
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
    {
        Ok(value) => value,
        Err(error) => {
            return vec![format!(
                "published external toolkit {key:?}: live-call receipt is not JSON: {error}"
            )];
        }
    };
    let mut problems = Vec::new();
    let input_path = day.join(format!("14-call-{key}-input.json"));
    let request = if input_path.is_file()
        && std::fs::metadata(&input_path).is_ok_and(|m| m.len() > 0)
    {
        match std::fs::read_to_string(&input_path)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                serde_json::from_str::<Value>(&text).map_err(|error| error.to_string())
            }) {
            Ok(value) => Some(value),
            Err(error) => {
                problems.push(format!(
                    "published external toolkit {key:?}: recorded request input is not JSON: {error}"
                ));
                None
            }
        }
    } else {
        None
    };
    let envelope_path = day.join(format!("14-call-{key}-envelope.json"));
    let envelope = if envelope_path.is_file()
        && std::fs::metadata(&envelope_path).is_ok_and(|m| m.len() > 0)
    {
        match std::fs::read_to_string(&envelope_path)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                serde_json::from_str::<Value>(&text).map_err(|error| error.to_string())
            }) {
            Ok(value) => Some(value),
            Err(error) => {
                problems.push(format!(
                    "published external toolkit {key:?}: companion envelope is not JSON: {error}"
                ));
                None
            }
        }
    } else {
        None
    };
    problems.extend(external_receipt_problems(
        manifest,
        &receipt,
        request.as_ref(),
        envelope.as_ref(),
    ));
    problems
}

fn zero_use_problems(manifests: &[ToolkitManifest], report: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    if !report.is_object() {
        return vec!["the zero-use report is not a JSON object".to_owned()];
    }
    let window_ok = report
        .get("window_days")
        .and_then(Value::as_i64)
        .is_some_and(|days| (1..=365).contains(&days));
    if !window_ok {
        problems.push("the zero-use report names no valid window_days (1..365)".to_owned());
    }
    if !report.get("since").is_some_and(non_empty) {
        problems.push("the zero-use report names no window start (since)".to_owned());
    }
    let Some(rows) = report.get("rows").and_then(Value::as_array) else {
        problems.push("the zero-use report carries no rows".to_owned());
        return problems;
    };
    if rows.is_empty() {
        problems.push("the zero-use report carries no rows".to_owned());
        return problems;
    }
    let mut covered: BTreeSet<(String, String)> = BTreeSet::new();
    let mut seen: BTreeSet<(String, String, Option<i64>)> = BTreeSet::new();
    let mut flags: Vec<(String, String, Option<i64>, bool)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if !row.is_object() {
            problems.push(format!("zero-use row {index} is not an object"));
            continue;
        }
        let toolkit = row.get("toolkit").and_then(Value::as_str).unwrap_or("");
        let tool = row.get("tool").and_then(Value::as_str).unwrap_or("");
        let label = format!("{toolkit:?} tool {tool:?}");
        for field in ["toolkit", "tool", "owner"] {
            if !row.get(field).is_some_and(non_empty) {
                problems.push(format!(
                    "zero-use row {label} is missing required field {field:?}"
                ));
            }
        }
        let version = row
            .get("toolkit_version")
            .and_then(Value::as_i64)
            .filter(|version| *version >= 1);
        if version.is_none() {
            problems.push(format!(
                "zero-use row {label} is missing a positive toolkit_version"
            ));
        }
        let calls = row
            .get("calls")
            .and_then(Value::as_i64)
            .filter(|calls| *calls >= 0);
        if calls.is_none() {
            problems.push(format!(
                "zero-use row {label} has no non-negative integer calls"
            ));
        }
        let zero_use = row.get("zero_use").and_then(Value::as_bool);
        match zero_use {
            Some(zero_use) => {
                if let Some(calls) = calls
                    && zero_use != (calls == 0)
                {
                    problems.push(format!(
                        "zero-use row {label} has zero_use={zero_use} inconsistent with calls={calls}"
                    ));
                }
            }
            None => problems.push(format!("zero-use row {label} is missing boolean zero_use")),
        }
        if let Some(calls) = calls
            && calls > 0
            && !row.get("last_call_at").is_some_and(non_empty)
        {
            problems.push(format!(
                "zero-use row {label} has calls={calls} without last_call_at"
            ));
        }
        if !toolkit.is_empty() && !tool.is_empty() {
            covered.insert((toolkit.to_owned(), tool.to_owned()));
            let row_key = (toolkit.to_owned(), tool.to_owned(), version);
            if !seen.insert(row_key.clone()) {
                problems.push(format!("zero-use report repeats row {row_key:?}"));
            }
            flags.push((
                toolkit.to_owned(),
                tool.to_owned(),
                version,
                zero_use == Some(true),
            ));
        }
    }
    for manifest in manifests {
        if manifest.status != "published" {
            continue;
        }
        for tool in &manifest.tools {
            if !covered.contains(&(manifest.key.clone(), tool.key.clone())) {
                problems.push(format!(
                    "zero-use report is missing published toolkit {:?} tool {:?}",
                    manifest.key, tool.key
                ));
            }
        }
    }
    if let Some(zero_list) = report.get("zero_use").and_then(Value::as_array) {
        let expected: BTreeSet<(String, String, Option<i64>)> = flags
            .iter()
            .filter(|row| row.3)
            .map(|row| (row.0.clone(), row.1.clone(), row.2))
            .collect();
        let actual: BTreeSet<(String, String, Option<i64>)> = zero_list
            .iter()
            .filter_map(|row| {
                let toolkit = row.get("toolkit").and_then(Value::as_str)?;
                let tool = row.get("tool").and_then(Value::as_str)?;
                Some((
                    toolkit.to_owned(),
                    tool.to_owned(),
                    row.get("toolkit_version").and_then(Value::as_i64),
                ))
            })
            .collect();
        if actual != expected {
            problems.push(
                "the zero-use report's zero_use set does not match the rows flagged zero_use"
                    .to_owned(),
            );
        }
    }
    problems
}

fn outage_call_problems(
    manifests: &[ToolkitManifest],
    receipt: &Value,
    probe: &Value,
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut add = |message: String| {
        problems.push(format!("clause-4 outage call receipt: {message}"));
    };
    if !receipt.is_object() || receipt.as_object().is_some_and(|o| o.is_empty()) {
        return vec![
            "clause-4 outage call receipt is missing, empty or not a structured JSON object"
                .to_owned(),
        ];
    }
    if receipt.get("schema").and_then(Value::as_str) != Some("t14-outage-call/v1") {
        add(format!(
            "schema is {:?}, not 't14-outage-call/v1'",
            receipt.get("schema")
        ));
    }
    let toolkit = receipt.get("toolkit").and_then(Value::as_str).unwrap_or("");
    let tool = receipt.get("tool").and_then(Value::as_str).unwrap_or("");
    if !receipt.get("toolkit").is_some_and(non_empty) {
        add("records no toolkit".to_owned());
    }
    if !receipt.get("tool").is_some_and(non_empty) {
        add("records no tool".to_owned());
    }
    if !receipt.get("run_id").is_some_and(non_empty) {
        add("records no run_id".to_owned());
    }
    if receipt.get("status").and_then(Value::as_i64) != Some(409) {
        add(format!(
            "status is {:?}, not the 409 refusal",
            receipt.get("status")
        ));
    }
    if !receipt.get("refusal_class").is_some_and(non_empty) {
        add("records no refusal_class".to_owned());
    }
    if !receipt.get("reason").is_some_and(non_empty) {
        add("records no refusal reason".to_owned());
    }
    if !toolkit.is_empty() && !tool.is_empty() {
        match manifests.iter().find(|manifest| manifest.key == toolkit) {
            None => add(format!(
                "toolkit {toolkit:?} is not a seed/toolkits manifest"
            )),
            Some(manifest) => {
                let declared = manifest.tools.iter().any(|entry| {
                    let canonical = format!("{toolkit}.{}", entry.key);
                    canonical.as_str() == tool || entry.action == tool
                });
                if !declared {
                    add(format!(
                        "tool {tool:?} is not a declared tool of toolkit {toolkit:?}"
                    ));
                }
            }
        }
    }
    match receipt.get("probe_receipt").and_then(Value::as_str) {
        Some(probe_ref) if !probe_ref.trim().is_empty() => {
            if !probe_ref.ends_with(OUTAGE_PROBE) {
                add(format!(
                    "probe_receipt {probe_ref:?} is not the outage probe receipt"
                ));
            }
        }
        _ => add("records no probe_receipt reference".to_owned()),
    }
    let unreachable = probe
        .get("toolkits")
        .and_then(Value::as_array)
        .and_then(|rows| {
            let mut fallback = None;
            for row in rows {
                if row.get("probe").and_then(Value::as_str) != Some("unreachable") {
                    continue;
                }
                let disabled = row
                    .get("bindings_disabled")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                if disabled < 1 {
                    continue;
                }
                if !toolkit.is_empty() && row.get("key").and_then(Value::as_str) == Some(toolkit) {
                    return Some(row);
                }
                if fallback.is_none() {
                    fallback = Some(row);
                }
            }
            fallback
        });
    match unreachable {
        None => add(
            "the outage probe receipt records no unreachable toolkit whose bindings were disabled"
                .to_owned(),
        ),
        Some(row) => {
            let probe_toolkit = row.get("key").and_then(Value::as_str).unwrap_or("");
            if !toolkit.is_empty() && probe_toolkit != toolkit {
                add(format!(
                    "probe unreachable toolkit is {probe_toolkit:?}, not {toolkit:?}"
                ));
            }
            if let Some(named) = receipt.get("probe_toolkit").and_then(Value::as_str)
                && named != probe_toolkit
            {
                add(format!(
                    "probe_toolkit is {named:?}, not the probe's {probe_toolkit:?}"
                ));
            }
            if let Some(disabled) = receipt
                .get("probe_bindings_disabled")
                .and_then(Value::as_i64)
            {
                let actual = row
                    .get("bindings_disabled")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                if disabled != actual {
                    add(format!(
                        "probe_bindings_disabled is {disabled}, not the probe's {actual}"
                    ));
                }
            }
        }
    }
    problems
}

/// Clause (a): for every published toolkit, one live probe and one live-call receipt. The probe
/// is one `tools.probe` run over the catalogue; the call is one file per toolkit so its absence
/// names the toolkit that is unproved.
#[test]
fn every_published_toolkit_carries_a_live_probe_and_one_live_call() {
    let days = dated_dirs();
    assert!(
        !days.is_empty(),
        "no dated gate run under {}: a probe receipt is required",
        live_dir().display()
    );
    let mut published = 0;
    for manifest in manifests().expect("the embedded toolkit manifests parse") {
        if manifest.status != "published" {
            continue;
        }
        // T7 (#958): an internal toolkit has no HTTP destination. Its tools are the engine's own
        // cluster actions, dispatched by the broker; "live" for it is the served action route
        // itself, required by `every_internal_published_toolkit_carries_a_serve_route_receipt`
        // below (#2312) — never skipped by the gate.
        if manifest.destination.as_deref() == Some("internal") {
            continue;
        }
        published += 1;
        let live = days.iter().any(|day| {
            read_json_if_present(&day.join("01-probe.json")).is_some_and(|probe| {
                probe
                    .get("toolkits")
                    .and_then(serde_json::Value::as_array)
                    .unwrap_or_else(|| {
                        panic!(
                            "{}/01-probe.json has no toolkits array: {probe}",
                            day.display()
                        )
                    })
                    .iter()
                    .any(|row| {
                        row.get("key").and_then(serde_json::Value::as_str)
                            == Some(manifest.key.as_str())
                            && row.get("probe").and_then(serde_json::Value::as_str) == Some("live")
                    })
            })
        });
        assert!(
            live,
            "published toolkit {:?} has no live probe in any dated gate run under {}",
            manifest.key,
            live_dir().display()
        );

        let mut call_problems: Vec<String> = Vec::new();
        let mut called = false;
        for day in &days {
            let problems = external_call_problems(manifest, day);
            if problems.is_empty() {
                called = true;
                break;
            }
            if call_problems.is_empty()
                || call_problems
                    .iter()
                    .all(|problem| problem.contains("no non-empty live-call receipt"))
            {
                call_problems = problems;
            }
        }
        assert!(
            called,
            "published toolkit {:?} has no content-verified live-call receipt in any dated gate run under {}: {}",
            manifest.key,
            live_dir().display(),
            call_problems.join("; ")
        );
    }
    assert!(
        published > 0,
        "the manifests declare no published toolkit; the gate would be vacuous"
    );

    // Negative fixtures: a hollow object, an arbitrary object, an error/refusal document, a
    // wrong tool and a mismatched request are refused naming the toolkit.
    let embedded = manifests().expect("the embedded toolkit manifests parse");
    let coding = embedded
        .iter()
        .find(|manifest| manifest.key == "coding")
        .expect("coding manifest");
    let hollow = external_receipt_problems(coding, &json!({}), None, None);
    assert!(
        hollow
            .iter()
            .any(|problem| problem.contains("coding") && problem.contains("non-empty JSON object")),
        "an empty receipt must be refused naming coding: {hollow:?}"
    );
    let arbitrary = external_receipt_problems(
        coding,
        &json!({"foo": 1}),
        Some(
            &json!({"input": {"run_id": "r", "tool": "coding.jobs_create", "input": {"kind": "check", "input": {}}}}),
        ),
        None,
    );
    assert!(
        arbitrary.iter().any(|problem| problem.contains("coding")
            && problem.contains("destination answer has no id")),
        "an arbitrary object must be refused as missing destination-answer evidence: {arbitrary:?}"
    );
    let error_doc = external_receipt_problems(coding, &json!({"error": "boom"}), None, None);
    assert!(
        error_doc
            .iter()
            .any(|problem| problem.contains("coding") && problem.contains("error/refusal")),
        "an error document must be refused naming coding: {error_doc:?}"
    );
    let speech = embedded
        .iter()
        .find(|manifest| manifest.key == "speech")
        .expect("speech manifest");
    let wrong_tool = external_receipt_problems(
        speech,
        &json!({
            "audio_base64": "UklGRg==",
            "duration_sec": 1.0,
            "format": "wav",
            "document": {"content_type": "audio/wav"}
        }),
        Some(
            &json!({"input": {"run_id": "r", "tool": "coding.jobs_get", "input": {"text": "hello"}}}),
        ),
        None,
    );
    assert!(
        wrong_tool
            .iter()
            .any(|problem| problem.contains("speech")
                && problem.contains("recorded request names tool")),
        "a receipt for another toolkit/tool must be refused naming speech: {wrong_tool:?}"
    );
    let webscraper = embedded
        .iter()
        .find(|manifest| manifest.key == "webscraper")
        .expect("webscraper manifest");
    let scraped = json!({
        "status": "completed",
        "error": null,
        "html_content": "<html>Example</html>",
        "url": "https://example.com",
        "final_url": "https://example.com/",
        "metadata": {"status_code": 200}
    });
    let good_input = json!({"input": {"run_id": "r", "tool": "webscraper.url_fetch", "input": {"url": "https://example.com"}}});
    let good = external_receipt_problems(webscraper, &scraped, Some(&good_input), None);
    assert!(
        good.is_empty(),
        "a valid webscraper receipt must pass: {good:?}"
    );
    let bad_input = json!({"input": {"run_id": "r", "tool": "webscraper.url_fetch", "input": {"url": "https://other.example"}}});
    let mismatch = external_receipt_problems(webscraper, &scraped, Some(&bad_input), None);
    assert!(
        mismatch
            .iter()
            .any(|problem| problem.contains("webscraper") && problem.contains("does not match")),
        "a mismatched request input must be refused naming webscraper: {mismatch:?}"
    );
}

/// The scale receipts the T14 gate relies on and the direction each proves: a scale-down
/// moves the replicas to zero, a scale-up or restore moves them back above zero.
const SCALE_RECEIPTS: [(&str, &str); 4] = [
    ("23-scale-zero.log", "scale-down"),
    ("24-scale-up.log", "scale-up"),
    ("29-scale-restore.log", "scale-restore"),
    ("34-scale-restore-2.log", "scale-restore"),
];

/// Parse one structured `scientific_processor` scale receipt and validate the fields the T14
/// gate needs: the deployment, the replica count before, the replica count after and the exact
/// command executed. A hollow one-line `deployment.apps/scientific-processor scaled` log is
/// refused and the refusal names the missing replica counts and command.
fn scale_receipt_problems(text: &str, direction: &str) -> Vec<String> {
    let mut fields: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    let mut problems = Vec::new();
    let deployment = fields.get("deployment").map(String::as_str).unwrap_or("");
    if deployment.is_empty() {
        problems.push("missing deployment (the deployment name)".to_owned());
    } else if !deployment.contains("scientific-processor") {
        problems.push(format!(
            "deployment {deployment:?} does not name scientific-processor"
        ));
    }
    let before = fields
        .get("replicas_before")
        .and_then(|value| value.parse::<u64>().ok());
    let after = fields
        .get("replicas_after")
        .and_then(|value| value.parse::<u64>().ok());
    if before.is_none() {
        problems.push("missing replicas_before (replica count before)".to_owned());
    }
    if after.is_none() {
        problems.push("missing replicas_after (replica count after)".to_owned());
    }
    let command = fields.get("command").map(String::as_str).unwrap_or("");
    if command.is_empty() {
        problems.push("missing command (the exact command executed)".to_owned());
    } else {
        if !command.contains("scale") || !command.contains("scientific-processor") {
            problems.push(format!(
                "command {command:?} does not name the scientific-processor scale operation"
            ));
        }
        if let Some(after) = after
            && !(command.contains(&format!("--replicas={after}"))
                || command.contains(&format!("--replicas {after}")))
        {
            problems.push(format!(
                "command {command:?} does not carry the recorded replicas_after {after}"
            ));
        }
    }
    if let (Some(before), Some(after)) = (before, after) {
        match direction {
            "scale-down" => {
                if !(before > 0 && after == 0) {
                    problems.push(format!(
                        "scale-down must move replicas to zero (before {before}, after {after})"
                    ));
                }
            }
            "scale-up" | "scale-restore" => {
                if !(before == 0 && after > 0) {
                    problems.push(format!(
                        "{direction} must move replicas back above zero (before {before}, after {after})"
                    ));
                }
            }
            other => problems.push(format!("unknown scale direction {other:?}")),
        }
    }
    problems
}

/// Read one scale receipt and panic naming every problem it carries.
fn assert_scale_receipt(path: &Path, direction: &str) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("missing receipt {}: {error}", path.display()));
    let problems = scale_receipt_problems(&text, direction);
    assert!(
        problems.is_empty(),
        "scale receipt {} is not valid for {direction}: {}",
        path.display(),
        problems.join("; ")
    );
}

/// Clauses (b), (c) and (d): the scientific scale receipt, the zero-use report, and the outage
/// unbind that refuses a call before any network dispatch.
#[test]
fn the_scale_zero_use_and_outage_receipts_exist() {
    let live = live_dir();
    for (name, direction) in SCALE_RECEIPTS {
        assert_scale_receipt(&live.join(name), direction);
    }
    for name in ["32-probe-outage-2.json", "33-call-outage-2.json"] {
        let path = live.join(name);
        let bytes = std::fs::metadata(&path)
            .unwrap_or_else(|error| panic!("missing receipt {}: {error}", path.display()))
            .len();
        assert!(
            bytes > 0,
            "receipt {} is empty; an absence is not a pass",
            path.display()
        );
    }

    let embedded = manifests().expect("the embedded toolkit manifests parse");
    let days = dated_dirs();
    let usage_path = days
        .iter()
        .map(|day| day.join("02b-zero-use-after.json"))
        .find(|path| path.is_file())
        .unwrap_or_else(|| {
            panic!(
                "no checked-in zero-use report (02b-zero-use-after.json) in any dated gate run under {}",
                live_dir().display()
            )
        });
    let usage = read_json(&usage_path);
    let problems = zero_use_problems(embedded, &usage);
    assert!(
        problems.is_empty(),
        "{}: {}",
        usage_path.display(),
        problems.join("; ")
    );

    // Negative fixtures: an incomplete report and a malformed row each name the toolkit/tool/field.
    let mut incomplete = usage.clone();
    incomplete["rows"]
        .as_array_mut()
        .expect("rows")
        .retain(|row| row["toolkit"] != "webscraper");
    let missing = zero_use_problems(embedded, &incomplete);
    assert!(
        missing.iter().any(|problem| problem.contains("webscraper")),
        "a missing published toolkit must be named: {missing:?}"
    );
    let mut malformed = usage.clone();
    let row = malformed["rows"]
        .as_array_mut()
        .expect("rows")
        .first_mut()
        .expect("row");
    let _ = row.as_object_mut().expect("row").remove("owner");
    let malformed_problems = zero_use_problems(embedded, &malformed);
    assert!(
        malformed_problems
            .iter()
            .any(|problem| problem.contains("owner")),
        "a missing row field must be named: {malformed_problems:?}"
    );
    let mut inconsistent = usage.clone();
    let zero_row = inconsistent["rows"]
        .as_array_mut()
        .expect("rows")
        .iter_mut()
        .find(|row| row["calls"].as_i64() == Some(0))
        .expect("a zero-use row");
    zero_row["zero_use"] = json!(false);
    let inconsistent_problems = zero_use_problems(embedded, &inconsistent);
    assert!(
        inconsistent_problems
            .iter()
            .any(|problem| problem.contains("inconsistent")),
        "inconsistent zero_use must be refused: {inconsistent_problems:?}"
    );
    let mut no_window = usage.clone();
    let _ = no_window
        .as_object_mut()
        .expect("report")
        .remove("window_days");
    let no_window_problems = zero_use_problems(embedded, &no_window);
    assert!(
        no_window_problems
            .iter()
            .any(|problem| problem.contains("window_days")),
        "a missing window must be refused: {no_window_problems:?}"
    );

    // Clause 4: the structured 409 tools.call refusal tied to the outage probe.
    let probe = read_json(&live_dir().join(OUTAGE_PROBE));
    let outage_path = days
        .iter()
        .map(|day| day.join("33-call-outage-2.json"))
        .find(|path| path.is_file())
        .unwrap_or_else(|| {
            panic!(
                "clause-4 outage call receipt (33-call-outage-2.json) is missing from every dated gate run under {}",
                live_dir().display()
            )
        });
    let outage = read_json(&outage_path);
    let outage_problems = outage_call_problems(embedded, &outage, &probe);
    assert!(
        outage_problems.is_empty(),
        "{}: {}",
        outage_path.display(),
        outage_problems.join("; ")
    );

    // Negative fixtures: empty, plain non-structured, wrong toolkit/tool and no-409 are refused.
    let empty = outage_call_problems(embedded, &Value::Null, &probe);
    assert!(
        empty.iter().any(|problem| problem.contains("clause-4")),
        "an empty outage receipt must name clause-4 evidence: {empty:?}"
    );
    let plain_problems = outage_call_problems(
        embedded,
        &json!({"plain": "error: tools.call refused (409)"}),
        &probe,
    );
    assert!(
        plain_problems
            .iter()
            .any(|problem| problem.contains("schema")),
        "a hollow plain object must be refused: {plain_problems:?}"
    );
    let mut wrong_tool = outage.clone();
    wrong_tool["toolkit"] = json!("coding");
    wrong_tool["tool"] = json!("coding.jobs_get");
    let wrong = outage_call_problems(embedded, &wrong_tool, &probe);
    assert!(
        wrong
            .iter()
            .any(|problem| problem.contains("coding") && problem.contains("probe")),
        "a wrong toolkit/tool must be named: {wrong:?}"
    );
    let mut no_409 = outage.clone();
    no_409["status"] = json!(500);
    let no_409_problems = outage_call_problems(embedded, &no_409, &probe);
    assert!(
        no_409_problems
            .iter()
            .any(|problem| problem.contains("409")),
        "a receipt without the 409 refusal must be refused: {no_409_problems:?}"
    );
}

/// The lean4 toolkit (#1729): the 2026-12-07 gate run proves the tenant credential answers
/// through the engine and the toolkit declares published.
///
/// The measured cause of the 2026-12-06 refusal (the sealed token had aged past its 60-minute
/// mint; a fresh licences mint answers 200) is recorded on the issue, and these receipts are the
/// same call path after that mint — a committed receipt cannot silently age out the way a live
/// probe can.
///
/// @verify=t14-lean4-entitlement-diagnosed
/// @verify=t14-lean4-live-call
/// @verify=t14-lean4-published
#[test]
fn the_lean4_toolkit_carries_its_2026_12_07_receipts() {
    let dir = live_dir().join("2026-12-07");
    let probe = read_json(&dir.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("lean4"))
        .unwrap_or_else(|| panic!("the 2026-12-07 probe receipt names no lean4 row: {probe}"));
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the lean4 probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the lean4 probe did not answer 200: {row}"
    );

    let call = read_json(&dir.join("14-call-lean4.json"));
    assert_eq!(
        call.get("valid").and_then(serde_json::Value::as_bool),
        Some(true),
        "the live call did not return the prover's valid document: {call}"
    );
    assert!(
        call.get("stdout")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|text| text.contains("Nat")),
        "the prover's answer does not carry the elaborated type: {call}"
    );
    let envelope = read_json(&dir.join("14-call-lean4-envelope.json"));
    assert!(
        envelope
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {envelope}"
    );

    let lean4 = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "lean4")
        .expect("the lean4 manifest is embedded");
    assert_eq!(
        lean4.status.as_str(),
        "published",
        "the lean4 manifest is not published"
    );
}

/// #1767: the discovery toolkit is published in the seed, and the 2026-12-07 run
/// proves both halves — the probe answered the destination and one recorded
/// `discovery.search` carried the engine's request id.
///
/// @verify=discovery-toolkit-published
/// @verify=discovery-publish-receipt-read
/// @verify=discovery-publish-receipt-is-raw
#[test]
fn the_discovery_toolkit_is_published_with_its_dated_receipts() {
    let day = live_dir().join("2026-12-07");
    let probe = read_json(&day.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .expect("the probe file has a toolkits array")
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("discovery"))
        .expect("the dated run names the discovery toolkit");
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the discovery probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the discovery probe did not answer 200: {row}"
    );

    let call = read_json(&day.join("14-call-discovery.json"));
    assert!(
        call.get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the recorded search carries no engine request id: {call}"
    );
    assert!(
        call.get("output")
            .and_then(|output| output.get("results"))
            .and_then(serde_json::Value::as_array)
            .is_some_and(|results| !results.is_empty()),
        "the recorded search returned no works: {call}"
    );

    // The publication is proved by the receipt, not by the seed's own claim: the
    // pre-merge publish recorded `draft`, and the post-merge one (2026-12-07, the
    // deployed image carrying the published seed) records the row as published.
    // The receipt is the engine's own `toolkits.publish` response, unmodified.
    let publish = read_json(&day.join("14-publish-discovery.json"));
    assert!(
        publish
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the publish receipt carries no engine request id: {publish}"
    );
    let row = publish
        .get("output")
        .and_then(|output| output.get("toolkits"))
        .and_then(serde_json::Value::as_array)
        .expect("the publish receipt carries the toolkit rows")
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("discovery"))
        .expect("the publish receipt names the discovery toolkit");
    assert_eq!(
        row.get("status").and_then(serde_json::Value::as_str),
        Some("published"),
        "the publish receipt does not show the toolkit published: {row}"
    );

    let discovery = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "discovery")
        .expect("the discovery manifest is embedded");
    assert_eq!(
        discovery.status.as_str(),
        "published",
        "the discovery manifest is not published"
    );
}

/// #2312 P1.1 — an internal toolkit is proved by the serve route's own answer, never skipped.
///
/// T7 (#958) gave an internal toolkit no HTTP destination: the engine dispatches its tools, so
/// "live" for it is the served action route itself. Its receipt is the `tools.call` response
/// envelope (`request_id`, `duration_ms`, `output`) checked in beside the external toolkits'
/// receipts, with the request that produced it. A published internal toolkit without one fails
/// here — the clause is not vacuous.
///
/// @verify=t14-ops-serve-receipt-required
#[test]
fn every_internal_published_toolkit_carries_a_serve_route_receipt() {
    let days = dated_dirs();
    assert!(
        !days.is_empty(),
        "no dated gate run under {}: a serve-route receipt is required",
        live_dir().display()
    );
    let mut internal = 0;
    for manifest in manifests().expect("the embedded toolkit manifests parse") {
        if manifest.status != "published" {
            continue;
        }
        if manifest.destination.as_deref() != Some("internal") {
            continue;
        }
        internal += 1;
        let proved = days.iter().any(|day| {
            let Some(receipt) =
                read_json_if_present(&day.join(format!("14-call-{}.json", manifest.key)))
            else {
                return false;
            };
            let Some(object) = receipt.as_object() else {
                panic!(
                    "{}/14-call-{}.json is not a JSON object: {receipt}",
                    day.display(),
                    manifest.key
                );
            };
            if object.is_empty() {
                return false;
            }
            let serve_route = receipt.get("route").and_then(serde_json::Value::as_str)
                == Some("serve")
                && receipt.get("action").and_then(serde_json::Value::as_str) == Some("tools.call");
            let envelope = receipt
                .get("request_id")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|id| !id.is_empty())
                && receipt
                    .get("duration_ms")
                    .and_then(serde_json::Value::as_u64)
                    .is_some()
                && receipt
                    .get("output")
                    .and_then(serde_json::Value::as_object)
                    .is_some_and(|output| !output.is_empty());
            let request =
                read_json_if_present(&day.join(format!("14-call-{}-input.json", manifest.key)))
                    .is_some_and(|input| {
                        let tool = input
                            .pointer("/input/tool")
                            .and_then(serde_json::Value::as_str);
                        let run = input
                            .pointer("/input/run_id")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|id| !id.is_empty());
                        run && manifest.tools.iter().any(|candidate| {
                            tool.is_some_and(|name| {
                                name == candidate.action.as_str()
                                    || name
                                        == format!("{}.{}", manifest.key, candidate.key).as_str()
                            })
                        })
                    });
            serve_route && envelope && request
        });
        assert!(
            proved,
            "published internal toolkit {:?} has no serve-route receipt (14-call-{}.json and \
             -input.json) in any dated gate run under {}",
            manifest.key,
            manifest.key,
            live_dir().display()
        );
    }
    assert!(
        internal > 0,
        "the manifests declare no published internal toolkit; the clause would be vacuous"
    );
}

/// #2312 P1.2 — the recorded `ops` receipt is the serve route's own `ops.pods` tool answer
/// (the broker dispatches it to the `ops.k8s_pods` action).
///
/// The receipt is not a hand-written claim: it carries the engine's `request_id` and
/// `duration_ms`, and its output is the pods answer the served `tools.call` returned for the
/// request checked in beside it.
///
/// @verify=t14-ops-receipt-is-engine-answer
#[test]
fn the_recorded_ops_receipt_is_the_serve_routes_own_answer() {
    let days = dated_dirs();
    let receipt = days
        .iter()
        .find_map(|day| read_json_if_present(&day.join("14-call-ops.json")))
        .expect("the recorded ops serve-route receipt exists");
    assert_eq!(
        receipt.get("route").and_then(serde_json::Value::as_str),
        Some("serve"),
        "the ops receipt is not a serve-route receipt: {receipt}"
    );
    assert_eq!(
        receipt.get("action").and_then(serde_json::Value::as_str),
        Some("tools.call"),
        "the ops receipt was not produced through the broker: {receipt}"
    );
    assert!(
        receipt
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the ops receipt carries no engine request id: {receipt}"
    );
    assert!(
        receipt
            .get("duration_ms")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the ops receipt carries no engine duration: {receipt}"
    );
    assert_eq!(
        receipt
            .pointer("/output/namespace")
            .and_then(serde_json::Value::as_str),
        Some("conveyor"),
        "the ops receipt did not answer the bound namespace: {receipt}"
    );
    assert_eq!(
        receipt
            .pointer("/output/resource")
            .and_then(serde_json::Value::as_str),
        Some("pods"),
        "the ops receipt is not the pods answer: {receipt}"
    );
    assert!(
        receipt
            .pointer("/output/count")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the ops receipt carries no pods count: {receipt}"
    );

    let input = days
        .iter()
        .find_map(|day| read_json_if_present(&day.join("14-call-ops-input.json")))
        .expect("the recorded ops request exists");
    assert_eq!(
        input
            .pointer("/input/tool")
            .and_then(serde_json::Value::as_str),
        Some("ops.pods"),
        "the recorded request did not call the ops.pods tool: {input}"
    );
    assert_eq!(
        input
            .pointer("/input/input/label_selector")
            .and_then(serde_json::Value::as_str),
        Some("app=conveyor"),
        "the recorded request lost its input: {input}"
    );
    assert!(
        input
            .pointer("/input/run_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the recorded request names no run: {input}"
    );
}

/// The `unlimited_svg` toolkit (#1746's follow-on, #2530): the 2026-12-13 run proves the
/// destination answers its health path and one render was made, and the manifest declares
/// published.
///
/// The named probe reads `latest_toolkit` whatever its status, so it was measurable while the row
/// was still draft; the render went through the deployed action route because the admin CLI
/// refuses external actions. Both receipts are the engine's own output. The post-merge
/// `toolkits.publish` + probe is the row's proof, exactly as for webscraper on 2026-12-06.
///
/// @verify=svg-toolkit-published
/// @verify=svg-toolkit-probe-live
/// @verify=svg-live-call
#[test]
fn the_unlimited_svg_toolkit_carries_its_2026_12_13_receipts() {
    let dir = live_dir().join("2026-12-13");
    let probe = read_json(&dir.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("unlimited_svg"))
        .unwrap_or_else(|| panic!("the 2026-12-13 probe names no unlimited_svg row: {probe}"));
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the unlimited_svg probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the unlimited_svg probe did not answer 200: {row}"
    );

    let call = read_json(&dir.join("14-call-unlimited_svg.json"));
    assert!(
        call.get("svg")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|svg| svg.starts_with("<svg")),
        "the recorded render is not an SVG document: {call}"
    );
    assert!(
        call.get("bytes")
            .and_then(serde_json::Value::as_u64)
            .is_some_and(|bytes| bytes > 0),
        "the recorded render carries no byte count: {call}"
    );
    assert!(
        call.get("seconds")
            .and_then(serde_json::Value::as_f64)
            .is_some_and(|seconds| seconds > 0.0),
        "the recorded render carries no host duration: {call}"
    );
    assert_eq!(
        call.pointer("/document/content_type")
            .and_then(serde_json::Value::as_str),
        Some("image/svg+xml"),
        "the stored document is not an SVG: {call}"
    );

    let envelope = read_json(&dir.join("14-call-unlimited_svg-envelope.json"));
    assert!(
        envelope
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {envelope}"
    );
    assert!(
        envelope
            .get("duration_ms")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the live call carries no engine duration: {envelope}"
    );

    let input = read_json(&dir.join("14-call-unlimited_svg-input.json"));
    assert!(
        input
            .pointer("/input/document")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|document| !document.is_empty()),
        "the recorded request names no source document: {input}"
    );

    let manifest = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "unlimited_svg")
        .expect("the unlimited_svg manifest is embedded");
    assert_eq!(
        manifest.status.as_str(),
        "published",
        "the unlimited_svg manifest is not published"
    );
    assert!(
        manifest
            .tools
            .iter()
            .any(|tool| tool.key == "generate" && tool.action == "media.generate_svg"),
        "the published toolkit no longer binds generate to media.generate_svg: {manifest:?}"
    );
}

/// #3136 OPSP1.2 — the T14 receipt check refuses a hollow scale receipt and names the missing
/// replica counts and command; a structured receipt with the fields passes.
///
/// @verify=OPSP1.2
#[test]
fn the_scale_receipt_checker_refuses_a_hollow_one_line_receipt() {
    let hollow = "deployment.apps/scientific-processor scaled\n";
    let problems = scale_receipt_problems(hollow, "scale-down");
    let joined = problems.join("; ");
    assert!(
        joined.contains("missing replicas_before")
            && joined.contains("missing replicas_after")
            && joined.contains("missing command"),
        "the refusal names the missing replica counts and command: {joined}"
    );
    assert!(
        scale_receipt_problems("", "scale-down")
            .join("; ")
            .contains("missing replicas_before"),
        "an empty receipt is refused"
    );

    let good = "deployment: deployment.apps/scientific-processor\n\
namespace: scientific-processor\n\
replicas_before: 1\n\
replicas_after: 0\n\
command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=0\n";
    assert_eq!(
        scale_receipt_problems(good, "scale-down"),
        Vec::<String>::new(),
        "a structured scale-down receipt passes"
    );
    assert!(
        !scale_receipt_problems(good, "scale-up").is_empty(),
        "a scale-down receipt is refused as a scale-up"
    );
    let restore = "deployment: deployment.apps/scientific-processor\n\
replicas_before: 0\n\
replicas_after: 1\n\
command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=1\n";
    assert_eq!(
        scale_receipt_problems(restore, "scale-restore"),
        Vec::<String>::new(),
        "a structured restore receipt passes"
    );
}

/// conveyor#3178 — the `github` toolkit is published with its 2026-12-21 dated receipts: the
/// named probe answered live at HTTP 200 (toolkit v1) and one live `github.issues_get` read
/// returned issue 3178 through the deployed action route; the coding toolkit's probe also
/// answered live at v8.
///
/// @verify=t14-github-toolkit-published
#[test]
fn the_github_toolkit_is_published_with_its_2026_12_21_receipts() {
    let dir = live_dir().join("2026-12-21");
    let probe = read_json(&dir.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("github"))
        .unwrap_or_else(|| panic!("the 2026-12-21 probe names no github row: {probe}"));
    assert_eq!(
        row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the github probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(serde_json::Value::as_u64),
        Some(200),
        "the github probe did not answer 200: {row}"
    );
    assert_eq!(
        row.get("toolkit_version")
            .and_then(serde_json::Value::as_u64),
        Some(1),
        "the github probe did not name the pinned version: {row}"
    );
    assert_eq!(
        row.get("service").and_then(serde_json::Value::as_str),
        Some("coding"),
        "the github toolkit dispatches to the coding gateway: {row}"
    );

    let coding_probe = read_json(&dir.join("02-probe-coding.json"));
    let coding_row = coding_probe
        .get("toolkits")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{} has no toolkits array: {coding_probe}", dir.display()))
        .iter()
        .find(|row| row.get("key").and_then(serde_json::Value::as_str) == Some("coding"))
        .unwrap_or_else(|| {
            panic!("the 2026-12-21 coding probe names no coding row: {coding_probe}")
        });
    assert_eq!(
        coding_row.get("probe").and_then(serde_json::Value::as_str),
        Some("live"),
        "the coding probe is not live: {coding_row}"
    );
    assert_eq!(
        coding_row
            .get("http_status")
            .and_then(serde_json::Value::as_u64),
        Some(200),
        "the coding probe did not answer 200: {coding_row}"
    );

    let call = read_json(&dir.join("14-call-github.json"));
    assert_eq!(
        call.pointer("/output/number")
            .and_then(serde_json::Value::as_u64),
        Some(3178),
        "the live call did not return issue 3178: {call}"
    );
    assert!(
        call.pointer("/output/title")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|title| title.contains("GitHub gateway")),
        "the live call returned the wrong issue: {call}"
    );
    assert_eq!(
        call.pointer("/output/state")
            .and_then(serde_json::Value::as_str),
        Some("open"),
        "the live read did not return the open issue: {call}"
    );
    assert!(
        call.get("duration_ms")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the live call carries no engine duration: {call}"
    );

    let input = read_json(&dir.join("14-call-github-input.json"));
    assert_eq!(
        input
            .pointer("/input/op")
            .and_then(serde_json::Value::as_str),
        Some("issues_get"),
        "the recorded request is not a least-privilege read: {input}"
    );
    assert_eq!(
        input
            .pointer("/input/repo")
            .and_then(serde_json::Value::as_str),
        Some("nonagenticai/conveyor"),
        "the recorded request names the registered repository: {input}"
    );
    assert_eq!(
        input
            .pointer("/input/issue_number")
            .and_then(serde_json::Value::as_u64),
        Some(3178),
        "the recorded request lost its issue number: {input}"
    );

    let envelope = read_json(&dir.join("14-call-github-envelope.json"));
    assert!(
        envelope
            .get("request_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {envelope}"
    );

    let manifest = manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key.as_str() == "github")
        .expect("the github manifest is embedded");
    assert_eq!(
        manifest.status.as_str(),
        "published",
        "the github manifest is not published"
    );
    assert!(
        manifest
            .tools
            .iter()
            .any(|tool| tool.key == "issues_get" && tool.action == "github.issues_get"),
        "the published toolkit no longer binds issues_get to github.issues_get: {manifest:?}"
    );
}
