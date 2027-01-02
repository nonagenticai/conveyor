//! The guest's objective card and its completion banner. Both live inside the
//! HUD layout, so clean view, a floor change and sign-in clear them with it.
use bevy::input_focus::InputFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button as WidgetButton};

use super::label;
use crate::look::DisplayFont;
use crate::model::mission::{Card, Mission, Step};
use crate::model::navigation::ClickWalk;
use crate::model::seating::PlayerSeat;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::ModalStack;
use crate::ui::tokens::Tokens;
use crate::world::{ActiveFloor, Selection, WorldPrompt};

/// The card's place under the location card, or at the foot of the phone header.
#[derive(Component)]
pub(crate) struct MissionSlot {
    narrow: bool,
}

#[derive(Component)]
pub(crate) struct MissionBanner;

#[derive(Component)]
pub(crate) struct MissionDistance;

/// Below these heights the card would reach the map, the seat controls, a prompt or
/// the touch pads. In logical pixels, for the wide, the phone and the narrowest layout.
/// At 360 wide the card ends at 261. From the foot, the tallest seat offer takes 281 and a
/// prompt above it 82: 624. Under `WRAPS` the floor title and the status row take two lines
/// each: at 320 wide the card ends at 330, below it 298 and a plain prompt's 60 make 688.
const MIN_HEIGHT: [f32; 3] = [560., 630., 700.];
const WRAPS: f32 = 323.;

/// Whether the card shows. The floor trail follows it: arrows with no objective
/// on screen could be neither understood nor dismissed.
pub(crate) fn shows(
    seat: &PlayerSeat,
    prompt: &WorldPrompt,
    windows: &Query<&Window>,
    scale: &UiScale,
) -> bool {
    let narrow = style::compact_viewport(windows, scale);
    // The seated controls use the full height of the left edge. On a phone a
    // conversation needs the room between the header and the map.
    seat.walks()
        && !(narrow && prompt.speaking.is_some())
        && windows.single().is_ok_and(|window| {
            let size = window.size() / scale.0;
            size.y >= MIN_HEIGHT[usize::from(narrow) + usize::from(size.x < WRAPS)]
        })
}

pub(super) fn slot(commands: &mut Commands, parent: Entity, narrow: bool) {
    let slot = commands
        .spawn((
            MissionSlot { narrow },
            Pickable::IGNORE,
            Node {
                width: if narrow { percent(100.) } else { px(312.) },
                flex_direction: FlexDirection::Column,
                align_items: if narrow {
                    AlignItems::Stretch
                } else {
                    AlignItems::Start
                },
                ..default()
            },
        ))
        .id();
    commands.entity(parent).add_child(slot);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mission: Res<Mission>,
    seat: Res<PlayerSeat>,
    prompt: Res<WorldPrompt>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut focus: ResMut<InputFocus>,
    parents: Query<&ChildOf>,
    mut slots: Query<(Entity, Ref<MissionSlot>, &mut Node, &mut Visibility)>,
    layouts: Query<Entity, With<super::HudLayout>>,
    banners: Query<Entity, With<MissionBanner>>,
    mut lines: Query<&mut Text, With<MissionDistance>>,
    mut last: Local<Option<(Card, bool)>>,
) {
    let Ok((entity, slot, mut node, mut visibility)) = slots.single_mut() else {
        *last = None;
        return;
    };
    let shown = shows(&seat, &prompt, &windows, &scale);
    let (display, seen) = if shown {
        (Display::Flex, Visibility::Inherited)
    } else {
        (Display::None, Visibility::Hidden)
    };
    if node.display != display {
        node.display = display;
    }
    visibility.set_if_neq(seen);
    let card = mission.card();
    let walkable = mission.trail().is_some();
    let rebuild = *last != Some((card, walkable)) || slot.is_added() || theme.is_changed();
    // A hidden or replaced walk button must not retain keyboard focus.
    if (!shown || rebuild)
        && focus
            .get()
            .is_some_and(|held| parents.iter_ancestors(held).any(|above| above == entity))
    {
        focus.clear();
    }
    if !rebuild {
        // The countdown keeps the dismiss control mounted and focused.
        let distance = mission.distance();
        for mut line in &mut lines {
            if line.0 != distance {
                line.0.clone_from(&distance);
            }
        }
        return;
    }
    *last = Some((card, walkable));
    commands.entity(entity).despawn_children();
    for banner in &banners {
        commands.entity(banner).despawn();
    }
    let tokens = &theme.tokens;
    match card {
        Card::Objective { step, text } => {
            objective(
                &mut commands,
                entity,
                tokens,
                slot.narrow,
                step,
                text,
                &mission,
            );
        }
        Card::Resume | Card::Replay => {
            let text = if card == Card::Resume {
                "Resume mission"
            } else {
                "Replay mission"
            };
            control(&mut commands, entity, tokens, "hud.mission.resume", text).observe(
                |_: On<Activate>, mut mission: ResMut<Mission>| {
                    mission.resume();
                },
            );
        }
        Card::Banner => {
            if let Ok(layout) = layouts.single() {
                banner(&mut commands, layout, tokens, slot.narrow);
            }
        }
    }
    // The stable step code for the browser specs. It takes no space.
    commands.entity(entity).with_child((
        UiKey::new("hud.mission.state"),
        Text::new(card.code()),
        Node {
            display: Display::None,
            ..default()
        },
    ));
}

