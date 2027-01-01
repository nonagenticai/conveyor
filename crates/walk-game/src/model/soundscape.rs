//! What the building sounds like: the mix, the footfalls and the viewer's sound settings.
//!
//! Every level is decided here from plain numbers (position, floor height, weather, speed) and
//! only then handed to the browser's synthesiser in `web/audio.js`, which owns the timbre and
//! the ramps. Gains are 0..1 inside their layer, pans -1 (left) to 1 (right).

use bevy_ecs::resource::Resource;
use serde::{Deserialize, Serialize};

use super::boulevard::{LANES, SPACING, position};
use super::layout::{GLASS_Z, ZoneBand};
use super::lift::LiftPhase;
use super::locomotion::{Gait, JOG_SPEED, WALK_SPEED};
use super::traversal::Shaft;

/// The localStorage key for the saved sound levels.
pub const SOUND_KEY: &str = "conveyor.walk.sound.v1";

/// One press of a level button, in percent.
pub const LEVEL_STEP: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Master,
    Effects,
    Ambience,
    Music,
}

impl Channel {
    pub const ALL: [Self; 4] = [Self::Master, Self::Effects, Self::Ambience, Self::Music];

    pub fn key(self) -> &'static str {
        match self {
            Self::Master => "master",
            Self::Effects => "effects",
            Self::Ambience => "ambience",
            Self::Music => "music",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Master => "Master",
            Self::Effects => "Effects",
            Self::Ambience => "Ambience",
            Self::Music => "Music",
        }
    }
}

/// The viewer's levels in percent. The music starts at zero: it is opt-in.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundSettings {
    pub master: u8,
    pub effects: u8,
    pub ambience: u8,
    pub music: u8,
    pub muted: bool,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            master: 80,
            effects: 80,
            ambience: 70,
            music: 0,
            muted: false,
        }
    }
}

impl SoundSettings {
    /// Parses a stored value. Anything unreadable is the default, and a level is at most full.
    pub fn parse(raw: &str) -> Self {
        let mut settings: Self = serde_json::from_str(raw.trim()).unwrap_or_default();
        for channel in Channel::ALL {
            let level = settings.level_mut(channel);
            *level = (*level).min(100);
        }
        settings
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn level(&self, channel: Channel) -> u8 {
        match channel {
            Channel::Master => self.master,
            Channel::Effects => self.effects,
            Channel::Ambience => self.ambience,
            Channel::Music => self.music,
        }
    }

    fn level_mut(&mut self, channel: Channel) -> &mut u8 {
        match channel {
            Channel::Master => &mut self.master,
            Channel::Effects => &mut self.effects,
            Channel::Ambience => &mut self.ambience,
            Channel::Music => &mut self.music,
        }
    }

    pub fn nudge(&mut self, channel: Channel, up: bool) {
        let level = self.level_mut(channel);
        *level = if up {
            level.saturating_add(LEVEL_STEP).min(100)
        } else {
            level.saturating_sub(LEVEL_STEP)
        };
    }

    /// The channel's linear gain. Squaring makes equal steps sound roughly equal.
    pub fn gain(&self, channel: Channel) -> f32 {
        (f32::from(self.level(channel)) / 100.).powi(2)
    }

    /// The level as the settings panel prints it.
    pub fn describe(&self, channel: Channel) -> String {
        match self.level(channel) {
            0 => format!("{}  Off", channel.label()),
            level => format!("{}  {level}%", channel.label()),
        }
    }
}

/// The ear: the avatar's floor position and height over the street, facing with the camera.
#[derive(Clone, Copy, Debug, Default)]
pub struct Listener {
    pub x: f32,
    pub z: f32,
    pub height: f32,
    pub yaw: f32,
}

impl Listener {
    /// Where a source at `(x, z)` sits between the speakers. A source underfoot is central.
    pub fn pan(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.x, z - self.z);
        // At yaw zero the camera looks along -Z with +X on its right.
        let side = dx * self.yaw.cos() - dz * self.yaw.sin();
        (0.85 * side / dx.hypot(dz).max(1.5)).clamp(-1., 1.)
    }

    /// 0 at the rear wall, 1 beside the glazing.
    fn at_glass(&self) -> f32 {
        ramp(GLASS_Z - self.z, 14., 1.5)
    }

    /// The glazing is a wide source. Pan it by facing alone and keep it broad.
    fn glass_pan(&self) -> f32 {
        -self.yaw.sin() * (0.25 + 0.3 * self.at_glass())
    }
}

