//! Role assumption (#3547 BGG.8): a view preset chosen from the tenant's roster.
//!
//! A role changes the avatar title, default floor and HUD label and never a permission: the
//! roster is read from `departments.list` / `positions.list` when the manifest grants them, and
//! assuming a role only writes local state and moves the walker to the role's authored floor.

use std::cell::RefCell;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::building::Building;
use crate::model::role::{self as model, roster};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;

const KEY: &str = "role";
const DEPARTMENTS: &str = "departments.list";
const POSITIONS: &str = "positions.list";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AssumedRole {
    pub title: String,
    pub floor: Option<u32>,
}

thread_local! {
    static CURRENT: RefCell<Option<AssumedRole>> = const { RefCell::new(None) };
}

/// The assumed role's title, when one was chosen.
pub(crate) fn assumed_title() -> Option<String> {
    CURRENT.with(|current| current.borrow().as_ref().map(|role| role.title.clone()))
}

/// The assumed role, when one was chosen.
pub(crate) fn assumed() -> Option<AssumedRole> {
    CURRENT.with(|current| current.borrow().clone())
}

/// Assumes a role by its title: its authored default floor is derived from the building.
pub(crate) fn set_role(title: &str, building: &Building) {
    let title = title.trim();
    if title.is_empty() {
        CURRENT.with(|current| *current.borrow_mut() = None);
        return;
    }
    let floor = model::default_floor(building, title);
    CURRENT.with(|current| {
        *current.borrow_mut() = Some(AssumedRole {
            title: title.to_string(),
            floor,
        });
    });
}

/// Releases the assumed role; the walker's position and permissions are unchanged.
pub(crate) fn clear_role() {
    CURRENT.with(|current| *current.borrow_mut() = None);
}

#[derive(Clone, PartialEq, Eq)]
struct Access {
    session: (String, String),
    tenant: String,
    grants: [bool; 2],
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
            grants: [DEPARTMENTS, POSITIONS].map(runtime::granted),
        })
    }

    fn granted(&self, action: &str) -> bool {
        [DEPARTMENTS, POSITIONS]
            .into_iter()
            .zip(self.grants)
            .any(|(name, allowed)| name == action && allowed)
    }
}

#[derive(Default)]
struct Network {
    access: Option<Access>,
    revision: u64,
    busy: bool,
    departments: Option<Result<Value, String>>,
    positions: Option<Result<Value, String>>,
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
        let departments = if access.granted(DEPARTMENTS) {
            invoke::<Value>(&access, DEPARTMENTS, json!({})).await
        } else {
            Err("Your role cannot read departments.".into())
        };
        let positions = if access.granted(POSITIONS) {
            invoke::<Value>(&access, POSITIONS, json!({})).await
        } else {
            Err("Your role cannot read positions.".into())
        };
        if Access::current().as_ref() == Some(&access) {
            with(|network| {
                if network.revision == revision {
                    network.departments = Some(departments);
                    network.positions = Some(positions);
                    network.busy = false;
                    network.revision += 1;
                }
            });
        }
    });
}

#[derive(Resource, Default)]
pub(crate) struct RolePanelState {
    dialog: Option<Entity>,
    body: Option<Entity>,
    shown: Option<u64>,
}

/// Opens or closes the role roster modal from the HUD button.
pub(crate) fn toggle(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut RolePanelState,
) {
    if stack.is_open(KEY) {
        modal::close_modal(commands, stack, KEY);
        *panel = RolePanelState::default();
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
            title: "Assumed role".into(),
            width: 540.0,
        },
    );
    panel.dialog = Some(dialog);
    panel.body = None;
    panel.shown = None;
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<crate::world::BuildingData>,
    mut stack: ResMut<ModalStack>,
    mut panel: ResMut<RolePanelState>,
) {
    let tokens = &theme.tokens;
    let open = stack.is_open(KEY);
    if !open {
        if panel.dialog.is_some() || panel.body.is_some() {
            *panel = RolePanelState::default();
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
    }
    let Some(dialog) = panel.dialog else { return };
    if panel.shown.is_none()
        && let Some(access) = &access
        && (access.granted(DEPARTMENTS) || access.granted(POSITIONS))
    {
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
        render(&mut commands, tokens, body, network, &building.0);
        panel.body = Some(body);
        panel.shown = Some(network.revision);
    });
}

