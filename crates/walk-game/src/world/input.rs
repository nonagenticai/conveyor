//! Keyboard and pointer input: movement with collision and sliding, the boom's orbit, the lift
//! keys and E to inspect.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use bevy::window::WindowEvent;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::building::scene::{
    COLLEAGUE_CONTEXT_RANGE, FigureMarker, StationMarker, near_andon_cord,
};
use crate::model::collision::{COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use crate::model::inbox::{Note, Position};
use crate::model::layout::map_floor;
use crate::model::locomotion::{GroundMotion, GroundStep};
use crate::model::navigation::{ClickWalk, NavigationStep};
use crate::model::simulation::{Press, PressOutcome, Presses};
use crate::model::targeting;
use crate::model::traversal::{Mouth, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP};
use crate::platform::runtime;
use crate::ui::render::KeyboardCapture;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole, ascii};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::schema::{FieldKind, FieldSpec};

use super::travel::{LiftPhase, Travel};
use super::{ActiveFloor, Avatar, Boom, BuildingData, PendingFloor, PhysicalArrival, Selection};

thread_local! {
    /// The `positions.list` read the seat map comes from, refreshed by [`install_positions`].
    ///
    /// A thread-local mirror of the inbox's poll pattern: the world systems below read it, and
    /// the async fetch has no Bevy resource to write into until it answers.
    static SEATS: RefCell<SeatCache> = RefCell::new(SeatCache::default());
    /// The thread of the colleague whose card is open: the seat, the last `messages.list`
    /// answer and the outcome line.
    static THREAD: RefCell<Option<ThreadState>> = const { RefCell::new(None) };
    /// The session the colleague modal was opened in, `None` for a guest's. Kept apart from
    /// [`THREAD`], which stays empty when the room has no readable seat.
    static THREAD_SESSION: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct SeatCache {
    /// The session the read belongs to; a change (sign-in/out) drops the read.
    session: Option<(String, String)>,
    /// `None` while the read is in flight or not started, then the answer.
    result: Read<BTreeMap<String, Position>>,
}

struct ThreadState {
    session: (String, String),
    seat: Position,
    notes: Read<Vec<Note>>,
    instance: Rc<()>,
    reading: bool,
    sending: bool,
    refresh_after: f32,
    cursor: Option<String>,
    previous: Vec<Note>,
    status: Option<String>,
}

type Read<T> = Option<Result<T, String>>;

/// Use the same positions read as the portfolio so a removed assignment
/// cannot survive in the workstation cache. Missing grant and failed read
/// have separate states from a successfully loaded empty roster.
pub(crate) fn install_positions(value: Option<&Value>, pending: bool) {
    let result = if pending {
        None
    } else {
        Some(
            value
                .ok_or_else(|| "Positions unavailable".to_string())
                .and_then(crate::model::inbox::station_map),
        )
    };
    SEATS.with(|cache| {
        *cache.borrow_mut() = SeatCache {
            session: runtime::session_key(),
            result,
        }
    });
}

/// What the record says about a room's seat — the card never guesses between these.
enum SeatView {
    Unavailable(&'static str),
    Loading,
    Unreadable,
    Found(Position),
    Missing,
}

fn seat_view(room: &str) -> SeatView {
    let Some(session) = runtime::session_key() else {
        return SeatView::Unavailable("Sign in to a tenant to see this seat.");
    };
    if !runtime::granted("positions.list") {
        return SeatView::Unavailable("Your role cannot view positions.");
    }
    SEATS.with(|seats| {
        let cache = seats.borrow();
        if cache.session.as_ref() != Some(&session) {
            return SeatView::Loading;
        }
        match &cache.result {
            None => SeatView::Loading,
            Some(Err(_)) => SeatView::Unreadable,
            Some(Ok(map)) => match map.get(room) {
                Some(position) => SeatView::Found(position.clone()),
                None => SeatView::Missing,
            },
        }
    })
}

pub(super) fn position_label(id: &str) -> Option<String> {
    position_for(id).map(|p| p.title)
}

/// The room a position's desk is in, or `None` when the building has no such room.
pub(super) fn position_room(id: &str, building: &BuildingData) -> Option<String> {
    let seat = position_for(id)?;
    let exists = |room: &str| building.0.rooms.iter().any(|r| r.id == room);
    if let Some(alias) = seat
        .station()
        .filter(|room| exists(room) && station_seat(room).is_ok_and(|p| p.id == id))
    {
        return Some(alias.to_owned());
    }
    (seat.status == "active")
        .then(|| format!("position:{id}"))
        .filter(|room| exists(room))
}

fn position_for(id: &str) -> Option<Position> {
    let session = runtime::session_key()?;
    if !runtime::granted("positions.list") {
        return None;
    }
    SEATS.with(|cache| {
        let cache = cache.borrow();
        if cache.session.as_ref() != Some(&session) {
            return None;
        }
        cache
            .result
            .as_ref()?
            .as_ref()
            .ok()?
            .values()
            .find(|p| p.id == id)
            .cloned()
    })
}

pub(super) fn has_bound_seats() -> bool {
    SEATS.with(|cache| matches!(&cache.borrow().result, Some(Ok(seats)) if seats.values().any(|s| s.binding_id.as_ref().is_some_and(|id| !id.is_empty()))))
}

pub(crate) fn station_seat(room: &str) -> Result<Position, &'static str> {
    match seat_view(room) {
        SeatView::Found(seat) => Ok(seat),
        SeatView::Missing => Err("No seat on record for this room"),
        SeatView::Loading => Err("The seat record is still loading - try again"),
        SeatView::Unreadable => Err("The seat record could not be read"),
        SeatView::Unavailable(line) => Err(line),
    }
}

fn set_thread_status(status: Option<String>) {
    THREAD.with(|thread| {
        if let Some(state) = thread.borrow_mut().as_mut() {
            state.status = status;
        }
    });
}

// Each open seat owns its polling state. A late read or post cannot update
// a different visit to the same seat. Continue only with server-issued cursors.
fn refresh_thread(dt: f32) {
    let request = THREAD.with(|thread| {
        let mut current = thread.borrow_mut();
        let state = current.as_mut()?;
        if !runtime::granted("messages.list") {
            state.notes = Some(Err("Your role cannot view message history.".into()));
            state.previous.clear();
            state.cursor = None;
            return None;
        }
        state.refresh_after -= dt;
        if state.reading || state.refresh_after > 0. {
            return None;
        }
        state.reading = true;
        state.refresh_after = 10.;
        let mut input = json!({"to_position_id":state.seat.id});
        if let Some(cursor) = &state.cursor {
            input["cursor"] = json!(cursor);
        }
        Some((state.instance.clone(), state.session.clone(), input))
    });
    let Some((instance, session, input)) = request else {
        return;
    };
    spawn_local(async move {
        if runtime::session_key().as_ref() != Some(&session) {
            return;
        }
        let result = runtime::invoke_action("messages.list", input, None, None)
            .await
            .map_err(|problem| problem.line())
            .and_then(|body| {
                serde_json::from_value::<crate::model::inbox::Notes>(body)
                    .map_err(|_| "Unreadable message history.".to_owned())
            });
        THREAD.with(|thread| {
            let mut current = thread.borrow_mut();
            let Some(state) = current
                .as_mut()
                .filter(|s| Rc::ptr_eq(&s.instance, &instance))
            else {
                return;
            };
            state.reading = false;
            if !runtime::granted("messages.list")
                || runtime::session_key().as_ref() != Some(&session)
            {
                return;
            }
            state.notes = Some(result.map(|page| {
                let mut notes = state.previous.clone();
                notes.extend(
                    page.messages
                        .into_iter()
                        .filter(|n| n.to_position_id.as_deref() == Some(&state.seat.id)),
                );
                notes.drain(..notes.len().saturating_sub(6));
                if page.next_cursor.is_some() && page.next_cursor != state.cursor {
                    state.cursor = page.next_cursor;
                    state.previous = notes.clone();
                    state.refresh_after = 0.5;
                }
                notes
            }));
        });
    });
}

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
#[allow(clippy::too_many_arguments)]
pub(super) fn sample_controls(
    fingers: Res<super::touch::Fingers>,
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
    let held = |key| keys.pressed(key);
    let mut intent = Vec2::ZERO;
    if held(KeyCode::KeyW) {
        intent += forward;
    }
    if held(KeyCode::KeyS) {
        intent -= forward;
    }
    if held(KeyCode::KeyD) {
        intent += right;
    }
    if held(KeyCode::KeyA) {
        intent -= right;
    }
    let stick = crate::model::locomotion::thumbstick(fingers.stick());
    if intent == Vec2::ZERO && stick != Vec2::ZERO {
        input.intent = right * stick.x - forward * stick.y;
        input.running = true;
    } else {
        input.intent = intent;
        input.running = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    }
    input.manual = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
        .into_iter()
        .any(held)
        || stick != Vec2::ZERO
        || fingers.interact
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
    if fingers.interact || keys.just_pressed(KeyCode::KeyE) {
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
    seat: Res<crate::model::seating::PlayerSeat>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
    mut walk: ResMut<ClickWalk>,
    figures: Query<(&Transform, &FigureMarker), Without<Avatar>>,
) {
    if arrival.target.is_some() && walk.guiding() {
        return;
    }
    if pending.0.is_some() || arrival.target.is_some() {
        walk.cancel();
        return;
    }
    // A player who has claimed a chair does not walk (#2147 G1970.P2.1): the seat machine drives
    // them to the chair and back, and the keys are held for the whole of that — the same hold a
    // captured input or a lift in use gets. Only `PlayerSeatPhase::Free` walks.
    if !seat.walks() {
        walk.cancel();
        motion.ground = GroundMotion::default();
        return;
    }
    if input.manual && !input.captured {
        walk.cancel();
    }
    if input.captured || travel.lifts.locks_movement() {
        // A directory click can close the modal one frame before keyboard
        // capture clears. Keep the queued trip until movement is available.
        if (input.captured && !walk.waiting_to_start()) || !walk.guiding() {
            walk.cancel();
        }
        motion.ground = GroundMotion::default();
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let position = avatar.translation.xz();
    let intent = if input.manual
        || travel.stairs.is_some()
        || (!walk.guiding() && travel.lifts.in_use(position.x, position.y))
    {
        walk.cancel();
        input.intent
    } else {
        let person = walk
            .visiting()
            .filter(|_| walk.waiting_to_start())
            .and_then(|room| {
                figures
                    .iter()
                    .find(|(_, f)| f.level == active.level && f.room == room)
                    .map(|(t, _)| t.translation.xz())
            });
        walk.follow(
            NavigationStep {
                floor: active.level,
                position,
                colliders: &colliders,
                characters: &input.characters,
                speed: motion.ground.speed,
                dt: time.delta_secs(),
            },
            &mut travel.lifts,
            person,
        )
    };
    let lift_doors = travel.lifts.main.doors;
    let kata_doors = travel.lifts.kata.doors;
    arrival.target = motion.ground.step(
        &mut avatar.translation,
        &mut travel.stairs,
        GroundStep {
            colliders: &colliders,
            characters: &input.characters,
            floor: active.level,
            stairs: &building.0.stairs,
            intent,
            running: input.running && !walk.guiding(),
            lift_doors,
            kata_doors,
            dt: time.delta_secs(),
        },
    );
    motion.distance += motion.ground.direction.length();
}

#[derive(Default)]
pub(super) struct OrbitState {
    dragging: bool,
    at_desk: bool,
    free_look: bool,
    turn_speed: f32,
}

impl OrbitState {
    // Smooth angular velocity through bends and keep the chosen turn direction
    // when the next waypoint is directly behind the player.
    fn turn(&mut self, boom: &mut Boom, yaw: f32, dt: f32) {
        let turn = yaw - boom.yaw;
        let mut angle = turn.sin().atan2(turn.cos());
        if angle.abs() > 3.05 && self.turn_speed.abs() > 0.1 {
            angle = angle.abs().copysign(self.turn_speed);
        }
        let desired = (angle * 5.).clamp(-2.6, 2.6);
        self.turn_speed += (desired - self.turn_speed) * (1. - (-12. * dt).exp());
        if angle.abs() < 0.002 || (self.turn_speed * dt).abs() >= angle.abs() {
            boom.yaw += angle;
            boom.arrival_yaw = None;
            self.turn_speed = 0.;
        } else {
            boom.yaw += self.turn_speed * dt;
        }
    }
}

/// Left-drag orbits the boom; the wheel zooms it; the arrow keys turn it.
#[allow(clippy::too_many_arguments)]
pub(super) fn orbit(
    seat: Res<crate::building::scene::PlayerSeatDrop>,
    mut state: Local<OrbitState>,
    mut clean: ResMut<super::CleanView>,
    walk: Res<ClickWalk>,
    active: Res<ActiveFloor>,
    avatar: Query<&Transform, With<Avatar>>,
    fingers: Res<super::touch::Fingers>,
    time: Res<Time<Virtual>>,
    mut events: MessageReader<WindowEvent>,
    scroll: Res<AccumulatedMouseScroll>,
    keys: Res<ButtonInput<KeyCode>>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    mut boom: ResMut<Boom>,
) {
    // Honor event order. Accumulating all mouse motion before checking the
    // button can turn a click into a large orbit on a slow frame.
    let mut delta = fingers.delta;
    for event in events.read() {
        match event {
            WindowEvent::MouseButtonInput(button) if button.button == MouseButton::Left => {
                state.dragging = button.state.is_pressed() && !capture.blocked;
            }
            WindowEvent::MouseMotion(motion) if state.dragging => delta += motion.delta,
            WindowEvent::WindowFocused(focus) if !focus.focused => {
                state.dragging = false;
                delta = Vec2::ZERO;
            }
            _ => {}
        }
    }
    boom.manual_orbit = false;
    let dt = time.delta_secs().min(0.08);
    if !capture.blocked && !boom.first_person && keys.just_pressed(KeyCode::KeyX) {
        boom.framing.swap();
    }
    let zoom = !capture.blocked && (keys.pressed(KeyCode::KeyZ) || fingers.lens());
    // Trackpads and browser wheels often report pixels, not lines.
    let lines = match scroll.unit {
        MouseScrollUnit::Pixel => scroll.delta.y / 40.,
        MouseScrollUnit::Line => scroll.delta.y,
    };
    let step = if capture.blocked {
        0.
    } else {
        fingers.pinch + lines.clamp(-4., 4.) * 0.14
    };
    boom.framing
        .adjust_lens(clean.active && !capture.blocked, step);
    boom.framing.advance(zoom, dt);
    if !clean.active {
        boom.framing.film = false;
    }
    if capture.blocked {
        state.dragging = false;
        state.turn_speed = 0.;
        return;
    }
    if !walk.guiding() && walk.target(active.level).is_none() {
        state.free_look = false;
    }
    // Take over at the current angle. Guided paths move in world space,
    // but manual movement is camera-relative and must never spiral.
    let steering = keys.any_pressed([
        KeyCode::KeyW,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
    ]);
    // A quick tap can be pressed and released in a single frame.
    let change_view = keys.any_just_pressed([KeyCode::KeyV, KeyCode::KeyR, KeyCode::Escape]);
    if (clean.orbit || boom.framing.film)
        && (delta != Vec2::ZERO
            || (!clean.active && scroll.delta.y != 0.)
            || fingers.stick().length() > crate::model::locomotion::STICK_DEAD_ZONE
            || steering
            || change_view
            || boom.reset_requested)
    {
        clean.orbit = false;
        boom.framing.film = false;
    }
    if clean.active && clean.orbit {
        boom.framing.film = true;
        boom.first_person = false;
        boom.manual_orbit = true;
        boom.arrival_yaw = None;
        state.free_look = true;
        boom.yaw += dt * 0.34 * boom.framing.sensitivity();
    }
    if keys.just_pressed(KeyCode::KeyV) {
        boom.first_person = !boom.first_person;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        boom.reset_view();
    }
    if std::mem::take(&mut boom.reset_requested) {
        state.free_look = true;
        state.turn_speed = 0.;
        boom.manual_orbit = true;
        return;
    }
    let viewing_desk = seat.occupied && boom.first_person;
    if viewing_desk && !state.at_desk {
        boom.yaw = if seat.reverse {
            std::f32::consts::PI
        } else {
            0.
        };
        boom.pitch = 0.30;
        boom.arrival_yaw = None;
    }
    state.at_desk = viewing_desk;
    let gain = boom.framing.sensitivity();
    let axis =
        |positive, negative| f32::from(keys.pressed(positive)) - f32::from(keys.pressed(negative));
    let yaw = axis(KeyCode::ArrowLeft, KeyCode::ArrowRight);
    let pitch = axis(KeyCode::ArrowDown, KeyCode::ArrowUp);
    if delta != Vec2::ZERO || yaw != 0. || pitch != 0. {
        state.free_look = true;
        boom.manual_orbit = true;
        boom.arrival_yaw = None;
        boom.yaw += (yaw * 1.8 * dt - delta.x * 0.005) * gain;
        let (low, high) = if boom.first_person {
            (-1.1, 1.25)
        } else {
            (-0.20, 0.85)
        };
        boom.pitch = (boom.pitch + (pitch * 1.1 * dt + delta.y * 0.004) * gain).clamp(low, high);
    }
    if !boom.first_person {
        boom.pitch = boom.pitch.clamp(-0.20, 0.85);
        if !clean.active && scroll.delta.y != 0. {
            boom.zoom_target = (boom.zoom_target - lines.clamp(-4., 4.) * 0.25).clamp(2.6, 7.5);
            boom.manual_orbit = true;
        }
        boom.distance += (boom.zoom_target - boom.distance) * (1. - (-14. * dt).exp());
    }
    if walk.visiting().is_some()
        || seat.occupied
        || keys.pressed(KeyCode::Escape)
        || [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
            .into_iter()
            .any(|key| keys.pressed(key))
        || fingers.stick().length() > crate::model::locomotion::STICK_DEAD_ZONE
    {
        boom.arrival_yaw = None;
    }
    let guided = || {
        if state.free_look || boom.first_person {
            return None;
        }
        let pos = avatar.single().ok()?.translation.xz();
        walk.cabin_yaw().or_else(|| {
            let back = pos - walk.look_ahead(active.level, pos, 2.35)?;
            (back.length_squared() > 0.18).then(|| back.x.atan2(back.y))
        })
    };
    if let Some(target) = boom.arrival_yaw.or_else(guided) {
        state.turn(&mut boom, target, dt);
    } else {
        state.turn_speed = 0.;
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
        || travel.lifts.locks_movement()
    {
        presses.0.clear();
        return;
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
    let p = avatar.translation;
    while let Some(press) = presses.0.pop_front() {
        let lifts = &mut travel.lifts;
        match press.apply_cars(&mut lifts.main, &mut lifts.kata, active.level, p.x, p.z) {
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
    pub nearby: Option<Entity>,
    pub station_target: Option<String>,
    pub ask: bool,
    pub inspect_job: bool,
    pub notebook: bool,
    pub tools: bool,
    pub next_stop: bool,
}

/// The colleague thread's modal layer key.
pub(crate) const COLLEAGUE_MODAL: &str = "world.colleague";

/// The question form's stable key inside that modal.
pub(crate) const ASK_FORM: &str = "world.colleague.ask";

/// The history's stable read key, for the spec surface (`world.colleague.thread`).
pub(crate) const THREAD_KEY: &str = "world.colleague.thread";

/// The last posted question's stable read key, for the spec surface.
pub(crate) const POSTED_KEY: &str = "world.colleague.posted";

/// The colleague thread's world inputs, bundled to keep `interact` inside Bevy's
/// sixteen-parameter limit — the bridge's publish groups do the same (`ui/render/bridge.rs`).
#[derive(SystemParam)]
pub(super) struct ColleagueThread<'w, 's> {
    pulse: Res<'w, super::pulse::Pulse>,
    round: ResMut<'w, crate::model::round::Round>,
    time: Res<'w, Time<Real>>,
    commands: Commands<'w, 's>,
    theme: Res<'w, Theme>,
    seat: Res<'w, crate::model::seating::PlayerSeat>,
    offer: Res<'w, crate::building::scene::SeatOffer>,
    stack: ResMut<'w, ModalStack>,
    forms: ResMut<'w, Forms>,
    lines: Query<'w, 's, (&'static mut Text, Option<&'static PostedLine>), With<ThreadLine>>,
}

/// E acts on the current fixture or person; Esc restores the walk. The colleague thread's
/// sync runs first: the modal it owns holds the keyboard (`capture.blocked`), so the repaint
/// and the post consumption must happen before the block check below.
#[allow(clippy::too_many_arguments)]
pub(super) fn interact(
    mut thread: ColleagueThread,
    keys: Res<ButtonInput<KeyCode>>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    avatar: Query<&Transform, With<Avatar>>,
    figures: Query<(Entity, &Transform, &crate::building::scene::FigureMarker), Without<Avatar>>,
    travel: Res<Travel>,
    colliders: Option<Res<CollisionMap>>,
    mut inspect: ResMut<InspectRequests>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
    mut andon: ResMut<crate::shell::andon::AndonPanelState>,
    mut walk: ResMut<ClickWalk>,
    mut boom: ResMut<Boom>,
) {
    sync_thread(
        thread.time.delta_secs(),
        &mut thread.commands,
        &mut thread.stack,
        &mut thread.forms,
        &mut thread.lines,
    );
    let presses = std::mem::take(&mut inspect.0);
    prompt.nearby = None;
    prompt.station_target = None;
    let next_stop = std::mem::take(&mut prompt.next_stop);
    let ask = std::mem::take(&mut prompt.ask);
    let tools = std::mem::take(&mut prompt.tools);
    let notebook = std::mem::take(&mut prompt.notebook);
    let inspect_job = std::mem::take(&mut prompt.inspect_job);
    if capture.blocked {
        prompt.set_hint("");
        // The thread belongs to this conversation. Retain its chair while
        // asking, including the frame when the dialog releases keyboard focus.
        if prompt.speaking.is_some()
            && thread.stack.top().is_some()
            && !thread.stack.is_open(COLLEAGUE_MODAL)
            && !thread.stack.is_open(super::notebook::KEY)
            && !thread.stack.is_open(super::activity::KEY)
            && !thread.stack.is_open(super::toolbox::KEY)
        {
            prompt.clear_dialogue();
        }
        return;
    }
    if let Some(flight) = travel.stairs {
        let code = |level| building.0.level(level).map_or("—", |l| l.code.as_str());
        prompt.set_hint(&format!(
            "Stairs  ·  Up to {}  ·  Down to {}",
            code(flight.upper),
            code(flight.lower())
        ));
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        if thread.stack.is_open(COLLEAGUE_MODAL) {
            modal::close_modal(&mut thread.commands, &mut thread.stack, COLLEAGUE_MODAL);
            close_thread();
        }
        selection.room = None;
        prompt.clear_dialogue();
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
    // A seated walker works at the claimed station, even if a different
    // colleague is within conversation range. The offer is frozen until free.
    if !thread.seat.walks() {
        prompt.clear_dialogue();
        if thread.seat.seated() {
            prompt.station_target = Some(thread.offer.room.clone());
            prompt.set_hint("E  Open this workstation");
            if presses > 0 {
                selection.room = Some(thread.offer.room.clone());
            }
        } else {
            prompt.set_hint("");
        }
        return;
    }
    let p = avatar.translation;
    if let Some(room) = walk.take_arrival()
        && let Some((entity, transform, figure)) = figures
            .iter()
            .find(|(_, _, f)| f.level == active.level && f.room == room)
    {
        let offset = p.xz() - transform.translation.xz();
        if offset.length() <= COLLEAGUE_CONTEXT_RANGE {
            boom.arrival_yaw = Some(offset.x.atan2(offset.y));
            prompt.begin_colleague(entity, figure);
        } else {
            prompt.dialogue = format!("{} moved. Walk closer to talk.", figure.name);
        }
    }
    let active_colleague = prompt.speaking.and_then(|entity| {
        let (_, transform, figure) = figures.get(entity).ok()?;
        (figure.level == active.level
            && p.xz().distance(transform.translation.xz()) <= COLLEAGUE_CONTEXT_RANGE)
            .then_some((entity, figure))
    });
    if prompt.speaking.is_some() && active_colleague.is_none() {
        prompt.clear_dialogue();
    }
    if travel.lifts.locks_movement() && !walk.guiding() {
        prompt.set_hint("Lift in transit");
        return;
    }
    if let Some(hint) = walk.hint() {
        prompt.set_hint(hint);
        return;
    }
    if let Some(shaft) = travel.lifts.addressed(p.x, p.z) {
        let car = travel.lifts.get(shaft);
        if car.in_use(p.x, p.z) {
            let code = building
                .0
                .level(car.target)
                .map_or("—", |floor| floor.code.as_str());
            match car.phase {
                LiftPhase::Open if car.can_select_floor(p.x, p.z) => {
                    prompt.set_hint(&format!(
                        "E  Ride to {code}    F  Lift stops    Page Up / Down  Select floor"
                    ));
                }
                LiftPhase::Open => {
                    prompt.set_hint("Step clear of the doorway to choose a floor");
                }
                _ => prompt.set_hint("Lift doors moving"),
            }
            return;
        }
        if shaft.near_lift(p.x, p.z) {
            prompt.set_hint(match (car.phase, shaft) {
                (LiftPhase::Closed, crate::model::traversal::Shaft::Kata) => "E  Call Kata lift",
                (LiftPhase::Closed, _) => "E  Call lift",
                (LiftPhase::Open, _) => "Walk into the lift",
                _ => "Lift arriving",
            });
            return;
        }
    }
    if (STAIR_LEFT..=STAIR_RIGHT).contains(&p.x) {
        for (z, mouth, direction) in [
            (STAIR_TOP, Mouth::Upper, "down"),
            (STAIR_BOTTOM, Mouth::Lower, "up"),
        ] {
            if (p.z - z).abs() < 1.35
                && let Some(flight) = building.0.stairs.flight(active.level, mouth)
                && let Some(next) = building.0.level(flight.other(active.level))
            {
                if walk_stairs::rails(crate::model::collision::AVATAR_RADIUS).contains(&p.x) {
                    prompt.set_hint(&format!("Stairs  ·  Walk {direction} to {}", next.code));
                } else {
                    prompt.set_hint("Stairs  ·  Move between the rails");
                }
                return;
            }
        }
    }
    if crate::building::has_andon(active.level) && near_andon_cord(p) {
        prompt.set_hint("E  Inspect the andon cord");
        if presses > 0 {
            andon.requested = true;
            prompt.clear_dialogue();
        }
        return;
    }
    let forward = (Quat::from_rotation_y(boom.yaw) * Vec3::NEG_Z).xz();
    let observer = targeting::Observer {
        x: p.x,
        z: p.z,
        forward_x: forward.x,
        forward_z: forward.y,
        first_person: boom.first_person,
    };
    let eye = p + Vec3::Y * 1.6;
    let figures_on_floor: Vec<_> = figures
        .iter()
        .filter(|(_, _, figure)| figure.level == active.level)
        .collect();
    let colleague_candidates: Vec<_> = figures_on_floor
        .iter()
        .map(|(_, transform, figure)| {
            let head = transform.translation + Vec3::Y * 1.6;
            let visible = super::sightline_clear(
                colliders.as_deref(),
                active.level,
                &travel.lifts,
                eye,
                head,
            );
            targeting::Candidate {
                key: figure.room.clone(),
                x: transform.translation.x,
                z: transform.translation.z,
                visible,
            }
        })
        .collect();
    let nearby_colleague = targeting::best(
        &observer,
        &colleague_candidates,
        &targeting::Reach::COLLEAGUE,
    )
    .map(|index| {
        let (entity, _, figure) = figures_on_floor[index];
        (entity, figure)
    });
    if let Some((entity, person)) = active_colleague.or(nearby_colleague) {
        prompt.nearby = Some(entity);
        if prompt.speaking == Some(entity) {
            // The card names the seat the record holds; while the read is in flight the line
            // changes, so it is recomputed each frame until it settles.
            let mut card = colleague_card(person);
            let round = &mut thread.round;
            if round.pending.first() == Some(&person.room) {
                round.meet(&person.room);
            }
            let at_stop = round.last.as_ref() == Some(&person.room);
            let mut hint = "E  Workstation    Q  Ask    T  Tools    O  Notes    Esc  Leave";
            if at_stop {
                if let Some(next) = round.next(&building.0) {
                    let code = building.0.level(next.level).map_or("", |l| l.code.as_str());
                    card.push_str(&format!(
                        "\nRound {}/{}   /   Next   {}   {}",
                        round.met,
                        round.met + round.pending.len(),
                        code,
                        next.agent
                    ));
                    hint = "E  Workstation    Q  Ask    T  Tools    O  Notes    N  Next stop    Esc  Leave";
                    if (next_stop || keys.just_pressed(KeyCode::KeyN))
                        && round.resume(&building.0, &mut walk)
                    {
                        prompt.clear_dialogue();
                        selection.room = None;
                        return;
                    }
                } else {
                    card.push_str(&format!("\nRound complete   /   {} visits", round.met));
                }
            }
            if let Some((_, run)) = thread.pulse.job(&person.room) {
                card.push_str(&format!(
                    "\nLatest job   /   {}   /   Attempt {}",
                    run.status.replace('_', " "),
                    run.attempt
                ));
                hint = if at_stop && !round.pending.is_empty() {
                    "E  Desk    Q  Ask    T  Tools    O  Notes    J  Job activity    N  Next stop    Esc  Leave"
                } else {
                    "E  Desk    Q  Ask    T  Tools    O  Notes    J  Job activity    Esc  Leave"
                };
                if inspect_job || keys.just_pressed(KeyCode::KeyJ) {
                    super::activity::open(
                        &mut thread.commands,
                        &thread.theme,
                        &mut thread.stack,
                        &person.room,
                        &person.name,
                    );
                    return;
                }
            }
            if prompt.dialogue != card {
                prompt.dialogue = card;
            }
            prompt.set_hint(hint);
            if (notebook || keys.just_pressed(KeyCode::KeyO)) && thread.stack.top().is_none() {
                if let Some(room) = building.0.rooms.iter().find(|room| room.id == person.room) {
                    let floor = building
                        .0
                        .level(room.level)
                        .map_or("", |level| level.code.as_str());
                    super::notebook::open(
                        &mut thread.commands,
                        &thread.theme,
                        &mut thread.stack,
                        &mut thread.forms,
                        &room.id,
                        &format!("{floor} · {}", room.label),
                        None,
                        super::notebook::Seed::None,
                    );
                }
            } else if tools || keys.just_pressed(KeyCode::KeyT) {
                super::toolbox::open(
                    &mut thread.commands,
                    &thread.theme,
                    &mut thread.stack,
                    &person.room,
                    &person.name,
                );
            } else if ask || keys.just_pressed(KeyCode::KeyQ) {
                open_thread(
                    &mut thread.commands,
                    &thread.theme,
                    &mut thread.stack,
                    &mut thread.forms,
                    &person.room,
                    &person.name,
                    None,
                );
            } else if presses > 0 {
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
    let station_candidates: Vec<_> = layout
        .points
        .iter()
        .map(|point| {
            let focus = Vec3::new(point.x, p.y + 1.0, point.z);
            let visible = super::sightline_clear(
                colliders.as_deref(),
                active.level,
                &travel.lifts,
                eye,
                focus,
            );
            targeting::Candidate {
                key: point.room.clone(),
                x: point.x,
                z: point.z,
                visible,
            }
        })
        .collect();
    if let Some(index) = targeting::best(&observer, &station_candidates, &targeting::Reach::STATION)
    {
        let room = station_candidates[index].key.clone();
        let label = rooms
            .iter()
            .find(|candidate| candidate.id == room)
            .map_or("workstation", |room| room.label.as_str());
        prompt.station_target = Some(room.clone());
        prompt.set_hint(&format!("E  Open {label}"));
        if presses > 0 {
            selection.room = Some(room);
        }
    } else {
        prompt.set_hint("");
    }
}

/// The colleague's card: name · role, the task, and the seat the record holds for the room.
/// `positions.list` (keyed by position ID or authored `meta.station`) is the only source — when it names no seat the
/// card says so; a join is never invented.
fn colleague_card(person: &FigureMarker) -> String {
    let seat_line = match seat_view(&person.room) {
        SeatView::Unavailable(line) => {
            format!("Assigned workstation · {} · {line}", person.workstation)
        }
        SeatView::Found(seat) => format!(
            "Assigned workstation · {} · seat on record: {}",
            person.workstation, seat.title
        ),
        SeatView::Missing => format!(
            "Assigned workstation · {} · No seat on record for this room",
            person.workstation
        ),
        SeatView::Loading => format!(
            "Assigned workstation · {} · seat record still loading",
            person.workstation
        ),
        SeatView::Unreadable => format!(
            "Assigned workstation · {} · the seat record could not be read",
            person.workstation
        ),
    };
    format!(
        "{} · {}\n{}\n{}",
        person.name, person.role, person.task, seat_line
    )
}

impl WorldPrompt {
    pub(crate) fn begin_colleague(&mut self, entity: Entity, person: &FigureMarker) {
        self.speaking = Some(entity);
        self.dialogue = colleague_card(person);
        self.set_hint("E  Workstation    Q  Ask    T  Tools    O  Notes    Esc  Leave");
    }

    fn set_hint(&mut self, value: &str) {
        if self.hint != value {
            self.hint = value.to_owned();
        }
    }

    pub(crate) fn clear_dialogue(&mut self) {
        self.ask = false;
        self.inspect_job = false;
        self.notebook = false;
        self.tools = false;
        self.speaking = None;
        self.dialogue.clear();
    }
}

/// A thread line, repainted in place while the thread is open: the history or the outcome.
#[derive(Component)]
pub(super) struct ThreadLine;

/// The outcome line's marker (the post's result, or empty); the history line lacks it.
#[derive(Component)]
pub(super) struct PostedLine;

/// Opens the colleague's thread: the modal with the question form and the message history.
/// `messages.open_thread` needs a card/approval subject and is never called — the thread is the
/// `messages.list` history of the seat. When the record holds no seat for the room the modal
/// says so; a join is never invented.
pub(super) fn open_thread(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ResMut<ModalStack>,
    forms: &mut ResMut<Forms>,
    room: &str,
    name: &str,
    draft: Option<String>,
) {
    if stack.is_open(COLLEAGUE_MODAL) {
        return;
    }
    THREAD_SESSION.with(|opened| *opened.borrow_mut() = runtime::session_key());
    // No thread without a seat: the modal says what the record does — a join is never
    // invented, and a read still in flight is not claimed as an absent seat.
    let seat = match station_seat(room) {
        Ok(seat) => seat,
        Err(line) => {
            let dialog = modal::open_modal(
                commands,
                &theme.tokens,
                stack,
                ModalSpec {
                    key: COLLEAGUE_MODAL,
                    title: format!("Thread · {name}"),
                    width: 480.0,
                },
            );
            let entity = style::spawn_line(commands, dialog, &theme.tokens, TextRole::Body, line);
            commands.entity(entity).insert(UiKey::new(THREAD_KEY));
            thread_back(commands, dialog, theme);
            return;
        }
    };
    let Some(session) = runtime::session_key() else {
        return;
    };
    let readable = runtime::granted("messages.list");

    THREAD.with(|thread| {
        *thread.borrow_mut() = Some(ThreadState {
            session,
            seat: seat.clone(),
            instance: Rc::new(()),
            reading: false,
            sending: false,
            refresh_after: 0.,
            cursor: None,
            previous: Vec::new(),
            notes: (!readable).then(|| Err("Your role cannot view message history.".into())),
            status: None,
        });
    });
    let dialog = modal::open_modal(
        commands,
        &theme.tokens,
        stack,
        ModalSpec {
            key: COLLEAGUE_MODAL,
            title: format!("Thread · {name} · {}", seat.title),
            width: 560.0,
        },
    );
    commands
        .entity(dialog)
        .insert(bevy::ui_widgets::ScrollArea)
        .entry::<Node>()
        .and_modify(|mut node| node.overflow = Overflow::scroll_y());
    style::spawn_line(
        commands,
        dialog,
        &theme.tokens,
        TextRole::Hint,
        ascii(if readable {
            "Messages addressed to this seat · Updates every 10 seconds"
        } else {
            "Messages addressed to this seat"
        }),
    );
    let history = style::spawn_line(
        commands,
        dialog,
        &theme.tokens,
        TextRole::Body,
        "Loading the thread...",
    );
    commands
        .entity(history)
        .insert((UiKey::new(THREAD_KEY), ThreadLine));
    let posted = style::spawn_line(commands, dialog, &theme.tokens, TextRole::Hint, "");
    commands
        .entity(posted)
        .insert((UiKey::new(POSTED_KEY), ThreadLine, PostedLine));
    if runtime::granted("messages.post") {
        let reviewing = draft.is_some();
        form::spawn_form(
            commands,
            dialog,
            &theme.tokens,
            forms,
            FormSpec {
                key: ASK_FORM,
                fields: vec![FieldSpec {
                    name: "body".into(),
                    label: "Your question".into(),
                    hint: if reviewing {
                        "Review the call reference before sending."
                    } else {
                        "Posted into the thread as an ask."
                    }
                    .into(),
                    required: true,
                    kind: FieldKind::LongText,
                }],
                submit: "Send question".into(),
                notify: false,
                initial: draft
                    .map(|text| BTreeMap::from([("body".into(), text)]))
                    .unwrap_or_default(),
            },
        );
        // Fit a wrapped question and two full UUIDs on a phone.
        if reviewing && let Some(slot) = forms.runtime(ASK_FORM).and_then(|f| f.slots.get("body")) {
            let mut editor = commands.entity(slot.control);
            editor
                .entry::<Node>()
                .and_modify(|mut n| n.min_height = Val::Px(144.));
            editor
                .entry::<bevy::text::EditableText>()
                .and_modify(|mut e| e.visible_lines = Some(8.));
            editor
                .entry::<TextLayout>()
                .and_modify(|mut l| l.linebreak = LineBreak::WordOrCharacter);
        }
    } else {
        style::spawn_line(
            commands,
            dialog,
            &theme.tokens,
            TextRole::Hint,
            "This tenant role cannot post messages.",
        );
    }
    thread_back(commands, dialog, theme);
}

fn thread_back(commands: &mut Commands, dialog: Entity, theme: &Theme) {
    let back = button::spawn_button(
        commands,
        dialog,
        &theme.tokens,
        &ButtonSpec {
            key: "world.colleague.close".into(),
            label: "Close".into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, COLLEAGUE_MODAL);
        },
    );
}

/// Forgets the open thread. The modal's own close path (Esc, the backdrop) drops the layer;
/// this clears the state and the form runtime the thread owned.
pub(super) fn close_thread() {
    THREAD.with(|thread| *thread.borrow_mut() = None);
}

/// Consumes a validated question form, posts it into the open colleague's thread and repaints
/// the history and outcome lines. Called from [`interact`] every frame — ahead of the keyboard
/// block, because the modal holds the keyboard while the player types.
pub(super) fn sync_thread(
    dt: f32,
    commands: &mut Commands,
    stack: &mut ResMut<ModalStack>,
    forms: &mut Forms,
    thread_lines: &mut Query<(&mut Text, Option<&PostedLine>), With<ThreadLine>>,
) {
    if !stack.is_open(COLLEAGUE_MODAL) {
        // The layer closed underneath (Esc or the backdrop): forget the thread and its form.
        if THREAD.with(|thread| thread.borrow().is_some()) {
            close_thread();
        }
        forms.0.remove(ASK_FORM);
        return;
    }
    if THREAD_SESSION.with(|opened| *opened.borrow() != runtime::session_key()) {
        modal::close_modal(commands, stack, COLLEAGUE_MODAL);
        close_thread();
        forms.0.remove(ASK_FORM);
        return;
    }
    refresh_thread(dt);
    if let Some(object) = forms.take_submitted(ASK_FORM) {
        post_question(object);
    }
    let state = THREAD.with(|thread| {
        thread
            .borrow()
            .as_ref()
            .map(|state| (state.notes.clone(), state.status.clone()))
    });
    let Some((notes, status)) = state else {
        return;
    };
    let line = match &notes {
        Some(Ok(notes)) if notes.is_empty() => "No messages in this thread yet.".to_owned(),
        Some(Ok(notes)) => history_line(notes),
        Some(Err(error)) => error.clone(),
        None => "Loading the thread...".into(),
    };
    let outcome = status.unwrap_or_default();
    for (mut text, posted) in thread_lines.iter_mut() {
        let next = if posted.is_some() { &outcome } else { &line };
        if text.0 != *next {
            text.0 = next.clone();
        }
    }
}

/// Posts the typed question as an `ask` into the open thread's seat, then re-reads the history
/// so the question is visible in it. `messages.open_thread` needs a card/approval subject and
/// is never called — the thread is the message history.
fn post_question(object: Value) {
    let Some(session) = runtime::session_key() else {
        return;
    };
    let Some((seat, instance)) = THREAD.with(|thread| {
        thread
            .borrow()
            .as_ref()
            .filter(|state| !state.sending)
            .map(|state| (state.seat.clone(), state.instance.clone()))
    }) else {
        return;
    };
    let text = object.get("body").and_then(Value::as_str).unwrap_or("");
    match seat.message("ask", text) {
        Ok(body) if runtime::granted("messages.post") => {
            THREAD.with(|thread| {
                if let Some(state) = thread.borrow_mut().as_mut() {
                    state.sending = true;
                }
            });
            set_thread_status(Some("Sending question...".into()));
            spawn_local(async move {
                if runtime::session_key().as_ref() != Some(&session) {
                    return;
                }
                let result = runtime::invoke_action("messages.post", body, None, None).await;
                if runtime::session_key().as_ref() != Some(&session)
                    || !THREAD.with(|thread| {
                        thread.borrow().as_ref().is_some_and(|state| {
                            Rc::ptr_eq(&state.instance, &instance) && state.session == session
                        })
                    })
                {
                    return;
                }
                THREAD.with(|thread| {
                    if let Some(state) = thread.borrow_mut().as_mut() {
                        state.sending = false;
                        if result.is_ok() {
                            state.refresh_after = 0.;
                        }
                    }
                });
                match result {
                    Ok(_) => set_thread_status(Some("Question posted.".into())),
                    Err(problem) => set_thread_status(Some(problem.line())),
                }
            });
        }
        Ok(_) => set_thread_status(Some("This tenant role does not grant access.".into())),
        Err(error) => set_thread_status(Some(error.into())),
    }
}

fn history_line(notes: &[Note]) -> String {
    if notes.is_empty() {
        "No messages in this thread yet.".to_owned()
    } else {
        notes
            .iter()
            .rev()
            .take(6)
            .map(|note| {
                format!(
                    "{} · {}",
                    note.intent.as_deref().unwrap_or("message"),
                    note.body
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ---------------------------------------------------------------------------
// The seat and the zone filter (#2147 G1970.P2.1 / P2.2)
// ---------------------------------------------------------------------------

// The seat control's keys, the seat-family decision, the seatable-station filter, and the zone
// chip keys and state value all live in the natively compiled model now (#2147): the shell
// imports them and only spawns and culls, so each decision is a pure function tested natively
// instead of dying silently behind the wasm gate.
use crate::model::building::{
    ChipKind, ChipPresent, ChipStatePlan, zone_chip_key, zone_chip_state_key, zone_reconcile,
};
use crate::model::seating::{
    Chair, SEAT_ROLE_KEY, SEAT_STAND_KEY, SEAT_TAKE_KEY, SeatDestination, SeatFamily,
    SeatLayerAction, seat_family, seat_layer_action, seatable_stations,
};

/// The root the seat controls hang from.
#[derive(Component)]
pub(super) struct SeatControls;

/// The take-seat button.
#[derive(Component)]
pub(super) struct SeatTake;

/// The stand button.
#[derive(Component)]
pub(super) struct SeatStand;

/// The keyed role line.
#[derive(Component)]
pub(super) struct SeatRole;

#[derive(Component)]
pub(super) struct SeatIdentity;

/// Identify the actual caller independently of the chair's authored role.
pub(super) fn seat_identity(
    offer: Res<crate::building::scene::SeatOffer>,
    mut labels: Query<&mut Text, With<SeatIdentity>>,
) {
    let Ok(mut label) = labels.single_mut() else {
        return;
    };
    let text = match runtime::session_key() {
        None => "Local seat · Sign in for shared work".to_owned(),
        Some(_) => {
            let account = runtime::principal_label().unwrap_or_else(|| "Signed in".into());
            let mode = match station_seat(&offer.room) {
                Ok(p)
                    if p.holder_user_id.is_some()
                        && runtime::with(|rt| rt.principal_id() == p.holder_user_id.as_deref()) =>
                {
                    "Position holder"
                }
                Ok(p) if p.binding_id.is_some() => "Shared job",
                Ok(_) => "Visiting",
                Err(reason) => reason,
            };
            format!("{account} · {mode}")
        }
    };
    if label.0 != text {
        label.0 = text;
    }
}

/// The root the zone chips hang from.
#[derive(Component)]
pub(super) struct ZoneChips;

/// World actions float above the exploration HUD and below sheets and dialogs.
const CONTROLS_Z: i32 = 14;

fn controls_node(bottom: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(16.0),
        bottom: Val::Px(bottom),
        max_width: Val::Percent(40.0),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(6.0),
        ..default()
    }
}

/// Shows the seat control while the player can act on it and no other control: the take button
/// within reach of a station that carries a role, the stand button and the role line while they
/// occupy the chair (#2147 G1970.P2.1). The offer's arguments are written here, from the floor's
/// own facts, so the click cannot claim a seat the model did not offer.
#[allow(clippy::too_many_arguments)]
pub(super) fn sync_seat_controls(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    seat: Res<crate::model::seating::PlayerSeat>,
    walk: Res<ClickWalk>,
    mut offer: ResMut<crate::building::scene::SeatOffer>,
    avatar: Query<&Transform, With<Avatar>>,
    stations: Query<&StationMarker>,
    prompt: Res<WorldPrompt>,
    selection: Res<Selection>,
    figures: Query<&FigureMarker>,
    layer: Query<(Entity, &SeatFamily, &Node), With<SeatControls>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
) {
    let Ok(transform) = avatar.single() else {
        return;
    };
    let position = transform.translation.xz();

    // The offer is the floor's decision, made by the natively tested model: the seatable stations
    // on this floor, the nearest within reach. The shell extracts the station bodies from the ECS
    // into plain data and hands them to the model — it decides, the shell only offers.
    // A neighbouring chair can be closer than the colleague across the desk.
    // Keep the offer tied to the current conversation or inspected station.
    let focus = selection.room.as_deref().or_else(|| {
        prompt
            .speaking
            .and_then(|id| figures.get(id).ok())
            .map(|figure| figure.room.as_str())
    });
    let mut changed_room = false;
    let offer_result = if seat.walks() && !walk.guiding() && walk.target(active.level).is_none() {
        let station_data: Vec<(f32, f32, String)> = stations
            .iter()
            .filter(|station| focus.is_none_or(|room| room == station.room))
            .filter_map(|station| {
                // Use the physical chair, never the middle of a desk or rack.
                let (dx, dz) = match station.kind {
                    "desk" => (0., crate::model::seating::CHAIR_Z),
                    "council" => (if position.x < station.x { -0.8 } else { 0.8 }, 0.92),
                    _ => return None,
                };
                Some((station.x + dx, station.z + dz, station.room.clone()))
            })
            .collect();
        let seatable = seatable_stations(&building.0, active.level, &station_data);
        crate::building::scene::seat_offer(position, &seatable)
    } else {
        // A passing chair should never cover the route or its Cancel button.
        None
    };
    // The offer's arguments are written here, from the floor's own facts, so the click cannot
    // claim a seat the model did not offer.
    if let Some((chair, room, role_name)) = &offer_result {
        changed_room = offer.room != *room || offer.role != *role_name;
        offer.home = position;
        offer.seat = *chair;
        offer.role = role_name.clone();
        offer.room = room.clone();
    }
    // Which control family the layer wears this frame — `None` for no control at all. The decision
    // is the model's; the shell only reads it.
    let wanted = seat_family(&seat, offer_result);

    // The label also changes when one take-seat offer replaces another.
    let current = layer.iter().next();
    let existing = current.map(|(entity, family, _)| (entity, *family));
    let action = if wanted == Some(SeatFamily::Take) && changed_room && existing.is_some() {
        SeatLayerAction::Rebuild(SeatFamily::Take)
    } else {
        seat_layer_action(existing.map(|(_, f)| f), wanted)
    };
    let tiny = style::tiny_viewport(&windows, &scale);
    let bottom = if tiny {
        // Just above the Map button: there is no minimap to clear at this size.
        66.
    } else if style::compact_viewport(&windows, &scale) {
        180.
    } else {
        205.
    };
    let offer_width = percent(if tiny { 84. } else { 40. });
    let family = match action {
        SeatLayerAction::Skip => {
            if let Some((entity, family, node)) = current
                && node.bottom != Val::Px(bottom)
            {
                let take = *family == SeatFamily::Take;
                commands
                    .entity(entity)
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.bottom = Val::Px(bottom);
                        if take {
                            n.max_width = offer_width;
                        }
                    });
            }
            return;
        }
        SeatLayerAction::Despawn => {
            if let Some((entity, _)) = existing {
                commands.entity(entity).despawn();
            }
            return;
        }
        SeatLayerAction::Spawn(family) => family,
        SeatLayerAction::Rebuild(family) => {
            if let Some((entity, _)) = existing {
                commands.entity(entity).despawn();
            }
            family
        }
    };

    let tokens = &theme.tokens;
    let parent = commands
        .spawn((
            SeatControls,
            family,
            GlobalZIndex(CONTROLS_Z),
            Node {
                width: Val::Px(205.),
                padding: UiRect::all(Val::Px(5.)),
                border_radius: BorderRadius::all(Val::Px(8.)),
                max_width: offer_width,
                ..controls_node(bottom)
            },
            BackgroundColor(style::color(tokens.panel)),
        ))
        .id();
    match family {
        SeatFamily::Seated => {
            commands.entity(parent).entry::<Node>().and_modify(|mut n| {
                n.width = px(292.);
                n.max_width = percent(86.);
                n.max_height = Val::Vh(48.);
                n.overflow = Overflow::scroll_y();
                n.padding = UiRect::all(px(10.));
            });
            commands.entity(parent).insert(ScrollArea);
            style::spawn_accent_rule(&mut commands, parent, tokens);
            let line = style::spawn_line(
                &mut commands,
                parent,
                tokens,
                TextRole::Subtitle,
                format!("You are seated as {}", seat.role),
            );
            commands
                .entity(line)
                .insert((UiKey::new(SEAT_ROLE_KEY), SeatRole));
            let identity = style::spawn_line(&mut commands, parent, tokens, TextRole::Hint, "");
            commands
                .entity(identity)
                .insert((UiKey::new("world.seat.identity"), SeatIdentity));
            for pair in [
                [("queue", "Work queue"), ("collaborate", "Messages")],
                [("requests", "Requests"), ("tools", "Tools")],
                [("view", "Monitor view"), ("stand", "Stand")],
            ] {
                let row = commands
                    .spawn(Node {
                        flex_shrink: 0.,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(4.),
                        ..style::row_node(tokens)
                    })
                    .id();
                commands.entity(parent).add_child(row);
                for (key, label) in pair {
                    let action = button::spawn_button(
                        &mut commands,
                        row,
                        tokens,
                        &ButtonSpec {
                            key: if key == "stand" {
                                SEAT_STAND_KEY.to_owned()
                            } else {
                                format!("world.seat.{key}")
                            },
                            label: label.into(),
                            kind: if key == "queue" {
                                ButtonKind::Primary
                            } else {
                                ButtonKind::Default
                            },
                        },
                    );
                    commands.entity(action).entry::<Node>().and_modify(|mut n| {
                        n.flex_basis = percent(44.);
                        n.flex_grow = 1.;
                        n.min_height = px(44.);
                    });
                    if key == "stand" {
                        commands.entity(action).insert(SeatStand);
                    }
                    commands.entity(action).observe(
                        move |_: On<Activate>,
                              mut commands: Commands,
                              theme: Res<Theme>,
                              mut stack: ResMut<ModalStack>,
                              mut seat: ResMut<crate::model::seating::PlayerSeat>,
                              offer: Res<crate::building::scene::SeatOffer>,
                              mut boom: ResMut<Boom>| {
                            if !seat.seated() || stack.top().is_some() || offer.room.is_empty() {
                                return;
                            }
                            match key {
                                "queue" => super::seat_queue::open(
                                    &mut commands,
                                    &theme,
                                    &mut stack,
                                    &offer.room,
                                    &seat.role,
                                ),
                                "collaborate" => super::seat_collab::open(
                                    &mut commands,
                                    &theme,
                                    &mut stack,
                                    &offer.room,
                                    &seat.role,
                                ),
                                "tools" => super::toolbox::open(
                                    &mut commands,
                                    &theme,
                                    &mut stack,
                                    &offer.room,
                                    &seat.role,
                                ),
                                "requests" => super::handoff::inbox(
                                    &mut commands,
                                    &theme,
                                    &mut stack,
                                    &offer.room,
                                ),
                                "view" => {
                                    boom.first_person = !boom.first_person;
                                }
                                _ => {
                                    seat.release();
                                }
                            }
                        },
                    );
                }
            }
        }
        SeatFamily::Take => {
            let role_name = offer.role.clone();
            let take = button::spawn_button(
                &mut commands,
                parent,
                tokens,
                &ButtonSpec {
                    key: SEAT_TAKE_KEY.to_owned(),
                    label: format!("Take the {role_name} seat"),
                    kind: ButtonKind::Primary,
                },
            );
            commands.entity(take).insert(SeatTake).observe(on_seat_take);
        }
    }
}

/// Claims the offered seat (#2147 G1970.P2.1). The offer is the sync system's, decided from the
/// floor: a click that arrives with no offer claims nothing rather than inventing a chair.
#[allow(clippy::too_many_arguments)]
fn on_seat_take(
    _: On<Activate>,
    mut seat: ResMut<crate::model::seating::PlayerSeat>,
    offer: Res<crate::building::scene::SeatOffer>,
    map: Res<CollisionMap>,
    stations: Query<&StationMarker>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    mut walk: ResMut<ClickWalk>,
) {
    if offer.room.is_empty() {
        return;
    }
    let Some(station) = stations.iter().find(|station| station.room == offer.room) else {
        return;
    };
    let at = Vec2::new(station.x, station.z);
    if seat.claim_at_station(offer.home, offer.seat, at, offer.role.clone(), &map) {
        return;
    }
    // In reach but round a wall or a colleague: walk there, then sit.
    let chair = Chair::choices(station.kind)
        .iter()
        .find(|chair| chair.position(at).distance(offer.seat) < 0.01);
    if let (Some(&chair), Some(level)) = (chair, building.0.level(active.level)) {
        let destination = SeatDestination {
            floor: active.level,
            room: station.room.clone(),
            station: at,
            chair,
        };
        walk.guide_to_seat(
            destination,
            &format!("{} chair", station.label),
            &level.code,
        );
    }
}

/// One chip per zone in the palette's order, each keyed `floor.zone.<slug>` and each carrying a
/// keyed state line that publishes whether it is the one that is on. The chips are the floor
/// view's zone filter's only surface: the toggle is a fact the spec reads, never a colour it has
/// to guess at (#2147 G1970.P2.2).
#[allow(clippy::too_many_arguments)]
pub(super) fn sync_zone_chips(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    filter: Res<crate::model::building::ZoneFilter>,
    chips: Query<(Entity, &ZoneChips)>,
    keyed: Query<(Entity, &UiKey, Option<&Text>)>,
    kinds: Query<&ButtonKind>,
    (windows, scale): (Query<&Window>, Res<UiScale>),
    mut roots: Query<&mut Node, With<super::clean_view::ZoneRoot>>,
) {
    // At a phone's largest text size the filters would cover the Map button.
    let display = if style::tiny_viewport(&windows, &scale) {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut roots {
        if node.display != display {
            node.display = display;
        }
    }
    let wanted = filter.chips(&building.0);
    let layer = chips.iter().next().map_or_else(
        || spawn_zone_controls(&mut commands, &theme.tokens),
        |(entity, _)| entity,
    );

    // What the floor shows for each wanted chip, read in the palette's order: `zone_reconcile`
    // indexes `present` by that same order, so the shell reads it chip by chip (#2387).
    let present: Vec<ChipPresent> = wanted
        .iter()
        .map(|chip| {
            let button_key = zone_chip_key(chip.id);
            let state_key = zone_chip_state_key(chip.id);
            // Presence is the chip's own key, exactly what the reconcile always tested; the kind
            // it wears reads Primary or Ghost, which is what the old `is_primary` test compared —
            // a chip button is never any other weight, so every non-Primary reads as Ghost.
            let kind = keyed
                .iter()
                .find(|(_, found, _)| found.0 == button_key)
                .map(|(entity, _, _)| match kinds.get(entity) {
                    Ok(ButtonKind::Primary) => ChipKind::Primary,
                    _ => ChipKind::Ghost,
                });
            let state = keyed
                .iter()
                .find(|(_, found, _)| found.0 == state_key)
                .and_then(|(_, _, text)| text.map(|found| found.0.clone()));
            ChipPresent { kind, state }
        })
        .collect();
    let plans = zone_reconcile(&wanted, &present);

    for (chip, plan) in wanted.iter().zip(plans.iter()) {
        // The button and the state line the floor already shows for this chip, each found by the
        // key the plan names.
        let shown_button = keyed
            .iter()
            .find(|(_, found, _)| found.0 == plan.button_key)
            .map(|(entity, _, _)| entity);
        let shown_line = keyed
            .iter()
            .find(|(_, found, _)| found.0 == plan.state_key)
            .map(|(entity, _, _)| entity);
        if plan.spawn_button {
            let spawned = button::spawn_button(
                &mut commands,
                layer,
                &theme.tokens,
                &ButtonSpec {
                    key: plan.button_key.clone(),
                    label: chip.label.to_owned(),
                    kind: match plan.spawn_kind {
                        ChipKind::Primary => ButtonKind::Primary,
                        ChipKind::Ghost => ButtonKind::Ghost,
                    },
                },
            );
            let zone = chip.id.to_owned();
            commands.entity(spawned).observe(
                move |_: On<Activate>,
                      mut filter: ResMut<crate::model::building::ZoneFilter>,
                      building: Res<BuildingData>| {
                    filter.toggle(&building.0, &zone);
                },
            );
        }
        // The button's kind must follow the filter: paint reads ButtonKind every frame, so the
        // insert IS the update — a chip that spawns Ghost and stays Ghost forever was the
        // stale-kind defect the #2147 validator found.
        if let Some((entity, kind)) = shown_button.zip(plan.reinsert_kind) {
            commands.entity(entity).insert(match kind {
                ChipKind::Primary => ButtonKind::Primary,
                ChipKind::Ghost => ButtonKind::Ghost,
            });
        }
        // The state line is the bridge-visible fact of the toggle, so it is kept in step with the
        // filter every frame rather than written once at spawn.
        match plan.state {
            ChipStatePlan::Skip => {}
            ChipStatePlan::ResetState => {
                if let Some(entity) = shown_line {
                    commands
                        .entity(entity)
                        .insert(Text::new(plan.state_value.to_owned()));
                }
            }
            ChipStatePlan::SpawnState => {
                let line = style::spawn_line(
                    &mut commands,
                    layer,
                    &theme.tokens,
                    TextRole::Hint,
                    plan.state_value.to_owned(),
                );
                commands.entity(line).insert((
                    UiKey::new(plan.state_key.clone()),
                    Node {
                        display: Display::None,
                        ..default()
                    },
                ));
            }
        }
    }
}

/// Keep the filter in reach of the player without covering the minimap or the world.
fn spawn_zone_controls(commands: &mut Commands, tokens: &crate::ui::tokens::Tokens) -> Entity {
    let root = commands
        .spawn((
            GlobalZIndex(CONTROLS_Z),
            super::clean_view::ZoneRoot,
            bevy::input_focus::tab_navigation::TabGroup::new(3),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                bottom: Val::Px(16.0),
                align_items: AlignItems::FlexEnd,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                max_width: Val::Percent(85.0),
                ..default()
            },
        ))
        .id();
    let (background, border) = style::panel_colours(tokens);
    let list = commands
        .spawn((
            ZoneChips,
            UiKey::new("world.zones"),
            Node {
                display: Display::None,
                width: Val::Px(260.0),
                max_width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(tokens.space[0]),
                ..style::panel_node(tokens, tokens.space[1])
            },
            background,
            border,
        ))
        .id();
    commands.entity(root).add_child(list);
    let toggle = button::spawn_button(
        commands,
        root,
        tokens,
        &ButtonSpec {
            key: "hud.zones".into(),
            label: "Zone filters".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(toggle).observe(
        move |_: On<Activate>, mut filters: Query<&mut Node, With<ZoneChips>>| {
            if let Ok(mut node) = filters.get_mut(list) {
                node.display = if node.display == Display::None {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        },
    );
    list
}
