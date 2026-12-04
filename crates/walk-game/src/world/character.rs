//! GLB character rigs with idle, walk and jog transitions driven by actual movement.

use bevy::animation::AnimatedBy;
use bevy::animation::prelude::{AnimationGraph, AnimationGraphHandle, AnimationPlayer};
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldAsset;

use crate::building::scene::FigureMarker;
use crate::model::locomotion::Gait;

use super::{Avatar, input::Motion, travel::Travel};

#[derive(Resource)]
pub struct Character {
    gltf: Handle<bevy::gltf::Gltf>,
    pub scene: Handle<WorldAsset>,
    pub staff: Handle<WorldAsset>,
    pub monitor: Handle<WorldAsset>,
    clips: [Handle<AnimationClip>; 4],
    staff_idle: Handle<AnimationClip>,
}

#[derive(Resource, Default)]
pub struct CharacterWalk {
    player: Option<Rig>,
    staff: Option<Rig>,
    pub walking: bool,
    gait: Gait,
}

struct Rig {
    nodes: Vec<AnimationNodeIndex>,
    graph: Handle<AnimationGraph>,
    durations: [f32; 4],
}

#[derive(Component)]
pub(crate) struct IgnoreScenePicking;

#[derive(Component)]
pub(crate) struct ActorAnimation {
    avatar: bool,
    nodes: Vec<AnimationNodeIndex>,
    phase: f32,
}

#[derive(Resource, Default)]
pub struct CharacterStatus {
    pub gltf: bool,
    pub clip: bool,
    pub graph: bool,
    pub players: usize,
    pub targets: usize,
    pub wired: usize,
    pub elapsed: f32,
}

pub fn load(asset_server: Res<AssetServer>, mut commands: Commands) {
    let player = "models/demo-sam.glb";
    let staff = "models/demo-maya.glb";
    commands.insert_resource(Character {
        gltf: asset_server.load(player),
        scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(player)),
        staff: asset_server.load(GltfAssetLabel::Scene(0).from_asset(staff)),
        monitor: asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/demo-monitor.glb")),
        // Idle_Standing, Walk_Relaxed, Walk_Brisk, Jog in the licensed source.
        clips: [0, 1, 2, 3]
            .map(|clip| asset_server.load(GltfAssetLabel::Animation(clip).from_asset(player))),
        staff_idle: asset_server.load(GltfAssetLabel::Animation(0).from_asset(staff)),
    });
}

pub fn build_walk(
    mut graphs: ResMut<Assets<AnimationGraph>>,
    character: Res<Character>,
    mut walk: ResMut<CharacterWalk>,
    clips: Res<Assets<AnimationClip>>,
) {
    if walk.player.is_none() && character.clips.iter().all(|clip| clips.contains(clip)) {
        let (graph, nodes) = AnimationGraph::from_clips(character.clips.clone());
        walk.player = Some(Rig {
            nodes,
            graph: graphs.add(graph),
            durations: std::array::from_fn(|i| clips.get(&character.clips[i]).unwrap().duration()),
        });
    }
    if walk.staff.is_none() && clips.contains(&character.staff_idle) {
        let (graph, node) = AnimationGraph::from_clip(character.staff_idle.clone());
        walk.staff = Some(Rig {
            nodes: vec![node],
            graph: graphs.add(graph),
            durations: [0.0; 4],
        });
    }
}

