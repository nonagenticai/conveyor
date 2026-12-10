//! Meetings reads and writes scoped to the current destination and authenticated tenant.

use std::cell::RefCell;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use super::{Binding, Detail, Job, Note, Position, Thread};
use crate::destinations::state::{self, ReadStatus};
use crate::platform::runtime;

#[derive(Clone, Debug, Default)]
pub(super) enum Load<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Context {
    generation: u64,
    session: (String, String),
    card: String,
}

/// Which drive control's form sheet the room currently shows; `None` shows only the buttons.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Drive {
    #[default]
    None,
    Agenda,
    Position(String),
    Defer(String),
    Close(String),
    Minutes,
    Request,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Room {
    context: Option<Context>,
    bindings_request: u64,
    notes_request: u64,
    pub jobs: Load<Jobs>,
    pub job: Option<Job>,
    pub bindings: Load<Vec<Binding>>,
    pub binding: Option<Binding>,
    pub positions: Load<Vec<Position>>,
    pub threads: Load<Vec<Thread>>,
    pub thread: Option<String>,
    pub notes: Load<Vec<Note>>,
    pub pending: bool,
    pub outcome: Option<String>,
    pub draft: String,
    pub drive: Drive,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct Jobs {
    pub items: Vec<Job>,
    pub next_cursor: Option<String>,
}

#[derive(Deserialize)]
struct Messages {
    threads: Vec<Thread>,
    messages: Vec<Note>,
}

thread_local! {
    static ROOM: RefCell<Room> = RefCell::new(Room::default());
}

fn with<R>(f: impl FnOnce(&mut Room) -> R) -> R {
    ROOM.with(|room| f(&mut room.borrow_mut()))
}

pub(super) fn model() -> Room {
    with(|room| room.clone())
}

pub(super) fn reset() {
    with(|room| *room = Room::default());
}

pub(super) fn detail() -> Option<Detail> {
    let ReadStatus::Ready(value) = state::read_status(0) else {
        return None;
    };
    let detail = serde_json::from_value::<Detail>(value).ok()?;
    let path = state::open_path()?;
    (path.strip_prefix("/meetings/")? == detail.meeting.id).then_some(detail)
}

fn context(detail: &Detail) -> Option<Context> {
    Some(Context {
        generation: state::with(|state| state.open.as_ref().map(|open| open.generation))?,
        session: runtime::session_key()?,
        card: detail.meeting.card_id.clone(),
    })
}

fn active(context: &Context) -> bool {
    runtime::session_key().as_ref() == Some(&context.session)
        && state::with(|state| state.open.as_ref().map(|open| open.generation))
            == Some(context.generation)
        && with(|room| room.context.as_ref() == Some(context))
}

pub(super) fn sync() {
    if !state::open_spec().is_some_and(|spec| spec.path == "/meetings/:id")
        || with(|room| room.context.is_some())
    {
        return;
    }
    let Some(context) = detail().as_ref().and_then(context) else {
        return;
    };
    with(|room| room.context = Some(context));
    load_threads();
}

pub(super) fn refresh() {
    load_threads();
    if let Some(thread) = with(|room| room.thread.clone()) {
        load_notes(&thread);
    }
}

async fn invoke<T: DeserializeOwned>(action: &str, input: Value) -> Result<T, String> {
    let output = runtime::invoke_action(action, input, None, None)
        .await
        .map_err(|problem| problem.text())?;
    serde_json::from_value(output).map_err(|error| format!("{action}: {error}"))
}

fn read<T: DeserializeOwned + 'static>(
    action: &'static str,
    input: Value,
    apply: impl FnOnce(&mut Room, Result<T, String>) + 'static,
) {
    let Some(context) = with(|room| room.context.clone()) else {
        return;
    };
    if !active(&context) || !runtime::granted(action) {
        return;
    }
    state::touch();
    spawn_local(async move {
        if !active(&context) || !runtime::granted(action) {
            return;
        }
        let result = invoke(action, input).await;
        if active(&context) {
            with(|room| apply(room, result));
            state::touch();
        }
    });
}

