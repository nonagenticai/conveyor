//! The Gemba Walk world: a deterministic simulation behind the `WorldView` port.
//!
//! The three state classes are the module boundary (ECS §1): the mirror (`projection`), the
//! session (`session`/`resource`), and the derived (`system`/`view`). A write leaves as an
//! [`ActionCall`]; only a receipt or a delta changes the mirror.

pub mod building;
pub mod command;
pub mod component;
pub mod entity;
pub mod message;
pub mod projection;
pub mod replay;
pub mod resource;
pub mod scene;
pub mod session;
pub mod system;
pub mod view;
pub mod wasm;

use std::time::Duration;

use bevy_app::{FixedMain, prelude::*};
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::{LogLevel, ScheduleBuildSettings};
use bevy_time::{Fixed, Time};

pub use building::{BuildingGraph, CordSpec, Floor, LinkKind, LinkSpec, RoomSpec};
pub use command::{ActionCall, CallState, Outcome, Problem};
pub use component::{
    Agent, AndonCord, AndonState, AssumedRole, Avatar, CameraMode, FloorId, LiftPhase, LiftState,
    OnFloor, PlayerToken, Position, Vec2, Vec3, VerticalLink,
};
pub use entity::{
    CallId, InteractableId, LevelId, RecordKey, RecordKind, RoleKey, RoomKey, RouteId, SceneKey,
    SeatId,
};
pub use message::{AndonStateIn, Input, PresenceIn};
pub use projection::{Delta, DeltaKind, DeltaOp, Record, Snapshot};
pub use replay::{Entry, ReplayLog, TimedEntry, replay};
pub use resource::{
    ActionManifest, AgentConfig, AndonMirror, FloorSceneCache, ManifestEntry, PresencePlayer,
    PresenceState, RoleCatalog, RoleSpec, RoomConfig, SceneIndex, SessionState, WallConfig,
    WorldConfig,
};
pub use session::{CameraSnapshot, SessionSnapshot};
pub use view::{ActionInfo, FrameView, NodeView, SheetContext, VerticalView, hash_view};

use projection::LastSeq;
use resource::{
    CallSeq, CameraRig, FrameViewRes, Intent, LastProblem, Outbox, PromptState, Rand64,
    RecordIndex, SnapshotGeneration, StairTransit, WorldClock,
};

/// The fixed timestep every replay and test uses.
pub const TIMESTEP: Duration = Duration::from_nanos(16_666_667);
const MAX_TICKS_PER_ADVANCE: u32 = 4;
const MAX_CATCH_UP: Duration = TIMESTEP.saturating_mul(MAX_TICKS_PER_ADVANCE);

/// The portable world handle. Nothing mutates the world outside the schedules.
pub struct WalkWorld {
    app: App,
    remainder: Duration,
}

impl WalkWorld {
    pub fn new(config: WorldConfig) -> Self {
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin);
        app.insert_resource(Time::<Fixed>::from_duration(TIMESTEP));
        app.add_plugins(WalkWorldPlugin);
        app.insert_resource(config.clone());
        app.insert_resource(RoleCatalog {
            roles: config.roles.clone(),
        });

        let settings = ScheduleBuildSettings {
            ambiguity_detection: LogLevel::Error,
            shuffle_seed: Some(0),
            ..Default::default()
        };
        let _ = app.edit_schedule(FixedUpdate, |schedule| {
            schedule.set_build_settings(settings.clone());
        });
        let _ = app.edit_schedule(Update, |schedule| {
            schedule.set_build_settings(settings.clone());
        });

