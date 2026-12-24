//! The shared player conversation modal (#3629 BGG.12–13).
//!
//! One modal over the existing `messages.*` contract: it lists the tenant's threads
//! (`messages.list`), shows the selected thread's note log (`messages.list {thread_id}`), posts
//! notes with the chosen intent (`messages.post`), opens a card thread (`messages.open_thread`)
//! and resolves a thread (`messages.resolve`). Reads and writes run only for the actions the
//! manifest grants; every refusal is shown verbatim; late replies for a previous session or
//! tenant are discarded. The colleague inbox and approval requests stay untouched.

use std::cell::RefCell;

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::{Activate, ScrollArea};
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

use crate::model::messages::{self, NoteRow, ThreadRow};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;

const KEY: &str = "messages";
const LIST: &str = "messages.list";
const POST: &str = "messages.post";
const OPEN: &str = "messages.open_thread";
const RESOLVE: &str = "messages.resolve";
const ACTIONS: [&str; 4] = [LIST, POST, OPEN, RESOLVE];

#[derive(Clone, PartialEq, Eq)]
struct Access {
    session: (String, String),
    tenant: String,
    grants: [bool; 4],
}

impl Access {
    fn current() -> Option<Self> {
        let session = runtime::session_key()?;
        let tenant = runtime::with(|rt| {
            if rt.tenant_slug.is_empty() {
                session.0.clone()
            } else {
                rt.tenant_slug.clone()
            }
        });
        Some(Self {
            session,
            tenant,
            grants: ACTIONS.map(runtime::granted),
        })
    }

    fn granted(&self, action: &str) -> bool {
        ACTIONS
            .into_iter()
            .zip(self.grants)
            .any(|(name, allowed)| name == action && allowed)
    }
}

#[derive(Default)]
struct Network {
    access: Option<Access>,
    revision: u64,
    threads_requested: bool,
    threads: Option<Result<Vec<ThreadRow>, String>>,
    threads_gen: u64,
    selected: Option<String>,
    notes_for: Option<String>,
    notes: Option<Result<Vec<NoteRow>, String>>,
    notes_gen: u64,
    outcome: Option<String>,
}

thread_local! {
    static NETWORK: RefCell<Network> = RefCell::new(Network::default());
}

fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|network| f(&mut network.borrow_mut()))
}

async fn invoke<T: DeserializeOwned>(
    expected: &Access,
    action: &str,
    input: Value,
) -> Result<T, String> {
    if Access::current().as_ref() != Some(expected) {
        return Err("The active tenant or role changed.".into());
    }
    if !expected.granted(action) {
        return Err("This tenant role does not grant access.".into());
    }
    let output = runtime::invoke_action(action, input, None, None)
        .await
        .map_err(|problem| problem.text())?;
    serde_json::from_value(output).map_err(|error| format!("Invalid {action} response: {error}"))
}

fn fetch_threads(access: Access) {
    let generation = with(|network| {
        network.threads_requested = true;
        network.threads = None;
        network.threads_gen += 1;
        network.revision += 1;
        network.threads_gen
    });
    spawn_local(async move {
        let result = invoke::<Value>(&access, LIST, messages::threads_input())
            .await
            .and_then(|output| messages::threads(&output));
        with(|network| {
            if network.access.as_ref() == Some(&access) && network.threads_gen == generation {
                network.threads = Some(result);
                network.revision += 1;
            }
        });
    });
}

fn fetch_notes(access: Access, thread_id: String) {
    let generation = with(|network| {
        network.notes = None;
        network.notes_for = Some(thread_id.clone());
        network.notes_gen += 1;
        network.revision += 1;
        network.notes_gen
    });
    spawn_local(async move {
        let result = invoke::<Value>(&access, LIST, messages::notes_input(&thread_id))
            .await
            .and_then(|output| messages::notes(&output));
        with(|network| {
            if network.access.as_ref() == Some(&access) && network.notes_gen == generation {
                network.notes = Some(result);
                network.revision += 1;
            }
        });
    });
}

fn reload(access: Access, thread_id: Option<String>) {
    fetch_threads(access.clone());
    if let Some(thread_id) = thread_id {
        fetch_notes(access, thread_id);
    }
}

fn set_outcome(access: &Access, outcome: String) {
    with(|network| {
        if network.access.as_ref() == Some(access) {
            network.outcome = Some(outcome);
            network.revision += 1;
        }
    });
}

fn select(thread_id: String) {
    with(|network| {
        if network.selected.as_deref() != Some(thread_id.as_str()) {
            network.selected = Some(thread_id);
            network.notes = None;
            network.notes_for = None;
            network.notes_gen += 1;
            network.outcome = None;
            network.revision += 1;
        }
    });
}

