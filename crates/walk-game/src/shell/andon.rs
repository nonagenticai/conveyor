//! The physical cord opens the active tenant's Andon state and history.

use std::cell::RefCell;

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::chain::{self, CaseRow, KataLedgerRow};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::render::widgets::scroll::{self, ScrollSpec};
use crate::ui::tokens::Tokens;

const KEY: &str = "andon";
const CONFIRM: &str = "andon-confirm";
const STATE: &str = "andon.state";
const HISTORY: &str = "andon.history";
const ENGAGE: &str = "andon.engage";
const RELEASE: &str = "andon.release";
const COACH: &str = "coach.list";
const KATAS: &str = "kata.list";

#[derive(Clone, PartialEq, Eq)]
struct Access {
    session: (String, String),
    tenant: String,
    grants: [bool; 6],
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
            grants: [STATE, HISTORY, ENGAGE, RELEASE, COACH, KATAS].map(runtime::granted),
        })
    }

    fn grants(&self, action: &str) -> bool {
        [STATE, HISTORY, ENGAGE, RELEASE, COACH, KATAS]
            .into_iter()
            .zip(self.grants)
            .any(|(name, allowed)| name == action && allowed)
    }
}

#[derive(Clone, Deserialize)]
struct Cord {
    engaged: bool,
    reason: String,
    engaged_at: Option<String>,
}

#[derive(Clone, Deserialize)]
struct Transition {
    kind: String,
    at: String,
    actor: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
struct History {
    transitions: Vec<Transition>,
}

#[derive(Default)]
struct Network {
    access: Option<Access>,
    revision: u64,
    busy: bool,
    cord: Option<Result<Cord, String>>,
    history: Option<Result<Vec<Transition>, String>>,
    cases: Option<Result<Vec<CaseRow>, String>>,
    katas: Option<Result<Vec<KataLedgerRow>, String>>,
    notice: Option<String>,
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
    if !expected.grants(action) {
        return Err("This tenant role does not grant access.".into());
    }
    let output = runtime::invoke_action(action, input, None, None)
        .await
        .map_err(|problem| problem.text())?;
    serde_json::from_value(output).map_err(|error| format!("Invalid {action} response: {error}"))
}

fn refresh(access: Access, change: Option<(bool, String)>) {
    let revision = with(|network| {
        if network.busy || network.access.as_ref() != Some(&access) {
            return None;
        }
        network.busy = true;
        network.notice = change.as_ref().map(|_| "Waiting for the server…".into());
        network.revision += 1;
        Some(network.revision)
    });
    let Some(revision) = revision else { return };
    spawn_local(async move {
        let notice = if let Some((engage, reason)) = change {
            let (action, input, success) = if engage {
                (
                    ENGAGE,
                    json!({"scope_kind":"tenant", "reason":reason}),
                    "Cord engaged.",
                )
            } else {
                (RELEASE, json!({"scope_kind":"tenant"}), "Cord released.")
            };
            Some(match invoke::<Cord>(&access, action, input).await {
                Ok(_) => success.into(),
                Err(refusal) => refusal,
            })
        } else {
            None
        };
        let cord = invoke::<Cord>(&access, STATE, json!({"scope_kind":"tenant"})).await;
        let history = invoke::<History>(&access, HISTORY, json!({"scope_kind":"tenant"}))
            .await
            .map(|history| history.transitions);
        let cases = if access.grants(COACH) {
            invoke::<Value>(&access, COACH, json!({"limit": 50}))
                .await
                .map(|page| chain::cases(&page))
        } else {
            Err("Your role cannot read the coach queue.".into())
        };
        let katas = if access.grants(KATAS) {
            invoke::<Value>(&access, KATAS, json!({}))
                .await
                .map(|list| chain::kata_ledger(&list))
        } else {
            Err("Your role cannot read the Kata ledger.".into())
        };
        if Access::current().as_ref() == Some(&access) {
            with(|network| {
                if network.revision == revision {
                    network.cord = Some(cord);
                    network.history = Some(history);
                    network.cases = Some(cases);
                    network.katas = Some(katas);
                    network.notice = notice;
                    network.busy = false;
                    network.revision += 1;
                }
            });
        }
    });
}

#[derive(Resource, Default)]
pub(crate) struct AndonPanelState {
    pub requested: bool,
    dialog: Option<Entity>,
    body: Option<Entity>,
    edit: Option<Entity>,
    draft: String,
    shown: Option<u64>,
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    mut panel: ResMut<AndonPanelState>,
    inputs: Query<&EditableText>,
) {
    let tokens = &theme.tokens;
    let requested = std::mem::take(&mut panel.requested);
    if requested && stack.top().is_none() {
        panel.dialog = Some(modal::open_modal(
            &mut commands,
            tokens,
            &mut stack,
            ModalSpec {
                key: KEY,
                title: "Andon cord".into(),
                width: 660.0,
            },
        ));
        panel.shown = None;
    }
    let open = stack.is_open(KEY);
    if !open && !with(|network| network.busy) {
        *panel = default();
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
        modal::close_modal(&mut commands, &mut stack, CONFIRM);
        panel.edit = None;
        panel.draft.clear();
    }
    if !open {
        *panel = default();
        return;
    }
    let Some(dialog) = panel.dialog else { return };
    if (changed || requested)
        && let Some(access) = &access
        && (access.grants(STATE) || access.grants(HISTORY))
    {
        refresh(access.clone(), None);
    }

    with(|network| {
        if panel.shown == Some(network.revision) {
            return;
        }
        if matches!(&network.cord, Some(Ok(cord)) if cord.engaged) {
            panel.draft.clear();
        } else if let Some(input) = panel.edit.take().and_then(|entity| inputs.get(entity).ok()) {
            panel.draft = input.value().to_string();
        }
        if let Some(body) = panel.body.take() {
            commands.entity(body).despawn();
        }
        let body = commands
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                ..default()
            })
            .id();
        commands.entity(dialog).add_child(body);
        panel.edit = render(&mut commands, tokens, body, network, panel.draft.clone());
        panel.body = Some(body);
        panel.shown = Some(network.revision);
    });
}

