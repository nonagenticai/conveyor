//! The destination screen's live state (P6, F-UI5): the open screen, its reads, the write.
//!
//! Same shape as the platform runtime: a thread-local `RefCell` (wasm is single-threaded and
//! the async flows never cross threads), a revision the renderer rebuilds on, and the
//! generation guard P5 measured — a slow read from a screen the player has left must never
//! overwrite the screen they are on.
//!
//! The reads are sequential: a detail read may take its input from the row the list above it
//! produced (`@0:/items/0/id`), so each read resolves its input against the outputs already
//! fetched. A read the manifest does not grant is `Denied` and renders the denied state, never
//! a control; a refusal from the server is kept verbatim (`platform::problem`'s mapping).

use std::cell::RefCell;
use std::collections::BTreeMap;

use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::destinations::screens::{self, ScreenSpec, WriteSpec};
use crate::platform::runtime;
use crate::ui::schema::{FieldSpec, fields_from_schema};

/// One read block's state.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadStatus {
    /// Not fetched yet (the screen just opened).
    Idle,
    /// The request is in flight.
    Loading,
    /// The action answered; the value feeds the table.
    Ready(Value),
    /// The manifest does not carry the action: the control is absent, the block denied.
    Denied,
    /// The refusal, verbatim.
    Failed(String),
}

/// The state of one `actions.describe` call.
#[derive(Debug, Clone, PartialEq)]
pub enum DescribeStatus {
    /// The describe call is in flight.
    Loading,
    /// The schema is known; the form can render.
    Ready,
    /// The describe call was refused.
    Failed(String),
}

/// One action's describable form state (the destination's write, or the console's action).
#[derive(Debug, Clone, PartialEq)]
pub struct ActionForm {
    /// The action name.
    pub action: String,
    /// The describe answer.
    pub describe: DescribeStatus,
    /// The fields the schema renders.
    pub fields: Vec<FieldSpec>,
    /// Whether the action is destructive (the confirmation gate).
    pub destructive: bool,
    /// The describe answer's `effect` word.
    pub effect: String,
    /// The last server refusal (or client refusal), verbatim.
    pub outcome: Option<String>,
    /// How many submissions this form has seen.
    pub attempts: u32,
}

/// The open screen.
#[derive(Debug, Clone)]
pub struct Open {
    /// The instance path (`/runs/abc-123`).
    pub path: String,
    /// The catalog row.
    pub spec: ScreenSpec,
    /// The path parameters.
    pub params: BTreeMap<String, String>,
    /// The generation this screen was opened at.
    pub generation: u64,
}

/// The whole screen state.
#[derive(Default)]
pub struct State {
    /// Bumped on every change; the renderer rebuilds when it moves.
    pub revision: u64,
    /// The open screen, if any.
    pub open: Option<Open>,
    /// The read blocks' states, in catalog order.
    pub reads: Vec<ReadStatus>,
    /// The destination's primary write.
    pub write: Option<ActionForm>,
    /// The console's selected action (only on a `console` screen).
    pub console: Option<ActionForm>,
    /// The number of successful writes.
    pub writes: u32,
    /// The topic the last successful write subscribed to.
    pub subscribed: Option<String>,
    /// The stream's frame count when the screen last refetched.
    pub seen_frames: u32,
    /// The manifest length the reads were fetched against (a sign-in reloads them).
    pub manifest_len: usize,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State::new()) };
}

impl State {
    const fn new() -> Self {
        Self {
            revision: 0,
            open: None,
            reads: Vec::new(),
            write: None,
            console: None,
            writes: 0,
            subscribed: None,
            seen_frames: 0,
            manifest_len: 0,
        }
    }
}

/// Reads the state.
pub fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|state| f(&mut state.borrow_mut()))
}

/// The current revision (what the renderer watches).
pub fn revision() -> u64 {
    with(|state| state.revision)
}

fn touch() {
    with(|state| state.revision += 1);
}

/// The open destination's instance path, if one is open.
pub fn open_path() -> Option<String> {
    with(|state| state.open.as_ref().map(|open| open.path.clone()))
}

