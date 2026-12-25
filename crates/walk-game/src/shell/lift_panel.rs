//! A floor selector for an open passenger lift, operated through the fixed input queue.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::Activate;

use crate::model::building::Building;
use crate::model::simulation::{Press, Presses};
use crate::model::traversal::Shaft;
use crate::ui::render::Theme;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;
use crate::world::travel::Travel;
use crate::world::{ActiveFloor, Avatar, BuildingData};

pub(crate) const KEY: &str = "lift-panel";

#[derive(Resource, Default)]
pub(crate) struct LiftPanelState {
    pub requested: bool,
    ride_to: Option<(u32, u32)>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    travel: Res<Travel>,
    avatar: Query<&Transform, With<Avatar>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut stack: ResMut<ModalStack>,
    mut panel: ResMut<LiftPanelState>,
    mut presses: ResMut<Presses>,
) {
    let requested = std::mem::take(&mut panel.requested);
    let choice = panel.ride_to.take();
    let car = avatar.single().ok().and_then(|avatar| {
        let position = avatar.translation;
        Shaft::ALL.into_iter().find(|shaft| {
            travel
                .lifts
                .get(*shaft)
                .can_select_floor(position.x, position.z)
        })
    });
    let Some(shaft) = car else {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    };
    // The modal has closed by this Update. The next fixed frame samples fresh keyboard
    // capture, then resolves the choice against the actual cabin, like every other lift press.
    if let Some((from, target)) = choice
        && from == active.level
    {
        presses.0.push_back(Press::RideTo(target));
    }
    if requested {
        if stack.is_open(KEY) {
            modal::close_modal(&mut commands, &mut stack, KEY);
        } else if stack.top().is_none() {
            let compact = style::compact_viewport(&windows, &scale);
            open(
                &mut commands,
                &theme.tokens,
                &mut stack,
                &building.0,
                active.level,
                travel.lifts.get(shaft).target,
                compact,
                shaft,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn open(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    building: &Building,
    current: u32,
    target: u32,
    compact: bool,
    shaft: Shaft,
) {
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: KEY,
            title: match shaft {
                Shaft::Main => "Passenger lift".to_string(),
                Shaft::Kata => "Kata tower lift".to_string(),
            },
            width: 580.0,
        },
    );
    style::spawn_line(commands, dialog, tokens, TextRole::Hint, "Choose a floor");
    let grid = commands
        .spawn(Node {
            display: Display::Grid,
            // Two columns keep every stop a reachable target on a narrow, zoomed viewport
            // (#3527 BGG.2); the dialog scrolls for the full nine-floor list.
            grid_template_columns: RepeatedGridTrack::flex(if compact { 2 } else { 3 }, 1.0),
            row_gap: Val::Px(tokens.space[1]),
            column_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(grid);
    let mut focus = None;
    for level in building
        .levels
        .iter()
        .filter(|level| shaft.serves(level.index))
    {
        let index = level.index;
        let here = index == current;
        let button = button::spawn_button(
            commands,
            grid,
            tokens,
            &ButtonSpec {
                key: format!("lift.stop.{}", level.code),
                label: if here {
                    format!("{} · Here", level.code)
                } else {
                    format!("{} · {}", level.code, level.title)
                },
                kind: if here || index != target {
                    ButtonKind::Default
                } else {
                    ButtonKind::Primary
                },
            },
        );
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| node.min_height = Val::Px(44.0));
        if here {
            commands.entity(button).insert(InteractionDisabled);
            continue;
        }
        if index == target || focus.is_none() {
            focus = Some(button);
        }
        commands.entity(button).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut panel: ResMut<LiftPanelState>| {
                if stack.top() == Some(KEY) {
                    panel.ride_to = Some((current, index));
                    modal::close_modal(&mut commands, &mut stack, KEY);
                }
            },
        );
    }
    if let Some(button) = focus {
        commands.entity(button).insert(AutoFocus);
    }
    let close = button::spawn_button(
        commands,
        dialog,
        tokens,
        &ButtonSpec {
            key: "lift.close".to_string(),
            label: "Close".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
}
