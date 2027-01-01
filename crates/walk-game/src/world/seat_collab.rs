//! Shared position inbox for a seated player. The modal owns its reads,
//! draft and outstanding post, so late results cannot enter another visit.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bevy::{
    prelude::*,
    text::{EditableText, TextEdit},
    ui_widgets::Activate,
};
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

use super::input::{position_label, station_seat};
use crate::building::scene::SeatOffer;
use crate::model::{
    messages,
    seat_collab::{self, Author, Filter, Note, Page},
    seating::PlayerSeat,
};
use crate::platform::runtime;
use crate::ui::{
    render::{
        Theme,
        focus::UiKey,
        style::{self, TextRole},
        widgets::{
            button::{self, ButtonKind, ButtonSpec},
            input::{self, InputSpec},
            modal::{self, ModalSpec, ModalStack},
        },
    },
    tokens::Tokens,
};

pub(super) const KEY: &str = "world.seat_collab";
const LIST: &str = "messages.list";
const POST: &str = "messages.post";
type Reply = Arc<Mutex<Option<Result<Value, String>>>>;

#[derive(Clone, PartialEq, Eq)]
struct Scope {
    session: (String, String),
    room: String,
    position: String,
    binding: Option<String>,
    read: bool,
    write: bool,
    runs: bool,
}

impl Scope {
    fn current(room: &str) -> Result<Self, &'static str> {
        let seat = station_seat(room)?;
        let session = runtime::session_key().ok_or("Sign in to a tenant to share messages.")?;
        Ok(Self {
            session,
            room: room.to_owned(),
            position: seat.id,
            binding: seat.binding_id,
            read: runtime::granted(LIST),
            write: runtime::granted(POST),
            runs: runtime::granted("runs.list"),
        })
    }

    fn request(&self, action: &'static str, input: Value) -> Reply {
        let reply = Reply::default();
        let slot = reply.clone();
        let scope = self.clone();
        spawn_local(async move {
            if Scope::current(&scope.room).as_ref() != Ok(&scope) || !runtime::granted(action) {
                *slot.lock().unwrap() = Some(Err("The active tenant or role changed.".into()));
                return;
            }
            let result = runtime::invoke_action(action, input, None, None)
                .await
                .map_err(|p| p.text());
            *slot.lock().unwrap() = Some(result);
        });
        reply
    }
}

#[derive(Clone)]
enum Action {
    Refresh,
    Filter(Filter),
    Thread(Option<String>),
    Send(&'static str),
}

#[derive(Component)]
pub(super) struct ReadOnly(Scope);

#[derive(Component)]
pub(super) struct Inbox {
    scope: Scope,
    editor: Option<Entity>,
    history: Entity,
    status: Entity,
    read_status: Entity,
    destination: Entity,
    navigation: Entity,
    discussion: Option<(String, String)>,
    // Drafts belong to this dialog and session only. None is the unthreaded handoff.
    drafts: BTreeMap<Option<String>, String>,
    filter: Filter,
    pending: Option<Action>,
    thread: Option<String>,
    loading: Option<Reply>,
    sending: Option<(Reply, String)>,
    cursor: Option<String>,
    // Retain only the tail of completed pages. The final page is re-read
    // on each poll using the cursor issued by the preceding page.
    previous: Vec<Note>,
    displayed: Option<Vec<Note>>,
    refresh_after: f32,
}

impl Inbox {
    fn load(&mut self) {
        let payload = seat_collab::read(
            &self.scope.position,
            self.thread.as_deref(),
            self.cursor.as_deref(),
        );
        self.loading = Some(self.scope.request(LIST, payload));
        self.refresh_after = 10.;
    }
}

fn row(commands: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            row_gap: px(t.space[1]),
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(row);
    row
}

fn control(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    action: Action,
) -> Entity {
    let button = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key: format!("{KEY}.{key}"),
            label: label.to_owned(),
            kind: if matches!(action, Action::Send(_)) {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        },
    );
    commands
        .entity(button)
        .entry::<Node>()
        .and_modify(|mut node| node.min_height = px(44.));
    commands
        .entity(button)
        .observe(move |_: On<Activate>, mut panels: Query<&mut Inbox>| {
            if let Ok(mut panel) = panels.single_mut()
                && panel.sending.is_none()
                && panel.pending.is_none()
            {
                panel.pending = Some(action.clone());
            }
        });
    button
}

pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    role: &str,
) {
    if stack.top().is_some() {
        return;
    }
    show(commands, theme, stack, room, role, None);
}

pub(super) fn show(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    role: &str,
    discussion: Option<(String, String)>,
) {
    if stack.is_open(KEY) {
        return;
    }
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: "Shared position inbox".into(),
            width: 660.,
        },
    );
    commands
        .entity(dialog)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.padding = UiRect::all(px(14.));
            node.row_gap = px(6.);
        });
    let tools = row(commands, dialog, t);
    let close = button::spawn_button(
        commands,
        tools,
        t,
        &ButtonSpec {
            key: format!("{KEY}.close"),
            label: if discussion.is_some() {
                "Back to queue"
            } else {
                "Back to seat"
            }
            .into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands
        .entity(close)
        .entry::<Node>()
        .and_modify(|mut node| node.min_height = px(44.));
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
    let scope = match Scope::current(room) {
        Ok(scope) => scope,
        Err(reason) => {
            let line = style::spawn_line(commands, dialog, t, TextRole::Body, reason);
            commands
                .entity(line)
                .insert(UiKey::new(format!("{KEY}.unavailable")));
            return;
        }
    };
    super::activity::launcher(commands, tools, t, room, role);
    let caption = style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Label,
        format!(
            "{role} · {} · Signed in as {}",
            position_label(&scope.position)
                .unwrap_or_else(|| format!("Position {}", messages::short_id(&scope.position))),
            runtime::principal_label()
                .unwrap_or_else(|| messages::short_id(&scope.session.1).to_owned())
        ),
    );
    commands
        .entity(caption)
        .insert(UiKey::new(format!("{KEY}.scope")));
    if !scope.read {
        commands.entity(dialog).insert(ReadOnly(scope));
        style::spawn_line(
            commands,
            dialog,
            t,
            TextRole::Body,
            "Your role cannot read this inbox.",
        );
        return;
    }
    control(commands, tools, t, "refresh", "Refresh", Action::Refresh);
    let destination = style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Value,
        discussion.as_ref().map_or_else(
            || "All messages to this position".to_owned(),
            |(id, title)| format!("{title} · Thread {}", messages::short_id(id)),
        ),
    );
    commands
        .entity(destination)
        .insert(UiKey::new(format!("{KEY}.destination")));
    let navigation = row(commands, dialog, t);
    let read_status = style::spawn_line(commands, dialog, t, TextRole::Hint, "Loading messages...");
    commands
        .entity(read_status)
        .insert(UiKey::new(format!("{KEY}.read")));
    let status = style::spawn_line(commands, dialog, t, TextRole::Body, "");
    commands
        .entity(status)
        .insert(UiKey::new(format!("{KEY}.status")));
    let editor = if scope.write {
        let (block, edit) = input::spawn_input(
            commands,
            dialog,
            t,
            &InputSpec {
                key: format!("{KEY}.body"),
                label: "Message to this position".into(),
                hint: "Only Send posts a message. Drafts last until you close this inbox.".into(),
                initial: String::new(),
                multiline: true,
            },
        );
        commands
            .entity(block)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_shrink = 0.);
        commands
            .entity(edit)
            .entry::<EditableText>()
            .and_modify(|mut edit| edit.visible_lines = Some(2.5));
        let actions = row(commands, dialog, t);
        for intent in messages::INTENTS {
            control(
                commands,
                actions,
                t,
                &format!("post.{intent}"),
                &format!("Send · {}", messages::intent_label(intent)),
                Action::Send(intent),
            );
        }
        Some(edit)
    } else {
        style::spawn_line(
            commands,
            dialog,
            t,
            TextRole::Hint,
            "Your role has read-only access.",
        );
        None
    };
    let history = commands
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(t.space[1]),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(history);
    let mut panel = Inbox {
        scope,
        history,
        status,
        read_status,
        editor,
        destination,
        displayed: None,
        pending: None,
        thread: discussion.as_ref().map(|(id, _)| id.clone()),
        discussion,
        navigation,
        filter: Filter::default(),
        drafts: BTreeMap::new(),
        loading: None,
        sending: None,
        cursor: None,
        previous: Vec::new(),
        refresh_after: 0.,
    };
    navigation_controls(commands, &panel, t);
    panel.load();
    commands.entity(dialog).insert(panel);
}

