//! GLB character rigs with idle, walk and jog transitions driven by actual movement.

pub(super) mod commuters;
mod features;
mod hair;
mod headphones;
mod props;
mod wardrobe;

use bevy::animation::AnimatedBy;
use bevy::animation::prelude::{AnimationGraph, AnimationGraphHandle, AnimationPlayer};
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use crate::building::scene::{FigureMarker, FloorRoutine, WorkstationDevice};
use crate::model::character_motion::{
    identity::{self, Eyewear, Identity},
    limb::{Grip, Hold, Limb},
};
use crate::model::locomotion::{
    Gait, JOG_SPEED,
    feet::{LowerBody, Step},
};
use crate::model::routine::{Activity, commute::Errand};
use crate::model::seating::SEATED_DROP;

use super::{Avatar, input::Motion, travel::Travel};

use crate::model::character_motion as motion;

#[derive(Resource)]
pub struct Character {
    pub(super) sam: Handle<Gltf>,
    maya: Handle<Gltf>,
    monitor: Handle<Gltf>,
}

#[derive(Resource, Default)]
pub struct CharacterWalk {
    player: Option<Rig>,
    staff: Option<Rig>,
    pub walking: bool,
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
    gait: Gait,
    seed: usize,
    idle: motion::IdlePose,
    greeting: f32,
    welcome: motion::Welcome,
    stride_phase: f32,
    stride_weight: f32,
    resting: f32,
    lower: LowerBody,
    attention: f32,
    gaze: motion::Gaze,
    working: f32,
    desk: motion::DeskPose,
    arms: [ArmPose; 2],
    lean: f32,
    stair_pitch: f32,
    /// Placed hands, left then right, and how far each has taken over.
    raised: [(Limb, f32); 2],
    grip: Grip,
    girth: f32,
    headphones: bool,
    face: motion::face::Face,
    tail: motion::hair::Tail,
    reaction: motion::Reaction,
    presentation: motion::presentation::Presentation,
    balance: motion::Balance,
    breathing: motion::Breathing,
    chest: Vec3,
    sit: f32,
    figure: Option<Entity>,
}

/// Someone who is only passing through. They animate like the cast but are
/// not one of the floor's stations, so the published counts leave them out.
#[derive(Component)]
pub(crate) struct Passerby;

