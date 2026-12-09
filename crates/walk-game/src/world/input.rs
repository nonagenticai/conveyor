//! Keyboard and pointer input: movement with collision and sliding, the boom's orbit, the lift
//! keys and E to inspect.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;

use crate::building::scene::{COLLEAGUE_CONTEXT_RANGE, FigureMarker, near_andon_cord};
use crate::model::collision::{COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use crate::model::layout::map_floor;
use crate::model::locomotion::{GroundMotion, GroundStep};
use crate::model::navigation::{ClickWalk, NavigationStep};
use crate::model::simulation::{Press, PressOutcome, Presses};
use crate::model::traversal::{Mouth, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP};
use crate::ui::render::KeyboardCapture;

use super::travel::{LiftPhase, Travel, near_lift};
use super::{ActiveFloor, Avatar, Boom, BuildingData, PendingFloor, PhysicalArrival, Selection};

/// How close the avatar must stand for E to open a room's sheet.
const INSPECT_RANGE: f32 = 3.5;

#[derive(Default, Resource)]
pub(super) struct Motion {
    pub ground: GroundMotion,
    pub distance: f32,
}

#[derive(Default, Resource)]
pub(super) struct GroundInput {
    intent: Vec2,
    running: bool,
    captured: bool,
    manual: bool,
    characters: Vec<CharacterBody>,
}

#[derive(Default, Resource)]
pub(super) struct InspectRequests(usize);

/// Sample camera-relative held input and retain discrete edges before the fixed loop.
pub(super) fn sample_controls(
    keys: Res<ButtonInput<KeyCode>>,
    boom: Res<Boom>,
    capture: Res<KeyboardCapture>,
    active: Res<ActiveFloor>,
    figures: Query<(&Transform, &FigureMarker), Without<Avatar>>,
    mut input: ResMut<GroundInput>,
    mut presses: ResMut<Presses>,
) {
    input.captured = capture.blocked;
    if input.captured {
        presses.0.clear();
        return;
    }
    let forward = Vec2::new(-boom.yaw.sin(), -boom.yaw.cos());
    let right = Vec2::new(boom.yaw.cos(), -boom.yaw.sin());
    let mut intent = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        intent += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        intent -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        intent += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        intent -= right;
    }
    input.intent = intent;
    input.running = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    input.manual = keys.any_pressed([KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD])
        || keys.any_just_pressed([
            KeyCode::Escape,
            KeyCode::KeyE,
            KeyCode::PageUp,
            KeyCode::PageDown,
        ]);
    input.characters.clear();
    input.characters.extend(
        figures
            .iter()
            .filter(|(_, figure)| figure.level == active.level)
            .map(|(transform, _)| CharacterBody {
                x: transform.translation.x,
                z: transform.translation.z,
                radius: COLLEAGUE_RADIUS,
            }),
    );
    if keys.just_pressed(KeyCode::PageDown) {
        presses.0.push_back(Press::Floor(1));
    } else if keys.just_pressed(KeyCode::PageUp) {
        presses.0.push_back(Press::Floor(-1));
    }
    if keys.just_pressed(KeyCode::KeyE) {
        presses.0.push_back(Press::Interact);
    }
}