fn submit_note(thread_id: String, to_position_id: String, intent: String, raw_body: String) {
    let Some(access) = Access::current() else {
        return;
    };
    let body = match messages::validate_body(&raw_body) {
        Ok(body) => body,
        Err(problem) => {
            set_outcome(&access, problem);
            return;
        }
    };
    spawn_local(async move {
        let result = invoke::<Value>(
            &access,
            POST,
            messages::post_input(&thread_id, &to_position_id, &intent, &body),
        )
        .await;
        match result {
            Ok(_) => {
                set_outcome(&access, "Note posted.".to_string());
                reload(access, Some(thread_id));
            }
            Err(problem) => set_outcome(&access, problem),
        }
    });
}

fn submit_open(card_id: String, position_id: String) {
    let Some(access) = Access::current() else {
        return;
    };
    let subject_id = match messages::validate_id("card id", &card_id) {
        Ok(value) => value,
        Err(problem) => {
            set_outcome(&access, problem);
            return;
        }
    };
    let seat = match messages::validate_id("seat position id", &position_id) {
        Ok(value) => value,
        Err(problem) => {
            set_outcome(&access, problem);
            return;
        }
    };
    spawn_local(async move {
        let result = invoke::<Value>(
            &access,
            OPEN,
            messages::open_thread_input(&subject_id, &seat),
        )
        .await
        .and_then(|output| messages::opened_thread_id(&output));
        match result {
            Ok(id) => {
                with(|network| {
                    if network.access.as_ref() == Some(&access) {
                        network.selected = Some(id.clone());
                        network.notes = None;
                        network.notes_for = None;
                        network.notes_gen += 1;
                        network.outcome = Some("Thread opened.".to_string());
                        network.revision += 1;
                    }
                });
                fetch_threads(access.clone());
                fetch_notes(access, id);
            }
            Err(problem) => set_outcome(&access, problem),
        }
    });
}

fn submit_resolve(thread_id: String) {
    let Some(access) = Access::current() else {
        return;
    };
    spawn_local(async move {
        let result = invoke::<Value>(&access, RESOLVE, messages::resolve_input(&thread_id)).await;
        match result {
            Ok(_) => {
                set_outcome(&access, "Thread resolved.".to_string());
                reload(access, Some(thread_id));
            }
            Err(problem) => set_outcome(&access, problem),
        }
    });
}

#[derive(Resource, Default)]
pub(crate) struct MessagesPanelState {
    dialog: Option<Entity>,
    body: Option<Entity>,
    shown: Option<u64>,
}

