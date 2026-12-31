//! The bridge panel (F-UI6): what the session is, what the manifest grants, the read model,
//! the route, the live stream and the last refusal — plus the buttons that drive the flows.
//!
//! It is built from the frozen UI API (`ui/render/widgets`) only, so the destinations part
//! gets the same widget set; every node is keyed, which is how `ui_json().nodes` gives the
//! e2e spec the real rectangle to click. The panel is deliberately not a destination screen:
//! P6 replaces it with the 49 destinations, and this panel becomes their status strip.

use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::platform::runtime::{self, Status};
use crate::ui::render::Theme;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::Tokens;

/// The panel's root (rebuilt whenever the runtime's revision moves).
#[derive(Component)]
pub struct PlatformRoot;

/// The keys the e2e bridge spec clicks. Frozen with this file.
pub const SIGN_IN: &str = "platform.signin";
/// The primary write button.
pub const CREATE: &str = "platform.create";
/// The `If-Match` write button.
pub const EDIT: &str = "platform.edit";
/// The sign-out button (#4430).
pub const SIGN_OUT: &str = "platform.signout";

/// Rebuilds the panel when the runtime changed.
pub fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    existing: Query<Entity, With<PlatformRoot>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut last: Local<Option<(u64, bool, bool)>>,
) {
    let layout = (
        runtime::revision(),
        style::compact_viewport(&windows, &scale),
        windows.single().is_ok_and(|w| w.width() / scale.0 < 350.),
    );
    if !existing.is_empty() && *last == Some(layout) && !theme.is_changed() {
        return;
    }
    *last = Some(layout);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    spawn(&mut commands, &theme.tokens, layout.1, layout.2);
}

