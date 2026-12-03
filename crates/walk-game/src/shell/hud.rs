//! The game bar (F-UI4): brand, floor identity and the shell's entrances.
//!
//! Rebuilt when the floor or the token set changes, so the bar always names the floor actually
//! drawn and is painted with the active contrast set. Its buttons are the pointer path to the
//! same surfaces the keys reach, and it is a tab group of its own, so Tab from the world lands
//! here first.

use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::Activate;

use crate::model::building::Building;
use crate::ui::render::style::{self, TextRole, ascii};
use crate::ui::render::widgets::HudMarker;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::ModalStack;
use crate::ui::render::{Theme, UiConfig};
use crate::ui::tokens::Tokens;
use crate::world::{ActiveFloor, BuildingData};

use super::{directory, lab, palette};

/// The game bar's root (also what the status surface reads for the active panel colour).
#[derive(Component)]
pub struct HudRoot;

/// The bar's own hint line.
pub(crate) const HINT: &str = "Tab: focus - Up/Down: move - Enter: activate - F3 directory - Ctrl/Cmd+Shift+P palette - F2 UI lab";

/// Rebuilds the bar when the floor or the tokens changed.
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    existing: Query<Entity, With<HudRoot>>,
) {
    if !existing.is_empty() && !theme.is_changed() && !active.is_changed() {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    spawn(&mut commands, &theme.tokens, &building.0, active.level);
}

fn spawn(commands: &mut Commands, tokens: &Tokens, building: &Building, level: u32) {
    let root = commands
        .spawn((
            HudRoot,
            HudMarker,
            TabGroup::new(0),
            GlobalZIndex(10),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::bottom(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.wood_dark)),
            BorderColor::all(style::color(tokens.accent)),
        ))
        .id();
    let bar = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(tokens.space[1]),
            padding: UiRect::axes(Val::Px(tokens.space[3]), Val::Px(tokens.space[1])),
            ..default()
        })
        .id();
    commands.entity(root).add_child(bar);

    let brand = commands
        .spawn((
            Text::new(ascii("◆ Gemba Walk")),
            TextFont::from_font_size(tokens.font_subtitle),
            TextColor(style::color(tokens.parchment)),
            TextLayout::default(),
        ))
        .id();
    commands.entity(bar).add_child(brand);

    let identity = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let floor = building.level(level);
    let (code, title, name) = floor
        .map(|floor| {
            (
                floor.code.as_str(),
                floor.title.as_str(),
                floor.name.as_str(),
            )
        })
        .unwrap_or(("--", "Unknown floor", ""));
    style::spawn_line(
        commands,
        identity,
        tokens,
        TextRole::Eyebrow,
        format!("{code} · {title}"),
    );
    style::spawn_line(commands, identity, tokens, TextRole::Hint, name.to_string());
    commands.entity(bar).add_child(identity);

    let spacer = commands.spawn(style::spacer()).id();
    commands.entity(bar).add_child(spacer);

    let palette_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.palette".to_string(),
            label: "Palette (Ctrl+Shift+P)".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(palette_button).observe(
        |_activate: On<Activate>,
         mut commands: Commands,
         mut stack: ResMut<ModalStack>,
         mut state: ResMut<palette::PaletteState>,
         entries: Res<palette::PaletteEntries>,
         theme: Res<Theme>| {
            super::toggle_palette(
                &mut commands,
                &theme.tokens,
                &mut stack,
                &mut state,
                &entries.0,
            );
        },
    );

    let directory_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.directory".to_string(),
            label: "Directory (F3)".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(directory_button).observe(
        |_activate: On<Activate>,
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

    let lab_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.lab".to_string(),
            label: "UI lab (F2)".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(lab_button).observe(
        |_activate: On<Activate>,
         mut commands: Commands,
         mut stack: ResMut<ModalStack>,
         mut state: ResMut<lab::LabState>,
         theme: Res<Theme>| {
            super::toggle_lab(&mut commands, &theme.tokens, &mut stack, &mut state);
        },
    );

    let contrast_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.contrast".to_string(),
            label: "Contrast (F4)".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(contrast_button).observe(
        |_activate: On<Activate>, mut config: ResMut<UiConfig>| {
            config.contrast = config.contrast.toggled();
        },
    );

    let zoom_out = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.zoom-out".to_string(),
            label: "-".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands
        .entity(zoom_out)
        .observe(|_activate: On<Activate>, mut scale: ResMut<UiScale>| {
            scale.0 = (scale.0 - 0.1).clamp(0.7, 1.6);
        });
    let zoom_in = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.zoom-in".to_string(),
            label: "+".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands
        .entity(zoom_in)
        .observe(|_activate: On<Activate>, mut scale: ResMut<UiScale>| {
            scale.0 = (scale.0 + 0.1).clamp(0.7, 1.6);
        });

    let hint = commands
        .spawn((Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(tokens.space[3]), Val::Px(2.0)),
            ..default()
        },))
        .id();
    let hint_text = commands
        .spawn((
            Text::new(ascii(HINT)),
            TextFont::from_font_size(tokens.font_hint),
            TextColor(style::color(tokens.muted)),
            TextLayout::default(),
        ))
        .id();
    commands.entity(hint).add_child(hint_text);
    commands.entity(root).add_child(hint);
}
