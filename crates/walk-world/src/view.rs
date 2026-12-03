//! The frame view and the sheet context: the renderer's only input and the sheet's only input.
//! The view is quantized so the native and wasm hashes can be compared; the node list carries
//! the active floor only (ECS §13).

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::building::LinkKind;
use crate::command::Problem;
use crate::component::{
    Agent, AndonCord, AndonState, Avatar, Badge, CameraMode, FloorId, InRoom, Interactable,
    LiftPhase, Mood, OnFloor, PlayerToken, Position, Room, Title, VerticalLink, Wall,
};
use crate::entity::{CallId, InteractableId, LevelId, RecordRef, RoomKey};
use crate::message::FloorChanged;
use crate::resource::{
    AndonMirror, CameraRig, FloorSceneCache, FrameViewRes, LastProblem, PromptState, RoleCatalog,
    SceneIndex, SessionState, WorldConfig,
};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CameraView {
    pub mode: CameraMode,
    pub position: [f32; 3],
    #[serde(default)]
    pub target: [f32; 3],
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub pitch: f32,
    #[serde(default)]
    pub fov: f32,
}

/// One draw-list node: the translation is `transform`, the rotation `facing`, the scale `size`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NodeView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<InteractableId>,
    pub kind: String,
    #[serde(default)]
    pub floor: LevelId,
    pub transform: [f32; 3],
    pub size: [f32; 2],
    pub facing: f32,
    pub tint: String,
    #[serde(default)]
    pub material: String,
    pub label: String,
}

/// A vertical link's state for the HUD: stairs are `up`/`down`, the lift is its phase.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VerticalView {
    pub kind: String,
    pub floor: LevelId,
    pub state: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OverlayView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<InteractableId>,
    pub kind: String,
    pub anchor: [f32; 3],
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FrameView {
    pub camera: CameraView,
    pub nodes: Vec<NodeView>,
    #[serde(default)]
    pub vertical: Vec<VerticalView>,
    pub overlays: Vec<OverlayView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<InteractableId>,
    #[serde(default)]
    pub floor: LevelId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<RoomKey>,
}

/// One action offered by the sheet, already gated by the manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActionInfo {
    pub name: String,
    pub effect: String,
    pub confirm: String,
    pub scopes: Vec<String>,
    pub idempotent: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SheetContext {
    pub interactable: Option<InteractableId>,
    pub title: String,
    pub headline: String,
    pub version: Option<u64>,
    pub actions: Vec<ActionInfo>,
    pub pending: Option<CallId>,
    pub problem: Option<Problem>,
}

fn q(value: f32) -> f32 {
    (value * 1000.0).round() / 1000.0
}

fn qv(value: crate::component::Vec3) -> [f32; 3] {
    [q(value.x), q(value.y), q(value.z)]
}

