//! #4756: an action that reads the version precondition declares `_version` in its input schema,
//! and a value that was sent but cannot be used is not reported as missing.
//!
//! This file is its own test binary: it registers three test actions, and `inventory` collects per
//! final binary (see `inspection_action`).
//!
//! The completeness check (`MCPVER.3`/`MCPVER.4`) does not trust the declaration. It reads this
//! crate's sources, finds every handler that reads `ctx.version` or `ctx.if_match` itself or
//! through a helper, and compares those actions with the ones whose served schema has `_version`.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use conveyor_actions::control;
use conveyor_actions::mcp::tool_json;
use conveyor_actions::registry::registry;
use conveyor_actions::schemars::JsonSchema;
use conveyor_actions::sqlx::PgConnection;
use conveyor_actions::{ActionError, HandlerCtx, HandlerOutput};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const PROBE_PREFIX: &str = "version_probes.";

// ── the test actions ────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct VersionProbeIn {
    /// The stored precondition the probe compares with.
    stored: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct VersionProbeOut {
    received: Option<String>,
}

/// Declares an opaque ETag and compares it itself.
#[conveyor_actions::action(
    name = "version_probes.etag",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant",
    precondition = "etag"
)]
async fn version_probes_etag(
    _tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VersionProbeIn,
) -> Result<HandlerOutput<VersionProbeOut>, ActionError> {
    if ctx.if_match.as_deref() != Some(input.stored.as_str()) {
        return Err(ActionError::precondition("the row has another ETag"));
    }
    Ok(HandlerOutput::ok(VersionProbeOut {
        received: ctx.if_match.clone(),
    }))
}

/// Takes the version as optional, like `workflows.publish`.
#[conveyor_actions::action(
    name = "version_probes.optional",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version_optional"
)]
async fn version_probes_optional(
    _tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: VersionProbeIn,
) -> Result<HandlerOutput<VersionProbeOut>, ActionError> {
    Ok(HandlerOutput::ok(VersionProbeOut {
        received: ctx.version.map(|version| version.to_string()),
    }))
}

/// Requires a version and forgets to declare it: the case `MCPVER.4` must name.
#[conveyor_actions::action(
    name = "version_probes.undeclared",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn version_probes_undeclared(
    _tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: VersionProbeIn,
) -> Result<HandlerOutput<VersionProbeOut>, ActionError> {
    let expected = control::require_precondition_with(&ctx, ctx.action, Value::Null)?;
    Ok(HandlerOutput::ok(VersionProbeOut {
        received: Some(expected.get().to_string()),
    }))
}

// ── the source scan ─────────────────────────────────────────────────────────────────────

/// One Rust source file: its name and its text.
struct Source {
    file: String,
    text: String,
}

/// One function body, reduced to what the scan needs.
struct Function {
    file: String,
    name: String,
    /// The action its `#[action]` attribute registers, if it has one.
    action: Option<String>,
    /// Whether the body itself reads `ctx.version` or `ctx.if_match`.
    reads: bool,
    /// Every call in the body: whether it is written with a path, and the called name.
    calls: BTreeSet<(bool, String)>,
}

fn is_ident(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphanumeric() || byte >= 0x80
}

/// The offset just after the comment, string or character literal that starts at `start`, or
/// `start` itself when none does.
fn literal_end(bytes: &[u8], start: usize) -> usize {
    let at = |index: usize| bytes.get(index).copied().unwrap_or(0);
    let len = bytes.len();
    let after_ident = start > 0 && is_ident(bytes[start - 1]);
    match at(start) {
        b'/' if at(start + 1) == b'/' => {
            let mut end = start;
            while end < len && bytes[end] != b'\n' {
                end += 1;
            }
            end
        }
        b'/' if at(start + 1) == b'*' => {
            let mut depth = 1_usize;
            let mut end = start + 2;
            while end < len && depth > 0 {
                if bytes[end] == b'/' && at(end + 1) == b'*' {
                    depth += 1;
                    end += 2;
                } else if bytes[end] == b'*' && at(end + 1) == b'/' {
                    depth -= 1;
                    end += 2;
                } else {
                    end += 1;
                }
            }
            end.min(len)
        }
        first @ (b'r' | b'b') if !after_ident && (first == b'r' || at(start + 1) == b'r') => {
            let mut quote = start + if first == b'r' { 1 } else { 2 };
            let mut hashes = 0_usize;
            while at(quote) == b'#' {
                hashes += 1;
                quote += 1;
            }
            if at(quote) != b'"' {
                return start;
            }
            let mut end = quote + 1;
            while end < len {
                let closes = bytes[end] == b'"' && (1..=hashes).all(|n| at(end + n) == b'#');
                if closes {
                    return end + 1 + hashes;
                }
                end += 1;
            }
            len
        }
        b'"' => {
            let mut end = start + 1;
            while end < len && bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            (end + 1).min(len)
        }
        b'\'' if at(start + 1) == b'\\' => {
            let mut end = start + 3;
            while end < len && bytes[end] != b'\'' {
                end += 1;
            }
            (end + 1).min(len)
        }
        b'\'' => {
            // One character between quotes is a literal; anything else is a lifetime.
            let mut width = 1;
            while at(start + 1 + width) & 0xC0 == 0x80 {
                width += 1;
            }
            if at(start + 1 + width) == b'\'' {
                start + width + 2
            } else {
                start
            }
        }
        _ => start,
    }
}

