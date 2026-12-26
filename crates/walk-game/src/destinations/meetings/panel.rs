//! The in-world meeting room, roster picker, and card conversation.

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::Value;

use super::session::{self, Drive, Load, Room};
use super::{Detail, INVITATION_SEATS, ITEM_OUTCOMES, Note, RESOLVED_KINDS, STANCES};
use crate::destinations::{screens, state};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::schema::{FieldKind, FieldSpec};
use crate::ui::tokens::Tokens;

const NOTE_FORM: &str = "dest.meeting.note";
const AGENDA_FORM: &str = "dest.meeting.agenda";
const POSITION_FORM: &str = "dest.meeting.position";
const DEFER_FORM: &str = "dest.meeting.defer";
const CLOSE_FORM: &str = "dest.meeting.close";
const MINUTES_FORM: &str = "dest.meeting.minutes";
const REQUEST_FORM: &str = "dest.meeting.request";

pub(in crate::destinations) fn reset() {
    session::reset();
}

pub(in crate::destinations) fn sync() {
    session::sync();
}

pub(in crate::destinations) fn refresh() {
    session::refresh();
}

pub(in crate::destinations) fn submit(forms: &mut Forms) {
    if let Some(object) = forms.take_submitted(NOTE_FORM) {
        session::post(object);
    }
    if let Some(object) = forms.take_submitted(AGENDA_FORM) {
        session::agenda_add(object);
    }
    if let Some(object) = forms.take_submitted(POSITION_FORM) {
        session::take_position(object);
    }
    if let Some(object) = forms.take_submitted(DEFER_FORM) {
        session::defer_item(object);
    }
    if let Some(object) = forms.take_submitted(CLOSE_FORM) {
        session::close_item(object);
    }
    if let Some(object) = forms.take_submitted(MINUTES_FORM) {
        session::publish_minutes(object);
    }
    if let Some(object) = forms.take_submitted(REQUEST_FORM) {
        session::request_approval(object);
    }
}

fn navigate(path: String) {
    let mut route = runtime::route_now();
    route.dest = Some(path);
    runtime::write_route(route);
}

pub(in crate::destinations) fn spawn_list(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    page: &Value,
) {
    let rows = screens::rows(page);
    if rows.is_empty() {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            "No meetings in this tenant.",
        );
        return;
    }
    let can_open = runtime::granted("meetings.get");
    for row in rows {
        let Some(id) = row.get("id").and_then(Value::as_str) else {
            continue;
        };
        let name = screens::cell(row, "card_name");
        let status = screens::cell(row, "status");
        let label = format!("{name} · {status}");
        if can_open {
            let path = format!("/meetings/{id}");
            action(
                commands,
                parent,
                tokens,
                format!("dest.meeting.open.{id}"),
                label,
                move || {
                    navigate(path.clone());
                },
            );
        } else {
            style::spawn_line(commands, parent, tokens, TextRole::Body, label);
        }
    }
}

