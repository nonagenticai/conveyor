//! The read-only status surface the e2e world spec reads (`window.__walkGame`).
//!
//! It serialises the frame's facts — the floor, the loaded floor roots, the avatar and camera
//! positions, the selection, whether the sheet is open — plus each active-floor desk's viewport
//! position, which the spec clicks. Nothing here reads input or changes game state.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::Serialize;

use crate::bridge;
use crate::building::scene::{FigureMarker, WorkstationDevice};

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, LookStats, RoomId, Selection, WorldPrompt,
    character::CharacterWalk, input::Motion, sheet::SheetRoot, travel::Travel,
};

/// What the look setup actually built: the browser spec asserts these rather than prose.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Look {
    twilight: f32,
    rain: f32,
    textured: usize,
    images: usize,
    lights: usize,
    shadow_lights: usize,
    bloom: bool,
    /// Whether the camera carries the sky's environment light (image-based lighting).
    environment: bool,
    /// Materials carrying a normal map.
    normal_mapped: usize,
    /// The camera's exposure in EV100.
    exposure: Option<f32>,
    tonemapping: &'static str,
    colliders: usize,
    /// Whether the rigged character asset is loaded (LOOK-2).
    character: bool,
    /// Whether the avatar is walking this frame (the walk clip is playing).
    walking: bool,
    /// Whether the animation graph has been built (the clip asset loaded).
    graph: bool,
    /// Animation players in the scene (one per animated root: the avatar and each figure).
    players: usize,
    /// Animation targets in the scene (the skinned nodes the clips drive).
    targets: usize,
    /// Targets wired to a player that exists — the link `animate_targets` needs.
    wired: usize,
    /// How far the longest-running animation player has advanced, in seconds.
    elapsed: f32,
    /// Whether the whole glb asset loaded.
    gltf: bool,
    /// Whether the clip asset loaded.
    clip: bool,
    /// "hdri" once the real environment cube is adopted, else "generated".
    sky_source: &'static str,
    /// "hdri" once the real sunset plate is adopted, else "generated".
    backdrop: &'static str,
    /// Real surface maps in use (three per adopted set).
    asset_textures: usize,
    /// How many of the three look fonts are in use.
    fonts: usize,
    /// Palm scenes placed in the building's exterior.
    palms: usize,
    /// Whether the palm glTF parsed.
    palm_model: bool,
    /// Palm meshes re-dressed under the roots.
    palms_dressed: usize,
    /// The first palm root's world position.
    palm_position: [f32; 3],
    /// Whether the neon dressing is on the active floor.
    neon: bool,
    /// The warm exterior fog.
    fog: bool,
    /// The vignette.
    vignette: bool,
    /// The chromatic aberration.
    chromatic_aberration: bool,
    /// The lens distortion.
    lens_distortion: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot<'a> {
    floor: u32,
    floor_code: &'a str,
    floor_title: &'a str,
    floor_name: &'a str,
    levels: u32,
    rooms_on_floor: usize,
    /// The active storey's slab height in world coordinates: the camera's box and the floor's
    /// content are relative to it.
    floor_base: f32,
    loaded_levels: Vec<u32>,
    avatar: [f32; 2],
    avatar_y: f32,
    speed: f32,
    on_stairs: bool,
    lift_phase: &'static str,
    lift_target: u32,
    kata_lift_phase: &'static str,
    kata_lift_target: u32,
    first_person: bool,
    prompt: &'a str,
    dialogue: &'a str,
    speaking_room: Option<&'a str>,
    greeting_room: Option<&'a str>,
    colleagues: BTreeMap<&'a str, [f32; 2]>,
    devices: BTreeMap<&'a str, [f32; 2]>,
    camera: [f32; 3],
    vertical_fov: f32,
    /// The boom's orbit angle: the direction WASD's forward points.
    yaw: f32,
    selected: Option<&'a str>,
    sheet_open: bool,
    look: Look,
    frame: u64,
}

