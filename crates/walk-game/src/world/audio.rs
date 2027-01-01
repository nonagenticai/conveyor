//! Hears the world: samples the scene into `model::soundscape` and sends what changed to the
//! synthesiser the host page installed (`window.__audio`, `web/audio.js`).
//!
//! The browser owns the sound itself. Nothing here waits for it, and a page without the module
//! plays the same game in silence.

use bevy::picking::events::PointerOver;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button as WidgetButton};
use wasm_bindgen::{JsCast, JsValue};

use crate::model::layout::{ZoneBand, map_floor};
use crate::model::lift::LiftPhase;
use crate::model::locomotion::Gait;
use crate::model::mission::{Card, Mission, Step};
use crate::model::round::Round;
use crate::model::soundscape::{
    Car, Channel, Footfalls, LAYERS, LiftCue, Listener, SOUND_KEY, SoundSettings, Surface, Voice,
    lift_cue, lift_reach, mix,
};
use crate::model::traversal::{Shaft, floor_base};
use crate::platform::runtime;
use crate::ui::render::KeyboardCapture;
use crate::ui::render::widgets::modal::ModalStack;
use crate::ui::render::widgets::toast::{ToastKind, Toasts};

use super::lighting::Lighting;
use super::{ActiveFloor, Avatar, BuildingData, Selection, character, handoff, input, travel};

/// Seconds between updates of the continuous layers; the synthesiser glides between them.
const INTERVAL: f32 = 0.1;

/// The interface sounds. Any system may queue one; they play at the end of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cue {
    Hover,
    Confirm,
    Back,
    /// A completed objective.
    Success,
}

/// The frame's queued interface sounds.
#[derive(Resource, Default)]
pub(crate) struct Cues(Vec<Cue>);

impl Cues {
    pub(crate) fn play(&mut self, cue: Cue) {
        if !self.0.contains(&cue) {
            self.0.push(cue);
        }
    }
}

pub(super) struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SoundSettings::parse(&runtime::storage_get(SOUND_KEY)))
            .init_resource::<Cues>()
            .add_observer(|_: On<Activate>, mut cues: ResMut<Cues>| cues.play(Cue::Confirm))
            .add_systems(
                Update,
                (
                    // `drive_avatar` takes the frame's distance, so read it just before.
                    footsteps
                        .after(handoff::review::depart)
                        .before(character::drive_avatar),
                    mute_key,
                    objectives,
                ),
            )
            .add_systems(Last, (settings, ambience, lifts, interface));
    }
}

fn call(name: &str, args: &[JsValue]) {
    let global = js_sys::global();
    let Ok(module) = js_sys::Reflect::get(&global, &JsValue::from_str("__audio")) else {
        return;
    };
    let Ok(value) = js_sys::Reflect::get(&module, &JsValue::from_str(name)) else {
        return;
    };
    if let Some(function) = value.dyn_ref::<js_sys::Function>() {
        // A synthesiser fault costs one sound, never the frame.
        let _ = function.apply(&JsValue::NULL, &args.iter().collect::<js_sys::Array>());
    }
}

fn cue(name: &str, gain: f32, pan: f32) {
    call("cue", &[name.into(), gain.into(), pan.into()]);
}

/// Sends and stores the viewer's levels at boot and whenever they change.
fn settings(sound: Res<SoundSettings>, mut stored: Local<Option<SoundSettings>>) {
    if *stored == Some(*sound) {
        return;
    }
    let [master, effects, ambience, music] = Channel::ALL.map(|channel| sound.gain(channel).into());
    call(
        "levels",
        &[master, effects, ambience, music, sound.muted.into()],
    );
    if stored.is_some() {
        runtime::storage_set(SOUND_KEY, &sound.encode());
    }
    *stored = Some(*sound);
}