/// The glTF animation owner has an AnimationPlayer but needs a game graph.
pub fn attach_players(
    mut commands: Commands,
    walk: Res<CharacterWalk>,
    roots: Query<(Entity, &AnimatedBy), Without<AnimationGraphHandle>>,
    parents: Query<&ChildOf>,
    avatars: Query<(), With<Avatar>>,
    figures: Query<&FigureMarker>,
) {
    for (entity, animated_by) in &roots {
        if animated_by.0 != entity {
            continue;
        }
        let mut ancestor = entity;
        while let Ok(parent) = parents.get(ancestor) {
            ancestor = parent.parent();
            let figure = figures.get(ancestor).ok();
            let avatar = avatars.contains(ancestor);
            if !avatar && figure.is_none() {
                continue;
            }
            let rig = if figure.is_some_and(|figure| figure.maya) {
                &walk.staff
            } else {
                &walk.player
            };
            if let Some(rig) = rig {
                commands.entity(entity).insert((
                    AnimationPlayer::default(),
                    AnimationGraphHandle(rig.graph.clone()),
                    ActorAnimation {
                        avatar,
                        nodes: rig.nodes.clone(),
                        phase: figure.map_or(0.0, |figure| figure.phase),
                    },
                ));
            }
            break;
        }
    }
}

/// Mark each imported mesh once it has an ancestor that delegates pointer hits to game fixtures.
pub fn configure_picking(
    mut commands: Commands,
    meshes: Query<Entity, (With<Mesh3d>, Without<Pickable>)>,
    parents: Query<&ChildOf>,
    ignore: Query<(), With<IgnoreScenePicking>>,
) {
    for entity in &meshes {
        let mut ancestor = entity;
        while let Ok(parent) = parents.get(ancestor) {
            ancestor = parent.parent();
            if ignore.contains(ancestor) {
                commands.entity(entity).insert(Pickable::IGNORE);
                break;
            }
        }
    }
}

pub fn track_status(
    character: Res<Character>,
    gltfs: Res<Assets<bevy::gltf::Gltf>>,
    walk: Res<CharacterWalk>,
    players: Query<&AnimationPlayer>,
    targets: Query<&AnimatedBy, With<bevy::animation::AnimationTargetId>>,
    mut status: ResMut<CharacterStatus>,
) {
    status.gltf = gltfs.contains(&character.gltf);
    status.clip = walk.player.is_some();
    status.graph = status.clip;
    status.players = players.iter().count();
    status.targets = targets.iter().count();
    status.wired = targets
        .iter()
        .filter(|target| players.contains(target.0))
        .count();
    status.elapsed = players
        .iter()
        .flat_map(|player| player.playing_animations().map(|(_, clip)| clip.elapsed()))
        .fold(0.0, f32::max);
}

pub(super) fn drive_avatar(
    time: Res<Time>,
    motion: Res<Motion>,
    travel: Res<Travel>,
    mut walk: ResMut<CharacterWalk>,
    mut players: Query<(&ActorAnimation, &mut AnimationPlayer)>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let moving = motion.speed > 0.18 && !travel.lift_locks_movement();
    let direction = if moving {
        motion.direction.normalize_or_zero() * 0.8 + motion.intent * 0.2
    } else {
        motion.intent
    };
    if direction.length_squared() > 0.01 {
        let facing = direction.x.atan2(direction.y);
        let target = Quat::from_rotation_y(facing);
        avatar.rotation = avatar
            .rotation
            .slerp(target, 1.0 - (-12.0 * time.delta_secs()).exp());
    }
    walk.walking = moving;
    let Some(durations) = walk.player.as_ref().map(|rig| rig.durations) else {
        return;
    };
    walk.gait.advance(
        motion.speed,
        motion.direction.length(),
        time.delta_secs().min(0.1),
        durations,
        travel.stairs.is_some(),
    );
    for (actor, mut player) in &mut players {
        if !actor.avatar {
            let idle = actor.nodes[0];
            if player.animation(idle).is_none() {
                player.play(idle).repeat().set_seek_time(actor.phase % 5.0);
            }
            continue;
        }
        for (index, &node) in actor.nodes.iter().enumerate() {
            let weight = walk.gait.weights[index];
            if weight < 0.002 {
                player.stop(node);
                continue;
            }
            let animation = player.play(node).repeat().set_weight(weight);
            if index != 0 {
                animation
                    .set_speed(0.0)
                    .set_seek_time(walk.gait.phase * durations[index]);
            }
        }
    }
}