fn control(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    label: &str,
    kind: ButtonKind,
) -> Entity {
    button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: key.into(),
            label: label.into(),
            kind,
        },
    )
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Body, text);
    commands.entity(entity).insert(UiKey::new(key));
}

fn render(
    commands: &mut Commands,
    tokens: &Tokens,
    body: Entity,
    network: &Network,
    draft: String,
) -> Option<Entity> {
    let close = control(
        commands,
        body,
        tokens,
        "andon.close",
        "Close",
        ButtonKind::Ghost,
    );
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
    let Some(access) = &network.access else {
        line(
            commands,
            body,
            tokens,
            "andon.state",
            "Sign in and select a tenant to view its cord.",
        );
        return None;
    };
    let improve = control(
        commands,
        body,
        tokens,
        "andon.improve",
        "Open improvement ledger",
        ButtonKind::Default,
    );
    commands.entity(improve).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
            let route = runtime::route_now();
            runtime::write_route(crate::platform::route::Route {
                level: route.level,
                room: None,
                scope: route.scope,
                dest: Some("/improve".into()),
            });
        },
    );
    line(
        commands,
        body,
        tokens,
        "andon.scope",
        format!("Whole tenant · {}", access.tenant),
    );
    if let Some(notice) = &network.notice {
        line(commands, body, tokens, "andon.outcome", notice);
    }
    if access.grants(STATE) || access.grants(HISTORY) {
        let refresh_button = control(
            commands,
            body,
            tokens,
            "andon.refresh",
            "Refresh",
            ButtonKind::Ghost,
        );
        let access = access.clone();
        commands
            .entity(refresh_button)
            .observe(move |_: On<Activate>| refresh(access.clone(), None));
    }
    let state_text = match &network.cord {
        Some(Ok(cord)) if cord.engaged => format!("Engaged · {}", cord.reason),
        Some(Ok(_)) => "Released".into(),
        Some(Err(problem)) => format!("State unavailable · {problem}"),
        None if access.grants(STATE) => "Reading the cord…".into(),
        None => "Your role cannot read the cord state.".into(),
    };
    line(commands, body, tokens, "andon.state", state_text);
    if let Some(Ok(cord)) = &network.cord
        && cord.engaged
        && let Some(at) = &cord.engaged_at
    {
        line(
            commands,
            body,
            tokens,
            "andon.since",
            format!("Engaged at {at}"),
        );
    }

    let editor = match &network.cord {
        Some(Ok(cord)) if !network.busy => {
            let engage = !cord.engaged;
            if access.grants(if engage { ENGAGE } else { RELEASE }) {
                change_controls(commands, tokens, body, access, engage, draft)
            } else {
                line(
                    commands,
                    body,
                    tokens,
                    "andon.read-only",
                    "Your role can view this cord.",
                );
                None
            }
        }
        _ => None,
    };
    match &network.history {
        Some(Ok(history)) if history.is_empty() => {
            line(
                commands,
                body,
                tokens,
                "andon.history.empty",
                "No cord transitions.",
            );
        }
        Some(Ok(history)) => {
            style::spawn_line(
                commands,
                body,
                tokens,
                TextRole::Label,
                "Recent transitions",
            );
            let rows = history
                .iter()
                .rev()
                .take(20)
                .map(|event| {
                    let mut row = format!("{} · {}", event.kind, event.at);
                    if let Some(actor) = &event.actor {
                        row.push_str(&format!(" · {actor}"));
                    }
                    if let Some(reason) = &event.reason {
                        row.push_str(&format!(" · {reason}"));
                    }
                    row
                })
                .collect();
            scroll::spawn_scroll(
                commands,
                body,
                tokens,
                &ScrollSpec {
                    key: "andon.history",
                    lines: rows,
                    height: 128.0,
                },
            );
        }
        Some(Err(problem)) => line(
            commands,
            body,
            tokens,
            "andon.history.problem",
            format!("History unavailable · {problem}"),
        ),
        None if access.grants(HISTORY) => line(
            commands,
            body,
            tokens,
            "andon.history.loading",
            "Reading the transition history…",
        ),
        None => {}
    }
    if access.grants(COACH) || access.grants(KATAS) {
        let cases = match &network.cases {
            Some(Ok(cases)) => format!("Coach cases · {}", cases.len()),
            Some(Err(problem)) => format!("Coach cases unavailable · {problem}"),
            None if access.grants(COACH) => "Reading the coach queue…".into(),
            None => "Your role cannot read the coach queue.".into(),
        };
        line(commands, body, tokens, "andon.cases", cases);
        if let Some(Ok(cases)) = &network.cases
            && let Some(first) = cases.first()
        {
            line(
                commands,
                body,
                tokens,
                "andon.latest",
                chain::case_label(first),
            );
        }
        let katas = match &network.katas {
            Some(Ok(katas)) => format!("Kata ledger · {}", katas.len()),
            Some(Err(problem)) => format!("Kata ledger unavailable · {problem}"),
            None if access.grants(KATAS) => "Reading the Kata ledger…".into(),
            None => "Your role cannot read the Kata ledger.".into(),
        };
        line(commands, body, tokens, "andon.katas", katas);
    }
    editor
}