impl<T> From<Result<T, String>> for Load<T> {
    fn from(result: Result<T, String>) -> Self {
        match result {
            Ok(value) => Self::Ready(value),
            Err(message) => Self::Failed(message),
        }
    }
}

pub(super) fn load_jobs(more: bool) {
    if !["meetings.invite", "job_catalogue.list", "job_bindings.list"]
        .into_iter()
        .all(runtime::granted)
    {
        return;
    }
    let previous = with(|room| match &room.jobs {
        Load::Loading => None,
        Load::Ready(page) if more => Some(page.clone()),
        _ => Some(Jobs::default()),
    });
    let Some(previous) = previous else {
        return;
    };
    if more && previous.next_cursor.is_none() {
        return;
    }
    let mut input = json!({"limit": 25});
    if let Some(cursor) = &previous.next_cursor {
        input["cursor"] = json!(cursor);
    }
    with(|room| room.jobs = Load::Loading);
    read("job_catalogue.list", input, move |room, result| {
        room.jobs = result
            .map(|page: Jobs| {
                let mut items = previous.items;
                items.extend(page.items);
                Jobs {
                    items,
                    next_cursor: page.next_cursor,
                }
            })
            .into();
    });
}

pub(super) fn select_job(job: Job) {
    if !runtime::granted("job_bindings.list")
        || with(|room| {
            matches!(room.bindings, Load::Loading)
                && room
                    .job
                    .as_ref()
                    .is_some_and(|current| current.id == job.id)
        })
    {
        return;
    }
    let id = job.id.clone();
    let request = with(|room| {
        room.job = Some(job);
        room.bindings = Load::Loading;
        room.binding = None;
        room.bindings_request += 1;
        room.bindings_request
    });
    read(
        "job_bindings.list",
        json!({"job_id":id}),
        move |room, result| {
            if room.bindings_request == request {
                room.bindings = result
                    .map(|mut bindings: Vec<Binding>| {
                        bindings.retain(|binding| binding.job_id == id && binding.is_agent());
                        bindings
                    })
                    .into();
            }
        },
    );
}

pub(super) fn select_binding(binding: Binding) {
    with(|room| room.binding = Some(binding));
    state::touch();
}

pub(super) fn load_positions() {
    if !runtime::granted("positions.list") || with(|room| matches!(room.positions, Load::Loading)) {
        return;
    }
    with(|room| room.positions = Load::Loading);
    read(
        "positions.list",
        json!({"status":"active"}),
        |room, result| {
            room.positions = result
                .map(|mut positions: Vec<Position>| {
                    positions.retain(Position::occupied);
                    positions
                })
                .into();
        },
    );
}

fn load_threads() {
    if !runtime::granted("messages.list") || with(|room| matches!(room.threads, Load::Loading)) {
        return;
    }
    let Some(card) = with(|room| room.context.as_ref().map(|context| context.card.clone())) else {
        return;
    };
    with(|room| room.threads = Load::Loading);
    read(
        "messages.list",
        json!({"subject_kind":"card","subject_id":card,"include_closed":true}),
        move |room, result| {
            room.threads = result
                .map(|output: Messages| {
                    output
                        .threads
                        .into_iter()
                        .filter(|thread| thread.belongs_to(&card))
                        .collect()
                })
                .into();
        },
    );
}

pub(super) fn select_thread(id: &str) {
    let valid = with(|room| {
        matches!(&room.threads, Load::Ready(threads)
        if threads.iter().any(|thread| thread.id == id))
    });
    if !valid {
        return;
    }
    with(|room| {
        if room.thread.as_deref() != Some(id) {
            room.thread = Some(id.to_owned());
            room.draft.clear();
            room.notes = Load::Idle;
        }
    });
    load_notes(id);
}

