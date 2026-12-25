//! The signed-out demo data source: the canned catalogue answers the client shows when nobody
//! is signed in, plus the four write actions the demo models.
//!
//! Pure `serde`/`std` — no wasm imports — so this module and its unit test build and run
//! natively. The envelopes are embedded at compile time; the first read parses them once into
//! a thread-local store, and [`submit`] mutates that store so a following [`read_output`] sees
//! the write.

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

/// The raw GET body for a catalog `get` path (e.g. "/api/projects?limit=50&include=boards" -> projects.boards.json).
pub fn read_get(path: &str) -> Option<Value> {
    let path_only = path.split('?').next().unwrap_or(path);
    if path_only.trim_end_matches('/') != "/api/projects" {
        return None;
    }
    BOARDS.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = Some(parse_demo(include_str!(
                "../../../data/demo/projects.boards.json"
            )));
        }
        slot.as_ref().cloned()
    })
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
                "created_at": "2026-12-11T00:00:00Z"
            });
            push_item("runs.list", &row);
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
