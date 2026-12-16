//! Location, navigation and contextual actions around the edges of the world view.

use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::Activate;

use crate::look::{CondensedFont, DisplayFont};
use crate::model::building::Building;
use crate::model::simulation::{Press, Presses, WallClock};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::HudMarker;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::ModalStack;
use crate::ui::render::{KeyboardCapture, Theme};
use crate::ui::tokens::{Rgba, Tokens};
use crate::world::{ActiveFloor, BuildingData, WorldPrompt};

use super::{directory, inbox, palette, radar, settings};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub(crate) struct HudLayout;

#[derive(Component)]
pub(crate) struct InboxButton;

#[derive(Component)]
pub(crate) struct ClockLine;

pub(crate) const CLOCK_KEY: &str = "hud.clock";

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    clock: Res<WallClock>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    existing: Query<Entity, With<HudLayout>>,
    mut last: Local<Option<(u32, bool)>>,
) {
    let narrow = style::compact_viewport(&windows, &scale);
    let layout = (active.level, narrow);
    if *last == Some(layout) && !theme.is_changed() && !existing.is_empty() {
        return;
    }
    *last = Some(layout);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    spawn(
        &mut commands,
        &theme.tokens,
        &building.0,
        layout,
        clock.seconds(),
    );
}

fn spawn(
    commands: &mut Commands,
    tokens: &Tokens,
    building: &Building,
    (level, narrow): (u32, bool),
    seconds: u64,
) {
    let root = commands
        .spawn((
            HudLayout,
            HudMarker,
            TabGroup::new(0),
            GlobalZIndex(10),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .id();

    let location = commands
        .spawn((
            HudRoot,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(16.0),
                left: Val::Px(16.0),
                max_width: Val::Percent(if narrow { 90.0 } else { 51.0 }),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.wood_dark)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    commands.entity(root).add_child(location);
    style::spawn_accent_rule(commands, location, tokens);
    let plate = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                ..default()
            },
        ))
        .id();
    commands.entity(location).add_child(plate);

    let (code, title, name) = building
        .level(level)
        .map_or(("--", "Unknown floor", ""), |floor| {
            (
                floor.code.as_str(),
                floor.title.as_str(),
                floor.name.as_str(),
            )
        });
    let identity = commands
        .spawn((Pickable::IGNORE, style::row_node(tokens)))
        .id();
    commands.entity(plate).add_child(identity);
    label(commands, identity, "GEMBA WALK", 12.0, tokens.accent).insert(UiKey::new("hud.location"));
    label(commands, identity, clock_text(seconds), 12.0, tokens.muted)
        .insert((UiKey::new(CLOCK_KEY), ClockLine));
    commands.entity(plate).with_children(|parent| {
        parent.spawn((
            Pickable::IGNORE,
            Text::new(title),
            TextFont::from_font_size(if narrow { 25.0 } else { 35.0 }),
            TextColor(style::color(tokens.parchment)),
            DisplayFont,
        ));
    });
    label(
        commands,
        plate,
        format!("{code}  /  {name}"),
        13.0,
        tokens.accent_secondary,
    )
    .insert(UiKey::new("hud.floor"));

    let controls = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(if narrow { 110.0 } else { 16.0 }),
                left: if narrow { Val::Px(16.0) } else { Val::Auto },
                right: Val::Px(16.0),
                justify_content: if narrow {
                    JustifyContent::Start
                } else {
                    JustifyContent::End
                },
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(5.0),
                row_gap: Val::Px(4.0),
                ..default()
            },
        ))
        .id();
    commands.entity(root).add_child(controls);

    let directory = button::spawn_button(
        commands,
        controls,
        tokens,
        &ButtonSpec {
            key: "hud.directory".into(),
            label: "Directory  F3".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(directory).observe(
        |_: On<Activate>,
         mut commands: Commands,
         mut stack: ResMut<ModalStack>,
         mut state: ResMut<directory::DirectoryState>,
         theme: Res<Theme>,
         building: Res<BuildingData>,
         active: Res<ActiveFloor>| {
            super::toggle_directory(
                &mut commands,
                &theme.tokens,
                &mut stack,
                &mut state,
                &building.0,
                active.level,
            );
        },
    );
    let inbox_button = button::spawn_button(
        commands,
        controls,
        tokens,
        &ButtonSpec {
            key: "hud.inbox".into(),
            label: "Inbox  I".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(inbox_button).insert(InboxButton).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>,
         mut panel: ResMut<inbox::InboxPanel>| {
            inbox::toggle(&mut commands, &theme.tokens, &mut stack, &mut panel);
        },
    );
    let search = button::spawn_button(
        commands,
        controls,
        tokens,
        &ButtonSpec {
            key: "hud.palette".into(),
            label: "Search".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(search).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>,
         mut state: ResMut<palette::PaletteState>,
         entries: Res<palette::PaletteEntries>| {
            super::toggle_palette(
                &mut commands,
                &theme.tokens,
                &mut stack,
                &mut state,
                &entries.0,
            );
        },
    );
    let settings = button::spawn_button(
        commands,
        controls,
        tokens,
        &ButtonSpec {
            key: "hud.settings".into(),
            label: "Controls  H".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(settings).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>| {
            settings::toggle(&mut commands, &theme.tokens, &mut stack);
        },
    );
    if narrow {
        crate::world::touch::spawn(commands, root, tokens);
    }
    radar::spawn(commands, root, tokens, building, level, narrow);
}

fn label<'a>(
    commands: &'a mut Commands,
    parent: Entity,
    text: impl Into<String>,
    size: f32,
    color: Rgba,
) -> EntityCommands<'a> {
    let entity = commands
        .spawn((
            Pickable::IGNORE,
            Text::new(text),
            TextFont::from_font_size(size),
            TextColor(style::color(color)),
            CondensedFont,
        ))
        .id();
    commands.entity(parent).add_child(entity);
    commands.entity(entity)
}

#[derive(Component)]
pub(crate) struct PromptHud;

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_prompt(
    mut commands: Commands,
    theme: Res<Theme>,
    prompt: Res<WorldPrompt>,
    capture: Res<KeyboardCapture>,
    stack: Res<ModalStack>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    existing: Query<Entity, With<PromptHud>>,
    mut last: Local<Option<(String, String, bool)>>,
) {
    let visible = !capture.blocked && stack.top().is_none();
    let (hint, dialogue) = if visible {
        (prompt.hint.as_str(), prompt.dialogue.as_str())
    } else {
        ("", "")
    };
    let narrow = style::compact_viewport(&windows, &scale);
    if last
        .as_ref()
        .is_some_and(|(h, d, n)| h == hint && d == dialogue && *n == narrow)
        && !theme.is_changed()
    {
        return;
    }
    *last = Some((hint.to_owned(), dialogue.to_owned(), narrow));
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    if hint.is_empty() && dialogue.is_empty() {
        return;
    }
    let tokens = &theme.tokens;
    let overlay = commands
        .spawn((
            PromptHud,
            GlobalZIndex(12),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(if narrow { 173.0 } else { 26.0 }),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    let card = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                max_width: if narrow {
                    Val::Percent(90.0)
                } else {
                    Val::Percent(62.0)
                },
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                border: UiRect::all(Val::Px(1.0)).with_left(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.wood_dark)),
            BorderColor {
                left: style::color(tokens.accent),
                ..BorderColor::all(style::color(tokens.panel_border))
            },
        ))
        .id();
    commands.entity(overlay).add_child(card);
    for (index, line) in dialogue.lines().enumerate() {
        let role = if index == 0 {
            TextRole::Title
        } else {
            TextRole::Body
        };
        let row = style::spawn_line(&mut commands, card, tokens, role, line);
        commands.entity(row).insert(Pickable::IGNORE);
    }
    let actions = commands
        .spawn((
            UiKey::new("hud.prompt"),
            Pickable::IGNORE,
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(12.0),
                row_gap: Val::Px(5.0),
                ..default()
            },
        ))
        .id();
    commands.entity(card).add_child(actions);
    for action in hint.split("    ").filter(|action| !action.is_empty()) {
        let group = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .id();
        commands.entity(actions).add_child(group);
        if let Some((key @ ("E" | "F"), text)) = action.split_once("  ") {
            let activate = button::spawn_button(
                &mut commands,
                group,
                tokens,
                &ButtonSpec {
                    key: format!("hud.prompt.{key}"),
                    label: format!("{key}  /  {text}"),
                    kind: if key == "E" {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Default
                    },
                },
            );
            if key == "E" {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut presses: ResMut<Presses>| {
                        presses.0.push_back(Press::Interact);
                    },
                );
            } else {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut lift: ResMut<super::lift_panel::LiftPanelState>| {
                        lift.requested = true;
                    },
                );
            }
        } else if let Some((key @ ("Q" | "Esc" | "Page Up / Down"), text)) = action.split_once("  ")
        {
            let badge = label(&mut commands, group, key, 13.0, tokens.wood_dark).id();
            commands.entity(badge).insert((
                Node {
                    padding: UiRect::axes(Val::Px(5.0), Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.accent_secondary)),
            ));
            label(&mut commands, group, text, 16.0, tokens.ink);
        } else {
            label(&mut commands, group, style::ascii(action), 16.0, tokens.ink);
        }
    }
}

pub(crate) fn sync_inbox_count(
    buttons: Query<&Children, With<InboxButton>>,
    mut texts: Query<&mut Text>,
) {
    let count = inbox::pending_count() + inbox::unread_count();
    for children in &buttons {
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child) {
                let label = if count == 0 {
                    "Inbox  I".into()
                } else {
                    format!("Inbox ({count})  I")
                };
                if text.0 != label {
                    text.0 = label;
                }
            }
        }
    }
}

fn clock_text(seconds: u64) -> String {
    format!("Floor time {seconds}s")
}

pub(crate) fn sync_clock(
    clock: Res<WallClock>,
    mut lines: Query<&mut Text, With<ClockLine>>,
    mut last: Local<u64>,
) {
    let seconds = clock.seconds();
    if seconds != *last {
        *last = seconds;
        for mut text in &mut lines {
            text.0 = clock_text(seconds);
        }
    }
}
