//! The screen catalog (P6, F-UI5): every census route as a data-driven game screen.
//!
//! `data/screens.json` is the port of the JS client's 49 destinations
//! (`apps/walk/src/destinations/**`) into the game's screen model: a title and lede, the
//! read blocks the destination shows (action, input, columns), the primary write it owns,
//! and the floor the destination lives on (SPEC §4.1). The renderer (`screen`) is generic
//! over this data, so a screen is a data row, not a bespoke layout.
//!
//! Inputs carry two placeholders:
//! - `$name` — the path parameter `name` (`/runs/:run_id` → `$run_id`).
//! - `@<index>:<pointer>` — a JSON pointer into an earlier read's output, so a detail read
//!   can be keyed by the record the list above it selected.
//!
//! Everything here is native and tested: the catalog parses without the renderer, the path
//! matcher resolves literal and parameterised routes, and the input resolver is a pure
//! function. The wasm-only half is `screen` (the panel) and `state` (the async flows).

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

/// One table column: the header and the row property it reads (a dotted path).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Column {
    /// The header label.
    pub label: String,
    /// The row property (`metadata.name` walks nested objects).
    pub key: String,
}

/// One read block: an action (or a literal GET), its input and the table it feeds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ReadSpec {
    /// The action name (must exist in the frozen census), or empty for a `get` read.
    #[serde(default)]
    pub action: String,
    /// A literal `GET` path where the app contract has one (`/api/boards/$board_id`); the
    /// `$name` placeholders resolve from the path parameters.
    #[serde(default)]
    pub get: Option<String>,
    /// The input object; `{}` and placeholders are resolved before the call.
    #[serde(default)]
    pub input: Value,
    /// The block heading (empty for a single unnamed block).
    #[serde(default)]
    pub title: String,
    /// The table's columns (empty renders a JSON line instead of a table).
    #[serde(default)]
    pub columns: Vec<Column>,
    /// The actions each row offers in its action cell (empty draws no action cell).
    #[serde(default)]
    pub row_actions: Vec<RowActionSpec>,
    /// The route a row opens when it names a record (`/card/:card_id`). The row's own `id`
    /// fills the template's single parameter; a template with more than one is never offered,
    /// because guessing which value fills which slot draws a link that lands somewhere wrong.
    #[serde(default)]
    pub row_route: Option<String>,
}

impl ReadSpec {
    /// The rows a read's table draws. A record view keeps its whole answer as the one row, so a
    /// column key addresses the nested record the server returned (`project.name`), exactly as
    /// the other detail screens do (`run.status`).
    pub fn table_rows<'a>(&self, response: &'a Value) -> Vec<&'a Value> {
        rows(response)
    }

    /// Whether the read is an action invocation (as opposed to a literal GET).
    pub fn is_action(&self) -> bool {
        !self.action.is_empty()
    }
}

/// The route a table row opens, or `None` when the row must stay plain.
///
/// The row's `id` fills the template's one parameter. A template with two parameters is refused
/// rather than guessed: `/evals/:eval_id/:tab` cannot be filled from a single id, and a link that
/// lands on the wrong record is worse than a row that does nothing.
pub fn row_route_for(template: &str, row: &Value) -> Option<String> {
    let params: Vec<&str> = template
        .split('/')
        .filter(|segment| segment.starts_with(':'))
        .map(|segment| &segment[1..])
        .collect();
    if params.len() != 1 {
        return None;
    }
    let id = row_id(row);
    if id.is_empty() {
        return None;
    }
    Some(template.replace(&format!(":{}", params[0]), &id))
}

/// Substitutes `$name` placeholders in a literal GET path; `None` when one is unresolvable.
pub fn resolve_path(path: &str, params: &BTreeMap<String, String>) -> Option<String> {
    let mut out = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(index) = rest.find('$') {
        out.push_str(&rest[..index]);
        let tail = &rest[index + 1..];
        let end = tail
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        out.push_str(params.get(name)?);
        rest = &tail[end..];
    }
    out.push_str(rest);
    Some(out)
}