/// The source with comments and literals blanked; every offset and line stays the same.
fn blank(source: &str) -> String {
    let mut bytes = source.as_bytes().to_vec();
    let mut index = 0;
    while index < bytes.len() {
        let end = literal_end(&bytes, index);
        if end == index {
            index += 1;
            continue;
        }
        for byte in &mut bytes[index..end] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
        index = end;
    }
    String::from_utf8(bytes).expect("only whole characters are blanked")
}

/// Every identifier-like word with its offsets.
fn words(code: &str) -> Vec<(usize, usize)> {
    let bytes = code.as_bytes();
    let mut words = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if !is_ident(bytes[index]) {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len() && is_ident(bytes[index]) {
            index += 1;
        }
        words.push((start, index));
    }
    words
}

/// The body of the function whose name ends at `after`, or `None` for a declaration without one.
fn body_of(code: &str, after: usize) -> Option<(usize, usize)> {
    let bytes = code.as_bytes();
    let mut depth = 0_i32;
    let mut start = after;
    loop {
        match bytes.get(start)? {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b';' if depth == 0 => return None,
            b'{' if depth == 0 => break,
            _ => {}
        }
        start += 1;
    }
    let mut depth = 0_i32;
    for (offset, byte) in bytes[start..].iter().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some((start, start + offset + 1));
        }
    }
    None
}

/// The `name` of every `#[action(...)]` attribute in the file, with the attribute's offset.
fn action_attributes(raw: &str, code: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (offset, _) in raw.match_indices("#[") {
        if code.as_bytes()[offset] != b'#' {
            continue;
        }
        let rest = &raw[offset + 2..];
        let rest = rest
            .strip_prefix("crate::")
            .or_else(|| rest.strip_prefix("conveyor_actions::"))
            .unwrap_or(rest);
        let name = rest
            .strip_prefix("action(")
            .and_then(|rest| rest.trim_start().strip_prefix("name"))
            .and_then(|rest| rest.trim_start().strip_prefix('='))
            .and_then(|rest| rest.trim_start().strip_prefix('"'))
            .and_then(|rest| rest.split('"').next());
        if let Some(name) = name {
            found.push((offset, name.to_owned()));
        }
    }
    found
}

