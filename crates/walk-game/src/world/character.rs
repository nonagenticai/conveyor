//! GLB character rigs with idle, walk and jog transitions driven by actual movement.

use bevy::animation::AnimatedBy;
use bevy::animation::prelude::{AnimationGraph, AnimationGraphHandle, AnimationPlayer};
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use crate::building::scene::FigureMarker;
use crate::model::locomotion::Gait;

use super::{Avatar, input::Motion, travel::Travel};

#[derive(Resource)]
pub struct Character {
    sam: Handle<Gltf>,
    maya: Handle<Gltf>,
    monitor: Handle<Gltf>,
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
pub(crate) enum DemoModel {
    Sam,
    Maya,
    Monitor,
}

#[derive(Component)]
pub(crate) struct ActorAnimation {
    avatar: bool,
    nodes: Vec<AnimationNodeIndex>,
    phase: f32,
    /// The figure root this player belongs to (`None` for the avatar): the seating system's
    /// phase freezes the idle clip while the colleague occupies its seat.
    figure: Option<Entity>,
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
    // Load each GLB once. Concurrent requests for its scene and animation labels can
    // each fetch the whole file before the first load publishes those subassets.
    commands.insert_resource(Character {
        sam: asset_server.load("models/demo-sam.glb"),
        maya: asset_server.load("models/demo-maya.glb"),
        monitor: asset_server.load("models/demo-monitor.glb"),
    });
}

pub(super) fn attach_models(
    mut commands: Commands,
    character: Res<Character>,
    gltfs: Res<Assets<Gltf>>,
    models: Query<(Entity, &DemoModel), Without<WorldAssetRoot>>,
) {
    for (entity, model) in &models {
        let gltf = match model {
            DemoModel::Sam => &character.sam,
            DemoModel::Maya => &character.maya,
            DemoModel::Monitor => &character.monitor,
        };
        if let Some(scene) = gltfs.get(gltf).and_then(|gltf| gltf.scenes.first()) {
            commands
                .entity(entity)
                .insert(WorldAssetRoot(scene.clone()));
        }
    }
}

pub fn build_walk(
    mut graphs: ResMut<Assets<AnimationGraph>>,
    character: Res<Character>,
    mut walk: ResMut<CharacterWalk>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
) {
    // Sam's source order is Idle_Standing, Walk_Relaxed, Walk_Brisk, Jog.
    if walk.player.is_none()
        && let Some(sam) = gltfs.get(&character.sam)
        && let Some(animations) = sam.animations.first_chunk::<4>()
        && animations.iter().all(|clip| clips.contains(clip))
    {
        let (graph, nodes) = AnimationGraph::from_clips(animations.iter().cloned());
        walk.player = Some(Rig {
            nodes,
            graph: graphs.add(graph),
            durations: std::array::from_fn(|i| clips.get(&animations[i]).unwrap().duration()),
        });
    }
    if walk.staff.is_none()
        && let Some(maya) = gltfs.get(&character.maya)
        && let Some(idle) = maya.animations.first()
        && clips.contains(idle)
    {
        let (graph, node) = AnimationGraph::from_clip(idle.clone());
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
        let mut figure_root = None;
        let mut ancestor = entity;
        while let Ok(parent) = parents.get(ancestor) {
            ancestor = parent.parent();
            let figure = figures.get(ancestor).ok();
            let avatar = avatars.contains(ancestor);
            if !avatar && figure.is_none() {
                continue;
            }
            if figure.is_some() {
                figure_root = Some(ancestor);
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
                        figure: figure_root,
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
    gltfs: Res<Assets<Gltf>>,
    walk: Res<CharacterWalk>,
    players: Query<&AnimationPlayer>,
    targets: Query<&AnimatedBy, With<bevy::animation::AnimationTargetId>>,
    mut status: ResMut<CharacterStatus>,
) {
    status.gltf = gltfs.contains(&character.sam);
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
    mut motion: ResMut<Motion>,
    travel: Res<Travel>,
    mut walk: ResMut<CharacterWalk>,
    seated: Query<&crate::building::scene::SeatedAgent>,
    mut players: Query<(&ActorAnimation, &mut AnimationPlayer)>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    let distance = std::mem::take(&mut motion.distance);
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let moving = motion.ground.speed > 0.18 && !travel.lift.locks_movement();
    let direction = if moving {
        motion.ground.direction.normalize_or_zero() * 0.8 + motion.ground.intent * 0.2
    } else {
        motion.ground.intent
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
        motion.ground.speed,
        distance,
        time.delta_secs().min(0.1),
        durations,
        travel.stairs.is_some(),
    );
    for (actor, mut player) in &mut players {
        if !actor.avatar {
            let idle = actor.nodes[0];
            let occupied = actor
                .figure
                .and_then(|figure| seated.get(figure).ok())
                .is_some_and(|agent| agent.assignment.seated());
            if occupied {
                // No rig carries a sitting clip, so the seated pose is the documented
                // compromise (`model::seating`): the seating system lowers the figure to seat
                // height, and this freezes a deterministic idle frame in place of the sway.
                let animation = player.play(idle).repeat();
                animation.set_speed(0.0).set_seek_time(actor.phase % 5.0);
            } else if player.animation(idle).is_none() {
                player.play(idle).repeat().set_seek_time(actor.phase % 5.0);
            } else if let Some(animation) = player.animation_mut(idle) {
                // A released colleague resumes its idle from the frozen frame.
                animation.set_speed(1.0);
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