/// The destination's primary write.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WriteSpec {
    /// The action name.
    pub action: String,
    /// The button's label.
    pub label: String,
    /// Whether the action carries an approval id (the confirmation gate).
    #[serde(default)]
    pub destructive: bool,
    /// The SSE topic template a successful write subscribes to; `$id` is the output's `id`.
    /// Default: `governed_asset:$id`.
    #[serde(default)]
    pub subscribe: Option<String>,
}

/// One screen section (schema v2): a read table, or the board.
///
/// A section is additive: a row that carries none parses exactly as v1 did, and the renderer
/// keeps the v1 path for it. The board section is what makes a destination a real work surface
/// instead of a flat table — lanes, cards and the per-row versioned actions.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Section {
    /// One read block rendered as a table (the v1 block, addressable inside a section list).
    Table(ReadSpec),
    /// The board: lanes, cards and their actions (boxed: it is much larger than a table).
    Board(Box<BoardSpec>),
}

/// One action a screen or a board row offers, in catalog order.
///
/// A board row action names a card's or a lane's act; a screen's `actions` list names the
/// ordered buttons the screen draws. Both share the action, label and destructive gate.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ActionSpec {
    /// The action name (must be in the manifest to be drawn).
    pub action: String,
    /// The button's label.
    #[serde(default)]
    pub label: String,
    /// Whether the action carries an approval id (the confirmation gate).
    #[serde(default)]
    pub destructive: bool,
    /// The base input; `@<read>/…` placeholders resolve against the screen's read outputs,
    /// exactly as a `ReadSpec.input` does.
    #[serde(default)]
    pub input: Value,
    /// The row property sent as `If-Match` (`version`).
    #[serde(default)]
    pub if_match_key: Option<String>,
    /// A move: the input field the player picks a lane for (`list_id`); no schema sheet.
    #[serde(default)]
    pub move_to: Option<String>,
    /// Input fields filled from the row instead of typed: (input field, row field) pairs.
    /// `meetings.schedule` maps `list_id ← id` — the lane's own id is the meeting's list, so
    /// the player never types an identifier.
    #[serde(default)]
    pub prefill_from_row: Vec<(String, String)>,
    /// Input values the game fills and the player never types: constants, plus `$principal`,
    /// resolved to the signed-in principal when the form is built. Convening a meeting names
    /// the player as convener without a UUID anywhere in sight.
    #[serde(default)]
    pub autofill: Vec<(String, String)>,
}

impl ActionSpec {
    /// The button label (the action name when the catalog names none).
    pub fn label(&self) -> &str {
        if self.label.is_empty() {
            &self.action
        } else {
            &self.label
        }
    }

    /// The row's held version, when the action is versioned.
    pub fn version_of(&self, row: &Value) -> Option<i64> {
        self.if_match_key
            .as_deref()
            .and_then(|key| row.get(key))
            .and_then(Value::as_i64)
    }
}

/// One action a table row offers in its action cell.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RowActionSpec {
    /// The action name.
    pub action: String,
    /// The button's label.
    pub label: String,
    /// The row field whose value fills `key`.
    pub field: String,
    /// The input key the row field's value fills.
    pub key: String,
    /// The row field holding the record's version, sent as `If-Match` when present.
    #[serde(default)]
    pub if_match_key: Option<String>,
    /// Further input fields filled from the row: (input key, row field) pairs.
    #[serde(default)]
    pub prefill_from_row: Vec<(String, String)>,
    /// Other fixed input values, merged under the row value.
    #[serde(default)]
    pub input: Value,
    /// Whether the action requires an approval id (the confirmation gate).
    #[serde(default)]
    pub destructive: bool,
}

