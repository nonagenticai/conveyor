//! Location, navigation and contextual actions around the edges of the world view.
pub(crate) mod mission;

use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::Activate;

use crate::look::{CondensedFont, DisplayFont};
use crate::model::building::Building;
use crate::model::journal;
use crate::model::seating::SeatFamily;
use crate::model::simulation::{Press, Presses, WallClock};
use crate::platform::runtime;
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
pub(crate) struct InboxButton {
    narrow: bool,
}

#[derive(Component)]
pub(crate) struct ClockLine;

#[derive(Component)]
pub(crate) struct ConnectionLine;

#[derive(Component)]
pub(crate) struct RoleLine;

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
    mut last: Local<Option<(u32, bool, bool, usize, bool)>>,
) {
    let narrow = style::compact_viewport(&windows, &scale);
    let tiny = style::tiny_viewport(&windows, &scale);
    let layout = (
        active.level,
        narrow,
        tiny,
        runtime::manifest_len(),
        runtime::demo_available(),
    );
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
        (active.level, narrow, tiny),
        clock.seconds(),
    );
}

fn spawn(
    commands: &mut Commands,
    tokens: &Tokens,
    building: &Building,
    (level, narrow, tiny): (u32, bool, bool),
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

    // On phones, reserve the top right for the identity panel. Flow the
    // status and navigation rows below both cards so role actions can wrap.
    let header = if narrow {
        let header = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(16.),
                    left: px(16.),
                    right: px(16.),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6.),
                    ..default()
                },
            ))
            .id();
        commands.entity(root).add_child(header);
        header
    } else {
        root
    };
    // The objective card follows the location card, whatever height it takes.
    let corner = if narrow {
        header
    } else {
        let corner = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(16.),
                    left: px(16.),
                    max_width: percent(51.),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Start,
                    row_gap: px(8.),
                    ..default()
                },
            ))
            .id();
        commands.entity(root).add_child(corner);
        corner
    };
    let location = commands
        .spawn((
            HudRoot,
            Pickable::IGNORE,
            Node {
                margin: if narrow && !tiny {
                    UiRect::right(px(124.))
                } else {
                    default()
                },
                min_height: if tiny {
                    // The account card sits between this card and the controls.
                    px(104.)
                } else if narrow {
                    px(81.)
                } else {
                    Val::Auto
                },
                max_width: if narrow { Val::Auto } else { percent(100.) },
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    commands.entity(corner).add_child(location);
    style::spawn_accent_rule(commands, location, tokens);
    let plate = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                padding: UiRect::axes(Val::Px(if narrow { 9. } else { 14. }), Val::Px(8.0)),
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
            TextFont::from_font_size(if narrow { 21.0 } else { 30.0 }),
            TextColor(style::color(tokens.parchment)),
            DisplayFont,
        ));
    });
    label(
        commands,
        plate,
        format!("{code}  /  {name}"),
        if narrow { 13. } else { 15. },
        tokens.accent_secondary,
    )
    .insert(UiKey::new("hud.floor"));
    let status = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                padding: if narrow {
                    UiRect::horizontal(px(8.))
                } else {
                    default()
                },
                border_radius: BorderRadius::all(px(tokens.radius)),
                justify_content: if narrow {
                    JustifyContent::SpaceBetween
                } else {
                    default()
                },
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(2.0),
                ..default()
            },
        ))
        .id();
    if narrow {
        commands
            .entity(status)
            .insert(BackgroundColor(style::color(tokens.panel)));
        commands.entity(header).add_child(status);
        if tiny {
            // The account card needs this row's place. A smaller text size brings it back.
            commands
                .entity(status)
                .entry::<Node>()
                .and_modify(|mut node| node.display = Display::None);
        }
    } else {
        commands.entity(plate).add_child(status);
    }
    label(
        commands,
        status,
        journal::connection_label(&runtime::presence()),
        12.0,
        tokens.muted,
    )
    .insert((UiKey::new("hud.connection"), ConnectionLine));
    let journal_button = button::spawn_button(
        commands,
        status,
        tokens,
        &ButtonSpec {
            key: "hud.journal".into(),
            label: "Activity".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(journal_button).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>,
         mut panel: ResMut<super::journal::JournalPanelState>| {
            super::journal::toggle(&mut commands, &theme.tokens, &mut stack, &mut panel);
        },
    );
    commands
        .entity(journal_button)
        .entry::<Node>()
        .and_modify(|mut node| node.min_height = Val::Px(44.));
    if runtime::granted("messages.list") {
        let messages_button = button::spawn_button(
            commands,
            status,
            tokens,
            &ButtonSpec {
                key: "hud.messages".into(),
                label: "Messages".into(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(messages_button).observe(
            |_: On<Activate>,
             mut commands: Commands,
             theme: Res<Theme>,
             mut stack: ResMut<ModalStack>,
             mut panel: ResMut<super::messages::MessagesPanelState>| {
                super::messages::toggle(&mut commands, &theme.tokens, &mut stack, &mut panel);
            },
        );
        commands
            .entity(messages_button)
            .entry::<Node>()
            .and_modify(|mut node| node.min_height = Val::Px(44.));
    }
    let walls_button = button::spawn_button(
        commands,
        status,
        tokens,
        &ButtonSpec {
            key: "hud.walls".into(),
            label: "Walls".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(walls_button).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>,
         mut panel: ResMut<super::walls::WallsPanelState>| {
            super::walls::toggle(&mut commands, &theme.tokens, &mut stack, &mut panel);
        },
    );
    commands
        .entity(walls_button)
        .entry::<Node>()
        .and_modify(|mut node| node.min_height = Val::Px(44.));
    let role_text = match super::role::assumed_title() {
        Some(title) => format!("Role: {title}"),
        None => "Role: none".to_string(),
    };
    if runtime::demo_available() {
        super::showcase::launcher(commands, status, tokens, "hud.demo", "/");
    } else {
        label(commands, status, role_text, 12.0, tokens.accent_secondary)
            .insert((UiKey::new("hud.role"), RoleLine));
    }
    if runtime::granted("departments.list") || runtime::granted("positions.list") {
        let role_button = button::spawn_button(
            commands,
            status,
            tokens,
            &ButtonSpec {
                key: "hud.role.open".into(),
                label: "Role".into(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(role_button).observe(
            |_: On<Activate>,
             mut commands: Commands,
             theme: Res<Theme>,
             mut stack: ResMut<ModalStack>,
             mut panel: ResMut<super::role::RolePanelState>| {
                super::role::toggle(&mut commands, &theme.tokens, &mut stack, &mut panel);
            },
        );
        commands
            .entity(role_button)
            .entry::<Node>()
            .and_modify(|mut node| node.min_height = Val::Px(44.));
    }

    let controls = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                margin: UiRect::top(px(if tiny { 88. } else { 0. })),
                position_type: if narrow {
                    PositionType::Relative
                } else {
                    PositionType::Absolute
                },
                top: if narrow { Val::Auto } else { px(16.) },
                right: if narrow { Val::Auto } else { px(16.) },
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
    commands.entity(header).add_child(controls);

    let directory = button::spawn_button(
        commands,
        controls,
        tokens,
        &ButtonSpec {
            key: "hud.directory".into(),
            label: if narrow { "Directory" } else { "Directory  F3" }.into(),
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
            label: if narrow { "Inbox" } else { "Inbox  I" }.into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(inbox_button)
        .insert(InboxButton { narrow })
        .observe(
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
            label: if narrow { "Controls" } else { "Controls  H" }.into(),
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
        for action in [directory, inbox_button, search, settings] {
            commands
                .entity(action)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.min_height = Val::Px(44.);
                    node.flex_grow = 1.;
                    node.padding.left = Val::Px(8.);
                    node.padding.right = Val::Px(8.);
                });
        }
        // At the largest text the stick would cover the buttons. Tapping the floor still walks.
        if !tiny {
            crate::world::touch::spawn(commands, root, tokens);
        }
    }
    if runtime::demo_available() {
        mission::slot(commands, corner, narrow);
    }
    radar::spawn(commands, root, tokens, building, level, (narrow, tiny));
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

#[derive(Component)]
pub(crate) struct RouteCue;

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_prompt(
    mut commands: Commands,
    theme: Res<Theme>,
    prompt: Res<WorldPrompt>,
    selection: Res<crate::world::Selection>,
    capture: Res<KeyboardCapture>,
    stack: Res<ModalStack>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    walk: Res<crate::model::navigation::ClickWalk>,
    active: Res<ActiveFloor>,
    player: Query<&Transform, With<crate::world::Avatar>>,
    mut cue_lines: Query<&mut Text, With<RouteCue>>,
    mut existing: Query<(Entity, &mut Node), With<PromptHud>>,
    seats: Query<(&Node, &ComputedNode), (With<SeatFamily>, Without<PromptHud>)>,
    mut last: Local<Option<(String, String, bool)>>,
) {
    let visible = !capture.blocked && stack.top().is_none();
    let (hint, dialogue) = if visible {
        (
            if selection.room.is_none() {
                prompt.hint.as_str()
            } else {
                ""
            },
            prompt.dialogue.as_str(),
        )
    } else {
        ("", "")
    };
    let narrow = style::compact_viewport(&windows, &scale);
    let walking = hint.ends_with("Esc  Cancel");
    let cue = if walking {
        player
            .single()
            .ok()
            .and_then(|p| walk.directions(active.level, p.translation.xz()))
            .map(|route| route.cue(walk.guiding()))
    } else {
        None
    };
    // The seat control grows with the role name. Reserve its measured height
    // above the map, without tearing down the focused action as layout settles.
    let bottom = if !narrow && walking {
        80.
    } else if narrow {
        seats
            .iter()
            .filter_map(|(node, size)| {
                let Val::Px(offset) = node.bottom else {
                    return None;
                };
                Some(offset + size.size().y * size.inverse_scale_factor() + 6.)
            })
            .fold(239.0_f32, f32::max)
    } else {
        26.
    };
    if last
        .as_ref()
        .is_some_and(|(h, d, n)| h == hint && d == dialogue && *n == narrow)
        && !theme.is_changed()
        && cue_lines.is_empty() == cue.is_none()
    {
        // Keep Cancel mounted and focused as the distance counts down.
        if let (Some(next), Ok(mut line)) = (cue, cue_lines.single_mut())
            && line.0 != next
        {
            line.0 = next;
        }
        for (_, mut node) in &mut existing {
            if node.bottom != Val::Px(bottom) {
                node.bottom = Val::Px(bottom);
            }
        }
        return;
    }
    *last = Some((hint.to_owned(), dialogue.to_owned(), narrow));
    for (entity, _) in &existing {
        commands.entity(entity).despawn();
    }
    if hint.is_empty() && dialogue.is_empty() {
        return;
    }
    let tokens = &theme.tokens;
    let route = walking && !narrow;
    let overlay = commands
        .spawn((
            PromptHud,
            GlobalZIndex(12),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(bottom),
                width: Val::Percent(100.0),
                justify_content: if route {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::Center
                },
                padding: UiRect::right(Val::Px(if route { 16. } else { 0. })),
                ..default()
            },
        ))
        .id();
    let card = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                // Keep Cancel stationary when a countdown loses a digit.
                width: if walking {
                    px(if narrow { 292. } else { 350. })
                } else {
                    Val::Auto
                },
                max_width: if narrow {
                    Val::Percent(90.0)
                } else {
                    Val::Percent(62.0)
                },
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(if narrow { 4. } else { 7. }),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                padding: if narrow {
                    UiRect::axes(Val::Px(10.), Val::Px(7.))
                } else {
                    UiRect::axes(Val::Px(16.), Val::Px(11.))
                },
                border: UiRect::all(Val::Px(1.0)).with_left(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.wood_dark)),
            BorderColor {
                left: style::color(if dialogue.is_empty() {
                    tokens.accent
                } else {
                    tokens.accent_secondary
                }),
                ..BorderColor::all(style::color(tokens.panel_border))
            },
        ))
        .id();
    commands.entity(overlay).add_child(card);
    if let Some(next) = cue {
        label(
            &mut commands,
            card,
            next,
            if narrow { 16. } else { 18. },
            tokens.accent_secondary,
        )
        .insert((RouteCue, UiKey::new("hud.route.cue")));
    }
    // Keep the seat, task and actions visible. The optional round and job
    // details can share a row, leaving more of the speaker in view on phones.
    let mut details = None;
    for (index, line) in dialogue.lines().enumerate() {
        if index == 0
            && let Some((name, role)) = line.split_once(" · ")
        {
            let header = commands
                .spawn((
                    Pickable::IGNORE,
                    Node {
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(12.),
                        row_gap: Val::Px(2.),
                        ..default()
                    },
                ))
                .id();
            commands.entity(card).add_child(header);
            label(
                &mut commands,
                header,
                name,
                if narrow { 21. } else { 26. },
                tokens.parchment,
            )
            .remove::<CondensedFont>()
            .insert(DisplayFont);
            label(&mut commands, header, role, 16., tokens.accent_secondary);
            continue;
        }
        if index >= 3 && prompt.speaking.is_some() {
            let strip = *details.get_or_insert_with(|| {
                let entity = commands
                    .spawn((
                        Pickable::IGNORE,
                        Node {
                            flex_wrap: FlexWrap::Wrap,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12.),
                            row_gap: Val::Px(2.),
                            ..default()
                        },
                    ))
                    .id();
                commands.entity(card).add_child(entity);
                entity
            });
            let (detail, tint, key) = if let Some(job) = line.strip_prefix("Latest job   /   ") {
                let tint = match job.split("   /   ").next() {
                    Some("failed") => tokens.danger,
                    Some("waiting approval") => tokens.sunset,
                    Some("succeeded") => tokens.success,
                    _ => tokens.ink,
                };
                (format!("Job  /  {job}"), tint, "hud.prompt.job")
            } else {
                (line.to_owned(), tokens.accent_secondary, "hud.prompt.round")
            };
            label(
                &mut commands,
                strip,
                style::ascii(&detail),
                if narrow { 13. } else { 15. },
                tint,
            )
            .insert(UiKey::new(key));
            continue;
        }
        let role = match index {
            0 => TextRole::Subtitle,
            1 => TextRole::Body,
            _ => TextRole::Hint,
        };
        let line = line.strip_prefix("Assigned workstation · ").unwrap_or(line);
        let row = style::spawn_line(&mut commands, card, tokens, role, line);
        commands.entity(row).insert(Pickable::IGNORE);
    }
    let actions = commands
        .spawn((
            UiKey::new("hud.prompt"),
            Pickable::IGNORE,
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(if narrow { 5. } else { 8. }),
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
        if let Some((key @ ("E" | "F" | "Q" | "T" | "O" | "J" | "N" | "Esc"), text)) =
            action.split_once("  ")
        {
            let activate = button::spawn_button(
                &mut commands,
                group,
                tokens,
                &ButtonSpec {
                    key: format!("hud.prompt.{key}"),
                    label: if narrow {
                        match key {
                            "Q" => "Ask".into(),
                            "Esc" if text != "Cancel" => "Leave".into(),
                            "E" if prompt.speaking.is_some() => "Desk".into(),
                            "J" => "Activity".into(),
                            "N" => "Next".into(),
                            _ => text.to_owned(),
                        }
                    } else {
                        text.to_owned()
                    },
                    kind: if key == "E" {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Default
                    },
                },
            );
            if narrow {
                commands
                    .entity(activate)
                    .entry::<Node>()
                    .and_modify(|mut n| {
                        n.min_height = Val::Px(44.);
                        n.min_width = Val::Px(44.);
                        n.justify_content = JustifyContent::Center;
                        n.padding = UiRect::axes(Val::Px(8.), Val::Px(5.));
                    });
            } else {
                // Keep each keycap inside its button's hit area and tab stop.
                commands
                    .entity(activate)
                    .entry::<Node>()
                    .and_modify(|mut n| {
                        n.flex_direction = FlexDirection::RowReverse;
                        n.column_gap = Val::Px(7.);
                        n.padding = UiRect::axes(Val::Px(9.), Val::Px(6.));
                    });
                label(&mut commands, activate, key, 13., tokens.parchment).insert((
                    Node {
                        padding: UiRect::axes(Val::Px(6.), Val::Px(2.)),
                        border: UiRect::all(Val::Px(1.)),
                        border_radius: BorderRadius::all(Val::Px(4.)),
                        ..default()
                    },
                    BackgroundColor(style::color(tokens.wood_dark)),
                    BorderColor::all(style::color(tokens.field_border)),
                ));
            }
            if key == "E" {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut presses: ResMut<Presses>| {
                        presses.0.push_back(Press::Interact);
                    },
                );
            } else if key == "T" {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut prompt: ResMut<WorldPrompt>| prompt.tools = true,
                );
            } else if key == "O" {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut prompt: ResMut<WorldPrompt>| prompt.notebook = true,
                );
            } else if key == "J" {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut prompt: ResMut<WorldPrompt>| prompt.inspect_job = true,
                );
            } else if key == "N" {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut prompt: ResMut<WorldPrompt>| prompt.next_stop = true,
                );
            } else if key == "Q" || key == "Esc" {
                let ask = key == "Q";
                commands.entity(activate).observe(
                    move |_: On<Activate>, mut prompt: ResMut<WorldPrompt>, mut walk: ResMut<crate::model::navigation::ClickWalk>| {
                        if ask {
                            prompt.ask = true;
                        } else {
                            walk.cancel();
                            prompt.clear_dialogue();
                        }
                    },
                );
            } else {
                commands.entity(activate).observe(
                    |_: On<Activate>, mut lift: ResMut<super::lift_panel::LiftPanelState>| {
                        lift.requested = true;
                    },
                );
            }
        } else if let Some((key @ "Page Up / Down", text)) = action.split_once("  ") {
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
    buttons: Query<(&Children, &InboxButton)>,
    mut texts: Query<&mut Text>,
) {
    let count = inbox::pending_count() + inbox::unread_count();
    for (children, button) in &buttons {
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child) {
                let label = match (button.narrow, count) {
                    (true, 0) => "Inbox".into(),
                    (true, _) => format!("Inbox ({count})"),
                    (false, 0) => "Inbox  I".into(),
                    (false, _) => format!("Inbox ({count})  I"),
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

pub(crate) fn sync_connection(
    mut lines: Query<&mut Text, With<ConnectionLine>>,
    mut last: Local<String>,
) {
    let text = journal::connection_label(&runtime::presence());
    if *last != text {
        *last = text.clone();
        for mut line in &mut lines {
            line.0 = text.clone();
        }
    }
}

pub(crate) fn sync_role(
    mut lines: Query<&mut Text, With<RoleLine>>,
    mut last: Local<Option<String>>,
) {
    let text = super::role::assumed_title()
        .map(|title| format!("Role: {title}"))
        .unwrap_or_else(|| "Role: none".to_string());
    if last.as_deref() != Some(text.as_str()) {
        *last = Some(text.clone());
        for mut line in &mut lines {
            line.0 = text.clone();
        }
    }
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
