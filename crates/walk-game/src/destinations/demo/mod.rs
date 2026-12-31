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

/// Keep the bundled collection intact for list views. A detail view receives
/// just its selected row, both at the root and through the table's items key.
pub fn read_for_route(action: &str, params: &BTreeMap<String, String>) -> Option<Value> {
    let mut envelope = read_output(action)?;
    if params.is_empty() {
        return Some(envelope);
    }
    // These workspaces have a single set of related sample reads. Never
    // attach them to a deep link for a different parent.
    for (key, expected) in [
        ("board_id", "access"),
        ("project_id", "meridian"),
        ("programme_id", "22222222-2222-4222-8222-222222222222"),
    ] {
        if params.get(key).is_some_and(|id| id != expected) {
            return None;
        }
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
                _ => return Some(envelope),
            };
            let id = params.get(param)?;
            envelope["output"]["items"]
                .as_array_mut()?
                .retain(|row| row[field] == id.as_str());
            return Some(envelope);
        }
    };
    let (param, field) = selector;
    let id = params.get(param)?;
    let mut row = envelope["output"]["items"]
        .as_array_mut()?
        .iter_mut()
        .find(|row| row[field] == id.as_str())?
        .take();
    row["items"] = json!([row]);
    Some(json!({"output": row}))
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
    let sample = parse_demo(include_str!("../../../data/demo/workspace.json"));
    let cards = &sample["cards"];
    match parts.as_slice() {
        ["api", "projects"] => Some(json!({"items":[sample["project"]]})),
        ["api", "projects", id] if sample["project"]["id"] == *id => {
            Some(json!({"project":sample["project"],"cards":cards}))
        }
        ["api", "boards", id] if sample["board"]["board"]["id"] == *id => {
            Some(sample["board"].clone())
        }
        ["api", "boards", id, "cards"] if sample["board"]["board"]["id"] == *id => {
            Some(json!({"items":cards}))
        }
        ["api", "cards", id] => {
            let card = cards.as_array()?.iter().find(|r| r["id"] == *id)?;
            Some(json!({"card":card}))
        }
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
        "programmes.get",
        include_str!("../../../data/demo/programmes.get.json"),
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
            ":programme_id" => "22222222-2222-4222-8222-222222222222",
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
            assert_eq!(match_path(&catalog, &path).unwrap().0.path, screen.path);
            if screen.read_specs().is_empty() && path != "/search" {
                assert!(brief::brief(&screen.path).is_some(), "{}", screen.path);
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
}
