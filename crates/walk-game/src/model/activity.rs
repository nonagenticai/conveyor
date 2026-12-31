//! A position can share a job with other positions. Attribute runs to that job only.
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug, Deserialize)]
pub struct Run {
    pub id: String,
    job_binding_id: Option<String>,
    pub status: String,
    pub attempt: i64,
    pub created_at: String,
    pub executor_kind: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub error_class: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Call {
    id: Option<String>,
    run_id: Option<String>,
    pub tool: String,
    pub status: String,
    pub latency_ms: i64,
    pub toolkit_version: i64,
}

#[derive(Deserialize)]
struct Page<T> {
    items: Vec<T>,
    next_cursor: Option<String>,
}

pub fn runs(page: Value, job: &str) -> Result<Vec<Run>, serde_json::Error> {
    let page: Page<Run> = serde_json::from_value(page)?;
    Ok(page
        .items
        .into_iter()
        .filter(|r| {
            !job.is_empty()
                && r.job_binding_id.as_deref() == Some(job)
                && !r.id.is_empty()
                && r.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        .collect())
}

pub fn calls(page: Value, run: &str) -> Result<Vec<Call>, serde_json::Error> {
    let page: Page<Call> = serde_json::from_value(page)?;
    Ok(page
        .items
        .into_iter()
        .filter(|c| !run.is_empty() && c.run_id.as_deref() == Some(run))
        .collect())
}

/// A bounded call sample for comparing runs. Keep no input, evidence,
/// credential or output data. Versions remain distinct even for the same name.
#[derive(Debug, Default)]
pub struct CallSample {
    pub count: usize,
    pub succeeded: usize,
    pub pending: usize,
    pub more: bool,
    pub uses: std::collections::BTreeMap<(String, i64), usize>,
    latency: u64,
    timed: usize,
}

impl CallSample {
    pub const LIMIT: usize = 20;

    pub fn read(value: Value, id: &str) -> Result<Self, serde_json::Error> {
        let page: Page<Call> = serde_json::from_value(value)?;
        let mut sample = Self {
            more: page.next_cursor.is_some_and(|s| !s.is_empty()),
            ..Self::default()
        };
        for call in page
            .items
            .into_iter()
            .filter(|c| !id.is_empty() && c.run_id.as_deref() == Some(id))
        {
            if sample.count == Self::LIMIT {
                sample.more = true;
                break;
            }
            sample.count += 1;
            sample.succeeded += usize::from(call.status == "ok");
            sample.pending += usize::from(call.status == "pending");
            *sample
                .uses
                .entry((call.tool, call.toolkit_version))
                .or_default() += 1;
            if call.status != "pending"
                && let Ok(ms) = u64::try_from(call.latency_ms)
            {
                sample.latency = sample.latency.saturating_add(ms);
                sample.timed += 1;
            }
        }
        Ok(sample)
    }

    pub fn average_ms(&self) -> Option<f64> {
        (self.timed > 0).then_some(self.latency as f64 / self.timed as f64)
    }
}

/// A shareable pointer into a ledger. Never serialize the raw call or its payload.
#[derive(Clone, Debug, serde::Serialize, Deserialize, PartialEq)]
pub struct CallReference {
    pub run_id: String,
    pub call_id: String,
    pub tool: String,
    pub toolkit_version: i64,
}

impl CallReference {
    pub fn valid(&self) -> bool {
        let id = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        };
        id(&self.run_id)
            && id(&self.call_id)
            && !self.tool.is_empty()
            && self.tool.len() <= 256
            && self
                .tool
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    }

    pub fn label(&self) -> String {
        format!(
            "{} v{} · run {} · call {}",
            self.tool, self.toolkit_version, self.run_id, self.call_id
        )
    }
}

impl Call {
    pub fn reference(&self, run: &Run) -> Option<CallReference> {
        if self.run_id.as_ref() != Some(&run.id) {
            return None;
        }
        let link = CallReference {
            run_id: run.id.clone(),
            call_id: self.id.clone()?,
            tool: self.tool.clone(),
            toolkit_version: self.toolkit_version,
        };
        link.valid().then_some(link)
    }

    /// Build a reviewable seat question from ledger identifiers only.
    pub fn question(&self, run: &Run) -> Option<String> {
        let link = self.reference(run)?;
        let question = match self.status.as_str() {
            "ok" => "How did this result affect the next step?",
            "pending" => "What are we waiting for?",
            "refused" => "What prevented this call from being allowed?",
            _ => "What went wrong and what should we check next?",
        };
        Some(format!("{question}\n{}", link.label()))
    }

    /// A ledger entry is a suggestion, never a grant or a source of reusable input.
    pub fn can_prepare(&self, run: &Run) -> bool {
        run.status == "running"
            && self.run_id.as_deref() == Some(&run.id)
            && self.status == "ok"
            && self
                .tool
                .split_once('.')
                .is_some_and(|(kit, op)| !kit.is_empty() && !op.is_empty())
    }
}

#[derive(serde::Deserialize)]
pub struct Grant {
    job_binding_id: Option<String>,
    enabled: bool,
    pub toolkit_key: String,
    pub toolkit_version: i64,
    pub effect_ceiling: String,
}

pub fn job_grants(value: Value, job: &str) -> Result<(Vec<Grant>, bool), serde_json::Error> {
    let page: Page<Grant> = serde_json::from_value(value)?;
    let partial = page.items.len() == 200 || page.next_cursor.is_some();
    Ok((
        page.items
            .into_iter()
            .filter(|g| g.enabled && !job.is_empty() && g.job_binding_id.as_deref() == Some(job))
            .collect(),
        partial,
    ))
}

#[derive(Clone, Deserialize)]
pub struct Operation {
    pub toolkit: String,
    pub toolkit_version: i64,
    pub tool: String,
    pub effect: String,
    status: String,
    pub summary: Option<String>,
}

impl Operation {
    pub fn name(&self) -> String {
        format!("{}.{}", self.toolkit, self.tool)
    }

    pub fn contract_hint(&self, detail: &Value) -> Option<String> {
        if detail["toolkit"] != self.toolkit
            || detail["toolkit_version"] != self.toolkit_version
            || detail["tool"] != self.tool
            || detail["effect"] != self.effect
            || detail["status"] != "published"
        {
            return None;
        }
        let schema = detail.get("input_schema")?;
        let required = schema["required"].as_array();
        let Some(properties) = schema["properties"].as_object() else {
            return Some(format!(
                "Expected {} input. No field hints available.",
                schema["type"].as_str().unwrap_or("JSON")
            ));
        };
        let fields = properties
            .iter()
            .map(|(key, field)| {
                let kind = field["type"].as_str().unwrap_or("JSON");
                let mark = if required.is_some_and(|r| r.iter().any(|k| k == key)) {
                    "required"
                } else {
                    "optional"
                };
                format!("{key} ({kind}, {mark})")
            })
            .collect::<Vec<_>>();
        Some(if fields.is_empty() {
            "No named input fields.".into()
        } else {
            fields.join(", ")
        })
    }
}

/// Suggestions only. A more specific run binding or operation allowlist may override these.
pub fn operations(
    page: Value,
    grants: &[Grant],
) -> Result<(Vec<Operation>, Option<String>), serde_json::Error> {
    let page: Page<Operation> = serde_json::from_value(page)?;
    let rank = |effect: &str| {
        ["read", "write", "spend", "destructive"]
            .iter()
            .position(|e| *e == effect)
    };
    let mut matches = page
        .items
        .into_iter()
        .filter(|op| {
            op.status == "published"
                && !op.tool.is_empty()
                && !op.toolkit.is_empty()
                && grants.iter().any(|g| {
                    g.toolkit_key == op.toolkit
                        && g.toolkit_version == op.toolkit_version
                        && rank(&op.effect)
                            .zip(rank(&g.effect_ceiling))
                            .is_some_and(|(effect, max)| effect <= max)
                })
        })
        .collect::<Vec<_>>();
    matches.sort_by_cached_key(|op| (op.name(), op.toolkit_version));
    Ok((matches, page.next_cursor))
}

pub fn latest_jobs(
    value: Value,
) -> Result<std::collections::BTreeMap<String, Run>, serde_json::Error> {
    let page: Page<Run> = serde_json::from_value(value)?;
    let mut jobs = std::collections::BTreeMap::new();
    for run in page.items {
        if let Some(job) = run.job_binding_id.clone().filter(|s| !s.is_empty()) {
            jobs.entry(job).or_insert(run);
        }
    }
    Ok(jobs)
}

/// Only offer a guided editor for compact object contracts. Leave optional
/// booleans as JSON so an untouched checkbox never changes omission to false.
pub fn input_fields(schema: &Value) -> Option<Vec<crate::ui::schema::FieldSpec>> {
    use crate::ui::schema::{FieldKind, fields_from_schema};
    let properties = schema["properties"].as_object()?;
    if schema["type"] != "object"
        || !(1..=8).contains(&properties.len())
        || ["oneOf", "anyOf", "allOf", "$ref", "if", "patternProperties"]
            .iter()
            .any(|key| schema.get(key).is_some())
        || schema["required"].as_array().is_some_and(|keys| {
            keys.iter()
                .any(|key| !properties.contains_key(key.as_str().unwrap_or_default()))
        })
    {
        return None;
    }
    let mut fields = fields_from_schema(schema);
    for field in &mut fields {
        if field.name == "submit"
            || field.name.is_empty()
            || field.name.len() > 64
            || !field
                .name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        {
            return None;
        }
        let property = &properties[&field.name];
        if matches!(field.kind, FieldKind::Boolean) && !field.required
            || !property["type"].is_string()
            || property["enum"]
                .as_array()
                .is_some_and(|opts| opts.len() > 8 || opts.iter().any(|opt| !opt.is_string()))
        {
            field.kind = FieldKind::Json;
        }
        field.label = field.label.chars().take(50).collect();
        if field.required {
            field.label.push_str(" *");
        }
        if field.kind == FieldKind::Json {
            field.label.push_str(" (JSON)");
        }
        field.hint = field.hint.chars().take(100).collect();
    }
    Some(fields)
}

/// Only expose the broker's returned document and diagnostics. In particular
/// a pending call's resume token is not output to inspect or reuse.
pub fn tool_document(mut envelope: Value) -> Option<Value> {
    let source = envelope.as_object_mut()?;
    let mut document = serde_json::Map::new();
    for key in [
        "data", "checks", "next", "error", "errors", "detail", "message",
    ] {
        if let Some(value) = source.remove(key)
            && (key == "data" || !(value.is_null() || value.as_array().is_some_and(Vec::is_empty)))
        {
            document.insert(key.into(), value);
        }
    }
    match document.len() {
        0 => None,
        1 if document.contains_key("data") => document.remove("data"),
        _ => Some(Value::Object(document)),
    }
}

pub const RESULT_ROWS: usize = 3;
const RESULT_CHARS: usize = 240;

#[derive(Clone, Copy, Debug)]
pub enum Inspect {
    Open(usize),
    Up,
    Raw,
    Browse,
    Previous,
    Next,
}

/// One copy of the broker's size-capped result. Each level stores only a child
/// ordinal, which works for arbitrary keys (including empty strings and "/").
/// The JSON view retains byte boundaries instead of cloning every page.
pub struct ToolResult {
    document: Value,
    path: Vec<usize>,
    start: usize,
    raw: Option<JsonPages>,
}

struct JsonPages {
    text: String,
    offsets: Vec<usize>,
    page: usize,
}

impl JsonPages {
    fn new(text: String) -> Self {
        let offsets = text
            .char_indices()
            .step_by(RESULT_CHARS)
            .map(|(i, _)| i)
            .collect();
        Self {
            text,
            offsets,
            page: 0,
        }
    }

    fn slice(&self) -> &str {
        let end = self
            .offsets
            .get(self.page + 1)
            .copied()
            .unwrap_or(self.text.len());
        &self.text[self.offsets[self.page]..end]
    }
}

fn child(value: &Value, index: usize) -> Option<(String, &Value)> {
    match value {
        Value::Array(values) => Some((format!("Row {}", index + 1), values.get(index)?)),
        Value::Object(map) => map.iter().nth(index).map(|(key, value)| {
            (
                if key.is_empty() {
                    "\"\"".into()
                } else {
                    excerpt(key, 20)
                },
                value,
            )
        }),
        _ => None,
    }
}

/// Labels are single-line previews. Full JSON pages preserve all characters.
pub fn excerpt(value: &str, limit: usize) -> String {
    let mut chars = value.chars();
    let mut text: String = chars
        .by_ref()
        .take(limit)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if chars.next().is_some() {
        text.push_str("...");
    }
    text
}

pub fn summary(value: &Value) -> String {
    match value {
        Value::Object(m) => format!("{} fields", m.len()),
        Value::Array(a) => format!("{} rows", a.len()),
        Value::String(s) => format!("\"{}\"", excerpt(s, 22)),
        other => other.to_string(),
    }
}

fn count(value: &Value) -> usize {
    match value {
        Value::Array(a) => a.len(),
        Value::Object(m) => m.len(),
        _ => 0,
    }
}

impl ToolResult {
    pub fn new(document: Value) -> Self {
        let mut result = Self {
            document,
            path: vec![],
            start: 0,
            raw: None,
        };
        // Open a long flat report directly in the existing paged reader.
        // Nested results open on the field or row index.
        if count(&result.document) == 0
            || result.document.as_object().is_some_and(|map| {
                map.values().all(|v| !v.is_array() && !v.is_object())
                    && map
                        .values()
                        .any(|v| v.as_str().is_some_and(|s| s.chars().nth(180).is_some()))
            })
        {
            result.raw = Some(JsonPages::new(result.document.to_string()));
        }
        result
    }

    pub fn current(&self) -> &Value {
        self.path
            .iter()
            .fold(&self.document, |parent, &i| child(parent, i).unwrap().1)
    }

    pub fn location(&self) -> String {
        let mut value = &self.document;
        let mut label = "Result".to_string();
        for &index in &self.path {
            (label, value) = child(value, index).unwrap();
        }
        if self.path.is_empty() {
            label
        } else {
            format!("Level {} / {label}", self.path.len())
        }
    }

    pub fn at_root(&self) -> bool {
        self.path.is_empty()
    }

    pub fn text(&self) -> Option<&str> {
        self.raw.as_ref().map(JsonPages::slice)
    }

    pub fn can_browse(&self) -> bool {
        count(self.current()) != 0
    }

    pub fn pages(&self) -> (usize, usize) {
        if let Some(raw) = &self.raw {
            (raw.page + 1, raw.offsets.len())
        } else {
            (
                self.start / RESULT_ROWS + 1,
                count(self.current()).div_ceil(RESULT_ROWS),
            )
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = (usize, String, &Value)> {
        let parent = self.current();
        (self.start..self.start + RESULT_ROWS)
            .filter_map(move |i| child(parent, i).map(|(key, value)| (i, key, value)))
    }

    pub fn navigate(&mut self, action: Inspect) {
        match action {
            Inspect::Open(i) => {
                if self.raw.is_some()
                    || !(self.start..self.start + RESULT_ROWS).contains(&i)
                    || i >= count(self.current())
                {
                    return;
                }
                self.path.push(i);
                self.start = 0;
                if !self.can_browse() {
                    self.raw = Some(JsonPages::new(self.current().to_string()));
                }
            }
            Inspect::Up => {
                if let Some(index) = self.path.pop() {
                    self.start = index / RESULT_ROWS * RESULT_ROWS;
                    self.raw = None;
                }
            }
            Inspect::Raw => {
                self.raw = Some(JsonPages::new(self.current().to_string()));
            }
            Inspect::Browse if self.can_browse() => self.raw = None,
            Inspect::Browse => {}
            Inspect::Previous | Inspect::Next => {
                let (page, total) = self.pages();
                let next = match action {
                    Inspect::Previous if page > 1 => page - 2,
                    Inspect::Next if page < total => page,
                    _ => return,
                };
                if let Some(raw) = &mut self.raw {
                    raw.page = next;
                } else {
                    self.start = next * RESULT_ROWS;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn history_excludes_other_jobs_unbound_runs_and_invalid_routes() {
        let row = |id: &str, job: Option<&str>| json!({"id":id,"job_binding_id":job,"status":"running","attempt":1,"created_at":"today"});
        let page = json!({"items":[row("other",Some("y")),row("unbound",None),row("../bad",Some("x")),row("run-1",Some("x"))]});
        let found = runs(page, "x").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "run-1");
        assert!(runs(json!({}), "x").is_err());
    }

    #[test]
    fn question_identifies_one_call_without_copying_its_payload() {
        let mut run: Run = serde_json::from_value(
            json!({"id":"r","status":"failed","attempt":1,"created_at":"today"}),
        )
        .unwrap();
        let mut call: Call = serde_json::from_value(json!({"id":"c-2","run_id":"r","status":"check_failed","tool":"models.check","toolkit_version":3,"latency_ms":10,"input":"private","evidence":"confidential"})).unwrap();
        assert_eq!(
            call.question(&run).unwrap(),
            "What went wrong and what should we check next?\nmodels.check v3 · run r · call c-2"
        );
        run.id = "different".into();
        assert!(call.question(&run).is_none());
        run.id = "r".into();
        call.id = None;
        assert!(call.question(&run).is_none());
    }

    #[test]
    fn only_a_success_on_the_selected_running_job_can_seed_a_form() {
        let mut run: Run = serde_json::from_value(
            json!({"id":"a","status":"running","attempt":1,"created_at":"today"}),
        )
        .unwrap();
        let row = |id: &str, status: &str| json!({"run_id":id,"status":status,"tool":"docs.find","toolkit_version":3,"latency_ms":10,"input":{"secret":"unused"}});
        let found = calls(
            json!({"items":[row("b","ok"),row("a","refused"),row("a","ok")]}),
            "a",
        )
        .unwrap();
        assert_eq!(found.len(), 2);
        assert!(!found[0].can_prepare(&run));
        assert!(found[1].can_prepare(&run));
        run.status = "succeeded".into();
        assert!(!found[1].can_prepare(&run));
    }

    #[test]
    fn only_the_newest_run_per_bound_job_supplies_a_status() {
        let row = |job: Option<&str>, status: &str| json!({"id":"run","job_binding_id":job,"status":status,"attempt":1,"created_at":"today"});
        let jobs = latest_jobs(json!({"items":[row(None,"failed"),row(Some("x"),"running"),row(Some("x"),"failed"),row(Some("y"),"succeeded")]})).unwrap();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs["x"].status, "running");
        assert_eq!(jobs["y"].status, "succeeded");
    }

    #[test]
    fn discovery_respects_version_ceiling_and_publication() {
        let grant = |id: &str, ceiling: &str| json!({"job_binding_id":id,"toolkit_key":"docs","toolkit_version":2,"enabled":true,"effect_ceiling":ceiling});
        let (grants, _) = job_grants(
            json!({"items":[grant("x","write"),grant("y","destructive")]}),
            "x",
        )
        .unwrap();
        let op = |version: i64, effect: &str, status: &str| json!({"toolkit":"docs","toolkit_version":version,"tool":"pages.add","effect":effect,"status":status});
        let (ops,cursor)=operations(json!({"items":[op(3,"read","published"),op(2,"read","retired"),op(2,"spend","published"),op(2,"unknown","published"),op(2,"write","published")],"next_cursor":"more"}),&grants).unwrap();
        assert_eq!(ops.len(), 1);
        assert_eq!(cursor.as_deref(), Some("more"));
        assert_eq!(ops[0].name(), "docs.pages.add");
        let mut detail = op(2, "write", "published");
        detail["input_schema"] =
            json!({"properties":{"title":{"type":"string"}},"required":["title"]});
        assert_eq!(
            ops[0].contract_hint(&detail).unwrap(),
            "title (string, required)"
        );
        detail["toolkit_version"] = json!(4);
        assert!(ops[0].contract_hint(&detail).is_none());
    }
}
#[cfg(test)]
mod editor_tests {
    use super::*;
    use crate::ui::form::{FieldValue, validate};
    use serde_json::json;

    #[test]
    fn typed_input_keeps_nested_values_and_omits_unspecified_flags() {
        let fields = input_fields(&json!({"type":"object","properties":{
            "input":{"type":"object"},"limit":{"type":"integer","minimum":1},
            "publish":{"type":"boolean"}},"required":["limit","input"]}))
        .unwrap();
        let mut values = std::collections::BTreeMap::from([
            (
                "input".into(),
                FieldValue::Text(r#"{"filter":[1,2]}"#.into()),
            ),
            ("limit".into(), FieldValue::Text("0".into())),
        ]);
        assert!(validate(&fields, &values).is_err());
        values.insert("limit".into(), FieldValue::Text("3".into()));
        assert_eq!(
            validate(&fields, &values).unwrap(),
            json!({"input":{"filter":[1,2]},"limit":3})
        );
    }

    #[test]
    fn ambiguous_contracts_keep_the_whole_json_editor() {
        for schema in [
            json!({"type":"array"}),
            json!({"type":"object","properties":{"submit":{}}}),
            json!({"type":"object","properties":{"name":{}},"required":["id"]}),
        ] {
            assert!(input_fields(&schema).is_none());
        }
    }
}
#[cfg(test)]
mod result_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn back_restores_the_parent_page_and_raw_mode_keeps_the_selected_row() {
        let mut view = ToolResult::new(json!({"rows":[
            {"id":"one"}, {"id":"two"}, {"id":"three"}, {"id":"four","name":"Fourth"}
        ]}));
        view.navigate(Inspect::Open(0));
        assert_eq!(view.pages(), (1, 2));
        view.navigate(Inspect::Open(3));
        assert!(view.current().is_array(), "off-page controls are ignored");
        view.navigate(Inspect::Next);
        assert_eq!(view.entries().count(), 1);
        view.navigate(Inspect::Open(3));
        assert!(view.location().contains("Row 4"));
        view.navigate(Inspect::Raw);
        assert_eq!(
            serde_json::from_str::<Value>(view.text().unwrap()).unwrap(),
            *view.current()
        );
        view.navigate(Inspect::Browse);
        view.navigate(Inspect::Open(1));
        assert_eq!(view.text(), Some("\"Fourth\""));
        view.navigate(Inspect::Up);
        view.navigate(Inspect::Up);
        assert_eq!(view.pages(), (2, 2));
        view.navigate(Inspect::Up);
        assert!(view.at_root());
    }

    #[test]
    fn raw_pages_round_trip_unicode_and_escaped_control_characters() {
        let data = json!({"rows":"—🍵\n\"".repeat(300),"tail":"Finished"});
        let mut view = ToolResult::new(data.clone());
        let mut assembled = String::new();
        loop {
            let part = view.text().unwrap();
            assert!(part.chars().count() <= RESULT_CHARS);
            assembled.push_str(part);
            let (page, pages) = view.pages();
            if page == pages {
                break;
            }
            view.navigate(Inspect::Next);
        }
        assert_eq!(assembled, data.to_string());
        view.navigate(Inspect::Next);
        assert!(view.text().unwrap().contains("Finished"));
        view.navigate(Inspect::Browse);
        assert_eq!(view.entries().count(), 2);
    }

    #[test]
    fn deeply_nested_unusual_keys_and_empty_containers_are_inspectable() {
        let mut value = json!({"": [], "a/b~":{}, "z":null});
        for _ in 0..96 {
            value = json!([value]);
        }
        let mut view = ToolResult::new(value);
        for _ in 0..96 {
            view.navigate(Inspect::Open(0));
        }
        for (i, expected) in ["[]", "{}", "null"].into_iter().enumerate() {
            view.navigate(Inspect::Open(i));
            assert_eq!(view.text(), Some(expected));
            view.navigate(Inspect::Browse);
            assert!(!view.can_browse());
            view.navigate(Inspect::Up);
        }
    }

    #[test]
    fn broker_metadata_and_pending_tokens_stay_out_of_results() {
        assert!(tool_document(json!({"status":"pending","resume_token":"secret"})).is_none());
        assert_eq!(
            tool_document(json!({"status":"ok","data":false,"next":[],"checks":[]})),
            Some(Value::Bool(false))
        );
        let doc = tool_document(json!({
            "status":"error","data":null,"errors":[{"field":"id","message":"Missing"}],
            "checks":["contract"],"resume_token":"secret","credential_alias":"alias"
        }))
        .unwrap();
        assert_eq!(
            doc,
            json!({"data":null,"errors":[{"field":"id","message":"Missing"}],"checks":["contract"]})
        );
    }
}