/// The manifest length the open screen's reads were fetched against.
pub fn manifest_len() -> usize {
    with(|state| state.manifest_len)
}

/// The open screen's catalog row.
pub fn open_spec() -> Option<ScreenSpec> {
    with(|state| state.open.as_ref().map(|open| open.spec.clone()))
}

/// One read block's current state.
pub fn read_status(index: usize) -> ReadStatus {
    with(|state| state.reads.get(index).cloned().unwrap_or(ReadStatus::Idle))
}

/// The floor the open destination lives on.
pub fn open_level() -> Option<u32> {
    with(|state| state.open.as_ref().and_then(|open| open.spec.level))
}

/// Whether a screen is open.
pub fn is_open() -> bool {
    with(|state| state.open.is_some())
}

/// Opens the destination an instance path names. Returns `false` when no catalog row matches
/// (the route is not a destination; the caller keeps the world where it is).
pub fn open(path: &str) -> bool {
    let screens = screens::load();
    let Some((spec, params)) = screens::match_path(&screens, path) else {
        return false;
    };
    let generation = with(|state| {
        state.revision += 1;
        state.reads = vec![ReadStatus::Idle; spec.reads.len()];
        state.write = None;
        state.console = None;
        state.subscribed = None;
        state.open = Some(Open {
            path: path.to_string(),
            spec: spec.clone(),
            params,
            generation: state.revision,
        });
        state.revision
    });
    if spec.console {
        with(|state| {
            state.console = Some(console_form(manifest_default_action()));
        });
    }
    load_reads(generation);
    if let Some(write) = &spec.write {
        describe_write(write.clone(), generation);
    }
    touch();
    true
}

/// Closes the screen (Back, Esc or a new room selection).
pub fn close() {
    with(|state| {
        state.open = None;
        state.reads.clear();
        state.write = None;
        state.console = None;
        state.subscribed = None;
        state.revision += 1;
    });
}

fn stale(generation: u64) -> bool {
    with(|state| {
        state
            .open
            .as_ref()
            .map(|open| open.generation != generation)
            .unwrap_or(true)
    })
}

fn set_read(generation: u64, index: usize, status: ReadStatus) {
    let changed = with(|state| {
        // The generation guard, checked inside this borrow: a read from a screen the player
        // has left never lands on the one they are on.
        if state.open.as_ref().map(|open| open.generation) != Some(generation) {
            return false;
        }
        if let Some(slot) = state.reads.get_mut(index) {
            *slot = status;
            state.revision += 1;
            true
        } else {
            false
        }
    });
    if changed {
        touch();
    }
}

/// Fetches every read block sequentially, so a dependent input can resolve against the
/// outputs above it.
pub fn load_reads(generation: u64) {
    let Some((specs, params)) = with(|state| {
        state
            .open
            .as_ref()
            .map(|open| (open.spec.reads.clone(), open.params.clone()))
    }) else {
        return;
    };
    let manifest_len = runtime::manifest_len();
    with(|state| {
        state.manifest_len = manifest_len;
        state.reads = vec![ReadStatus::Idle; specs.len()];
        state.revision += 1;
    });
    spawn_local(async move {
        let mut outputs: Vec<Option<Value>> = vec![None; specs.len()];
        for (index, spec) in specs.iter().enumerate() {
            if stale(generation) {
                return;
            }
            let result = if spec.is_action() {
                if !runtime::granted(&spec.action) {
                    set_read(generation, index, ReadStatus::Denied);
                    continue;
                }
                let borrowed: Vec<Option<&Value>> =
                    outputs.iter().map(|value| value.as_ref()).collect();
                let Some(input) = screens::resolve_input(&spec.input, &params, &borrowed) else {
                    set_read(
                        generation,
                        index,
                        ReadStatus::Failed(
                            "this read's input depends on a record above that did not load"
                                .to_string(),
                        ),
                    );
                    continue;
                };
                set_read(generation, index, ReadStatus::Loading);
                runtime::invoke_action(&spec.action, input, None, None).await
            } else {
                let path = spec
                    .get
                    .as_deref()
                    .and_then(|template| screens::resolve_path(template, &params));
                let Some(path) = path else {
                    set_read(
                        generation,
                        index,
                        ReadStatus::Failed(
                            "this read's path parameter is not in the link".to_string(),
                        ),
                    );
                    continue;
                };
                set_read(generation, index, ReadStatus::Loading);
                runtime::get_json(&path).await
            };
            match result {
                Ok(value) => {
                    outputs[index] = Some(value.clone());
                    set_read(generation, index, ReadStatus::Ready(value));
                }
                Err(problem) => set_read(generation, index, ReadStatus::Failed(problem.text())),
            }
        }
    });
}

