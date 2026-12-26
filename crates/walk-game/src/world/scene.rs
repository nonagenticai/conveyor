//! The per-floor scene lifecycle: the art, the light, the avatar, the camera, the floor root
//! and the floor change. The floor's content — shell, carpets, stations, figures, lift, stairs,
//! cord — is furnished by `crate::building::scene` (plan §7.1: `bevy/building` owns the content),
//! and every solid it spawns registers a collider in the shared `CollisionMap`.
//!
//! One `FloorRoot` entity owns the whole active floor; a floor change despawns that root and
//! every child with it, so only the active floor is ever drawn and the previous floor's meshes
//! and materials are freed (the F-UI0 load/unload requirement). The collision map is cleared and
//! rebuilt in the same pass, so the avatar is never stopped by the floor it left.

use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, LensDistortion, Vignette};
use bevy::prelude::*;

use crate::building::materials::Art;
use crate::building::scene;
use crate::model::collision::{AVATAR_RADIUS, CollisionMap};
use crate::model::sky::SUN_EULER;
use crate::model::traversal::{
    Mouth, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP, Shaft, stairwell,
};

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorCollision, FloorRoot, LookStats, PendingFloor,
    Selection, WorldPrompt,
    camera::boom_transform,
    character::{DemoModel, IgnoreScenePicking},
    environment,
    travel::{LiftPhase, Travel},
};
pub use crate::model::traversal::floor_base;

/// The storey the game opens on: O1, Teams & work packages (the mock's richest floor).
pub const START_LEVEL: u32 = 5;

/// The camera's exposure: Bevy's own default, EV100 9.7 (calibrated to Blender's implicit
/// exposure). It is named here rather than left implicit because the look surface publishes it —
/// a later re-light has one number to turn.
///
/// Measured 2026-12-03: pinning this to 0.0, which reads like "no exposure compensation", is
/// 2^9.7 ≈ 830× brighter and washes the whole frame to white. `Exposure::default()` is not zero.
pub const EXPOSURE_EV100: f32 = bevy::camera::Exposure::EV100_BLENDER;

/// Builds the material library once, before any floor is furnished.
pub(crate) fn build_art(
    mut commands: Commands,
    building: Res<BuildingData>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let art = Art::build(&building.0, &mut materials, &mut images);
    commands.insert_resource(LookStats::from_art(&art));
    commands.insert_resource(art);
}