/// Station picking subjects are axis-aligned cubes in the rendered floor.
fn station_hit(ray: Ray3d, centre: Vec3, half: Vec3) -> Option<f32> {
    let mut near = 0.0_f32;
    let mut far = f32::INFINITY;
    for axis in 0..3 {
        let origin = ray.origin[axis] - centre[axis];
        let direction = ray.direction[axis];
        if direction.abs() < 1e-5 {
            if origin.abs() > half[axis] {
                return None;
            }
            continue;
        }
        let a = (-half[axis] - origin) / direction;
        let b = (half[axis] - origin) / direction;
        near = near.max(a.min(b));
        far = far.min(a.max(b));
        if near > far {
            return None;
        }
    }
    Some(near)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn publish(
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    selection: Res<Selection>,
    boom: Res<Boom>,
    (look, lighting): (Res<LookStats>, Res<super::lighting::Lighting>),
    walk: Res<CharacterWalk>,
    motion: Res<Motion>,
    travel: Res<Travel>,
    prompt: Res<WorldPrompt>,
    status: Res<super::character::CharacterStatus>,
    avatar: Query<&GlobalTransform, With<Avatar>>,
    roots: Query<&FloorRoot>,
    sheet: Query<(), With<SheetRoot>>,
    camera: Query<(&Camera, &GlobalTransform, &Projection), With<Camera3d>>,
    (rooms, figures, devices): (
        Query<(&RoomId, &GlobalTransform, &ChildOf)>,
        Query<(
            &FigureMarker,
            &GlobalTransform,
            &crate::model::routine::FloorRoutine,
        )>,
        Query<(&WorkstationDevice, &GlobalTransform, &ChildOf)>,
    ),
    mut frame: Local<u64>,
) {
    *frame = frame.wrapping_add(1);
    let Some(floor) = building.0.level(active.level) else {
        return;
    };
    let Ok((camera, camera_transform, projection)) = camera.single() else {
        return;
    };
    let avatar = avatar.single().ok();

    let mut screens: BTreeMap<String, [f32; 2]> = BTreeMap::new();
    let stations: Vec<_> = rooms
        .iter()
        .filter(|(_, _, parent)| {
            roots
                .get(parent.parent())
                .is_ok_and(|root| root.level == active.level)
        })
        .map(|(id, transform, _)| {
            let (scale, _, centre) = transform.to_scale_rotation_translation();
            (id, centre, scale.abs() / 2.0)
        })
        .collect();
    for &(id, centre, half) in &stations {
        for offset in [
            Vec3::ZERO,
            Vec3::new(0.0, half.y * 0.95, 0.0),
            Vec3::new(-half.x * 0.7, half.y * 0.8, 0.0),
            Vec3::new(half.x * 0.7, half.y * 0.8, 0.0),
        ] {
            let Ok(point) = camera.world_to_viewport(camera_transform, centre + offset) else {
                continue;
            };
            let Ok(ray) = camera.viewport_to_world(camera_transform, point) else {
                continue;
            };
            let front = stations
                .iter()
                .filter_map(|(id, centre, half)| {
                    station_hit(ray, *centre, *half).map(|contact| (*id, contact))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if front.is_some_and(|(front, _)| front.0 == id.0) {
                screens.insert(id.0.clone(), [point.x, point.y]);
                break;
            }
        }
    }

    let project = |transform: &GlobalTransform, local_position: Vec3| {
        camera
            .world_to_viewport(camera_transform, transform.transform_point(local_position))
            .ok()
            .map(|point| point.to_array())
    };
    let colleagues = figures
        .iter()
        .filter(|(figure, _, _)| figure.level == active.level)
        .filter_map(|(figure, transform, _)| {
            project(transform, Vec3::new(0.0, 1.2, 0.0)).map(|point| (figure.room.as_str(), point))
        })
        .collect();
    let devices = devices
        .iter()
        .filter(|(_, _, parent)| {
            roots
                .get(parent.parent())
                .is_ok_and(|root| root.level == active.level)
        })
        .filter_map(|(device, transform, _)| {
            project(transform, device.probe).map(|point| (device.room.as_str(), point))
        })
        .collect();

    let camera_position = camera_transform.translation();
    let snapshot = Snapshot {
        floor: active.level,
        floor_code: &floor.code,
        floor_title: &floor.title,
        floor_name: &floor.name,
        levels: crate::model::building::LEVELS,
        rooms_on_floor: building.0.rooms_on(active.level).len(),
        floor_base: super::scene::floor_base(active.level),
        loaded_levels: roots.iter().map(|root| root.level).collect(),
        avatar: avatar
            .map(|avatar| [avatar.translation().x, avatar.translation().z])
            .unwrap_or([0.0, 0.0]),
        avatar_y: avatar.map_or(0.0, |avatar| avatar.translation().y),
        speed: motion.ground.speed,
        on_stairs: travel.stairs.is_some(),
        lift_phase: travel.lifts.main.phase.label(),
        lift_target: travel.lifts.main.target,
        kata_lift_phase: travel.lifts.kata.phase.label(),
        kata_lift_target: travel.lifts.kata.target,
        first_person: boom.first_person,
        prompt: &prompt.hint,
        dialogue: &prompt.dialogue,
        speaking_room: prompt
            .speaking
            .and_then(|entity| figures.get(entity).ok())
            .map(|(figure, _, _)| figure.room.as_str()),
        greeting_room: figures.iter().find_map(|(figure, _, routine)| {
            (figure.level == active.level
                && prompt.speaking.is_none()
                && routine.welcoming
                && routine.greeting > 0.5)
                .then_some(figure.room.as_str())
        }),
        colleagues,
        devices,
        camera: [camera_position.x, camera_position.y, camera_position.z],
        vertical_fov: match projection {
            Projection::Perspective(lens) => lens.fov.to_degrees(),
            _ => 0.,
        },
        yaw: boom.yaw,
        selected: selection.room.as_deref(),
        sheet_open: !sheet.is_empty(),
        look: Look {
            twilight: lighting.night.blend(),
            rain: lighting.rain.blend(),
            textured: look.textured,
            images: look.images,
            lights: look.lights,
            shadow_lights: look.shadow_lights,
            bloom: look.bloom,
            environment: look.environment,
            normal_mapped: look.normal_mapped,
            exposure: look.exposure,
            tonemapping: look.tonemapping,
            colliders: look.colliders,
            character: status.gltf,
            walking: walk.walking,
            graph: status.graph,
            players: status.players,
            targets: status.targets,
            wired: status.wired,
            elapsed: status.elapsed,
            gltf: status.gltf,
            clip: status.clip,
            sky_source: look.sky_source,
            backdrop: look.backdrop,
            asset_textures: look.asset_textures,
            fonts: look.fonts,
            palms: look.palms,
            palm_model: look.palm_model,
            palms_dressed: look.palms_dressed,
            palm_position: look.palm_position,
            neon: look.neon,
            fog: look.fog,
            vignette: look.vignette,
            chromatic_aberration: look.chromatic_aberration,
            lens_distortion: look.lens_distortion,
        },
        frame: *frame,
    };
    bridge::publish_state(serde_json::to_string(&snapshot).unwrap_or_default());
    bridge::publish_screens(serde_json::to_string(&screens).unwrap_or_default());
}
