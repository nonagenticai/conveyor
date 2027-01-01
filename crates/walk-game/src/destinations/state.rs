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

use crate::destinations::screens::{self, ActionSpec, BoardSpec, ScreenSpec, WriteSpec};
use crate::platform::problem::Problem;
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

/// The per-action form state for a screen action or a table row action: the catalog spec, the
/// resolved base prefill (resolved at open time, never a placeholder), and its describe form.
#[derive(Debug, Clone)]
pub struct ActionFormState {
    /// The action's catalog spec (a plain copy).
    pub spec: ActionSpec,
    /// The resolved base prefill; typed values override it on submit.
    pub input: Value,
    /// The held version of the row this action acts on (the write's `If-Match`); `None` for a
    /// screen action, which carries no row version.
    pub if_match: Option<i64>,
    /// The describe-driven form state.
    pub form: ActionForm,
}

/// The state of the job-artefact read a console action produced (P2).
#[derive(Debug, Clone, PartialEq)]
pub enum ArtefactsStatus {
    /// `GET /api/jobs/{id}/artefacts` is in flight.
    Loading,
    /// The route answered with the artefact list (`name, content_type, bytes, sha256`).
    Ready(Vec<Value>),
    /// The refusal, verbatim (a 404 unknown job, a 503 unconfigured store, …).
    Failed(String),
}

/// The artefact panel's state for the job the console produced.
#[derive(Debug, Clone, PartialEq)]
pub struct Artefacts {
    /// The job the console's invocation produced.
    pub job_id: String,
    /// The list read's state.
    pub status: ArtefactsStatus,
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

/// The open board action: a card/lane action sheet, or the move picker.
#[derive(Debug, Clone)]
pub struct BoardAction {
    /// The action name.
    pub action: String,
    /// The button label the row showed.
    pub label: String,
    /// The acted-on row's id (a card or a lane).
    pub row_id: String,
    /// The whole row (the map's values are the sheet's context).
    pub row: Value,
    /// A move: the input field the player picks a lane for (`list_id`).
    pub move_to: Option<String>,
    /// Whether an approval id is required (destructive).
    pub destructive: bool,
    /// The row's held version (the write's `If-Match`).
    pub if_match: Option<i64>,
    /// The input keys the row supplies (the id), merged into the submit.
    pub prefill: Value,
    /// The schema sheet's describe state.
    pub form: ActionForm,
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
    /// The job the console produced and its artefact list (P2).
    pub artefacts: Option<Artefacts>,
    /// The last artefact-download refusal or success, verbatim.
    pub download_outcome: Option<String>,
    /// The storyboard review's last outcome: the server refusal verbatim, or a short success
    /// line. Painted in place (like the write's), so a refusal never rebuilds the panel and
    /// never clears the typed voice-over values.
    pub storyboard_outcome: Option<String>,
    /// The open board action (a card/lane sheet or the move picker).
    pub board: Option<BoardAction>,
    /// The open screen or row action form.
    pub action: Option<ActionFormState>,
    /// The board's live topic, when the open screen subscribes.
    pub live_topic: Option<String>,
    /// The number of successful writes.
    pub writes: u32,
    /// The topic the last successful write subscribed to.
    pub subscribed: Option<String>,
    /// The stream's frame count when the screen last refetched.
    pub seen_frames: u32,
    /// The manifest length the reads were fetched against (a sign-in reloads them).
    pub manifest_len: usize,
    session_key: Option<(String, String)>,
    /// Whether the open screen was filled from the local samples.
    demo: bool,
    read_request: u64,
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
            artefacts: None,
            download_outcome: None,
            storyboard_outcome: None,
            board: None,
            action: None,
            live_topic: None,
            writes: 0,
            subscribed: None,
            seen_frames: 0,
            manifest_len: 0,
            session_key: None,
            demo: false,
            read_request: 0,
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

/// The read-request counter: bumped by every load of the open screen's reads (open, Refresh,
/// a manifest change), so a panel fetching its own per-record reads refreshes with them.
pub fn read_request() -> u64 {
    with(|state| state.read_request)
}

pub(super) fn touch() {
    with(|state| state.revision += 1);
}

/// Which source the open screen reads from: the live bridge, or the signed-out demo store.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Live,
    Demo,
}

pub fn source() -> Source {
    if runtime::demo_available() {
        Source::Demo
    } else {
        Source::Live
    }
}

pub fn is_demo() -> bool {
    source() == Source::Demo
}

/// The open destination's instance path, if one is open.
pub fn open_path() -> Option<String> {
    with(|state| state.open.as_ref().map(|open| open.path.clone()))
}

/// The open destination's path parameters (`project_id`, `card_id`, …).
pub fn open_params() -> BTreeMap<String, String> {
    with(|state| {
        state
            .open
            .as_ref()
            .map(|open| open.params.clone())
            .unwrap_or_default()
    })
}

/// The manifest length the open screen's reads were fetched against.
pub fn manifest_len() -> usize {
    with(|state| state.manifest_len)
}

/// Whether the screen was opened for another session or source. A guest whose sign-in fails
/// keeps no session key either way, so the source is compared too: the samples must leave.
pub fn session_changed() -> bool {
    let session = runtime::session_key();
    let demo = is_demo();
    with(|state| state.session_key != session || state.demo != demo)
}

/// The screen and session a request was sent for. Its answer is applied only while both still
/// stand, so a reply that outlives a workspace change or a sign-out says nothing to the next.
#[derive(Clone)]
pub(super) struct Sent {
    generation: u64,
    session: Option<(String, String)>,
}

/// Stamps a request from the open screen; `None` when no screen is open, or when the screen
/// still shows a session that has already been replaced.
pub(super) fn sent() -> Option<Sent> {
    if session_changed() {
        return None;
    }
    with(|state| {
        Some(Sent {
            generation: state.open.as_ref()?.generation,
            session: state.session_key.clone(),
        })
    })
}

impl Sent {
    /// Whether the request's own screen and session still stand.
    pub(super) fn current(&self) -> bool {
        self.same_session() && !stale(self.generation)
    }

