//! The signed-out demo data source: the canned catalogue answers the client shows when nobody
//! is signed in, plus the four write actions the demo models.
//!
//! Pure `serde`/`std` — no wasm imports — so this module and its unit test build and run
//! natively. The envelopes are embedded at compile time; the first read parses them once into
//! a thread-local store, and [`submit`] mutates that store so a following [`read_output`] sees
//! the write.

pub mod brief;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The programme the bundled dashboard was written for.
const SAMPLE_PROGRAMME: &str = "22222222-2222-4222-8222-222222222222";

thread_local! {
    /// Action name (`portfolios.list`, …) -> whole envelope (`{"output":{"items":[...]}}`).
    static OUTPUTS: RefCell<Option<BTreeMap<String, Value>>> = const { RefCell::new(None) };
    /// The raw `projects.boards.json` body, parsed on first use.
    static BOARDS: RefCell<Option<Value>> = const { RefCell::new(None) };
    /// The demo decisions created through `decisions.create` (no file backs this list).
    static DECISIONS: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
    /// Deterministic id source for the uuid-shaped demo ids.
    static ID_COUNTER: Cell<u64> = const { Cell::new(0) };
}

/// The whole envelope for one action (`{"output":{"items":[...]}}`), or None if the demo does not know it.
pub fn read_output(action: &str) -> Option<Value> {
    OUTPUTS.with(|slot| {
        let mut slot = slot.borrow_mut();
        store_mut(&mut slot).get(action).cloned()
    })
}

/// The rows of one bundled collection.
fn collection(action: &str) -> Vec<Value> {
    read_output(action)
        .and_then(|mut envelope| match envelope["output"]["items"].take() {
            Value::Array(rows) => Some(rows),
            _ => None,
        })
        .unwrap_or_default()
}

fn workspace() -> Value {
    parse_demo(include_str!("../../../data/demo/workspace.json"))
}