fn change_controls(
    commands: &mut Commands,
    tokens: &Tokens,
    parent: Entity,
    access: &Access,
    engage: bool,
    draft: String,
) -> Option<Entity> {
    let edit = engage.then(|| {
        input::spawn_input(
            commands,
            parent,
            tokens,
            &InputSpec {
                key: "andon.reason".into(),
                label: "Reason for pulling the cord (required)".into(),
                hint: String::new(),
                initial: draft,
                multiline: false,
            },
        )
        .1
    });
    let review = control(
        commands,
        parent,
        tokens,
        "andon.review",
        if engage {
            "Review pull"
        } else {
            "Review release"
        },
        ButtonKind::Primary,
    );
    let access = access.clone();
    commands.entity(review).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              inputs: Query<&EditableText>| {
            if stack.top() != Some(KEY)
                || Access::current().as_ref() != Some(&access)
                || with(|network| network.busy)
            {
                return;
            }
            let reason = edit
                .and_then(|entity| inputs.get(entity).ok())
                .map(|input| input.value().to_string().trim().to_owned())
                .unwrap_or_default();
            if engage && reason.is_empty() {
                with(|network| {
                    network.notice = Some("Enter a reason before pulling the cord.".into());
                    network.revision += 1;
                });
                return;
            }
            confirm(
                &mut commands,
                &theme.tokens,
                &mut stack,
                access.clone(),
                engage,
                reason,
            );
        },
    );
    edit
}

fn confirm(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    access: Access,
    engage: bool,
    reason: String,
) {
    let title = if engage {
        "Pull the tenant cord?"
    } else {
        "Release the tenant cord?"
    };
    let confirm = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: CONFIRM,
            title: title.into(),
            width: 520.0,
        },
    );
    let summary = if engage {
        format!(
            "This will stop new runs for {}. Reason: {reason}",
            access.tenant
        )
    } else {
        format!("This lifts the tenant-wide pause for {}.", access.tenant)
    };
    line(commands, confirm, tokens, "andon.confirm.summary", summary);
    let row = commands.spawn(style::row_node(tokens)).id();
    commands.entity(confirm).add_child(row);
    let cancel = control(
        commands,
        row,
        tokens,
        "andon.cancel",
        "Cancel",
        ButtonKind::Ghost,
    );
    commands.entity(cancel).insert(AutoFocus).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, CONFIRM);
        },
    );
    let confirm = control(
        commands,
        row,
        tokens,
        "andon.confirm",
        if engage { "Pull cord" } else { "Release cord" },
        ButtonKind::Danger,
    );
    commands.entity(confirm).observe(
        move |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            if stack.top() == Some(CONFIRM) && Access::current().as_ref() == Some(&access) {
                refresh(access.clone(), Some((engage, reason.clone())));
                modal::close_modal(&mut commands, &mut stack, CONFIRM);
            }
        },
    );
}