/// The board section: two reads and the row actions.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BoardSpec {
    /// The board view (`GET /api/boards/$board_id`); the lanes live at `lanes_key`.
    pub board: ReadSpec,
    /// The cards page (`GET /api/boards/$board_id/cards?limit=200`).
    pub cards: ReadSpec,
    /// The view key holding the lanes.
    #[serde(default = "lanes_key_default")]
    pub lanes_key: String,
    /// The card property that names its lane.
    #[serde(default = "lane_key_default")]
    pub lane_key: String,
    /// The columns drawn on each card row.
    #[serde(default)]
    pub card_columns: Vec<Column>,
    /// The actions every card offers.
    #[serde(default)]
    pub card_actions: Vec<ActionSpec>,
    /// The actions every lane offers.
    #[serde(default)]
    pub lane_actions: Vec<ActionSpec>,
    /// The text an empty lane shows.
    #[serde(default = "empty_lane_default")]
    pub empty_lane: String,
    /// The live subscription.
    #[serde(default)]
    pub live: Option<LiveSpec>,
}

fn lanes_key_default() -> String {
    "lists".to_string()
}

fn lane_key_default() -> String {
    "list_id".to_string()
}

fn empty_lane_default() -> String {
    "No card in this lane.".to_string()
}

/// The board's live subscription.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LiveSpec {
    /// The topic template (`board:$board_id`); `$name` resolves from the path parameters.
    pub topic: String,
    /// The event names or prefixes the board refetches on (`resync`, `card.`, `list.`).
    #[serde(default)]
    pub events: Vec<String>,
}

impl LiveSpec {
    /// Whether an event name is one the board follows.
    pub fn wants(&self, event: &str) -> bool {
        self.events
            .iter()
            .any(|filter| event == filter || event.starts_with(filter))
    }
}

/// One destination screen.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScreenSpec {
    /// The census path (`/design/models/:model_id`).
    pub path: String,
    /// The screen's title.
    pub title: String,
    /// The one-sentence lede (may be empty).
    #[serde(default)]
    pub lede: String,
    /// The floor the destination lives on (SPEC §4.1; 0 = Strategic 2).
    #[serde(default)]
    pub level: Option<u32>,
    /// The ordered sections (schema v2). Empty for a v1 row.
    #[serde(default)]
    pub sections: Vec<Section>,
    /// The read blocks, in display order (the v1 path).
    #[serde(default)]
    pub reads: Vec<ReadSpec>,
    /// The primary write, when the destination owns one.
    #[serde(default)]
    pub write: Option<WriteSpec>,
    /// The actions the screen offers, in catalog order.
    #[serde(default)]
    pub actions: Vec<ActionSpec>,
    /// A screen whose section is transported elsewhere (the honest gate); rendered when the
    /// screen has no reads.
    #[serde(default)]
    pub note: Option<String>,
    /// The generic action console: every manifest action, describable and invocable.
    #[serde(default)]
    pub console: bool,
    /// Actions the destination knows are part of its surface but that this role cannot invoke
    /// (not granted, or not yet registered). Each is drawn as a planned state naming the
    /// action, never a control — the manifest is the grant contract and the server is the gate.
    #[serde(default)]
    pub planned: Vec<String>,
}

impl ScreenSpec {
    /// Every read the screen fetches, in display order: the sections' reads first, then the
    /// legacy `reads` (a v2 row carries its blocks only in `sections`).
    pub fn read_specs(&self) -> Vec<ReadSpec> {
        let mut out = Vec::new();
        for section in &self.sections {
            match section {
                Section::Table(read) => out.push(read.clone()),
                Section::Board(board) => {
                    out.push(board.board.clone());
                    out.push(board.cards.clone());
                }
            }
        }
        out.extend(self.reads.iter().cloned());
        out
    }

    /// The board section, if the screen has one.
    pub fn board(&self) -> Option<&BoardSpec> {
        self.sections.iter().find_map(|section| match section {
            Section::Board(board) => Some(board.as_ref()),
            Section::Table(_) => None,
        })
    }