pub(in crate::destinations) fn spawn_room(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
) {
    action(
        commands,
        parent,
        tokens,
        "dest.meeting.back",
        "All meetings",
        || {
            navigate("/meetings".into());
        },
    );
    let Some(detail) = session::detail() else {
        match state::read_status(0) {
            state::ReadStatus::Idle | state::ReadStatus::Loading => {
                style::spawn_line(commands, parent, tokens, TextRole::Hint, "Loading meeting…");
            }
            state::ReadStatus::Denied => {
                style::spawn_line(
                    commands,
                    parent,
                    tokens,
                    TextRole::Hint,
                    "Meeting detail is unavailable to this role.",
                );
            }
            state::ReadStatus::Failed(message) => {
                style::spawn_line(commands, parent, tokens, TextRole::Body, message);
            }
            state::ReadStatus::Ready(_) => {
                style::spawn_line(
                    commands,
                    parent,
                    tokens,
                    TextRole::Body,
                    "The meeting response was incomplete.",
                );
            }
        }
        return;
    };
    let room = session::model();
    let principal = runtime::with(|rt| rt.principal_id().map(str::to_owned));
    let meeting = &detail.meeting;
    keyed_line(
        commands,
        parent,
        tokens,
        "dest.meeting.name",
        TextRole::Title,
        meeting.card_name.clone(),
    );
    style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Hint,
        format!("{} · {}", meeting.meeting_type_name, meeting.status),
    );
    if room.pending {
        style::spawn_line(commands, parent, tokens, TextRole::Hint, "Saving…");
    }
    if let Some(outcome) = &room.outcome {
        keyed_line(
            commands,
            parent,
            tokens,
            "dest.meeting.outcome",
            TextRole::Body,
            outcome.clone(),
        );
    }
    attendance(
        commands,
        parent,
        tokens,
        &detail,
        &room,
        principal.as_deref(),
    );
    agenda(commands, parent, tokens, &detail);
    driving(
        commands,
        parent,
        tokens,
        forms,
        &detail,
        &room,
        principal.as_deref(),
    );
    conversation(commands, parent, tokens, forms, &room, principal.as_deref());
}

fn attendance(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    detail: &Detail,
    room: &Room,
    principal: Option<&str>,
) {
    style::spawn_line(commands, parent, tokens, TextRole::Label, "Attendance");
    if let Some(seat) = detail.own_seat(principal) {
        keyed_line(
            commands,
            parent,
            tokens,
            "dest.meeting.self",
            TextRole::Body,
            format!("Your seat · {} · {}", seat.seat, seat.response_state),
        );
        if runtime::granted("meetings.respond") && !room.pending {
            for (response, label, key) in [
                ("accepted", "Join meeting", "dest.meeting.join"),
                ("declined", "Decline", "dest.meeting.decline"),
            ] {
                if detail.respond(principal, response).is_some() {
                    action(commands, parent, tokens, key, label, move || {
                        session::respond(response)
                    });
                }
            }
        }
    } else {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            "You do not have a seat in this meeting.",
        );
    }
    for seat in &detail.attendance {
        if seat.participant_kind == "app_user" && Some(seat.participant_id.as_str()) == principal {
            continue;
        }
        let who = if seat.participant_kind == "job_binding" {
            "Agent"
        } else {
            "Player"
        };
        let label = room
            .job
            .as_ref()
            .and_then(|job| match &room.bindings {
                Load::Ready(bindings)
                    if bindings
                        .iter()
                        .any(|binding| binding.id == seat.participant_id) =>
                {
                    Some(job.title.as_str())
                }
                _ => None,
            })
            .unwrap_or(seat.participant_id.as_str());
        keyed_line(
            commands,
            parent,
            tokens,
            format!("dest.meeting.seat.{}", seat.participant_id),
            TextRole::Body,
            format!(
                "{who} · {label} · {} · {}",
                seat.seat, seat.invitation_state
            ),
        );
    }
    if detail.meeting.accepts_attendance()
        && ["meetings.invite", "job_catalogue.list", "job_bindings.list"]
            .into_iter()
            .all(runtime::granted)
    {
        invite_picker(commands, parent, tokens, detail, room);
    }
}