/// Every id the samples hold for one route parameter. The routes, the detail reads and the
/// tests all ask here, so a parameter has exactly one source.
pub fn record_ids(template: &str, param: &str) -> Vec<String> {
    let ids = |rows: Vec<Value>| {
        rows.iter()
            .filter_map(|row| row["id"].as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    let bundled = |key: &str| ids(workspace()[key].as_array().cloned().unwrap_or_default());
    let fixed = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    match (param, template) {
        ("tool", _) => fixed(&brief::TOOLS),
        ("tab", _) => fixed(&["cases", "runs", "audits"]),
        ("card_id", "/studio/edit/:card_id") => fixed(&brief::EDITS),
        ("card_id", _) => bundled("cards"),
        ("project_id", _) => bundled("projects"),
        ("board_id", _) => workspace()["boards"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| row["board"]["id"].as_str().map(str::to_owned))
            .collect(),
        ("run_id", "/evals/benchmarks/run/:run_id") => ids(collection("benchmark_runs.get")),
        _ => detail_action(template)
            .map(|action| ids(collection(action)))
            .unwrap_or_default(),
    }
}

/// The detail read that owns a single-record template.
fn detail_action(template: &str) -> Option<&'static str> {
    Some(match template {
        "/portfolio/:programme_id" => "programmes.list",
        "/build/process-map/:map_id" => "process_maps.get",
        "/build/processes/:process_id" => "processes.get",
        "/design/models/:model_id" => "models.get",
        "/design/requirements/:id" => "requirements.get",
        "/evals/:eval_id" | "/evals/:eval_id/:tab" => "evals.get",
        "/meetings/:id" => "meetings.get",
        "/organisation/positions/:id" => "positions.get",
        "/runs/:run_id" => "runs.get",
        "/storyboards/:id" => "storyboards.get",
        _ => return None,
    })
}

/// Whether the samples hold the record a route names. A route without a parameter names none.
/// A work package must also belong to the project it is opened under.
pub fn known(template: &str, params: &BTreeMap<String, String>) -> bool {
    params
        .iter()
        .all(|(param, id)| record_ids(template, param).contains(id))
        && belongs(params)
}

/// Whether a card named beside a project is on one of that project's boards.
fn belongs(params: &BTreeMap<String, String>) -> bool {
    let (Some(project), Some(card)) = (params.get("project_id"), params.get("card_id")) else {
        return true;
    };
    project_cards(&workspace(), project)
        .iter()
        .any(|row| row["id"] == card.as_str())
}

fn project_cards(sample: &Value, project: &str) -> Vec<Value> {
    let boards: Vec<&Value> = sample["boards"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| &row["board"])
        .filter(|board| board["project_id"] == project)
        .collect();
    sample["cards"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|card| boards.iter().any(|board| board["id"] == card["board_id"]))
        .cloned()
        .collect()
}

/// What a read says when the samples cannot answer it: a route naming an unknown record says
/// which one, so a mistyped or tenant link never looks like an empty sample.
pub fn missing(params: &BTreeMap<String, String>) -> String {
    if params.is_empty() {
        return "No local sample covers this read.".to_owned();
    }
    let ids: Vec<&str> = params.values().map(String::as_str).collect();
    format!("No local sample record matches “{}”.", ids.join(" / "))
}

/// The catalog list a missing record's page points back to.
pub fn list_route(template: &str) -> String {
    match template {
        "/board/:board_id" | "/card/:card_id" => return "/boards".to_owned(),
        "/build/process-map/:map_id" => return "/build/process-map".to_owned(),
        _ => {}
    }
    let screens = crate::destinations::screens::load();
    let mut parent = template;
    while let Some((head, _)) = parent.rsplit_once('/') {
        parent = head;
        if !parent.contains(':') && screens.iter().any(|screen| screen.path == parent) {
            return parent.to_owned();
        }
    }
    "/".to_owned()
}

/// Search only the bundled records and only the text the hit can display.
/// Never route a demo query through the platform bridge.
pub fn search(query: &str) -> Vec<Value> {
    use crate::model::search as model;
    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    for (action, arm, kind) in [
        ("requirements.list", "governed_asset", "requirement"),
        ("governed_assets.list", "governed_asset", "asset"),
        (
            "architecture.repository_search",
            "governed_asset",
            "artifact",
        ),
        ("", "card", "card"),
        ("catalogues.list", "catalogue_entry", "catalogue"),
        ("job_catalogue.list", "catalogue_entry", "job"),
    ] {
        let rows = if arm == "card" {
            workspace()["cards"].as_array().cloned().unwrap_or_default()
        } else {
            collection(action)
        };
        for row in rows {
            let hit = json!({
                "entity_type": arm, "id": row["id"],
                "kind": row.get("card_type_code").or_else(||row.get("artifact_kind")).and_then(Value::as_str).unwrap_or(kind),
                "title": row.get("title").or_else(||row.get("name")),
                "key": row.get("key").or_else(||row.get("id")), "status": row["status"],
            });
            let text =
                format!("{} {}", model::hit_title(&hit), model::hit_detail(&hit)).to_lowercase();
            if needle.split_whitespace().all(|word| text.contains(word)) {
                hits.push(hit);
                if hits.len() == 50 {
                    return hits;
                }
            }
        }
    }
    hits
}

/// Keep the bundled collection intact for list views. A detail view receives
/// just its selected row, both at the root and through the table's items key.
pub fn read_for_route(action: &str, params: &BTreeMap<String, String>) -> Option<Value> {
    // Never attach one parent's related samples to a deep link for another.
    for (param, template) in [
        ("board_id", ""),
        ("project_id", ""),
        ("programme_id", "/portfolio/:programme_id"),
    ] {
        if params
            .get(param)
            .is_some_and(|id| !record_ids(template, param).contains(id))
        {
            return None;
        }
    }
    if !belongs(params) {
        return None;
    }
    let project = params.get("project_id");
    let programme = params.get("programme_id");
    match action {
        "boards.get" => {
            let view = read_get(&format!("/api/boards/{}", params.get("board_id")?))?;
            return Some(json!({"output": {"board": view["board"], "items": view["lists"]}}));
        }
        "programmes.get" => return select("programmes.list", "id", programme?),
        "metrics.programme" => return programme_metrics(programme),
        "positions.chart" => {
            let mut envelope = read_output(action)?;
            let (kind, scope) = match (project, programme) {
                (Some(id), _) => ("project", Some(id)),
                (_, Some(id)) => ("programme", Some(id)),
                _ => ("tenant", None),
            };
            let output = &mut envelope["output"];
            output["scope_kind"] = json!(kind);
            for key in ["nodes", "items"] {
                retain(&mut output[key], |row| {
                    row["scope_kind"] == kind
                        && scope.is_none_or(|id| row["scope_id"] == id.as_str())
                });
            }
            return Some(envelope);
        }
        "raci.matrix" => {
            let mut envelope = read_output(action)?;
            if let Some(id) = project.or(programme) {
                retain(&mut envelope["output"]["rows"], |row| {
                    row["subject_id"] == id.as_str()
                });
            }
            return Some(envelope);
        }
        _ => {}
    }
    if params.is_empty() {
        return read_output(action);
    }
    let selector = match action {
        "process_maps.get" => ("map_id", "id"),
        "processes.get" => ("process_id", "id"),
        "models.get" => ("model_id", "id"),
        "evals.get" => ("eval_id", "id"),
        "benchmark_runs.get" | "runs.get" => ("run_id", "id"),
        "meetings.get" | "requirements.get" | "positions.get" | "storyboards.get" => ("id", "id"),
        "cards.spec_get" => ("card_id", "card_id"),
        _ => {
            // Collections belong to the selected record, even when empty.
            let (param, field) = match action {
                "runs.list" | "approvals.list" => ("card_id", "card_id"),
                "model_views.list" => ("model_id", "model_id"),
                "trace_links.list" => ("id", "from_id"),
                "authority.list" => ("id", "position_id"),
                "eval_cases.list" | "eval_runs.list" | "eval_audits.list" => ("eval_id", "eval_id"),
                "wbs.list" | "baselines.list" | "registers.list" => ("project_id", "project_id"),
                "positions.list" => ("project_id", "scope_id"),
                "benefits.list" | "tranches.list" | "programmes.stream_list" => {
                    ("programme_id", "programme_id")
                }
                _ => return read_output(action),
            };
            let mut envelope = read_output(action)?;
            let id = params.get(param)?;
            retain(&mut envelope["output"]["items"], |row| {
                row[field] == id.as_str()
            });
            return Some(envelope);
        }
    };
    let (param, field) = selector;
    select(action, field, params.get(param)?)
}

/// One bundled row, at the root and as the table's only item.
fn select(action: &str, field: &str, id: &str) -> Option<Value> {
    let mut row = collection(action)
        .into_iter()
        .find(|row| row[field] == id)?;
    row["items"] = json!([row]);
    Some(json!({"output": row}))
}

fn retain(rows: &mut Value, keep: impl Fn(&Value) -> bool) {
    if let Some(rows) = rows.as_array_mut() {
        rows.retain(keep);
    }
}

/// The measured dashboard belongs to one sample programme. Any other programme reports what
/// its own bundled benefits and tranches say, and no runs or risks.
fn programme_metrics(programme: Option<&String>) -> Option<Value> {
    let mut envelope = read_output("metrics.programme")?;
    let Some(id) = programme.filter(|id| *id != SAMPLE_PROGRAMME) else {
        return Some(envelope);
    };
    let of = |action: &str| {
        let mut rows = collection(action);
        rows.retain(|row| row["programme_id"] == id.as_str());
        rows
    };
    let tranches: Vec<Value> = of("tranches.list")
        .iter()
        .map(|row| json!({"number": row["number"], "state": row["state"], "decision": null}))
        .collect();
    let output = envelope["output"].as_object_mut()?;
    for value in output.values_mut() {
        *value = match value {
            Value::Array(_) => json!([]),
            Value::Number(_) => json!(0),
            _ => value.take(),
        };
    }
    output.insert("planned".into(), json!(of("benefits.list").len()));
    output.insert("tranches".into(), json!(tranches));
    if let Some(rework) = output.get_mut("rework").and_then(Value::as_object_mut) {
        for value in rework.values_mut().filter(|value| value.is_number()) {
            *value = json!(0);
        }
    }
    Some(envelope)
}

/// One sample project in the contract's own field names. The bundled workspace stores its
/// delivery phase under `meta.phase`; the server answers `phase_code` at the top of the project.
fn project_row(row: &Value) -> Value {
    let mut project = row.clone();
    if project.get("phase_code").is_none_or(Value::is_null)
        && let Some(phase) = row.pointer("/meta/phase").cloned()
    {
        project["phase_code"] = phase;
    }
    project
}

/// The raw GET body for a catalog `get` path (e.g. "/api/projects?limit=50&include=boards" -> projects.boards.json).
pub fn read_get(path: &str) -> Option<Value> {
    let path_only = path.split('?').next()?.trim_matches('/');
    let parts: Vec<_> = path_only.split('/').collect();
    if parts.as_slice() == ["api", "projects"] && path.contains("include=boards") {
        return BOARDS.with(|slot| {
            let mut slot = slot.borrow_mut();
            Some(
                slot.get_or_insert_with(|| {
                    parse_demo(include_str!("../../../data/demo/projects.boards.json"))
                })
                .clone(),
            )
        });
    }
    let sample = workspace();
    let find = |key: &str, id: &str| {
        sample[key]
            .as_array()?
            .iter()
            .find(|row| row["id"] == id || row["board"]["id"] == id)
            .cloned()
    };
    match parts.as_slice() {
        ["api", "projects"] => {
            let projects: Vec<Value> = sample["projects"]
                .as_array()
                .into_iter()
                .flatten()
                .map(project_row)
                .collect();
            Some(json!({"items":projects}))
        }
        ["api", "projects", id] => {
            let project = project_row(&find("projects", id)?);
            Some(json!({"project":project,"cards":project_cards(&sample, id)}))
        }
        ["api", "boards", id] => find("boards", id),
        ["api", "boards", id, "cards"] => {
            find("boards", id)?;
            let mut cards = sample["cards"].clone();
            retain(&mut cards, |card| card["board_id"] == *id);
            Some(json!({"items":cards}))
        }
        ["api", "cards", id] => Some(json!({"card":find("cards", id)?})),
        ["api", "issues"] => Some(json!({"items":sample["issues"]})),
        _ => None,
    }
}

/// A describe-shaped answer: {"input": <JSON schema object>, "effect": "write"} for the actions the demo models.
pub fn describe(action: &str) -> Option<Value> {
    let (properties, required) = match action {
        "job_releases.publish" => (
            json!({ "version": { "type": "string" } }),
            json!(["version"]),
        ),
        "decisions.create" => (
            json!({
                "title": { "type": "string" },
                "body": { "type": "string" }
            }),
            json!(["title", "body"]),
        ),
        "decisions.update" => (
            json!({
                "id": { "type": "string" },
                "title": { "type": "string" }
            }),
            json!(["id", "title"]),
        ),
        "runs.create" => (
            json!({ "card_id": { "type": "string" } }),
            json!(["card_id"]),
        ),
        _ => return None,
    };
    Some(json!({
        "input": {
            "type": "object",
            "properties": properties,
            "required": required
        },
        "effect": "write"
    }))
}

/// Apply a demo write to the in-memory store. Ok carries the created/updated record; Err
/// carries one honest sentence.
pub fn submit(action: &str, input: &Value) -> Result<Value, String> {
    match action {
        "job_releases.publish" => {
            let seed = format!(
                "{}:{}",
                input_text(input, &["job_id", "job", "id", "job_catalogue_id"]),
                input_text(input, &["version"])
            );
            let row = json!({
                "release_hash": hex64(&seed),
                "status": "published",
                "version": 1
            });
            push_item("job_releases.list", &row);
            Ok(json!({ "items": [row] }))
        }
        "decisions.create" => {
            let row = json!({
                "id": uuid_like(&format!("decision-{}", next_counter())),
                "title": input.get("title").cloned().unwrap_or(json!("")),
                "version": 1
            });
            DECISIONS.with(|slot| slot.borrow_mut().push(row.clone()));
            Ok(row)
        }
        "decisions.update" => {
            let id = input.get("id").and_then(Value::as_str).unwrap_or("");
            let mut found = None;
            DECISIONS.with(|slot| {
                let mut list = slot.borrow_mut();
                if let Some(row) = list
                    .iter_mut()
                    .find(|row| row.get("id").and_then(Value::as_str) == Some(id))
                {
                    if let Some(title) = input.get("title") {
                        row["title"] = title.clone();
                    }
                    let next = row.get("version").and_then(Value::as_u64).unwrap_or(0) + 1;
                    row["version"] = json!(next);
                    found = Some(row.clone());
                }
            });
            found.ok_or_else(|| "No demo decision has that id.".to_string())
        }
        "runs.create" => {
            let row = json!({
                "id": uuid_like(&format!("run-{}", next_counter())),
                "card_id": input.get("card_id").and_then(Value::as_str).unwrap_or(""),
                "attempt": 1,
                "status": "queued",
                "version": 1,
                "created_at": "2026-12-11T00:00:00Z"
            });
            push_item("runs.list", &row);
            let mut detail = row.clone();
            detail["run"] = row.clone();
            push_item("runs.get", &detail);
            Ok(row)
        }
        _ => Err(format!("The demo does not model {action}.")),
    }
}

/// The parsed action store, built on first use.
fn store_mut(slot: &mut Option<BTreeMap<String, Value>>) -> &mut BTreeMap<String, Value> {
    slot.get_or_insert_with(build_store)
}

/// Parse one embedded demo document.
fn parse_demo(json: &str) -> Value {
    serde_json::from_str(json).expect("demo data is valid JSON")
}

fn build_store() -> BTreeMap<String, Value> {
    let mut store = BTreeMap::new();
    let mut insert = |action: &str, json: &str| {
        store.insert(action.to_string(), parse_demo(json));
    };
    insert(
        "portfolios.list",
        include_str!("../../../data/demo/portfolios.list.json"),
    );
    insert(
        "programmes.list",
        include_str!("../../../data/demo/programmes.list.json"),
    );
    insert(
        "portfolio.in_flight",
        include_str!("../../../data/demo/portfolio.in_flight.json"),
    );
    insert(
        "value_stream_budgets.list",
        include_str!("../../../data/demo/value_stream_budgets.list.json"),
    );
    insert(
        "stakeholders.list",
        include_str!("../../../data/demo/stakeholders.list.json"),
    );
    insert(
        "metrics.flow",
        include_str!("../../../data/demo/metrics.flow.json"),
    );
    insert(
        "positions.chart",
        include_str!("../../../data/demo/positions.chart.json"),
    );
    insert(
        "raci.matrix",
        include_str!("../../../data/demo/raci.matrix.json"),
    );
    insert(
        "benefits.list",
        include_str!("../../../data/demo/benefits.list.json"),
    );
    insert(
        "tranches.list",
        include_str!("../../../data/demo/tranches.list.json"),
    );
    insert(
        "metrics.programme",
        include_str!("../../../data/demo/metrics.programme.json"),
    );
    insert(
        "programmes.stream_list",
        include_str!("../../../data/demo/programmes.stream_list.json"),
    );
    insert(
        "catalogues.list",
        include_str!("../../../data/demo/catalogues.list.json"),
    );
    insert(
        "job_releases.list",
        include_str!("../../../data/demo/job_releases.list.json"),
    );
    insert(
        "job_bindings.list",
        include_str!("../../../data/demo/job_bindings.list.json"),
    );
    insert(
        "documents.list",
        include_str!("../../../data/demo/documents.list.json"),
    );
    insert(
        "job_catalogue.list",
        include_str!("../../../data/demo/job_catalogue.list.json"),
    );
    insert(
        "capability_agents.list",
        include_str!("../../../data/demo/capability_agents.list.json"),
    );
    insert(
        "approvals.list",
        include_str!("../../../data/demo/approvals.list.json"),
    );
    insert(
        "approval_policies.list",
        include_str!("../../../data/demo/approval_policies.list.json"),
    );
    insert(
        "ladder.list",
        include_str!("../../../data/demo/ladder.list.json"),
    );
    insert(
        "decision_policies.list",
        include_str!("../../../data/demo/decision_policies.list.json"),
    );
    insert(
        "runs.list",
        include_str!("../../../data/demo/runs.list.json"),
    );
    if let Some(chart) = store.get_mut("positions.chart") {
        chart["output"]["items"] = chart["output"]["nodes"].clone();
    }
    // Explicit, bundled examples only. Never infer a read or a grant from a route.
    for source in [
        include_str!("../../../data/demo/meridian.json"),
        include_str!("../../../data/demo/engineering.json"),
        include_str!("../../../data/demo/research.json"),
    ] {
        let samples: BTreeMap<String, Vec<Value>> =
            serde_json::from_str(source).expect("demo rows");
        for (action, rows) in samples {
            let mut output = if action.ends_with("get")
                || action.starts_with("ops.")
                || action == "workers.list"
            {
                rows[0].clone()
            } else {
                json!({})
            };
            output["items"] = Value::Array(rows);
            assert!(store.insert(action, json!({"output":output})).is_none());
        }
    }
    store
}

/// Append one row to the `output.items` array of an action's envelope.
fn push_item(action: &str, row: &Value) {
    OUTPUTS.with(|slot| {
        let mut slot = slot.borrow_mut();
        let store = store_mut(&mut slot);
        let envelope = store
            .entry(action.to_string())
            .or_insert_with(|| json!({ "output": { "items": [] } }));
        if let Some(items) = envelope
            .pointer_mut("/output/items")
            .and_then(|items| items.as_array_mut())
        {
            items.push(row.clone());
        }
    });
}

/// The first present field among `keys`, as a string (string values verbatim, others as JSON).
fn input_text(input: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(value) = input.get(*key) {
            return match value.as_str() {
                Some(text) => text.to_string(),
                None => value.to_string(),
            };
        }
    }
    String::new()
}