/// The actions whose handler reads the precondition, directly or through a helper.
fn actions_reading_the_precondition(sources: &[Source]) -> BTreeSet<String> {
    let mut functions: Vec<Function> = Vec::new();
    let mut imports: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for source in sources {
        let code = blank(&source.text);
        let words = words(&code);
        let word = |index: usize| words.get(index).map(|&(start, end)| &code[start..end]);

        // What the file imports by name; `*` stands for a glob import.
        let imported = imports.entry(source.file.clone()).or_default();
        for &(start, end) in &words {
            if &code[start..end] == "use" {
                let list = code[end..].split(';').next().unwrap_or_default();
                imported.extend(
                    list.split(|c: char| !(c == '_' || c == '*' || c.is_alphanumeric()))
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned),
                );
            }
        }

        let mut attributes = action_attributes(&source.text, &code);
        let mut reads: Vec<usize> = Vec::new();
        let mut calls: Vec<(usize, bool, &str)> = Vec::new();
        for (index, &(start, end)) in words.iter().enumerate() {
            if &code[start..end] == "ctx"
                && let Some(&(next, _)) = words.get(index + 1)
                && matches!(word(index + 1), Some("version" | "if_match"))
                && code[end..next].trim() == "."
            {
                reads.push(start);
            }
            if code[end..].trim_start().starts_with('(') {
                let qualified = code[..start].trim_end().ends_with("::");
                calls.push((start, qualified, &code[start..end]));
            }
        }

        let mut bodies: Vec<(usize, usize)> = Vec::new();
        for (index, &(start, end)) in words.iter().enumerate() {
            let (Some(&(name_start, name_end)), "fn") = (words.get(index + 1), &code[start..end])
            else {
                continue;
            };
            if !code[end..name_start].trim().is_empty() {
                continue;
            }
            let Some((from, to)) = body_of(&code, name_end) else {
                continue;
            };
            bodies.push((from, to));
            // An attribute belongs to the first function after it.
            let action = attributes
                .first()
                .is_some_and(|(offset, _)| *offset < start)
                .then(|| attributes.remove(0).1);
            let first = calls.partition_point(|(offset, _, _)| *offset < from);
            let last = calls.partition_point(|(offset, _, _)| *offset < to);
            functions.push(Function {
                file: source.file.clone(),
                name: code[name_start..name_end].to_owned(),
                action,
                reads: reads.iter().any(|offset| (from..to).contains(offset)),
                calls: calls[first..last]
                    .iter()
                    .map(|(_, qualified, name)| (*qualified, (*name).to_owned()))
                    .collect(),
            });
        }
        // A read the scan cannot place in a function would be an action it cannot see.
        for offset in reads {
            assert!(
                bodies
                    .iter()
                    .any(|(from, to)| (*from..*to).contains(&offset)),
                "{}:{} reads the precondition outside any function the scan finds",
                source.file,
                code[..offset].matches('\n').count() + 1
            );
        }
    }

    let local: BTreeSet<(&str, &str)> = functions
        .iter()
        .map(|function| (function.file.as_str(), function.name.as_str()))
        .collect();
    let mut reaching: BTreeSet<(&str, &str)> = functions
        .iter()
        .filter(|function| function.reads)
        .map(|function| (function.file.as_str(), function.name.as_str()))
        .collect();
    loop {
        let names: BTreeSet<&str> = reaching.iter().map(|(_, name)| *name).collect();
        let added: Vec<(&str, &str)> = functions
            .iter()
            .filter(|function| {
                let file = function.file.as_str();
                !reaching.contains(&(file, function.name.as_str()))
                    && function.calls.iter().any(|(qualified, called)| {
                        let called = called.as_str();
                        let imported = &imports[file];
                        names.contains(called)
                            && if *qualified {
                                true
                            } else if local.contains(&(file, called)) {
                                reaching.contains(&(file, called))
                            } else {
                                imported.contains(called) || imported.contains("*")
                            }
                    })
            })
            .map(|function| (function.file.as_str(), function.name.as_str()))
            .collect();
        if added.is_empty() {
            break;
        }
        reaching.extend(added);
    }
    functions
        .iter()
        .filter(|function| reaching.contains(&(function.file.as_str(), function.name.as_str())))
        .filter_map(|function| function.action.clone())
        .collect()
}

fn rust_files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).expect("read a source directory") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The sources of this crate's library.
fn library_sources() -> Vec<Source> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|path| Source {
            file: path.display().to_string(),
            text: std::fs::read_to_string(&path).expect("read a source file"),
        })
        .collect()
}

/// Every registered action whose served input schema has `_version`.
fn declared_actions() -> BTreeSet<String> {
    registry()
        .iter()
        .filter(|spec| !spec.input_schema()["properties"]["_version"].is_null())
        .map(|spec| spec.name.to_string())
        .collect()
}

/// Compare the two sets and name every action that is in only one of them.
fn compare(reading: &BTreeSet<String>, declared: &BTreeSet<String>) -> Result<(), String> {
    let undeclared: Vec<&String> = reading.difference(declared).collect();
    let unread: Vec<&String> = declared.difference(reading).collect();
    if undeclared.is_empty() && unread.is_empty() {
        return Ok(());
    }
    Err(format!(
        "reads the version precondition without `precondition = ...` in its #[action]: \
         {undeclared:?}; declares a precondition its handler never reads: {unread:?}"
    ))
}

fn without_probes(actions: BTreeSet<String>) -> BTreeSet<String> {
    actions
        .into_iter()
        .filter(|name| !name.starts_with(PROBE_PREFIX))
        .collect()
}

// ── the schema ──────────────────────────────────────────────────────────────────────────

