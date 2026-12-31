//! The world part (plan §7.1 `bevy/world`): the nine-floor scene, the third-person boom
//! camera, room picking, movement, collision and the per-floor load/unload.
//!
//! One floor is drawn at a time: `scene::spawn_floor` creates a `FloorRoot` and the
//! `building` part furnishes it (shell, carpets, stations, figures, lift, stairs, cord and the
//! andon cord); a floor change despawns that root (children included) before spawning the next,
//! and rebuilds the collision map from the new floor's own geometry. That is the F-UI0
//! load/unload subject: after a change exactly one floor root exists.

mod activity;
mod air_traffic;
pub(crate) mod audio;
mod boulevard;
mod camera;
pub(crate) mod character;
mod clean_view;
mod contact;
mod contract_board;
pub(crate) mod environment;
mod handoff;
mod seat_collab;
mod seat_queue;
pub(crate) mod seat_route;
pub(crate) use clean_view::CleanView;
mod input;
pub(crate) use input::{WorldPrompt, install_positions, station_seat};
mod labels;
pub(crate) mod lighting;
pub(crate) mod monitor;
mod notebook;
pub(crate) mod pulse;
mod rain;
mod reticle;
mod scene;
mod sheet;
mod state;
mod toolbox;
pub(crate) mod touch;
mod trail;
pub(crate) mod travel;

use bevy::app::RunFixedMainLoopSystems;
use bevy::picking::mesh_picking::MeshPickingPlugin;
use bevy::prelude::*;

use crate::building::materials::Art;
use crate::model::building::Building;
use crate::model::collision::CollisionMap;
use crate::model::simulation::{MAX_FRAME_DELTA, PhysicalArrival, Presses, STEP, WallClock};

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
    pub first_person: bool,
    /// Manual input this frame releases conversational framing.
    pub manual_orbit: bool,
    reset_requested: bool,
    arrival_yaw: Option<f32>,
    zoom_target: f32,
    framing: crate::model::camera::Framing,
}

impl Boom {
    pub(crate) fn reset_view(&mut self) {
        *self = Self {
            first_person: self.first_person,
            manual_orbit: true,
            reset_requested: true,
            ..default()
        };
    }
}

impl Default for Boom {
    fn default() -> Self {
        Self {
            // GTA-style over-the-shoulder: close, low and behind, not a floor overview. At this
            // distance and pitch the camera sits ~1.65 m over the slab — eye level — with the
            // aim 1.32 m up at the avatar's head.
            yaw: 0.0,
            pitch: 0.10,
            distance: 3.4,
            first_person: false,
            manual_orbit: false,
            reset_requested: false,
            arrival_yaw: None,
            zoom_target: 3.4,
            framing: default(),
        }
    }
}

/// A requested floor change, applied by `scene::apply_floor_change`.
#[derive(Resource, Default)]
pub struct PendingFloor(pub Option<u32>);

/// The floors whose dynamic tenant station set changed (#3684 BGG.28): `scene::rebuild_stale_floor`
/// rebuilds the active floor in place when it is listed and invalidates any cached preview
/// root on a listed floor so entering it rebuilds from the updated building.
#[derive(Resource, Default)]
pub struct FloorStale(pub Vec<u32>);

/// The look surface: what the material and light setup actually built, published by `state`.
#[derive(Resource)]
pub struct LookStats {
    /// Materials carrying a base-colour texture.
    pub textured: usize,
    /// Generated texture images.
    pub images: usize,
    /// Lights in the scene (the sun plus the floor's ceiling fixtures).
    pub lights: usize,
    /// Shadow-casting lights.
    pub shadow_lights: usize,
    /// Whether the camera has the bloom pass.
    pub bloom: bool,
    /// Whether the camera carries the sky's environment light (image-based lighting).
    pub environment: bool,
    /// Materials carrying a normal map.
    pub normal_mapped: usize,
    /// The camera's exposure (EV100), or `None` if it uses the default.
    pub exposure: Option<f32>,
    /// The tonemapping curve's code.
    pub tonemapping: &'static str,
    /// Solids in the active floor's collision map.
    pub colliders: usize,
    /// The environment's source: "hdri" once the baked cube is adopted, else "generated".
    pub sky_source: &'static str,
    /// The city plate's source: "hdri" once the real sunset plate is adopted.
    pub backdrop: &'static str,
    /// Real surface maps in use (three per adopted set).
    pub asset_textures: usize,
    /// Of the three look fonts, how many are parsed and in use.
    pub fonts: usize,
    /// Palm scenes placed in the building's exterior.
    pub palms: usize,
    /// Whether the palm glTF parsed (the roots can exist before the scene does).
    pub palm_model: bool,
    /// Meshes re-dressed under the palm roots (the scene actually spawned).
    pub palms_dressed: usize,
    /// The first palm root's world position (diagnostic/e2e: proves the exterior placement).
    pub palm_position: [f32; 3],
    /// Whether the floor's neon strips and wordmark were stamped.
    pub neon: bool,
    /// The warm exterior haze.
    pub fog: bool,
    /// The cinematic vignette.
    pub vignette: bool,
    /// The subtle chromatic aberration.
    pub chromatic_aberration: bool,
    /// The subtle lens distortion.
    pub lens_distortion: bool,
}

