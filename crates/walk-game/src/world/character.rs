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
    /// Targets whose `AnimatedBy` names an entity that actually carries an `AnimationPlayer`.
    /// This is the wiring `animate_targets` needs; zero here means nothing can ever move.
    pub wired: usize,
    /// How far the longest-running player has advanced, in seconds. A number that never leaves
    /// zero is a player that is not playing, whatever its flags say.
    pub elapsed: f32,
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
    players: Query<&AnimationPlayer>,
    targets: Query<&AnimatedBy, With<bevy::animation::AnimationTargetId>>,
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
    let mut wired = 0;
    let mut elapsed = 0.0_f32;
    for animated_by in &targets {
        let Ok(player) = players.get(animated_by.0) else {
            continue;
        };
        wired += 1;
        for (_, animation) in player.playing_animations() {
            elapsed = elapsed.max(animation.elapsed());
        }
    }
    status.wired = wired;
    status.elapsed = elapsed;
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

/// Wires every animation root to the shared graph.
///
/// The glTF loader already inserts an empty `AnimationPlayer` on each animation root — but never
/// an `AnimationGraphHandle`, which is what actually points a player at a clip. This system keys
/// on the missing *handle*, not the missing player: skipping roots that "already had a player"
/// left all 17 players with no graph, so `advance_animations` and `animate_targets` both skipped
/// them and every character stood in the glTF's bind pose (a T-pose) however it was told to play
/// (measured 2026-12-03: `wired` 374, `elapsed` 0.0 while the avatar walked).
pub fn attach_players(
    mut commands: Commands,
    walk: Res<CharacterWalk>,
    roots: Query<(Entity, &AnimatedBy), Without<AnimationGraphHandle>>,
) {
    let Some(graph) = walk.graph.clone() else {
        return;
    };
    for (entity, animated_by) in &roots {
        // The animation root is the node that names itself as its own player root.
        if animated_by.0 != entity {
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

/// The clothing the floor's people wear, cycled by station.
///
/// The glb's own material is a runner's striped suit; at office scale that reads as nine copies
/// of one costume. Each figure gets a muted flat colour from this palette instead, and the
/// player gets [`AVATAR_TINT`] so the character being driven is the one that stands out.
pub const FIGURE_TINTS: [&str; 6] = [
    "#8d97a6", "#a8917a", "#849a90", "#b0a08d", "#77869b", "#9d8c78",
];

/// The player's own colour: a pale shirt, so the avatar is legible against the crowd.
pub const AVATAR_TINT: &str = "#e9e3d7";

/// Marks a subtree whose glTF materials have already been re-dressed.
#[derive(Component)]
pub struct Wardrobe;

/// Re-dresses the avatar and each station figure in its own flat colour, and takes them out of
/// the picking ray.
///
/// The glTF's scene spawns asynchronously under `WorldAssetRoot`, so this runs every frame until
/// a subtree actually contains a mesh material, then marks it and stops. Only the mesh materials
/// are replaced — the skinned mesh, its joints and the animation players are untouched.
///
/// The picking half is not cosmetic: a person standing at a desk is between the camera and that
/// desk's top, and meshes block lower entities by default, so clicking the desk's own screen
/// position opened nothing once the camera came down to eye level (measured 2026-12-04:
/// `platform.spec.ts` P5.3 timed out waiting for the click to select a room). People are not
/// interactive, so they do not absorb the click.
pub fn dress_characters(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    avatars: Query<Entity, (With<Avatar>, Without<Wardrobe>)>,
    figures: Query<(Entity, &crate::building::scene::FigureMarker), Without<Wardrobe>>,
    children: Query<&Children>,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let mut dress = |root: Entity,
                     hex: &str,
                     materials: &mut Assets<StandardMaterial>,
                     commands: &mut Commands| {
        let [r, g, b] = crate::model::building::hex_to_srgb(hex).unwrap_or([0.7, 0.7, 0.7]);
        let mut stack = vec![root];
        let mut dressed = 0;
        while let Some(entity) = stack.pop() {
            if let Ok(kids) = children.get(entity) {
                stack.extend(kids.iter());
            }
            let Ok(mut material) = meshes.get_mut(entity) else {
                continue;
            };
            let Some(base) = materials.get(&material.0) else {
                continue;
            };
            let mut variant = base.clone();
            variant.base_color = Color::srgb(r, g, b);
            // The runner's stripe map is what made the crowd read as one costume; a flat cloth
            // colour is what makes it read as people.
            variant.base_color_texture = None;
            material.0 = materials.add(variant);
            // A body is not a control: the click belongs to whatever is behind it.
            commands.entity(entity).insert(Pickable::IGNORE);
            dressed += 1;
        }
        if dressed > 0 {
            commands.entity(root).insert(Wardrobe);
        }
    };

    for entity in &avatars {
        dress(entity, AVATAR_TINT, &mut materials, &mut commands);
    }
    for (entity, marker) in &figures {
        let hex = FIGURE_TINTS[marker.tint % FIGURE_TINTS.len()];
        dress(entity, hex, &mut materials, &mut commands);
    }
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
                // Freeze the walk where it stopped. `pause()` would stop the clip applying its
                // pose at all, and the character drops back to the glTF's bind pose — a T-pose
                // (measured 2026-12-03: the whole floor stood with its arms out).
                animation.set_speed(0.0);
            } else {
                player
                    .play(node)
                    .set_seek_time(FIGURE_POSE_SECONDS)
                    .set_speed(0.0);
            }
        } else if player.animation(node).is_none() {
            // A floor figure (a new floor's figures included): hold a settled stance.
            player
                .play(node)
                .set_seek_time(FIGURE_POSE_SECONDS)
                .set_speed(0.0);
        }
    }
    walk.walking = moving;
}