/// Re-fetches the open screen's reads (a write's refresh, a stream frame, the palette's key).
pub fn refetch() {
    let generation = with(|state| state.open.as_ref().map(|open| open.generation));
    if let Some(generation) = generation {
        load_reads(generation);
    }
}

fn action_form(action: &str) -> ActionForm {
    ActionForm {
        action: action.to_string(),
        describe: DescribeStatus::Loading,
        fields: Vec::new(),
        destructive: false,
        effect: String::new(),
        outcome: None,
        attempts: 0,
    }
}

/// Describes the destination's primary write and builds its schema form.
fn describe_write(write: WriteSpec, generation: u64) {
    if !runtime::granted(&write.action) {
        return;
    }
    with(|state| state.write = Some(action_form(&write.action)));
    touch();
    spawn_local(async move {
        match runtime::describe(&write.action).await {
            Ok(value) => {
                let fields = fields_from_schema(value.get("input").unwrap_or(&Value::Null));
                let effect = value
                    .get("effect")
                    .and_then(Value::as_str)
                    .unwrap_or("write")
                    .to_string();
                let destructive = write.destructive || effect == "destructive";
                with(|state| {
                    if state.open.as_ref().map(|open| open.generation) != Some(generation) {
                        return;
                    }
                    if let Some(form) = state.write.as_mut() {
                        form.describe = DescribeStatus::Ready;
                        form.fields = fields;
                        form.effect = effect;
                        form.destructive = destructive;
                        state.revision += 1;
                    }
                });
                touch();
            }
            Err(problem) => {
                with(|state| {
                    if let Some(form) = state.write.as_mut() {
                        form.describe = DescribeStatus::Failed(problem.text());
                        state.revision += 1;
                    }
                });
                touch();
            }
        }
    });
}

/// The approval id field a destructive write (or console action) renders.
pub fn approval_field() -> FieldSpec {
    FieldSpec::text("approval_id", "Approval id (required)", false)
        .with_hint("The walk never acquires an approval on your behalf.")
}

/// The fields the screen's write form renders (appending the approval id when destructive).
pub fn write_fields() -> Vec<FieldSpec> {
    with(|state| {
        let Some(form) = state.write.as_ref() else {
            return Vec::new();
        };
        let mut fields = form.fields.clone();
        if form.destructive {
            fields.push(approval_field());
        }
        fields
    })
}

/// The label the write button carries.
pub fn write_label() -> String {
    with(|state| {
        state
            .open
            .as_ref()
            .and_then(|open| open.spec.write.as_ref())
            .map(|write| write.label.clone())
            .unwrap_or_default()
    })
}

/// The write's `ActionForm`, if one is being described or is ready.
pub fn write_form() -> Option<ActionForm> {
    with(|state| state.write.clone())
}