fn spawn(commands: &mut Commands, tokens: &Tokens, narrow: bool, tiny: bool) {
    let (status, title, subtitle) = runtime::with(|rt| {
        let title = match (&rt.principal, rt.status) {
            (_, Status::TenantRequired) => "Choose a workspace".to_string(),
            (Some((display, _)), Status::SignedIn) if !display.is_empty() => display.clone(),
            _ => match rt.status {
                Status::Booting => "Connecting".to_string(),
                Status::SignedOut => {
                    if rt.error.is_some() {
                        "Signed out".to_string()
                    } else {
                        "Guest session".to_string()
                    }
                }
                Status::TenantRequired => unreachable!(),
                Status::SignedIn => "Signed in".to_string(),
                Status::NoWorkspace => "No workspace membership".to_string(),
                Status::Error => "Sign-in unavailable".to_string(),
            },
        };
        let subtitle = (!rt.tenant_slug.is_empty()).then(|| rt.tenant_slug.clone());
        (rt.status, title, subtitle)
    });

    // A short status and sign-in button fit next to the location. Keep
    // detailed errors, workspace choice and actions in the scrolling panel.
    let problem = runtime::with(|rt| rt.problem.as_ref().map(|problem| problem.text()));
    let notice = runtime::with(|rt| {
        let status = rt.status;
        rt.error
            .clone()
            .filter(|text| !text.is_empty() && status != Status::Booting)
    });
    let guest = status == Status::SignedOut && problem.is_none() && notice.is_none();
    let can_create = runtime::granted("decisions.create");
    let can_edit =
        runtime::granted("decisions.update") && runtime::with(|rt| rt.selected.is_some());
    let memberships = runtime::memberships();
    let compact_error =
        status == Status::Error && problem.is_none() && subtitle.is_none() && narrow && !tiny;
    let beside_location = compact_error || guest && narrow && !tiny;
    // This boot never reached the server: there is no session to end and nothing to explain, and
    // the card must stay above the navigation row.
    let offline = compact_error && runtime::demo_available();
    let title = if offline {
        "Offline".to_string()
    } else if compact_error {
        "Can't sign in".to_string()
    } else {
        title
    };
    let horizontal = guest && !beside_location;
    let (background, border) = style::panel_colours(tokens);
    let panel = commands
        .spawn((
            PlatformRoot,
            TabGroup::new(2),
            GlobalZIndex(20),
            ScrollArea,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(if beside_location {
                    16.
                } else if narrow {
                    154.
                } else {
                    58.
                }),
                right: Val::Px(16.0),
                width: Val::Px(if beside_location {
                    116.
                } else if horizontal {
                    200.
                } else {
                    232.
                }),
                flex_direction: if horizontal {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                align_items: if horizontal {
                    AlignItems::Center
                } else {
                    AlignItems::Stretch
                },
                column_gap: Val::Px(8.),
                max_width: Val::Percent(88.0),
                max_height: Val::Vh(40.0),
                overflow: Overflow::scroll_y(),
                ..style::panel_node(tokens, if guest || compact_error { 6. } else { 9. })
            },
            background,
            border,
        ))
        .id();
    let mut heading_node = style::row_node(tokens);
    if horizontal {
        heading_node.width = Val::Auto;
        heading_node.flex_grow = 1.;
    }
    let heading = commands.spawn(heading_node).id();
    commands.entity(panel).add_child(heading);
    let dot = commands
        .spawn((
            Node {
                width: Val::Px(6.0),
                height: Val::Px(6.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(style::color(match status {
                Status::SignedIn => tokens.success,
                Status::Error => tokens.danger,
                _ => tokens.sunset,
            })),
        ))
        .id();
    commands.entity(heading).add_child(dot);
    let label = style::spawn_line(
        commands,
        heading,
        tokens,
        if beside_location {
            TextRole::Hint
        } else {
            TextRole::Body
        },
        title,
    );
    commands.entity(label).insert(Node {
        flex_grow: 1.0,
        min_width: Val::Px(0.0),
        ..default()
    });
    if let Some(subtitle) = subtitle {
        style::spawn_line(commands, panel, tokens, TextRole::Hint, subtitle);
    }

    if let Some(problem) = problem {
        style::spawn_line(commands, panel, tokens, TextRole::Hint, problem);
    }
    if let Some(notice) = notice.filter(|_| !offline) {
        style::spawn_line(commands, panel, tokens, TextRole::Hint, notice);
    }
    if status == Status::NoWorkspace {
        style::spawn_line(
            commands,
            panel,
            tokens,
            TextRole::Hint,
            "Your account is not a member of any workspace. Ask an administrator to add you, or sign out.",
        );
    }

    let mut button_row = style::row_node(tokens);
    button_row.flex_wrap = FlexWrap::Wrap;
    if horizontal {
        button_row.width = Val::Auto;
        button_row.flex_shrink = 0.;
    }
    let row = commands.spawn(button_row).id();
    commands.entity(panel).add_child(row);

    match status {
        Status::SignedOut | Status::Error => {
            let sign_in = button::spawn_button(
                commands,
                row,
                tokens,
                &ButtonSpec {
                    key: SIGN_IN.to_string(),
                    label: "Sign in".to_string(),
                    kind: ButtonKind::Primary,
                },
            );
            if narrow {
                commands
                    .entity(sign_in)
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.min_height = Val::Px(44.);
                        if beside_location {
                            n.flex_grow = 1.;
                        }
                    });
            }
            commands
                .entity(sign_in)
                .observe(|_: On<Activate>| runtime::sign_in());
            if status == Status::Error && !offline {
                spawn_sign_out(commands, row, tokens);
            }
        }
        Status::TenantRequired => {
            // One button per membership the server named; the rule re-checks the id, so the
            // click can only ever select a real row (#1546).
            let memberships = runtime::with(|rt| rt.memberships.clone());
            for membership in memberships {
                let label = if membership.name.is_empty() {
                    membership.slug.clone()
                } else {
                    membership.name.clone()
                };
                let key = format!("platform.tenant.{}", membership.slug);
                let id = membership.id.clone();
                let choose = button::spawn_button(
                    commands,
                    row,
                    tokens,
                    &ButtonSpec {
                        key,
                        label,
                        kind: ButtonKind::Primary,
                    },
                );
                commands
                    .entity(choose)
                    .observe(move |_: On<Activate>| runtime::choose_tenant(&id));
            }
        }
        Status::SignedIn => {
            if memberships.len() > 1 {
                // Workspace switcher (#4430): one button per membership, only when there is
                // more than one; the active one is marked and every click names a real id.
                for membership in &memberships {
                    let label = if membership.name.is_empty() {
                        membership.slug.clone()
                    } else {
                        membership.name.clone()
                    };
                    let current =
                        runtime::with(|rt| rt.tenant.as_deref() == Some(membership.id.as_str()));
                    let label = if current {
                        format!("{label} (current)")
                    } else {
                        label
                    };
                    let key = format!("platform.tenant.{}", membership.slug);
                    let id = membership.id.clone();
                    let choose = button::spawn_button(
                        commands,
                        row,
                        tokens,
                        &ButtonSpec {
                            key,
                            label,
                            kind: ButtonKind::Default,
                        },
                    );
                    commands
                        .entity(choose)
                        .observe(move |_: On<Activate>| runtime::choose_tenant(&id));
                }
            }
            if can_create {
                let create = button::spawn_button(
                    commands,
                    row,
                    tokens,
                    &ButtonSpec {
                        key: CREATE.to_string(),
                        label: "Create decision".to_string(),
                        kind: ButtonKind::Primary,
                    },
                );
                commands
                    .entity(create)
                    .observe(|_: On<Activate>| runtime::create_decision());
            }
            if can_edit {
                let edit = button::spawn_button(
                    commands,
                    row,
                    tokens,
                    &ButtonSpec {
                        key: EDIT.to_string(),
                        label: "Edit decision".to_string(),
                        kind: ButtonKind::Default,
                    },
                );
                commands
                    .entity(edit)
                    .observe(|_: On<Activate>| runtime::edit_decision());
            }
            spawn_sign_out(commands, row, tokens);
        }
        Status::NoWorkspace => {
            spawn_sign_out(commands, row, tokens);
        }
        Status::Booting => {}
    }
}

/// Sign out is offered in every authenticated state (and the error state, where a dev cookie
/// may still exist): the control ends both the local session and the IdP session.
fn spawn_sign_out(commands: &mut Commands, row: Entity, tokens: &Tokens) {
    let sign_out = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: SIGN_OUT.to_string(),
            label: "Sign out".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(sign_out)
        .observe(|_: On<Activate>| runtime::sign_out());
}
