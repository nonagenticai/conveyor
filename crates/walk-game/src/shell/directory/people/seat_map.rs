//! A north-up detail of the furnished bands. A marker previews a station;
//! only the corresponding chair action starts travel.
use super::{PAGE, Preview, Tab, action};
use crate::{
    building::Station,
    model::{
        building::Building,
        layout::{BAND_D, BAND_Z, map_floor},
        seating::Chair,
    },
    platform::runtime,
    ui::{
        render::{focus::UiKey, style, widgets::button::ButtonKind},
        tokens::{Rgba, Tokens},
    },
    world::{pulse::Pulse, station_seat},
};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, ScrollArea},
};

#[derive(Component)]
pub(super) struct Record(pub String);

/// The position holder is an assignment, not a location or presence signal.
pub(super) fn record(room: &str, pulse: &Pulse) -> String {
    let position = match station_seat(room) {
        Ok(position) => position,
        Err(reason) => return reason.to_owned(),
    };
    let mut parts = vec![position.title];
    if let Some(id) = position.holder_user_id.filter(|s| !s.is_empty()) {
        if runtime::session_key().is_some_and(|(_, user)| user == id) {
            parts.push("Holder · You".to_owned());
        } else {
            parts.push(format!(
                "Holder · {}",
                crate::model::messages::short_id(&id)
            ));
        }
    }
    if position.binding_id.is_some_and(|id| !id.is_empty()) {
        parts.push("Agent binding".into());
        if runtime::granted("runs.list")
            && let Some((_, run)) = pulse.job(room)
        {
            parts.push(format!(
                "Job {} · Attempt {}",
                run.status.replace('_', " "),
                run.attempt
            ));
        }
    }
    parts.join("   /   ")
}

pub(super) fn draw(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    building: &Building,
    floor: u32,
    stations: &[Station],
    selected: usize,
) {
    if stations.is_empty() {
        return;
    }
    let layout = map_floor(&building.rooms_on(floor));
    let mut bands = layout
        .bands
        .iter()
        .filter(|band| stations.iter().any(|s| s.zone == band.zone));
    let Some(first) = bands.next() else { return };
    let last = bands.next_back().unwrap_or(first);
    let extent = last.x + last.w - first.x;
    // Keep a minimum separation between adjacent touch targets. At high
    // interface zoom the plan can pan horizontally inside the modal.
    let mut width = 270_f32;
    let mut height = 94_f32;
    for (i, station) in stations.iter().enumerate() {
        let v = (station.z - BAND_Z) / BAND_D;
        height = height.max(24. / v.min(1. - v));
        for other in &stations[..i] {
            if station.zone == other.zone && station.z != other.z {
                height = height.max(48. * BAND_D / (station.z - other.z).abs());
            } else if station.x != other.x {
                width = width.max(48. * extent / (station.x - other.x).abs());
            }
        }
        let u = (station.x - first.x) / extent;
        width = width.max(24. / u.min(1. - u));
    }
    let frame = commands
        .spawn((
            UiKey::new("directory.seats.plan"),
            ScrollArea,
            Node {
                width: percent(100),
                height: px(height),
                flex_shrink: 0.,
                overflow: Overflow::scroll_x(),
                ..default()
            },
        ))
        .id();
    commands.entity(parent).add_child(frame);
    let plan = commands
        .spawn(Node {
            width: percent(100),
            min_width: px(width),
            height: percent(100),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(frame).add_child(plan);
    for band in &layout.bands {
        if band.x < first.x || band.x > last.x {
            continue;
        }
        let tint = building
            .zone(&band.zone)
            .and_then(|zone| Rgba::from_hex(&zone.colour))
            .unwrap_or(t.accent_secondary);
        let zone = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(100. * (band.x - first.x) / extent),
                    width: percent(100. * band.w / extent),
                    height: percent(100),
                    border: UiRect::top(px(3.)),
                    border_radius: BorderRadius::all(px(6.)),
                    ..default()
                },
                BorderColor::all(style::color(tint)),
                BackgroundColor(style::color(Rgba::with_alpha(tint.r, tint.g, tint.b, 0.12))),
            ))
            .id();
        commands.entity(plan).add_child(zone);
    }
    for (index, station) in stations.iter().enumerate() {
        let chosen = index == selected;
        let marker = action(
            commands,
            plan,
            t,
            &format!("seats.map.{}", station.room),
            &format!("{:02}", index + 1),
            if chosen {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        );
        commands
            .entity(marker)
            .insert(Node {
                position_type: PositionType::Absolute,
                left: percent(100. * (station.x - first.x) / extent),
                top: percent(100. * (station.z - BAND_Z) / BAND_D),
                width: px(44.),
                height: px(44.),
                margin: UiRect::left(px(-22.)).with_top(px(-22.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(if chosen { 2. } else { 1. })),
                border_radius: BorderRadius::all(px(6.)),
                ..default()
            })
            .observe(move |_: On<Activate>, mut previews: Query<&mut Preview>| {
                if let Ok(mut view) = previews.single_mut()
                    && view.tab == Tab::Seats
                    && view.floor == floor
                {
                    view.page = index / PAGE;
                    view.selected_seat = index;
                    view.shown = None;
                }
            });
        // The small chair backs show the real arrangement around each table.
        for &chair in Chair::choices(station.kind.code()) {
            let offset = chair.position(Vec2::ZERO);
            let back = commands
                .spawn((
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50. + offset.x * 28.),
                        top: percent(if offset.y < 0. { 10. } else { 90. }),
                        width: px(12.),
                        height: px(4.),
                        margin: UiRect::left(px(-6.)).with_top(px(-2.)),
                        border_radius: BorderRadius::all(px(2.)),
                        ..default()
                    },
                    BackgroundColor(style::color(if chosen {
                        t.ink
                    } else {
                        t.accent_secondary
                    })),
                ))
                .id();
            commands.entity(marker).add_child(back);
        }
    }
}
