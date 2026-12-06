//! Resources: the only clock, the manifest, the outbox, the generation guard, the session and
//! the last frame view.

use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::building::BuildingGraph;
use crate::command::{ActionCall, Problem};
use crate::component::{CameraMode, Vec2, Vec3};
use crate::entity::{CallId, InteractableId, LevelId, RoleKey, RoomKey, RouteId, SeatId};
use crate::view::FrameView;
use bevy_ecs::entity::Entity;
use std::collections::BTreeMap;

/// The only clock a system may read.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldClock {
    pub tick: u64,
}

/// One action's gate data, loaded from `actions.describe` by the shell.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub effect: String,
    pub confirm: String,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub idempotent: bool,
    #[serde(default)]
    pub spec_hash: String,
}

/// The manifest is the UI's contract: an action absent here is not offered.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionManifest {
    pub entries: BTreeMap<String, ManifestEntry>,
}

impl ActionManifest {
    pub fn get(&self, name: &str) -> Option<&ManifestEntry> {
        self.entries.get(name)
    }

    pub fn insert(&mut self, name: impl Into<String>, entry: ManifestEntry) {
        self.entries.insert(name.into(), entry);
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Intents awaiting the shell's transport; drained by `WalkWorld::drain_calls`.
#[derive(Resource, Clone, Debug, Default)]
pub struct Outbox {
    pub queue: Vec<ActionCall>,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnapshotGeneration {
    pub generation: u64,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CameraRig {
    pub mode: CameraMode,
    pub focus: Vec3,
    pub position: Vec3,
    pub distance: f32,
    /// The camera preferences the shell drives; the boom never derives an angle.
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub pitch: f32,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionState {
    pub seat: SeatId,
    #[serde(default)]
    pub role: Option<RoleKey>,
    #[serde(default)]
    pub floor: LevelId,
    pub sheet: Option<InteractableId>,
    pub selection: Option<InteractableId>,
}

/// One stair flight in progress (ECS §6). `distance` runs from the departure landing along `dir`
/// to `STAIR_RUN`; the height above the departure plane is `distance / STAIR_RUN * STOREY_HEIGHT`,
/// signed by whether the avatar departed the lower or the upper floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairLeg {
    pub lower: LevelId,
    pub upper: LevelId,
    /// The node the flight starts from, in floor coordinates.
    pub node: Vec2,
    /// The unit travel direction (the stair's canonical axis).
    pub dir: Vec2,
    pub distance: f32,
    pub departure: LevelId,
}

impl StairLeg {
    /// The floor a completed traversal selects.
    pub fn target(&self) -> LevelId {
        if self.departure == self.lower {
            self.upper
        } else {
            self.lower
        }
    }

    /// Whether the avatar is climbing away from the lower floor.
    pub fn ascending(&self) -> bool {
        self.departure == self.lower
    }
}

/// The avatar's transient stair state; cleared when it leaves the flight (ECS §6). A resource, not
/// a component, so the system can set and clear it inside one fixed tick without a deferred flush.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct StairTransit(pub Option<StairLeg>);

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct FrameViewRes(pub FrameView);

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rand64 {
    state: u64,
}

impl Rand64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }
}

/// The proximity prompt the frame view draws and the interaction sheet opens.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PromptState {
    pub target: Option<InteractableId>,
    pub text: String,
}

/// The last refusal or transport failure, surfaced on the subject and in the sheet.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct LastProblem {
    pub call: Option<CallId>,
    pub problem: Option<Problem>,
}

/// The movement intent for this tick; written by `read_input`, consumed by `apply_intent`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    pub direction: Vec2,
}

/// The monotonic call counter; a call id is stable across a retry.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CallSeq {
    pub next: u64,
}

impl CallSeq {
    pub fn take(&mut self) -> CallId {
        self.next += 1;
        CallId(self.next)
    }
}

/// The forward index from a record key to its mirrored entity; written only by projection.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordIndex {
    pub entities: BTreeMap<crate::entity::RecordKey, bevy_ecs::entity::Entity>,
}

/// The scene-only reverse index: the route and room entities the sheet needs.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneIndex {
    pub walls: BTreeMap<RouteId, Entity>,
    pub rooms: BTreeMap<RoomKey, Entity>,
}

/// The active floor's scene entities; one floor at a time (ECS §5).
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct FloorSceneCache {
    pub floor: Option<LevelId>,
    pub entities: Vec<Entity>,
}

/// The mirrored tenant andon state, fed by `push_andon` (ECS §5).
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct AndonMirror {
    pub engaged: bool,
    pub reason: String,
}

/// A role the tenant configures; assuming one selects a preset, never a permission.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleSpec {
    pub key: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub floor: Option<LevelId>,
}

/// The tenant's roles, for role assumption (ECS §5).
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleCatalog {
    #[serde(default)]
    pub roles: Vec<RoleSpec>,
}

impl RoleCatalog {
    pub fn get(&self, key: &str) -> Option<&RoleSpec> {
        self.roles.iter().find(|role| role.key == key)
    }
}

/// One agent figure's construction input, placed by department/role (ECS §3).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentConfig {
    pub id: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub floor: LevelId,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub z: f32,
}

/// Another player as the presence stream reports them (gated, ECS §5).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PresencePlayer {
    pub id: String,
    #[serde(default)]
    pub floor: LevelId,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub role: String,
}

/// The presence stream's last frame; the gated resource (ECS §5).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PresenceState {
    pub players: Vec<PresencePlayer>,
}

/// The construction inputs: the census rooms, walls, the building graph, the roles and the
/// agent figures. Every field is additive so a shell that predates it still parses.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldConfig {
    pub seed: u64,
    #[serde(default)]
    pub rooms: Vec<RoomConfig>,
    #[serde(default)]
    pub walls: Vec<WallConfig>,
    #[serde(default)]
    pub building: BuildingGraph,
    #[serde(default)]
    pub roles: Vec<RoleSpec>,
    #[serde(default)]
    pub agents: Vec<AgentConfig>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoomConfig {
    pub id: String,
    #[serde(default)]
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WallConfig {
    #[serde(default)]
    pub route: String,
    #[serde(default)]
    pub room: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub view: String,
}

impl WorldConfig {
    /// The default eight rooms when the shell has no census yet (tests and the first boot).
    pub fn with_default_rooms() -> Self {
        let rooms = [
            "portfolio",
            "organisation",
            "procedures",
            "governance",
            "knowledge",
            "measure",
            "operations",
            "utilities",
        ]
        .into_iter()
        .map(|id| RoomConfig {
            id: id.to_owned(),
            label: id.to_owned(),
        })
        .collect();
        Self {
            seed: 1,
            rooms,
            walls: Vec::new(),
            building: BuildingGraph::default(),
            roles: Vec::new(),
            agents: Vec::new(),
        }
    }
}
