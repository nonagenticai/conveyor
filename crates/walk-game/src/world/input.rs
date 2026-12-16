//! Keyboard and pointer input: movement with collision and sliding, the boom's orbit, the lift
//! keys and E to inspect.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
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

use super::travel::{LiftPhase, Travel, near_lift};
use super::{ActiveFloor, Avatar, Boom, BuildingData, PendingFloor, PhysicalArrival, Selection};

thread_local! {
    /// The `positions.list` read the seat map comes from, refreshed by [`refresh_seats`].
    ///
    /// A thread-local mirror of the inbox's poll pattern: the world systems below read it, and
    /// the async fetch has no Bevy resource to write into until it answers.
    static SEATS: RefCell<SeatCache> = RefCell::new(SeatCache::default());
    /// The thread of the colleague whose card is open: the seat, the last `messages.list`
    /// answer and the outcome line.
    static THREAD: RefCell<Option<ThreadState>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct SeatCache {
    /// The session the read belongs to; a change (sign-in/out) drops the read.
    session: Option<(String, String)>,
    /// `None` while the read is in flight or not started, then the answer.
    result: Read<BTreeMap<String, Position>>,
    loading: bool,
}

struct ThreadState {
    seat: Position,
    notes: Read<Vec<Note>>,
    status: Option<(String, bool)>,
}

type Read<T> = Option<Result<T, String>>;

/// Refreshes the room→seat map from `positions.list`, once per session. Fire-and-forget: while
/// the fetch is in flight the card reads "still loading", a failure reads "could not be read" —
/// neither ever claims a seat the record does not name.
pub(super) fn refresh_seats() {
    let session = runtime::session_key();
    let proceed = SEATS.with(|seats| {
        let mut cache = seats.borrow_mut();
        if cache.session != session {
            *cache = SeatCache {
                session: session.clone(),
                ..default()
            };
        }
        session.is_some()
            && runtime::granted("positions.list")
            && cache.result.is_none()
            && !cache.loading
    });
    if !proceed {
        return;
    }
    let session = session.unwrap();
    SEATS.with(|seats| seats.borrow_mut().loading = true);
    spawn_local(async move {
        let fetched: Result<Vec<Position>, String> = async {
            if runtime::session_key().as_ref() != Some(&session) {
                return Err("The active session changed.".into());
            }
            let body = runtime::invoke_action("positions.list", json!({}), None, None)
                .await
                .map_err(|problem| problem.line())?;
            serde_json::from_value(body)
                .map_err(|error| format!("Unreadable positions.list response: {error}"))
        }
        .await;
        if runtime::session_key().as_ref() != Some(&session) {
            return;
        }
        let map = fetched.map(|positions| {
            positions
                .into_iter()
                .filter_map(|position| Some((position.station()?.to_owned(), position)))
                .collect()
        });
        SEATS.with(|seats| {
            let mut cache = seats.borrow_mut();
            cache.loading = false;
            cache.result = Some(map);
        });
    });
}

/// What the record says about a room's seat — the card never guesses between these.
enum SeatView {
    Loading,
    Unreadable,
    Found(Position),
    Missing,
}

fn seat_view(room: &str) -> SeatView {
    SEATS.with(|seats| match &seats.borrow().result {
        None => SeatView::Loading,
        Some(Err(_)) => SeatView::Unreadable,
        Some(Ok(map)) => match map.get(room) {
            Some(position) => SeatView::Found(position.clone()),
            None => SeatView::Missing,
        },
    })
}

fn thread_status() -> Option<(String, bool)> {
    THREAD.with(|thread| {
        thread
            .borrow()
            .as_ref()
            .and_then(|state| state.status.clone())
    })
}

fn set_thread_status(status: Option<(String, bool)>) {
    THREAD.with(|thread| {
        if let Some(state) = thread.borrow_mut().as_mut() {
            state.status = status;
        }
    });
}

fn refresh_thread(session: (String, String), position_id: String) {
    spawn_local(async move {
        let read: Result<Vec<Note>, String> = async {
            if runtime::session_key().as_ref() != Some(&session) {
                return Err("The active session changed.".into());
            }
            let body = runtime::invoke_action(
                "messages.list",
                serde_json::json!({"to_position_id": position_id}),
                None,
                None,
            )
            .await
            .map_err(|problem| problem.line())?;
            let page: crate::model::inbox::Notes = serde_json::from_value(body)
                .map_err(|error| format!("Unreadable messages.list response: {error}"))?;
            Ok(page.messages)
        }
        .await;
        if runtime::session_key().as_ref() != Some(&session) {
            return;
        }
        THREAD.with(|thread| {
            if let Some(state) = thread.borrow_mut().as_mut() {
                state.notes = Some(read);
            }
        });
    });
}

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
    let held = |key| keys.pressed(key) || fingers.walking(key);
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
    input.intent = intent;
    input.running = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    input.manual = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]
        .into_iter()
        .any(held)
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
) {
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
#[allow(clippy::too_many_arguments)]
pub(super) fn orbit(
    fingers: Res<super::touch::Fingers>,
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
    let mut delta = fingers.delta;
    if buttons.pressed(MouseButton::Left) {
        delta += motion.delta;
    }
    if delta != Vec2::ZERO {
        boom.yaw -= delta.x * 0.005;
        boom.pitch = (boom.pitch + delta.y * 0.004).clamp(0.05, 0.85);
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
    commands: Commands<'w, 's>,
    theme: Res<'w, Theme>,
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
    mut inspect: ResMut<InspectRequests>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
    mut andon: ResMut<crate::shell::andon::AndonPanelState>,
    walk: Res<ClickWalk>,
) {
    refresh_seats();
    sync_thread(&thread.stack, &mut thread.forms, &mut thread.lines);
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
            // The card names the seat the record holds; while the read is in flight the line
            // changes, so it is recomputed each frame until it settles.
            let card = colleague_card(person);
            if prompt.dialogue != card {
                prompt.dialogue = card;
            }
            prompt.set_hint("E  Open their workstation    Q  Ask a question    Esc  Leave");
            if keys.just_pressed(KeyCode::KeyQ) {
                open_thread(
                    &mut thread.commands,
                    &thread.theme,
                    &mut thread.stack,
                    &mut thread.forms,
                    person,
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

/// The colleague's card: name · role, the task, and the seat the record holds for the room.
/// `positions.list` (keyed by `meta.station`) is the only source — when it names no seat the
/// card says so; a join is never invented.
fn colleague_card(person: &FigureMarker) -> String {
    let seat_line = match seat_view(&person.room) {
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
        self.set_hint("E  Open their workstation    Q  Ask a question    Esc  Leave");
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
    person: &FigureMarker,
) {
    if stack.is_open(COLLEAGUE_MODAL) {
        return;
    }
    // No thread without a seat: the modal says what the record does — a join is never
    // invented, and a read still in flight is not claimed as an absent seat.
    let view = seat_view(&person.room);
    let seat = match view {
        SeatView::Found(seat) => seat,
        SeatView::Missing | SeatView::Loading | SeatView::Unreadable => {
            let line = match view {
                SeatView::Missing => "No seat on record for this room",
                SeatView::Loading => "The seat record is still loading - try again",
                SeatView::Unreadable => "The seat record could not be read",
                SeatView::Found(_) => "",
            };
            let dialog = modal::open_modal(
                commands,
                &theme.tokens,
                stack,
                ModalSpec {
                    key: COLLEAGUE_MODAL,
                    title: format!("Thread · {}", person.name),
                    width: 480.0,
                },
            );
            let entity = style::spawn_line(commands, dialog, &theme.tokens, TextRole::Body, line);
            commands.entity(entity).insert(UiKey::new(THREAD_KEY));
            return;
        }
    };
    if let Some(session) = runtime::session_key() {
        refresh_thread(session.clone(), seat.id.clone());
    }
    THREAD.with(|thread| {
        *thread.borrow_mut() = Some(ThreadState {
            seat: seat.clone(),
            notes: None,
            status: None,
        });
    });
    let dialog = modal::open_modal(
        commands,
        &theme.tokens,
        stack,
        ModalSpec {
            key: COLLEAGUE_MODAL,
            title: format!("Thread · {} · {}", person.name, seat.title),
            width: 560.0,
        },
    );
    style::spawn_line(
        commands,
        dialog,
        &theme.tokens,
        TextRole::Hint,
        ascii("The thread is the message history of this seat."),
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
                    hint: "Posted into the thread as an ask.".into(),
                    required: true,
                    kind: FieldKind::LongText,
                }],
                submit: "Ask".into(),
                notify: false,
                initial: BTreeMap::new(),
            },
        );
    } else {
        style::spawn_line(
            commands,
            dialog,
            &theme.tokens,
            TextRole::Hint,
            "This tenant role cannot post messages.",
        );
    }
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
    stack: &ModalStack,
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
    let outcome = status.map_or(String::new(), |(line, _)| line);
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
    let Some(seat) = THREAD.with(|thread| thread.borrow().as_ref().map(|state| state.seat.clone()))
    else {
        return;
    };
    let text = object.get("body").and_then(Value::as_str).unwrap_or("");
    match seat.message("ask", text) {
        Ok(body) if runtime::granted("messages.post") => {
            set_thread_status(None);
            spawn_local(async move {
                if runtime::session_key().as_ref() != Some(&session) {
                    return;
                }
                match runtime::invoke_action("messages.post", body, None, None).await {
                    Ok(_) => set_thread_status(Some(("Question posted.".into(), true))),
                    Err(problem) => set_thread_status(Some((problem.line(), false))),
                }
                if thread_status().is_some_and(|(_, ok)| ok) {
                    refresh_thread(session.clone(), seat.id.clone());
                }
            });
        }
        Ok(_) => set_thread_status(Some((
            "This tenant role does not grant access.".into(),
            false,
        ))),
        Err(error) => set_thread_status(Some((error.into(), false))),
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
    SEAT_ROLE_KEY, SEAT_STAND_KEY, SEAT_TAKE_KEY, SeatFamily, SeatLayerAction, seat_family,
    seat_layer_action, seatable_stations,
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
    mut offer: ResMut<crate::building::scene::SeatOffer>,
    avatar: Query<&Transform, With<Avatar>>,
    stations: Query<&StationMarker>,
    layer: Query<(Entity, &SeatFamily), With<SeatControls>>,
) {
    let Ok(transform) = avatar.single() else {
        return;
    };
    let position = transform.translation.xz();

    // The offer is the floor's decision, made by the natively tested model: the seatable stations
    // on this floor, the nearest within reach. The shell extracts the station bodies from the ECS
    // into plain data and hands them to the model — it decides, the shell only offers.
    let offer_result = if seat.walks() {
        let station_data: Vec<(f32, f32, String)> = stations
            .iter()
            .map(|station| (station.x, station.z, station.room.clone()))
            .collect();
        let seatable = seatable_stations(&building.0, active.level, &station_data);
        crate::building::scene::seat_offer(position, &seatable)
    } else {
        // Still walking to the chair: no offer, and the keys are held.
        None
    };
    // The offer's arguments are written here, from the floor's own facts, so the click cannot
    // claim a seat the model did not offer.
    if let Some((chair, room, role_name)) = &offer_result {
        offer.home = position;
        offer.seat = *chair;
        offer.role = role_name.clone();
        offer.room = room.clone();
    }
    // Which control family the layer wears this frame — `None` for no control at all. The decision
    // is the model's; the shell only reads it.
    let wanted = seat_family(&seat, offer_result);

    // Rebuild only when the family changes: an already-correct layer is left alone, so a control
    // does not flicker while the player stands still.
    let existing = layer
        .iter()
        .next()
        .map(|(entity, family)| (entity, *family));
    let action = seat_layer_action(existing.map(|(_, f)| f), wanted);
    let family = match action {
        SeatLayerAction::Skip => return,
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
            controls_node(192.0),
        ))
        .id();
    match family {
        SeatFamily::Seated => {
            let stand = button::spawn_button(
                &mut commands,
                parent,
                tokens,
                &ButtonSpec {
                    key: SEAT_STAND_KEY.to_owned(),
                    label: "Stand".to_owned(),
                    kind: ButtonKind::Default,
                },
            );
            commands.entity(stand).insert(SeatStand).observe(
                |_: On<Activate>, mut seat: ResMut<crate::model::seating::PlayerSeat>| {
                    seat.release();
                },
            );
            let line = style::spawn_line(
                &mut commands,
                parent,
                tokens,
                TextRole::Body,
                format!("You are seated as {}", seat.role),
            );
            commands
                .entity(line)
                .insert((UiKey::new(SEAT_ROLE_KEY), SeatRole));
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
fn on_seat_take(
    _: On<Activate>,
    mut seat: ResMut<crate::model::seating::PlayerSeat>,
    offer: Res<crate::building::scene::SeatOffer>,
) {
    if offer.room.is_empty() {
        return;
    }
    seat.claim(offer.home, offer.seat, offer.role.clone());
}

/// One chip per zone in the palette's order, each keyed `floor.zone.<slug>` and each carrying a
/// keyed state line that publishes whether it is the one that is on. The chips are the floor
/// view's zone filter's only surface: the toggle is a fact the spec reads, never a colour it has
/// to guess at (#2147 G1970.P2.2).
pub(super) fn sync_zone_chips(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    filter: Res<crate::model::building::ZoneFilter>,
    chips: Query<(Entity, &ZoneChips)>,
    keyed: Query<(Entity, &UiKey, Option<&Text>)>,
    kinds: Query<&ButtonKind>,
) {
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