impl LookStats {
    pub fn from_art(art: &Art) -> Self {
        Self {
            textured: art.textured,
            images: art.images,
            normal_mapped: art.normal_mapped,
            // The sun, plus the floor's ceiling fixtures.
            lights: 1 + crate::building::scene::FLOOR_LIGHTS,
            shadow_lights: 1,
            bloom: true,
            environment: true,
            exposure: Some(scene::EXPOSURE_EV100),
            tonemapping: "aces_fitted",
            colliders: 0,
            sky_source: "generated",
            backdrop: "generated",
            asset_textures: 0,
            fonts: 0,
            palms: 0,
            palm_model: false,
            palms_dressed: 0,
            palm_position: [0.0; 3],
            neon: false,
            fog: true,
            vignette: true,
            chromatic_aberration: true,
            lens_distortion: true,
        }
    }
}

/// The player's avatar. Not a child of the floor root: it moves between floors.
#[derive(Component)]
pub struct Avatar;

/// The root of the active floor's entities. Despawning it frees the floor.
#[derive(Component)]
pub struct FloorRoot {
    pub level: u32,
}

#[derive(Component)]
pub(crate) struct FloorCollision(pub CollisionMap);

/// Whether the straight sightline from `eye` to `focus` is clear of the floor's geometry
/// (#3527 BGG.1): the same clearance rule the nameplates use, shared by the keyboard prompt and
/// the pointer pick so both exclude an occluded subject.
pub(crate) fn sightline_clear(
    colliders: Option<&CollisionMap>,
    level: u32,
    lifts: &crate::model::lift::Lifts,
    eye: Vec3,
    focus: Vec3,
) -> bool {
    match colliders {
        Some(map) => {
            let clear = crate::model::camera::clear_reach_lifts(
                focus,
                eye,
                map,
                level,
                false,
                &[&lifts.main, &lifts.kata],
            );
            clear + 0.02 >= eye.distance(focus)
        }
        None => true,
    }
}

/// The room a pickable station belongs to.
#[derive(Component)]
pub struct RoomId(pub String);

