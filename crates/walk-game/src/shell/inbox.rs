//! The player's inbox for approvals, questions, and messages to their occupied seats.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::{Activate, ValueChange};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::inbox::{
    Approval, ApprovalPage, Note, Notes, Notification, NotificationPage, NotificationPreference,
    Position,
};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;

const KEY: &str = "inbox";
type Session = (String, String);
type Read<T> = Option<Result<T, String>>;

#[derive(Default)]
struct Network {
    session: Option<Session>,
    revision: u64,
    read: u64,
    retry_in: f32,
    refreshing: bool,
    requests: Read<Vec<Approval>>,
    notifications: Read<Vec<Notification>>,
    messages: Read<Mailbox>,
    sending: bool,
    status: Option<(String, bool)>,
}

#[derive(Clone, PartialEq)]
struct InboxNote {
    note: Note,
    sender: String,
    recipient: String,
}

#[derive(Clone, PartialEq)]
struct Mailbox {
    notes: Vec<InboxNote>,
    contacts: Vec<Position>,
}

thread_local! {
    static NETWORK: RefCell<Network> = RefCell::new(Network::default());
}

fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|network| f(&mut network.borrow_mut()))
}

async fn action<T: DeserializeOwned>(
    session: &Session,
    name: &str,
    body: Value,
) -> Result<T, String> {
    if runtime::session_key().as_ref() != Some(session) {
        return Err("The active session changed.".into());
    }
    if !runtime::granted(name) {
        return Err("This tenant role does not grant access.".into());
    }
    let body = runtime::invoke_action(name, body, None, None)
        .await
        .map_err(|problem| problem.line())?;
    serde_json::from_value(body).map_err(|error| format!("Unreadable {name} response: {error}"))
}

async fn approvals(session: &Session) -> Result<Vec<Approval>, String> {
    let mut items = Vec::new();
    let mut cursor = None::<String>;
    let mut seen = BTreeSet::new();
    loop {
        let page: ApprovalPage = action(
            session,
            "approvals.list",
            json!({
                "status": "pending", "limit": 100, "cursor": cursor,
            }),
        )
        .await?;
        items.extend(page.items);
        let Some(next) = page.next_cursor else {
            return Ok(items);
        };
        if !seen.insert(next.clone()) {
            return Err("The approval list repeated a page.".into());
        }
        cursor = Some(next);
    }
}

/// The caller's own delivery rows, newest first — the server's unread rule is the row state,
/// so the full list is fetched once and [`Notification::is_unread`] counts the live ones.
async fn notifications(session: &Session) -> Result<Vec<Notification>, String> {
    let mut items = Vec::new();
    let mut cursor = None::<String>;
    let mut seen = BTreeSet::new();
    loop {
        let page: NotificationPage = action(
            session,
            "notifications.list",
            json!({"limit": 100, "cursor": cursor}),
        )
        .await?;
        items.extend(page.items);
        let Some(next) = page.next_cursor else {
            return Ok(items);
        };
        if !seen.insert(next.clone()) {
            return Err("The notification list repeated a page.".into());
        }
        cursor = Some(next);
    }
}

async fn messages(session: &Session, user: &str) -> Result<Mailbox, String> {
    let positions: Vec<Position> = action(session, "positions.list", json!({})).await?;
    let titles: BTreeMap<_, _> = positions
        .iter()
        .map(|position| (position.id.as_str(), position.title.as_str()))
        .collect();
    let mut notes = Vec::new();
    for position in positions.iter().filter(|position| {
        position.holder_user_id.as_deref() == Some(user) && position.status != "closed"
    }) {
        let page: Notes = action(
            session,
            "messages.list",
            json!({"to_position_id": position.id}),
        )
        .await?;
        notes.extend(page.messages.into_iter().map(|note| {
            InboxNote {
                sender: note
                    .from_position_id
                    .as_deref()
                    .and_then(|id| titles.get(id))
                    .copied()
                    .unwrap_or("Tenant member")
                    .to_owned(),
                recipient: position.title.clone(),
                note,
            }
        }));
    }
    notes.sort_by(|a, b| {
        b.note
            .created_at
            .cmp(&a.note.created_at)
            .then_with(|| a.note.id.cmp(&b.note.id))
    });
    let mut contacts: Vec<_> = positions
        .into_iter()
        .filter(Position::accepts_messages)
        .collect();
    contacts.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.id.cmp(&b.id)));
    Ok(Mailbox { notes, contacts })
}