/// A lift car as the ear hears it. `speed` is the cabin's vertical speed in metres per second.
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub shaft: Shaft,
    pub phase: LiftPhase,
    pub speed: f32,
}

/// One continuous layer. `tone` opens the layer's filter or raises its pitch, 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Voice {
    pub gain: f32,
    pub pan: f32,
    pub tone: f32,
}

impl Voice {
    /// Whether the difference from what was last sent can be heard. Silence is always sent.
    pub fn differs(&self, sent: &Self) -> bool {
        (self.gain - sent.gain).abs() > 0.008
            || (self.pan - sent.pan).abs() > 0.03
            || (self.tone - sent.tone).abs() > 0.03
            || (self.gain == 0.) != (sent.gain == 0.)
    }
}

/// The continuous layers by the names `web/audio.js` builds them under, in [`mix`] order.
pub const LAYERS: [&str; 6] = ["room", "city", "lane-near", "lane-far", "rain", "lift"];

/// The levels of every continuous layer for this instant.
pub fn mix(
    ear: Listener,
    rain: f32,
    night: f32,
    seconds: f32,
    cars: &[Car],
) -> [Voice; LAYERS.len()] {
    let glass = ear.at_glass();
    // The street is loud on B3 and recedes with every storey above it.
    let street = 1. / (1. + ear.height.max(0.) / 7.);
    let room = Voice {
        gain: 1. - 0.35 * glass,
        pan: 0.,
        tone: (ear.height / 30.).clamp(0., 1.),
    };
    let city = Voice {
        gain: (0.3 + 0.7 * glass)
            * (0.35 + 0.65 * street)
            * (1. - 0.18 * rain)
            * (1. - 0.2 * night),
        pan: ear.glass_pan(),
        tone: 0.2 + 0.8 * glass,
    };
    let [near, far] = [0, 1].map(|lane| traffic(ear, lane, rain, seconds));
    let patter = Voice {
        gain: rain.clamp(0., 1.) * (0.22 + 0.78 * glass),
        pan: ear.glass_pan(),
        tone: 0.25 + 0.75 * glass,
    };
    let lift = cars
        .iter()
        .map(|car| motor(ear, car))
        .max_by(|a, b| a.gain.total_cmp(&b.gain))
        .unwrap_or_default();
    [room, city, near, far, patter, lift]
}

/// One lane's passing cars. The energies add; the pan follows whichever car dominates, blended
/// so that it never jumps when the next car takes over.
fn traffic(ear: Listener, lane: usize, rain: f32, seconds: f32) -> Voice {
    let z = LANES[lane];
    let (mut energy, mut weight, mut pan) = (0_f32, 0_f32, 0_f32);
    for offset in SPACING {
        let x = position(lane, offset, seconds);
        let reach = (x - ear.x).powi(2) + (z - ear.z).powi(2) + ear.height.powi(2);
        let level = 1. / (1. + reach / 30.);
        energy += level * level;
        // Weight by energy squared: a car driving off must not drag the next one's pan.
        weight += level.powi(4);
        pan += level.powi(4) * ear.pan(x, z);
    }
    Voice {
        gain: (energy.sqrt() * (0.35 + 0.65 * ear.at_glass())).min(1.),
        pan: pan / weight.max(f32::MIN_POSITIVE),
        // Tyres hiss on a wet road.
        tone: 0.25 + 0.75 * rain,
    }
}

fn motor(ear: Listener, car: &Car) -> Voice {
    match car.phase {
        LiftPhase::Riding => Voice {
            gain: 0.45 + 0.55 * (car.speed / 6.).clamp(0., 1.),
            pan: 0.,
            tone: (car.speed / 9.).clamp(0., 1.),
        },
        LiftPhase::Calling => Voice {
            gain: 0.5 * lift_reach(ear, car.shaft),
            pan: ear.pan(car.shaft.x(), car.shaft.door()),
            tone: 0.35,
        },
        _ => Voice::default(),
    }
}