/// Load the scene for the avatar's level and free the previous one, then derive the draw list.
/// Only the active floor is in the view (ECS §6/§13).
#[allow(clippy::too_many_arguments)]
pub fn activate_floor(
    mut commands: Commands,
    mut changes: MessageReader<FloorChanged>,
    config: Res<WorldConfig>,
    andon: Res<AndonMirror>,
    mut cache: ResMut<FloorSceneCache>,
    mut scene: ResMut<SceneIndex>,
) {
    let Some(change) = changes.read().last().copied() else {
        return;
    };
    if cache.floor == Some(change.to) {
        return;
    }
    for entity in cache.entities.drain(..) {
        commands.entity(entity).despawn();
    }
    scene.rooms.clear();
    scene.walls.clear();
    let spawned = crate::scene::spawn_floor(
        &mut commands,
        &config,
        change.to,
        andon.engaged,
        &andon.reason,
    );
    scene.rooms = spawned.rooms;
    scene.walls = spawned.walls;
    cache.floor = Some(change.to);
    cache.entities = spawned.entities;
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::type_complexity)]
pub fn build_frame_view(
    rig: Res<CameraRig>,
    prompt: Res<PromptState>,
    session: Res<SessionState>,
    last: Res<LastProblem>,
    catalog: Res<RoleCatalog>,
    mirror: Res<AndonMirror>,
    rooms: Query<(&Position, &Room, &FloorId)>,
    walls: Query<(&Position, &Wall, &Interactable, &FloorId)>,
    records: Query<(&Position, &Title, &RecordRef)>,
    cords: Query<(&Position, &AndonCord, &AndonState, &FloorId)>,
    stairs: Query<(&Position, &VerticalLink, &FloorId)>,
    lift: Query<(&Position, &VerticalLink), Without<FloorId>>,
    agents: Query<(&Position, &Agent, &FloorId)>,
    players: Query<(&Position, &PlayerToken, &FloorId)>,
    avatar: Query<(&Position, &InRoom, &Mood, &Badge, &OnFloor), With<Avatar>>,
    mut frame: ResMut<FrameViewRes>,
) {
    let mut nodes: Vec<NodeView> = Vec::new();
    let mut overlays: Vec<OverlayView> = Vec::new();
    let mut vertical: Vec<VerticalView> = Vec::new();
    let mut room_key = None;
    let mut active = LevelId::default();
    if let Ok((_, _, _, _, floor)) = avatar.single() {
        active = floor.0;
    }

    for (position, room, floor) in &rooms {
        if floor.0 != active {
            continue;
        }
        nodes.push(NodeView {
            id: Some(InteractableId::Room(room.key)),
            kind: "room".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [q(room.size.x), q(room.size.z)],
            facing: 0.0,
            tint: "#f8efd9".into(),
            material: "plaster".into(),
            label: room.label.clone(),
        });
    }

    for (position, wall, interactable, floor) in &walls {
        if floor.0 != active {
            continue;
        }
        nodes.push(NodeView {
            id: Some(interactable.target.clone()),
            kind: "wall".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [0.56, 0.8],
            facing: 0.0,
            tint: "#2f8070".into(),
            material: "wood".into(),
            label: wall.label.clone(),
        });
    }

    for (position, title, reference) in &records {
        nodes.push(NodeView {
            id: Some(InteractableId::Record(reference.0.clone())),
            kind: "record".into(),
            floor: active,
            transform: qv(position.0),
            size: [0.4, 0.4],
            facing: 0.0,
            tint: "#ab7744".into(),
            material: "paper".into(),
            label: title.0.clone(),
        });
    }

    for (position, _cord, state, floor) in &cords {
        if floor.0 != active {
            continue;
        }
        nodes.push(NodeView {
            id: None,
            kind: "andon".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [0.3, 0.7],
            facing: 0.0,
            tint: if state.engaged { "#b23a2a" } else { "#d96a5a" }.into(),
            material: "rope".into(),
            label: if state.engaged {
                "Andon stop".to_owned()
            } else {
                "Andon cord".to_owned()
            },
        });
    }

    for (position, link, floor) in &stairs {
        if floor.0 != active || link.kind != LinkKind::Stair {
            continue;
        }
        let up = link.lower == floor.0;
        nodes.push(NodeView {
            id: None,
            kind: "stair".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [0.8, 0.6],
            facing: 0.0,
            tint: "#8a5a30".into(),
            material: "stone".into(),
            label: if up { "Stairs up" } else { "Stairs down" }.into(),
        });
        vertical.push(VerticalView {
            kind: "stair".into(),
            floor: floor.0,
            state: if up { "up" } else { "down" }.into(),
        });
    }

    if let Ok((position, link)) = lift.single()
        && link.kind == LinkKind::Lift
    {
        nodes.push(NodeView {
            id: None,
            kind: "lift".into(),
            floor: active,
            transform: qv(position.0),
            size: [1.0, 1.0],
            facing: 0.0,
            tint: "#6d4726".into(),
            material: "metal".into(),
            label: "Lift".into(),
        });
        vertical.push(VerticalView {
            kind: "lift".into(),
            floor: link.state.at,
            state: match link.state.phase {
                LiftPhase::Idle => "idle",
                LiftPhase::Arriving => "arriving",
                LiftPhase::Boarded => "boarded",
                LiftPhase::Traveling => "traveling",
            }
            .into(),
        });
    }

    for (position, agent, floor) in &agents {
        if floor.0 != active {
            continue;
        }
        nodes.push(NodeView {
            id: None,
            kind: "agent".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [0.3, 0.6],
            facing: 0.0,
            tint: "#4aa38f".into(),
            material: "cloth".into(),
            label: agent.role.0.clone(),
        });
    }

    for (position, player, floor) in &players {
        if floor.0 != active {
            continue;
        }
        nodes.push(NodeView {
            id: None,
            kind: "player".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [0.3, 0.6],
            facing: 0.0,
            tint: "#2f8070".into(),
            material: "cloth".into(),
            label: player.id.clone(),
        });
    }

    if let Ok((position, in_room, mood, badge, floor)) = avatar.single() {
        nodes.push(NodeView {
            id: None,
            kind: "avatar".into(),
            floor: floor.0,
            transform: qv(position.0),
            size: [0.3, 0.6],
            facing: 0.0,
            tint: "#8fd14f".into(),
            material: "cloth".into(),
            label: "You".into(),
        });
        room_key = in_room.0;
        if !mood.label.is_empty() {
            overlays.push(OverlayView {
                id: None,
                kind: "mood".into(),
                anchor: qv(position.0),
                text: mood.label.clone(),
            });
        }
        if badge.count > 0 {
            overlays.push(OverlayView {
                id: None,
                kind: "badge".into(),
                anchor: qv(position.0),
                text: format!("{} {}", badge.count, badge.kind),
            });
        }
    }

    if let Some(role) = &session.role {
        let title = catalog
            .get(&role.0)
            .map(|spec| spec.title.clone())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| role.0.clone());
        overlays.push(OverlayView {
            id: None,
            kind: "role".into(),
            anchor: [0.0, 0.0, 0.0],
            text: title,
        });
    }

    if mirror.engaged {
        overlays.push(OverlayView {
            id: None,
            kind: "andon".into(),
            anchor: [0.0, 0.0, 0.0],
            text: if mirror.reason.is_empty() {
                "Change work is stopped".into()
            } else {
                format!("Change work is stopped: {}", mirror.reason)
            },
        });
    }

    if let Some(target) = &prompt.target {
        overlays.push(OverlayView {
            id: Some(target.clone()),
            kind: "prompt".into(),
            anchor: [0.0, 0.0, 0.0],
            text: prompt.text.clone(),
        });
    }

    if let Some(problem) = &last.problem {
        overlays.push(OverlayView {
            id: None,
            kind: "problem".into(),
            anchor: [0.0, 0.0, 0.0],
            text: problem.detail.clone(),
        });
    }

    nodes.sort_by(|a, b| a.id.cmp(&b.id).then_with(|| a.kind.cmp(&b.kind)));

    frame.0 = FrameView {
        camera: CameraView {
            mode: rig.mode,
            position: qv(rig.position),
            target: qv(rig.focus),
            yaw: q(rig.yaw),
            pitch: q(rig.pitch),
            fov: 60.0,
        },
        nodes,
        vertical,
        overlays,
        highlight: session.selection.clone(),
        floor: active,
        room: room_key,
    };
}

/// The canonical hash both the native replay test and the wasm world spec compare.
pub fn hash_view(view: &FrameView) -> String {
    let json = serde_json::to_string(view).unwrap_or_default();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&json, &mut hasher);
    format!("{:016x}", std::hash::Hasher::finish(&hasher))
}