fn invite_picker(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    detail: &Detail,
    room: &Room,
) {
    match &room.jobs {
        Load::Idle => action(
            commands,
            parent,
            tokens,
            "dest.meeting.invite",
            "Invite agent",
            || session::load_jobs(false),
        ),
        Load::Loading => {
            style::spawn_line(commands, parent, tokens, TextRole::Hint, "Loading jobs…");
        }
        Load::Failed(message) => {
            style::spawn_line(commands, parent, tokens, TextRole::Body, message.clone());
            action(
                commands,
                parent,
                tokens,
                "dest.meeting.jobs.retry",
                "Retry jobs",
                || session::load_jobs(false),
            );
        }
        Load::Ready(page) => {
            if let Some(job) = &room.job {
                style::spawn_line(
                    commands,
                    parent,
                    tokens,
                    TextRole::Label,
                    format!("Agent bindings for {}", job.title),
                );
                match &room.bindings {
                    Load::Idle | Load::Loading => {
                        style::spawn_line(
                            commands,
                            parent,
                            tokens,
                            TextRole::Hint,
                            "Loading bindings…",
                        );
                    }
                    Load::Failed(message) => {
                        style::spawn_line(
                            commands,
                            parent,
                            tokens,
                            TextRole::Body,
                            message.clone(),
                        );
                    }
                    Load::Ready(bindings) => {
                        let eligible = bindings
                            .iter()
                            .filter(|binding| !detail.has_binding(&binding.id))
                            .peekable();
                        spawn_bindings(commands, parent, tokens, room, eligible);
                    }
                }
            }
            if page.items.is_empty() {
                style::spawn_line(
                    commands,
                    parent,
                    tokens,
                    TextRole::Hint,
                    "No jobs are available.",
                );
            } else {
                style::spawn_line(
                    commands,
                    parent,
                    tokens,
                    TextRole::Label,
                    "Choose an agent's job",
                );
            }
            for job in &page.items {
                let job = job.clone();
                action(
                    commands,
                    parent,
                    tokens,
                    format!("dest.meeting.job.{}", job.id),
                    job.title.clone(),
                    move || session::select_job(job.clone()),
                );
            }
            if page.next_cursor.is_some() {
                action(
                    commands,
                    parent,
                    tokens,
                    "dest.meeting.jobs.more",
                    "Load more jobs",
                    || session::load_jobs(true),
                );
            }
        }
    }
}

fn spawn_bindings<'a>(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    room: &Room,
    mut bindings: std::iter::Peekable<impl Iterator<Item = &'a super::Binding>>,
) {
    if bindings.peek().is_none() {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            "No uninvited active agent binding for this job.",
        );
    }
    for binding in bindings {
        if room
            .binding
            .as_ref()
            .is_some_and(|selected| selected.id == binding.id)
        {
            if !room.pending {
                for &seat in INVITATION_SEATS {
                    action(
                        commands,
                        parent,
                        tokens,
                        format!("dest.meeting.invite.{seat}"),
                        format!("Invite as {seat}"),
                        move || {
                            session::invite(seat);
                        },
                    );
                }
            }
        } else {
            let binding = binding.clone();
            action(
                commands,
                parent,
                tokens,
                format!("dest.meeting.binding.{}", binding.id),
                format!("Select agent · {}", binding.id),
                move || session::select_binding(binding.clone()),
            );
        }
    }
}

fn agenda(commands: &mut Commands, parent: Entity, tokens: &Tokens, detail: &Detail) {
    style::spawn_line(commands, parent, tokens, TextRole::Label, "Agenda");
    if detail.agenda.is_empty() {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            "No agenda items yet.",
        );
    }
    for row in &detail.agenda {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Body,
            format!(
                "{} · {} {} · {}",
                row.sequence,
                row.resolved_kind,
                row.resolved_id,
                row.outcome.as_deref().unwrap_or("open")
            ),
        );
    }
}