fn render(
    commands: &mut Commands,
    tokens: &Tokens,
    body: Entity,
    network: &Network,
    building: &Building,
) {
    let current = assumed();
    let text = match &current {
        Some(role) => match role.floor.and_then(|level| building.level(level)) {
            Some(level) => format!(
                "Assumed role · {}  /  default floor {}",
                role.title, level.code
            ),
            None => format!("Assumed role · {}", role.title),
        },
        None => "No role assumed. A role is a view preset: it never changes your permissions."
            .to_string(),
    };
    line(commands, body, tokens, "role.current", text);
    let Some(access) = &network.access else {
        line(
            commands,
            body,
            tokens,
            "role.signed-out",
            "Sign in and select a tenant to choose a configured role.",
        );
        return;
    };
    line(
        commands,
        body,
        tokens,
        "role.scope",
        format!("Configured roles · {}", access.tenant),
    );
    let Some(departments) = &network.departments else {
        line(
            commands,
            body,
            tokens,
            "role.loading",
            "Reading the configured roles…",
        );
        return;
    };
    let Some(positions) = &network.positions else {
        line(
            commands,
            body,
            tokens,
            "role.loading",
            "Reading the configured roles…",
        );
        return;
    };
    if let (Err(problem), Err(_)) = (departments, positions) {
        line(
            commands,
            body,
            tokens,
            "role.problem",
            format!("Roles unavailable · {problem}"),
        );
        return;
    }
    let department_rows = departments
        .as_ref()
        .map(|value| value.clone())
        .unwrap_or(Value::Null);
    let position_rows = positions
        .as_ref()
        .map(|value| value.clone())
        .unwrap_or(Value::Null);
    let names = roster(&department_rows, &position_rows);
    if names.is_empty() {
        line(
            commands,
            body,
            tokens,
            "role.empty",
            "No configured role is readable in this tenant.",
        );
    } else {
        let list = commands
            .spawn((
                ScrollArea,
                Node {
                    width: Val::Percent(100.0),
                    max_height: Val::Px(320.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(tokens.space[0]),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .id();
        commands.entity(body).add_child(list);
        for (index, name) in names.iter().enumerate() {
            let floor = model::default_floor(building, name);
            let floor_code = floor
                .and_then(|level| building.level(level))
                .map(|level| level.code.clone());
            let label = match floor_code {
                Some(code) => format!("{name}  /  {code}"),
                None => name.clone(),
            };
            let choose = button::spawn_button(
                commands,
                list,
                tokens,
                &ButtonSpec {
                    key: format!("role.choose.{index}"),
                    label,
                    kind: if current.as_ref().map(|role| role.title.as_str()) == Some(name.as_str())
                    {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Default
                    },
                },
            );
            let title = name.clone();
            commands.entity(choose).observe(
                move |_: On<Activate>,
                      mut commands: Commands,
                      building: Res<crate::world::BuildingData>,
                      mut stack: ResMut<ModalStack>,
                      mut floor: ResMut<crate::world::PendingFloor>| {
                    set_role(&title, &building.0);
                    if let Some(level) = model::default_floor(&building.0, &title) {
                        floor.0 = Some(level);
                    }
                    modal::close_modal(&mut commands, &mut stack, KEY);
                },
            );
        }
    }
    if current.is_some() {
        let clear = button::spawn_button(
            commands,
            body,
            tokens,
            &ButtonSpec {
                key: "role.clear".into(),
                label: "Release assumed role".into(),
                kind: ButtonKind::Ghost,
            },
        );
        commands.entity(clear).observe(
            |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
                clear_role();
                modal::close_modal(&mut commands, &mut stack, KEY);
            },
        );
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