/// `U` mutes and restores the sound, inside a dialog too, but never while typing.
fn mute_key(
    keys: Res<ButtonInput<KeyCode>>,
    capture: Res<KeyboardCapture>,
    mut sound: ResMut<SoundSettings>,
    mut toasts: ResMut<Toasts>,
) {
    let command = keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    if keys.just_pressed(KeyCode::KeyU) && !capture.typing && !command {
        sound.muted = !sound.muted;
        let text = if sound.muted { "Sound off" } else { "Sound on" };
        toasts.push(ToastKind::Info, text);
    }
}

/// Advances a second copy of the avatar's gait from the same inputs as its rig, so each step
/// sounds on the frame the posed heel lands.
#[allow(clippy::too_many_arguments)]
fn footsteps(
    time: Res<Time>,
    motion: Res<input::Motion>,
    seat: Res<crate::building::scene::PlayerSeatDrop>,
    travel: Res<travel::Travel>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    avatar: Query<&Transform, With<Avatar>>,
    rigs: Query<Entity, Added<character::ActorAnimation>>,
    (parents, avatars): (Query<&ChildOf>, Query<(), With<Avatar>>),
    (mut gait, mut feet): (Local<Gait>, Local<Footfalls>),
    mut finish: Local<Option<(u32, Vec<ZoneBand>)>>,
) {
    // The rig's cycle starts when its model attaches. Restart with it to stay in step.
    if rigs
        .iter()
        .any(|rig| parents.iter_ancestors(rig).any(|e| avatars.contains(e)))
    {
        *gait = default();
        *feet = default();
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
    let dt = time.delta_secs();
    let shuffle = seat.stride.length();
    let speed = if shuffle > 0. {
        shuffle / dt.max(0.001)
    } else {
        motion.ground.speed
    };
    let stairs = travel.stairs.is_some();
    gait.advance(speed, motion.distance + shuffle, dt.min(0.1), stairs);
    let Some(fall) = feet.step(&gait, stairs, speed) else {
        return;
    };
    if travel.lifts.locks_movement() {
        return;
    }
    if finish
        .as_ref()
        .is_none_or(|(level, _)| *level != active.level)
    {
        let layout = map_floor(&building.0.rooms_on(active.level));
        *finish = Some((active.level, layout.bands));
    }
    let bands = finish.as_ref().map_or(&[][..], |(_, bands)| bands);
    let at = avatar.translation;
    let surface = Surface::under(at.x, at.z, stairs, bands);
    call(
        "step",
        &[
            surface.name().into(),
            fall.gain.into(),
            fall.effort.into(),
            fall.pan.into(),
        ],
    );
}

fn listener(avatar: &Transform, camera: &GlobalTransform) -> Listener {
    let forward = camera.forward();
    Listener {
        x: avatar.translation.x,
        z: avatar.translation.z,
        // B3 stands on the street.
        height: avatar.translation.y - floor_base(crate::model::building::LEVELS - 1),
        yaw: (-forward.x).atan2(-forward.z),
    }
}

/// The beds, the traffic, the rain and the lift motor.
fn ambience(
    time: Res<Time>,
    lighting: Res<Lighting>,
    travel: Res<travel::Travel>,
    avatar: Query<&Transform, With<Avatar>>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    mut elapsed: Local<Option<f32>>,
    (mut offsets, mut sent): (Local<Option<[f32; 2]>>, Local<[Voice; LAYERS.len()]>),
) {
    let since = elapsed.get_or_insert(INTERVAL);
    *since += time.delta_secs();
    if *since < INTERVAL {
        return;
    }
    let (Ok(avatar), Ok(camera)) = (avatar.single(), camera.single()) else {
        return;
    };
    let cars = [Shaft::Main, Shaft::Kata].map(|shaft| travel.lifts.get(shaft));
    // The first sample has no earlier offset to measure a car's speed from.
    let first = offsets.is_none();
    let previous = offsets.get_or_insert([0.; 2]);
    let cars: [Car; 2] = std::array::from_fn(|i| {
        let before = std::mem::replace(&mut previous[i], cars[i].car_offset);
        Car {
            shaft: cars[i].shaft,
            phase: cars[i].phase,
            speed: if first {
                0.
            } else {
                (cars[i].car_offset - before).abs() / since.max(0.001)
            },
        }
    });
    *since = 0.;
    let voices = mix(
        listener(avatar, camera),
        lighting.rain.blend(),
        lighting.night.blend(),
        time.elapsed_secs(),
        &cars,
    );
    for ((name, voice), sent) in LAYERS.iter().zip(voices).zip(sent.iter_mut()) {
        if voice.differs(sent) {
            call(
                "layerLevel",
                &[
                    (*name).into(),
                    voice.gain.into(),
                    voice.pan.into(),
                    voice.tone.into(),
                ],
            );
            *sent = voice;
        }
    }
}

fn lifts(
    travel: Res<travel::Travel>,
    avatar: Query<&Transform, With<Avatar>>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    mut last: Local<[LiftPhase; 2]>,
) {
    for (shaft, last) in [Shaft::Main, Shaft::Kata].into_iter().zip(last.iter_mut()) {
        let phase = travel.lifts.get(shaft).phase;
        let Some(heard) = lift_cue(std::mem::replace(last, phase), phase) else {
            continue;
        };
        let (Ok(avatar), Ok(camera)) = (avatar.single(), camera.single()) else {
            continue;
        };
        let ear = listener(avatar, camera);
        let gain = lift_reach(ear, shaft);
        let pan = ear.pan(shaft.x(), shaft.door());
        if heard == LiftCue::Arrival {
            cue("chime", gain, pan);
        }
        cue("doors", gain, pan);
    }
}

/// A mission step reached, or every stop of a planned round met.
fn objectives(
    mission: Res<Mission>,
    round: Res<Round>,
    mut step: Local<Option<usize>>,
    mut met: Local<Option<usize>>,
    mut cues: ResMut<Cues>,
) {
    let reached = match mission.card() {
        Card::Objective { step, .. } => Some(step.number()),
        Card::Banner | Card::Replay => Some(Step::COUNT + 1),
        Card::Resume => None,
    };
    // Starting over goes back to the first step, which is not a completion.
    if let Some(reached) = reached
        && step.replace(reached).is_some_and(|before| reached > before)
    {
        cues.play(Cue::Success);
    }
    if round.is_changed() {
        // Nor is a round restored at boot.
        let before = met.replace(round.met);
        if before.is_some_and(|before| round.met > before) && round.pending.is_empty() {
            cues.play(Cue::Success);
        }
    }
}

/// Hover, confirm and back. Closing any layer is "back", whichever key or button did it.
#[allow(clippy::too_many_arguments)]
fn interface(
    mut over: MessageReader<PointerOver>,
    buttons: Query<(), With<WidgetButton>>,
    parents: Query<&ChildOf>,
    stack: Res<ModalStack>,
    selection: Res<Selection>,
    mut cues: ResMut<Cues>,
    mut hovered: Local<Option<Entity>>,
    mut depth: Local<Option<usize>>,
) {
    for event in over.read() {
        let button = std::iter::once(event.entity)
            .chain(parents.iter_ancestors(event.entity))
            .find(|entity| buttons.contains(*entity));
        if button.is_some() && button != *hovered {
            cues.play(Cue::Hover);
        }
        *hovered = button;
    }
    let open = stack.open.len()
        + usize::from(crate::destinations::state::is_open())
        + usize::from(selection.room.is_some());
    // The first frame records what is already open: a deep link that restores a screen is
    // not a click, so it plays no confirm cue.
    let before = *depth;
    *depth = Some(open);
    if let Some(before) = before {
        if open < before {
            cues.0.retain(|cue| *cue != Cue::Confirm);
            cues.play(Cue::Back);
        } else if open > before {
            cues.play(Cue::Confirm);
        }
    }
    if cues.0.is_empty() {
        return;
    }
    for queued in cues.0.drain(..) {
        let name = match queued {
            Cue::Hover => "hover",
            Cue::Confirm => "confirm",
            Cue::Back => "back",
            Cue::Success => "success",
        };
        cue(name, 1., 0.);
    }
}