/// How well the doors of `shaft` are heard from here, 0..1.
pub fn lift_reach(ear: Listener, shaft: Shaft) -> f32 {
    let distance = (shaft.x() - ear.x).hypot(shaft.door() - ear.z);
    1. / (1. + (distance / 6.).powi(2))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiftCue {
    /// The car stops: the chime, then its doors.
    Arrival,
    /// The leaves move without a new arrival.
    Doors,
}

/// The one-shot between two observed phases. A slow frame may skip the opening itself.
pub fn lift_cue(before: LiftPhase, now: LiftPhase) -> Option<LiftCue> {
    use LiftPhase::{Calling, Closing, Open, Opening, Riding};
    match (before, now) {
        (Calling | Riding, Opening | Open) => Some(LiftCue::Arrival),
        (Closing, Opening | Open) | (Open | Opening, Closing | Riding) => Some(LiftCue::Doors),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Terrazzo,
    Carpet,
    Stairs,
}

impl Surface {
    pub fn name(self) -> &'static str {
        match self {
            Self::Terrazzo => "terrazzo",
            Self::Carpet => "carpet",
            Self::Stairs => "stairs",
        }
    }

    /// The finish under a point: the zone bands are carpeted, the rest of the slab is stone.
    pub fn under(x: f32, z: f32, on_stairs: bool, bands: &[ZoneBand]) -> Self {
        if on_stairs {
            Self::Stairs
        } else if bands.iter().any(|band| {
            (band.x..=band.x + band.w).contains(&x) && (band.z..=band.z + band.d).contains(&z)
        }) {
            Self::Carpet
        } else {
            Self::Terrazzo
        }
    }
}

/// One shoe meeting the floor. `effort` runs from a stroll (0) to a jog (1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footfall {
    pub gain: f32,
    pub effort: f32,
    pub pan: f32,
}

/// Finds heel strikes in the gait that `locomotion::feet` poses the legs from.
#[derive(Debug, Default)]
pub struct Footfalls {
    /// Phase of the last frame and each foot's progress towards its next landing (1 lands).
    last: Option<(f32, f32, [f32; 2])>,
}

impl Footfalls {
    /// Call once per frame after `Gait::advance`. `speed` is the measured ground speed.
    pub fn step(&mut self, gait: &Gait, on_stairs: bool, speed: f32) -> Option<Footfall> {
        let jog = if on_stairs { 0. } else { gait.weights[3] };
        // The swing ends, and the heel lands, this far into the foot's own cycle.
        let landing = 1. - (0.275 - 0.125 * jog);
        let Some((phase, landed, mut progress)) = self.last else {
            let cycle = (gait.phase - 7. / 52.) * 2.;
            let progress = [0., 0.5].map(|foot| (cycle + foot + 0.5 - landing).rem_euclid(1.));
            self.last = Some((gait.phase, landing, progress));
            return None;
        };
        // A clip is two strides, and the landing point itself moves as a walk becomes a jog.
        let travelled = (gait.phase - phase).rem_euclid(1.) * 2. - (landing - landed);
        // In a slow frame both feet can land at once: keep the one that landed first (the
        // smallest overshoot) rather than whichever the loop saw last.
        let mut fall: Option<(usize, f32)> = None;
        for (foot, at) in progress.iter_mut().enumerate() {
            *at += travelled;
            if *at >= 1. {
                let overshoot = *at - 1.;
                *at = at.fract();
                if fall.is_none_or(|(_, earliest)| overshoot < earliest) {
                    fall = Some((foot, overshoot));
                }
            }
        }
        self.last = Some((gait.phase, landing, progress));
        let moving = 1. - gait.weights[0];
        let (foot, _) = fall.filter(|_| moving > 0.1)?;
        let effort = ramp(speed, WALK_SPEED, JOG_SPEED);
        Some(Footfall {
            gain: moving.min(1.) * (0.35 + 0.3 * ramp(speed, 0.3, WALK_SPEED) + 0.35 * effort),
            effort,
            pan: if foot == 0 { -0.08 } else { 0.08 },
        })
    }
}

