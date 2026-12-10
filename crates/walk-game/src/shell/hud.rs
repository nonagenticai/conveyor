//! The game bar (F-UI4): brand, floor identity and the shell's entrances.
//!
//! Rebuilt when the floor or the token set changes, so the bar always names the floor actually
//! drawn and is painted with the active contrast set. Its buttons are the pointer path to the
//! same surfaces the keys reach, and it is a tab group of its own, so Tab from the world lands
//! here first.

use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui::{
    BackgroundGradient, ColorStop, GlobalZIndex, Gradient, InterpolationColorSpace, LinearGradient,
};
use bevy::ui_widgets::Activate;

use crate::look::DisplayFont;
use crate::model::building::Building;
use crate::model::simulation::WallClock;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole, ascii};
use crate::ui::render::widgets::HudMarker;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::ModalStack;
use crate::ui::render::{Theme, UiConfig};
use crate::ui::tokens::Tokens;
use crate::world::{ActiveFloor, Boom, BuildingData, WorldPrompt};

use super::{directory, inbox, lab, map, palette};

/// The game bar's root (also what the status surface reads for the active panel colour).
#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub(crate) struct InboxButton;

/// The bar's own hint line.
pub(crate) const HINT: &str = "WASD  Walk    Shift  Jog    E  Interact    V  View";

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
            // A dusk gradient instead of the flat bar: near-black at the ends, the room's
            // pink glow through the middle. The 2 px pink rule stays as a border.
            // The gradient paints; the solid stays so the contrast toggle and `ui_json`'s
            // `hudBackground` keep a token colour to compare.
            BackgroundColor(style::color(tokens.wood_dark)),
            BackgroundGradient(vec![Gradient::Linear(LinearGradient {
                color_space: InterpolationColorSpace::Srgba,
                angle: LinearGradient::TO_RIGHT,
                stops: vec![
                    ColorStop::new(style::color(tokens.wood_dark), Val::Percent(0.0)),
                    ColorStop::new(Color::srgba(0.10, 0.03, 0.07, 0.96), Val::Percent(52.0)),
                    ColorStop::new(style::color(tokens.wood), Val::Percent(100.0)),
                ],
            })]),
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
            Text::new("Gemba Walk"),
            TextFont::from_font_size(18.0),
            TextColor(style::color(tokens.parchment)),
            TextLayout::default(),
            DisplayFont,
            TextShadow {
                offset: Vec2::new(0.0, 2.0),
                color: Color::srgba(0.0, 0.0, 0.0, 0.65),
            },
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

    // The floor's clock: the simulated time the floor has lived through, keyed `hud.clock` for
    // the bridge and updated in place by `sync_clock` — never rebuilt with the bar
    // (#2147 G1970.P4.2). The clock itself ticks in the fixed loop; this line only reads it.
    let clock_line = commands
        .spawn((
            ClockLine,
            UiKey::new(CLOCK_KEY),
            Text::new("Floor time 0s"),
            TextFont::from_font_size(tokens.font_body),
            TextColor(style::color(tokens.parchment)),
        ))
        .id();
    commands.entity(bar).add_child(clock_line);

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

    let map_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.map".into(),
            label: "Map (M)".into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(map_button)
        .observe(|_: On<Activate>, mut state: ResMut<map::MapState>| {
            state.requested = true;
        });

    let inbox_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.inbox".into(),
            label: "Inbox (I)".into(),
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

    let view_button = button::spawn_button(
        commands,
        bar,
        tokens,
        &ButtonSpec {
            key: "hud.view".to_string(),
            label: "View (V)".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands
        .entity(view_button)
        .observe(|_: On<Activate>, mut boom: ResMut<Boom>| {
            boom.first_person = !boom.first_person;
        });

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
}

#[derive(Component)]
pub(crate) struct PromptHud;

pub(crate) fn sync_prompt(
    mut commands: Commands,
    theme: Res<Theme>,
    prompt: Res<WorldPrompt>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    existing: Query<Entity, With<PromptHud>>,
    mut last: Local<String>,
) {
    let line = if capture.blocked {
        String::new()
    } else if !prompt.dialogue.is_empty() {
        format!("{}\n{}", prompt.dialogue, prompt.hint)
    } else if !prompt.hint.is_empty() {
        prompt.hint.clone()
    } else {
        HINT.to_string()
    };
    if *last == line && !theme.is_changed() {
        return;
    }
    *last = line.clone();
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    if line.is_empty() {
        return;
    }
    commands
        .spawn((
            PromptHud,
            GlobalZIndex(12),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(24.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Pickable::IGNORE,
                Node {
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(style::color(theme.tokens.wood_dark)),
                Text::new(ascii(&line)),
                TextFont::from_font_size(theme.tokens.font_body),
                TextColor(style::color(theme.tokens.parchment)),
                TextLayout::justify(Justify::Center),
            ));
        });
}

/// Shows pending requests and unread notifications in the HUD without rebuilding its focus
/// group.
pub(crate) fn sync_inbox_count(
    buttons: Query<&Children, With<InboxButton>>,
    mut texts: Query<&mut Text>,
) {
    let count = inbox::pending_count() + inbox::unread_count();
    for children in &buttons {
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child) {
                let label = if count == 0 {
                    "Inbox (I)".into()
                } else {
                    format!("Inbox ({count}) · I")
                };
                if text.0 != label {
                    text.0 = label;
                }
            }
        }
    }
}

/// The floor's clock line: the keyed `hud.clock` text, spawned with the bar and updated in
/// place by [`sync_clock`] (#2147 G1970.P4.2).
#[derive(Component)]
pub(crate) struct ClockLine;

/// The clock line's stable key — the bridge-visible name of the floor's time.
pub(crate) const CLOCK_KEY: &str = "hud.clock";

/// Writes the floor's wall-clock seconds into the keyed clock line, and only when the whole
/// second count changes: the line is spawned with the bar and lives for the app's life, the
/// way the hover tooltip does (#2147 G1970.P4.1). The clock itself ticks in the fixed loop
/// (`world::scene::tick_wall_clock`) — this system only reads it, so the line shows the time
/// the simulation has actually lived through, never a frame's wall time.
pub(crate) fn sync_clock(
    clock: Res<WallClock>,
    mut lines: Query<&mut Text, With<ClockLine>>,
    mut last: Local<u64>,
) {
    let seconds = clock.seconds();
    if seconds == *last {
        return;
    }
    *last = seconds;
    for mut text in &mut lines {
        text.0 = format!("Floor time {seconds}s");
    }
}
