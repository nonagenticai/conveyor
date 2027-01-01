//! The cross-wall switcher modal (#3658 BGG.16–17).
//!
//! One modal over the ten operating walls and the record scope the player carries across
//! them. The scope lives in the fragment (`Route::scope`), so switching a wall writes the wall's
//! destination and the scope together and a reload restores the same scoped screen. The scope
//! picker reads only what the manifest grants: `GET /api/projects` for projects, plus
//! `programmes.list`, `meetings.list` and `runs.list` for programmes, meetings and work packages;
//! an ungranted read hides its group and nothing is fabricated. A refusal is shown verbatim, and
//! late replies for a session or tenant the player has left are discarded.

use std::cell::RefCell;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::walls::{self, ScopeKind, ScopeOption, WALLS, WallScope};
use crate::platform::route::Route;
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;

const KEY: &str = "walls";
const PROJECTS_GET: &str = "/api/projects?limit=50";
const PROGRAMMES: &str = "programmes.list";
const MEETINGS: &str = "meetings.list";
const RUNS: &str = "runs.list";
const ACTIONS: [&str; 3] = [PROGRAMMES, MEETINGS, RUNS];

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
    fetch_gen: u64,
    projects: Option<Result<Vec<ScopeOption>, String>>,
    programmes: Option<Result<Vec<ScopeOption>, String>>,
    meetings: Option<Result<Vec<ScopeOption>, String>>,
    work_packages: Option<Result<Vec<ScopeOption>, String>>,
    selected: Option<WallScope>,
}

thread_local! {
    static NETWORK: RefCell<Network> = RefCell::new(Network::default());
}

fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|network| f(&mut network.borrow_mut()))
}

async fn invoke(expected: &Access, action: &str, input: Value) -> Result<Value, String> {
    if Access::current().as_ref() != Some(expected) {
        return Err("The active tenant or role changed.".into());
    }
    if !expected.granted(action) {
        return Err("This tenant role does not grant access.".into());
    }
    runtime::invoke_action(action, input, None, None)
        .await
        .map_err(|problem| problem.text())
}

async fn read_group(access: &Access, kind: ScopeKind) -> Result<Vec<ScopeOption>, String> {
    match kind {
        ScopeKind::Project => {
            // The project list has no action grant of its own; it still belongs to the access
            // the modal rendered for, so a moved session, tenant or manifest sends nothing.
            if Access::current().as_ref() != Some(access) {
                return Err("The active tenant or role changed.".into());
            }
            runtime::get_json(PROJECTS_GET)
                .await
                .map_err(|problem| problem.text())
                .map(|output| walls::project_options(&output))
        }
        ScopeKind::Programme => invoke(access, PROGRAMMES, json!({"limit": 200}))
            .await
            .map(|output| walls::programme_options(&output)),
        ScopeKind::Meeting => invoke(access, MEETINGS, json!({}))
            .await
            .map(|output| walls::meeting_options(&output)),
        ScopeKind::WorkPackage => invoke(access, RUNS, json!({"limit": 50}))
            .await
            .map(|output| walls::work_package_options(&output)),
    }
}

fn fetch_group(access: Access, kind: ScopeKind, generation: u64) {
    spawn_local(async move {
        let result = read_group(&access, kind).await;
        with(|network| {
            if network.access.as_ref() != Some(&access) || network.fetch_gen != generation {
                return;
            }
            match kind {
                ScopeKind::Project => network.projects = Some(result),
                ScopeKind::Programme => network.programmes = Some(result),
                ScopeKind::Meeting => network.meetings = Some(result),
                ScopeKind::WorkPackage => network.work_packages = Some(result),
            }
            network.revision += 1;
        });
    });
}

fn reload(access: Access) {
    let generation = with(|network| {
        network.projects = None;
        network.programmes = None;
        network.meetings = None;
        network.work_packages = None;
        network.fetch_gen += 1;
        network.revision += 1;
        network.fetch_gen
    });
    fetch_group(access.clone(), ScopeKind::Project, generation);
    if access.granted(PROGRAMMES) {
        fetch_group(access.clone(), ScopeKind::Programme, generation);
    }
    if access.granted(MEETINGS) {
        fetch_group(access.clone(), ScopeKind::Meeting, generation);
    }
    if access.granted(RUNS) {
        fetch_group(access, ScopeKind::WorkPackage, generation);
    }
}

#[derive(Resource, Default)]
pub(crate) struct WallsPanelState {
    dialog: Option<Entity>,
    body: Option<Entity>,
    shown: Option<u64>,
}