/// Smoothstep from `start` to `end`, which may run downwards.
fn ramp(value: f32, start: f32, end: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::traversal::floor_base;
    use std::f32::consts::{FRAC_PI_2, PI};

    const ROOM: usize = 0;
    const CITY: usize = 1;
    const NEAR: usize = 2;
    const RAIN: usize = 4;
    const LIFT: usize = 5;

    fn ear(z: f32, level: u32) -> Listener {
        Listener {
            z,
            height: floor_base(level),
            ..Default::default()
        }
    }

    #[test]
    fn settings_round_trip_and_reject_damage() {
        let mut settings = SoundSettings::default();
        assert_eq!(settings.gain(Channel::Music), 0.);
        settings.nudge(Channel::Music, true);
        settings.muted = true;
        assert_eq!(SoundSettings::parse(&settings.encode()), settings);
        for raw in ["", "nope", "7", r#"{"master":-4}"#, r#"{"master":999}"#] {
            assert_eq!(SoundSettings::parse(raw), SoundSettings::default(), "{raw}");
        }
        let partial = SoundSettings::parse(r#"{"master":130,"muted":true}"#);
        assert_eq!(
            (partial.master, partial.effects, partial.muted),
            (100, 80, true)
        );
    }

    #[test]
    fn levels_stop_at_both_ends() {
        let mut settings = SoundSettings::default();
        for channel in Channel::ALL {
            for _ in 0..12 {
                settings.nudge(channel, true);
            }
            assert_eq!(settings.gain(channel), 1.);
            for _ in 0..12 {
                settings.nudge(channel, false);
            }
            assert_eq!(settings.gain(channel), 0.);
            assert!(settings.describe(channel).ends_with("Off"));
        }
    }

    #[test]
    fn the_street_grows_towards_the_glass_and_down_the_building() {
        let level = |z, floor| mix(ear(z, floor), 0., 0., 3., &[]);
        assert!(level(11., 5)[CITY].gain > 2. * level(-6., 5)[CITY].gain);
        assert!(level(11., 8)[CITY].gain > level(11., 0)[CITY].gain);
        assert!(level(11., 8)[NEAR].gain > 3. * level(11., 0)[NEAR].gain);
        assert!(level(11., 5)[ROOM].gain < level(-6., 5)[ROOM].gain);
    }

    #[test]
    fn a_passing_car_swells_and_crosses_the_ears_without_jumping() {
        // The near lane drives towards +X, on the left when facing the street.
        let ear = Listener {
            yaw: PI,
            ..ear(11., 8)
        };
        let mut heard = Vec::new();
        for tick in 0..900 {
            heard.push(mix(ear, 0., 0., tick as f32 / 60., &[])[NEAR]);
        }
        let loudest = heard.iter().map(|v| v.gain).fold(0., f32::max);
        let quietest = heard.iter().map(|v| v.gain).fold(1., f32::min);
        assert!(loudest > 1.6 * quietest, "{loudest} {quietest}");
        for pair in heard.windows(2) {
            assert!((pair[1].gain - pair[0].gain).abs() < 0.05);
            assert!((pair[1].pan - pair[0].pan).abs() < 0.15);
        }
        assert!(heard.iter().any(|v| v.pan > 0.4) && heard.iter().any(|v| v.pan < -0.4));
    }

    #[test]
    fn rain_follows_the_blend_and_is_silent_when_dry() {
        let wet = |rain| mix(ear(8., 5), rain, 0., 0., &[])[RAIN].gain;
        assert_eq!(wet(0.), 0.);
        assert!(wet(0.2) < wet(0.6) && wet(0.6) < wet(1.));
    }

    #[test]
    fn panning_follows_the_camera() {
        let mut ear = Listener::default();
        assert!(ear.pan(5., 0.) > 0.8);
        assert!(ear.pan(0., 5.).abs() < 1e-5);
        ear.yaw = PI;
        assert!(ear.pan(5., 0.) < -0.8);
        // Facing +X puts the street, at +Z, on the right.
        ear.yaw = -FRAC_PI_2;
        assert!(ear.pan(0., 5.) > 0.8 && ear.glass_pan() > 0.);
        assert_eq!(ear.pan(0., 0.), 0.);
    }

    #[test]
    fn every_level_stays_inside_its_range() {
        for floor in 0..9 {
            for z in [-9., 0., 12.4] {
                for seconds in [0., 7.3, 3600.] {
                    let cars = [Car {
                        shaft: Shaft::Main,
                        phase: LiftPhase::Riding,
                        speed: 40.,
                    }];
                    for voice in mix(ear(z, floor), 1., 1., seconds, &cars) {
                        assert!((0. ..=1.).contains(&voice.gain), "{voice:?}");
                        assert!((-1. ..=1.).contains(&voice.pan), "{voice:?}");
                        assert!((0. ..=1.).contains(&voice.tone), "{voice:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_motor_runs_only_while_a_car_moves_and_arrivals_chime_once() {
        use LiftPhase::*;
        let motor = |phase, speed| {
            let car = Car {
                shaft: Shaft::Main,
                phase,
                speed,
            };
            mix(ear(4., 5), 0., 0., 0., &[car])[LIFT].gain
        };
        for phase in [Closed, Opening, Open, Closing] {
            assert_eq!(motor(phase, 0.), 0.);
        }
        assert!(motor(Calling, 0.) > 0.);
        assert!(motor(Riding, 5.) > motor(Riding, 0.));

        let ride = [
            Closed, Calling, Opening, Open, Closing, Riding, Opening, Open,
        ];
        let cues: Vec<_> = ride
            .windows(2)
            .filter_map(|pair| lift_cue(pair[0], pair[1]))
            .collect();
        assert_eq!(cues, [LiftCue::Arrival, LiftCue::Doors, LiftCue::Arrival]);
        assert_eq!(lift_cue(Calling, Open), Some(LiftCue::Arrival));
        assert_eq!(lift_cue(Closing, Opening), Some(LiftCue::Doors));
    }

    #[test]
    fn only_audible_changes_are_sent() {
        let sent = Voice {
            gain: 0.5,
            pan: 0.,
            tone: 0.5,
        };
        assert!(!sent.differs(&sent));
        assert!(
            !Voice {
                gain: 0.504,
                ..sent
            }
            .differs(&sent)
        );
        assert!(Voice { gain: 0.52, ..sent }.differs(&sent));
        assert!(Voice { pan: 0.1, ..sent }.differs(&sent));
        let faint = Voice {
            gain: 0.004,
            ..sent
        };
        assert!(Voice { gain: 0., ..sent }.differs(&faint));
    }

    #[test]
    fn carpet_lies_inside_the_zone_bands_and_stairs_win() {
        let bands = [ZoneBand {
            zone: "ops".into(),
            x: -10.,
            z: -8.,
            w: 6.,
            d: 9.,
        }];
        assert_eq!(Surface::under(-7., 0., false, &bands), Surface::Carpet);
        assert_eq!(Surface::under(0., 0., false, &bands), Surface::Terrazzo);
        assert_eq!(Surface::under(-7., 0., true, &bands), Surface::Stairs);
    }

    /// Walks for `metres` and returns the footfalls, alternating feet included.
    fn walk(speed: f32, metres: f32, hz: f32, on_stairs: bool) -> Vec<Footfall> {
        let mut gait = Gait::default();
        gait.advance(speed, 0., 1., on_stairs);
        let mut feet = Footfalls::default();
        let mut heard = Vec::new();
        for _ in 0..(metres / speed * hz) as usize {
            gait.advance(speed, speed / hz, 1. / hz, on_stairs);
            heard.extend(feet.step(&gait, on_stairs, speed));
        }
        heard
    }

    #[test]
    fn two_alternating_footfalls_land_per_stride_at_any_frame_rate() {
        for hz in [24., 60., 144.] {
            let stroll = walk(WALK_SPEED, 40., hz, false);
            // The walking stride is about 1.38 m.
            assert!((56..=60).contains(&stroll.len()), "{hz}: {}", stroll.len());
            assert!(stroll.windows(2).all(|pair| pair[0].pan != pair[1].pan));
            // A jog reaches further with each step and lands harder.
            let jog = walk(JOG_SPEED, 40., hz, false);
            assert!((37..=41).contains(&jog.len()), "{hz}: {}", jog.len());
            assert!(jog[5].gain > stroll[5].gain && jog[5].effort > 0.9);
        }
        assert!(!walk(0.9, 4., 60., true).is_empty());
    }

    #[test]
    fn a_heel_lands_when_the_posed_foot_finishes_its_swing() {
        let mut gait = Gait::default();
        gait.advance(WALK_SPEED, 0., 1., false);
        let mut feet = Footfalls::default();
        feet.step(&gait, false, WALK_SPEED);
        for _ in 0..200 {
            gait.advance(WALK_SPEED, 0.01, 0.005, false);
            if let Some(fall) = feet.step(&gait, false, WALK_SPEED) {
                let foot = if fall.pan < 0. { 0. } else { 0.5 };
                let t = ((gait.phase - 7. / 52.) * 2. + foot + 0.5).rem_euclid(1.);
                assert!((t - 0.725).abs() < 0.01, "{t}");
            }
        }
    }

    #[test]
    fn standing_still_is_silent_and_starting_a_jog_never_doubles_a_step() {
        let mut gait = Gait::default();
        let mut feet = Footfalls::default();
        for _ in 0..120 {
            gait.advance(0., 0., 1. / 60., false);
            assert_eq!(feet.step(&gait, false, 0.), None);
        }
        let mut gaps = Vec::new();
        let mut since = 0;
        for tick in 0..600 {
            // Cross the walk/jog blend repeatedly.
            let speed = 1.6 + 1.5 * (tick as f32 / 40.).sin().abs();
            gait.advance(speed, speed / 60., 1. / 60., false);
            since += 1;
            if feet.step(&gait, false, speed).is_some() {
                gaps.push(since);
                since = 0;
            }
        }
        assert!(
            gaps[1..].iter().all(|gap| (12..=34).contains(gap)),
            "{gaps:?}"
        );
    }
}