/// @verify=MCPVER.1
#[test]
fn versioned_tools_declare_an_integer_version() {
    let declared = without_probes(declared_actions());
    assert!(!declared.is_empty(), "no action declares `_version`");
    for name in &declared {
        let spec = registry().get(name).expect("a registered action");
        let tool = tool_json(spec);
        let schema = &tool["inputSchema"];
        let member = &schema["properties"]["_version"];
        assert_eq!(member["type"], "integer", "{name}: {member}");
        assert_eq!(member["minimum"], 1, "{name}: {member}");
        let description = member["description"].as_str().unwrap_or_default();
        assert!(
            description.contains("row's current version"),
            "{name}: {member}"
        );
        // `If-Match` may carry the value, so the schema never lists the member as required.
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        assert!(
            !required.contains(&json!("_version")),
            "{name}: {required:?}"
        );
    }
    let spec = registry().get("cards.spec_put").expect("cards.spec_put");
    let tool = tool_json(spec);
    assert_eq!(tool["name"], "cards_spec_put");
    let description = tool["inputSchema"]["properties"]["_version"]["description"]
        .as_str()
        .expect("a description");
    assert!(
        description.contains("Needed only when") && description.contains("already has a spec"),
        "{description}"
    );
}

/// @verify=MCPVER.2
#[test]
fn an_etag_tool_declares_a_string_version() {
    let spec = registry()
        .get("version_probes.etag")
        .expect("the ETag test action");
    let tool = tool_json(spec);
    assert_eq!(
        tool["inputSchema"]["properties"]["_version"]["type"], "string",
        "{tool}"
    );
}

/// @verify=MCPVER.3
#[test]
fn every_action_that_requires_a_version_declares_it() {
    let reading = actions_reading_the_precondition(&library_sources());
    assert!(
        reading.contains("cards.spec_put") && reading.contains("tool_bindings.update"),
        "the scan finds a direct and an indirect reader: {reading:?}"
    );
    if let Err(difference) = compare(&reading, &without_probes(declared_actions())) {
        panic!("{difference}");
    }
}

/// @verify=MCPVER.4
#[test]
fn an_undeclared_version_requirement_is_named() {
    let mut sources = library_sources();
    sources.push(Source {
        file: file!().to_owned(),
        text: include_str!("mcp_version_precondition.rs").to_owned(),
    });
    let reading = actions_reading_the_precondition(&sources);
    let difference = compare(&reading, &declared_actions())
        .expect_err("the undeclared test action must fail the comparison");
    assert!(
        difference.contains("[\"version_probes.undeclared\"]"),
        "{difference}"
    );
}

// ── the refusals ────────────────────────────────────────────────────────────────────────

struct Fixture {
    running: support::Running,
    mcp: support::Mcp,
    card: String,
    _pg: support::Pg,
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn invoke(running: &support::Running, action: &str, input: Value, expected: u16) -> Value {
    let (status, body) = running.invoke(action, ALICE, input, None, None, None).await;
    assert_eq!(status, expected, "{action}: {body}");
    output(&body).clone()
}

fn spec_input(card: &str, action: &str) -> Value {
    let met = |evidence: &str| json!({"met": true, "evidence": evidence});
    json!({
        "card_id": card,
        "story_persona": "a delivery team",
        "story_action": action,
        "story_benefit": "done is judged per scenario",
        "feature": "Feature: the work package\n  @verify=S1\n  Scenario: the one part\n    Given a work package\n    When it runs\n    Then it is judged\n",
        "dor": {
            "independent": met("no blocked-by link"),
            "negotiable": met("the outcome is fixed"),
            "valuable": met("the story names the benefit"),
            "estimable": met("baseline main@fe86861cfe, files crates/actions/src/precondition.rs"),
            "small": met("one work package"),
            "testable": met("every scenario carries @verify"),
        },
    })
}

/// A card whose work-package spec is at version 1, written over MCP without `_version`.
async fn card_with_a_spec() -> Fixture {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let project = invoke(
        &running,
        "projects.create",
        json!({"title": "Version precondition", "project_type_code": "delivery"}),
        201,
    )
    .await;
    let project = invoke(
        &running,
        "projects.get",
        json!({"id": text(&project, "id")}),
        200,
    )
    .await;
    let board_id = text(&project["boards"][0], "id");
    let board = invoke(&running, "boards.get", json!({"id": board_id}), 200).await;
    let lane = board["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let card = invoke(
        &running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": text(&lane["list"], "id"),
            "name": format!("Version card {}", Uuid::now_v7().simple()),
            "card_type_code": "feature",
        }),
        201,
    )
    .await;
    let card = text(&card, "id");
    let mut mcp = support::Mcp::connect(&running, ALICE).await;
    let created = mcp
        .call(
            "cards_spec_put",
            spec_input(&card, "the first version"),
            None,
        )
        .await;
    assert_eq!(created["isError"], false, "{created}");
    let fixture = Fixture {
        running,
        mcp,
        card,
        _pg: pg,
    };
    assert_eq!(fixture.stored().await["spec"]["version"], 1);
    fixture
}

