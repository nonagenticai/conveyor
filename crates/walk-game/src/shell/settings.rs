//! Controls, display settings and secondary shell tools.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::render::{Theme, UiConfig};
use crate::ui::tokens::{Contrast, Tokens};
use crate::world::Boom;

use super::lab;

const KEY: &str = "controls";

#[derive(Component)]
pub(super) struct StatusLine;

pub(super) fn toggle(commands: &mut Commands, tokens: &Tokens, stack: &mut ModalStack) {
    if stack.is_open(KEY) {
        modal::close_modal(commands, stack, KEY);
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
            title: "Game controls".into(),
            width: 540.0,
        },
    );
    let body = commands
        .spawn((
            ScrollArea,
            Node {
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();
    commands.entity(dialog).add_child(body);

    let status = style::spawn_line(commands, body, tokens, TextRole::Hint, "");
    commands
        .entity(status)
        .insert((StatusLine, UiKey::new("controls.display")));
    let buttons = commands
        .spawn(Node {
            flex_shrink: 0.,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(6.0),
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(body).add_child(buttons);
    for (keys, action) in [
        ("WASD / Shift", "Walk / jog"),
        ("Drag / Left or Right", "Orbit the camera"),
        ("Hold Z / X", "Magnify / switch shoulder"),
        ("C / tap view", "Hide controls / bring them back"),
        ("E / Esc", "Interact / close or cancel"),
        ("M / F3 / I", "Building map / directory / inbox"),
        ("Ctrl or Cmd + Shift + P", "Command search"),
        ("F / Page Up or Down", "Lift stops / select a floor"),
        (
            "Q / T / O / J / N",
            "Ask / tools / notes / job activity / next stop",
        ),
        ("Directory > People", "Choose a colleague or plan a round"),
        (
            "Touch",
            "Slide to walk, rim to jog. Drag to look. Hold Lens to zoom. Tap Use to interact",
        ),
    ] {
        let row = commands
            .spawn((
                Node {
                    flex_shrink: 0.,
                    column_gap: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                    align_items: AlignItems::Center,
                    border: UiRect::left(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
                BorderColor::all(style::color(tokens.panel_border)),
            ))
            .id();
        let key = style::spawn_line(commands, row, tokens, TextRole::Label, keys);
        commands.entity(key).insert(Node {
            width: Val::Percent(40.0),
            flex_shrink: 0.0,
            ..default()
        });
        let value = style::spawn_line(commands, row, tokens, TextRole::Body, action);
        commands.entity(value).insert(Node {
            min_width: Val::Px(0.0),
            flex_grow: 1.0,
            ..default()
        });
        commands.entity(body).add_child(row);
    }

    let guide = style::spawn_line(commands, body, tokens, TextRole::Label, "Campus guide");
    commands.entity(guide).insert(UiKey::new("controls.guide"));
    for (topic, detail) in [
        (
            "Routes",
            "Nine floors join by the lift (F / Page Up or Down) and the stairs at each landing. M opens the map and its floor shortcut; Ctrl or Cmd + Shift + P searches rooms, people and commands.",
        ),
        (
            "Workstations",
            "Walk to a desk and press E to sit. The work sheet shows the station's role, scope and the actions its grant allows.",
        ),
        (
            "Roles",
            "Directory > People lists colleagues, roles and work packages; seated roles and conversation targets appear on the HUD.",
        ),
        (
            "Notices",
            "Third-party material: look assets (assets/look/manifest.json), the character model licence (assets/models/cesium_man.LICENSE.md) and the repository NOTICE file; fonts are SIL OFL 1.1.",
        ),
    ] {
        let row = commands
            .spawn((
                Node {
                    flex_shrink: 0.,
                    column_gap: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                    align_items: AlignItems::Center,
                    border: UiRect::left(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
                BorderColor::all(style::color(tokens.panel_border)),
            ))
            .id();
        let key = style::spawn_line(commands, row, tokens, TextRole::Label, topic);
        commands.entity(key).insert(Node {
            width: Val::Percent(40.0),
            flex_shrink: 0.0,
            ..default()
        });
        let value = style::spawn_line(commands, row, tokens, TextRole::Body, detail);
        commands.entity(value).insert(Node {
            min_width: Val::Px(0.0),
            flex_grow: 1.0,
            ..default()
        });
        commands.entity(body).add_child(row);
    }

    let mut add = |key: &str, label: &str| {
        button::spawn_button(
            commands,
            buttons,
            tokens,
            &ButtonSpec {
                key: key.into(),
                label: label.into(),
                kind: ButtonKind::Default,
            },
        )
    };
    let view = add("hud.view", "Camera  V");
    let reset = add("hud.reset", "Reset view  R");
    let contrast = add("hud.contrast", "Contrast  F4");
    let zoom_out = add("hud.zoom-out", "Zoom out  [");
    let zoom_in = add("hud.zoom-in", "Zoom in  ]");
    let clean = add("hud.clean", "Hide controls  C");
    let lab = add("hud.lab", "UI lab  F2");

    commands
        .entity(reset)
        .observe(|_: On<Activate>, mut boom: ResMut<Boom>| boom.reset_view());
    commands
        .entity(view)
        .observe(|_: On<Activate>, mut boom: ResMut<Boom>| {
            boom.first_person = !boom.first_person;
        });
    commands
        .entity(contrast)
        .observe(|_: On<Activate>, mut config: ResMut<UiConfig>| {
            config.contrast = config.contrast.toggled();
        });
    commands
        .entity(zoom_out)
        .observe(|_: On<Activate>, mut scale: ResMut<UiScale>| {
            scale.0 = (scale.0 - 0.1).clamp(0.7, 2.0);
        });
    commands
        .entity(zoom_in)
        .observe(|_: On<Activate>, mut scale: ResMut<UiScale>| {
            scale.0 = (scale.0 + 0.1).clamp(0.7, 2.0);
        });
    commands.entity(clean).observe(
        |_: On<Activate>,
         mut commands: Commands,
         mut stack: ResMut<ModalStack>,
         mut view: ResMut<crate::world::CleanView>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
            view.active = true;
        },
    );
    commands.entity(lab).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>,
         mut state: ResMut<lab::LabState>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
            super::toggle_lab(&mut commands, &theme.tokens, &mut stack, &mut state);
        },
    );

    let close = button::spawn_button(
        commands,
        dialog,
        tokens,
        &ButtonSpec {
            key: "controls.close".into(),
            label: "Back to walk  Esc".into(),
            kind: ButtonKind::Primary,
        },
    );
    for action in [view, reset, contrast, zoom_out, zoom_in, clean, lab, close] {
        commands
            .entity(action)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.min_height = Val::Px(44.);
            });
    }
    commands.entity(close).insert(AutoFocus).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
}

/// Static menu surfaces use the active contrast palette as soon as it changes.
pub(super) fn repaint(mut commands: Commands, theme: Res<Theme>, mut stack: ResMut<ModalStack>) {
    if theme.is_changed() && stack.top() == Some(KEY) {
        modal::close_modal(&mut commands, &mut stack, KEY);
        toggle(&mut commands, &theme.tokens, &mut stack);
    }
}

pub(super) fn sync(
    config: Res<UiConfig>,
    scale: Res<UiScale>,
    boom: Res<Boom>,
    mut lines: Query<&mut Text, With<StatusLine>>,
) {
    for mut line in &mut lines {
        let view = if boom.first_person {
            "First person"
        } else {
            "Third person"
        };
        let contrast = if config.contrast == Contrast::High {
            "High contrast"
        } else {
            "Standard contrast"
        };
        let text = format!("{view}  /  {contrast}  /  {:.0}% zoom", scale.0 * 100.0);
        if line.0 != text {
            line.0 = text;
        }
    }
}