    /// The board section's two read indexes (board view, cards page), when it has one.
    pub fn board_read_indices(&self) -> Option<(usize, usize)> {
        let mut index = 0;
        for section in &self.sections {
            match section {
                Section::Table(_) => index += 1,
                Section::Board(_) => return Some((index, index + 1)),
            }
        }
        None
    }
}

#[derive(Deserialize)]
struct Document {
    #[allow(dead_code)]
    schema: u32,
    #[allow(dead_code)]
    source: String,
    screens: Vec<ScreenSpec>,
}

/// The committed catalog, parsed. A malformed file yields no screens, never a panic.
pub fn load() -> Vec<ScreenSpec> {
    parse(include_str!("../../data/screens.json"))
}

/// Parses a catalog document.
pub fn parse(text: &str) -> Vec<ScreenSpec> {
    serde_json::from_str::<Document>(text)
        .map(|document| document.screens)
        .unwrap_or_default()
}

/// The screen an instance path names, with its path parameters.
///
/// A literal segment must match; a `:name` segment captures one segment. An instance with the
/// wrong segment count is not a match. Literal rows win over parameterised ones when both
/// match (`/evals/benchmarks` before `/evals/:eval_id`), so the catalog's order is irrelevant.
pub fn match_path<'a>(
    screens: &'a [ScreenSpec],
    instance: &str,
) -> Option<(&'a ScreenSpec, BTreeMap<String, String>)> {
    let parts: Vec<&str> = instance.trim_matches('/').split('/').collect();
    let mut best: Option<(&ScreenSpec, BTreeMap<String, String>)> = None;
    let mut best_literals = 0;
    for screen in screens {
        let pattern: Vec<&str> = screen.path.trim_matches('/').split('/').collect();
        if pattern.len() != parts.len() {
            continue;
        }
        let mut params = BTreeMap::new();
        let mut literals = 0;
        let mut matched = true;
        for (pattern_segment, part) in pattern.iter().zip(parts.iter()) {
            if let Some(name) = pattern_segment.strip_prefix(':') {
                if part.is_empty() {
                    matched = false;
                    break;
                }
                params.insert(name.to_string(), (*part).to_string());
            } else if pattern_segment == part {
                literals += 1;
            } else {
                matched = false;
                break;
            }
        }
        if matched && (best.is_none() || literals > best_literals) {
            best = Some((screen, params));
            best_literals = literals;
        }
    }
    best
}

/// Resolves a read input: substitutes `$param` strings and `@<index>:<pointer>` against the
/// outputs already fetched. An unresolvable pointer yields `None` — the read is skipped, never
/// invoked with a fabricated input.
pub fn resolve_input(
    input: &Value,
    params: &BTreeMap<String, String>,
    outputs: &[Option<&Value>],
) -> Option<Value> {
    match input {
        Value::String(text) => {
            if let Some(name) = text.strip_prefix('$') {
                params.get(name).map(|value| Value::String(value.clone()))
            } else if let Some(rest) = text.strip_prefix('@') {
                let (index, pointer) = rest.split_once(':')?;
                let index: usize = index.parse().ok()?;
                let root = outputs.get(index)?.as_ref()?;
                root.pointer(pointer).cloned()
            } else {
                Some(Value::String(text.clone()))
            }
        }
        Value::Array(items) => {
            let mut resolved = Vec::with_capacity(items.len());
            for item in items {
                resolved.push(resolve_input(item, params, outputs)?);
            }
            Some(Value::Array(resolved))
        }
        Value::Object(map) => {
            let mut resolved = serde_json::Map::with_capacity(map.len());
            for (key, value) in map {
                resolved.insert(key.clone(), resolve_input(value, params, outputs)?);
            }
            Some(Value::Object(resolved))
        }
        other => Some(other.clone()),
    }
}