/// The world plugin: the app's one entry into the scene, camera, input and UI.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .set_max_delta(MAX_FRAME_DELTA);
        app.add_plugins((MeshPickingPlugin, audio::AudioPlugin))
            .insert_resource(Time::<Fixed>::from_duration(STEP))
            .insert_resource(BuildingData(Building::load()))
            .init_resource::<ActiveFloor>()
            .init_resource::<Selection>()
            .init_resource::<Boom>()
            .init_resource::<PendingFloor>()
            .init_resource::<FloorStale>()
            .init_resource::<CollisionMap>()
            .init_resource::<crate::model::navigation::ClickWalk>()
            .init_resource::<travel::Travel>()
            .init_resource::<touch::Fingers>()
            .add_systems(
                First,
                (touch::finish_taps, touch::sample)
                    .chain()
                    .before(bevy::picking::PickingSystems::Input),
            )
            .add_systems(
                Update,
                (
                    touch::paint,
                    environment::animate_lighting,
                    (pulse::refresh, monitor::update).chain(),
                    toolbox::sync,
                    activity::sync,
                    notebook::sync,
                ),
            )
            .add_systems(
                PostUpdate,
                reticle::update.after(bevy::transform::TransformSystems::Propagate),
            )
            .init_resource::<handoff::review::Departure>()
            .init_resource::<lighting::Lighting>()
            .add_systems(Startup, (rain::spawn, air_traffic::spawn, boulevard::spawn))
            .add_systems(
                Update,
                (
                    air_traffic::animate,
                    boulevard::stroll,
                    seat_collab::sync,
                    seat_queue::sync,
                    seat_queue::steer::sync,
                    seat_queue::discussion::sync,
                    handoff::sync,
                    handoff::review::sync,
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    lighting::update,
                    (lighting::tasks, rain::animate, boulevard::drive),
                )
                    .chain(),
            )
            .init_resource::<CleanView>()
            .add_systems(
                PostUpdate,
                clean_view::sync
                    .before(bevy::ui::UiSystems::Prepare)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            )
            .init_resource::<input::Motion>()
            .init_resource::<input::GroundInput>()
            .init_resource::<input::InspectRequests>()
            .init_resource::<Presses>()
            .init_resource::<PhysicalArrival>()
            // The floor's wall clock (#2147 G1970.P4.2): the simulated time accumulated across
            // the fixed ticks, ticked by `scene::tick_wall_clock` and read by the colleagues'
            // work cycles and the HUD's `hud.clock` line.
            .init_resource::<WallClock>()
            .init_resource::<WorldPrompt>()
            .init_resource::<pulse::Pulse>()
            .init_resource::<character::CharacterWalk>()
            .init_resource::<character::CharacterStatus>()
            // The player's seat and the floor view's zone filter (#2147 G1970.P2.1/P2.2): the two
            // machines the models carry, registered here so a system and the UI read one state.
            .init_resource::<crate::model::seating::PlayerSeat>()
            .init_resource::<crate::model::building::ZoneFilter>()
            .init_resource::<crate::building::scene::PlayerSeatDrop>()
            .init_resource::<crate::building::scene::SeatOffer>()
            // The hover seam and the selection tile (#2147 G1970.P4.1): the pointer's target
            // and the floor's gold tile, written by the scene's observers and systems.
            .init_resource::<crate::building::scene::Hovered>()
            // Start the GLB loads and build the materials before furnishing the first floor.
            // The model scenes attach when their GLBs are ready.
            .add_systems(Startup, (trail::setup, contact::setup))
            .add_systems(Update, contact::attach)
            .add_systems(Update, trail::place)
            .init_resource::<crate::model::mission::Mission>()
            .init_resource::<contract_board::BoardVisit>()
            .add_systems(
                FixedUpdate,
                contract_board::claim.before(input::apply_presses),
            )
            .add_systems(
                Update,
                (
                    contract_board::offer
                        .after(input::interact)
                        .before(crate::shell::hud::sync_prompt),
                    contract_board::track,
                    contract_board::sync.after(scene::apply_floor_change),
                )
                    .chain(),
            )
            .add_systems(
                Startup,
                (character::load, scene::build_art, scene::setup).chain(),
            )
            .add_systems(
                RunFixedMainLoop,
                (input::orbit, input::sample_controls)
                    .chain()
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .add_systems(
                FixedUpdate,
                (
                    input::move_avatar,
                    input::apply_presses,
                    travel::tick_lift,
                    // The floor's clock ticks once per fixed step, and every colleague's work
                    // cycle advances against it right after (#2147 G1970.P4.2). The full path:
                    // bare `scene::` in this module resolves to `world::scene`, a different one.
                    crate::building::scene::tick_wall_clock,
                    crate::building::scene::advance_colleague_paces,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    character::attach_models,
                    character::build_walk,
                    character::track_status,
                    character::attach_players,
                    (character::configure_picking, character::dress_actors),
                    // Seating runs before the animation drive so a colleague that sits this
                    // frame bends their knees in the same frame. The player's seat runs next to it: the
                    // colleague machine is clock-driven, this one is keyed, and they never share
                    // a chair (#2147 G1970.P2.1).
                    seat_route::arrive,
                    crate::building::scene::update_seating,
                    crate::building::scene::update_player_seat,
                    character::commuters::circulate,
                    handoff::review::depart,
                    character::drive_avatar,
                    input::interact,
                    // A population refresh replaces the floor in place so a reconciled tenant
                    // station appears once and a vanished record's station is gone (#3684);
                    // it runs before a requested floor change, which takes the frame instead.
                    scene::rebuild_stale_floor,
                    scene::apply_floor_change,
                    crate::building::scene::apply_zone_filter,
                )
                    .chain(),
            )
            // The floor's render-follow systems run after the floor change and the zone
            // filter. This is a second chained tuple: Bevy's `chain()` covers at most twenty
            // systems, and the whole Update order (including the population rebuild) is split
            // across the two tuples.
            .add_systems(
                Update,
                (
                    // The floor renders what the simulation writes: the gold tile follows the
                    // Selection state, after the floor change that may have cleared it.
                    crate::building::scene::apply_selection_highlight,
                    input::sync_seat_controls,
                    input::seat_identity,
                    input::sync_zone_chips,
                    crate::building::scene::animate_lift,
                    camera::follow_camera,
                    sheet::sync_sheet,
                    crate::building::scene::sway_figures,
                    // After the camera and the figures: a plate is placed at the projection of
                    // the transform this frame has already moved it to.
                    labels::nameplates,
                    // The hover tooltip: a keyed line beside the cursor, fed by the pointer's
                    // target (#2147 G1970.P4.1).
                    crate::building::scene::hover_tooltip,
                )
                    .chain()
                    .after(crate::building::scene::apply_zone_filter),
            )
            .add_systems(
                PostUpdate,
                (character::pose_actors, contact::project)
                    .chain()
                    .after(bevy::app::AnimationSystems)
                    .before(TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                (
                    state::publish,
                    crate::building::inventory::publish,
                    publish_collision,
                )
                    .after(TransformSystems::Propagate),
            );
    }
}

/// Publishes the active floor's collision boxes for the browser spec (the map is small and
/// rebuilt only on a floor change; serialising it per frame is the simple, honest surface).
fn publish_collision(colliders: Res<CollisionMap>) {
    let boxes: Vec<[f32; 4]> = colliders
        .solids
        .iter()
        .map(|solid| [solid.min_x, solid.min_z, solid.max_x, solid.max_z])
        .collect();
    crate::bridge::publish_collision(serde_json::to_string(&boxes).unwrap_or_default());
}