        scene::spawn_scene(app.world_mut(), &config);
        Self {
            app,
            remainder: Duration::ZERO,
        }
    }

    /// Run up to four elapsed fixed ticks, retain the fractional tick, and present once.
    pub fn advance(&mut self, dt: Duration) {
        let step = TIMESTEP.as_nanos();
        let elapsed = dt.as_nanos() + self.remainder.as_nanos();
        let ticks = (elapsed / step).min(u128::from(MAX_TICKS_PER_ADVANCE));
        self.remainder = Duration::from_nanos((elapsed % step) as u64);

        let world = self.app.world_mut();
        world.run_schedule(First);
        for _ in 0..ticks {
            world.resource_mut::<WorldClock>().tick += 1;
            world.resource_mut::<Time<Fixed>>().advance_by(TIMESTEP);
            // Bevy's fixed post-update allows message cleanup only after fixed readers ran.
            world.run_schedule(FixedMain);
        }
        world.run_schedule(Update);
    }

    pub fn push_snapshot(&mut self, snapshot: &Snapshot) {
        self.app
            .world_mut()
            .resource_mut::<Messages<message::SnapshotIn>>()
            .write(message::SnapshotIn(snapshot.clone()));
    }

    pub fn push_delta(&mut self, delta: &Delta) {
        self.app
            .world_mut()
            .resource_mut::<Messages<message::DeltaIn>>()
            .write(message::DeltaIn(delta.clone()));
    }

    /// The ECS design's name for a streamed delta.
    pub fn push_event(&mut self, delta: &Delta) {
        self.push_delta(delta);
    }

    pub fn push_input(&mut self, input: Input) {
        self.app
            .world_mut()
            .resource_mut::<Messages<message::InputIn>>()
            .write(message::InputIn(input));
    }

    /// The tenant andon topic's last state; the mirror's only other writer is a receipt.
    pub fn push_andon(&mut self, state: message::AndonStateIn) {
        self.app
            .world_mut()
            .resource_mut::<Messages<message::AndonStateIn>>()
            .write(state);
    }

    /// The gated presence stream's last frame.
    pub fn push_presence(&mut self, players: Vec<resource::PresencePlayer>) {
        self.app
            .world_mut()
            .resource_mut::<Messages<message::PresenceIn>>()
            .write(message::PresenceIn(players));
    }

    pub fn resolve(&mut self, id: CallId, outcome: Outcome) {
        self.app
            .world_mut()
            .resource_mut::<Messages<message::ReceiptIn>>()
            .write(message::ReceiptIn { id, outcome });
    }

    pub fn set_manifest(&mut self, manifest: ActionManifest) {
        self.app.insert_resource(manifest);
    }

    pub fn manifest(&self) -> ActionManifest {
        self.app.world().resource::<ActionManifest>().clone()
    }

    pub fn drain_calls(&mut self) -> Vec<ActionCall> {
        let mut outbox = self.app.world_mut().resource_mut::<Outbox>();
        std::mem::take(&mut outbox.queue)
    }

    pub fn view(&self) -> FrameView {
        self.app.world().resource::<FrameViewRes>().0.clone()
    }

    /// The floor whose scene is loaded; one floor at a time (ECS §5).
    pub fn loaded_floor(&self) -> LevelId {
        self.app
            .world()
            .resource::<FloorSceneCache>()
            .floor
            .unwrap_or_default()
    }

    /// The live scene-only entity count; a floor change frees the previous floor's scene.
    pub fn scene_entity_count(&mut self) -> usize {
        let world = self.app.world_mut();
        let mut query = world.query::<&entity::SceneRef>();
        query.iter(world).count()
    }

    /// The mirrored andon state: (engaged, reason).
    pub fn andon_state(&self) -> (bool, String) {
        let mirror = self.app.world().resource::<AndonMirror>();
        (mirror.engaged, mirror.reason.clone())
    }

    pub fn context(&self, target: InteractableId) -> SheetContext {
        let world = self.app.world();
        let mut context = SheetContext {
            interactable: Some(target.clone()),
            ..Default::default()
        };
        match &target {
            InteractableId::Record(key) => {
                if let Some(entity) = world.resource::<RecordIndex>().entities.get(key).copied() {
                    if let Some(title) = world.get::<component::Title>(entity) {
                        context.title = title.0.clone();
                    }
                    if let Some(headline) = world.get::<component::Headline>(entity) {
                        context.headline = headline.0.clone();
                    }
                    if let Some(version) = world.get::<component::Version>(entity) {
                        context.version = Some(version.0);
                    }
                    if let Some(pending) = world.get::<component::PendingCall>(entity) {
                        context.pending = Some(pending.0);
                    }
                }
            }
            InteractableId::Wall(route) => {
                if let Some(entity) = world.resource::<SceneIndex>().walls.get(route).copied()
                    && let Some(wall) = world.get::<component::Wall>(entity)
                {
                    context.title = wall.label.clone();
                }
                if context.title.is_empty()
                    && let Some(wall) = world.resource::<WorldConfig>().walls.get(route.0 as usize)
                {
                    context.title = if wall.label.is_empty() {
                        wall.view.clone()
                    } else {
                        wall.label.clone()
                    };
                }
            }
            InteractableId::Room(key) => {
                if let Some(entity) = world.resource::<SceneIndex>().rooms.get(key).copied()
                    && let Some(room) = world.get::<component::Room>(entity)
                {
                    context.title = room.label.clone();
                }
                if context.title.is_empty()
                    && let Some(room) = world.resource::<WorldConfig>().rooms.get(key.0 as usize)
                {
                    context.title = room.label.clone();
                }
            }
        }
        let manifest = world.resource::<ActionManifest>();
        context.actions = manifest
            .entries
            .iter()
            .map(|(name, entry)| ActionInfo {
                name: name.clone(),
                effect: entry.effect.clone(),
                confirm: entry.confirm.clone(),
                scopes: entry.scopes.clone(),
                idempotent: entry.idempotent,
            })
            .collect();
        if let Some(problem) = &world.resource::<LastProblem>().problem {
            context.problem = Some(problem.clone());
        }
        context
    }

    pub fn save(&self) -> SessionSnapshot {
        let session = self.app.world().resource::<SessionState>();
        let rig = self.app.world().resource::<CameraRig>();
        SessionSnapshot {
            seat: session.seat,
            role: session.role.clone(),
            floor: session.floor,
            sheet: session.sheet.clone(),
            selection: session.selection.clone(),
            camera: CameraSnapshot {
                mode: rig.mode,
                distance: rig.distance,
            },
        }
    }

    pub fn load(&mut self, snapshot: &SessionSnapshot) {
        let world = self.app.world_mut();
        {
            let mut session = world.resource_mut::<SessionState>();
            session.seat = snapshot.seat;
            session.role = snapshot.role.clone();
            session.floor = snapshot.floor;
            session.sheet = snapshot.sheet.clone();
            session.selection = snapshot.selection.clone();
        }
        {
            let mut rig = world.resource_mut::<CameraRig>();
            rig.mode = snapshot.camera.mode;
            rig.distance = snapshot.camera.distance;
        }
    }
}

