//! The rigged character (LOOK-2, #1407): the glTF human, its walk clip, and the players that
//! drive it.
//!
//! The avatar is a rigged model served from `web/assets/models/` (CC-BY 4.0, Cesium's
//! CesiumMan) with one walk clip. The scene spawns as a child of the avatar; the glTF loader
//! marks every animated node with `AnimatedBy(<root>)`, and each root gets its own
//! `AnimationPlayer` wired to the shared graph.
//!
//! The player that belongs to the avatar is the one whose hierarchy contains the avatar (the
//! classification is by ancestry each frame; components inserted onto spawned scene entities
//! are not a reliable anchor). The avatar's walk plays while it moves and pauses when it stops;
//! every other player holds a settled walk pose, so the room reads as people, not mannequins.

use bevy::animation::AnimatedBy;
use bevy::animation::prelude::{AnimationGraph, AnimationGraphHandle, AnimationPlayer};
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldAsset;

use super::Avatar;

/// The character's assets: one glb, its scene and its single clip.
#[derive(Resource)]
pub struct Character {
    pub gltf: Handle<bevy::gltf::Gltf>,
    pub scene: Handle<WorldAsset>,
    pub clip: Handle<AnimationClip>,
}

/// The built animation graph, shared by every player.
#[derive(Resource, Default)]
pub struct CharacterWalk {
    pub node: Option<AnimationNodeIndex>,
    pub graph: Option<Handle<AnimationGraph>>,
    /// Whether the avatar was moving on the last frame (published for the e2e surface).
    pub walking: bool,
}

/// What the asset pipeline actually built (published for the e2e surface and for diagnosis).
#[derive(Resource, Default)]
pub struct CharacterStatus {
    pub gltf: bool,
    pub clip: bool,
    pub graph: bool,
    pub players: usize,
    pub targets: usize,
}

/// The stance the floor's people hold (a walk phase with the feet apart, seconds into the clip).
const FIGURE_POSE_SECONDS: f32 = 0.45;

/// The walk's speed while the avatar moves at walking pace; the run scales it up.
const WALK_ANIM_SPEED: f32 = 1.4;

pub fn load(asset_server: Res<AssetServer>, mut commands: Commands) {
    let glb = "models/cesium_man.glb";
    commands.insert_resource(Character {
        gltf: asset_server.load(glb),
        scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(glb)),
        clip: asset_server.load(GltfAssetLabel::Animation(0).from_asset(glb)),
    });
}

/// Tracks what the pipeline has built, each frame.
pub fn track_status(
    character: Option<Res<Character>>,
    gltfs: Res<Assets<bevy::gltf::Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    walk: Res<CharacterWalk>,
    players: Query<(), With<AnimationPlayer>>,
    targets: Query<(), With<bevy::animation::AnimationTargetId>>,
    mut status: ResMut<CharacterStatus>,
) {
    let Some(character) = character else {
        return;
    };
    status.gltf = gltfs.contains(&character.gltf);
    status.clip = clips.contains(&character.clip);
    status.graph = walk.graph.is_some();
    status.players = players.iter().count();
    status.targets = targets.iter().count();
}

/// Builds the graph from the one clip once the asset is in memory.
pub fn build_walk(
    mut graphs: ResMut<Assets<AnimationGraph>>,
    character: Option<Res<Character>>,
    mut walk: ResMut<CharacterWalk>,
    clips: Res<Assets<AnimationClip>>,
) {
    let Some(character) = character else {
        return;
    };
    if walk.node.is_some() || clips.get(&character.clip).is_none() {
        return;
    }
    let (graph, node) = AnimationGraph::from_clip(character.clip.clone());
    walk.node = Some(node);
    walk.graph = Some(graphs.add(graph));
}

/// Gives every animation root its own player, wired to the shared graph.
pub fn attach_players(
    mut commands: Commands,
    walk: Res<CharacterWalk>,
    roots: Query<(Entity, &AnimatedBy), Added<AnimatedBy>>,
    player_of: Query<(), With<AnimationPlayer>>,
) {
    let Some(graph) = walk.graph.clone() else {
        return;
    };
    for (entity, animated_by) in &roots {
        // The animation root is the node that names itself as its own player root.
        if animated_by.0 != entity || player_of.contains(entity) {
            continue;
        }
        commands.entity(entity).insert((
            AnimationPlayer::default(),
            AnimationGraphHandle(graph.clone()),
        ));
    }
}

/// Walks the parent chain to decide whether `entity` belongs to `ancestor`.
fn descendant_of(mut entity: Entity, ancestor: Entity, parents: &Query<&ChildOf>) -> bool {
    for _ in 0..64 {
        if entity == ancestor {
            return true;
        }
        let Ok(parent) = parents.get(entity) else {
            return false;
        };
        entity = parent.parent();
    }
    false
}

/// Drives the avatar's walk from its movement and holds everyone else in a settled pose.
pub fn drive_avatar(
    time: Res<Time>,
    mut walk: ResMut<CharacterWalk>,
    mut players: Query<(Entity, &mut AnimationPlayer)>,
    mut avatars: Query<(Entity, &mut Transform), (With<Avatar>, Without<AnimationPlayer>)>,
    parents: Query<&ChildOf>,
    mut last: Local<Option<Vec3>>,
) {
    let Ok((avatar_entity, mut avatar)) = avatars.single_mut() else {
        return;
    };
    let position = avatar.translation;
    let previous = last.unwrap_or(position);
    *last = Some(position);
    let delta = position - previous;
    let moved = delta.length();
    // 3.2 m/s at 60 fps is ~0.05 m a frame; anything above a fifth of that is movement.
    let moving = moved > time.delta_secs() * 0.35;
    if moving {
        let facing = delta.x.atan2(delta.z);
        let target = Quat::from_rotation_y(facing);
        avatar.rotation = avatar.rotation.slerp(target, 0.25);
    }

    let Some(node) = walk.node else {
        return;
    };
    // The avatar's player is the one whose hierarchy contains the avatar.
    let avatar_player = players
        .iter()
        .map(|(entity, _)| entity)
        .find(|entity| descendant_of(*entity, avatar_entity, &parents));
    let Some(avatar_player) = avatar_player else {
        return;
    };
    for (entity, mut player) in &mut players {
        if entity == avatar_player {
            if moving {
                player.play(node).set_speed(WALK_ANIM_SPEED).resume();
            } else if let Some(animation) = player.animation_mut(node) {
                animation.pause();
            }
        } else if player.animation(node).is_none() {
            // A floor figure (a new floor's figures included): hold a settled stance.
            player.play(node).set_seek_time(FIGURE_POSE_SECONDS).pause();
        }
    }
    walk.walking = moving;
}