fn navigation_controls(commands: &mut Commands, panel: &Inbox, t: &Tokens) {
    let parent = panel.navigation;
    commands.entity(parent).despawn_children();
    if panel.thread.is_some() {
        let label = if panel.drafts.contains_key(&None) {
            "All messages · Resume draft"
        } else {
            "All messages · New handoff"
        };
        control(commands, parent, t, "handoff", label, Action::Thread(None));
    }
    if let Some((id, _)) = &panel.discussion
        && panel.thread.as_ref() != Some(id)
        && !panel.drafts.contains_key(&Some(id.clone()))
    {
        control(
            commands,
            parent,
            t,
            "card",
            "Return to card discussion",
            Action::Thread(Some(id.clone())),
        );
    }
    for (index, id) in panel.drafts.keys().flatten().enumerate() {
        control(
            commands,
            parent,
            t,
            &format!("draft.{index}"),
            &format!("Resume draft · {}", messages::short_id(id)),
            Action::Thread(Some(id.clone())),
        );
    }
}

fn filters(commands: &mut Commands, panel: &Inbox, t: &Tokens) {
    let active = panel.filter;
    let bar = row(commands, panel.history, t);
    let mut chip = |key: String, label: &str, next: Filter| {
        let id = control(
            commands,
            bar,
            t,
            &format!("filter.{key}"),
            label,
            Action::Filter(next),
        );
        commands.entity(id).insert(if next == active {
            ButtonKind::Primary
        } else {
            ButtonKind::Ghost
        });
        commands.entity(id).entry::<Node>().and_modify(|mut node| {
            node.padding = UiRect::axes(px(8.), px(4.));
            node.min_width = px(44.);
        });
    };
    for (author, key, label) in [
        (Author::Everyone, "all", "Everyone"),
        (Author::Mine, "mine", "Mine"),
        (Author::Others, "others", "Others"),
    ] {
        chip(format!("author.{key}"), label, Filter { author, ..active });
    }
    for intent in std::iter::once(None).chain(messages::INTENTS.into_iter().map(Some)) {
        let label = intent.map_or_else(|| "All intents".into(), messages::intent_label);
        chip(
            format!("intent.{}", intent.unwrap_or("all")),
            &label,
            Filter { intent, ..active },
        );
    }
}