/// Move against the active collision map and report a physical stair arrival.
#[allow(clippy::too_many_arguments)]
pub(super) fn move_avatar(
    time: Res<Time<Fixed>>,
    input: Res<GroundInput>,
    colliders: Res<CollisionMap>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    mut travel: ResMut<Travel>,
    pending: Res<PendingFloor>,
    mut arrival: ResMut<PhysicalArrival>,
    mut motion: ResMut<Motion>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
    mut walk: ResMut<ClickWalk>,
) {
    if pending.0.is_some() || arrival.target.is_some() {
        walk.cancel();
        return;
    }
    if input.captured || travel.lift.locks_movement() {
        walk.cancel();
        motion.ground = GroundMotion::default();
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let position = avatar.translation.xz();
    let intent =
        if input.manual || travel.stairs.is_some() || travel.lift.in_use(position.x, position.y) {
            walk.cancel();
            input.intent
        } else {
            walk.steer(NavigationStep {
                floor: active.level,
                position,
                colliders: &colliders,
                characters: &input.characters,
                speed: motion.ground.speed,
                dt: time.delta_secs(),
            })
        };
    let lift_doors = travel.lift.doors;
    arrival.target = motion.ground.step(
        &mut avatar.translation,
        &mut travel.stairs,
        GroundStep {
            colliders: &colliders,
            characters: &input.characters,
            floor: active.level,
            stairs: &building.0.stairs,
            intent,
            running: input.running,
            lift_doors,
            dt: time.delta_secs(),
        },
    );
    motion.distance += motion.ground.direction.length();
}

/// Left-drag orbits the boom; the wheel zooms it; the arrow keys turn it.
pub(super) fn orbit(
    time: Res<Time<Virtual>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    keys: Res<ButtonInput<KeyCode>>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    mut boom: ResMut<Boom>,
) {
    if capture.blocked {
        return;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        boom.first_person = !boom.first_person;
    }
    if buttons.pressed(MouseButton::Left) && motion.delta != Vec2::ZERO {
        boom.yaw -= motion.delta.x * 0.005;
        boom.pitch = (boom.pitch + motion.delta.y * 0.004).clamp(0.05, 0.85);
    }
    let dt = time.delta_secs().min(0.1);
    if keys.pressed(KeyCode::ArrowLeft) {
        boom.yaw += 1.8 * dt;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        boom.yaw -= 1.8 * dt;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        boom.pitch = (boom.pitch - 1.1 * dt).clamp(0.05, 0.85);
    }
    if keys.pressed(KeyCode::ArrowDown) {
        boom.pitch = (boom.pitch + 1.1 * dt).clamp(0.05, 0.85);
    }
    if scroll.delta.y != 0.0 {
        boom.distance = (boom.distance - scroll.delta.y * 0.25).clamp(2.6, 7.5);
    }
}

/// Consume each press after movement has resolved the player's position on this tick.
pub(super) fn apply_presses(
    mut presses: ResMut<Presses>,
    mut travel: ResMut<Travel>,
    active: Res<ActiveFloor>,
    arrival: Res<PhysicalArrival>,
    mut pending: ResMut<PendingFloor>,
    mut inspect: ResMut<InspectRequests>,
    avatar: Query<&Transform, With<Avatar>>,
) {
    if presses.0.is_empty() {
        return;
    }
    if pending.0.is_some()
        || arrival.target.is_some()
        || travel.stairs.is_some()
        || travel.lift.locks_movement()
    {
        presses.0.clear();
        return;
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
    let p = avatar.translation;
    while let Some(press) = presses.0.pop_front() {
        match press.apply(&mut travel.lift, active.level, p.x, p.z) {
            PressOutcome::Handled => {}
            PressOutcome::InspectRoom => inspect.0 += 1,
            PressOutcome::ChangeFloor(target) => {
                pending.0 = Some(target);
                presses.0.clear();
                break;
            }
        }
    }
}

/// The current physical interaction, shown on the HUD.
#[derive(Clone, Debug, Default, PartialEq, Eq, Resource)]
pub(crate) struct WorldPrompt {
    pub hint: String,
    pub dialogue: String,
    pub speaking: Option<Entity>,
}

/// E acts on the current fixture or person; Esc restores the walk.
#[allow(clippy::too_many_arguments)]
pub(super) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    avatar: Query<&Transform, With<Avatar>>,
    figures: Query<(Entity, &Transform, &crate::building::scene::FigureMarker), Without<Avatar>>,
    travel: Res<Travel>,
    mut inspect: ResMut<InspectRequests>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
    mut andon: ResMut<crate::shell::andon::AndonPanelState>,
    walk: Res<ClickWalk>,
) {
    let presses = std::mem::take(&mut inspect.0);
    if capture.blocked {
        prompt.set_hint("");
        if prompt.speaking.is_some() {
            prompt.clear_dialogue();
        }
        return;
    }
    if travel.stairs.is_some() {
        prompt.set_hint("Stairwell");
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        selection.room = None;
        prompt.clear_dialogue();
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
    let p = avatar.translation;
    let active_colleague = prompt.speaking.and_then(|entity| {
        let (_, transform, figure) = figures.get(entity).ok()?;
        (figure.level == active.level
            && p.xz().distance(transform.translation.xz()) <= COLLEAGUE_CONTEXT_RANGE)
            .then_some((entity, figure))
    });
    if prompt.speaking.is_some() && active_colleague.is_none() {
        prompt.clear_dialogue();
    }
    if travel.lift.locks_movement() {
        prompt.set_hint("Lift in transit");
        return;
    }
    if let Some(hint) = walk.hint() {
        prompt.set_hint(hint);
        return;
    }
    if travel.lift.in_use(p.x, p.z) {
        let code = building
            .0
            .level(travel.lift.target)
            .map_or("—", |floor| floor.code.as_str());
        match travel.lift.phase {
            LiftPhase::Open if travel.lift.can_select_floor(p.x, p.z) => {
                prompt.set_hint(&format!(
                    "E  Ride to {code}    F  Lift stops    Page Up / Down  Select floor"
                ));
            }
            LiftPhase::Open => prompt.set_hint("Step clear of the doorway to choose a floor"),
            _ => prompt.set_hint("Lift doors moving"),
        }
        return;
    }
    if near_lift(p.x, p.z) {
        prompt.set_hint(match travel.lift.phase {
            LiftPhase::Closed => "E  Call lift",
            LiftPhase::Open => "Walk into the lift",
            _ => "Lift arriving",
        });
        return;
    }
    if (STAIR_LEFT..=STAIR_RIGHT).contains(&p.x)
        && [(STAIR_TOP, Mouth::Upper), (STAIR_BOTTOM, Mouth::Lower)]
            .into_iter()
            .any(|(z, mouth)| {
                (p.z - z).abs() < 1.35 && building.0.stairs.flight(active.level, mouth).is_some()
            })
    {
        prompt.set_hint("Stairs  ·  Walk through the landing");
        return;
    }
    if crate::building::has_andon(active.level) && near_andon_cord(p) {
        prompt.set_hint("E  Inspect the andon cord");
        if presses > 0 {
            andon.requested = true;
            prompt.clear_dialogue();
        }
        return;
    }
    let nearby_colleague = figures
        .iter()
        .filter(|(_, _, figure)| figure.level == active.level)
        .map(|(entity, transform, figure)| {
            let d = (transform.translation.x - p.x).hypot(transform.translation.z - p.z);
            (entity, figure, d)
        })
        .filter(|(_, _, distance)| *distance < 1.45)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(entity, figure, _)| (entity, figure));
    if let Some((entity, person)) = active_colleague.or(nearby_colleague) {
        if prompt.speaking == Some(entity) {
            prompt.set_hint("E  Open their workstation    Esc  Leave");
            if presses > 0 {
                selection.room = Some(person.room.clone());
                prompt.clear_dialogue();
            }
        } else {
            prompt.set_hint(&format!("E  Talk to {}", person.name));
            if presses > 1 {
                selection.room = Some(person.room.clone());
            } else if presses == 1 {
                selection.room = None;
                prompt.begin_colleague(entity, person);
            }
        }
        return;
    }
    let rooms = building.0.rooms_on(active.level);
    let layout = map_floor(&rooms);
    let nearest = layout
        .points
        .iter()
        .map(|point| {
            let distance = (point.x - avatar.translation.x).hypot(point.z - avatar.translation.z);
            (distance, point.room.clone())
        })
        .filter(|(distance, _)| *distance <= INSPECT_RANGE)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, room)) = nearest {
        let label = rooms
            .iter()
            .find(|candidate| candidate.id == room)
            .map_or("workstation", |room| room.label.as_str());
        prompt.set_hint(&format!("E  Open {label}"));
        if presses > 0 {
            selection.room = Some(room);
        }
    } else {
        prompt.set_hint("");
    }
}

impl WorldPrompt {
    pub(crate) fn begin_colleague(&mut self, entity: Entity, person: &FigureMarker) {
        self.speaking = Some(entity);
        self.dialogue = format!(
            "{} · {}\n{}\nAssigned workstation · {}",
            person.name, person.role, person.task, person.workstation,
        );
        self.set_hint("E  Open their workstation    Esc  Leave");
    }

    fn set_hint(&mut self, value: &str) {
        if self.hint != value {
            self.hint = value.to_owned();
        }
    }

    pub(crate) fn clear_dialogue(&mut self) {
        self.speaking = None;
        self.dialogue.clear();
    }
}
