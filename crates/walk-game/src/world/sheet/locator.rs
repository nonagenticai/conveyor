//! An inset north-up plan on each workstation sheet. Use the same authored
//! positions as travel, including seats on floors other than the current one.
use super::*;
use crate::{
    building::FloorPlan,
    model::{
        layout::{SLAB_D, SLAB_W, SLAB_X, SLAB_Z},
        seating::{Chair, PlayerSeat, SeatDestination},
    },
    ui::tokens::Tokens,
};

pub(super) fn heading(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    plan: &FloorPlan,
    room: &Room,
    building: &Building,
) {
    let row = commands
        .spawn(Node {
            flex_shrink: 0.,
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(row);
    let plan_view = commands
        .spawn((
            Node {
                width: px(88.),
                height: px(59.),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(5.)),
                ..default()
            },
            BackgroundColor(style::color(t.field)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(plan_view);
    let mut mark = |left: f32, top: f32, w: f32, h: f32, color: Color| {
        let marker = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(left),
                    top: px(top),
                    width: px(w),
                    height: px(h),
                    border_radius: BorderRadius::all(px(1.)),
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(plan_view).add_child(marker);
    };
    mark(3., 55., 82., 1., style::color(t.accent_secondary));
    for station in &plan.stations {
        let selected = station.room == room.id;
        let x = 4. + (station.x - SLAB_X) * 80. / SLAB_W;
        let y = 4. + (station.z - SLAB_Z) * 51. / SLAB_D;
        let (w, h) = station.kind.footprint();
        let ink = if selected { t.accent } else { t.muted };
        if selected {
            mark(x - 1., y - 6., 2., 12., style::color(t.accent));
            mark(x - 6., y - 1., 12., 2., style::color(t.accent));
        }
        mark(
            x - w * 1.35,
            y - h * 1.5,
            w * 2.7,
            h * 3.,
            style::color(ink),
        );
    }
    let copy = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2.),
            flex_grow: 1.,
            min_width: px(0.),
            ..default()
        })
        .id();
    commands.entity(row).add_child(copy);
    let zone = building
        .zone(&room.zone)
        .map_or(room.zone.as_str(), |z| z.label.as_str());
    let ribbon = style::spawn_line(
        commands,
        copy,
        t,
        TextRole::Eyebrow,
        format!(
            "{}  /  {}  /  {}",
            plan.code,
            room.kind.to_uppercase(),
            zone
        ),
    );
    commands
        .entity(ribbon)
        .insert(UiKey::new("world.sheet.location"));
    let title = style::spawn_line(commands, copy, t, TextRole::Title, &room.label);
    commands
        .entity(title)
        .remove::<crate::look::CondensedFont>()
        .insert(crate::look::DisplayFont);
}

pub(super) fn chairs(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    plan: &FloorPlan,
    room: &Room,
) {
    if room.role.trim().is_empty() {
        return;
    }
    let choices = Chair::choices(&room.kind);
    let Some(station) = plan
        .stations
        .iter()
        .find(|s| s.room == room.id && !choices.is_empty())
    else {
        return;
    };
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            row_gap: px(4.),
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(row);
    for &chair in choices {
        let (key, label) = match chair {
            Chair::Desk => ("desk", "Walk to this seat"),
            Chair::Left => ("left", "Sit left"),
            Chair::Right => ("right", "Sit right"),
            Chair::Rear => ("rear", "Sit rear"),
        };
        let destination = SeatDestination {
            floor: room.level,
            room: room.id.clone(),
            station: Vec2::new(station.x, station.z),
            chair,
        };
        let code = plan.code.clone();
        let name = format!("{} chair", room.label);
        let action = button::spawn_button(
            commands,
            row,
            t,
            &ButtonSpec {
                key: format!("world.sheet.sit.{key}"),
                label: label.into(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(action).entry::<Node>().and_modify(|mut n| {
            n.min_height = px(44.);
            n.flex_grow = 1.;
        });
        commands.entity(action).observe(
            move |_: On<Activate>,
                  mut selection: ResMut<Selection>,
                  mut walk: ResMut<ClickWalk>,
                  mut prompt: ResMut<WorldPrompt>,
                  seat: Res<PlayerSeat>,
                  travel: Res<crate::world::travel::Travel>,
                  stack: Res<ModalStack>| {
                if seat.walks()
                    && stack.top().is_none()
                    && travel.stairs.is_none()
                    && !travel.lifts.locks_movement()
                    && selection.room.as_ref() == Some(&destination.room)
                {
                    selection.room = None;
                    prompt.clear_dialogue();
                    walk.guide_to_seat(destination.clone(), &name, &code);
                }
            },
        );
    }
}