fn render(commands: &mut Commands, panel: &Inbox, t: &Tokens, notes: &[Note]) {
    let parent = panel.history;
    commands.entity(parent).despawn_children();
    if notes.is_empty() {
        style::spawn_line(
            commands,
            parent,
            t,
            TextRole::Hint,
            if panel.thread.is_some() {
                "No messages to this position in this thread yet."
            } else {
                "No messages addressed to this position."
            },
        );
        return;
    }
    let user = &panel.scope.session.1;
    let principal = runtime::principal_label();
    let visible = notes
        .iter()
        .rev()
        .filter(|note| panel.filter.matches(note, user));
    let count = visible.clone().count();
    let summary = style::spawn_line(
        commands,
        parent,
        t,
        TextRole::Eyebrow,
        format!(
            "Showing {count} of {} recent messages · Newest first",
            notes.len()
        ),
    );
    commands
        .entity(summary)
        .insert(UiKey::new(format!("{KEY}.summary")));
    filters(commands, panel, t);
    if count == 0 {
        control(
            commands,
            parent,
            t,
            "filter.clear",
            "No matches · Clear filters",
            Action::Filter(Filter::default()),
        );
    }
    for (i, note) in visible.enumerate() {
        let mine = note.mine(user);
        let edge = if mine { t.accent_secondary } else { t.accent };
        let card = commands
            .spawn((
                Node {
                    width: percent(94),
                    align_self: if mine {
                        AlignSelf::End
                    } else {
                        AlignSelf::Start
                    },
                    border: if mine {
                        UiRect::right(px(3.))
                    } else {
                        UiRect::left(px(3.))
                    },
                    row_gap: px(t.space[0]),
                    flex_shrink: 0.,
                    ..style::panel_node(t, t.space[2])
                },
                BackgroundColor(style::color(if mine { t.button } else { t.field })),
                BorderColor::all(style::color(edge)),
            ))
            .id();
        commands.entity(parent).add_child(card);
        let meta = style::spawn_line(
            commands,
            card,
            t,
            TextRole::Label,
            note.sender(
                user,
                principal.as_deref(),
                note.from_position_id.as_deref().and_then(position_label),
            ),
        );
        commands.entity(meta).insert((
            UiKey::new(format!("{KEY}.sender.{i}")),
            TextColor(style::color(edge)),
        ));
        let body = style::spawn_line(commands, card, t, TextRole::Body, &note.body);
        commands.entity(body).insert((
            UiKey::new(format!("{KEY}.note.{i}")),
            TextLayout {
                linebreak: LineBreak::WordOrCharacter,
                ..default()
            },
        ));
        let stamp = note.intent.as_deref().map_or_else(
            || note.created_at.clone(),
            |intent| format!("{} · {}", messages::intent_label(intent), note.created_at),
        );
        style::spawn_line(commands, card, t, TextRole::Hint, stamp);
        if panel.thread.is_none()
            && let Some(id) = &note.thread_id
        {
            let recent = notes
                .iter()
                .filter(|n| n.thread_id.as_ref() == Some(id))
                .count();
            control(
                commands,
                card,
                t,
                &format!("thread.{i}"),
                &format!("Open thread {} · {recent} recent", messages::short_id(id)),
                Action::Thread(Some(id.clone())),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    time: Res<Time<Real>>,
    seat: Res<PlayerSeat>,
    offer: Res<SeatOffer>,
    denied: Query<&ReadOnly>,
    mut panels: Query<(&mut Inbox, &mut ScrollPosition)>,
    mut texts: Query<&mut Text>,
    mut edits: Query<&mut EditableText>,
) {
    if !stack.is_open(KEY) {
        return;
    }
    let current = |scope: &Scope| {
        seat.seated()
            && offer.room == scope.room
            && Scope::current(&offer.room).as_ref() == Ok(scope)
    };
    let Ok((mut panel, mut scroll)) = panels.single_mut() else {
        if let Ok(denied) = denied.single()
            && !current(&denied.0)
        {
            modal::close_modal(&mut commands, &mut stack, KEY);
        }
        return;
    };
    if !current(&panel.scope) {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    if stack.top() != Some(KEY) {
        return;
    }
    let mut line = |id, value: String| {
        if let Ok(mut text) = texts.get_mut(id) {
            text.0 = value;
        }
    };
    if let Some(action) = panel.pending.take() {
        match action {
            Action::Refresh => {
                line(panel.read_status, "Refreshing...".into());
                panel.load();
            }
            Action::Filter(filter) => {
                panel.filter = filter;
                if let Some(notes) = panel.displayed.as_deref() {
                    render(&mut commands, &panel, &theme.tokens, notes);
                }
            }
            Action::Thread(id) => {
                if let Some(editor) = panel.editor
                    && let Ok(mut edit) = edits.get_mut(editor)
                {
                    let old = panel.thread.clone();
                    let draft = edit.value().to_string();
                    if !draft.is_empty() {
                        panel.drafts.insert(old, draft);
                    }
                    edit.clear();
                    if let Some(draft) = panel.drafts.remove(&id) {
                        edit.editor.set_text(&draft);
                        edit.queue_edit(TextEdit::TextEnd(false));
                    }
                }
                scroll.0 = Vec2::ZERO;
                panel.thread = id;
                panel.cursor = None;
                panel.previous.clear();
                panel.filter = Filter::default();
                navigation_controls(&mut commands, &panel, &theme.tokens);
                let title = match (&panel.thread, &panel.discussion) {
                    (None, _) => "All messages to this position".to_owned(),
                    (Some(id), Some((card, title))) if card == id => {
                        format!("{title} · Thread {}", messages::short_id(id))
                    }
                    (Some(id), _) => format!(
                        "Thread {} · Replies go to this position",
                        messages::short_id(id)
                    ),
                };
                line(panel.destination, title);
                panel.displayed = None;
                commands.entity(panel.history).despawn_children();
                line(panel.status, String::new());
                line(panel.read_status, "Loading messages...".into());
                panel.load();
            }
            Action::Send(intent) => {
                if let Some(edit) = panel.editor.and_then(|id| edits.get(id).ok()) {
                    let raw = edit.value().to_string();
                    match seat_collab::post(
                        &panel.scope.position,
                        panel.thread.as_deref(),
                        intent,
                        &raw,
                    ) {
                        Ok(input) => {
                            panel.sending = Some((panel.scope.request(POST, input), raw));
                            line(panel.status, "Sending...".into());
                        }
                        Err(reason) => line(panel.status, reason),
                    }
                }
            }
        }
    }
    if let Some(result) = panel
        .sending
        .as_ref()
        .and_then(|(slot, _)| slot.lock().unwrap().take())
    {
        let (_, sent) = panel.sending.take().unwrap();
        match result {
            Ok(_) => {
                if let Some(editor) = panel.editor
                    && let Ok(mut edit) = edits.get_mut(editor)
                    && edit.value() == sent.as_str()
                {
                    edit.clear();
                }
                line(panel.status, "Sent as your account.".into());
                panel.load();
            }
            Err(problem) => line(panel.status, problem),
        }
    }
    if let Some(result) = panel
        .loading
        .as_ref()
        .and_then(|slot| slot.lock().unwrap().take())
    {
        panel.loading = None;
        let page = result
            .and_then(|data| Page::parse(data, &panel.scope.position, panel.thread.as_deref()));
        match page {
            Err(problem) => {
                panel.displayed = None;
                commands.entity(panel.history).despawn_children();
                line(panel.read_status, problem);
            }
            Ok(mut page) => {
                let mut notes = std::mem::take(&mut panel.previous);
                let before = notes.len();
                notes.append(&mut page.messages);
                let visible = &notes[notes.len().saturating_sub(20)..];
                if panel.displayed.as_deref() != Some(visible) {
                    render(&mut commands, &panel, &theme.tokens, visible);
                    panel.displayed = Some(visible.to_vec());
                }
                if page.next_cursor.is_some() && page.next_cursor != panel.cursor {
                    panel.cursor = page.next_cursor;
                    notes.drain(..notes.len().saturating_sub(20));
                    panel.refresh_after = 0.5;
                    line(panel.read_status, "Reading newer messages...".into());
                } else {
                    notes.truncate(before);
                    line(panel.read_status, "Refreshes every 10 seconds.".into());
                }
                panel.previous = notes;
            }
        }
    }
    panel.refresh_after -= time.delta_secs();
    if panel.loading.is_none() && panel.refresh_after <= 0. {
        panel.load();
    }
}