/// A row's id (empty when the row carries none — a missing id is never an id).
pub fn row_id(row: &Value) -> String {
    row.get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// A row's display name (falls back to its id).
pub fn row_name(row: &Value) -> String {
    row.get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| row_id(row))
}

/// The lanes a board view carries: the `lanes_key` array, unwrapping the `{ "list": … }`
/// wrapper the view uses when it joins a lane with its counts.
pub fn lanes(view: &Value, spec: &BoardSpec) -> Vec<Value> {
    view.get(&spec.lanes_key)
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| entry.get("list").cloned().unwrap_or_else(|| entry.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// The cards of one lane.
pub fn lane_cards<'a>(cards: &'a [&'a Value], lane: &Value, lane_key: &str) -> Vec<&'a Value> {
    let id = row_id(lane);
    cards
        .iter()
        .copied()
        .filter(|card| card.get(lane_key).and_then(Value::as_str) == Some(id.as_str()))
        .collect()
}

/// The rows an action output renders: `items` when present, an array as-is, a single object as
/// one row. A scalar has no rows.
pub fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(array) = value.as_array() {
        return array.iter().collect();
    }
    if value.is_object() {
        return vec![value];
    }
    Vec::new()
}

/// One cell's text from a row: a dotted path, values rendered plainly, objects as compact
/// JSON. Missing values read as an em dash — the JS tables' own "no value" glyph.
/// A row's value at a dotted key (`version`, `card.version`); `None` when a segment is absent.
/// A literal GET read answers a record view whose fields nest (`CardView.card`), so the version
/// a screen action sends as If-Match is named the same way a column key is.
pub fn row_value<'a>(row: &'a Value, key: &str) -> Option<&'a Value> {
    let mut current = row;
    for segment in key.split('.').filter(|segment| !segment.is_empty()) {
        current = current.get(segment)?;
    }
    Some(current)
}

pub fn cell(row: &Value, key: &str) -> String {
    let mut current = row;
    for segment in key.split('.').filter(|segment| !segment.is_empty()) {
        let Some(next) = current.get(segment) else {
            return "—".to_string();
        };
        current = next;
    }
    match current {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Null => "—".to_string(),
        Value::Array(_) | Value::Object(_) => {
            let text = current.to_string();
            if text.chars().count() > 80 {
                format!("{}…", text.chars().take(79).collect::<String>())
            } else {
                text
            }
        }
    }
}