/// Opens or closes the shared conversations modal from the HUD button.
pub(crate) fn toggle(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut MessagesPanelState,
) {
    if stack.is_open(KEY) {
        modal::close_modal(commands, stack, KEY);
        *panel = MessagesPanelState::default();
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
            title: "Messages".into(),
            width: 640.0,
        },
    );
    panel.dialog = Some(dialog);
    panel.body = None;
    panel.shown = None;
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    stack: Res<ModalStack>,
    mut panel: ResMut<MessagesPanelState>,
) {
    let tokens = &theme.tokens;
    if !stack.is_open(KEY) {
        if panel.dialog.is_some() || panel.body.is_some() {
            *panel = MessagesPanelState::default();
        }
        with(|network| {
            if network.access.is_some() {
                network.access = None;
                network.revision += 1;
            }
        });
        return;
    }
    let access = Access::current();
    let changed = with(|network| {
        if network.access == access {
            return false;
        }
        let revision = network.revision + 1;
        *network = Network {
            access: access.clone(),
            revision,
            ..default()
        };
        true
    });
    if changed {
        panel.shown = None;
    }
    let Some(dialog) = panel.dialog else { return };
    if let Some(access) = &access
        && access.granted(LIST)
    {
        let need_threads = with(|network| !network.threads_requested);
        if need_threads {
            fetch_threads(access.clone());
        }
        let selected = with(|network| network.selected.clone());
        if let Some(thread_id) = selected {
            let need_notes =
                with(|network| network.notes_for.as_deref() != Some(thread_id.as_str()));
            if need_notes {
                fetch_notes(access.clone(), thread_id);
            }
        }
    }
    with(|network| {
        if panel.shown == Some(network.revision) {
            return;
        }
        if let Some(body) = panel.body.take() {
            commands.entity(body).despawn();
        }
        let body = commands
            .spawn((
                ScrollArea,
                UiKey::new("messages.scroll"),
                Node {
                    width: Val::Percent(100.0),
                    max_height: Val::Px(520.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(tokens.space[1]),
                    overflow: Overflow::scroll_y(),
                    min_height: Val::Px(0.0),
                    ..default()
                },
            ))
            .id();
        commands.entity(dialog).add_child(body);
        render(&mut commands, tokens, body, network);
        panel.body = Some(body);
        panel.shown = Some(network.revision);
    });
}

fn render(commands: &mut Commands, tokens: &Tokens, body: Entity, network: &Network) {
    let Some(access) = &network.access else {
        line(
            commands,
            body,
            tokens,
            "messages.signed-out",
            "Sign in and select a tenant to see shared conversations.",
        );
        return;
    };
    line(
        commands,
        body,
        tokens,
        "messages.scope",
        format!("Tenant · {}", access.tenant),
    );
    if let Some(outcome) = &network.outcome {
        line(commands, body, tokens, "messages.outcome", outcome.clone());
    }
    if !access.granted(LIST) {
        line(
            commands,
            body,
            tokens,
            "messages.threads.denied",
            "Your role cannot read shared conversations.",
        );
        return;
    }
    let actions = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: Val::Px(tokens.space[1]),
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(body).add_child(actions);
    let refresh_button = button::spawn_button(
        commands,
        actions,
        tokens,
        &ButtonSpec {
            key: "messages.refresh".into(),
            label: "Refresh".into(),
            kind: ButtonKind::Ghost,
        },
    );
    let access_for_refresh = access.clone();
    commands
        .entity(refresh_button)
        .observe(move |_: On<Activate>| {
            let selected = with(|network| network.selected.clone());
            reload(access_for_refresh.clone(), selected);
        });
    render_threads(commands, body, tokens, network);
    if let Some(thread_id) = &network.selected
        && let Some(thread) = network
            .threads
            .as_ref()
            .and_then(|threads| threads.as_ref().ok())
            .and_then(|threads| threads.iter().find(|thread| &thread.id == thread_id))
    {
        render_thread(commands, body, tokens, network, access, thread);
    }
    render_new_thread(commands, body, tokens, access);
}

fn render_threads(commands: &mut Commands, body: Entity, tokens: &Tokens, network: &Network) {
    style::spawn_line(
        commands,
        body,
        tokens,
        TextRole::Label,
        "Shared conversations",
    );
    let list = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(body).add_child(list);
    match &network.threads {
        None => {
            line(
                commands,
                list,
                tokens,
                "messages.threads",
                "Reading shared conversations…",
            );
        }
        Some(Err(problem)) => {
            line(
                commands,
                list,
                tokens,
                "messages.threads",
                format!("Conversations unavailable · {problem}"),
            );
        }
        Some(Ok(rows)) if rows.is_empty() => {
            line(
                commands,
                list,
                tokens,
                "messages.threads",
                "No shared conversations.",
            );
        }
        Some(Ok(rows)) => {
            for (index, row) in rows.iter().enumerate() {
                line(
                    commands,
                    list,
                    tokens,
                    &format!("messages.thread.{index}"),
                    messages::thread_label(row),
                );
                let open = button::spawn_button(
                    commands,
                    list,
                    tokens,
                    &ButtonSpec {
                        key: format!("messages.thread.open.{index}"),
                        label: "Open thread".into(),
                        kind: ButtonKind::Ghost,
                    },
                );
                let id = row.id.clone();
                commands
                    .entity(open)
                    .observe(move |_: On<Activate>| select(id.clone()));
            }
        }
    }
}

fn render_thread(
    commands: &mut Commands,
    body: Entity,
    tokens: &Tokens,
    network: &Network,
    access: &Access,
    thread: &ThreadRow,
) {
    let selected = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            padding: UiRect::all(Val::Px(tokens.space[1])),
            ..default()
        })
        .id();
    commands.entity(body).add_child(selected);
    line(
        commands,
        selected,
        tokens,
        "messages.selected",
        format!("Selected thread · {}", messages::thread_label(thread)),
    );
    match &network.notes {
        None => {
            line(
                commands,
                selected,
                tokens,
                "messages.notes",
                "Reading the thread…",
            );
        }
        Some(Err(problem)) => {
            line(
                commands,
                selected,
                tokens,
                "messages.notes",
                format!("Thread unavailable · {problem}"),
            );
        }
        Some(Ok(rows)) if rows.is_empty() => {
            line(
                commands,
                selected,
                tokens,
                "messages.notes",
                "No notes in this thread.",
            );
        }
        Some(Ok(rows)) => {
            let notes = commands
                .spawn((
                    ScrollArea,
                    Node {
                        width: Val::Percent(100.0),
                        max_height: Val::Px(200.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(tokens.space[0]),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                ))
                .id();
            commands.entity(selected).add_child(notes);
            for (index, row) in rows.iter().enumerate() {
                line(
                    commands,
                    notes,
                    tokens,
                    &format!("messages.note.{index}"),
                    messages::note_label(row),
                );
                let meta = messages::note_meta(row);
                if !meta.is_empty() {
                    line(
                        commands,
                        notes,
                        tokens,
                        &format!("messages.note.meta.{index}"),
                        meta,
                    );
                }
            }
        }
    }
    if thread.status == "open" {
        if access.granted(POST) {
            let (_, edit) = input::spawn_input(
                commands,
                selected,
                tokens,
                &InputSpec {
                    key: "messages.compose.body".into(),
                    label: "Message".into(),
                    hint: String::new(),
                    initial: String::new(),
                    multiline: true,
                },
            );
            let row = commands
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(tokens.space[1]),
                    row_gap: Val::Px(tokens.space[0]),
                    ..default()
                })
                .id();
            commands.entity(selected).add_child(row);
            for intent in messages::INTENTS {
                let post = button::spawn_button(
                    commands,
                    row,
                    tokens,
                    &ButtonSpec {
                        key: format!("messages.post.{intent}"),
                        label: format!("Post as {}", messages::intent_label(intent)),
                        kind: if intent == "inform" {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Default
                        },
                    },
                );
                let thread_id = thread.id.clone();
                let to_position_id = thread.position_id.clone();
                commands.entity(post).observe(
                    move |_: On<Activate>, edits: Query<&EditableText>| {
                        let raw = edits
                            .get(edit)
                            .map(|field| field.value().to_string())
                            .unwrap_or_default();
                        submit_note(
                            thread_id.clone(),
                            to_position_id.clone(),
                            intent.to_string(),
                            raw,
                        );
                    },
                );
            }
        } else {
            line(
                commands,
                selected,
                tokens,
                "messages.post.denied",
                "Your role cannot post messages.",
            );
        }
        if access.granted(RESOLVE) {
            let resolve = button::spawn_button(
                commands,
                selected,
                tokens,
                &ButtonSpec {
                    key: "messages.resolve".into(),
                    label: "Resolve thread".into(),
                    kind: ButtonKind::Default,
                },
            );
            let thread_id = thread.id.clone();
            commands
                .entity(resolve)
                .observe(move |_: On<Activate>| submit_resolve(thread_id.clone()));
        } else {
            line(
                commands,
                selected,
                tokens,
                "messages.resolve.denied",
                "Your role cannot resolve threads.",
            );
        }
    } else {
        line(
            commands,
            selected,
            tokens,
            "messages.closed",
            format!("This thread is {}; notes cannot be posted.", thread.status),
        );
    }
}

