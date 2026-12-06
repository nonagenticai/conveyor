//! Scene construction: the floor plan the census and the building graph describe, and the two
//! spawners that consume it — the initial world and a floor activation (ECS §6).

use bevy_ecs::prelude::*;
use std::collections::BTreeMap;

use crate::building::LinkKind;
use crate::component::{
    Agent, AndonCord, AndonState, AnimPhase, AssumedRole, Avatar, Badge, Collider, Facing, FloorId,
    Highlight, InRoom, Interactable, LiftPhase, LiftState, Mood, OnFloor, Position, Room,
    StairAxis, Vec2, Vec3, Velocity, VerticalLink, Wall,
};
use crate::entity::{InteractableId, LevelId, RoomKey, RouteId, SceneKey};
use crate::resource::{FloorSceneCache, SceneIndex, SessionState, WorldConfig};

/// The east stairwell: the up-stair and the down-stair sit here on every floor.
pub const STAIR_UP: Vec3 = Vec3::new(6.0, 0.0, -3.0);
pub const STAIR_DOWN: Vec3 = Vec3::new(-6.0, 0.0, -3.0);
/// The lift shaft and the Change Management side of a floor.
pub const LIFT_POS: Vec3 = Vec3::new(0.0, 0.0, 3.0);
pub const CORD_POS: Vec3 = Vec3::new(-6.0, 0.0, 3.0);

/// The deterministic fallback layout when the shell has no building room for a census room.
pub fn layout(index: usize) -> Vec3 {
    let column = (index % 4) as f32;
    let row = (index / 4) as f32;
    Vec3::new(column * 4.0 - 6.0, 0.0, row * 4.0 - 2.0)
}

/// The census room the entrance opens in: the lobby's room when the shell names it.
pub fn start_room(config: &WorldConfig) -> usize {
    config
        .rooms
        .iter()
        .position(|room| room.id == "operations")
        .unwrap_or(0)
}

/// The floor the entrance is on; the lobby is Operations 1 in the committed map.
pub fn start_floor(config: &WorldConfig) -> LevelId {
    config
        .rooms
        .get(start_room(config))
        .and_then(|room| config.building.level_of_room(&room.id))
        .unwrap_or_default()
}

/// One floor's planned scene, derived once and consumed by either spawner.
#[derive(Clone, Debug, Default)]
pub struct FloorPlan {
    pub floor: LevelId,
    pub rooms: Vec<RoomPlan>,
    pub walls: Vec<WallPlan>,
    pub cords: Vec<CordPlan>,
    pub stairs: Vec<StairPlan>,
    pub agents: Vec<AgentPlan>,
}

#[derive(Clone, Debug)]
pub struct RoomPlan {
    pub key: RoomKey,
    pub label: String,
    pub position: Vec3,
    pub size: Vec2,
    pub floor: LevelId,
    pub scene: SceneKey,
}

#[derive(Clone, Debug)]
pub struct WallPlan {
    pub route: RouteId,
    pub label: String,
    pub position: Vec3,
    pub floor: LevelId,
    pub scene: SceneKey,
}

#[derive(Clone, Debug)]
pub struct CordPlan {
    pub level: LevelId,
    pub position: Vec3,
    pub scene: SceneKey,
    pub engaged: bool,
    pub reason: String,
}

#[derive(Clone, Copy, Debug)]
pub struct StairPlan {
    pub lower: LevelId,
    pub upper: LevelId,
    pub up: bool,
    pub position: Vec3,
    /// The canonical flight axis: from the floor's entrance through the node (ECS §6).
    pub axis: Vec2,
    pub scene: SceneKey,
}

#[derive(Clone, Debug)]
pub struct AgentPlan {
    pub role: String,
    pub position: Vec3,
    pub floor: LevelId,
    pub scene: SceneKey,
}

/// The entities one floor activation spawned, plus the reverse lookups the sheet needs.
#[derive(Clone, Debug, Default)]
pub struct SpawnedFloor {
    pub entities: Vec<Entity>,
    pub rooms: BTreeMap<RoomKey, Entity>,
    pub walls: BTreeMap<RouteId, Entity>,
}