/// A street walker's own small pose layer over the relaxed walk.
#[derive(Component)]
pub(crate) struct StreetWalker {
    umbrella: bool,
    girth: f32,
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
    people: Query<(
        &DemoModel,
        &Identity,
        Option<&FigureMarker>,
        Option<&Errand>,
    )>,
    pedestrians: Query<&super::boulevard::Pedestrian>,
) {
    for (entity, animated_by) in &roots {
        if animated_by.0 != entity {
            continue;
        }
        let mut figure_root = None;
        let mut ancestor = entity;
        while let Ok(parent) = parents.get(ancestor) {
            ancestor = parent.parent();
            if let Ok(ped) = pedestrians.get(ancestor) {
                if let Some(rig) = &walk.player {
                    // Street walkers only need the relaxed loop. Skip the
                    // indoor character's attention and interaction systems.
                    let mut player = AnimationPlayer::default();
                    player
                        .start(rig.nodes[1])
                        .repeat()
                        .set_speed(ped.speed / 1.35)
                        .set_seek_time(ped.phase * rig.durations[1]);
                    let look = identity::street(ped.phase);
                    commands.entity(entity).insert((
                        player,
                        AnimationGraphHandle(rig.graph.clone()),
                        StreetWalker {
                            umbrella: look.carries_umbrella(),
                            girth: look.girth,
                        },
                    ));
                }
                break;
            }
            let avatar = avatars.contains(ancestor);
            let person = people.get(ancestor).ok().filter(|_| !avatar);
            if !avatar && person.is_none() {
                continue;
            }
            if person.is_some() {
                figure_root = Some(ancestor);
            }
            let look = person.map_or_else(Identity::player, |row| row.1.clone());
            let phase = person.map_or(0., |(_, _, figure, errand)| {
                figure
                    .map(|figure| figure.phase)
                    .or(errand.map(|errand| errand.number as f32 * 1.13))
                    .unwrap_or_default()
            });
            if person.is_some_and(|row| row.3.is_some()) {
                commands.entity(entity).insert(Passerby);
            }
            let rig = if person.is_some_and(|row| matches!(row.0, DemoModel::Maya)) {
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
                        phase,
                        figure: figure_root,
                        lower: default(),
                        gait: default(),
                        seed: look.seed,
                        idle: default(),
                        greeting: 0.,
                        welcome: default(),
                        stride_phase: 0.,
                        stride_weight: 0.,
                        resting: 1.,
                        attention: 0.,
                        gaze: default(),
                        working: 0.,
                        desk: default(),
                        arms: Default::default(),
                        lean: 0.,
                        stair_pitch: 0.,
                        raised: default(),
                        grip: default(),
                        girth: look.girth,
                        headphones: look.headphones,
                        face: default(),
                        tail: default(),
                        reaction: default(),
                        presentation: default(),
                        balance: default(),
                        breathing: default(),
                        chest: Vec3::ONE,
                        sit: 0.,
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
    players: Query<&AnimationPlayer, Without<Passerby>>,
    passing: Query<(), With<Passerby>>,
    targets: Query<&AnimatedBy, With<bevy::animation::AnimationTargetId>>,
    mut status: ResMut<CharacterStatus>,
) {
    status.gltf = gltfs.contains(&character.sam);
    status.clip = walk.player.is_some();
    status.graph = status.clip;
    status.players = players.iter().count();
    // The same people in all three counts: the walker and the stations' cast.
    let targets = || targets.iter().filter(|target| !passing.contains(target.0));
    status.targets = targets().count();
    status.wired = targets()
        .filter(|target| players.contains(target.0))
        .count();
    status.elapsed = players
        .iter()
        .flat_map(|player| player.playing_animations().map(|(_, clip)| clip.elapsed()))
        .fold(0.0, f32::max);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn drive_avatar(
    time: Res<Time>,
    mut motion: ResMut<Motion>,
    travel: Res<Travel>,
    mut walk: ResMut<CharacterWalk>,
    seated: Query<&crate::building::scene::SeatedAgent>,
    seat: Res<crate::building::scene::PlayerSeatDrop>,
    prompt: Res<super::WorldPrompt>,
    figures: Query<(&Transform, &FigureMarker, &FloorRoutine), Without<Avatar>>,
    errands: Query<(&Transform, &Errand), (Without<Avatar>, Without<FigureMarker>)>,
    floor: Res<super::ActiveFloor>,
    roots: Query<&super::FloorRoot>,
    devices: Query<(&WorkstationDevice, &Transform, &ChildOf), Without<Avatar>>,
    mut players: Query<(&mut ActorAnimation, &mut AnimationPlayer)>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    let distance = std::mem::take(&mut motion.distance);
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let seat_distance = seat.stride.length();
    let speed = if seat_distance > 0.0 {
        seat_distance / time.delta_secs().max(0.001)
    } else {
        motion.ground.speed
    };
    let moving = speed > 0.18 && !travel.lifts.locks_movement();
    let direction = if seat.occupied {
        if seat.reverse { Vec2::Y } else { Vec2::NEG_Y }
    } else if seat_distance > 0.0 {
        seat.stride.normalize()
    } else if moving {
        let heading = motion.ground.direction.normalize_or_zero();
        // Begin a reversal as we plant the braking foot. Waiting for the
        // velocity to cross zero makes the next stride travel backwards.
        if heading.dot(motion.ground.intent) < -0.65 {
            motion.ground.intent
        } else {
            heading * 0.8 + motion.ground.intent * 0.2
        }
    } else if motion.ground.intent == Vec2::ZERO
        && !travel.lifts.locks_movement()
        && let Some((other, marker, _)) = prompt.speaking.and_then(|id| figures.get(id).ok())
        && marker.level == floor.level
    {
        // A stopped walker faces the speaker without steering the camera or
        // overriding the next movement input.
        (other.translation.xz() - avatar.translation.xz()).normalize_or_zero()
    } else {
        motion.ground.intent
    };
    if direction.length_squared() > 0.01 {
        let facing = direction.x.atan2(direction.y);
        let target = Quat::from_rotation_y(facing);
        let dt = time.delta_secs();
        let angle = avatar.rotation.angle_between(target);
        // Keep a reversal from snapping through most of a half turn in one
        // frame. Ease out once facing the last few degrees of the new heading.
        let fraction = (1.0 - (-12.0 * dt).exp()).min(9.0 * dt / angle.max(0.001));
        avatar.rotation = avatar.rotation.slerp(target, fraction);
    }
    walk.walking = moving;
    let Some(durations) = walk.player.as_ref().map(|rig| rig.durations) else {
        return;
    };
    let blend = 1.0 - (-10.0 * time.delta_secs()).exp();
    // Device probes and figures share the floor's coordinate frame.
    // Resolve only the active conversation, once for both participants.
    let device = prompt.speaking.and_then(|id| {
        let (host, marker, _) = figures.get(id).ok()?;
        if marker.level != floor.level {
            return None;
        }
        let (device, transform, _) = devices.iter().find(|(device, _, parent)| {
            device.room == marker.room
                && roots
                    .get(parent.parent())
                    .is_ok_and(|root| root.level == floor.level)
        })?;
        let point = transform.transform_point(device.probe);
        let ray = point.xz() - host.translation.xz();
        let other = avatar.translation.xz() - host.translation.xz();
        let along = (other.dot(ray) / ray.length_squared().max(0.001)).clamp(0., 1.);
        // Don't reach through the visitor or point across the office.
        (ray.length_squared() < 2.75 * 2.75 && (other - ray * along).length_squared() > 0.32 * 0.32)
            .then_some(point)
    });
    for (mut actor, mut player) in &mut players {
        let agent = actor.figure.and_then(|id| seated.get(id).ok());
        // A tall colleague settles further than a short one to meet the chair.
        let sunk = if actor.avatar {
            seat.drop
        } else {
            agent.map_or(0.0, |a| a.drop)
        };
        actor.sit = (sunk / SEATED_DROP).clamp(0., 1.);
        let engaged = actor.figure.is_some() && actor.figure == prompt.speaking;

        let colleague = actor.figure.and_then(|id| figures.get(id).ok());
        let errand = actor.figure.and_then(|id| errands.get(id).ok());
        let stride = colleague
            .map(|(_, _, routine)| routine.stride)
            .or(errand.map(|(_, errand)| errand.stride))
            .unwrap_or_default()
            .length();
        let chatting = errand.filter(|(_, errand)| errand.chatting() && !errand.walking());
        let welcoming = prompt.speaking.is_none()
            && colleague.is_some_and(|(_, marker, routine)| {
                marker.level == floor.level && routine.welcoming
            });
        let seed = actor.seed;
        actor.welcome.advance(welcoming, seed, time.delta_secs());
        let greeting = colleague.map_or(0., |(_, _, routine)| routine.greeting);
        actor.greeting += (greeting * f32::from(welcoming) - actor.greeting) * blend;
        actor.stride_weight += (f32::from(stride > 0.) - actor.stride_weight) * blend;
        let dt = time.delta_secs();
        let walker = actor.avatar;
        let exchange = colleague.and_then(|(_, marker, routine)| {
            routine
                .exchange
                .filter(|_| marker.level == floor.level && !engaged && !welcoming && stride == 0.)
        });
        let talking = if walker {
            prompt.speaking.is_some() && !moving && !seat.occupied
        } else {
            engaged || exchange.is_some() || chatting.is_some()
        };
        // Friends take the two halves of a visit's conversation.
        let listener = walker || chatting.is_some_and(|(_, errand)| errand.number % 2 == 1);
        actor.attention += (f32::from(talking) - actor.attention) * blend;
        actor
            .reaction
            .advance_with_exchange(talking, listener, seed, dt, exchange);
        actor.face = motion::face::Face::sample(
            time.elapsed_secs(),
            seed,
            actor.greeting,
            actor.attention,
            actor.reaction.elapsed,
            exchange.map_or(listener, |cue| cue.listening),
        );
        let (body, pace) = if walker {
            (&*avatar, speed)
        } else if let Some((figure, _, _)) = colleague {
            (figure, stride / dt.max(0.001))
        } else if let Some((body, _)) = errand {
            (body, stride / dt.max(0.001))
        } else {
            continue;
        };
        // Everything below the root is measured in the person's own metres:
        // someone short takes more steps to cover the same floor.
        let stature = body.scale.y.max(0.5);
        let pace = pace / stature;
        let forward = body.rotation * Vec3::Z;
        actor.chest = actor.breathing.advance(seed, pace, dt);
        actor.balance.advance(forward.x.atan2(forward.z), pace, dt);
        let maya = actor.nodes.len() == 1;
        let stairs = walker && travel.stairs.is_some();
        // Lead the climb with the chest and counterbalance on descent.
        // Fade at both landings and when the player stops mid-flight.
        let incline = if stairs {
            (motion.ground.direction.normalize_or_zero().y * pace
                / crate::model::locomotion::STAIR_SPEED)
                .clamp(-1., 1.)
        } else {
            0.
        };
        actor.stair_pitch += (incline * 0.11 - actor.stair_pitch) * blend;
        actor.gait.advance(
            pace,
            if walker {
                distance + seat_distance
            } else {
                stride / stature
            },
            dt.min(0.1),
            stairs,
        );
        actor.stride_phase = (actor.gait.phase - 7. / 52.) * 2. * std::f32::consts::TAU
            + std::f32::consts::FRAC_PI_2;
        actor.resting = if maya { 1. } else { actor.gait.weights[0] };
        // Both directions use floor-local coordinates. Preview floors never
        // react to a walker on the opposite side of the slab.
        let partner = actor
            .figure
            .or(prompt.speaking)
            .and_then(|id| figures.get(id).ok())
            .filter(|(_, marker, _)| marker.level == floor.level);
        let passing = !walker
            && !engaged
            && !welcoming
            && exchange.is_none()
            && partner.is_some_and(|(_, _, routine)| routine.stepping_aside());
        let (offset, drop) = partner.map_or((Vec2::ZERO, 0.), |(other, marker, _)| {
            let from_player = other.translation.xz() - avatar.translation.xz();
            let height = if marker.maya { 0.09 } else { 0.0 };
            let eye_delta = height - other.translation.y - seat.drop;
            if walker && !moving {
                (from_player, eye_delta)
            } else if !walker && (engaged || welcoming || passing) {
                (-from_player, -eye_delta)
            } else {
                (Vec2::ZERO, 0.)
            }
        });
        let (offset, drop) = exchange.map_or((offset, drop), |cue| (cue.offset, cue.drop));
        let (offset, drop) = chatting.map_or((offset, drop), |(_, errand)| {
            (errand.facing.normalize_or_zero() * 0.9, 0.)
        });
        let local = body.rotation.inverse() * Vec3::new(offset.x, 0., offset.y);
        // While stepping aside the feet face the gap. Track the passer
        // from the corner of the eye until they go behind the shoulder.
        let look = if passing {
            let side = local.xz().normalize_or_zero();
            let strength = ((side.y + 0.72) * 2.).clamp(0., 1.);
            Vec2::new(side.x * strength, side.y.max(0.48)) * local.xz().length()
        } else {
            local.xz()
        };
        actor.gaze.advance(look, drop, dt);
        let screen = device
            .filter(|_| engaged || (walker && talking))
            .map(|point| {
                let eye = if maya { 1.553 } else { 1.656 } - SEATED_DROP * actor.sit;
                let position = body.translation.xz();
                let eye = eye * stature;
                body.rotation.inverse() * (point - Vec3::new(position.x, eye, position.y)) / stature
            });
        let turn = actor.reaction.elapsed;
        actor.presentation.advance(screen, walker, turn, dt);

        if maya {
            let yaw = forward.x.atan2(forward.z)
                + actor.gaze.head.x
                + actor.gaze.neck.x
                + actor.reaction.look
                + actor.presentation.head.x
                + actor.presentation.chest;
            let phase = actor.stride_phase;
            actor.tail.advance(yaw, pace, phase, dt);
        }
        let working = agent.is_some_and(|agent| {
            agent.assignment.pace.pace() == crate::model::simulation::Pace::Working
        });
        actor.working += (f32::from(working && !engaged && !welcoming) - actor.working) * blend;
        let clock = time.elapsed_secs();
        let wanted = if engaged {
            Activity::Rest
        } else if let Some((_, _, routine)) = colleague {
            routine.activity(seed, clock, actor.sit > 0.5)
        } else {
            errand.map_or(Activity::Rest, |(_, errand)| errand.activity(clock))
        };
        actor.grip.advance(wanted, Activity::sip(seed, clock), dt);
        let held = actor.grip.weight();
        actor.desk = motion::DeskPose::sample(clock, seed, actor.working * actor.sit * (1. - held));
        let idle_weight = actor.resting
            * (1. - actor.stride_weight)
            * (1. - actor.sit)
            * (1. - actor.greeting)
            * (1. - actor.attention)
            * (1. - actor.gaze.focus)
            * (1. - held);
        actor.idle = motion::IdlePose::sample(clock, actor.seed, idle_weight, actor.headphones);
        // Solve a placed hand only while it is on its way to or from there.
        let place = |hold: Hold, side: usize, weight: f32| {
            if weight > 0. {
                (hold.solve(maya, side), weight)
            } else {
                (Limb::default(), 0.)
            }
        };
        let right = match actor.grip.limb(maya) {
            Some(limb) if held > 0. => (limb, held),
            _ => place(Hold::Headphones, 1, actor.idle.adjust),
        };
        actor.raised = [place(Hold::Watch, 0, actor.idle.check), right];
        {
            let actor = &mut *actor;
            actor.lower.solve(Step {
                gait: &actor.gait,
                maya,
                position: body.translation.xz() / stature,
                yaw: forward.x.atan2(forward.z),
                sit: sunk / SEATED_DROP,
                pivot: actor.balance.pivot,
                idle_shift: actor.idle.shift,
                stairs,
            });
        }
        actor.arms = std::array::from_fn(|side| {
            ArmPose::sample(
                &actor,
                side,
                time.elapsed_secs() + actor.phase,
                actor.gait.weights[3],
            )
        });
        actor.lean = actor.balance.turn * (pace / JOG_SPEED).min(1.0);
        for (index, &node) in actor.nodes.iter().enumerate() {
            let weight = if maya { 1. } else { actor.gait.weights[index] };
            if weight < 0.002 {
                player.stop(node);
                continue;
            }
            let animation = player.play(node).repeat().set_weight(weight);
            if index == 0 && !walker {
                if animation.elapsed() == 0.0 {
                    animation.set_seek_time(actor.phase % 5.0);
                }
                let tempo = 0.94 + actor.phase.sin() * 0.12;
                animation.set_speed(tempo * (1.0 - actor.sit * 0.6));
            } else if index != 0 {
                animation
                    .set_speed(0.0)
                    .set_seek_time(motion::clip_phase(index, actor.gait.phase) * durations[index]);
            }
        }
    }
}

#[derive(Default, Copy, Clone)]
struct ArmPose {
    shoulder: Quat,
    elbow: Quat,
    wrist: f32,
    palm: f32,
    sleeve_roll: Quat,
    cuff_roll: Quat,
    swing: motion::ArmSwing,
    stride: f32,
    moving_shoulder: Quat,
    moving_elbow: Quat,
    moving_wrist: Quat,
    point: f32,
    forward_lean: f32,
}

impl ArmPose {
    fn sample(actor: &ActorAnimation, side: usize, t: f32, jog: f32) -> Self {
        let mirror = if side == 0 { 1.0 } else { -1.0 };
        let sit = actor.sit;
        let maya = actor.nodes.len() == 1;
        let beat = actor.stride_phase - std::f32::consts::FRAC_PI_2;
        let weight = 1. - actor.gait.weights[0];
        let stride = (weight * (1. - sit) * (1. - actor.greeting)).clamp(0., 1.);
        let swing = motion::ArmSwing::sample(beat, side, jog);
        // Both models have mirrored clavicles. Express the target upper arm
        // in that local frame, with the elbow hanging just outside the hip.
        let clavicle = if maya {
            Quat::from_xyzw(-0.024, -0.013 * mirror, -0.754 * mirror, 0.656)
        } else {
            Quat::from_xyzw(-0.032, -0.010 * mirror, -0.767 * mirror, 0.640)
        }
        .normalize();
        let moving_shoulder = clavicle.inverse()
            * Quat::from_rotation_x(-swing.reach)
            * Quat::from_rotation_z(-mirror * (std::f32::consts::PI - 0.16))
            * Quat::from_rotation_y(mirror * (0.03 + 0.15 * jog));
        let moving_elbow =
            Quat::from_rotation_z(-0.18 * mirror) * Quat::from_rotation_x(swing.bend);
        let moving_wrist = Quat::from_rotation_x(-0.065 - 0.05 * jog)
            * Quat::from_rotation_y(mirror * (0.69 - 0.14 * jog));
        // Bend the elbow slightly below the line from shoulder to screen.
        // On both rigs local +Y runs down the arm and local X folds the elbow.
        let point = actor.presentation.hands[side] * (1. - stride);
        let point = if point > 0.001 { point } else { 0. };
        let (moving_shoulder, moving_elbow, moving_wrist) = if point > 0. {
            let aim = actor.presentation.direction;
            let bend_angle = 0.46 + 0.32 * sit;
            let elevation = std::f32::consts::FRAC_PI_2 + aim.y - 0.62 * bend_angle;
            let shoulder = clavicle.inverse()
                * Quat::from_rotation_y(aim.x)
                * Quat::from_rotation_x(-elevation)
                * Quat::from_rotation_z(-mirror * (std::f32::consts::PI - 0.08));
            let elbow = Quat::from_rotation_x(bend_angle);
            let wrist =
                Quat::from_rotation_x(-0.31 * bend_angle) * Quat::from_rotation_y(mirror * 0.73);
            // Share one set of arm targets during the handoff to walking.
            let fraction = point / (stride + point);
            (
                moving_shoulder.slerp(shoulder, fraction),
                moving_elbow.slerp(elbow, fraction),
                moving_wrist.slerp(wrist, fraction),
            )
        } else {
            (moving_shoulder, moving_elbow, moving_wrist)
        };
        let work = sit * actor.working;
        let typing = actor.desk.typing[side];
        let mouse = if side == 1 { actor.desk.reach } else { 0. };
        let wave = if side == 1 {
            actor.greeting * (1. - sit)
        } else {
            0.
        };
        let gesture = actor.reaction.hands[side] * actor.resting;
        let open = actor.reaction.palms[side] * actor.resting;
        let emphasis = gesture + wave;
        let shrug = actor.idle.shrug * (0.65 + 0.35 * mirror);
        let relaxed = actor.resting * (1.0 - sit);
        let shift = (t * 0.75 + mirror).sin() * relaxed;
        let reach = 0.38 * sit + 0.18 * work + 0.23 * emphasis - 0.11 * relaxed
            + 0.08 * mouse
            + 0.04 * shift
            + 0.26 * wave
            + 0.08 * shrug;
        let bend = 0.87 * sit + 0.12 * work + 0.035 * typing - 0.12 * mouse
            + (1.0 - 0.62 * sit) * emphasis
            + 0.23 * relaxed
            - 0.06 * shift
            + 0.35 * wave
            + 0.4 * shrug;
        // The GLBs' clavicle Y axes and upper-arm Z axes are mirrored.
        // Rotate about the lateral axis expressed in each parent's idle frame.
        let shoulder_axis = Vec3::new(-0.16, mirror, 0.03 * mirror).normalize();
        let elbow_axis = if actor.nodes.len() == 1 {
            Vec3::new(-0.05, 0.35 * mirror, -0.94 * mirror)
        } else {
            Vec3::new(-0.12, 0.49 * mirror, -0.87 * mirror)
        };
        // Resting elbows on Sam flare out by 29 degrees while his forearms
        // already angle inward. Bring the elbow close, then counter-rotate the
        // forearm to clear the hip. Maya has a straighter elbow at rest.
        let (adduct, release) = if actor.nodes.len() == 1 {
            (0.20, 0.03)
        } else {
            (0.32, 0.24)
        };
        let tuck = actor.resting * (1.0 - 0.40 * sit);
        // Both idle clips twist the upper arm about 83 degrees from bind,
        // folding the sleeve across itself. The walk twist is smaller and
        // the jog has almost none. Distribute relief along the arm bones.
        let roll = mirror * (0.65 + 0.43 * actor.resting - 0.60 * jog);
        Self {
            swing,
            stride,
            moving_shoulder,
            moving_elbow,
            moving_wrist,
            point,
            forward_lean: stride * (0.043 + 0.062 * jog),
            sleeve_roll: Quat::from_rotation_y(-roll),
            cuff_roll: Quat::from_rotation_y(-0.57 * roll),
            shoulder: Quat::from_rotation_z(
                mirror
                    * (0.3 * wave + 0.14 * shrug + 0.19 * gesture + 0.17 * mouse - adduct * tuck),
            ) * Quat::from_axis_angle(shoulder_axis, -reach),
            elbow: Quat::from_rotation_x(-release * tuck)
                * Quat::from_axis_angle(elbow_axis.normalize(), -bend),
            wrist: mirror * (0.09 * typing + 0.17 * (open + wave) + wave * actor.welcome.wrist),
            palm: mirror * (open + wave),
        }
    }
}

/// Layer on the sampled local transforms before propagating to skinned meshes.
/// Facial joints are unkeyed children of the head, so set absolute offsets.
pub(super) fn pose_actors(
    time: Res<Time>,
    lighting: Res<super::lighting::Lighting>,
    actors: Query<&ActorAnimation>,
    street: Query<&StreetWalker>,
    mut joints: Query<(&AnimatedBy, &Name, &mut Transform)>,
    mut objects: Query<(&props::Held, &mut Visibility)>,
) {
    // Umbrellas go up once it is properly raining, not at the first drop.
    let shelter = ((lighting.rain.blend() - 0.25) * 4.).clamp(0., 1.);
    for (object, mut visibility) in &mut objects {
        let shown = if object.item == props::Item::Umbrella {
            shelter > 0.5
        } else {
            actors
                .get(object.owner)
                .is_ok_and(|actor| object.item.used_in(actor.grip.object()))
        };
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let sheltered = (shelter > 0.).then(|| Hold::Umbrella.solve(false, 1));
    for (owner, name, mut joint) in &mut joints {
        let name = name.as_str();
        let Ok(actor) = actors.get(owner.0) else {
            if let Ok(walker) = street.get(owner.0) {
                pose_walker(walker, name, sheltered, shelter, &mut joint);
            }
            continue;
        };
        let side = usize::from(name.ends_with("_r"));
        let leg = actor.lower.legs[side];
        let arm = actor.arms[side];
        let (placed, reach) = actor.raised[side];
        let mirror = if side == 0 { 1.0 } else { -1.0 };
        match name {
            "hair_upper" => joint.rotation = actor.tail.upper(),
            "hair_lower" => joint.rotation = actor.tail.lower(),
            "face_eye_l" | "face_eye_r" => {
                let aim = (actor.face.eye(&actor.gaze, mirror) + actor.presentation.eyes)
                    .clamp(Vec2::new(-0.31, -0.19), Vec2::new(0.31, 0.22));
                joint.rotation = Quat::from_rotation_y(aim.x) * Quat::from_rotation_x(aim.y);
            }
            "face_upper" => {
                joint.translation = Vec3::new(0., -0.009, 0.0015) * actor.face.upper_lid()
            }
            "face_lower" => {
                joint.translation = Vec3::new(0., 0.004, 0.001) * actor.face.lower_lid()
            }
            "face_brow" => {
                // Both brows share a head-space joint. Tilt around the
                // bridge of the nose rather than the base of the neck.
                let pivot = Vec3::Y * 0.054;
                joint.rotation = Quat::from_rotation_z(actor.face.brow_tilt);
                joint.translation =
                    pivot - joint.rotation * pivot + Vec3::Y * 0.0035 * actor.face.brow;
            }
            "face_smile_l" | "face_smile_r" => {
                let bias = ((actor.seed >> 6) % 5) as f32 - 2.;
                let lift = actor.face.smile * (1. + mirror * bias * 0.085);
                let shape = actor.face.rounding.max(-1. + 0.65 * actor.face.smile);
                joint.translation = Vec3::new(mirror * 0.0025, 0.004, -0.001) * lift
                    + Vec3::new(-mirror * 0.0035, -0.001, 0.0025) * shape;
            }
            "face_cheek_l" | "face_cheek_r" => {
                let fullness = ((actor.seed >> 14) % 7) as f32 - 3.;
                joint.translation = Vec3::new(mirror, 0., 0.65) * fullness * 0.0014
                    + Vec3::new(0., 0.0025, 0.0015) * actor.face.smile;
            }
            "face_jaw" => {
                joint.translation = Vec3::new(0., -0.009, -0.0015) * actor.face.jaw
                    + Vec3::Z * (0.0015 * actor.face.rounding.max(0.));
            }
            "pelvis" => {
                joint.translation = actor.lower.pelvis;
                joint.rotation = actor.lower.orientation;
            }
            "neck_01" => {
                // Both necks lean forward at bind. Apply yaw in the
                // parent frame to avoid rolling the head on lateral turns.
                joint.rotation = Quat::from_rotation_y(actor.gaze.neck.x)
                    * Quat::from_rotation_x(actor.gaze.neck.y)
                    * joint.rotation;
            }
            "head" => {
                // Keep glasses and facial proportions independent of chest size.
                joint.scale /= actor.chest;
                let profile = ((actor.seed >> 10) % 7) as f32 - 3.;
                if !actor.avatar {
                    joint.scale *= Vec3::new(1. + 0.024 * profile, 1. - 0.012 * profile, 1.);
                }
                let t = time.elapsed_secs() + actor.phase;
                let glance = actor.idle.yaw - actor.idle.twist
                    + (t * 0.79).sin() * 0.055 * (1.0 - actor.attention);
                let pitch = -0.74 * actor.stair_pitch + 0.43 * actor.idle.glance_down
                    - 0.78 * arm.forward_lean
                    + actor.welcome.nod
                    + actor.gaze.head.y
                    + actor.reaction.nod
                    + actor.presentation.head.y
                    + actor.desk.down
                    + actor.grip.head()
                    - 0.72 * actor.reaction.lean
                    - actor.attention * 0.04
                    + actor.sit * (0.12 * actor.working - 0.10);
                joint.rotation *= Quat::from_rotation_y(
                    actor.balance.turn * 0.2
                        + actor.gaze.head.x
                        + actor.desk.scan
                        + glance
                        + actor.reaction.look
                        + actor.presentation.head.x
                        + actor.welcome.turn
                        - 0.85 * actor.reaction.twist
                        - 0.46 * arm.swing.chest_yaw * arm.stride,
                ) * Quat::from_rotation_x(pitch)
                    * Quat::from_rotation_z(
                        0.09 * actor.idle.shrug + 0.08 * actor.greeting + actor.reaction.tilt
                            - 0.68 * arm.swing.chest_roll * arm.stride,
                    );
            }
            // Widen the waist, then hand the ribs back their own size.
            "spine_01" => joint.scale *= Vec3::new(actor.girth, 1., actor.girth),
            "spine_03" => {
                joint.scale *= actor.chest / Vec3::new(actor.girth, 1., actor.girth);
                let shift = 0.032
                    * (time.elapsed_secs() * 0.7 + actor.phase).sin()
                    * actor.resting
                    * (1.0 - actor.sit);
                let pivot = actor.balance.turn * (1.0 - actor.sit);
                let lean = actor.balance.pitch * (1.0 - actor.sit);
                joint.rotation *= Quat::from_rotation_y(
                    0.12 * pivot
                        + actor.gaze.shoulders
                        + actor.idle.twist
                        + actor.reaction.twist
                        + actor.presentation.chest
                        + 0.13 * actor.idle.check
                        + arm.swing.chest_yaw * arm.stride,
                ) * Quat::from_rotation_z(
                    -0.15 * actor.lean + shift - 0.075 * actor.idle.shift
                        + arm.swing.chest_roll * arm.stride,
                ) * Quat::from_rotation_x(
                    0.10 * actor.sit
                        + 0.04 * actor.attention
                        + lean
                        + arm.forward_lean
                        + actor.stair_pitch
                        + actor.reaction.lean
                        + actor.welcome.lean
                        + actor.desk.lean,
                );
            }
            // The bones run along local Y. Undo each parent's axial roll
            // before posing its child, preserving elbow and wrist targets.
            "upperarm_l" | "upperarm_r" => {
                joint.rotation = (arm.shoulder * joint.rotation * arm.sleeve_roll)
                    .slerp(arm.moving_shoulder, arm.stride + arm.point)
                    .slerp(placed.upper, reach);
            }
            "lowerarm_l" | "lowerarm_r" => {
                joint.rotation =
                    (arm.sleeve_roll.inverse() * arm.elbow * joint.rotation * arm.cuff_roll)
                        .slerp(arm.moving_elbow, arm.stride + arm.point)
                        .slerp(placed.lower, reach);
            }
            "hand_l" | "hand_r" => {
                // Turn resting palms toward the thigh and soften into the
                // open-palm gesture when addressing a colleague.
                let relaxed = actor.resting * (1.0 - actor.sit) * (1.0 - arm.palm.abs());
                joint.rotation = (arm.cuff_roll.inverse()
                    * Quat::from_rotation_z(arm.wrist)
                    * joint.rotation
                    * Quat::from_rotation_y(0.43 * arm.palm - 0.34 * mirror * relaxed))
                .slerp(arm.moving_wrist, arm.stride + arm.point)
                .slerp(placed.hand, reach);
            }
            // Relax the curved second knuckles when presenting an open palm.
            "index_02_l" | "index_02_r" | "middle_02_l" | "middle_02_r" | "ring_02_l"
            | "ring_02_r" | "pinky_02_l" | "pinky_02_r" => {
                joint.rotation = Quat::from_rotation_x(
                    arm.swing.curl * arm.stride + 0.13 * actor.desk.typing[side]
                        - 0.31 * arm.palm.abs()
                        // Close round a phone or a cup, but not the head.
                        + if side == 1 { 0.45 * actor.grip.weight() } else { 0. }
                        + arm.point
                            * if name.starts_with("index") {
                                -0.43
                            } else {
                                0.66
                            },
                ) * joint.rotation;
            }
            "index_03_l" | "index_03_r" | "middle_03_l" | "middle_03_r" | "ring_03_l"
            | "ring_03_r" | "pinky_03_l" | "pinky_03_r" => {
                joint.rotation = Quat::from_rotation_x(
                    0.52 * arm.swing.curl * arm.stride
                        + arm.point
                            * if name.starts_with("index") {
                                -0.21
                            } else {
                                0.36
                            },
                ) * joint.rotation;
            }
            "thigh_l" | "thigh_r" => joint.rotation = leg.thigh,
            "calf_l" | "calf_r" => joint.rotation = leg.calf,
            "foot_l" | "foot_r" => {
                joint.translation = leg.ankle;
                joint.rotation = leg.shoe;
            }
            _ => {}
        }
    }
}

/// Street walkers keep the clip's stride. Only their build and, in the rain,
/// one arm differ from it.
fn pose_walker(
    walker: &StreetWalker,
    name: &str,
    umbrella: Option<Limb>,
    weight: f32,
    joint: &mut Transform,
) {
    let limb = umbrella.filter(|_| walker.umbrella);
    let mut raise = |pick: fn(Limb) -> Quat| {
        if let Some(limb) = limb {
            joint.rotation = joint.rotation.slerp(pick(limb), weight);
        }
    };
    match name {
        "upperarm_r" => raise(|limb| limb.upper),
        "lowerarm_r" => raise(|limb| limb.lower),
        "hand_r" => raise(|limb| limb.hand),
        // Set, not multiplied: a walker whose clip is paused must not keep growing.
        "spine_01" => joint.scale = Vec3::new(walker.girth, 1., walker.girth),
        "spine_03" => joint.scale = Vec3::new(walker.girth, 1., walker.girth).recip(),
        _ => {}
    }
}

/// Reuse a bounded set of material variants across floors. Keep the hair masks
/// and strand detail and leave the original shared materials and skin intact.
#[allow(clippy::too_many_arguments)]
pub(super) fn dress_actors(
    mut commands: Commands,
    joints: Query<(Entity, &Name, &ChildOf, &AnimatedBy), Added<AnimatedBy>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut accessories: Local<Option<Accessories>>,
    mut cuts: Local<hair::Cuts>,
    mut faces: Local<features::Faces>,
    mut images: ResMut<Assets<Image>>,
    mut fabric: Local<wardrobe::Fabrics>,
    mut fitted: Local<std::collections::HashSet<AssetId<Mesh>>>,
    mut surfaces: Query<
        (
            &ChildOf,
            &bevy::gltf::GltfMaterialName,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
    parents: Query<&ChildOf>,
    actors: Query<ActorRow, Or<(With<DemoModel>, With<super::boulevard::Pedestrian>)>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wardrobe: Local<
        std::collections::HashMap<(AssetId<StandardMaterial>, usize), Handle<StandardMaterial>>,
    >,
) {
    for (entity, name, parent, owner) in &joints {
        if !matches!(name.as_str(), "head" | "hand_l" | "hand_r" | "spine_03") {
            continue;
        }
        let Some(Look { person, maya, role }) = actor_for_mesh(parent, &parents, &actors) else {
            continue;
        };
        let kit = accessories.get_or_insert_with(|| Accessories::new(&mut meshes, &mut materials));
        let props = &kit.props;
        match name.as_str() {
            "head" if person.eyewear != Eyewear::None => {
                kit.glasses(&mut commands, entity, maya, person.eyewear == Eyewear::Wire)
            }
            "head" if person.headphones => {
                commands.entity(entity).with_child((
                    Mesh3d(kit.headphones.clone()),
                    MeshMaterial3d(kit.enamel.clone()),
                    headphones::fit(maya, person.cut),
                    Pickable::IGNORE,
                    bevy::light::NotShadowCaster,
                ));
            }
            "hand_l" if person.watch => kit.watch(&mut commands, entity),
            "hand_r" if matches!(role, Role::Staff | Role::Passing) => {
                props.hand(&mut commands, entity, owner.0, maya);
            }
            "spine_03" => {
                if person.lanyard && matches!(role, Role::Staff | Role::Passing) {
                    props.lanyard(&mut commands, entity, maya);
                }
                if person.bag && matches!(role, Role::Passing | Role::Street) {
                    props.pack(&mut commands, entity, maya);
                }
                if role == Role::Street && person.carries_umbrella() {
                    props.umbrella(&mut commands, entity, owner.0, person.seed);
                }
            }
            _ => {}
        }
    }
    const LEATHER: [[u8; 3]; identity::SHOES] = [[37, 36, 44], [72, 43, 30], [49, 32, 35]];
    const TROUSERS: [[u8; 3]; identity::TROUSERS] = [
        [34, 45, 64],
        [68, 61, 58],
        [50, 55, 60],
        [90, 83, 72],
        [128, 110, 86],
        [52, 42, 58],
    ];
    // Linear multipliers preserve the shape and transparency of each hair card.
    const HAIR: [[f32; 3]; identity::HAIRS] = [
        [1.0, 0.96, 0.90],
        [2.4, 1.15, 0.78],
        [0.64, 0.74, 0.92],
        [3.7, 3.9, 4.5],
        [4.6, 2.8, 1.6],
        [3.1, 1.0, 0.55],
        [1.6, 1.3, 1.05],
    ];
    for (parent, name, mut mesh, mut surface) in &mut surfaces {
        // Fit each shared skinned primitive once, before applying wardrobe
        // variants. Sam's waistband and shirt overlap between 0.895 and
        // 1.013 m in bind space. Preserve the silhouette below the hem.
        let part = name.0.as_str();
        let maya_top = part == "Maya | plum satin full-length top";
        let top = maya_top || part == "Sam | original top";
        if (top || matches!(part, "Sam | anatomical body.body" | "Sam | original bottom"))
            && !fitted.contains(&mesh.id())
            && let Some(mut garment) = meshes.get_mut(&mesh.0)
            && let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
                garment.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            if !maya_top {
                for [x, y, z] in vertices.iter_mut() {
                    match part {
                        "Sam | original bottom" => {
                            let waist = ((*y - 0.86) / 0.063).clamp(0., 1.);
                            *z *= 1. - 0.21 * waist;
                            *x *= 1. - 0.085 * waist;
                        }
                        "Sam | original top" => {
                            let hem = ((1.06 - *y) / 0.10).clamp(0., 1.)
                                * ((0.27 - x.abs()) / 0.06).clamp(0., 1.);
                            *z *= 1. + 0.065 * hem;
                            *y -= 0.014 * hem;
                        }
                        _ => {
                            // Taper chest clearance before the exposed neck.
                            let weight = ((1.52 - *y) / 0.06).clamp(0., 1.)
                                * ((*y - 1.30) / 0.07).clamp(0., 1.)
                                * ((0.35 - x.abs()) / 0.1).clamp(0., 1.);
                            *z *= 1. - 0.28 * weight;
                            *y -= 0.021 * weight * (x.abs() / 0.12).min(1.);
                        }
                    }
                }
            }
            if top {
                wardrobe::project(&mut garment, maya_top);
            }
            fitted.insert(mesh.id());
        }
        let Some(Look { person, maya, role }) = actor_for_mesh(parent, &parents, &actors) else {
            continue;
        };
        cuts.fit(part, person.cut, &mut mesh, &mut meshes);
        let skin = matches!(
            part,
            "Maya | anatomical body.body" | "Sam | anatomical body.body"
        );
        if role != Role::Player {
            if matches!(
                part,
                "Sam | anatomical body.eyebrow001" | "Maya | anatomical body.eyebrow006"
            ) {
                faces.brows(maya, person.brows, &mut mesh, &mut meshes);
            } else if skin {
                faces.fit(maya, person.face, &mut mesh, &mut meshes);
            }
        }
        const TINTS: [[f32; 3]; identity::SKINS] = [
            [1., 1., 1.],
            [0.86, 0.72, 0.62],
            [0.57, 0.40, 0.33],
            [1.08, 1.03, 1.],
            [0.40, 0.27, 0.23],
            [0.74, 0.56, 0.46],
            [0.96, 0.86, 0.78],
        ];
        let (palette, index) = match name.0.as_str() {
            "Maya | anatomical body.low-poly" | "Sam | anatomical body.low-poly" => {
                // Both eye shells share the original iris texture. Catch the
                // existing portrait light on the cornea as the eyes turn.
                if let Some(mut eyes) = materials.get_mut(&surface.0) {
                    eyes.perceptual_roughness = 0.24;
                    eyes.reflectance = 0.39;
                }
                continue;
            }
            _ if skin => (&[][..], person.skin),
            "Maya | plum satin full-length top" | "Sam | original top" => {
                (&wardrobe::DYES[..], person.outfit)
            }
            "Maya | charcoal tailored trousers" | "Sam | original bottom" => {
                (&TROUSERS[..], person.trousers)
            }
            "Maya | anatomical body.shoes03" | "Sam | anatomical body.shoes01" => {
                (&LEATHER[..], person.shoes)
            }
            "Sam | anatomical body.short01"
            | "Maya | anatomical body.ponytail01"
            | "Sam | fine hair roots"
            | "Maya | fine hair roots"
            | "Sam | anatomical body.eyebrow001"
            | "Maya | anatomical body.eyebrow006" => (&[][..], person.hair),
            _ => continue,
        };
        let key = (surface.id(), index);
        if let Some(handle) = wardrobe.get(&key) {
            surface.0 = handle.clone();
            continue;
        }
        let Some(original) = materials.get(&surface.0) else {
            continue;
        };
        let mut variant = original.clone();
        if palette.is_empty() {
            let [r, g, b] = if skin { TINTS[index] } else { HAIR[index] };
            variant.base_color = Color::linear_rgb(r, g, b);
        } else {
            let [r, g, b] = palette[index];
            variant.base_color = Color::srgb_u8(r, g, b);
            variant.base_color_texture = None;
            if top && fitted.contains(&mesh.id()) {
                fabric.apply(index, &mut variant, &mut images);
            } else if name.0.contains("body.shoes") {
                variant.perceptual_roughness = 0.42;
            }
        }
        surface.0 = materials.add(variant);
        wardrobe.insert(key, surface.0.clone());
    }
}

type ActorRow = (
    Option<&'static DemoModel>,
    Option<&'static Identity>,
    Has<Avatar>,
    Option<&'static super::boulevard::Pedestrian>,
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Player,
    Staff,
    Passing,
    Street,
}

struct Look {
    person: Identity,
    maya: bool,
    role: Role,
}

/// Who wears this mesh or joint, found through the nearest actor above it.
fn actor_for_mesh(
    parent: &ChildOf,
    parents: &Query<&ChildOf>,
    actors: &Query<ActorRow, Or<(With<DemoModel>, With<super::boulevard::Pedestrian>)>>,
) -> Option<Look> {
    let mut root = parent.parent();
    loop {
        if let Ok((model, person, avatar, pedestrian)) = actors.get(root) {
            let maya = matches!(model, Some(DemoModel::Maya));
            let (person, role) = if avatar {
                (Identity::player(), Role::Player)
            } else if let Some(walker) = pedestrian {
                (identity::street(walker.phase), Role::Street)
            } else {
                // The monitor shares the model component but nobody wears it.
                let person = person?.clone();
                let role = if person.passing {
                    Role::Passing
                } else {
                    Role::Staff
                };
                (person, role)
            };
            return Some(Look { person, maya, role });
        }
        root = parents.get(root).ok()?.parent();
    }
}

/// Rigid accessories follow the animated joints. Shared geometry and materials
/// survive floor changes, but the instances leave with the character hierarchy.
pub(super) struct Accessories {
    cube: Handle<Mesh>,
    frame: Handle<StandardMaterial>,
    bronze: Handle<StandardMaterial>,
    rims: [Handle<Mesh>; 2],
    headphones: Handle<Mesh>,
    enamel: Handle<StandardMaterial>,
    face: Handle<StandardMaterial>,
    props: props::Props,
}

impl Accessories {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            props: props::Props::new(meshes, materials),
            cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
            rims: [false, true].map(|wire| meshes.add(Self::spectacles(wire))),
            headphones: meshes.add(headphones::build()),
            enamel: materials.add(StandardMaterial {
                metallic: 0.28,
                perceptual_roughness: 0.42,
                ..default()
            }),
            bronze: materials.add(StandardMaterial {
                base_color: Color::srgb_u8(160, 104, 60),
                metallic: 0.53,
                perceptual_roughness: 0.25,
                ..default()
            }),
            frame: materials.add(StandardMaterial {
                base_color: Color::srgb_u8(33, 32, 41),
                perceptual_roughness: 0.33,
                ..default()
            }),
            face: materials.add(StandardMaterial {
                base_color: Color::srgb_u8(114, 191, 195),
                metallic: 0.4,
                perceptual_roughness: 0.22,
                ..default()
            }),
        }
    }

    fn part(
        &self,
        parent: &mut ChildSpawnerCommands,
        center: Vec3,
        size: Vec3,
        material: &Handle<StandardMaterial>,
    ) {
        parent.spawn((
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(center).with_scale(size),
            Pickable::IGNORE,
            bevy::light::NotShadowCaster,
        ));
    }

    // Build in millimetres. Each frame, bridge and pair of temples shares one
    // mesh instance on the head, with open lenses so the eyes stay visible.
    fn spectacles(wire: bool) -> Mesh {
        let (radius, aspect) = if wire { (1.7, 0.88) } else { (2., 0.72) };
        let mut frame = Mesh::from(Cuboid::new(19., radius * 2., 3.)).translated_by(Vec3::Y * 4.);
        let rim = Torus::new(24. - radius, 24. + radius)
            .mesh()
            .major_resolution(40)
            .minor_resolution(8)
            .build()
            .rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .scaled_by(Vec3::new(1., aspect, 1.));
        for sign in [-1., 1.] {
            let lens = rim.clone().translated_by(Vec3::X * (sign * 32.));
            let temple = Mesh::from(Cuboid::new(3., 3.5, 95.))
                .rotated_by(Quat::from_rotation_y(-sign * 0.095))
                .translated_by(Vec3::new(sign * 59., 6., -46.));
            frame.merge(&lens).expect("triangle rim");
            frame.merge(&temple).expect("triangle temple");
        }
        frame
    }

    fn glasses(&self, commands: &mut Commands, head: Entity, maya: bool, wire: bool) {
        let (y, z, width) = if maya {
            (0.031, 0.094, 0.90)
        } else {
            (0.036, 0.107, 0.97)
        };
        let material = if wire { &self.bronze } else { &self.frame };
        commands.entity(head).with_child((
            Mesh3d(self.rims[usize::from(wire)].clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0., y, z).with_scale(Vec3::splat(width * 0.001)),
            Pickable::IGNORE,
            bevy::light::NotShadowCaster,
        ));
    }

    fn watch(&self, commands: &mut Commands, hand: Entity) {
        commands.entity(hand).with_children(|p| {
            self.part(
                p,
                Vec3::new(0., -0.025, 0.),
                Vec3::new(0.062, 0.023, 0.051),
                &self.frame,
            );
            self.part(
                p,
                Vec3::new(0., -0.025, -0.027),
                Vec3::new(0.035, 0.035, 0.008),
                &self.face,
            );
        });
    }
}