/// The seat holder's controls for driving the meeting itself: agenda, positions, deferrals,
/// closures and minutes. A control appears only when the manifest grants its action and the
/// player holds a seat; the room's own state (live, open items) narrows it further, and the
/// chair-only controls (minutes publication and closing the meeting) additionally require the
/// server's attendance row to name this principal's seat as `chair` (BGG.25, #3675).
fn driving(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    detail: &Detail,
    room: &Room,
    principal: Option<&str>,
) {
    if room.pending || detail.own_seat(principal).is_none() {
        return;
    }
    let live = detail.is_live();
    let chair = detail
        .own_seat(principal)
        .is_some_and(|seat| seat.seat == "chair");
    let agenda_open =
        runtime::granted("meetings.agenda_add") && detail.meeting.accepts_attendance();
    let item_drive = live
        && ["meetings.position", "meetings.defer", "meetings.close_item"]
            .into_iter()
            .any(runtime::granted);
    let minutes = chair && runtime::granted("meetings.minutes_publish") && detail.takes_minutes();
    let can_close = chair && live && runtime::granted("meetings.close");
    // A gate needs a parent: the meeting's card satisfies `approvals.request`'s parent rule.
    let can_request = runtime::granted("approvals.request") && !detail.meeting.card_id.is_empty();
    if !(agenda_open || item_drive || minutes || can_close || can_request) {
        return;
    }
    style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Label,
        "Drive the meeting",
    );
    if agenda_open {
        if room.drive == Drive::Agenda {
            let mut kind = FieldSpec::text("resolved_kind", "Source kind", true);
            kind.kind = FieldKind::Enum {
                options: RESOLVED_KINDS
                    .iter()
                    .map(|value| (*value).to_string())
                    .collect(),
            };
            let resolved = FieldSpec::text("resolved_id", "Source id", true);
            form::spawn_form(
                commands,
                parent,
                tokens,
                forms,
                FormSpec {
                    key: AGENDA_FORM,
                    fields: vec![kind, resolved],
                    submit: "Add agenda item".into(),
                    notify: false,
                    initial: BTreeMap::new(),
                },
            );
        } else {
            action(
                commands,
                parent,
                tokens,
                "dest.meeting.drive.agenda",
                "Add agenda item",
                || session::set_drive(Drive::Agenda),
            );
        }
    }
    for item in detail.open_items() {
        let id = item.id.clone();
        let label = format!("item {}", item.sequence);
        if runtime::granted("meetings.position") && live {
            if matches!(&room.drive, Drive::Position(selected) if selected == &id) {
                let mut stance = FieldSpec::text("stance", "Stance", true);
                stance.kind = FieldKind::Enum {
                    options: STANCES.iter().map(|value| (*value).to_string()).collect(),
                };
                let rationale = FieldSpec::text("rationale", "Rationale", false);
                form::spawn_form(
                    commands,
                    parent,
                    tokens,
                    forms,
                    FormSpec {
                        key: POSITION_FORM,
                        fields: vec![stance, rationale],
                        submit: "Take position".into(),
                        notify: false,
                        initial: BTreeMap::new(),
                    },
                );
            } else {
                let selected = id.clone();
                action(
                    commands,
                    parent,
                    tokens,
                    format!("dest.meeting.item.{id}.position"),
                    format!("Take position on {label}"),
                    move || session::set_drive(Drive::Position(selected.clone())),
                );
            }
        }
        if runtime::granted("meetings.defer") && live {
            if matches!(&room.drive, Drive::Defer(selected) if selected == &id) {
                let reason = FieldSpec::text("reason", "Reason", true);
                form::spawn_form(
                    commands,
                    parent,
                    tokens,
                    forms,
                    FormSpec {
                        key: DEFER_FORM,
                        fields: vec![reason],
                        submit: "Defer item".into(),
                        notify: false,
                        initial: BTreeMap::new(),
                    },
                );
            } else {
                let selected = id.clone();
                action(
                    commands,
                    parent,
                    tokens,
                    format!("dest.meeting.item.{id}.defer"),
                    format!("Defer {label}"),
                    move || session::set_drive(Drive::Defer(selected.clone())),
                );
            }
        }
        if runtime::granted("meetings.close_item") && live {
            if matches!(&room.drive, Drive::Close(selected) if selected == &id) {
                let mut outcome = FieldSpec::text(
                    "outcome",
                    "Outcome (empty decides from the positions)",
                    false,
                );
                outcome.kind = FieldKind::Enum {
                    options: ITEM_OUTCOMES
                        .iter()
                        .map(|value| (*value).to_string())
                        .collect(),
                };
                form::spawn_form(
                    commands,
                    parent,
                    tokens,
                    forms,
                    FormSpec {
                        key: CLOSE_FORM,
                        fields: vec![outcome],
                        submit: "Close item".into(),
                        notify: false,
                        initial: BTreeMap::new(),
                    },
                );
            } else {
                let selected = id.clone();
                action(
                    commands,
                    parent,
                    tokens,
                    format!("dest.meeting.item.{id}.close"),
                    format!("Close {label}"),
                    move || session::set_drive(Drive::Close(selected.clone())),
                );
            }
        }
    }
    if minutes {
        if room.drive == Drive::Minutes {
            let approval = FieldSpec::text("approval_id", "Chair's approval id", true);
            let title = FieldSpec::text("title", "Title", true);
            form::spawn_form(
                commands,
                parent,
                tokens,
                forms,
                FormSpec {
                    key: MINUTES_FORM,
                    fields: vec![approval, title],
                    submit: "Publish minutes".into(),
                    notify: false,
                    initial: BTreeMap::new(),
                },
            );
        } else {
            action(
                commands,
                parent,
                tokens,
                "dest.meeting.drive.minutes",
                "Publish minutes",
                || session::set_drive(Drive::Minutes),
            );
        }
    }
    if can_request {
        if room.drive == Drive::Request {
            let mut question = FieldSpec::text("question", "The question for the chair", true);
            question.kind = FieldKind::LongText;
            form::spawn_form(
                commands,
                parent,
                tokens,
                forms,
                FormSpec {
                    key: REQUEST_FORM,
                    fields: vec![question],
                    submit: "Request approval".into(),
                    notify: false,
                    initial: BTreeMap::new(),
                },
            );
        } else {
            action(
                commands,
                parent,
                tokens,
                "dest.meeting.drive.request",
                "Request approval",
                || session::set_drive(Drive::Request),
            );
        }
    }
    if can_close {
        // No form: the meeting id is already known, so this is a button, not a uuid to type.
        action(
            commands,
            parent,
            tokens,
            "dest.meeting.drive.close-meeting",
            "Close meeting",
            session::close_meeting,
        );
    }
}