fn objective(
    commands: &mut Commands,
    slot: Entity,
    tokens: &Tokens,
    narrow: bool,
    step: Step,
    text: &str,
    mission: &Mission,
) {
    let card = commands
        .spawn((
            UiKey::new("hud.mission"),
            Pickable::IGNORE,
            Node {
                width: percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(8.),
                padding: UiRect::axes(px(if narrow { 9. } else { 14. }), px(6.)),
                border: UiRect::all(px(1.)).with_left(px(3.)),
                border_radius: BorderRadius::all(px(tokens.radius)),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor {
                left: style::color(tokens.sunset),
                ..BorderColor::all(style::color(tokens.panel_border))
            },
        ))
        .id();
    commands.entity(slot).add_child(card);
    let walkable = mission.trail().is_some();
    let lines = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.,
            flex_shrink: 1.,
            min_height: px(44.),
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(6.)),
            padding: UiRect::horizontal(px(5.)),
            row_gap: px(1.),
            ..default()
        })
        .id();
    if walkable {
        commands
            .entity(lines)
            .insert((
                WidgetButton,
                ButtonKind::Default,
                UiKey::new("hud.mission.walk"),
                TabIndex(0),
                BackgroundColor(style::color(tokens.button)),
                BorderColor::all(style::color(tokens.panel_border)),
            ))
            .observe(walk_to_objective);
    } else {
        commands.entity(lines).insert(Pickable::IGNORE);
    }
    commands.entity(card).add_child(lines);
    let heading = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                column_gap: px(8.),
                ..default()
            },
        ))
        .id();
    commands.entity(lines).add_child(heading);
    label(
        commands,
        heading,
        if walkable {
            "WALK THERE"
        } else {
            "DEMO MISSION"
        },
        12.,
        tokens.sunset,
    );
    label(
        commands,
        heading,
        format!("{} / {}", step.number(), Step::COUNT),
        12.,
        tokens.muted,
    )
    .insert(UiKey::new("hud.mission.step"));
    label(
        commands,
        heading,
        mission.distance(),
        12.,
        tokens.accent_secondary,
    )
    .insert((UiKey::new("hud.mission.distance"), MissionDistance));
    label(
        commands,
        lines,
        text,
        if narrow { 15. } else { 17. },
        tokens.parchment,
    )
    .insert(UiKey::new("hud.mission.objective"));
    control(commands, card, tokens, "hud.mission.dismiss", "Hide").observe(
        |_: On<Activate>, mut mission: ResMut<Mission>| {
            mission.dismiss();
        },
    );
}

/// A deliberate map-style walk. The normal movement controls can interrupt
/// it, and the player still opens the contract and chooses the lift floor.
#[allow(clippy::too_many_arguments)]
fn walk_to_objective(
    _: On<Activate>,
    mission: Res<Mission>,
    active: Res<ActiveFloor>,
    stack: Res<ModalStack>,
    seat: Res<PlayerSeat>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
    mut walk: ResMut<ClickWalk>,
) {
    if seat.walks()
        && stack.top().is_none()
        && let Some(target) = mission.walk_target(active.level)
    {
        selection.room = None;
        prompt.clear_dialogue();
        walk.request(active.level, target);
    }
}

fn control<'a>(
    commands: &'a mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: &str,
) -> EntityCommands<'a> {
    let button = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: key.into(),
            label: text.into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(button)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.min_height = px(44.);
            node.min_width = px(44.);
            node.flex_shrink = 0.;
        });
    commands.entity(button)
}

fn banner(commands: &mut Commands, layout: Entity, tokens: &Tokens, narrow: bool) {
    let overlay = commands
        .spawn((
            MissionBanner,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: percent(31.),
                width: percent(100.),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    commands.entity(layout).add_child(overlay);
    let plate = commands
        .spawn((
            UiKey::new("hud.mission.banner"),
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(2.),
                padding: UiRect::axes(px(if narrow { 20. } else { 44. }), px(12.)),
                border: UiRect::vertical(px(2.)),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor::all(style::color(tokens.sunset)),
        ))
        .id();
    commands.entity(overlay).add_child(plate);
    commands.entity(plate).with_child((
        Pickable::IGNORE,
        Text::new("MISSION PASSED"),
        TextFont::from_font_size(if narrow { 30. } else { 46. }),
        TextColor(style::color(tokens.sunset)),
        DisplayFont,
    ));
    label(
        commands,
        plate,
        "Contract 813 cleared in the local demo",
        if narrow { 14. } else { 17. },
        tokens.parchment,
    );
}
