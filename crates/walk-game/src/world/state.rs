//! The read-only status surface the e2e world spec reads (`window.__walkGame`).
//!
//! It serialises the frame's facts — the floor, the loaded floor roots, the avatar and camera
//! positions, the selection, whether the sheet is open — plus each active-floor desk's viewport
//! position, which the spec clicks. Nothing here reads input or changes game state.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::Serialize;

use crate::bridge;

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, LookStats, RoomId, Selection,
    character::{Character, CharacterWalk},
    sheet::SheetRoot,
};

/// What the look setup actually built: the browser spec asserts these rather than prose.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Look {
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
    /// Palm scenes outside the glazing on the active floor.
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
    camera: [f32; 3],
    /// The boom's orbit angle: the direction WASD's forward points.
    yaw: f32,
    selected: Option<&'a str>,
    sheet_open: bool,
    look: Look,
    frame: u64,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn publish(
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    selection: Res<Selection>,
    boom: Res<Boom>,
    look: Res<LookStats>,
    walk: Res<CharacterWalk>,
    character: Option<Res<Character>>,
    status: Res<super::character::CharacterStatus>,
    avatar: Query<&GlobalTransform, With<Avatar>>,
    roots: Query<&FloorRoot>,
    sheet: Query<(), With<SheetRoot>>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    rooms: Query<(&RoomId, &GlobalTransform)>,
    mut frame: Local<u64>,
) {
    *frame = frame.wrapping_add(1);
    let Some(floor) = building.0.level(active.level) else {
        return;
    };
    let Ok((camera, camera_transform)) = camera.single() else {
        return;
    };
    let avatar = avatar.single().ok();

    let mut screens: BTreeMap<String, [f32; 2]> = BTreeMap::new();
    if avatar.is_some() {
        for (id, transform) in &rooms {
            if let Ok(point) = camera.world_to_viewport(camera_transform, transform.translation()) {
                screens.insert(id.0.clone(), [point.x, point.y]);
            }
        }
    }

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
        camera: [camera_position.x, camera_position.y, camera_position.z],
        yaw: boom.yaw,
        selected: selection.room.as_deref(),
        sheet_open: !sheet.is_empty(),
        look: Look {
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
            character: character.is_some(),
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