fn next_counter() -> u64 {
    ID_COUNTER.with(|counter| {
        let next = counter.get().wrapping_add(1);
        counter.set(next);
        next
    })
}

/// A 64-character lowercase-hex fold of `seed`: four salted FNV-1a passes.
fn hex64(seed: &str) -> String {
    let mut out = String::with_capacity(64);
    for i in 0..4 {
        out.push_str(&format!("{:016x}", fnv1a(format!("{seed}:{i}").as_bytes())));
    }
    out
}

/// A uuid-v4-shaped id derived deterministically from `seed` (counter-based, time-free).
fn uuid_like(seed: &str) -> String {
    let mut hex = String::with_capacity(64);
    for i in 0..4 {
        hex.push_str(&format!("{:016x}", fnv1a(format!("{seed}:{i}").as_bytes())));
    }
    let hex = &hex[..32];
    format!(
        "{}-{}-4{}-8{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..15],
        &hex[15..18],
        &hex[18..30]
    )
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Resolve catalog templates only against fictional references. No guest
/// deep link uses parameters from the currently open route.
pub fn sample_path(template: &str) -> String {
    template
        .split('/')
        .map(|segment| match segment {
            ":map_id" => "process-maps-813-1",
            ":process_id" => "processes-813-1",
            ":model_id" => "models-813-1",
            ":eval_id" => "evals-813-1",
            ":run_id" if template.starts_with("/evals/") => "baseline-813",
            ":run_id" => "a1b2c3d4-5e6f-4a7b-8c9d-0e1f2a3b4c5d",
            ":id" if template.starts_with("/design/requirements/") => "requirements-813-1",
            ":id" if template.starts_with("/meetings/") => "meetings-813-1",
            ":board_id" => "access",
            ":card_id" => "813",
            ":project_id" => "meridian",
            ":programme_id" => SAMPLE_PROGRAMME,
            ":id" if template.starts_with("/storyboards/") => "onboarding",
            ":id" if template.starts_with("/organisation/") => "lead",
            ":tool" => "storyboard",
            ":tab" => "cases",
            parameter if parameter.starts_with(':') => "sample",
            literal => literal,
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_demo_action_has_output_items() {
        let actions = [
            "portfolios.list",
            "programmes.list",
            "value_stream_budgets.list",
            "stakeholders.list",
            "benefits.list",
            "tranches.list",
            "programmes.stream_list",
            "catalogues.list",
            "job_catalogue.list",
            "job_releases.list",
            "job_bindings.list",
            "documents.list",
            "capability_agents.list",
            "approvals.list",
            "approval_policies.list",
            "ladder.list",
            "decision_policies.list",
            "runs.list",
        ];
        for action in actions {
            let envelope =
                read_output(action).unwrap_or_else(|| panic!("missing demo output for {action}"));
            let items = envelope
                .pointer("/output/items")
                .and_then(Value::as_array)
                .unwrap_or_else(|| panic!("{action} has no output.items array"));
            assert!(!items.is_empty(), "{action} has an empty items array");
        }

        let boards = read_get("/api/projects?limit=50&include=boards")
            .expect("the projects get body is known to the demo");
        let items = boards
            .get("items")
            .and_then(Value::as_array)
            .expect("the projects body has an items array");
        assert!(!items.is_empty(), "the projects boards list is empty");
    }

    #[test]
    fn publish_appends_and_unmodelled_is_an_error() {
        let len = |value: Value| value["output"]["items"].as_array().map_or(0, Vec::len);
        let before = len(read_output("job_releases.list").expect("releases output"));

        let publish = json!({ "job_id": "job-1", "version": "1" });
        let created = submit("job_releases.publish", &publish).expect("publish is modelled");
        let row = &created["items"][0];
        assert_eq!(row["status"].as_str(), Some("published"));
        let hash = row["release_hash"]
            .as_str()
            .expect("release_hash is a string");
        assert_eq!(hash.len(), 64);
        assert!(
            hash.chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        );

        let after = len(read_output("job_releases.list").expect("releases output"));
        assert_eq!(after, before + 1, "publish grows the releases list by one");

        assert!(submit("unmodelled.action", &json!({})).is_err());
    }

    #[test]
    fn missing_guest_references_never_substitute_another_record() {
        for path in [
            "/api/projects/wrong",
            "/api/boards/wrong",
            "/api/boards/wrong/cards?limit=200",
            "/api/cards/wrong",
        ] {
            assert!(read_get(path).is_none(), "{path}");
        }
        for (action, key) in [
            ("models.get", "model_id"),
            ("cards.spec_get", "card_id"),
            ("boards.get", "board_id"),
            ("wbs.list", "project_id"),
            ("programmes.get", "programme_id"),
            ("meetings.get", "id"),
            ("runs.get", "run_id"),
        ] {
            assert!(
                read_for_route(action, &BTreeMap::from([(key.into(), "wrong".into())])).is_none(),
                "{action}"
            );
        }
    }

    #[test]
    fn guest_detail_and_related_lists_follow_selection_without_mutating_the_catalog() {
        let catalog = read_output("models.list").unwrap();
        for row in &catalog["output"]["items"].as_array().unwrap()[..2] {
            let id = row["id"].as_str().unwrap();
            let params = BTreeMap::from([("model_id".into(), id.into())]);
            let detail = read_for_route("models.get", &params).unwrap();
            assert_eq!(detail["output"]["id"], id);
            assert_eq!(detail["output"]["items"], json!([row]));
            let views = read_for_route("model_views.list", &params).unwrap();
            assert_eq!(views["output"]["items"][0]["model_id"], id);
        }
        assert_eq!(read_output("models.list").unwrap(), catalog);
        assert_eq!(
            read_output("models.get").unwrap()["output"]["items"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn guest_cards_filter_history_and_new_runs_can_be_opened() {
        for id in ["813", "814"] {
            let card = read_get(&format!("/api/cards/{id}")).unwrap();
            assert_eq!(card["card"]["id"], id);
            let params = BTreeMap::from([("card_id".into(), id.into())]);
            let history = read_for_route("runs.list", &params).unwrap();
            let rows = history["output"]["items"].as_array().unwrap();
            assert!(!rows.is_empty());
            assert!(rows.iter().all(|row| row["card_id"] == id));
        }
        let created = submit("runs.create", &json!({"card_id":"814"})).unwrap();
        let params = BTreeMap::from([("run_id".into(), created["id"].as_str().unwrap().into())]);
        let detail = read_for_route("runs.get", &params).unwrap();
        assert_eq!(detail["output"]["run"], created);
    }

    #[test]
    fn library_opens_each_screen_without_borrowing_tenant_ids() {
        use crate::destinations::screens::{load, match_path};
        let catalog = load();
        for screen in &catalog {
            let path = sample_path(&screen.path);
            assert!(!path.contains(':'));
            let (found, params) = match_path(&catalog, &path).unwrap();
            assert_eq!(found.path, screen.path);
            assert!(known(&screen.path, &params), "{path}");
            if screen.read_specs().is_empty() && path != "/search" {
                assert!(
                    brief::brief(&screen.path, &params).is_some(),
                    "{}",
                    screen.path
                );
            }
        }
    }

    #[test]
    fn every_catalog_read_has_a_local_record() {
        use crate::destinations::screens::{load, match_path, resolve_path, row_value};
        let catalog = load();
        for screen in &catalog {
            let path = sample_path(&screen.path);
            let (_, params) = match_path(&catalog, &path).unwrap();
            for read in screen.read_specs() {
                let data = if read.is_action() {
                    read_for_route(&read.action, &params).map(|v| v["output"].clone())
                } else {
                    read.get
                        .as_deref()
                        .and_then(|get| resolve_path(get, &params))
                        .and_then(|path| read_get(&path))
                }
                .unwrap_or_else(|| panic!("missing {} {:?}", read.action, read.get));
                let rows = read.table_rows(&data);
                assert!(!rows.is_empty(), "{} {}", screen.path, read.action);
                for column in &read.columns {
                    assert!(
                        rows.iter().any(|r| row_value(r, &column.key).is_some()),
                        "{} {} {}",
                        screen.path,
                        read.action,
                        column.key
                    );
                }
            }
        }
        assert!(read_output("unknown.read").is_none());
        assert!(read_get("/api/me").is_none());
    }

    /// The signed-out demo's contract with the catalog: every row a prospect route draws must
    /// carry every column key the catalog names for its read (a missing key renders a blank
    /// cell while the table still "works").
    #[test]
    fn every_prospect_route_row_carries_its_catalog_columns() {
        fn has_key(row: &Value, key: &str) -> bool {
            let mut cursor = row;
            for part in key.split('.') {
                match cursor.get(part) {
                    Some(next) => cursor = next,
                    None => return false,
                }
            }
            true
        }
        let screens = crate::destinations::screens::load();
        let prospect = [
            "/",
            "/portfolio",
            "/programme",
            "/boards",
            "/jobs",
            "/documents",
            "/decisions",
            "/approvals",
            "/agents",
            "/runs",
        ];
        for path in prospect {
            let spec = screens
                .iter()
                .find(|screen| screen.path == path)
                .unwrap_or_else(|| panic!("no catalog row for {path}"));
            for read in spec.read_specs() {
                if read.columns.is_empty() {
                    continue;
                }
                let label = if read.is_action() {
                    read.action.clone()
                } else {
                    read.get.clone().unwrap_or_default()
                };
                let value = if read.is_action() {
                    read_output(&read.action)
                } else {
                    read.get.as_deref().and_then(read_get)
                }
                .unwrap_or_else(|| panic!("{path}: no demo data for {label}"));
                // An action's store entry is the whole `{"output": …}` envelope; the raw GET is
                // already the body. `state` unwraps the envelope for the read model.
                let items = value
                    .pointer("/output/items")
                    .or_else(|| value.get("items"))
                    .and_then(Value::as_array)
                    .unwrap_or_else(|| panic!("{path}: no items for {label}"));
                assert!(!items.is_empty(), "{path}: empty rows for {label}");
                for row in items {
                    for column in &read.columns {
                        assert!(
                            has_key(row, &column.key),
                            "{path} {label}: row missing `{}`: {row}",
                            column.key
                        );
                    }
                }
            }
        }
    }

    /// Every route the samples can fill, one per record. A work package pairs each project
    /// with its own cards; an evaluation pairs each record with each tab.
    fn sample_routes(template: &str) -> Vec<(String, BTreeMap<String, String>)> {
        let mut routes = vec![(template.to_owned(), BTreeMap::new())];
        for param in template
            .split('/')
            .filter_map(|part| part.strip_prefix(':'))
        {
            let ids = record_ids(template, param);
            assert!(!ids.is_empty(), "{template} :{param}");
            routes = routes
                .into_iter()
                .flat_map(|(path, params)| {
                    ids.iter().map(move |id| {
                        let mut params = params.clone();
                        params.insert(param.to_owned(), id.clone());
                        (path.replacen(&format!(":{param}"), id, 1), params)
                    })
                })
                .collect();
        }
        routes.retain(|(_, params)| known(template, params));
        routes
    }

    fn answer(
        read: &crate::destinations::screens::ReadSpec,
        params: &BTreeMap<String, String>,
    ) -> Option<Value> {
        use crate::destinations::screens::resolve_path;
        if read.is_action() {
            read_for_route(&read.action, params).map(|v| v["output"].clone())
        } else {
            read_get(&resolve_path(read.get.as_deref()?, params)?)
        }
    }

    /// The id a detail answer carries for a parameter.
    fn answers(value: &Value, id: &str) -> bool {
        [
            "/id",
            "/project/id",
            "/card/id",
            "/board/id",
            "/run/id",
            "/card_id",
        ]
        .iter()
        .any(|at| value.pointer(at).and_then(Value::as_str) == Some(id))
    }

    #[test]
    fn every_parameter_route_opens_its_own_record_and_no_other() {
        use crate::destinations::screens::{load, match_path};
        let catalog = load();
        let templates: Vec<_> = catalog.iter().filter(|s| s.path.contains(':')).collect();
        assert!(templates.len() >= 15);
        for screen in templates {
            let routes = sample_routes(&screen.path);
            assert!(routes.len() >= 2, "{} has one record", screen.path);
            let mut seen: Vec<Value> = Vec::new();
            for (path, params) in &routes {
                let (found, matched) = match_path(&catalog, path).unwrap();
                assert_eq!((&found.path, &matched), (&screen.path, params), "{path}");
                let mut page = Vec::new();
                for read in screen.read_specs() {
                    page.push(
                        answer(&read, params)
                            .unwrap_or_else(|| panic!("{path} {} {:?}", read.action, read.get)),
                    );
                }
                for (param, id) in params {
                    if !page.is_empty() && param != "tab" {
                        assert!(
                            page.iter().any(|value| answers(value, id)),
                            "{path} does not answer for {id}"
                        );
                    }
                }
                let shown = json!([page, brief::brief(&screen.path, params).map(|b| b.0)]);
                // The tabs of one evaluation share its reads; every other route is distinct.
                if !params.contains_key("tab") || params["tab"] == "cases" {
                    assert!(!seen.contains(&shown), "{path} repeats another record");
                    seen.push(shown);
                }
            }
            // One wrong parameter is enough to be nobody's record.
            for param in routes[0].1.keys() {
                let mut params = routes[0].1.clone();
                params.insert(param.clone(), "no-such-record".to_owned());
                assert!(!known(&screen.path, &params), "{} {param}", screen.path);
                assert!(missing(&params).contains("no-such-record"));
                assert!(brief::brief(&screen.path, &params).is_none());
                // A read bound to that parameter answers nothing, never another record's rows.
                for read in screen.read_specs() {
                    let bound = read.input.to_string() + read.get.as_deref().unwrap_or("");
                    if !bound.contains(&format!("${param}")) {
                        continue;
                    }
                    let rows = answer(&read, &params)
                        .map(|value| value["items"].as_array().map_or(1, Vec::len))
                        .unwrap_or(0);
                    assert_eq!(rows, 0, "{} {}", screen.path, read.action);
                }
            }
            let list = list_route(&screen.path);
            assert!(!list.contains(':'));
            assert!(match_path(&catalog, &list).is_some(), "{list}");
        }
    }

    #[test]
    fn a_work_package_opens_only_under_its_own_project() {
        let params = |project: &str, card: &str| {
            BTreeMap::from([
                ("project_id".to_owned(), project.to_owned()),
                ("card_id".to_owned(), card.to_owned()),
            ])
        };
        let template = "/projects/:project_id/wp/:card_id";
        assert!(known(template, &params("meridian", "813")));
        assert!(known(template, &params("onboarding", "821")));
        assert!(!known(template, &params("onboarding", "813")));
        assert!(read_for_route("cards.spec_get", &params("onboarding", "813")).is_none());
        assert_eq!(sample_routes(template).len(), 6);
    }

    #[test]
    fn every_sample_link_opens_a_bundled_record() {
        use crate::destinations::screens::{load, match_path, row_route_for};
        let catalog = load();
        let opens = |path: &str| {
            match_path(&catalog, path).is_some_and(|(spec, params)| known(&spec.path, &params))
        };
        for screen in &catalog {
            for (path, params) in sample_routes(&screen.path) {
                for read in screen.read_specs() {
                    let Some(template) = read.row_route.as_deref() else {
                        continue;
                    };
                    let value = answer(&read, &params).unwrap();
                    for row in read.table_rows(&value) {
                        let route = row_route_for(template, row)
                            .unwrap_or_else(|| panic!("{path}: a {} row has no id", read.action));
                        assert!(opens(&route), "{path} -> {route}");
                    }
                }
            }
        }
        for (action, template) in [
            ("meetings.list", "/meetings/:id"),
            ("storyboards.list", "/storyboards/:id"),
            ("process_maps.list", "/build/process-map/:map_id"),
            ("processes.list", "/build/processes/:process_id"),
            ("requirements.list", "/design/requirements/:id"),
            ("positions.list", "/organisation/positions/:id"),
            ("positions.chart", "/organisation/positions/:id"),
            ("portfolio.in_flight", "/projects/:project_id"),
        ] {
            let rows = collection(action);
            assert!(!rows.is_empty(), "{action}");
            for row in &rows {
                let route = row_route_for(template, row).unwrap();
                assert!(opens(&route), "{action} -> {route}");
            }
        }
        let hits = search("e");
        assert!(hits.len() > 5);
        for route in hits.iter().filter_map(crate::model::search::hit_route) {
            assert!(opens(&route), "search -> {route}");
        }
        assert_eq!(
            search("Printed recovery card").len(),
            1,
            "every board's cards are searched"
        );
    }

    #[test]
    fn related_samples_name_records_that_exist() {
        fn walk(value: &Value, visit: &mut impl FnMut(&str, &str)) {
            match value {
                Value::Object(map) => {
                    for (key, value) in map {
                        if let Some(id) = value.as_str() {
                            visit(key, id);
                        }
                        walk(value, visit);
                    }
                }
                Value::Array(rows) => rows.iter().for_each(|row| walk(row, visit)),
                _ => {}
            }
        }
        let positions = record_ids("/organisation/positions/:id", "id");
        for action in [
            "runs.list",
            "runs.get",
            "approvals.list",
            "wbs.list",
            "presence.list",
            "cards.spec_get",
            "portfolio.in_flight",
            "benefits.list",
            "tranches.list",
            "programmes.stream_list",
            "stakeholders.list",
            "baselines.list",
            "registers.list",
            "raci.matrix",
            "raci.list",
            "authority.list",
        ] {
            let rows = read_output(action).unwrap_or_else(|| panic!("{action}"));
            walk(&rows, &mut |key, id| {
                let ids = match key {
                    "card_id" => record_ids("", key),
                    "project_id" => record_ids("", key),
                    "programme_id" => record_ids("/portfolio/:programme_id", key),
                    "position_id" => positions.clone(),
                    _ => return,
                };
                assert!(ids.iter().any(|known| known == id), "{action} {key} {id}");
            });
        }
    }
}