fn load_notes(id: &str) {
    if !runtime::granted("messages.list") || with(|room| matches!(room.notes, Load::Loading)) {
        return;
    }
    let id = id.to_owned();
    let request = with(|room| {
        room.notes = Load::Loading;
        room.notes_request += 1;
        room.notes_request
    });
    read(
        "messages.list",
        json!({"thread_id":id}),
        move |room, result| {
            if room.notes_request == request {
                room.notes = result.map(|output: Messages| output.messages).into();
            }
        },
    );
}

pub(super) fn respond(response: &str) {
    let Some(input) =
        detail().and_then(|detail| runtime::with(|rt| detail.respond(rt.principal_id(), response)))
    else {
        return;
    };
    let success = if response == "accepted" {
        "Attendance accepted."
    } else {
        "Attendance declined."
    };
    write("meetings.respond", input, success, |_| state::refetch());
}

pub(super) fn invite(seat: &str) {
    let Some(detail) = detail() else {
        return;
    };
    let Some(binding) = with(|room| room.binding.clone()) else {
        return;
    };
    if detail.has_binding(&binding.id) {
        return;
    }
    let Some(input) = detail.meeting.invite(&binding, seat) else {
        return;
    };
    write("meetings.invite", input, "Invitation recorded.", |_| {
        with(|room| room.binding = None);
        state::refetch();
    });
}

pub(super) fn open_thread(position: &Position) {
    let Some(meeting) = detail() else {
        return;
    };
    let new_thread = with(|room| {
        matches!(&room.threads, Load::Ready(threads)
        if !threads.iter().any(|thread| thread.position_id == position.id && thread.status == "open"))
    });
    if !new_thread {
        return;
    }
    let Some(input) = position.open_card_thread(&meeting.meeting.card_id) else {
        return;
    };
    write("messages.open_thread", input, "Thread opened.", |output| {
        if let Ok(thread) = serde_json::from_value::<Thread>(output)
            && detail().is_some_and(|detail| thread.belongs_to(&detail.meeting.card_id))
        {
            with(|room| {
                room.thread = Some(thread.id.clone());
                room.draft.clear();
                room.notes = Load::Idle;
            });
            load_notes(&thread.id);
        }
        load_threads();
    });
}

pub(super) fn post(object: Value) {
    let Some(intent) = object.get("intent").and_then(Value::as_str) else {
        return;
    };
    let Some(body) = object.get("body").and_then(Value::as_str) else {
        return;
    };
    let selected = with(|room| {
        if let Load::Ready(threads) = &room.threads
            && let Some(id) = &room.thread
        {
            return threads.iter().find(|thread| &thread.id == id).cloned();
        }
        None
    });
    let Some(thread) = selected else {
        return;
    };
    let Some(input) = thread.post(intent, body) else {
        with(|room| room.outcome = Some("Enter a message before posting.".into()));
        state::touch();
        return;
    };
    with(|room| room.draft = body.to_owned());
    write("messages.post", input, "Message posted.", move |_| {
        with(|room| room.draft.clear());
        load_notes(&thread.id);
    });
}

/// Opens one drive control's form sheet (the panel swaps the button for the form).
pub(super) fn set_drive(drive: Drive) {
    with(|room| room.drive = drive);
    state::touch();
}

fn refusal(message: &'static str) {
    with(|room| room.outcome = Some(message.into()));
    state::touch();
}

/// A drive write landed: close the sheet and re-read the room the write moved.
fn drive_done(_: Value) {
    with(|room| room.drive = Drive::None);
    state::refetch();
}

pub(super) fn agenda_add(object: Value) {
    let kind = object
        .get("resolved_kind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let resolved = object
        .get("resolved_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(input) = detail().and_then(|detail| {
        runtime::with(|rt| detail.agenda_add(rt.principal_id(), kind, resolved))
    }) else {
        refusal("This meeting takes no agenda item right now.");
        return;
    };
    write(
        "meetings.agenda_add",
        input,
        "Agenda item added.",
        drive_done,
    );
}

