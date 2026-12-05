//! The bridge panel (F-UI6): what the session is, what the manifest grants, the read model,
//! the route, the live stream and the last refusal — plus the buttons that drive the flows.
//!
//! It is built from the frozen UI API (`ui/render/widgets`) only, so the destinations part
//! gets the same widget set; every node is keyed, which is how `ui_json().nodes` gives the
//! e2e spec the real rectangle to click. The panel is deliberately not a destination screen:
//! P6 replaces it with the 49 destinations, and this panel becomes their status strip.

use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::Activate;

use crate::platform::runtime::{self, Status};
use crate::ui::render::Theme;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::panel::{self, PanelSpec};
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

/// Rebuilds the panel when the runtime changed.
pub fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    existing: Query<Entity, With<PlatformRoot>>,
    mut last: Local<u64>,
) {
    let revision = runtime::revision();
    if !existing.is_empty() && *last == revision && !theme.is_changed() {
        return;
    }
    *last = revision;
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    spawn(&mut commands, &theme.tokens);
}

fn spawn(commands: &mut Commands, tokens: &Tokens) {
    let root = commands
        .spawn((
            PlatformRoot,
            GlobalZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                // Below the game bar (the HUD is top-full-width) and clear of the aisle the
                // world specs click to focus the canvas (bottom-left).
                top: Val::Px(60.0),
                right: Val::Px(tokens.space[2]),
                width: Val::Px(276.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
        ))
        .id();

    let (status, title, subtitle) = runtime::with(|rt| {
        let title = match (&rt.principal, rt.status) {
            (_, Status::TenantRequired) => "Choose a tenant".to_string(),
            (Some((display, _)), _) if !display.is_empty() => display.clone(),
            _ => match rt.status {
                Status::Booting => "Connecting…".to_string(),
                Status::SignedOut => "Not signed in".to_string(),
                Status::TenantRequired => "Choose a tenant".to_string(),
                Status::SignedIn => "Signed in".to_string(),
                Status::Error => "Sign-in unavailable".to_string(),
            },
        };
        let subtitle = (!rt.tenant_slug.is_empty()).then(|| rt.tenant_slug.clone());
        (rt.status, title, subtitle)
    });

    let panel = panel::spawn_panel(
        commands,
        root,
        tokens,
        PanelSpec {
            eyebrow: None,
            title: Some(title),
            subtitle,
            header: None,
        },
    );

    if let Some(problem) = runtime::with(|rt| rt.problem.as_ref().map(|problem| problem.text())) {
        style::spawn_line(commands, panel, tokens, TextRole::Hint, problem);
    }

    let mut button_row = style::row_node(tokens);
    button_row.flex_wrap = FlexWrap::Wrap;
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
            commands
                .entity(sign_in)
                .observe(|_: On<Activate>| runtime::sign_in());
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
        Status::Booting => {}
    }
}
