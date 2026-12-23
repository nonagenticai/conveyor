//! Mark the same colleague or device that E / Use will select. A centre dot
//! remains while exploring, and the ring follows the target during approach.
use super::{Boom, Selection, WorldPrompt};
use crate::building::scene::{FigureMarker, WorkstationDevice};
use crate::ui::render::{KeyboardCapture, focus::UiKey};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Reticle;

pub(super) fn update(
    mut commands: Commands,
    scale: Res<UiScale>,
    (boom, prompt, selection, capture, clean): (
        Res<Boom>,
        Res<WorldPrompt>,
        Res<Selection>,
        Res<KeyboardCapture>,
        Res<super::CleanView>,
    ),
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    people: Query<&GlobalTransform, With<FigureMarker>>,
    devices: Query<(&GlobalTransform, &WorkstationDevice)>,
    mut cue: Query<(Entity, &mut Node, &mut BackgroundColor), With<Reticle>>,
) {
    if clean.active
        || !boom.first_person
        || capture.blocked
        || selection.room.is_some()
        || prompt.speaking.is_some()
    {
        for (entity, ..) in &cue {
            commands.entity(entity).despawn();
        }
        return;
    }
    let Ok((camera, view)) = camera.single() else {
        return;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    let aim = prompt
        .nearby
        .and_then(|id| people.get(id).ok())
        .map(|person| person.translation() + Vec3::Y * 1.25)
        .or_else(|| {
            let room = prompt.station_target.as_deref()?;
            devices
                .iter()
                .find(|(_, d)| d.room == room)
                .map(|(transform, d)| transform.transform_point(d.probe))
        });
    let target = aim
        .and_then(|p| camera.world_to_viewport(view, p).ok())
        .filter(|p| p.min_element() > 8. && p.x < size.x - 8. && p.y < size.y - 8.);
    let point = target.unwrap_or(size * 0.5) / scale.0;
    let radius = if target.is_some() { 7. } else { 3. };
    let fill = BackgroundColor(if target.is_some() {
        Color::srgba(0.10, 0.93, 0.83, 0.42)
    } else {
        Color::srgba(1., 1., 1., 0.78)
    });
    let node = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(point.x - radius),
        top: Val::Px(point.y - radius),
        width: Val::Px(radius * 2.),
        height: Val::Px(radius * 2.),
        border_radius: BorderRadius::all(Val::Percent(50.)),
        border: UiRect::all(Val::Px(1.)),
        ..default()
    };
    if let Ok((_, mut current, mut color)) = cue.single_mut() {
        current.set_if_neq(node);
        color.set_if_neq(fill);
    } else {
        commands.spawn((
            Reticle,
            UiKey::new("world.reticle"),
            Pickable::IGNORE,
            GlobalZIndex(7),
            node,
            fill,
            BorderColor::all(Color::srgb(0.08, 0.13, 0.18)),
        ));
    }
}