/// Spawns the app's static scene: the light, the avatar, the camera, and the first floor.
#[allow(clippy::too_many_arguments)]
pub(crate) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    art: Res<Art>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    boom: Res<Boom>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
) {
    // The sky's environment light: the room's fill and every surface's reflections. The cubemap
    // pair is generated at boot (`environment`), because the wasm ships no HDRI and WebGL2 has no
    // compute shader to filter one. It replaces most of the flat ambient the flat look relied on.
    let sky = environment::build(&mut images);

    // A little flat ambient on top: the environment map is a sky seen through glass, and the
    // interior's own bounce off warm floors and walls is not in it.
    commands.insert_resource(GlobalAmbientLight {
        // Cool fill keeps detail in faces turned away from the warm fixtures.
        color: Color::srgb(0.62, 0.77, 0.94),
        brightness: 168.0,
        ..default()
    });
    commands.spawn((
        super::camera::PortraitLight,
        PointLight {
            intensity: 0.,
            radius: 0.32,
            range: 1.85,
            color: Color::srgb(1., 0.96, 0.91),
            shadow_maps_enabled: false,
            ..default()
        },
    ));
    // The sun: low from the south-west, so it rakes deep through the curtain wall and throws
    // the mullions' and furniture's shadows across the aisle. One shadow cascade (the WebGL2
    // cap); a steeper angle only lights the strip of floor beside the glass.
    commands.spawn((
        DirectionalLight {
            // Golden hour: warm and low; the strength is set against the real IBL so the
            // terrazzo reads as stone, not as white paper (measured in the browser).
            illuminance: 32_000.0,
            color: Color::srgb(1.0, 0.83, 0.63),
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 60.0,
            first_cascade_far_bound: 60.0,
            ..default()
        }
        .build(),
        // The same angles the sky's sun disc is generated at, so the glint in the floor's
        // reflection and the light that casts the shadows are the same sun.
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            SUN_EULER.0,
            SUN_EULER.1,
            SUN_EULER.2,
        )),
    ));

    // No second directional light: measured in the browser, adding one takes the sun's
    // shadow path away and the whole interior goes flat-dark. The shadow-side fill is the
    // ambient above plus the ceiling fixtures' pools.

    // The player: the rigged glTF character on its own root so it moves between floors; the
    // walk clip and its player are attached once the asset has loaded (`character` module).
    let avatar_start = Vec3::new(
        crate::model::layout::SPAWN_POINT.0,
        floor_base(active.level),
        crate::model::layout::SPAWN_POINT.1,
    );
    commands.spawn((
        Avatar,
        Transform::from_translation(avatar_start)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        Visibility::default(),
        IgnoreScenePicking,
        DemoModel::Sam,
    ));

    commands.spawn((
        Camera3d::default(),
        // HDR is what bloom reads; the filmic curve is analytic (ACES fitted), so the ~5 MB of
        // tonemapping LUTs stay out of the wasm build.
        Hdr,
        Bloom {
            intensity: 0.18,
            low_frequency_boost: 0.7,
            ..default()
        },
        // The exterior haze: the room is inside the fresh-air distance, the city plate is
        // softened into the sunset rather than hidden by it.
        DistanceFog {
            color: Color::srgb(0.91, 0.62, 0.47),
            directional_light_color: Color::srgb(1.0, 0.75, 0.50),
            directional_light_exponent: 8.0,
            falloff: FogFalloff::Linear {
                start: 40.0,
                end: 400.0,
            },
        },
        // A cinematic frame: a soft vignette and two lens effects subtle enough to read as
        // glass, not as damage. All three are fragment-only passes (no compute), which is the
        // only kind WebGL2 can run.
        Vignette {
            intensity: 0.30,
            radius: 0.72,
            smoothness: 0.55,
            ..default()
        },
        ChromaticAberration {
            // Keep nameplates, timber slats and distant signs sharp at the frame edge.
            intensity: 0.002,
            max_samples: 4,
            ..default()
        },
        LensDistortion {
            intensity: 0.025,
            scale: 1.01,
            ..default()
        },
        Tonemapping::AcesFitted,
        Exposure {
            ev100: EXPOSURE_EV100,
        },
        // The one image-based lighting path Bevy 0.20 has on WebGL2: a camera-attached
        // environment map. Reflection probes need binding arrays WebGL2 does not have.
        sky,
        Projection::Perspective(PerspectiveProjection {
            // The reference frames' field of view: 55° reads as a person's view of the room
            // rather than the wide, distorted 58–70° of a floor-overview camera.
            fov: 55_f32.to_radians(),
            ..default()
        }),
        boom_transform(avatar_start, &boom),
    ));

    scene::spawn_city(&mut commands, meshes.as_mut(), &art);
    environment::spawn_viaduct(&mut commands, &mut meshes, &mut materials);
    scene::spawn_stair_flights(&mut commands, meshes.as_mut(), &art, &building.0.stairs);
    spawn_floor(
        &mut commands,
        &mut meshes,
        &mut materials,
        &art,
        &building.0,
        active.level,
        colliders.as_mut(),
    );
    look.colliders = colliders.len();
}

/// Builds one floor under a fresh `FloorRoot` and fills the collision map with its solids.
pub fn spawn_floor(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    art: &Art,
    building: &crate::model::building::Building,
    level: u32,
    colliders: &mut CollisionMap,
) -> Entity {
    colliders.clear();
    let root = commands
        .spawn((
            Transform::from_xyz(0.0, floor_base(level), 0.0),
            Visibility::default(),
            FloorRoot { level },
        ))
        .id();
    commands.entity(root).with_children(|parent| {
        scene::furnish(parent, meshes, materials, art, building, level, colliders);
        environment::fixture_spill(parent, meshes, materials, level);
    });
    commands
        .entity(root)
        .insert(FloorCollision(colliders.clone()));
    root
}

/// Rebuilds a stale active floor in place and invalidates cached roots on every floor whose
/// reconciled tenant station set changed (#3684 BGG.28).
///
/// `FloorStale` names each floor whose dynamic station set moved — by room id or by any
/// rendered field. On every listed floor the cached `FloorRoot` (active, preview or otherwise)
/// is despawned, so entering that floor never reuses an old root or its collision boxes; when
/// the active floor is listed a fresh root is furnished from the same building, so a new
/// station is drawn once and a vanished record's station is gone while the authored rooms are
/// redrawn unchanged. A preview root on a non-active stale floor is re-spawned by
/// `apply_floor_change`'s preview logic from the updated building. A floor change requested
/// for this frame wins: the listed floors stay queued for the next frame so the floor is
/// never doubled.
#[allow(clippy::too_many_arguments)]
pub(super) fn rebuild_stale_floor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    art: Res<Art>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    pending: Res<PendingFloor>,
    arrival: Res<super::PhysicalArrival>,
    mut stale: ResMut<super::FloorStale>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
    roots: Query<(Entity, &FloorRoot)>,
) {
    if stale.0.is_empty() || pending.0.is_some() || arrival.target.is_some() {
        return;
    }
    let levels: Vec<u32> = std::mem::take(&mut stale.0);
    let active_stale = levels.contains(&active.level);
    for (root, floor) in &roots {
        if levels.contains(&floor.level) {
            commands.entity(root).despawn();
        }
    }
    if active_stale {
        spawn_floor(
            &mut commands,
            &mut meshes,
            &mut materials,
            &art,
            &building.0,
            active.level,
            colliders.as_mut(),
        );
        look.colliders = colliders.len();
    }
}