fn render_new_thread(commands: &mut Commands, body: Entity, tokens: &Tokens, access: &Access) {
    let section = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            padding: UiRect::all(Val::Px(tokens.space[1])),
            ..default()
        })
        .id();
    commands.entity(body).add_child(section);
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        "Open a thread on a card",
    );
    if !access.granted(OPEN) {
        line(
            commands,
            section,
            tokens,
            "messages.new.denied",
            "Your role cannot open threads.",
        );
        return;
    }
    let (_, card) = input::spawn_input(
        commands,
        section,
        tokens,
        &InputSpec {
            key: "messages.new.card".into(),
            label: "Card id".into(),
            hint: "The card UUID".into(),
            initial: String::new(),
            multiline: false,
        },
    );
    let (_, position) = input::spawn_input(
        commands,
        section,
        tokens,
        &InputSpec {
            key: "messages.new.position".into(),
            label: "Seat position id".into(),
            hint: "The seat UUID the thread belongs to".into(),
            initial: String::new(),
            multiline: false,
        },
    );
    let open = button::spawn_button(
        commands,
        section,
        tokens,
        &ButtonSpec {
            key: "messages.new.open".into(),
            label: "Open thread".into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(open)
        .observe(move |_: On<Activate>, edits: Query<&EditableText>| {
            let card_id = edits
                .get(card)
                .map(|field| field.value().to_string())
                .unwrap_or_default();
            let position_id = edits
                .get(position)
                .map(|field| field.value().to_string())
                .unwrap_or_default();
            submit_open(card_id, position_id);
        });
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Body, text);
    commands.entity(entity).insert(UiKey::new(key));
    entity
}