pub(crate) fn poll(time: Res<Time>, stack: Res<ModalStack>) {
    let session = runtime::session_key();
    let poll = with(|state| {
        if state.session != session {
            *state = Network {
                session: session.clone(),
                revision: state.revision + 1,
                read: state.read + 1,
                ..default()
            };
        }
        state.retry_in -= time.delta_secs();
        if session.is_none() || state.refreshing || state.retry_in > 0.0 {
            return None;
        }
        state.refreshing = true;
        state.read += 1;
        state.retry_in = if stack.is_open(KEY) { 8.0 } else { 30.0 };
        Some(state.read)
    });
    let (Some(read), Some(session)) = (poll, session) else {
        return;
    };
    let user = runtime::with(|runtime| runtime.principal_id().map(str::to_owned));
    spawn_local(async move {
        let requests = approvals(&session).await;
        if runtime::session_key().as_ref() != Some(&session) {
            return;
        }
        with(|state| {
            if state.read == read && state.requests.as_ref() != Some(&requests) {
                state.requests = Some(requests);
                state.revision += 1;
            }
        });
        let notifications = notifications(&session).await;
        if runtime::session_key().as_ref() != Some(&session) {
            return;
        }
        with(|state| {
            if state.read == read && state.notifications.as_ref() != Some(&notifications) {
                state.notifications = Some(notifications);
                state.revision += 1;
            }
        });
        let notes = match user {
            Some(user) => messages(&session, &user).await,
            None => Err("The signed-in user has no position identity.".into()),
        };
        if runtime::session_key().as_ref() == Some(&session) {
            with(|state| {
                if state.read != read {
                    return;
                }
                state.refreshing = false;
                if state.messages.as_ref() != Some(&notes) {
                    state.messages = Some(notes);
                    state.revision += 1;
                }
            });
        }
    });
}

pub(crate) fn pending_count() -> usize {
    with(|state| {
        state
            .requests
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .map_or(0, Vec::len)
    })
}

/// Deliveries the player is not known to have received — the server's own unread rule
/// (`pending`/`sent`), counted over the polled list.
pub(crate) fn unread_count() -> usize {
    with(|state| {
        state
            .notifications
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .map_or(0, |items| {
                items.iter().filter(|item| item.is_unread()).count()
            })
    })
}

/// Opening the panel tells the server this player is engaged on the web channel.
///
/// `notifications.update` is the server's channel-preference upsert — the registry carries no
/// per-delivery read acknowledgement, so this is the closest faithful "I am here" write. It is
/// fire-and-forget: a preference failure is never the inbox's feedback line, and the poll's own
/// unread count comes from [`notifications`], not from this call.
fn acknowledge_channel(session: Session) {
    if !runtime::granted("notifications.update") {
        return;
    }
    spawn_local(async move {
        let _: Result<NotificationPreference, String> = action(
            &session,
            "notifications.update",
            json!({"channel_kind": "web", "enabled": true}),
        )
        .await;
    });
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Requests,
    Messages,
}

#[derive(Resource, Default)]
pub(crate) struct InboxPanel {
    dialog: Option<Entity>,
    body: Option<Entity>,
    edit: Option<Entity>,
    tab: Tab,
    selected: Option<String>,
    session: Option<Session>,
    draft: String,
    was_sending: bool,
    shown: Option<(u64, Tab, Option<String>)>,
}