fn conversation(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    room: &Room,
    principal: Option<&str>,
) {
    style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Label,
        "Meeting messages",
    );
    if !runtime::granted("messages.list") {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            "Meeting messages are unavailable to this role.",
        );
        return;
    }
    let Load::Ready(threads) = &room.threads else {
        load_line(commands, parent, tokens, &room.threads, "Loading threads…");
        return;
    };
    for thread in threads {
        let who = position_label(room, &thread.position_id);
        let id = thread.id.clone();
        let selected = room.thread.as_deref() == Some(id.as_str());
        let label = format!("{who} · {}", thread.status);
        if !selected {
            action(
                commands,
                parent,
                tokens,
                format!("dest.meeting.thread.{id}"),
                label,
                move || session::select_thread(&id),
            );
            continue;
        }
        style::spawn_line(commands, parent, tokens, TextRole::Value, label);
        match &room.notes {
            Load::Ready(notes) if notes.is_empty() => {
                style::spawn_line(
                    commands,
                    parent,
                    tokens,
                    TextRole::Hint,
                    "No messages in this thread yet.",
                );
            }
            Load::Ready(notes) => {
                for note in notes {
                    spawn_note(commands, parent, tokens, room, principal, note);
                }
            }
            _ => load_line(commands, parent, tokens, &room.notes, "Loading messages…"),
        }
        if thread.status == "open" && !room.pending && runtime::granted("messages.post") {
            let mut intent = FieldSpec::text("intent", "Message type", true);
            intent.kind = FieldKind::Enum {
                options: ["inform", "ask", "answer", "notify"]
                    .map(str::to_string)
                    .to_vec(),
            };
            let mut body = FieldSpec::text("body", "Message", true);
            body.kind = FieldKind::LongText;
            form::spawn_form(
                commands,
                parent,
                tokens,
                forms,
                FormSpec {
                    key: NOTE_FORM,
                    fields: vec![intent, body],
                    submit: "Post message".into(),
                    notify: false,
                    initial: BTreeMap::from([("body".into(), room.draft.clone())]),
                },
            );
        }
        if thread.status == "open" && !room.pending && runtime::granted("messages.resolve") {
            // A thread that can be answered can also be finished. Without this the room could
            // open threads and post into them but never close one.
            let id = thread.id.clone();
            action(
                commands,
                parent,
                tokens,
                "dest.meeting.drive.resolve",
                "Resolve thread",
                move || session::resolve_thread(id.clone()),
            );
        }
    }
    if threads.is_empty() {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            "No threads on this meeting card yet.",
        );
    }
    if runtime::granted("messages.open_thread") && runtime::granted("positions.list") {
        match &room.positions {
            Load::Idle => action(
                commands,
                parent,
                tokens,
                "dest.meeting.threads.new",
                "Choose a seat for a new thread",
                session::load_positions,
            ),
            Load::Ready(positions) => {
                let available = positions
                    .iter()
                    .filter(|position| {
                        !threads.iter().any(|thread| {
                            thread.position_id == position.id && thread.status == "open"
                        })
                    })
                    .collect::<Vec<_>>();
                if available.is_empty() {
                    style::spawn_line(
                        commands,
                        parent,
                        tokens,
                        TextRole::Hint,
                        "No other active seats can receive a new thread.",
                    );
                }
                for position in available {
                    if room.pending {
                        break;
                    }
                    let position = position.clone();
                    action(
                        commands,
                        parent,
                        tokens,
                        format!("dest.meeting.thread.new.{}", position.id),
                        format!("Open thread with {}", position.title),
                        move || session::open_thread(&position),
                    );
                }
            }
            Load::Failed(message) => {
                style::spawn_line(commands, parent, tokens, TextRole::Body, message.clone());
                action(
                    commands,
                    parent,
                    tokens,
                    "dest.meeting.positions.retry",
                    "Retry seats",
                    session::load_positions,
                );
            }
            Load::Loading => load_line(commands, parent, tokens, &room.positions, "Loading seats…"),
        }
    }
}

