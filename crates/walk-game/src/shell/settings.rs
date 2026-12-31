//! Controls, display settings and secondary shell tools.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::model::soundscape::{Channel, SoundSettings};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::render::{Theme, UiConfig};
use crate::ui::tokens::{Contrast, Tokens};
use crate::world::Boom;

use super::lab;

const KEY: &str = "controls";
const NOTICES_KEY: &str = "notices";

#[derive(Component)]
pub(super) struct StatusLine;

/// The printed level of one sound channel.
#[derive(Component)]
pub(super) struct LevelLine(Channel);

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
    spawn_levels(commands, body, tokens);
    for (keys, action) in [
        ("WASD / Shift", "Walk / jog"),
        ("Drag / Left or Right", "Orbit the camera"),
        ("Hold Z / X", "Magnify / switch shoulder"),
        ("C / tap view", "Hide controls / bring them back"),
        ("Pinch / wheel", "Adjust zoom with controls hidden"),
        ("E / Esc", "Interact / close or cancel"),
        ("U", "Mute / restore the sound"),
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
    let notices = add("controls.notices", "Notices");
    let clean = add("hud.clean", "Hide controls  C");
    let orbit = add("hud.orbit", "Film orbit  B");
    let lighting = add("hud.lighting", "Dusk / night  L");
    let rain = add("hud.rain", "Rain  Y");
    let lab = add("hud.lab", "UI lab  F2");
    let mute = add("sound.mute", "Mute  U");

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
    commands.entity(notices).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>| {
            if stack.top() == Some(KEY) {
                open_notices(&mut commands, &theme.tokens, &mut stack);
            }
        },
    );
    commands
        .entity(mute)
        .observe(|_: On<Activate>, mut sound: ResMut<SoundSettings>| {
            sound.muted = !sound.muted;
        });
    for (button, weather) in [(lighting, false), (rain, true)] {
        commands.entity(button).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut lighting: ResMut<crate::world::lighting::Lighting>| {
                modal::close_modal(&mut commands, &mut stack, KEY);
                if weather {
                    lighting.rain.toggle();
                } else {
                    lighting.night.toggle();
                }
            },
        );
    }
    for (action, orbiting) in [(clean, false), (orbit, true)] {
        commands.entity(action).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut view: ResMut<crate::world::CleanView>| {
                modal::close_modal(&mut commands, &mut stack, KEY);
                view.active = true;
                view.orbit = orbiting;
            },
        );
    }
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
    for action in [
        view, reset, contrast, zoom_out, zoom_in, notices, clean, orbit, lighting, rain, lab, mute,
        close,
    ] {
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

/// The four sound levels, each with its two step buttons.
fn spawn_levels(commands: &mut Commands, body: Entity, tokens: &Tokens) {
    let grid = commands
        .spawn(Node {
            flex_shrink: 0.,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(6.0),
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(body).add_child(grid);
    for channel in Channel::ALL {
        let group = commands
            .spawn(Node {
                min_width: Val::Px(220.),
                flex_grow: 1.,
                flex_basis: Val::Percent(45.),
                width: Val::Auto,
                ..style::row_node(tokens)
            })
            .id();
        commands.entity(grid).add_child(group);
        let mut nudge = |label: &str, slug: &str, up: bool| {
            let button = button::spawn_button(
                commands,
                group,
                tokens,
                &ButtonSpec {
                    key: format!("sound.{}.{slug}", channel.key()),
                    label: label.into(),
                    kind: ButtonKind::Default,
                },
            );
            commands
                .entity(button)
                .observe(move |_: On<Activate>, mut sound: ResMut<SoundSettings>| {
                    sound.nudge(channel, up);
                })
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.min_width = Val::Px(44.);
                    node.min_height = Val::Px(44.);
                });
        };
        nudge("-", "down", false);
        nudge("+", "up", true);
        let line = style::spawn_line(commands, group, tokens, TextRole::Label, "");
        commands.entity(line).insert((
            LevelLine(channel),
            UiKey::new(format!("sound.{}", channel.key())),
        ));
    }
}

/// Opens the nested notices modal over Controls (#3527 BGG.5). Each entry names its served
/// path and can open that file in the browser tab; closing returns to Controls.
fn open_notices(commands: &mut Commands, tokens: &Tokens, stack: &mut ModalStack) {
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: NOTICES_KEY,
            title: "Notices".into(),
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
    let intro = style::spawn_line(
        commands,
        body,
        tokens,
        TextRole::Hint,
        "Third-party material shipped with the game. The repository NOTICE and LICENSE files carry the full terms; fonts are SIL OFL 1.1.",
    );
    commands.entity(intro).insert(UiKey::new("notices.intro"));
    for (slug, name, path, detail) in [
        (
            "manifest",
            "Look assets",
            "assets/look/manifest.json",
            "Manifest of the look textures, fonts, sky and palm model; see assets/look/LICENSES.md.",
        ),
        (
            "cesium",
            "Character model licence",
            "assets/models/cesium_man.LICENSE.md",
            "CC0 character source terms, repacking notes and the face-rig controls.",
        ),
        (
            "demo",
            "Demo model licence",
            "assets/models/demo.LICENSE.md",
            "CC0 Innerscene and MakeHuman/MPFB source terms for the three demo models.",
        ),
        (
            "barlow",
            "Barlow fonts",
            "assets/look/fonts/OFL.txt",
            "Barlow Regular and Barlow Condensed SemiBold under SIL OFL 1.1.",
        ),
        (
            "dmserif",
            "DM Serif Display font",
            "assets/look/fonts/OFL-DMSerifDisplay.txt",
            "DM Serif Display under SIL OFL 1.1.",
        ),
    ] {
        let row = commands
            .spawn((
                Node {
                    flex_shrink: 0.,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.),
                    padding: UiRect::axes(Val::Px(9.), Val::Px(5.)),
                    border: UiRect::left(Val::Px(2.)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
                BorderColor::all(style::color(tokens.panel_border)),
            ))
            .id();
        style::spawn_line(commands, row, tokens, TextRole::Label, name);
        style::spawn_line(commands, row, tokens, TextRole::Body, detail);
        let open = button::spawn_button(
            commands,
            row,
            tokens,
            &ButtonSpec {
                key: format!("notices.open.{slug}"),
                label: format!("Open {path}"),
                kind: ButtonKind::Default,
            },
        );
        commands
            .entity(open)
            .entry::<Node>()
            .and_modify(|mut node| node.min_height = Val::Px(44.));
        commands.entity(open).observe(move |_: On<Activate>| {
            crate::platform::runtime::open_notice(path);
        });
        commands.entity(body).add_child(row);
    }
    let close = button::spawn_button(
        commands,
        dialog,
        tokens,
        &ButtonSpec {
            key: "notices.close".into(),
            label: "Back to controls  Esc".into(),
            kind: ButtonKind::Primary,
        },
    );
    commands
        .entity(close)
        .entry::<Node>()
        .and_modify(|mut node| node.min_height = Val::Px(44.));
    commands.entity(close).insert(AutoFocus).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, NOTICES_KEY);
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
    sound: Res<SoundSettings>,
    mut lines: Query<&mut Text, With<StatusLine>>,
    mut levels: Query<(&LevelLine, &mut Text), Without<StatusLine>>,
) {
    for (level, mut line) in &mut levels {
        let text = sound.describe(level.0);
        if line.0 != text {
            line.0 = text;
        }
    }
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
        let muted = if sound.muted { "  /  Muted" } else { "" };
        let text = format!(
            "{view}  /  {contrast}  /  {:.0}% zoom{muted}",
            scale.0 * 100.0
        );
        if line.0 != text {
            line.0 = text;
        }
    }
}