/// Derive the scene for one floor. The census supplies the room ids and labels; the building
/// graph supplies the floor, the coordinates and the size; the layout is the flat fallback.
pub fn floor_plan(config: &WorldConfig, level: LevelId, engaged: bool, reason: &str) -> FloorPlan {
    let building = &config.building;
    let floor_of = |index: usize| -> LevelId {
        config
            .rooms
            .get(index)
            .and_then(|room| building.level_of_room(&room.id))
            .unwrap_or_default()
    };
    let centre_of = |index: usize| -> Vec3 {
        config
            .rooms
            .get(index)
            .and_then(|room| building.room(&room.id))
            .map(|spec| Vec3::new(spec.x, 0.0, spec.z))
            .unwrap_or_else(|| layout(index))
    };

    let mut plan = FloorPlan {
        floor: level,
        ..Default::default()
    };

    for (index, room) in config.rooms.iter().enumerate() {
        if floor_of(index) != level {
            continue;
        }
        let spec = building.room(&room.id);
        let size = spec
            .map(|spec| Vec2::new(spec.w.max(0.1), spec.d.max(0.1)))
            .unwrap_or(Vec2::new(3.0, 3.0));
        plan.rooms.push(RoomPlan {
            key: RoomKey(index.min(u8::MAX as usize) as u8),
            label: room.label.clone(),
            position: centre_of(index),
            size,
            floor: level,
            scene: SceneKey(1 + index as u64),
        });
    }

    let mut per_room: BTreeMap<String, usize> = BTreeMap::new();
    for (index, wall) in config.walls.iter().enumerate() {
        let room_index = config
            .rooms
            .iter()
            .position(|room| room.id == wall.room)
            .unwrap_or(0);
        let within = {
            let counter = per_room.entry(wall.room.clone()).or_insert(0);
            let value = *counter;
            *counter += 1;
            value
        };
        if floor_of(room_index) != level {
            continue;
        }
        let centre = centre_of(room_index);
        let label = if wall.label.is_empty() {
            wall.view.clone()
        } else {
            wall.label.clone()
        };
        plan.walls.push(WallPlan {
            route: RouteId(index.min(u16::MAX as usize) as u16),
            label,
            position: Vec3::new(centre.x + (within as f32 - 1.0) * 0.6, 0.4, centre.z - 1.45),
            floor: level,
            scene: SceneKey(1000 + index as u64),
        });
    }

    for cord in &building.cords {
        if building.level_of_cord(cord) != Some(level) {
            continue;
        }
        plan.cords.push(CordPlan {
            level,
            position: CORD_POS,
            scene: SceneKey(2000 + level.0 as u64),
            engaged,
            reason: reason.to_owned(),
        });
    }

    let entrance = plan
        .rooms
        .first()
        .map(|room| room.position)
        .unwrap_or_default();
    for (index, link) in building.links.iter().enumerate() {
        if link.kind != LinkKind::Stair {
            continue;
        }
        let Some((lower, upper)) = link.levels(building) else {
            continue;
        };
        let up = level == lower;
        if !up && level != upper {
            continue;
        }
        let position = if up { STAIR_UP } else { STAIR_DOWN };
        plan.stairs.push(StairPlan {
            lower,
            upper,
            up,
            position,
            axis: flight_axis(position, entrance),
            scene: SceneKey(3000 + index as u64 * 2 + u64::from(!up)),
        });
    }

    for (index, agent) in config.agents.iter().enumerate() {
        if agent.floor != level {
            continue;
        }
        plan.agents.push(AgentPlan {
            role: agent.role.clone(),
            position: Vec3::new(agent.x, 0.0, agent.z),
            floor: level,
            scene: SceneKey(4000 + index as u64),
        });
    }

    plan
}

fn room_bundle(plan: &RoomPlan) -> impl Bundle {
    (
        crate::entity::SceneRef(plan.scene),
        Room {
            key: plan.key,
            label: plan.label.clone(),
            size: plan.size,
        },
        Position(plan.position),
        FloorId(plan.floor),
        Interactable {
            target: InteractableId::Room(plan.key),
        },
        Highlight::default(),
    )
}

fn wall_bundle(plan: &WallPlan) -> impl Bundle {
    (
        crate::entity::SceneRef(plan.scene),
        Wall {
            route: plan.route,
            label: plan.label.clone(),
        },
        Position(plan.position),
        FloorId(plan.floor),
        Collider {
            half_extents: Vec2::new(0.28, 0.08),
        },
        Interactable {
            target: InteractableId::Wall(plan.route),
        },
        Highlight::default(),
    )
}

fn cord_bundle(plan: &CordPlan) -> impl Bundle {
    (
        crate::entity::SceneRef(plan.scene),
        AndonCord { level: plan.level },
        AndonState {
            engaged: plan.engaged,
            reason: plan.reason.clone(),
        },
        Position(plan.position),
        FloorId(plan.level),
    )
}

/// The unit vector from the floor entrance through a stair node; the canonical flight axis.
fn flight_axis(node: Vec3, entrance: Vec3) -> Vec2 {
    let dx = node.x - entrance.x;
    let dz = node.z - entrance.z;
    let length = (dx * dx + dz * dz).sqrt();
    if length <= 1e-3 {
        Vec2::new(0.0, 1.0)
    } else {
        Vec2::new(dx / length, dz / length)
    }
}