fn position_label<'a>(room: &'a Room, id: &'a str) -> &'a str {
    if let Load::Ready(positions) = &room.positions
        && let Some(position) = positions.iter().find(|position| position.id == id)
    {
        return &position.title;
    }
    id
}

fn spawn_note(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    room: &Room,
    principal: Option<&str>,
    note: &Note,
) {
    let who = if principal.is_some() && note.sender_id.as_deref() == principal {
        "You"
    } else if let Some(position) = &note.from_position_id {
        position_label(room, position)
    } else {
        note.sender_id.as_deref().unwrap_or("Unknown sender")
    };
    style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Hint,
        format!("{who} · {}", note.intent.as_deref().unwrap_or("message")),
    );
    keyed_line(
        commands,
        parent,
        tokens,
        format!("dest.meeting.message.{}", note.id),
        TextRole::Body,
        note.body.clone(),
    );
}

fn load_line<T>(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    load: &Load<T>,
    waiting: &str,
) {
    let text = match load {
        Load::Idle | Load::Loading => waiting,
        Load::Failed(message) => message,
        Load::Ready(_) => return,
    };
    style::spawn_line(commands, parent, tokens, TextRole::Body, text);
}

fn action(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: impl Into<String>,
    label: impl Into<String>,
    on_activate: impl Fn() + Send + Sync + 'static,
) {
    let button = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: key.into(),
            label: label.into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(button)
        .observe(move |_: On<Activate>| on_activate());
}

fn keyed_line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: impl Into<String>,
    role: TextRole,
    text: String,
) {
    let line = style::spawn_line(commands, parent, tokens, role, text);
    commands.entity(line).insert(UiKey::new(key));
}