/// Opens or closes the wall switcher from the HUD button or the palette.
pub(crate) fn toggle(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut WallsPanelState,
) {
    if stack.is_open(KEY) {
        modal::close_modal(commands, stack, KEY);
        *panel = WallsPanelState::default();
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
            title: "Walls".into(),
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
    mut panel: ResMut<WallsPanelState>,
) {
    let tokens = &theme.tokens;
    if !stack.is_open(KEY) {
        if panel.dialog.is_some() || panel.body.is_some() {
            *panel = WallsPanelState::default();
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
        let selected = runtime::route_now()
            .scope
            .as_deref()
            .and_then(WallScope::decode);
        *network = Network {
            access: access.clone(),
            revision,
            selected,
            ..default()
        };
        true
    });
    if changed {
        panel.shown = None;
        if let Some(access) = &access {
            reload(access.clone());
        }
    }
    let Some(dialog) = panel.dialog else { return };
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
    let Some(access) = &network.access else {
        line(
            commands,
            body,
            tokens,
            "walls.signed-out",
            "Sign in and select a tenant to switch walls.",
        );
        return;
    };
    let current = match &network.selected {
        Some(scope) => format!("Scope: {}", scope.summary()),
        None => "Scope: none".to_string(),
    };
    line(commands, body, tokens, "walls.scope.current", current);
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
            key: "walls.refresh".into(),
            label: "Refresh".into(),
            kind: ButtonKind::Ghost,
        },
    );
    let access_for_refresh = access.clone();
    commands
        .entity(refresh_button)
        .observe(move |_: On<Activate>| {
            reload(access_for_refresh.clone());
        });
    style::spawn_line(commands, body, tokens, TextRole::Label, "Walls");
    let walls_row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(tokens.space[1]),
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(body).add_child(walls_row);
    for (index, wall) in WALLS.iter().enumerate() {
        let wall_button = button::spawn_button(
            commands,
            walls_row,
            tokens,
            &ButtonSpec {
                key: format!("walls.wall.{index}"),
                label: wall.label.into(),
                kind: ButtonKind::Default,
            },
        );
        let wall_id = wall.id;
        commands.entity(wall_button).observe(
            move |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
                let scope = with(|network| network.selected.clone());
                let Some(resolved) = walls::resolve(wall_id, scope.as_ref()) else {
                    return;
                };
                let current = runtime::route_now();
                modal::close_modal(&mut commands, &mut stack, KEY);
                runtime::write_route(Route {
                    level: current.level,
                    room: None,
                    scope: resolved.scope,
                    dest: Some(resolved.dest),
                });
            },
        );
    }
    render_group(
        commands,
        body,
        tokens,
        network,
        ScopeKind::Project,
        &network.projects,
    );
    if access.granted(PROGRAMMES) {
        render_group(
            commands,
            body,
            tokens,
            network,
            ScopeKind::Programme,
            &network.programmes,
        );
    }
    if access.granted(MEETINGS) {
        render_group(
            commands,
            body,
            tokens,
            network,
            ScopeKind::Meeting,
            &network.meetings,
        );
    }
    if access.granted(RUNS) {
        render_group(
            commands,
            body,
            tokens,
            network,
            ScopeKind::WorkPackage,
            &network.work_packages,
        );
    }
}

fn slug(kind: ScopeKind) -> &'static str {
    match kind {
        ScopeKind::Project => "projects",
        ScopeKind::Programme => "programmes",
        ScopeKind::Meeting => "meetings",
        ScopeKind::WorkPackage => "work-packages",
    }
}

fn heading(kind: ScopeKind) -> &'static str {
    match kind {
        ScopeKind::Project => "Projects",
        ScopeKind::Programme => "Programmes",
        ScopeKind::Meeting => "Meetings",
        ScopeKind::WorkPackage => "Work packages",
    }
}

fn render_group(
    commands: &mut Commands,
    body: Entity,
    tokens: &Tokens,
    network: &Network,
    kind: ScopeKind,
    result: &Option<Result<Vec<ScopeOption>, String>>,
) {
    let slug = slug(kind);
    style::spawn_line(commands, body, tokens, TextRole::Label, heading(kind));
    match result {
        None => {
            line(
                commands,
                body,
                tokens,
                &format!("walls.{slug}.loading"),
                "Reading…",
            );
        }
        Some(Err(problem)) => {
            line(
                commands,
                body,
                tokens,
                &format!("walls.{slug}.problem"),
                problem.clone(),
            );
        }
        Some(Ok(options)) if options.is_empty() => {
            line(
                commands,
                body,
                tokens,
                &format!("walls.{slug}.empty"),
                "None.",
            );
        }
        Some(Ok(options)) => {
            let row = commands
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(tokens.space[1]),
                    row_gap: Val::Px(tokens.space[0]),
                    ..default()
                })
                .id();
            commands.entity(body).add_child(row);
            for (index, option) in options.iter().enumerate() {
                let chosen = network.selected.as_ref() == Some(&option.scope);
                let button = button::spawn_button(
                    commands,
                    row,
                    tokens,
                    &ButtonSpec {
                        key: format!("walls.scope.{slug}.{index}"),
                        label: option.title.clone(),
                        kind: if chosen {
                            ButtonKind::Default
                        } else {
                            ButtonKind::Ghost
                        },
                    },
                );
                let scope = option.scope.clone();
                commands.entity(button).observe(move |_: On<Activate>| {
                    with(|network| {
                        network.selected = if network.selected.as_ref() == Some(&scope) {
                            None
                        } else {
                            Some(scope.clone())
                        };
                        network.revision += 1;
                    });
                });
            }
        }
    }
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