/// Submits the destination write: splits the approval id out of the form object, refuses a
/// destructive write without one (the shell's words, verbatim), then invokes. A success
/// refetches the reads and subscribes to the record's topic; a refusal is kept verbatim.
pub fn submit_write(mut object: Value) {
    let Some((write, destructive)) = with(|state| {
        state.open.as_ref().and_then(|open| {
            let write = open.spec.write.clone()?;
            let destructive = state
                .write
                .as_ref()
                .map(|form| form.destructive)
                .unwrap_or(write.destructive);
            Some((write, destructive))
        })
    }) else {
        return;
    };
    let approval = object
        .as_object_mut()
        .and_then(|map| map.remove("approval_id"))
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default();
    if destructive && approval.trim().is_empty() {
        set_outcome(Some(
            crate::ui::render::widgets::confirm::APPROVAL_REQUIRED.to_string(),
        ));
        return;
    }
    // No revision bump: a submit keeps the typed values on screen until the server answers (a
    // refusal must not clear the form). The outcome line is painted in place.
    with(|state| {
        if let Some(form) = state.write.as_mut() {
            form.attempts += 1;
            form.outcome = None;
        }
    });
    let approval = (!approval.trim().is_empty()).then_some(approval);
    spawn_local(async move {
        match runtime::invoke_action(&write.action, object, None, approval.as_deref()).await {
            Ok(output) => {
                with(|state| state.writes += 1);
                set_outcome(Some(format!("{} succeeded", write.action)));
                let topic = subscribe_topic(&write, &output);
                if let Some(topic) = topic
                    && runtime::subscribe_topic(&topic).is_ok()
                {
                    with(|state| {
                        state.subscribed = Some(topic);
                        state.revision += 1;
                    });
                    touch();
                }
                refetch();
            }
            Err(problem) => set_outcome(Some(problem.text())),
        }
    });
}

/// The topic a successful write follows: the catalog's template (`$id` from the output), or
/// `governed_asset:$id` when the output carries an id.
fn subscribe_topic(write: &WriteSpec, output: &Value) -> Option<String> {
    let id = output.get("id").and_then(Value::as_str).unwrap_or("");
    let template = write.subscribe.as_deref().unwrap_or("governed_asset:$id");
    if template.contains("$id") && id.is_empty() {
        return None;
    }
    Some(template.replace("$id", id))
}

fn set_outcome(outcome: Option<String>) {
    with(|state| {
        if let Some(form) = state.write.as_mut() {
            form.outcome = outcome;
        }
    });
}

/// The destination write's last outcome (a server refusal, verbatim, or the success line).
pub fn write_outcome() -> Option<String> {
    with(|state| state.write.as_ref().and_then(|form| form.outcome.clone()))
}

// ── the action console ───────────────────────────────────────────────────────────────────

