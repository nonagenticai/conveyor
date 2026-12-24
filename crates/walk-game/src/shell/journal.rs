//! The tenant activity journal and queue shortcuts (#3547 BGG.6).
//!
//! One read-only modal: the connection line, the pending approval and meeting queues, and the
//! newest tenant events mapped to their governed record routes. Reads run only for the actions
//! the manifest grants; late replies for a previous session or tenant are discarded.

use std::cell::RefCell;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::journal;
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;

const KEY: &str = "journal";
const EVENTS: &str = "events.list";
const APPROVALS: &str = "approvals.list";
const MEETINGS: &str = "meetings.list";

#[derive(Clone, PartialEq, Eq)]
struct Access {
    session: (String, String),
    tenant: String,
    grants: [bool; 3],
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
            grants: [EVENTS, APPROVALS, MEETINGS].map(runtime::granted),
        })
    }

    fn granted(&self, action: &str) -> bool {
        [EVENTS, APPROVALS, MEETINGS]
            .into_iter()
            .zip(self.grants)
            .any(|(name, allowed)| name == action && allowed)
    }
}

#[derive(Clone, Deserialize)]
struct EventRow {
    #[serde(default)]
    seq: i64,
    #[serde(rename = "type")]
    event_type: String,
    #[serde(default)]
    aggregate_type: String,
    #[serde(default)]
    aggregate_id: String,
    #[serde(default)]
    created_at: String,
}

#[derive(Deserialize)]
struct Page<T> {
    items: Vec<T>,
}

#[derive(Default)]
struct Network {
    access: Option<Access>,
    revision: u64,
    busy: bool,
    events: Option<Result<Vec<EventRow>, String>>,
    approvals: Option<Result<usize, String>>,
    meetings: Option<Result<usize, String>>,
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

fn refresh(access: Access) {
    let revision = with(|network| {
        if network.busy || network.access.as_ref() != Some(&access) {
            return None;
        }
        network.busy = true;
        network.revision += 1;
        Some(network.revision)
    });
    let Some(revision) = revision else { return };
    spawn_local(async move {
        let events = if access.granted(EVENTS) {
            invoke::<Page<EventRow>>(&access, EVENTS, json!({"limit": 50}))
                .await
                .map(|page| page.items)
        } else {
            Err("Your role cannot read the tenant activity.".into())
        };
        let approvals = if access.granted(APPROVALS) {
            invoke::<Value>(
                &access,
                APPROVALS,
                json!({"status": "pending", "limit": 100}),
            )
            .await
            .map(|page| journal::pending_approvals(&page).unwrap_or(0))
        } else {
            Err("Your role cannot read approvals.".into())
        };
        let meetings = if access.granted(MEETINGS) {
            invoke::<Value>(&access, MEETINGS, json!({"limit": 100}))
                .await
                .map(|page| journal::pending_meetings(&page).unwrap_or(0))
        } else {
            Err("Your role cannot read meetings.".into())
        };
        if Access::current().as_ref() == Some(&access) {
            with(|network| {
                if network.revision == revision {
                    network.events = Some(events);
                    network.approvals = Some(approvals);
                    network.meetings = Some(meetings);
                    network.busy = false;
                    network.revision += 1;
                }
            });
        }
    });
}

#[derive(Resource, Default)]
pub(crate) struct JournalPanelState {
    dialog: Option<Entity>,
    body: Option<Entity>,
    shown: Option<u64>,
    last_frames: u32,
}

/// Opens or closes the activity modal from the HUD button.
pub(crate) fn toggle(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut JournalPanelState,
) {
    if stack.is_open(KEY) {
        modal::close_modal(commands, stack, KEY);
        *panel = JournalPanelState::default();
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
            title: "Activity".into(),
            width: 620.0,
        },
    );
    panel.dialog = Some(dialog);
    panel.body = None;
    panel.shown = None;
    panel.last_frames = u32::MAX;
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    stack: Res<ModalStack>,
    mut panel: ResMut<JournalPanelState>,
) {
    let tokens = &theme.tokens;
    let open = stack.is_open(KEY);
    if !open {
        if panel.dialog.is_some() || panel.body.is_some() {
            *panel = JournalPanelState::default();
        }
        with(|network| {
            if network.busy || network.access.is_some() {
                network.busy = false;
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
        *network = Network {
            access: access.clone(),
            revision: network.revision + 1,
            ..default()
        };
        true
    });
    if changed {
        panel.shown = None;
        panel.last_frames = u32::MAX;
    }
    let Some(dialog) = panel.dialog else { return };
    let frames = runtime::sse_frames();
    let needs_refresh = panel.shown.is_none() || panel.last_frames != frames;
    if needs_refresh
        && let Some(access) = &access
        && (access.granted(EVENTS) || access.granted(APPROVALS) || access.granted(MEETINGS))
    {
        panel.last_frames = frames;
        refresh(access.clone());
    }
    with(|network| {
        if panel.shown == Some(network.revision) {
            return;
        }
        if let Some(body) = panel.body.take() {
            commands.entity(body).despawn();
        }
        let body = commands
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                min_height: Val::Px(0.0),
                ..default()
            })
            .id();
        commands.entity(dialog).add_child(body);
        render(&mut commands, tokens, body, network);
        panel.body = Some(body);
        panel.shown = Some(network.revision);
    });
}