impl Fixture {
    /// The stored spec document, through the real read.
    async fn stored(&self) -> Value {
        let input = json!({"card_id": self.card});
        invoke(&self.running, "cards.spec_get", input, 200).await
    }

    /// `cards_spec_put` over MCP, with `_version` exactly as given.
    async fn put(&mut self, version: Option<Value>) -> Value {
        let mut input = spec_input(&self.card, "the second version");
        if let Some(version) = version {
            input["_version"] = version;
        }
        self.mcp.call("cards_spec_put", input, None).await
    }
}

/// The problem document of a refused call.
fn refusal(result: &Value) -> &Value {
    assert_eq!(result["isError"], true, "{result}");
    let problem = &result["structuredContent"];
    assert_eq!(problem["status"], 412, "{result}");
    problem
}

/// A refusal that says a version was received, and nothing that says it is absent.
fn assert_unusable(problem: &Value) {
    let detail = problem["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("a version was received") && detail.contains("must be a JSON integer"),
        "{problem}"
    );
    assert!(
        !detail.contains("required") && !detail.contains("missing"),
        "{problem}"
    );
    assert_eq!(problem["errors"][0]["field"], "_version", "{problem}");
}

/// @verify=MCPVER.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_string_row_version_is_refused_as_unusable() {
    let mut fixture = card_with_a_spec().await;
    let before = fixture.stored().await;
    let result = fixture.put(Some(json!("1"))).await;
    assert_unusable(refusal(&result));
    assert_eq!(fixture.stored().await, before);
}

/// @verify=MCPVER.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_version_is_refused_as_required() {
    let mut fixture = card_with_a_spec().await;
    let before = fixture.stored().await;
    let result = fixture.put(None).await;
    let problem = refusal(&result);
    let detail = problem["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("is required"), "{problem}");
    assert_eq!(problem["current"]["version"], 1, "{problem}");
    assert_eq!(fixture.stored().await, before);
}

/// @verify=MCPVER.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_invalid_number_is_refused_as_unusable() {
    let mut fixture = card_with_a_spec().await;
    let before = fixture.stored().await;
    for version in [json!(0), json!(-1), json!(1.5)] {
        let result = fixture.put(Some(version)).await;
        assert_unusable(refusal(&result));
    }
    assert_eq!(fixture.stored().await, before);
}

/// @verify=MCPVER.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_integer_row_version_is_accepted() {
    let mut fixture = card_with_a_spec().await;
    let result = fixture.put(Some(json!(1))).await;
    assert_eq!(result["isError"], false, "{result}");
    let stored = fixture.stored().await;
    assert_eq!(stored["spec"]["version"], 2, "{stored}");

    // The same value as an HTTP `If-Match` header keeps working.
    let (status, body) = fixture
        .running
        .invoke(
            "cards.spec_put",
            ALICE,
            spec_input(&fixture.card, "the third version"),
            Some("2"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(fixture.stored().await["spec"]["version"], 3);
}

/// @verify=MCPVER.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_string_etag_reaches_the_action_unchanged() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let etag = "2026-12-31T18:15:31Z";

    let input = json!({"stored": etag, "_version": etag});
    let accepted = invoke(&running, "version_probes.etag", input, 200).await;
    assert_eq!(accepted["received"], etag);

    let input = json!({"stored": etag, "_version": "2026-12-31T18:15:32Z"});
    invoke(&running, "version_probes.etag", input, 412).await;

    let input = json!({"stored": "1", "_version": "1"});
    let accepted = invoke(&running, "version_probes.etag", input, 200).await;
    assert_eq!(accepted["received"], "1");
}

/// An optional version that cannot be used is refused too, never ignored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unusable_optional_version_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let absent = json!({"stored": ""});
    let accepted = invoke(&running, "version_probes.optional", absent, 200).await;
    assert_eq!(accepted["received"], Value::Null);

    let usable = json!({"stored": "", "_version": 3});
    let accepted = invoke(&running, "version_probes.optional", usable, 200).await;
    assert_eq!(accepted["received"], "3");

    let unusable = json!({"stored": "", "_version": "3"});
    let problem = invoke(&running, "version_probes.optional", unusable, 412).await;
    assert_unusable(&problem);
}