fn manifest_default_action() -> String {
    runtime::manifest_names()
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn console_form(action: String) -> ActionForm {
    let mut form = action_form(&action);
    if action.is_empty() {
        form.describe = DescribeStatus::Ready;
    }
    form
}

/// Selects an action in the console and describes it.
pub fn console_select(action: &str) {
    if action.is_empty() {
        return;
    }
    with(|state| {
        state.console = Some(action_form(action));
        state.revision += 1;
    });
    touch();
    let action = action.to_string();
    spawn_local(async move {
        match runtime::describe(&action).await {
            Ok(value) => {
                let fields = fields_from_schema(value.get("input").unwrap_or(&Value::Null));
                let effect = value
                    .get("effect")
                    .and_then(Value::as_str)
                    .unwrap_or("write")
                    .to_string();
                with(|state| {
                    if let Some(form) = state.console.as_mut() {
                        form.describe = DescribeStatus::Ready;
                        form.fields = fields;
                        form.destructive = effect == "destructive";
                        form.effect = effect;
                        state.revision += 1;
                    }
                });
                touch();
            }
            Err(problem) => {
                with(|state| {
                    if let Some(form) = state.console.as_mut() {
                        form.describe = DescribeStatus::Failed(problem.text());
                        state.revision += 1;
                    }
                });
                touch();
            }
        }
    });
}

/// The console's selected form.
pub fn console_state() -> Option<ActionForm> {
    with(|state| state.console.clone())
}

/// Submits the console's selected action (any manifest action, schema-rendered).
pub fn console_submit(mut object: Value) {
    let Some(form) = console_state() else {
        return;
    };
    let action = form.action.clone();
    if action.is_empty() {
        return;
    }
    let approval = object
        .as_object_mut()
        .and_then(|map| map.remove("approval_id"))
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default();
    if form.destructive && approval.trim().is_empty() {
        console_outcome(Some(
            crate::ui::render::widgets::confirm::APPROVAL_REQUIRED.to_string(),
        ));
        return;
    }
    with(|state| {
        if let Some(form) = state.console.as_mut() {
            form.attempts += 1;
            form.outcome = None;
        }
    });
    let approval = (!approval.trim().is_empty()).then_some(approval);
    spawn_local(async move {
        match runtime::invoke_action(&action, object, None, approval.as_deref()).await {
            Ok(_output) => {
                with(|state| state.writes += 1);
                console_outcome(Some(format!("{action} succeeded")));
            }
            Err(problem) => console_outcome(Some(problem.text())),
        }
    });
}

fn console_outcome(outcome: Option<String>) {
    with(|state| {
        if let Some(form) = state.console.as_mut() {
            form.outcome = outcome;
        }
    });
}

/// The readable state the e2e surface publishes (`window.__walkGame.destinations()`).
pub fn snapshot() -> Value {
    with(|state| {
        let reads: Vec<Value> = state
            .open
            .as_ref()
            .map(|open| {
                open.spec
                    .reads
                    .iter()
                    .zip(state.reads.iter())
                    .map(|(spec, status)| {
                        let (status_word, rows, error) = match status {
                            ReadStatus::Idle => ("idle", 0, None),
                            ReadStatus::Loading => ("loading", 0, None),
                            ReadStatus::Ready(value) => ("ready", screens::rows(value).len(), None),
                            ReadStatus::Denied => ("denied", 0, None),
                            ReadStatus::Failed(message) => ("error", 0, Some(message.clone())),
                        };
                        json!({
                            "action": spec.action,
                            "title": spec.title,
                            "status": status_word,
                            "rows": rows,
                            "error": error,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let fields = state
            .write
            .as_ref()
            .map(fields_snapshot)
            .unwrap_or_default();
        let write = state.write.as_ref().map(|form| {
            json!({
                "action": form.action,
                "state": describe_word(&form.describe),
                "destructive": form.destructive,
                "effect": form.effect,
                "attempts": form.attempts,
                "outcome": form.outcome,
                "fields": fields,
            })
        });
        let console = state.console.as_ref().map(|form| {
            json!({
                "action": form.action,
                "state": describe_word(&form.describe),
                "destructive": form.destructive,
                "attempts": form.attempts,
                "outcome": form.outcome,
            })
        });
        json!({
            "open": state.open.as_ref().map(|open| open.path.clone()),
            "path": state.open.as_ref().map(|open| open.spec.path.clone()),
            "title": state.open.as_ref().map(|open| open.spec.title.clone()),
            "level": state.open.as_ref().and_then(|open| open.spec.level),
            "reads": reads,
            "write": write,
            "console": console,
            "writes": state.writes,
            "subscribed": state.subscribed,
        })
    })
}

/// The form fields as the e2e spec reads them: the key to fill and whether it is required.
fn fields_snapshot(form: &ActionForm) -> Vec<Value> {
    form.fields
        .iter()
        .map(|field| {
            let kind = match &field.kind {
                crate::ui::schema::FieldKind::Text => "text",
                crate::ui::schema::FieldKind::LongText => "longtext",
                crate::ui::schema::FieldKind::Integer { .. } => "integer",
                crate::ui::schema::FieldKind::Number { .. } => "number",
                crate::ui::schema::FieldKind::Boolean => "boolean",
                crate::ui::schema::FieldKind::Enum { .. } => "enum",
                crate::ui::schema::FieldKind::Json => "json",
            };
            json!({ "name": field.name, "required": field.required, "kind": kind })
        })
        .collect()
}

fn describe_word(status: &DescribeStatus) -> &'static str {
    match status {
        DescribeStatus::Loading => "loading",
        DescribeStatus::Ready => "ready",
        DescribeStatus::Failed(_) => "error",
    }
}