fn stair_bundle(plan: &StairPlan) -> impl Bundle {
    (
        crate::entity::SceneRef(plan.scene),
        VerticalLink {
            kind: LinkKind::Stair,
            lower: plan.lower,
            upper: plan.upper,
            state: LiftState::default(),
        },
        StairAxis(plan.axis),
        Position(plan.position),
        FloorId(plan.floor_for()),
    )
}

impl StairPlan {
    fn floor_for(&self) -> LevelId {
        if self.up { self.lower } else { self.upper }
    }
}

fn agent_bundle(plan: &AgentPlan) -> impl Bundle {
    (
        crate::entity::SceneRef(plan.scene),
        Agent {
            role: crate::entity::RoleKey(plan.role.clone()),
        },
        Position(plan.position),
        FloorId(plan.floor),
    )
}

/// Spawn the lobby floor, the avatar and the lift shaft into a fresh world.
pub fn spawn_scene(world: &mut World, config: &WorldConfig) {
    let start = start_floor(config);
    let plan = floor_plan(config, start, false, "");
    let mut scene = SceneIndex::default();
    let mut entities = Vec::new();
    for room in &plan.rooms {
        let entity = world.spawn(room_bundle(room)).id();
        scene.rooms.insert(room.key, entity);
        entities.push(entity);
    }
    for wall in &plan.walls {
        let entity = world.spawn(wall_bundle(wall)).id();
        scene.walls.insert(wall.route, entity);
        entities.push(entity);
    }
    for cord in &plan.cords {
        entities.push(world.spawn(cord_bundle(cord)).id());
    }
    for stair in &plan.stairs {
        entities.push(world.spawn(stair_bundle(stair)).id());
    }
    for agent in &plan.agents {
        entities.push(world.spawn(agent_bundle(agent)).id());
    }

    let avatar_room = start_room(config);
    let position = plan
        .rooms
        .iter()
        .find(|room| room.key == RoomKey(avatar_room.min(u8::MAX as usize) as u8))
        .map(|room| room.position)
        .unwrap_or_default();
    world.spawn((
        crate::entity::SceneRef(SceneKey(5000)),
        Avatar,
        Position(position),
        Velocity::default(),
        Facing::default(),
        Collider {
            half_extents: Vec2::new(0.3, 0.3),
        },
        InRoom(Some(RoomKey(avatar_room.min(u8::MAX as usize) as u8))),
        OnFloor(start),
        AnimPhase::default(),
        Mood::default(),
        Badge::default(),
        AssumedRole(None),
        Highlight::default(),
    ));

    if let Some(link) = config.building.lift()
        && let Some((lower, upper)) = link.levels(&config.building)
    {
        world.spawn((
            crate::entity::SceneRef(SceneKey(9000)),
            VerticalLink {
                kind: LinkKind::Lift,
                lower,
                upper,
                state: LiftState {
                    phase: LiftPhase::Idle,
                    at: start,
                    target: None,
                    due_tick: 0,
                },
            },
            Position(LIFT_POS),
        ));
    }

    world.insert_resource(crate::resource::CameraRig {
        mode: crate::component::CameraMode::Third,
        focus: position,
        position: position + Vec3::new(0.0, 3.0, 4.0),
        distance: 4.0,
        yaw: 0.0,
        pitch: 0.0,
    });
    world.insert_resource(scene);
    world.insert_resource(FloorSceneCache {
        floor: Some(start),
        entities,
    });
    world.resource_mut::<SessionState>().floor = start;
}

/// Spawn one floor's scene through deferred commands, for `activate_floor`.
pub fn spawn_floor(
    commands: &mut Commands,
    config: &WorldConfig,
    level: LevelId,
    engaged: bool,
    reason: &str,
) -> SpawnedFloor {
    let plan = floor_plan(config, level, engaged, reason);
    let mut spawned = SpawnedFloor::default();
    for room in &plan.rooms {
        let entity = commands.spawn(room_bundle(room)).id();
        spawned.rooms.insert(room.key, entity);
        spawned.entities.push(entity);
    }
    for wall in &plan.walls {
        let entity = commands.spawn(wall_bundle(wall)).id();
        spawned.walls.insert(wall.route, entity);
        spawned.entities.push(entity);
    }
    for cord in &plan.cords {
        spawned
            .entities
            .push(commands.spawn(cord_bundle(cord)).id());
    }
    for stair in &plan.stairs {
        spawned
            .entities
            .push(commands.spawn(stair_bundle(stair)).id());
    }
    for agent in &plan.agents {
        spawned
            .entities
            .push(commands.spawn(agent_bundle(agent)).id());
    }
    spawned
}