    fn same_session(&self) -> bool {
        runtime::session_key() == self.session
    }
}

/// The open screen's catalog row.
pub fn open_spec() -> Option<ScreenSpec> {
    with(|state| state.open.as_ref().map(|open| open.spec.clone()))
}

/// One read block's current state.
/// Whether every read on the open screen has left the in-flight state. The panel's content is
/// laid out only then, so the ScrollArea's offset is a real offset and not a clamp against an
/// empty table — a rebuild that lands mid-load would preserve the clamp, not the player's
/// scroll.
pub fn reads_settled() -> bool {
    with(|state| {
        !state
            .reads
            .iter()
            .any(|read| matches!(read, ReadStatus::Loading))
    })
}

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
    let reads = spec.read_specs();
    let session = runtime::session_key();
    let demo = is_demo();
    super::meetings::panel::reset();
    super::council::reset();
    super::search::reset();
    super::improve::reset();
    super::handoff::reset();
    let generation = with(|state| {
        state.revision += 1;
        state.reads = vec![ReadStatus::Idle; reads.len()];
        state.write = None;
        state.console = None;
        state.artefacts = None;
        state.download_outcome = None;
        state.storyboard_outcome = None;
        state.board = None;
        state.live_topic = None;
        state.action = None;
        state.session_key = session;
        state.demo = demo;
        state.subscribed = None;
        state.open = Some(Open {
            path: path.to_string(),
            spec: spec.clone(),
            params: params.clone(),
            generation: state.revision,
        });
        state.revision
    });
    if spec.console {
        with(|state| {
            state.console = Some(console_form(manifest_default_action()));
        });
    }
    // The board's live topic (one stream: a new board replaces the old subscription).
    if runtime::session_key().is_some()
        && let Some(live) = spec.board().and_then(|board| board.live.as_ref())
        && let Some(topic) = screens::resolve_path(&live.topic, &params)
        && runtime::subscribe_topic(&topic).is_ok()
    {
        with(|state| {
            state.live_topic = Some(topic);
            state.seen_frames = runtime::sse_frames();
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
    super::meetings::panel::reset();
    super::council::reset();
    super::search::reset();
    super::improve::reset();
    super::handoff::reset();
    with(|state| {
        state.open = None;
        state.reads.clear();
        state.write = None;
        state.console = None;
        state.artefacts = None;
        state.download_outcome = None;
        state.storyboard_outcome = None;
        state.board = None;
        state.live_topic = None;
        state.action = None;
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

fn set_read(generation: u64, request: u64, index: usize, status: ReadStatus) {
    let session = runtime::session_key();
    let changed = with(|state| {
        // The generation guard, checked inside this borrow: a read from a screen the player
        // has left never lands on the one they are on.
        if state.open.as_ref().map(|open| open.generation) != Some(generation)
            || state.read_request != request
            || state.session_key != session
        {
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
    let Some((screen, params)) = with(|state| {
        state
            .open
            .as_ref()
            .map(|open| (open.spec.clone(), open.params.clone()))
    }) else {
        return;
    };
    let specs = screen.read_specs();
    let manifest_len = runtime::manifest_len();
    let request = with(|state| {
        state.read_request += 1;
        state.manifest_len = manifest_len;
        state.reads = vec![ReadStatus::Idle; specs.len()];
        state.revision += 1;
        state.read_request
    });
    // The session is not known yet: a read now would guess — and a GET read would issue an
    // `/api` request with nobody signed in. The route sync reloads once the boot settles.
    if !is_demo() && runtime::session_key().is_none() {
        return;
    }
    let demo = is_demo();
    if !demo && runtime::status() != crate::platform::runtime::Status::SignedIn {
        // No live read without a signed-in tenant: Booting has no session yet, and
        // TenantRequired / NoWorkspace / Error must not send tenant-scoped requests (#4430).
        return;
    }
    spawn_local(async move {
        let mut outputs: Vec<Option<Value>> = vec![None; specs.len()];
        for (index, spec) in specs.iter().enumerate() {
            if stale(generation)
                || with(|state| state.read_request) != request
                || session_changed()
                || demo != is_demo()
            {
                return;
            }
            if demo {
                // A link to a record the samples do not hold is missing as a whole: its
                // tenant-wide reads would otherwise dress an unknown record up as a real one.
                if !super::demo::known(&screen.path, &params) {
                    let label = super::demo::missing(&params);
                    set_read(generation, request, index, ReadStatus::Failed(label));
                    continue;
                }
                if spec.is_action() {
                    match super::demo::read_for_route(&spec.action, &params) {
                        // The read model holds the action's OUTPUT, exactly as `invoke` unwraps
                        // the live `{"output": …}` envelope; the demo store keeps the envelope.
                        Some(value) => {
                            let output = value.get("output").cloned().unwrap_or(value);
                            set_read(generation, request, index, ReadStatus::Ready(output));
                        }
                        None => set_read(
                            generation,
                            request,
                            index,
                            ReadStatus::Failed(super::demo::missing(&BTreeMap::new())),
                        ),
                    }
                    continue;
                }
                let path = spec
                    .get
                    .as_deref()
                    .and_then(|template| screens::resolve_path(template, &params));
                let Some(path) = path else {
                    set_read(
                        generation,
                        request,
                        index,
                        ReadStatus::Failed(
                            "this read's path parameter is not in the link".to_string(),
                        ),
                    );
                    continue;
                };
                match super::demo::read_get(&path) {
                    Some(value) => set_read(generation, request, index, ReadStatus::Ready(value)),
                    None => set_read(
                        generation,
                        request,
                        index,
                        ReadStatus::Failed(super::demo::missing(&BTreeMap::new())),
                    ),
                }
                continue;
            }
            let result = if spec.is_action() {
                if !runtime::granted(&spec.action) {
                    set_read(generation, request, index, ReadStatus::Denied);
                    continue;
                }
                let borrowed: Vec<Option<&Value>> =
                    outputs.iter().map(|value| value.as_ref()).collect();
                let Some(input) = screens::resolve_input(&spec.input, &params, &borrowed) else {
                    set_read(
                        generation,
                        request,
                        index,
                        ReadStatus::Failed(
                            "this read's input depends on a record above that did not load"
                                .to_string(),
                        ),
                    );
                    continue;
                };
                set_read(generation, request, index, ReadStatus::Loading);
                runtime::invoke_action(&spec.action, input, None, None).await
            } else {
                let path = spec
                    .get
                    .as_deref()
                    .and_then(|template| screens::resolve_path(template, &params));
                let Some(path) = path else {
                    set_read(
                        generation,
                        request,
                        index,
                        ReadStatus::Failed(
                            "this read's path parameter is not in the link".to_string(),
                        ),
                    );
                    continue;
                };
                set_read(generation, request, index, ReadStatus::Loading);
                runtime::get_json(&path).await
            };
            match result {
                Ok(value) => {
                    outputs[index] = Some(value.clone());
                    set_read(generation, request, index, ReadStatus::Ready(value));
                }
                Err(problem) => {
                    set_read(
                        generation,
                        request,
                        index,
                        ReadStatus::Failed(problem.text()),
                    );
                }
            }
        }
    });
}

/// Re-fetches the open screen's reads (a write's refresh, a stream frame, the palette's key).
pub fn refetch() {
    let generation = with(|state| state.open.as_ref().map(|open| open.generation));
    if let Some(generation) = generation {
        load_reads(generation);
        super::meetings::panel::refresh();
    }
}

/// Loads the reads and any newly granted write when the platform manifest arrives.
pub fn manifest_changed() {
    let Some((generation, write)) = with(|state| {
        state.open.as_ref().map(|open| {
            let write = if state.write.is_none() {
                open.spec.write.clone()
            } else {
                None
            };
            (open.generation, write)
        })
    }) else {
        return;
    };
    load_reads(generation);
    if let Some(write) = write {
        describe_write(write, generation);
    }
}

/// Refetches the open board when its live stream delivered a frame since the last refetch.
/// The board owns the one stream while it is open (the platform bridge holds one at a time).
pub fn stream_tick() {
    if with(|state| state.live_topic.is_none()) {
        return;
    }
    let frames = runtime::sse_frames();
    let changed = with(|state| {
        if state.seen_frames == frames {
            false
        } else {
            state.seen_frames = frames;
            true
        }
    });
    if changed {
        refetch();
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
    if is_demo() {
        let mut form = action_form(&write.action);
        if let Some(answer) = super::demo::describe(&write.action) {
            form.fields = fields_from_schema(answer.get("input").unwrap_or(&Value::Null));
            form.effect = answer
                .get("effect")
                .and_then(Value::as_str)
                .unwrap_or("write")
                .to_string();
            form.destructive = write.destructive;
            form.describe = DescribeStatus::Ready;
        } else {
            form.describe =
                DescribeStatus::Failed("The demo does not model this action.".to_string());
        }
        with(|state| {
            state.write = Some(form);
            state.revision += 1;
        });
        touch();
        return;
    }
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
                    if state.open.as_ref().map(|open| open.generation) != Some(generation) {
                        return;
                    }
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
    let Some(sent) = sent() else {
        return;
    };
    // Only a described form can have been filled in: an object validated before the screen was
    // reopened for another session finds a form that is still loading, and goes nowhere.
    let Some((write, destructive)) = with(|state| {
        let write = state.open.as_ref()?.spec.write.clone()?;
        let form = state.write.as_ref()?;
        (form.describe == DescribeStatus::Ready).then_some((write, form.destructive))
    }) else {
        return;
    };
    // A grant revoked after the form was described (workspace switch, manifest refresh) sends
    // nothing; the demo answers its local samples without a manifest.
    if !is_demo() && !runtime::granted(&write.action) {
        return;
    }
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
    if is_demo() {
        with(|state| {
            if let Some(form) = state.write.as_mut() {
                form.attempts += 1;
                form.outcome = None;
            }
        });
        match super::demo::submit(&write.action, &object) {
            Ok(_) => {
                set_outcome(Some(
                    "Demo data — the change is in memory only.".to_string(),
                ));
                refetch();
            }
            Err(message) => set_outcome(Some(message)),
        }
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
        let result = runtime::invoke_action(&write.action, object, None, approval.as_deref()).await;
        if !settle(&sent, result.is_ok()) {
            return;
        }
        match result {
            Ok(output) => {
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

/// Counts a write that landed for this session, and says whether its answer may still be shown.
fn settle(sent: &Sent, landed: bool) -> bool {
    if landed && sent.same_session() {
        with(|state| state.writes += 1);
    }
    sent.current()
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

// ── the board ────────────────────────────────────────────────────────────────────────────

/// The input the game fills before the player types: the row's own id, then every ActionSpec
/// mapping (input field ← row field), then the autofill constants — `$principal` resolving to
/// the signed-in principal, so convening a meeting never asks for an identifier.
fn initial_prefill(spec: &ActionSpec, row: &Value, row_id: &str) -> Value {
    let mut input = json!({ "id": row_id });
    let Some(map) = input.as_object_mut() else {
        return input;
    };
    for (input_field, row_field) in &spec.prefill_from_row {
        if let Some(value) = row.get(row_field) {
            map.insert(input_field.clone(), value.clone());
        }
    }
    for (input_field, value) in &spec.autofill {
        let resolved = if value == "$principal" {
            runtime::with(|rt| rt.principal_id().map(str::to_owned)).unwrap_or_default()
        } else {
            value.clone()
        };
        if !resolved.is_empty() {
            map.insert(input_field.clone(), json!(resolved));
        }
    }
    input
}

/// Opens a card's or lane's action: the lane picker for a move, the schema sheet otherwise.
pub fn board_action(spec: &ActionSpec, row: &Value) {
    if is_demo() {
        set_board_outcome(Some("The demo does not model this action.".to_string()));
        return;
    }
    if !runtime::granted(&spec.action) {
        return;
    }
    let row_id = screens::row_id(row);
    if row_id.is_empty() {
        return;
    }
    let if_match = spec.version_of(row);
    with(|state| {
        state.board = Some(BoardAction {
            action: spec.action.clone(),
            label: spec.label().to_string(),
            row_id: row_id.clone(),
            row: row.clone(),
            move_to: spec.move_to.clone(),
            destructive: spec.destructive,
            if_match,
            prefill: initial_prefill(spec, row, &row_id),
            form: action_form(&spec.action),
        });
        state.revision += 1;
    });
    touch();
    if spec.move_to.is_some() {
        // The picker draws from the board read; there is no schema to describe.
        with(|state| {
            if let Some(board) = state.board.as_mut() {
                board.form.describe = DescribeStatus::Ready;
                state.revision += 1;
            }
        });
        return;
    }
    let Some(sent) = sent() else {
        return;
    };
    let name = spec.action.clone();
    spawn_local(async move {
        let result = runtime::describe(&name).await;
        if !sent.current() || !board_is(&name, &row_id) {
            return;
        }
        match result {
            Ok(value) => {
                let mut fields = fields_from_schema(value.get("input").unwrap_or(&Value::Null));
                // The row supplies the id; asking the player to type it would be a lie.
                fields.retain(|field| field.name != "id");
                let effect = value
                    .get("effect")
                    .and_then(Value::as_str)
                    .unwrap_or("write")
                    .to_string();
                with(|state| {
                    if let Some(board) = state.board.as_mut() {
                        board.form.describe = DescribeStatus::Ready;
                        board.form.fields = fields;
                        board.form.destructive = board.destructive || effect == "destructive";
                        board.form.effect = effect;
                        state.revision += 1;
                    }
                });
                touch();
            }
            Err(problem) => {
                with(|state| {
                    if let Some(board) = state.board.as_mut() {
                        board.form.describe = DescribeStatus::Failed(problem.text());
                        state.revision += 1;
                    }
                });
                touch();
            }
        }
    });
}

/// The open board action, for the renderer.
pub fn board_action_state() -> Option<BoardAction> {
    with(|state| state.board.clone())
}

/// Closes the board action sheet.
pub fn board_cancel() {
    with(|state| {
        state.board = None;
        state.revision += 1;
    });
    touch();
}

/// Whether the open sheet is still the one a request was sent from.
fn board_is(action: &str, row_id: &str) -> bool {
    with(|state| {
        state
            .board
            .as_ref()
            .is_some_and(|board| board.action == action && board.row_id == row_id)
    })
}

/// Applies one board write's answer: the outcome goes to the sheet that sent it, and a
/// success or a stale version refetches the board.
fn board_settled(sent: &Sent, board: &BoardAction, result: Result<Value, Problem>) {
    if !settle(sent, result.is_ok()) {
        return;
    }
    let (outcome, reload) = match result {
        Ok(_) => (format!("{} succeeded", board.action), true),
        Err(problem) => (problem.text(), problem.status == 412),
    };
    if board_is(&board.action, &board.row_id) {
        set_board_outcome(Some(outcome));
    }
    if reload {
        refetch();
    }
}

/// Records the board action's outcome. It is painted in place (like the screen write's), so a
/// refusal never rebuilds the panel and never clears the typed values.
fn set_board_outcome(outcome: Option<String>) {
    with(|state| {
        if let Some(board) = state.board.as_mut() {
            board.form.outcome = outcome;
        }
    });
}

/// Moves the card of the open move action into `lane_id`.
pub fn board_pick_lane(lane_id: &str) {
    if is_demo() {
        set_board_outcome(Some("The demo does not model this action.".to_string()));
        return;
    }
    let Some(sent) = sent() else {
        return;
    };
    let Some((board, input)) = with(|state| {
        let board = state.board.clone()?;
        let target = board.move_to.clone()?;
        let mut input = board.prefill.clone();
        input.as_object_mut()?.insert(target, json!(lane_id));
        Some((board, input))
    }) else {
        return;
    };
    if !runtime::granted(&board.action) {
        return;
    }
    with(|state| {
        if let Some(current) = state.board.as_mut() {
            current.form.attempts += 1;
            current.form.outcome = None;
        }
    });
    spawn_local(async move {
        let result = runtime::invoke_action(&board.action, input, board.if_match, None).await;
        board_settled(&sent, &board, result);
    });
}

/// Submits the open schema action: the id comes from the row; a destructive action needs an
/// approval id before any request is sent, and a stale `If-Match` refetches the board.
pub fn board_submit(mut object: Value) {
    if is_demo() {
        set_board_outcome(Some("The demo does not model this action.".to_string()));
        return;
    }
    let (Some(sent), Some(board)) = (sent(), board_action_state()) else {
        return;
    };
    if !runtime::granted(&board.action) {
        return;
    }
    let approval = object
        .as_object_mut()
        .and_then(|map| map.remove("approval_id"))
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default();
    if board.form.destructive && approval.trim().is_empty() {
        set_board_outcome(Some(
            crate::ui::render::widgets::confirm::APPROVAL_REQUIRED.to_string(),
        ));
        return;
    }
    let mut input = board.prefill.clone();
    if let (Some(base), Some(extra)) = (input.as_object_mut(), object.as_object()) {
        for (key, value) in extra {
            base.insert(key.clone(), value.clone());
        }
    }
    with(|state| {
        if let Some(current) = state.board.as_mut() {
            current.form.attempts += 1;
            current.form.outcome = None;
        }
    });
    let approval = (!approval.trim().is_empty()).then_some(approval);
    spawn_local(async move {
        let result =
            runtime::invoke_action(&board.action, input, board.if_match, approval.as_deref()).await;
        board_settled(&sent, &board, result);
    });
}

/// The board's lanes and cards from the reads the loader filled (empty until they land).
pub fn board_rows(spec: &BoardSpec) -> Option<(Vec<Value>, Vec<Value>)> {
    let (board_index, cards_index) = with(|state| {
        state
            .open
            .as_ref()
            .and_then(|open| open.spec.board_read_indices())
    })?;
    let lanes = match read_status(board_index) {
        ReadStatus::Ready(view) => screens::lanes(&view, spec),
        _ => Vec::new(),
    };
    let cards = match read_status(cards_index) {
        ReadStatus::Ready(value) => screens::rows(&value).into_iter().cloned().collect(),
        _ => Vec::new(),
    };
    Some((lanes, cards))
}

// ── a screen / row action's form ─────────────────────────────────────────────────────────

/// Opens one of the open screen's catalog actions by index (a destination's button).
pub fn action_open(index: usize) {
    let Some(spec) = with(|state| {
        state
            .open
            .as_ref()
            .and_then(|open| open.spec.actions.get(index).cloned())
    }) else {
        return;
    };
    action_open_spec(spec);
}

/// Resolves an action's prefill against the screen's reads and opens its form. Shared by a
/// catalog action (`action_open`) and a table row's action (`row_action_open`).
fn action_open_spec(spec: ActionSpec) {
    action_open_spec_with(spec, None);
}

/// The row property's value sent as `If-Match`: the first row that carries it, across the
/// screen's reads in catalog order. A screen action names the property (`version`) and the
/// screen's reads carry the record it is about, so the first carrying row is its subject; a
/// row action supplies the clicked row's value directly.
fn resolve_if_match(key: Option<&str>, reads: &[ReadStatus]) -> Option<i64> {
    let key = key?;
    for read in reads {
        if let ReadStatus::Ready(value) = read {
            for row in screens::rows(value) {
                if let Some(version) = screens::row_value(row, key).and_then(Value::as_i64) {
                    return Some(version);
                }
            }
        }
    }
    None
}

/// The shared open path: `explicit_if_match` carries a clicked row's version; a screen action
/// resolves it from the reads through `ActionSpec::if_match_key`.
fn action_open_spec_with(spec: ActionSpec, explicit_if_match: Option<i64>) {
    if with(|state| state.open.is_none()) {
        return;
    }
    // The base prefill resolves against the reads already fetched, exactly as a read input does.
    let resolved = with(|state| {
        let open = state.open.as_ref()?;
        let borrowed: Vec<Option<&Value>> = state
            .reads
            .iter()
            .map(|read| match read {
                ReadStatus::Ready(value) => Some(value),
                _ => None,
            })
            .collect();
        let input = screens::resolve_input(&spec.input, &open.params, &borrowed)?;
        let if_match = explicit_if_match
            .or_else(|| resolve_if_match(spec.if_match_key.as_deref(), &state.reads));
        Some((input, if_match))
    });
    let Some((input, if_match)) = resolved else {
        // The record the prefill points at has not loaded: keep the form open and say so.
        let mut form = action_form(&spec.action);
        form.describe =
            DescribeStatus::Failed("this action's prefill is not in the reads yet".to_string());
        with(|state| {
            state.action = Some(ActionFormState {
                spec,
                input: Value::Null,
                form,
                if_match: explicit_if_match,
            });
            state.revision += 1;
        });
        touch();
        return;
    };
    if is_demo() {
        let mut form = action_form(&spec.action);
        match super::demo::describe(&spec.action) {
            Some(answer) => {
                form.fields = fields_from_schema(answer.get("input").unwrap_or(&Value::Null));
                form.effect = answer
                    .get("effect")
                    .and_then(Value::as_str)
                    .unwrap_or("write")
                    .to_string();
                form.destructive = spec.destructive;
                form.describe = DescribeStatus::Ready;
            }
            None => {
                form.describe =
                    DescribeStatus::Failed("The demo does not model this action.".to_string());
            }
        }
        with(|state| {
            state.action = Some(ActionFormState {
                spec,
                input,
                form,
                if_match,
            });
            state.revision += 1;
        });
        touch();
        return;
    }
    if !runtime::granted(&spec.action) {
        return;
    }
    let action = spec.action.clone();
    let destructive_base = spec.destructive;
    let generation = with(|state| state.open.as_ref().map(|open| open.generation));
    with(|state| {
        state.action = Some(ActionFormState {
            spec,
            input,
            if_match,
            form: action_form(&action),
        });
        state.revision += 1;
    });
    touch();
    spawn_local(async move {
        match runtime::describe(&action).await {
            Ok(value) => {
                let fields = fields_from_schema(value.get("input").unwrap_or(&Value::Null));
                let effect = value
                    .get("effect")
                    .and_then(Value::as_str)
                    .unwrap_or("write")
                    .to_string();
                let destructive = destructive_base || effect == "destructive";
                with(|state| {
                    if state.open.as_ref().map(|open| open.generation) != generation {
                        return;
                    }
                    if let Some(action_state) = state.action.as_mut()
                        && action_state.spec.action == action
                    {
                        action_state.form.describe = DescribeStatus::Ready;
                        action_state.form.fields = fields;
                        action_state.form.effect = effect;
                        action_state.form.destructive = destructive;
                        state.revision += 1;
                    }
                });
                touch();
            }
            Err(problem) => {
                with(|state| {
                    if state.open.as_ref().map(|open| open.generation) != generation {
                        return;
                    }
                    if let Some(action_state) = state.action.as_mut()
                        && action_state.spec.action == action
                    {
                        action_state.form.describe = DescribeStatus::Failed(problem.text());
                        state.revision += 1;
                    }
                });
                touch();
            }
        }
    });
}

/// Opens a table row's action: the row's value fills the action's `key`, then the same open path.
pub fn row_action_open(read_index: usize, row_index: usize, action_index: usize) {
    let Some(row_spec) = with(|state| {
        state.open.as_ref().and_then(|open| {
            open.spec
                .read_specs()
                .get(read_index)
                .and_then(|read| read.row_actions.get(action_index))
                .cloned()
        })
    }) else {
        return;
    };
    let Some(row) = with(|state| match state.reads.get(read_index) {
        Some(ReadStatus::Ready(value)) => screens::rows(value).into_iter().nth(row_index).cloned(),
        _ => None,
    }) else {
        return;
    };
    // The row's held version travels beside the input, so no prefill key can overwrite it.
    let if_match = row_spec
        .if_match_key
        .as_deref()
        .and_then(|key| screens::row_value(&row, key))
        .and_then(Value::as_i64);
    let Some(row_value) = row
        .get(row_spec.field.as_str())
        .and_then(Value::as_str)
        .map(str::to_string)
    else {
        return;
    };
    // Keep the spec's fixed input keys; the row's value fills (or overwrites) its own key, then
    // the spec's column mappings fill theirs as strings.
    let mut prefill = row_spec.input.clone();
    if !prefill.is_object() {
        prefill = Value::Object(serde_json::Map::new());
    }
    if let Some(map) = prefill.as_object_mut() {
        map.insert(row_spec.key.clone(), json!(row_value));
        for (input_key, row_field) in &row_spec.prefill_from_row {
            if let Some(value) = row.get(row_field.as_str()) {
                let text = value
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| value.to_string());
                map.insert(input_key.clone(), json!(text));
            }
        }
    }
    action_open_spec_with(
        ActionSpec {
            action: row_spec.action,
            label: row_spec.label,
            destructive: row_spec.destructive,
            input: prefill,
            if_match_key: row_spec.if_match_key,
            move_to: None,
            prefill_from_row: Vec::new(),
            autofill: Vec::new(),
        },
        if_match,
    );
}

/// The open action form's state (a screen action or a row action), for the renderer.
pub fn action_state() -> Option<ActionFormState> {
    with(|state| state.action.clone())
}

/// Closes the action form.
pub fn action_close() {
    with(|state| {
        state.action = None;
        state.revision += 1;
    });
    touch();
}

/// Submits the open action: the base prefill fills only keys the player did not type, then the
/// demo store or the live bridge answers. A success refetches; a refusal is kept verbatim.
pub fn action_submit(mut object: Value) {
    let (Some(sent), Some(action_state)) = (sent(), action_state()) else {
        return;
    };
    // The schema and whether this action is destructive are only known once describe answers;
    // a submit before that could not carry the approval gate the destructive path requires.
    if action_state.form.describe != DescribeStatus::Ready {
        return;
    }
    // A grant revoked after the form opened sends nothing; the demo answers its local samples
    // without a manifest.
    if !is_demo() && !runtime::granted(&action_state.spec.action) {
        return;
    }
    if let (Some(base), Some(map)) = (action_state.input.as_object(), object.as_object_mut()) {
        for (key, value) in base {
            if !map.contains_key(key) {
                map.insert(key.clone(), value.clone());
            }
        }
    }
    // The approval gate, exactly as the write path has it: a destructive action refuses an
    // empty approval id with the shell's own words before anything is sent, and the id rides
    // the invocation as `approval_id`, never inside the input. Only a destructive action's
    // `approval_id` is the gate's: a non-destructive action may name its own input field
    // `approval_id` (approvals.decide names the approval it decides), and it stays in the input.
    let approval: Option<String> = if action_state.form.destructive {
        let approval = object
            .as_object_mut()
            .and_then(|map| map.remove("approval_id"))
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_default();
        if approval.trim().is_empty() {
            set_action_outcome(Some(
                crate::ui::render::widgets::confirm::APPROVAL_REQUIRED.to_string(),
            ));
            return;
        }
        Some(approval)
    } else {
        None
    };
    with(|state| {
        if let Some(action_state) = state.action.as_mut() {
            action_state.form.attempts += 1;
            action_state.form.outcome = None;
        }
    });
    if is_demo() {
        match super::demo::submit(&action_state.spec.action, &object) {
            Ok(_) => {
                set_action_outcome(Some(
                    "Demo data — the change is in memory only.".to_string(),
                ));
                refetch();
            }
            Err(message) => set_action_outcome(Some(message)),
        }
        return;
    }
    let action = action_state.spec.action.clone();
    let if_match = action_state.if_match;
    spawn_local(async move {
        let result = runtime::invoke_action(&action, object, if_match, approval.as_deref()).await;
        if !sent.current() {
            return;
        }
        let open = with(|state| {
            state
                .action
                .as_ref()
                .is_some_and(|open| open.spec.action == action)
        });
        match result {
            Ok(_) => {
                if open {
                    set_action_outcome(None);
                }
                refetch();
            }
            Err(problem) if open => set_action_outcome(Some(problem.text())),
            Err(_) => {}
        }
    });
}

fn set_action_outcome(outcome: Option<String>) {
    with(|state| {
        if let Some(action_state) = state.action.as_mut() {
            action_state.form.outcome = outcome;
        }
    });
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
    if is_demo() {
        let mut form = action_form(action);
        form.describe = DescribeStatus::Failed("The demo does not model this action.".to_string());
        with(|state| {
            state.console = Some(form);
            state.revision += 1;
        });
        touch();
        return;
    }
    if !runtime::granted(action) {
        return;
    }
    with(|state| {
        state.console = Some(action_form(action));
        state.revision += 1;
    });
    touch();
    let Some(sent) = sent() else {
        return;
    };
    let action = action.to_string();
    spawn_local(async move {
        let result = runtime::describe(&action).await;
        if !sent.current() || !console_is(&action) {
            return;
        }
        match result {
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

/// Whether the console still shows the action a request was sent for.
fn console_is(action: &str) -> bool {
    with(|state| {
        state
            .console
            .as_ref()
            .is_some_and(|form| form.action == action)
    })
}

/// Submits the console's selected action (any manifest action, schema-rendered).
pub fn console_submit(mut object: Value) {
    if is_demo() {
        console_outcome(Some("The demo does not model this action.".to_string()));
        return;
    }
    let (Some(sent), Some(form)) = (sent(), console_state()) else {
        return;
    };
    let action = form.action.clone();
    if action.is_empty() || form.describe != DescribeStatus::Ready {
        return;
    }
    if !runtime::granted(&action) {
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
        let result = runtime::invoke_action(&action, object, None, approval.as_deref()).await;
        if !settle(&sent, result.is_ok()) || !console_is(&action) {
            return;
        }
        match result {
            Ok(output) => {
                console_outcome(Some(format!("{action} succeeded")));
                // A media action answers `{job_id}`: its outputs are run artefacts behind the
                // job, so the destination reads them next. A direct action (produce.speech,
                // decks.render) has no job and leaves the panel as it was.
                if let Some(job_id) = output
                    .get("job_id")
                    .and_then(Value::as_str)
                    .filter(|job_id| !job_id.is_empty())
                {
                    load_artefacts(job_id.to_string());
                }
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

// ── a produced job's artefacts ────────────────────────────────────────────────────────────

/// Reads `GET /api/jobs/{id}/artefacts` for the job the console produced. The list is a literal
/// JSON read through the same session headers as an action; a 404 or 503 is kept verbatim. The
/// generation guard keeps a slow read from landing on a screen the player has left.
fn load_artefacts(job_id: String) {
    if is_demo() {
        with(|state| {
            state.artefacts = Some(Artefacts {
                job_id,
                status: ArtefactsStatus::Failed("the demo has no artefacts".to_string()),
            });
            state.revision += 1;
        });
        touch();
        return;
    }
    let Some(sent) = sent() else {
        return;
    };
    with(|state| {
        state.artefacts = Some(Artefacts {
            job_id: job_id.clone(),
            status: ArtefactsStatus::Loading,
        });
        state.download_outcome = None;
        state.revision += 1;
    });
    touch();
    spawn_local(async move {
        let path = format!("/api/jobs/{job_id}/artefacts");
        let result = runtime::get_json(&path).await;
        if !sent.current() {
            return;
        }
        with(|state| {
            let Some(artefacts) = state.artefacts.as_mut() else {
                return;
            };
            if artefacts.job_id != job_id {
                return;
            }
            artefacts.status = match result {
                Ok(value) => {
                    ArtefactsStatus::Ready(screens::rows(&value).into_iter().cloned().collect())
                }
                Err(problem) => ArtefactsStatus::Failed(problem.text()),
            };
            state.revision += 1;
        });
        touch();
    });
}

/// The artefact panel's state, for the renderer and the e2e surface.
pub fn artefacts() -> Option<Artefacts> {
    with(|state| state.artefacts.clone())
}

/// The last download's outcome line (a success, or the server's refusal verbatim).
pub fn download_outcome() -> Option<String> {
    with(|state| state.download_outcome.clone())
}

/// Fetches one artefact's bytes through the authenticated host download. Only the status and a
/// refusal body are needed here: the browser is handed the blob, the destination never plays it
/// inline (the Bevy pin enables neither audio nor a video decoder).
pub fn download_artefact(index: usize) {
    if is_demo() {
        set_download_outcome(Some("the demo has no artefacts".to_string()));
        return;
    }
    let Some(sent) = sent() else {
        return;
    };
    let Some((job_id, name)) = with(|state| {
        let artefacts = state.artefacts.as_ref()?;
        let ArtefactsStatus::Ready(rows) = &artefacts.status else {
            return None;
        };
        let row = rows.get(index)?;
        let name = row.get("name").and_then(Value::as_str)?;
        if name.is_empty() {
            return None;
        }
        Some((artefacts.job_id.clone(), name.to_string()))
    }) else {
        return;
    };
    set_download_outcome(None);
    let path = format!("/api/jobs/{job_id}/artefacts/{}", percent_segment(&name));
    spawn_local(async move {
        let result = runtime::download_artefact(&path, &name).await;
        if !sent.current() {
            return;
        }
        match result {
            Ok(()) => set_download_outcome(Some(format!("saved {name}"))),
            Err(problem) => set_download_outcome(Some(problem.text())),
        }
    });
}

fn set_download_outcome(outcome: Option<String>) {
    with(|state| state.download_outcome = outcome);
}

/// Percent-encodes one path segment. An artefact name is a server-supplied file name, so it is
/// encoded rather than trusted as URL text (the web's `encode_uri_component` rule).
fn percent_segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The readable state the e2e surface publishes (`window.__walkGame.destinations()`).
pub fn snapshot() -> Value {
    with(|state| {
        let reads: Vec<Value> = state
            .open
            .as_ref()
            .map(|open| {
                open.spec
                    .read_specs()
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
        // The console carries the same describe-driven form as the write, so it publishes the same
        // field list. Without it a caller sees an action it is asked to fill in and no way to know
        // which fields that is.
        let console_fields = state
            .console
            .as_ref()
            .map(fields_snapshot)
            .unwrap_or_default();
        let console = state.console.as_ref().map(|form| {
            json!({
                "action": form.action,
                "state": describe_word(&form.describe),
                "destructive": form.destructive,
                "attempts": form.attempts,
                "outcome": form.outcome,
                "fields": console_fields,
            })
        });
        let board = state.open.as_ref().and_then(|open| {
            let spec = open.spec.board()?;
            let (board_index, cards_index) = open.spec.board_read_indices()?;
            let lanes: Vec<Value> = match state.reads.get(board_index) {
                Some(ReadStatus::Ready(view)) => screens::lanes(view, spec)
                    .into_iter()
                    .map(|lane| {
                        let cards: Vec<Value> = match state.reads.get(cards_index) {
                            Some(ReadStatus::Ready(page)) => {
                                screens::lane_cards(&screens::rows(page), &lane, &spec.lane_key)
                                    .into_iter()
                                    .map(|card| {
                                        json!({
                                            "id": screens::row_id(card),
                                            "name": screens::row_name(card),
                                            "list_id": card.get(&spec.lane_key).cloned(),
                                            "version": card.get("version").cloned(),
                                            "status": card.get("status").cloned(),
                                            "card_type_code": card.get("card_type_code").cloned(),
                                        })
                                    })
                                    .collect()
                            }
                            _ => Vec::new(),
                        };
                        json!({
                            "id": screens::row_id(&lane),
                            "name": screens::row_name(&lane),
                            "version": lane.get("version").cloned(),
                            "cards": cards,
                        })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let action = state.board.as_ref().map(|board| {
                json!({
                    "action": board.action,
                    "row": board.row_id,
                    "state": describe_word(&board.form.describe),
                    "destructive": board.form.destructive,
                    "move_to": board.move_to,
                    "attempts": board.form.attempts,
                    "outcome": board.form.outcome,
                })
            });
            Some(json!({ "lanes": lanes, "action": action }))
        });
        // The destination's planned names that this role does not hold: the honest gate. A name
        // the manifest grants is reachable through the console, so it is not repeated here.
        let planned: Vec<Value> = state
            .open
            .as_ref()
            .map(|open| {
                open.spec
                    .planned
                    .iter()
                    .filter(|name| !runtime::granted(name.as_str()))
                    .map(|name| json!({ "action": name, "status": "planned" }))
                    .collect()
            })
            .unwrap_or_default();
        let artefacts = state.artefacts.as_ref().map(|artefacts| {
            let (status, items, error) = match &artefacts.status {
                ArtefactsStatus::Loading => ("loading", Value::Array(Vec::new()), Value::Null),
                ArtefactsStatus::Ready(rows) => ("ready", Value::Array(rows.clone()), Value::Null),
                ArtefactsStatus::Failed(message) => {
                    ("error", Value::Array(Vec::new()), json!(message))
                }
            };
            json!({
                "job_id": artefacts.job_id,
                "state": status,
                "items": items,
                "error": error,
                "outcome": state.download_outcome,
            })
        });
        let action_snapshot = state.action.as_ref().map(|action| {
            json!({
                "action": action.spec.action,
                "state": describe_word(&action.form.describe),
                "outcome": action.form.outcome,
            })
        });
        json!({
            "open": state.open.as_ref().map(|open| open.path.clone()),
            "path": state.open.as_ref().map(|open| open.spec.path.clone()),
            "title": state.open.as_ref().map(|open| open.spec.title.clone()),
            "level": state.open.as_ref().and_then(|open| open.spec.level),
            "reads": reads,
            "write": write,
            "action": action_snapshot,
            "console": console,
            "planned": planned,
            "artefacts": artefacts,
            "board": board,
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
