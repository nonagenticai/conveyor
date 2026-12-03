//! The world part (plan §7.1 `bevy/world`): the nine-floor scene, the third-person boom
//! camera, room picking, movement and the per-floor load/unload.
//!
//! One floor is drawn at a time: `scene::spawn_floor` creates a `FloorRoot` and the
//! `building` part furnishes it (slab, zone bands, stations, figures, lift, stairs and the
//! per-floor andon cord); a floor change despawns that root (children included) before
//! spawning the next. That is the F-UI0 load/unload subject: after a change exactly one floor
//! root exists, and the previous floor's meshes and materials are freed with it.

mod camera;
mod input;
mod scene;
mod sheet;
mod state;

use bevy::picking::mesh_picking::MeshPickingPlugin;
use bevy::prelude::*;

use crate::model::building::Building;

/// The loaded building, shared by the scene, the sheet and the state bridge.
#[derive(Resource)]
pub struct BuildingData(pub Building);

/// The storey currently drawn and walked.
#[derive(Resource)]
pub struct ActiveFloor {
    pub level: u32,
}

impl Default for ActiveFloor {
    fn default() -> Self {
        Self {
            level: scene::START_LEVEL,
        }
    }
}

/// The room the work sheet shows, if any.
#[derive(Resource, Default)]
pub struct Selection {
    pub room: Option<String>,
}

/// The third-person boom: the camera's orbit around the avatar.
#[derive(Resource)]
pub struct Boom {
    /// The orbit angle around the avatar (radians).
    pub yaw: f32,
    /// The camera's elevation above the avatar (radians).
    pub pitch: f32,
    /// The boom's length in metres.
    pub distance: f32,
}

impl Default for Boom {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.34,
            distance: 7.2,
        }
    }
}

/// A requested floor change, applied by `scene::apply_floor_change`.
#[derive(Resource, Default)]
pub struct PendingFloor(pub Option<u32>);

/// The player's avatar. Not a child of the floor root: it moves between floors.
#[derive(Component)]
pub struct Avatar;

/// The root of the active floor's entities. Despawning it frees the floor.
#[derive(Component)]
pub struct FloorRoot {
    pub level: u32,
}

/// The room a pickable station belongs to.
#[derive(Component)]
pub struct RoomId(pub String);

/// The world plugin: the app's one entry into the scene, camera, input and UI.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MeshPickingPlugin)
            .insert_resource(BuildingData(Building::load()))
            .init_resource::<ActiveFloor>()
            .init_resource::<Selection>()
            .init_resource::<Boom>()
            .init_resource::<PendingFloor>()
            .add_systems(Startup, scene::setup)
            .add_systems(
                Update,
                (
                    input::move_avatar,
                    input::orbit,
                    input::floor_keys,
                    input::interact,
                    scene::apply_floor_change,
                    camera::follow_camera,
                    sheet::sync_sheet,
                    sheet::sync_hud,
                )
                    .chain(),
            )
            .add_systems(
                PostUpdate,
                (state::publish, crate::building::inventory::publish)
                    .after(TransformSystems::Propagate),
            );
    }
}