/// A byte count as the artefact panel shows it: the exact count below 1 KiB, then one decimal
/// with the largest unit the value reaches (`2048` → `2.0 KiB`).
pub fn human_bytes(bytes: i64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut scaled = bytes.max(0) as f64;
    let mut unit = 0;
    while scaled >= 1024.0 && unit + 1 < UNITS.len() {
        scaled /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes.max(0))
    } else {
        format!("{scaled:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_row_route_fills_its_one_parameter_from_the_rows_id() {
        let row = json!({ "id": "abc-123", "name": "a card" });
        assert_eq!(
            row_route_for("/card/:card_id", &row).as_deref(),
            Some("/card/abc-123")
        );
        assert_eq!(
            row_route_for("/meetings/:id", &row).as_deref(),
            Some("/meetings/abc-123")
        );
    }

    #[test]
    fn a_row_route_is_refused_rather_than_guessed() {
        let row = json!({ "id": "abc-123" });
        // Two parameters: one id cannot fill both, so the row stays plain.
        assert_eq!(row_route_for("/evals/:eval_id/:tab", &row), None);
        // A row with no id has nothing to route to.
        assert_eq!(
            row_route_for("/card/:card_id", &json!({ "name": "no id" })),
            None
        );
        // A row whose id is empty is the same as no row.
        assert_eq!(row_route_for("/card/:card_id", &json!({ "id": "" })), None);
    }

    #[test]
    fn the_legacy_rows_keep_parsing_unchanged() {
        // A v1 row carries reads and one write and no sections: the v2 model must not move it.
        let screens = load();
        let feedback = screens
            .iter()
            .find(|screen| screen.path == "/feedback")
            .expect("the feedback row");
        assert!(feedback.sections.is_empty());
        assert!(!feedback.reads.is_empty());
        assert!(feedback.write.is_some());
        assert_eq!(feedback.read_specs().len(), feedback.reads.len());
        assert!(feedback.board().is_none());
        assert!(feedback.board_read_indices().is_none());
    }

    #[test]
    fn the_board_row_parses_as_a_board_section() {
        let screens = load();
        let board = screens
            .iter()
            .find(|screen| screen.path == "/board/:board_id")
            .expect("the board row");
        let spec = board.board().expect("a board section");
        assert_eq!(spec.lanes_key, "lists");
        assert_eq!(spec.lane_key, "list_id");
        assert_eq!(spec.empty_lane, "No card in this lane.");
        assert_eq!(spec.card_columns.len(), 4);
        // The actions the JS board owns, in the order it draws them.
        let actions: Vec<&str> = spec
            .card_actions
            .iter()
            .map(|action| action.action.as_str())
            .collect();
        assert_eq!(actions, ["cards.update", "cards.move", "cards.archive"]);
        let archive = &spec.card_actions[2];
        assert!(archive.destructive);
        assert_eq!(archive.if_match_key.as_deref(), Some("version"));
        let live = spec.live.as_ref().expect("the live topic");
        assert_eq!(live.topic, "board:$board_id");
        assert!(live.wants("resync"));
        assert!(live.wants("card.updated"));
        assert!(live.wants("list.updated"));
        assert!(!live.wants("governed_asset.updated"));
        // The section's two reads come first, then the Board flow reads (#3676) as legacy
        // reads: boards.get, metrics.flow, coach.list and messages.list.
        let reads = board.read_specs();
        assert_eq!(reads.len(), 6);
        assert_eq!(board.board_read_indices(), Some((0, 1)));
        assert_eq!(reads[0].get.as_deref(), Some("/api/boards/$board_id"));
        assert_eq!(
            reads[1].get.as_deref(),
            Some("/api/boards/$board_id/cards?limit=200")
        );
        let flow_actions: Vec<&str> = reads[2..].iter().map(|read| read.action.as_str()).collect();
        assert_eq!(
            flow_actions,
            ["boards.get", "metrics.flow", "coach.list", "messages.list"]
        );
        assert_eq!(reads[2].input, json!({"id": "$board_id"}));
        assert_eq!(
            reads[3].input,
            json!({"project_id": "@0:/board/project_id"})
        );
    }

    #[test]
    fn the_catalog_carries_every_census_route_once() {
        let screens = load();
        let census: serde_json::Value =
            serde_json::from_str(include_str!("../../../../docs/evidence/walk-census.json"))
                .expect("the census parses");
        let mut paths: Vec<&str> = screens.iter().map(|screen| screen.path.as_str()).collect();
        let mut census_paths: Vec<&str> = census["routes"]
            .as_array()
            .expect("the census has routes")
            .iter()
            .map(|route| {
                route["pattern"]
                    .as_str()
                    .expect("every route names a pattern")
            })
            .collect();
        assert_eq!(
            paths.len(),
            census_paths.len(),
            "one screen per census route"
        );
        paths.sort_unstable();
        census_paths.sort_unstable();
        assert_eq!(
            paths, census_paths,
            "the catalog carries exactly the census route set"
        );
        let mut unique = paths.clone();
        unique.dedup();
        assert_eq!(unique.len(), paths.len(), "every path appears once");
    }

    #[test]
    fn every_screen_is_renderable() {
        for screen in load() {
            assert!(!screen.title.is_empty(), "{}: no title", screen.path);
            assert!(screen.level.is_some(), "{}: no level", screen.path);
            for read in &screen.reads {
                assert!(
                    read.is_action() != read.get.is_some(),
                    "{}: a read is exactly one of action/get",
                    screen.path
                );
                if let Some(get) = &read.get {
                    assert!(
                        get.starts_with("/api/"),
                        "{}: {get} is not an api path",
                        screen.path
                    );
                }
                for column in &read.columns {
                    assert!(
                        !column.key.is_empty(),
                        "{}: a column has no key",
                        screen.path
                    );
                }
            }
            if let Some(write) = &screen.write {
                assert!(!write.action.is_empty(), "{}: empty write", screen.path);
                assert!(
                    !write.label.is_empty(),
                    "{}: write has no label",
                    screen.path
                );
            }
        }
    }

    #[test]
    fn the_parameterised_routes_resolve_and_literal_rows_win() {
        let screens = load();
        let (screen, params) = match_path(&screens, "/runs/abc-123").unwrap();
        assert_eq!(screen.path, "/runs/:run_id");
        assert_eq!(params.get("run_id").map(String::as_str), Some("abc-123"));
        // A literal route beats the sibling parameter row.
        let (screen, params) = match_path(&screens, "/evals/benchmarks").unwrap();
        assert_eq!(screen.path, "/evals/benchmarks");
        assert!(params.is_empty());
        // The parent route still matches its own path.
        assert_eq!(match_path(&screens, "/runs").unwrap().0.path, "/runs");
        assert!(match_path(&screens, "/no-such-route").is_none());
        assert!(match_path(&screens, "/").is_some());
    }

    #[test]
    fn run_detail_columns_read_the_nested_run_record() {
        let catalog = load();
        let (screen, _) = match_path(&catalog, "/runs/run-1").unwrap();
        let response = json!({"run": {"status":"running", "attempt":2, "version":4,
            "created_at":"today", "card_id":"card-1"}, "steps":[]});
        let reads = screen.read_specs();
        let values: Vec<_> = reads[0]
            .columns
            .iter()
            .map(|column| cell(&response, &column.key))
            .collect();
        assert_eq!(values, ["running", "2", "4", "today", "card-1"]);
    }

    #[test]
    fn the_input_placeholders_resolve() {
        let params: BTreeMap<String, String> = [
            ("id".to_string(), "run-9".to_string()),
            ("board_id".to_string(), "b-1".to_string()),
        ]
        .into_iter()
        .collect();
        let first = json!({ "items": [{ "id": "model-1" }] });
        let outputs = vec![Some(&first)];
        assert_eq!(
            resolve_input(
                &json!({ "id": "$id", "page": { "limit": 50 } }),
                &params,
                &outputs
            ),
            Some(json!({ "id": "run-9", "page": { "limit": 50 } }))
        );
        assert_eq!(
            resolve_input(&json!({ "model_id": "@0:/items/0/id" }), &params, &outputs),
            Some(json!({ "model_id": "model-1" }))
        );
        // An unresolved pointer refuses the whole input: the read is skipped.
        assert_eq!(
            resolve_input(&json!({ "model_id": "@1:/items/0/id" }), &params, &outputs),
            None
        );
        assert_eq!(
            resolve_input(&json!({ "id": "$missing" }), &params, &outputs),
            None
        );
        assert_eq!(
            resolve_path("/api/boards/$board_id/cards", &params),
            Some("/api/boards/b-1/cards".to_string())
        );
        assert_eq!(
            resolve_path("/api/boards/$board_id", &params),
            Some("/api/boards/b-1".to_string())
        );
        assert_eq!(resolve_path("/api/boards/$other", &params), None);
    }

    #[test]
    fn the_studio_row_carries_its_planned_actions() {
        let screens = load();
        let studio = screens
            .iter()
            .find(|screen| screen.path == "/studio")
            .expect("the studio row");
        assert!(studio.console, "the studio owns the action console");
        // `produce.redesign` is planned, not registered: the row names it so the destination can
        // render an honest planned state instead of pretending the action does not exist.
        assert!(
            studio
                .planned
                .iter()
                .any(|action| action == "produce.redesign")
        );
        assert!(
            studio
                .planned
                .iter()
                .any(|action| action == "produce.speech")
        );
        // A row with no planned actions parses exactly as before.
        let feedback = screens
            .iter()
            .find(|screen| screen.path == "/feedback")
            .expect("the feedback row");
        assert!(feedback.planned.is_empty());
    }

    #[test]
    fn byte_counts_read_plainly() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(-4), "0 B");
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(2048), "2.0 KiB");
        assert_eq!(human_bytes(3 * 1024 * 1024), "3.0 MiB");
    }

    #[test]
    fn project_table_and_search_share_the_scoped_record() {
        let catalog = load();
        let screen = catalog
            .iter()
            .find(|s| s.path == "/projects/:project_id")
            .unwrap();
        let project = json!({"name":"Delivery", "status":"active", "phase_code":"Discovery"});
        let view = json!({"project":project, "boards":[{"name":"Private board"}]});
        let read = &screen.reads[0];
        // The row is the whole answer; every column addresses the nested project.
        assert_eq!(read.table_rows(&view), vec![&view]);
        let row = read.table_rows(&view)[0];
        let values: Vec<_> = read
            .columns
            .iter()
            .map(|column| cell(row, &column.key))
            .collect();
        assert_eq!(values, ["Delivery", "active", "Discovery"]);
        assert_eq!(screen.reads[1].table_rows(&view), vec![&view]);
    }

    #[test]
    fn rows_and_cells_follow_the_js_tables() {
        let page = json!({ "items": [{ "metadata": { "name": "pod-1" }, "n": 3 }], "total": 1 });
        let listed = rows(&page);
        assert_eq!(listed.len(), 1);
        assert_eq!(cell(listed[0], "metadata.name"), "pod-1");
        assert_eq!(cell(listed[0], "n"), "3");
        assert_eq!(cell(listed[0], "absent"), "—");
        assert_eq!(rows(&json!({ "id": "x" })).len(), 1);
        assert_eq!(rows(&json!(["a", "b"])).len(), 2);
        assert!(rows(&json!("scalar")).is_empty());
    }

    /// @verify=JOBS.1 — the catalog's Jobs actions, in order, with their prefill and the
    /// bindings read's row action. The scenario's Verify: line names this test.
    #[test]
    fn the_jobs_actions_parse_in_order() {
        let screens = load();
        let jobs = screens
            .iter()
            .find(|screen| screen.path == "/jobs")
            .expect("the jobs row");
        // The screen's ordered action surface, exactly as the catalog names it.
        let actions: Vec<&str> = jobs
            .actions
            .iter()
            .map(|action| action.action.as_str())
            .collect();
        assert_eq!(actions, ["job_releases.publish", "job_bindings.create"]);
        assert_eq!(jobs.actions[0].label, "Publish release");
        assert_eq!(jobs.actions[1].label, "Create binding");
        for action in &jobs.actions {
            assert_eq!(
                action.input.get("job_id").and_then(|value| value.as_str()),
                Some("@0:/items/0/id"),
                "{}: job_id placeholder",
                action.action
            );
        }
        // The bindings table offers one row action that starts a run.
        let bindings = jobs
            .reads
            .iter()
            .find(|read| read.action == "job_bindings.list")
            .expect("the bindings read");
        assert_eq!(bindings.row_actions.len(), 1);
        let row_action = &bindings.row_actions[0];
        assert_eq!(row_action.action, "runs.create");
        assert_eq!(row_action.label, "Start run");
        assert_eq!(row_action.field, "id");
        assert_eq!(row_action.key, "job_binding_id");
        assert!(!row_action.destructive);
    }
}