fn render(commands: &mut Commands, tokens: &Tokens, body: Entity, network: &Network) {
    line(
        commands,
        body,
        tokens,
        "journal.connection",
        journal::connection_label(&runtime::presence()),
    );
    let Some(access) = &network.access else {
        line(
            commands,
            body,
            tokens,
            "journal.signed-out",
            "Sign in and select a tenant to see its activity.",
        );
        return;
    };
    line(
        commands,
        body,
        tokens,
        "journal.scope",
        format!("Tenant · {}", access.tenant),
    );
    let queues = commands
        .spawn((Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: Val::Px(tokens.space[1]),
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        },))
        .id();
    commands.entity(body).add_child(queues);
    queue_control(
        commands,
        queues,
        tokens,
        "journal.approvals",
        "Approvals",
        network.approvals.as_ref(),
        access,
        APPROVALS,
        Some("/approvals"),
    );
    queue_control(
        commands,
        queues,
        tokens,
        "journal.meetings",
        "Meetings",
        network.meetings.as_ref(),
        access,
        MEETINGS,
        Some("/meetings"),
    );
    if access.granted(EVENTS) || access.granted(APPROVALS) || access.granted(MEETINGS) {
        let refresh_button = button::spawn_button(
            commands,
            queues,
            tokens,
            &ButtonSpec {
                key: "journal.refresh".into(),
                label: "Refresh".into(),
                kind: ButtonKind::Ghost,
            },
        );
        let access = access.clone();
        commands
            .entity(refresh_button)
            .observe(move |_: On<Activate>| refresh(access.clone()));
    }
    if !access.granted(EVENTS) {
        line(
            commands,
            body,
            tokens,
            "journal.events.denied",
            "Your role cannot read the tenant activity.",
        );
        return;
    }
    let events = commands
        .spawn((
            ScrollArea,
            Node {
                width: Val::Percent(100.0),
                max_height: Val::Px(360.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[0]),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(tokens.space[1])),
                ..default()
            },
        ))
        .id();
    commands.entity(body).add_child(events);
    match &network.events {
        None => {
            line(
                commands,
                events,
                tokens,
                "journal.events",
                "Reading the tenant activity…",
            );
        }
        Some(Err(problem)) => {
            line(
                commands,
                events,
                tokens,
                "journal.events",
                format!("Activity unavailable · {problem}"),
            );
        }
        Some(Ok(rows)) if rows.is_empty() => {
            line(
                commands,
                events,
                tokens,
                "journal.events",
                "No tenant events.",
            );
        }
        Some(Ok(rows)) => {
            for row in rows {
                let label = format!(
                    "{} · {} {}",
                    journal::event_label(&row.event_type),
                    row.aggregate_type,
                    journal::short_id(&row.aggregate_id)
                );
                let detail = if row.created_at.is_empty() {
                    label
                } else {
                    format!("{label}  /  {}", row.created_at)
                };
                match journal::event_route(&row.aggregate_type, &row.aggregate_id) {
                    Some(route) => {
                        let key = format!("journal.event.{}", row.seq);
                        let row_entity = line(commands, events, tokens, &key, detail);
                        commands.entity(row_entity).insert(Pickable::IGNORE);
                        let open = button::spawn_button(
                            commands,
                            events,
                            tokens,
                            &ButtonSpec {
                                key: format!("journal.event.open.{}", row.seq),
                                label: format!("Open {route}"),
                                kind: ButtonKind::Ghost,
                            },
                        );
                        commands.entity(open).observe(
                            move |_: On<Activate>,
                                  mut commands: Commands,
                                  mut stack: ResMut<ModalStack>| {
                                modal::close_modal(&mut commands, &mut stack, KEY);
                                navigate(&route);
                            },
                        );
                    }
                    None => {
                        let key = format!("journal.event.{}", row.seq);
                        let row_entity = line(commands, events, tokens, &key, detail);
                        commands.entity(row_entity).insert(Pickable::IGNORE);
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn queue_control(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    name: &str,
    state: Option<&Result<usize, String>>,
    access: &Access,
    action: &str,
    route: Option<&'static str>,
) {
    if !access.granted(action) {
        line(
            commands,
            parent,
            tokens,
            &format!("{key}.denied"),
            format!("Your role cannot read {}.", name.to_lowercase()),
        );
        return;
    }
    let label = match state {
        Some(Ok(count)) => format!("{name} ({count})"),
        Some(Err(_)) => format!("{name} (unavailable)"),
        None => format!("{name} (…)"),
    };
    line(commands, parent, tokens, key, label);
    let Some(route) = route else { return };
    let open = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: format!("{key}.open"),
            label: format!("Open {name}"),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(open).observe(
        move |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
            navigate(route);
        },
    );
}

fn navigate(dest: &str) {
    let mut route = runtime::route_now();
    route.dest = Some(dest.to_string());
    runtime::write_route(route);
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