pub(crate) fn toggle(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut InboxPanel,
) {
    if stack.is_open(KEY) {
        modal::close_modal(commands, stack, KEY);
        *panel = default();
        return;
    }
    if stack.top().is_some() {
        return;
    }
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: KEY,
            title: "Inbox".into(),
            width: 720.0,
        },
    );
    *panel = InboxPanel {
        dialog: Some(dialog),
        ..default()
    };
    let tabs = commands
        .spawn(Node {
            column_gap: Val::Px(tokens.space[1]),
            row_gap: Val::Px(tokens.space[1]),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(tabs);
    for (tab, key, label) in [
        (Tab::Requests, "inbox.requests", "Approvals and questions"),
        (Tab::Messages, "inbox.messages", "Messages"),
    ] {
        let button = button::spawn_button(
            commands,
            tabs,
            tokens,
            &ButtonSpec {
                key: key.into(),
                label: label.into(),
                kind: ButtonKind::Default,
            },
        );
        commands
            .entity(button)
            .observe(move |_: On<Activate>, mut panel: ResMut<InboxPanel>| {
                if panel.tab != tab {
                    panel.tab = tab;
                    panel.selected = None;
                }
            });
    }
    with(|state| state.retry_in = 0.0);
    if let Some(session) = runtime::session_key() {
        acknowledge_channel(session);
    }
}

fn submit(session: Session, name: &'static str, input: Result<Value, &'static str>) {
    if runtime::session_key().as_ref() != Some(&session) {
        return;
    }
    let body = match input {
        Ok(body) => body,
        Err(error) => {
            with(|state| {
                state.status = Some((error.into(), false));
                state.revision += 1;
            });
            return;
        }
    };
    if !with(|state| {
        if state.sending {
            return false;
        }
        state.sending = true;
        state.status = None;
        state.revision += 1;
        true
    }) {
        return;
    }
    spawn_local(async move {
        let result = action::<Value>(&session, name, body).await;
        if runtime::session_key().as_ref() != Some(&session) {
            return;
        }
        with(|state| {
            state.sending = false;
            state.status = Some(match result {
                Ok(_) => (
                    if name == "approvals.decide" {
                        "Response recorded."
                    } else {
                        "Message sent."
                    }
                    .into(),
                    true,
                ),
                Err(error) => (error, false),
            });
            state.retry_in = 0.0;
            state.revision += 1;
        });
    });
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    stack: Res<ModalStack>,
    mut panel: ResMut<InboxPanel>,
    edits: Query<&EditableText>,
) {
    let Some(dialog) = panel.dialog.filter(|_| stack.is_open(KEY)) else {
        return;
    };
    let revision = with(|state| state.revision);
    let stamp = (revision, panel.tab, panel.selected.clone());
    if !theme.is_changed() && panel.shown.as_ref() == Some(&stamp) {
        return;
    }
    let (session, requests, messages, sending, status) = with(|state| {
        (
            state.session.clone(),
            state.requests.clone(),
            state.messages.clone(),
            state.sending,
            state.status.clone(),
        )
    });
    let same_selection = panel.session == session
        && panel
            .shown
            .as_ref()
            .is_some_and(|(_, tab, selection)| *tab == panel.tab && selection == &panel.selected);
    if !same_selection
        || (panel.was_sending && status.as_ref().is_some_and(|(_, success)| *success))
    {
        panel.draft.clear();
    } else if let Some(editor) = panel.edit.and_then(|id| edits.get(id).ok()) {
        panel.draft = editor.value().to_string();
    }
    if panel.session != session {
        panel.selected = None;
        panel.session = session.clone();
    }
    panel.was_sending = sending;
    let initial = panel.draft.clone();
    panel.shown = Some((revision, panel.tab, panel.selected.clone()));
    panel.edit = None;
    if let Some(old) = panel.body.take() {
        commands.entity(old).despawn();
    }
    let tokens = &theme.tokens;
    let body = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(body);
    panel.body = Some(body);
    let Some(session) = session else {
        style::spawn_line(
            &mut commands,
            body,
            tokens,
            TextRole::Body,
            "Sign in to read your tenant's requests and messages.",
        );
        return;
    };
    if let Some((line, _)) = status {
        let feedback = style::spawn_line(&mut commands, body, tokens, TextRole::Hint, line);
        commands
            .entity(feedback)
            .insert(UiKey::new("inbox.feedback"));
    } else if sending {
        style::spawn_line(&mut commands, body, tokens, TextRole::Hint, "Sending…");
    }
    match panel.tab {
        Tab::Requests => {
            let Some(items) = ready(
                &mut commands,
                body,
                tokens,
                requests,
                "No pending approvals or questions.",
            ) else {
                return;
            };
            item_list(
                &mut commands,
                body,
                tokens,
                &panel,
                "inbox.list",
                items.iter().map(|item| {
                    let kind = if item.requires_answer {
                        "Question"
                    } else {
                        "Approval request"
                    };
                    (item.id.clone(), item.gate.clone(), kind.to_owned())
                }),
            );
            if let Some(item) = items
                .into_iter()
                .find(|item| Some(&item.id) == panel.selected.as_ref())
            {
                panel.edit =
                    approval_detail(&mut commands, body, tokens, item, session, initial, sending);
            }
        }
        Tab::Messages => {
            let contacts = messages
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .map(|mailbox| mailbox.contacts.as_slice())
                .unwrap_or_default();
            if !contacts.is_empty() && runtime::granted("messages.post") {
                let button =
                    action_button(&mut commands, body, tokens, "inbox.compose", "New message");
                commands.entity(button).observe(
                    |_: On<Activate>, mut panel: ResMut<InboxPanel>| {
                        panel.selected = Some("compose".into());
                        with(|state| state.status = None);
                    },
                );
                if panel
                    .selected
                    .as_deref()
                    .is_some_and(|id| id == "compose" || id.starts_with("compose:"))
                {
                    panel.edit = compose(
                        &mut commands,
                        body,
                        tokens,
                        &panel,
                        contacts,
                        session,
                        initial,
                        sending,
                    );
                    return;
                }
            }
            let Some(items) = ready(
                &mut commands,
                body,
                tokens,
                messages.map(|result| result.map(|mailbox| mailbox.notes)),
                "No messages for your positions.",
            ) else {
                return;
            };
            item_list(
                &mut commands,
                body,
                tokens,
                &panel,
                "inbox.list",
                items.iter().map(|item| {
                    (
                        item.note.id.clone(),
                        item.sender.clone(),
                        format!(
                            "To {} · {}",
                            item.recipient,
                            item.note.intent.as_deref().unwrap_or("message")
                        ),
                    )
                }),
            );
            if let Some(item) = items
                .into_iter()
                .find(|item| Some(&item.note.id) == panel.selected.as_ref())
            {
                let note = style::spawn_line(
                    &mut commands,
                    body,
                    tokens,
                    TextRole::Body,
                    item.note.body.clone(),
                );
                commands.entity(note).insert(UiKey::new("inbox.body"));
                if !sending
                    && item.note.from_position_id.is_some()
                    && runtime::granted("messages.post")
                {
                    let edit = field(&mut commands, body, tokens, "Reply", initial);
                    let button =
                        action_button(&mut commands, body, tokens, "inbox.reply", "Send reply");
                    commands.entity(button).observe(
                        move |_: On<Activate>, edits: Query<&EditableText>| {
                            if let Ok(edit) = edits.get(edit) {
                                submit(
                                    session.clone(),
                                    "messages.post",
                                    item.note.reply(&edit.value().to_string()),
                                );
                            }
                        },
                    );
                    panel.edit = Some(edit);
                }
            }
        }
    }
}

fn ready<T>(
    commands: &mut Commands,
    body: Entity,
    tokens: &Tokens,
    result: Read<Vec<T>>,
    empty: &str,
) -> Option<Vec<T>> {
    let text = match result {
        Some(Ok(items)) if !items.is_empty() => return Some(items),
        Some(Ok(_)) => empty.to_owned(),
        Some(Err(error)) => error,
        None => "Loading…".into(),
    };
    style::spawn_line(commands, body, tokens, TextRole::Body, text);
    None
}

fn item_list(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    panel: &InboxPanel,
    key: &'static str,
    items: impl Iterator<Item = (String, String, String)>,
) {
    let (mut ids, mut rows) = (Vec::new(), Vec::new());
    for (id, title, subtitle) in items {
        ids.push(id);
        rows.push(ListRowSpec { title, subtitle });
    }
    let active = ids
        .iter()
        .position(|id| Some(id) == panel.selected.as_ref());
    let (list, entities) = list::spawn_list(
        commands,
        parent,
        tokens,
        &ListSpec {
            key,
            rows,
            active,
            max_height: 195.0,
        },
    );
    list::key_rows(commands, &entities, key);
    commands.entity(list).observe(
        move |change: On<ValueChange<Entity>>, mut panel: ResMut<InboxPanel>| {
            if let Some(index) = entities.iter().position(|entity| *entity == change.value) {
                panel.selected = Some(ids[index].clone());
                with(|state| state.status = None);
            }
        },
    );
}

fn field(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    label: &str,
    initial: String,
) -> Entity {
    let (_, edit) = input::spawn_input(
        commands,
        parent,
        tokens,
        &InputSpec {
            key: "inbox.response".into(),
            label: label.into(),
            hint: String::new(),
            initial,
            multiline: true,
        },
    );
    commands.entity(edit).insert(AutoFocus);
    edit
}

fn action_button(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    label: &str,
) -> Entity {
    button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: key.into(),
            label: label.into(),
            kind: ButtonKind::Default,
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn compose(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    panel: &InboxPanel,
    contacts: &[Position],
    session: Session,
    initial: String,
    sending: bool,
) -> Option<Entity> {
    style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Label,
        "Choose a recipient",
    );
    item_list(
        commands,
        parent,
        tokens,
        panel,
        "inbox.recipients",
        contacts.iter().map(|contact| {
            let kind = if contact.binding_id.is_some() {
                "Agent seat"
            } else {
                "Tenant seat"
            };
            (
                format!("compose:{}", contact.id),
                contact.title.clone(),
                kind.to_owned(),
            )
        }),
    );
    let id = panel.selected.as_deref()?.strip_prefix("compose:")?;
    let contact = contacts.iter().find(|contact| contact.id == id)?;
    if sending {
        return None;
    }
    let edit = field(commands, parent, tokens, "Message", initial);
    let actions = commands
        .spawn(Node {
            column_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(actions);
    for (intent, label) in [("ask", "Ask a question"), ("inform", "Send message")] {
        let button = action_button(
            commands,
            actions,
            tokens,
            &format!("inbox.compose.{intent}"),
            label,
        );
        let (session, contact) = (session.clone(), contact.clone());
        commands
            .entity(button)
            .observe(move |_: On<Activate>, edits: Query<&EditableText>| {
                if let Ok(edit) = edits.get(edit) {
                    submit(
                        session.clone(),
                        "messages.post",
                        contact.message(intent, &edit.value().to_string()),
                    );
                }
            });
    }
    Some(edit)
}

fn approval_detail(
    commands: &mut Commands,
    body: Entity,
    tokens: &Tokens,
    item: Approval,
    session: Session,
    initial: String,
    sending: bool,
) -> Option<Entity> {
    if let Some(requester) = &item.requested_by_label {
        style::spawn_line(
            commands,
            body,
            tokens,
            TextRole::Hint,
            format!("Requested by {requester}"),
        );
    }
    let description = style::spawn_line(
        commands,
        body,
        tokens,
        TextRole::Body,
        item.description.as_deref().unwrap_or(&item.gate),
    );
    commands
        .entity(description)
        .insert(UiKey::new("inbox.body"));
    if let Some(target) = &item.target {
        style::spawn_line(
            commands,
            body,
            tokens,
            TextRole::Hint,
            format!("Target {target}"),
        );
    }
    if let Some(proposed) = &item.proposed_answer {
        style::spawn_line(
            commands,
            body,
            tokens,
            TextRole::Body,
            format!("Proposed answer: {proposed}"),
        );
    }
    if item.question_missing() {
        style::spawn_line(
            commands,
            body,
            tokens,
            TextRole::Hint,
            "The question of this gate is missing, so it cannot be decided here.",
        );
    }
    let decisions = item.offered_decisions();
    if sending || !runtime::granted("approvals.decide") || decisions.is_empty() {
        return None;
    }
    let edit = field(
        commands,
        body,
        tokens,
        if item.requires_answer {
            "Your answer"
        } else {
            "Decision note (optional)"
        },
        initial,
    );
    let actions = commands
        .spawn(Node {
            column_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(body).add_child(actions);
    for decision in decisions {
        let key = if decision == "approve" {
            "inbox.approve".to_owned()
        } else if decision == "reject" {
            "inbox.reject".to_owned()
        } else {
            format!("inbox.decide.{decision}")
        };
        let label = if decision == "approve" && item.requires_answer {
            "Send answer".to_owned()
        } else {
            decision_label(&decision)
        };
        let button = action_button(commands, actions, tokens, &key, &label);
        let (session, item) = (session.clone(), item.clone());
        commands
            .entity(button)
            .observe(move |_: On<Activate>, edits: Query<&EditableText>| {
                if let Ok(edit) = edits.get(edit) {
                    submit(
                        session.clone(),
                        "approvals.decide",
                        item.answer(&decision, &edit.value().to_string()),
                    );
                }
            });
    }
    Some(edit)
}

/// The label a decision button carries: approve and reject keep their standing words;
/// any other decision the stage allows is its own word, capitalised (#2147).
fn decision_label(decision: &str) -> String {
    match decision {
        "approve" => "Approve".to_owned(),
        "reject" => "Reject".to_owned(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}