/// Applies a requested floor change: free the old floor, move the avatar and camera, draw the
/// new one and rebuild the collision map.
// A Bevy system's parameters are its dependencies; a 10-parameter system is normal here and
// splitting it would just move the same resources into a SystemParam struct for no benefit.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_floor_change(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    art: Res<Art>,
    building: Res<BuildingData>,
    mut active: ResMut<ActiveFloor>,
    mut pending: ResMut<PendingFloor>,
    mut arrival: ResMut<super::PhysicalArrival>,
    mut selection: ResMut<Selection>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
    roots: Query<(Entity, &FloorRoot, &FloorCollision)>,
    mut travel: ResMut<Travel>,
    mut motion: ResMut<super::input::Motion>,
    mut prompt: ResMut<WorldPrompt>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    let levels = crate::model::building::LEVELS;
    let physical = arrival.target.take();
    if let Some(target) = physical
        .or_else(|| pending.0.take())
        .filter(|target| *target < levels && *target != active.level)
    {
        motion.ground = Default::default();
        if physical.is_none() {
            travel.reset();
        }
        // A chair and its saved return point belong to the departing floor.
        commands.insert_resource(crate::model::seating::PlayerSeat::default());
        commands.insert_resource(scene::PlayerSeatDrop::default());
        active.level = target;
        selection.room = None;
        *prompt = WorldPrompt::default();
        if let Some((_, _, previous)) = roots.iter().find(|(_, root, _)| root.level == target) {
            *colliders = previous.0.clone();
        } else {
            spawn_floor(
                &mut commands,
                &mut meshes,
                &mut materials,
                &art,
                &building.0,
                target,
                colliders.as_mut(),
            );
        }
        for (root, floor, _) in &roots {
            if floor.level != target {
                commands.entity(root).despawn();
            }
        }
        look.colliders = colliders.len();
        if let Ok(mut avatar) = avatar.single_mut() {
            avatar.translation.y = floor_base(target);
            if physical.is_none() {
                let position = avatar.translation;
                let occupied =
                    crate::building::plan_floor(&building.0, target).is_some_and(|floor| {
                        floor.stations.iter().any(|station| {
                            crate::building::colleague_body(station).overlaps(
                                position.x,
                                position.z,
                                AVATAR_RADIUS,
                            )
                        })
                    });
                let unsafe_landing = stairwell().expand(0.35).contains(position.x, position.z)
                    || Shaft::ALL
                        .into_iter()
                        .any(|shaft| shaft.inside_lift(position.x, position.z))
                    || occupied
                    || colliders
                        .solids
                        .iter()
                        .any(|solid| solid.expand(0.33).contains(position.x, position.z));
                if unsafe_landing {
                    avatar.translation.x = crate::model::layout::SPAWN_POINT.0;
                    avatar.translation.z = crate::model::layout::SPAWN_POINT.1;
                }
            }
        }
        return;
    }

    // Load the other interior only while the player can see it through the stairwell.
    let preview = travel
        .stairs
        .map(|flight| flight.other(active.level))
        .or_else(|| {
            let p = avatar.single().ok()?.translation;
            if !(STAIR_LEFT - 0.6..=STAIR_RIGHT + 0.6).contains(&p.x) {
                return None;
            }
            let mouth = if (p.z - STAIR_TOP).abs() < 1.40 {
                Mouth::Upper
            } else if (p.z - STAIR_BOTTOM).abs() < 1.40 {
                Mouth::Lower
            } else {
                return None;
            };
            building
                .0
                .stairs
                .flight(active.level, mouth)
                .map(|flight| flight.other(active.level))
        })
        .or_else(|| {
            let riding = Shaft::ALL
                .into_iter()
                .map(|shaft| travel.lifts.get(shaft))
                .find(|lift| lift.phase == LiftPhase::Riding)?;
            avatar
                .single()
                .is_ok_and(|avatar| {
                    (avatar.translation.x - riding.shaft.x()).abs() < 1.4
                        && avatar.translation.z < riding.shaft.door()
                })
                .then_some(riding.target)
        });
    for (entity, floor, _) in &roots {
        if floor.level != active.level && Some(floor.level) != preview {
            commands.entity(entity).despawn();
        }
    }
    if let Some(target) =
        preview.filter(|target| !roots.iter().any(|(_, floor, _)| floor.level == *target))
    {
        spawn_floor(
            &mut commands,
            &mut meshes,
            &mut materials,
            &art,
            &building.0,
            target,
            &mut CollisionMap::default(),
        );
    }
}