pub(super) fn take_position(object: Value) {
    let Some(item) = with(|room| match &room.drive {
        Drive::Position(id) => Some(id.clone()),
        _ => None,
    }) else {
        return;
    };
    let stance = object
        .get("stance")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let rationale = object
        .get("rationale")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(input) = detail().and_then(|detail| {
        runtime::with(|rt| detail.position(rt.principal_id(), &item, stance, rationale))
    }) else {
        refusal("Your seat cannot take this position right now.");
        return;
    };
    write("meetings.position", input, "Position recorded.", drive_done);
}

pub(super) fn defer_item(object: Value) {
    let Some(item) = with(|room| match &room.drive {
        Drive::Defer(id) => Some(id.clone()),
        _ => None,
    }) else {
        return;
    };
    let reason = object
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(input) = detail()
        .and_then(|detail| runtime::with(|rt| detail.defer(rt.principal_id(), &item, reason)))
    else {
        refusal("This item cannot be deferred right now.");
        return;
    };
    write("meetings.defer", input, "Item deferred.", drive_done);
}

pub(super) fn close_item(object: Value) {
    let Some(item) = with(|room| match &room.drive {
        Drive::Close(id) => Some(id.clone()),
        _ => None,
    }) else {
        return;
    };
    let outcome = object.get("outcome").and_then(Value::as_str);
    let Some(input) = detail().and_then(|detail| {
        runtime::with(|rt| detail.close_item(rt.principal_id(), &item, outcome))
    }) else {
        refusal("This item cannot be closed right now.");
        return;
    };
    write("meetings.close_item", input, "Item closed.", drive_done);
}

/// `meetings.close`: the convener ends the meeting. No form — the meeting id is already known,
/// so asking the player to type it would be asking them to type a uuid.
pub(super) fn close_meeting() {
    let Some(input) =
        detail().and_then(|detail| runtime::with(|rt| detail.close_meeting(rt.principal_id())))
    else {
        refusal("A seated participant can close a live meeting.");
        return;
    };
    write("meetings.close", input, "Meeting closed.", drive_done);
}

/// `messages.resolve`: the thread is finished, so it stops asking for an answer. The store
/// records who resolved it; the client sends only the thread it is showing.
pub(super) fn resolve_thread(id: String) {
    write(
        "messages.resolve",
        json!({"id": id}),
        "Thread resolved.",
        |_| refresh(),
    );
}

pub(super) fn publish_minutes(object: Value) {
    let approval = object
        .get("approval_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let title = object
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(input) = detail().and_then(|detail| {
        runtime::with(|rt| detail.minutes_publish(rt.principal_id(), approval, title))
    }) else {
        refusal("The minutes need the chair's approval id and a title.");
        return;
    };
    write(
        "meetings.minutes_publish",
        input,
        "Minutes published.",
        drive_done,
    );
}

/// `approvals.request`: the question the player typed is the gate's description; the meeting's
/// card is its parent and the server names the requester from the session, so the client sends
/// no identity. The refusal names both guards the builder enforces.
pub(super) fn request_approval(object: Value) {
    let question = object
        .get("question")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(input) = detail().and_then(|detail| detail.request_approval(question)) else {
        refusal("The request needs a question, and the meeting to hold a card.");
        return;
    };
    write(
        "approvals.request",
        input,
        "Approval requested.",
        drive_done,
    );
}

fn write(
    action: &'static str,
    input: Value,
    success: &'static str,
    on_success: impl FnOnce(Value) + 'static,
) {
    let Some(context) = with(|room| room.context.clone()) else {
        return;
    };
    if !active(&context) || !runtime::granted(action) || with(|room| room.pending) {
        return;
    }
    with(|room| {
        room.pending = true;
        room.outcome = None;
    });
    state::touch();
    spawn_local(async move {
        if !active(&context) || !runtime::granted(action) {
            return;
        }
        let result = runtime::invoke_action(action, input, None, None).await;
        if !active(&context) {
            return;
        }
        with(|room| room.pending = false);
        match result {
            Ok(output) => {
                with(|room| room.outcome = Some(success.to_owned()));
                on_success(output);
            }
            Err(problem) => with(|room| room.outcome = Some(problem.text())),
        };
        state::touch();
    });
}