/// The plugin: resources, messages, sets and systems, in the ECS design's order.
pub struct WalkWorldPlugin;

impl Plugin for WalkWorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(WorldClock::default())
            .insert_resource(ActionManifest::default())
            .insert_resource(Outbox::default())
            .insert_resource(SnapshotGeneration::default())
            .insert_resource(SessionState::default())
            .insert_resource(CameraRig::default())
            .insert_resource(FrameViewRes::default())
            .insert_resource(Rand64::new(1))
            .insert_resource(PromptState::default())
            .insert_resource(LastProblem::default())
            .insert_resource(Intent::default())
            .insert_resource(CallSeq::default())
            .insert_resource(RecordIndex::default())
            .insert_resource(SceneIndex::default())
            .insert_resource(FloorSceneCache::default())
            .insert_resource(AndonMirror::default())
            .insert_resource(PresenceState::default())
            .insert_resource(RoleCatalog::default())
            .insert_resource(LastSeq::default())
            .insert_resource(StairTransit::default())
            .add_message::<message::InputIn>()
            .add_message::<message::SnapshotIn>()
            .add_message::<message::DeltaIn>()
            .add_message::<message::ReceiptIn>()
            .add_message::<message::ActionRequested>()
            .add_message::<message::ValidatedRequested>()
            .add_message::<message::ActionResolved>()
            .add_message::<message::PromptChanged>()
            .add_message::<message::FloorChanged>()
            .add_message::<message::AndonRequested>()
            .add_message::<message::AndonStateIn>()
            .add_message::<message::RoleAssumed>()
            .add_message::<message::PresenceIn>()
            .add_message::<message::ResyncRequested>()
            .configure_sets(
                FixedUpdate,
                (
                    system::IntentSet,
                    system::LocomotionSet,
                    system::CollisionSet,
                    system::VerticalSet,
                    system::SceneSet,
                    system::InteractionSet,
                    system::CameraSet,
                    system::AnimationSet,
                    system::MoodSet,
                    system::OutboxSet,
                )
                    .chain(),
            )
            .configure_sets(
                Update,
                (system::ProjectionSet, system::RenderPrepareSet).chain(),
            )
            .add_systems(
                FixedUpdate,
                (
                    system::intent::read_input.in_set(system::IntentSet),
                    system::intent::validate_against_manifest.in_set(system::IntentSet),
                    system::locomotion::apply_intent.in_set(system::LocomotionSet),
                    system::collision::integrate.in_set(system::CollisionSet),
                    system::collision::resolve_walls.in_set(system::CollisionSet),
                    system::vertical::integrate_stairs.in_set(system::VerticalSet),
                    system::vertical::lift_transit.in_set(system::VerticalSet),
                    view::activate_floor.in_set(system::SceneSet),
                    system::interaction::resolve_proximity.in_set(system::InteractionSet),
                    system::interaction::resolve_pick.in_set(system::InteractionSet),
                    system::interaction::resolve_andon.in_set(system::InteractionSet),
                    system::interaction::resolve_role_switch.in_set(system::InteractionSet),
                    system::camera::follow.in_set(system::CameraSet),
                    system::camera::boom_collision.in_set(system::CameraSet),
                    system::animation::advance_phase.in_set(system::AnimationSet),
                    system::animation::apply_moodlets_expiry.in_set(system::AnimationSet),
                    system::mood::derive_mood.in_set(system::MoodSet),
                    system::mood::derive_badges.in_set(system::MoodSet),
                    system::outbox::drain_requests.in_set(system::OutboxSet),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    projection::apply_snapshot,
                    projection::apply_delta,
                    system::outbox::apply_receipt,
                    projection::apply_andon,
                    projection::apply_presence,
                    projection::despawn_absent,
                )
                    .chain()
                    .in_set(system::ProjectionSet),
            )
            .add_systems(
                Update,
                view::build_frame_view.in_set(system::RenderPrepareSet),
            );
    }
}
