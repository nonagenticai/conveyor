//! Render-only secondary motion. No simulation, permission or camera writes.

pub mod attention;
pub mod face;
pub mod hair;
pub mod identity;
pub mod limb;
pub mod presentation;

use bevy_math::Vec2;

use super::collision::CollisionMap;

/// One side of a silent exchange. The pair shares one clock even if one
/// actor's animation graph finishes loading later than its neighbour's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeerCue {
    pub offset: Vec2,
    pub drop: f32,
    pub listening: bool,
    elapsed: f32,
}

impl PeerCue {
    pub fn yaw(self) -> f32 {
        self.offset.x.atan2(self.offset.y)
    }
}

/// A brief exchange between two stationary, unoccupied colleagues.
/// Their schedules, paths and interaction targets stay live.
pub struct Exchange<T> {
    pub nearby: Vec<(T, Vec2)>,
    pair: Option<[T; 2]>,
    beat: usize,
    elapsed: f32,
}

impl<T> Default for Exchange<T> {
    fn default() -> Self {
        Self {
            nearby: Vec::new(),
            pair: None,
            beat: 0,
            elapsed: 0.,
        }
    }
}

impl<T: Copy + Eq> Exchange<T> {
    /// Pick one pair per beat, alternating partners when space permits.
    /// Keep a pause before the reply and let the initiator turn away first.
    pub fn advance(
        &mut self,
        visitor: Vec2,
        map: &CollisionMap,
        dt: f32,
    ) -> [Option<(T, PeerCue)>; 2] {
        let before = self.elapsed;
        self.elapsed += dt;
        let none = [None; 2];
        // Turn first, then trade two short remarks. Each remark reuses the
        // opening hand gesture and its matching listener nod. Leave a small
        // gap between them and let the listener linger after the reply.
        let (period, reply, pause) =
            [(6., 0.85, 0.16), (7.4, 1.1, 0.35), (5.6, 0.74, 0.08)][self.beat];
        let opening = reply + 0.36;
        let handoff = opening + 1.5 + pause;
        let finish = handoff + 1.5;
        if self.elapsed >= period {
            self.beat = (self.beat + 1) % 3;
            self.elapsed = 0.;
        }
        if !(0.4..finish + 0.4).contains(&self.elapsed) {
            return none;
        }
        if before < 0.4 {
            let previous = self.pair.take();
            let mut best = f32::INFINITY;
            for (i, &(a, from)) in self.nearby.iter().enumerate() {
                for &(b, to) in &self.nearby[i + 1..] {
                    let separation = from.distance_squared(to);
                    if !(0.64..=16.).contains(&separation) {
                        continue;
                    }
                    let repeat = previous.is_some_and(|ids| ids.contains(&a) || ids.contains(&b));
                    let score = visitor.distance_squared((from + to) * 0.5)
                        + separation
                        + if repeat { 100. } else { 0. };
                    if score < best
                        && !map.solids.iter().any(|solid| {
                            solid
                                .segment_entry(from.to_array(), to.to_array())
                                .is_some()
                        })
                    {
                        best = score;
                        self.pair = Some(if previous == Some([a, b]) {
                            [b, a]
                        } else {
                            [a, b]
                        });
                    }
                }
            }
        }
        let Some([a, b]) = self.pair else { return none };
        let position = |id| self.nearby.iter().find(|row| row.0 == id).map(|row| row.1);
        let (Some(from), Some(to)) = (position(a), position(b)) else {
            // Either person started walking or the visitor came to their desk.
            self.pair = None;
            return none;
        };
        let answering = self.elapsed >= handoff;
        let elapsed = (self.elapsed - if answering { handoff } else { opening }).max(0.);
        let cue = |offset, listening| PeerCue {
            offset,
            drop: 0.,
            listening,
            elapsed,
        };
        [
            (self.elapsed < finish).then_some((a, cue(to - from, answering))),
            (self.elapsed >= reply).then_some((b, cue(from - to, !answering))),
        ]
    }
}

/// Use the brisk loop as the reference for the left foot passing under the hips.
/// In the shipped GLB this occurs at frames 9/60, 7/52 and 4/44 respectively.
/// Matching these beats avoids blending a planted shoe into a swinging one.
pub fn clip_phase(index: usize, phase: f32) -> f32 {
    let passing = [0.0, 9.0 / 60.0, 7.0 / 52.0, 4.0 / 44.0];
    (phase + passing[index] - passing[2]).rem_euclid(1.0)
}

/// Smooth pulses have zero slope at both ends. Drive reactions from the
/// beginning of this conversation, independent of how long the floor was open.
fn pulse(time: f32, start: f32, end: f32) -> f32 {
    let u = ((time - start) / (end - start)).clamp(0.0, 1.0);
    16.0 * u * u * (1.0 - u) * (1.0 - u)
}

/// Reach a pose, stay in it, then let go. A pulse only touches its peak, so
/// a hand that follows one never seems to arrive.
fn hold(time: f32, start: f32, end: f32) -> f32 {
    let x = ((time - start).min(end - time) / 0.62).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// The keyed neck and head joints share the turn with the procedural eyes.
/// Lead a turn with the head, then let the neck and shoulders catch up.
/// Keep strength independent of angle: a visitor directly ahead is still
/// the focus, even though no rotation is required to meet their gaze.
#[derive(Default)]
pub struct Gaze {
    pub eyes: Vec2,
    pub convergence: f32,
    pub focus: f32,
    pub head: Vec2,
    pub neck: Vec2,
    pub shoulders: f32,
}

impl Gaze {
    /// Local +Z points forward. Drop is how far below the
    /// observer's eyes the partner sits, positive looking down.
    pub fn advance(&mut self, local: Vec2, drop: f32, dt: f32) {
        let distance = local.length();
        let focus = ((3.5 - distance) / 1.4).clamp(0., 1.)
            * (local.y / distance.max(0.01) * 3.).clamp(0., 1.);
        let aim = Vec2::new(
            local.x.atan2(local.y).clamp(-0.74, 0.74),
            drop.atan2(distance).clamp(-0.38, 0.38),
        ) * focus;
        let ease = |rate: f32| 1. - (-rate * dt).exp();
        self.focus += (focus - self.focus) * ease(10.);
        self.head += (aim * Vec2::new(0.56, 0.7) - self.head) * ease(18.);
        self.neck += (aim * Vec2::new(0.28, 0.3) - self.neck) * ease(9.);
        self.shoulders += (aim.x * 0.16 - self.shoulders) * ease(5.);
        // The eyes acquire the visitor before the slower spine catches up.
        let residual = aim - self.head - self.neck - Vec2::X * self.shoulders;
        self.eyes += (residual.clamp_length_max(0.30) - self.eyes) * ease(42.);
        let parallax = 0.031_f32.atan2(distance.max(0.55)) * focus;
        self.convergence += (parallax - self.convergence) * ease(25.);
    }
}

#[derive(Default)]
pub struct Reaction {
    pub elapsed: f32,
    release: f32,
    exchanging: bool,
    pub nod: f32,
    pub tilt: f32,
    pub look: f32,
    pub lean: f32,
    pub twist: f32,
    pub hands: [f32; 2],
    pub palms: [f32; 2],
}

impl Reaction {
    pub fn advance(&mut self, engaged: bool, walker: bool, seed: usize, dt: f32) {
        self.advance_with_exchange(engaged, walker, seed, dt, None);
    }

    pub fn advance_with_exchange(
        &mut self,
        engaged: bool,
        walker: bool,
        seed: usize,
        dt: f32,
        exchange: Option<PeerCue>,
    ) {
        // A visitor interrupting a reply gets the start of the greeting,
        // never the second half of a colleague's gesture.
        if self.exchanging && exchange.is_none() {
            self.elapsed = 0.;
        }
        self.exchanging = exchange.is_some();
        let walker = exchange.map_or(walker, |cue| cue.listening);
        if engaged {
            self.elapsed = exchange.map_or(self.elapsed + dt, |cue| cue.elapsed);
            self.release = 1.;
        } else {
            // Skip the entire gesture track for background colleagues.
            if self.release == 0. {
                return;
            }
            self.release -= dt;
            if self.release <= 0. {
                *self = Self::default();
                return;
            }
            self.elapsed = 0.;
        }
        let t = self.elapsed;
        let cycle = (t - 1.6).max(0.0);
        let follow = cycle % 8.6;
        // The visitor and host share the same conversational beats but
        // listen at different times. Swap leading hands on alternate turns.
        let left = (seed & 2 != 0) ^ (cycle % 17.2 >= 8.6);
        let side = if left { -1. } else { 1. };
        let listen = if walker {
            pulse(follow, 1.1, 4.5)
        } else {
            pulse(follow, 4.9, 7.1)
        };
        let nod = if walker {
            0.105 * pulse(t, 0.55, 1.08) + 0.065 * pulse(follow, 4.1, 4.65)
        } else {
            0.12 * pulse(t, 0.12, 0.61)
                + 0.07 * pulse(follow, 6.1, 6.62)
                + 0.045 * pulse(follow, 6.63, 7.02)
        };
        // A brief glance to one side before the gesture. The chest starts
        // turning first, followed by the forearm and finally the open palm.
        let glance = if walker {
            pulse(follow, 4.6, 5.6)
        } else {
            pulse(follow, 0.4, 1.9)
        };
        // Shift from the partner's face down to the moving hand, then
        // return to eye height before nodding. The listener responds with a
        // smaller, delayed dip. No speech or workflow state is inferred.
        let glance_down = if walker {
            0.105 * pulse(follow, 2.1, 3.2) + 0.16 * pulse(follow, 4.9, 5.85)
        } else {
            0.17 * pulse(follow, 0.82, 2.1) + 0.10 * pulse(follow, 5.1, 6.)
        };
        let gesture = |lead: f32| {
            let mut hands = if walker {
                [0.0, 0.58 * pulse(follow + lead, 5.2, 6.42)]
            } else {
                [
                    0.72 * pulse(follow + lead, 1.5, 2.85),
                    0.94 * pulse(t + lead, 0.1, 1.38) + 0.54 * pulse(follow + lead, 2.4, 3.36),
                ]
            };
            // On alternate turns a second hand opens in support, then
            // settles before the main hand drops.
            if cycle % 17.2 >= 8.6 {
                if walker {
                    hands[0] += 0.48 * pulse(follow + lead, 5.3, 6.15);
                } else {
                    hands[1] += 0.52 * pulse(follow + lead, 1.65, 2.48);
                }
            }
            if left {
                hands.swap(0, 1);
            }
            hands
        };
        let [l, r] = if engaged { gesture(0.15) } else { [0.; 2] };
        let blend = 1.0 - (-16.0 * dt).exp();
        self.nod += (nod + glance_down - self.nod) * blend;
        self.tilt += (side * (0.115 * listen - 0.05 * glance) - self.tilt) * blend;
        self.look += (side * 0.17 * glance - self.look) * blend;
        self.lean += (0.063 * listen + 0.045 * (l + r) - self.lean) * blend;
        self.twist += (0.145 * (r - l) - self.twist) * blend;
        for (i, target) in gesture(0.).into_iter().enumerate() {
            self.hands[i] += (target - self.hands[i]) * blend;
            self.palms[i] += (self.hands[i] - self.palms[i]) * (1. - (-10. * dt).exp());
        }
    }
}

#[derive(Default)]
pub struct Balance {
    previous_yaw: Option<f32>,
    previous_speed: f32,
    /// Signed angular velocity response, normalized at a sharp turn.
    pub turn: f32,
    /// Fore/aft acceleration response, in radians.
    pub pitch: f32,
    pub pivot: [f32; 2],
    angle: f32,
}

impl Balance {
    pub fn advance(&mut self, yaw: f32, speed: f32, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let delta = yaw - self.previous_yaw.replace(yaw).unwrap_or(yaw);
        let turn = delta.sin().atan2(delta.cos());
        let push = ((speed - self.previous_speed) / dt).clamp(-10.0, 8.0);
        self.previous_speed = speed;
        let blend = 1.0 - (-13.0 * dt).exp();
        self.pitch += (0.010 * push - self.pitch) * blend;
        self.turn += ((turn / (5.0 * dt)).clamp(-1.0, 1.0) - self.turn) * blend;
        // Transfer weight every quarter turn at rest. The planted foot stays
        // down and the other clears the floor, then the feet exchange roles.
        self.angle = (self.angle + 2.0 * turn.abs()) % std::f32::consts::TAU;
        let lift = self.angle.sin() * self.turn.abs() * (1.0 - speed / 0.8).max(0.0);
        self.pivot = [lift.max(0.0), (-lift).max(0.0)];
    }
}

/// Extra motion between conversations. Each colleague scans one side of the
/// room, shifts weight and briefly checks their wrist, settles a pair of
/// headphones or loosens a shoulder. The head leads the torso, and the hand
/// drops before the eyes return.
#[derive(Default)]
pub struct IdlePose {
    pub yaw: f32,
    pub twist: f32,
    pub shift: f32,
    /// Weight of [`limb::Hold::Watch`] on the left arm.
    pub check: f32,
    /// Weight of [`limb::Hold::Headphones`] on the right arm.
    pub adjust: f32,
    pub glance_down: f32,
    pub shrug: f32,
}

impl IdlePose {
    pub fn sample(time: f32, seed: usize, weight: f32, headphones: bool) -> Self {
        let pace = 0.87 + ((seed >> 5) % 29) as f32 * 0.01;
        let clock = time * pace + (seed % 181) as f32 * 0.1;
        let t = clock % 18.5;
        // Raised hands are punctuation. Rest through most rounds, so standing
        // still is a weight shift and a look around far more than a gesture.
        let round = (clock / 18.5) as usize + seed;
        let side = if seed & 4 == 0 { 1.0 } else { -1.0 };
        let scan = |t| side * (pulse(t, 0.2, 4.1) - 0.72 * pulse(t, 8.6, 11.6));
        let when = |habit: bool| if habit { weight } else { 0. };
        let watch = when(seed.is_multiple_of(2) && round % 4 == if headphones { 3 } else { 1 });
        let check = watch * hold(t, 4.6, 7.4);
        let glance_down = watch * hold(t, 4.4, 7.3);
        let adjust = when(headphones && round % 4 == 1) * hold(t, 5.0, 7.6);
        Self {
            yaw: 0.53 * weight * scan(t) + 0.34 * glance_down,
            twist: 0.22 * weight * scan(t - 0.32),
            shift: weight * side * (pulse(t, 1.0, 9.0) - pulse(t, 10.1, 18.3)),
            check,
            adjust,
            glance_down,
            shrug: (weight - watch - adjust).max(0.) * pulse(t, 5.2, 7.2)
                + weight * pulse(t, 13.2, 14.5),
        }
    }
}

/// Upper-body motion measured from the left ankle's forward passing beat.
/// Angles are in radians. A positive reach carries the elbow forward.
#[derive(Clone, Copy, Default)]
pub struct ArmSwing {
    pub reach: f32,
    pub bend: f32,
    pub chest_yaw: f32,
    pub chest_roll: f32,
    pub curl: f32,
}

impl ArmSwing {
    pub fn sample(beat: f32, side: usize, jog: f32) -> Self {
        let mirror = if side == 0 { 1.0 } else { -1.0 };
        let forward = -mirror * (beat - 0.10).sin();
        // The elbow bends on recovery and opens on the backswing. The
        // forearm trails the upper arm instead of swinging as a rigid unit.
        let recovery = -mirror * (beat - 0.38).sin();
        Self {
            reach: -0.15 - 0.34 * jog + (0.32 + 0.22 * jog) * forward,
            bend: 0.35 + 0.99 * jog + (0.12 + 0.08 * jog) * recovery,
            // Cancel the pelvis' 0.10 rad yaw, then let the opposite
            // shoulder lead. Stabilize the gaze separately at the neck.
            chest_yaw: (0.19 + 0.04 * jog) * beat.sin(),
            chest_roll: (0.032 + 0.017 * jog) * beat.cos(),
            curl: 0.18 + 0.46 * jog + 0.045 * recovery,
        }
    }
}

/// Chest proportions and breathing for both rigs. Animate only the upper
/// spine so neither the seated pelvis nor the walking stride changes scale.
#[derive(Default)]
pub struct Breathing {
    phase: f32,
    effort: f32,
}

impl Breathing {
    pub fn advance(&mut self, seed: usize, speed: f32, dt: f32) -> bevy_math::Vec3 {
        let target = (speed / super::locomotion::JOG_SPEED).clamp(0., 1.);
        let rate = if target > self.effort { 1.5 } else { 0.45 };
        self.effort += (target - self.effort) * (1. - (-rate * dt).exp());
        let cadence = 0.215 + 0.01 * (seed % 8) as f32 + 0.23 * self.effort;
        self.phase = (self.phase + cadence * dt).fract();
        let inhale = ((self.phase + (seed % 23) as f32 / 23.) * std::f32::consts::TAU).sin();
        let breath = inhale * (0.008 + 0.012 * self.effort);
        // Seed zero is the walker, keeping the authored base proportions.
        let build = if seed == 0 {
            0.
        } else {
            ((seed >> 7) % 9) as f32 - 4.
        };
        bevy_math::Vec3::new(
            1. + 0.019 * build + 0.45 * breath,
            1. + 0.32 * breath,
            1. + 0.024 * build + breath,
        )
    }
}

/// Seated office routine. The same envelope fades the eyes, torso and hands
/// away from the screen as the walker gets the colleague's attention.
#[derive(Default, Debug, PartialEq)]
pub struct DeskPose {
    pub typing: [f32; 2],
    pub reach: f32,
    pub scan: f32,
    pub lean: f32,
    pub down: f32,
}

impl DeskPose {
    pub fn sample(time: f32, seed: usize, weight: f32) -> Self {
        if weight <= 0. {
            return Self::default();
        }
        let tempo = 0.91 + (seed % 19) as f32 * 0.01;
        let t = (time * tempo + (seed % 79) as f32 * 0.1) % 8.;
        let burst = weight * (pulse(t, 0., 2.8) + pulse(t, 5.7, 8.));
        let read = weight * pulse(t, 2.4, 5.8);
        // Follow a row of text, reach for the mouse, then glance down
        // to find the keys before resuming the second phrase.
        Self {
            typing: [burst * (t * 15.).sin(), burst * (t * 17. + 2.2).sin()],
            reach: weight * pulse(t, 3.8, 5.6),
            scan: 0.17 * read * ((t - 4.1) * 1.9).sin(),
            lean: 0.075 * read,
            down: 0.20 * weight * pulse(t, 5.3, 6.4) - 0.13 * read,
        }
    }
}

/// One short response to a visitor, timed from the start of the approach.
/// The floor routine owns proximity, line of sight and rearming.
#[derive(Default)]
pub struct Welcome {
    elapsed: f32,
    pub nod: f32,
    pub turn: f32,
    pub lean: f32,
    pub wrist: f32,
}

impl Welcome {
    pub fn advance(&mut self, active: bool, seed: usize, dt: f32) {
        if !active
            && self.elapsed == 0.
            && self.nod.abs() + self.turn.abs() + self.lean.abs() + self.wrist.abs() < 0.0001
        {
            *self = Self::default();
            return;
        }
        self.elapsed = if active {
            self.elapsed + dt.min(0.1)
        } else {
            0.
        };
        let t = (self.elapsed - (seed % 5) as f32 * 0.035).max(0.);
        let side = if seed & 8 == 0 { 1. } else { -1. };
        // Lift the chin in recognition, dip it once, then let the upper
        // body settle back. Break eye contact as the visitor lingers.
        let nod = -0.07 * pulse(t, 0., 0.32) + 0.19 * pulse(t, 0.22, 0.84);
        let lean = 0.067 * pulse(t, 0.12, 1.16);
        let turn = side * 0.26 * pulse(t, 1.62, 2.64);
        // Two wrist beats with a smaller return stroke, aligned to the
        // raised-hand window rather than a global oscillation.
        let wrist =
            0.31 * pulse(t, 0.34, 0.74) - 0.28 * pulse(t, 0.66, 1.02) + 0.18 * pulse(t, 0.94, 1.31);
        let ease = 1. - (-20. * dt).exp();
        self.nod += (nod - self.nod) * ease;
        self.lean += (lean - self.lean) * ease;
        self.turn += (turn - self.turn) * ease;
        self.wrist += (wrist - self.wrist) * ease;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_take_turns_and_break_off_when_one_leaves() {
        let map = CollisionMap::default();
        let mut exchange = Exchange::default();
        exchange.nearby.extend([(1, Vec2::ZERO), (2, Vec2::Y * 3.)]);
        let visitor = Vec2::X * 5.;
        let first = exchange.advance(visitor, &map, 0.5);
        assert_eq!(first[0].unwrap().0, 1);
        assert_eq!(first[0].unwrap().1.yaw(), 0.);
        assert_eq!(first[1].map(|(id, _)| id), None);
        let answer = exchange.advance(visitor, &map, 0.5);
        assert_eq!(answer[1].map(|(id, _)| id), Some(2));
        assert!((answer[1].unwrap().1.yaw().abs() - std::f32::consts::PI).abs() < 1e-6);
        exchange.nearby.pop();
        assert_eq!(exchange.advance(visitor, &map, 0.1), [None; 2]);
        exchange.nearby.push((2, Vec2::Y * 3.));
        assert_eq!(exchange.advance(visitor, &map, 0.1), [None; 2]);
    }

    #[test]
    fn repeat_neighbours_swap_the_lead_and_vary_the_reply_delay() {
        let map = CollisionMap::default();
        let mut exchange = Exchange::default();
        exchange.nearby.extend([(1, Vec2::ZERO), (2, Vec2::Y * 3.)]);
        let visitor = Vec2::X * 5.;
        let first = exchange.advance(visitor, &map, 1.);
        assert_eq!(first[0].map(|(id, _)| id), Some(1));
        assert_eq!(first[1].map(|(id, _)| id), Some(2));
        exchange.advance(visitor, &map, 5.);
        let second = exchange.advance(visitor, &map, 1.);
        assert_eq!(second[0].map(|(id, _)| id), Some(2));
        assert_eq!(second[1].map(|(id, _)| id), None);
        assert_eq!(
            exchange.advance(visitor, &map, 0.2)[1].map(|(id, _)| id),
            Some(1)
        );
    }

    #[test]
    fn peers_trade_gestures_and_only_one_mouth_moves_at_a_time() {
        let map = CollisionMap::default();
        for hz in [30., 60., 120.] {
            let dt = 1. / hz;
            let mut exchange = Exchange::default();
            exchange.nearby.extend([(0, Vec2::ZERO), (1, Vec2::Y * 2.)]);
            let mut actors = [Reaction::default(), Reaction::default()];
            let mut spoke = [false; 2];
            let mut nodded = [false; 2];
            for _ in 0..(5. * hz) as usize {
                let cues = exchange.advance(Vec2::X * 5., &map, dt);
                let mut speakers = 0;
                for (id, cue) in cues.into_iter().flatten() {
                    let actor = &mut actors[id];
                    actor.advance_with_exchange(true, false, id, dt, Some(cue));
                    let pose = face::Face::sample(0., id, 0., 1., actor.elapsed, cue.listening);
                    if pose.jaw > 0. {
                        speakers += 1;
                        assert!(!cue.listening);
                        spoke[id] |= actor.hands[1] > 0.5;
                    }
                    nodded[id] |= cue.listening && actor.nod > 0.07;
                }
                assert!(speakers <= 1);
            }
            assert_eq!(spoke, [true; 2]);
            assert_eq!(nodded, [true; 2]);
            for actor in &mut actors {
                actor.advance(true, false, 1, dt);
                assert_eq!(actor.elapsed, dt);
            }
        }
    }

    #[test]
    fn exchanges_respect_walls_and_reach_real_lobby_colleagues() {
        use crate::building::{colleague_body, plan_floor, register_station};
        use crate::model::{building::Building, collision::Aabb2};
        let mut map = CollisionMap::default();
        let mut exchange = Exchange::default();
        let lobby = plan_floor(&Building::load(), 5).unwrap();
        for (i, station) in lobby.stations.iter().enumerate() {
            register_station(&mut map, station);
            let body = colleague_body(station);
            exchange.nearby.push((i, Vec2::new(body.x, body.z)));
        }
        let visitor = Vec2::new(-4., 4.);
        let [Some((a, _)), Some((b, _))] = exchange.advance(visitor, &map, 1.) else {
            panic!("expected neighbours along a lobby aisle");
        };
        let mut blocked = Exchange::default();
        blocked
            .nearby
            .extend([exchange.nearby[a], exchange.nearby[b]]);
        let middle = (exchange.nearby[a].1 + exchange.nearby[b].1) * 0.5;
        map.add(Aabb2::from_centre(middle.x, middle.y, 0.5, 0.5));
        assert_eq!(blocked.advance(visitor, &map, 1.), [None; 2]);
    }

    #[test]
    fn passing_feet_align_and_loop_even_when_jog_wraps() {
        for (index, expected) in [(1, 9.0 / 60.0), (2, 7.0 / 52.0), (3, 4.0 / 44.0)] {
            assert!((clip_phase(index, 7.0 / 52.0) - expected).abs() < 1e-6);
            assert!((0.0..1.0).contains(&clip_phase(index, 0.0)));
            assert!((clip_phase(index, 0.0) - clip_phase(index, 1.0)).abs() < 1e-6);
        }
    }

    #[test]
    fn pivot_keeps_one_support_and_braking_settles_without_wrapping_yaw() {
        let mut b = Balance::default();
        for frame in 0..60 {
            b.advance(frame as f32 * 0.05, 0.0, 1.0 / 60.0);
            assert_eq!(b.pivot[0].min(b.pivot[1]), 0.0);
        }
        b.advance(std::f32::consts::PI, 1.0, 0.05);
        b.advance(-3.13, 1.0, 0.05);
        assert!(b.turn > 0.0);
        assert_eq!(b.pivot, [0.0; 2]);
        b.advance(-3.13, 0.0, 0.1);
        assert!(b.pitch < 0.0);
        b.advance(-3.13, 0.0, 1.0);
        assert!(b.pitch.abs() < 1e-5 && b.turn.abs() < 1e-5);
    }

    #[test]
    fn head_turn_leads_neck_then_shoulders_without_doubling_the_angle() {
        for hz in [24, 60, 120] {
            let dt = 1. / hz as f32;
            let mut gaze = Gaze::default();
            let target = Vec2::new(0.8, 1.);
            gaze.advance(target, 0.35, dt);
            assert!(gaze.head.x / 0.56 > gaze.neck.x / 0.28);
            assert!(gaze.neck.x / 0.28 > gaze.shoulders / 0.16);
            for _ in 1..2 * hz {
                gaze.advance(target, 0.35, dt);
            }
            let total = gaze.head + gaze.neck + Vec2::X * gaze.shoulders;
            assert!((total.x - 0.8_f32.atan()).abs() < 0.001);
            assert!((total.y - 0.35_f32.atan2(target.length())).abs() < 0.001);
        }
    }

    #[test]
    fn looking_straight_ahead_keeps_attention_until_the_visitor_passes() {
        let mut gaze = Gaze::default();
        gaze.advance(Vec2::Y, 0., 1.);
        assert!(gaze.focus > 0.99);
        assert_eq!(gaze.head, Vec2::ZERO);
        for local in [Vec2::ZERO, -Vec2::Y, Vec2::Y * 4.] {
            gaze.advance(local, -0.5, 1.);
            assert!(gaze.focus < 0.001);
            assert_eq!(gaze.neck, Vec2::ZERO);
        }
    }

    #[test]
    fn attention_follows_the_hand_and_both_hands_join_the_next_turn() {
        let mut host = Reaction::default();
        for frame in 1..=743 {
            host.advance(true, false, 0, 1. / 60.);
            if frame == 188 {
                assert!(host.nod > 0.15 && host.look > 0.08);
            }
            if frame == 222 {
                assert!(host.nod < 0.01 && host.hands[1] < 0.001);
            }
        }
        assert!(host.hands.iter().all(|weight| *weight > 0.3));
    }

    #[test]
    fn shoulder_leads_the_hand_and_palm_and_mirrors_with_handedness() {
        let mut right = Reaction::default();
        let mut left = Reaction::default();
        for frame in 0..60 {
            right.advance(true, false, 0, 1. / 60.);
            left.advance(true, false, 2, 1. / 60.);
            assert_eq!(right.twist, -left.twist);
            assert_eq!(right.hands[1], left.hands[0]);
            if frame == 18 {
                assert!(right.twist / 0.145 > right.hands[1]);
                assert!(right.hands[1] > right.palms[1]);
            }
        }
        right.advance(false, false, 0, 1.);
        assert_eq!([right.twist, right.lean, right.palms[1]], [0.; 3]);
    }

    #[test]
    fn listener_leans_in_while_partner_gestures_then_roles_reverse() {
        let mut visitor = Reaction::default();
        let mut host = Reaction::default();
        for frame in 0..480 {
            visitor.advance(true, true, 0, 1. / 60.);
            host.advance(true, false, 0, 1. / 60.);
            if frame == 234 {
                assert!(visitor.lean > 0.04 && visitor.tilt > 0.07);
                assert!(host.hands[0] > 0.6 && visitor.hands == [0.; 2]);
            }
            if frame == 450 {
                assert!(host.lean > 0.05 && host.tilt > 0.09);
                assert!(visitor.hands[1] > 0.5 && host.hands[0] < 0.001);
            }
        }
    }

    #[test]
    fn conversation_restarts_and_dismissal_eases_arms_down() {
        let mut r = Reaction::default();
        for _ in 0..2 {
            for _ in 0..42 {
                r.advance(true, false, 0, 1.0 / 60.0);
            }
            assert!(r.hands[1] > 0.8);
            r.advance(false, false, 0, 1.0 / 60.0);
            assert!(r.hands[1] > 0.5);
            r.advance(false, false, 0, 1.0);
            assert!(r.hands[1] < 1e-5);
        }
    }
}
#[cfg(test)]
mod performance_tests {
    use super::*;

    #[test]
    fn gestures_release_and_only_watch_wearers_check_time() {
        let (mut checks, mut adjusts, mut still) = (0, 0, 0);
        for i in 0..1000 {
            let time = i as f32 * 0.1;
            let pose = IdlePose::sample(time, 2, 1., true);
            // One hand at a time, and mostly neither.
            assert!(pose.check == 0. || pose.adjust == 0.);
            still += usize::from(pose.check + pose.adjust == 0.);
            adjusts += usize::from(pose.adjust > 0.9);
            if pose.check > 0.9 {
                checks += 1;
                assert!(pose.glance_down > 0.5);
            }
            let bare = IdlePose::sample(time, 1, 1., false);
            assert_eq!([bare.check, bare.adjust], [0.; 2]);
            let muted = IdlePose::sample(time, 2, 0., true);
            assert_eq!(
                [
                    muted.shift,
                    muted.yaw,
                    muted.twist,
                    muted.check,
                    muted.adjust,
                    muted.shrug
                ],
                [0.; 6]
            );
        }
        assert!(adjusts > 0 && still > 850, "{adjusts} {still}");
        assert!(checks > 0);
    }
}
#[cfg(test)]
mod swing_tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI, TAU};

    #[test]
    fn left_foot_forward_brings_the_opposite_hand_and_shoulder_forward() {
        for jog in [0., 0.5, 1.] {
            let left = ArmSwing::sample(FRAC_PI_2, 0, jog);
            let right = ArmSwing::sample(FRAC_PI_2, 1, jog);
            assert!(left.chest_yaw > 0.10);
            assert!(left.reach < 0.0 && right.reach > 0.0);
            let wrist = |a: ArmSwing| 0.30 * a.reach.sin() + 0.26 * (a.reach + a.bend).sin();
            assert!(wrist(left) < -0.10 && wrist(right) > 0.20);
        }
    }

    #[test]
    fn arms_swap_every_step_and_avoid_elbow_hyperextension() {
        for frame in 0..60 {
            let beat = frame as f32 * TAU / 60.;
            for jog in [0., 1.] {
                let left = ArmSwing::sample(beat, 0, jog);
                let right = ArmSwing::sample(beat + PI, 1, jog);
                assert!((left.reach - right.reach).abs() < 1e-5);
                assert!((left.bend - right.bend).abs() < 1e-5);
                assert!(left.bend > 0.2 && left.bend < 1.6);
                assert!((left.chest_roll + right.chest_roll).abs() < 1e-5);
                assert!((0.1..0.7).contains(&left.curl));
            }
        }
    }
}
#[cfg(test)]
mod breathing_tests {
    use super::*;
    #[test]
    fn exertion_decays_after_stopping_and_scales_remain_bounded() {
        for seed in [0, 128, 1024] {
            let mut chest = Breathing::default();
            for frame in 0..900 {
                let speed = if frame < 300 { 4. } else { 0. };
                let scale = chest.advance(seed, speed, 1. / 60.);
                assert!(scale.min_element() > 0.88 && scale.max_element() < 1.12);
                if frame == 301 {
                    assert!(chest.effort > 0.95);
                }
            }
            assert!(chest.effort < 0.02);
        }
    }
}
#[cfg(test)]
mod desk_tests {
    use super::*;

    #[test]
    fn reading_pauses_both_hands_before_returning_to_the_keyboard() {
        let read = DeskPose::sample(5.1, 0, 1.);
        assert_eq!(read.typing, [0.; 2]);
        assert!(read.scan > 0.09 && read.reach > 0.7 && read.lean > 0.05);
        assert!(DeskPose::sample(6.4, 0, 1.).down > 0.16);
        let typing = DeskPose::sample(7.5, 0, 1.);
        assert_eq!(typing.reach, 0.);
        assert!(typing.typing.iter().any(|v| v.abs() > 0.5));
    }

    #[test]
    fn colleagues_work_out_of_phase_and_release_the_entire_pose() {
        assert_ne!(DeskPose::sample(1., 0, 1.), DeskPose::sample(1., 35, 1.));
        for frame in 0..600 {
            let time = frame as f32 / 60.;
            assert_eq!(DeskPose::sample(time, 35, 0.), DeskPose::default());
            let full = DeskPose::sample(time, 35, 1.);
            let half = DeskPose::sample(time, 35, 0.5);
            assert_eq!(half.typing, full.typing.map(|v| 0.5 * v));
            assert_eq!(half.scan, 0.5 * full.scan);
        }
    }
}
#[cfg(test)]
mod welcome_tests {
    use super::*;

    #[test]
    fn approach_nods_once_then_releases_eye_contact() {
        for seed in [0, 11] {
            let mut pose = Welcome::default();
            let mut beats = Vec::new();
            for frame in 1..=168 {
                pose.advance(true, seed, 1. / 60.);
                if [36, 54, 130, 168].contains(&frame) {
                    beats.push((pose.nod, pose.wrist, pose.turn));
                }
            }
            assert!(beats[0].0 > 0.14 && beats[0].1 > 0.2);
            assert!(beats[1].1 < -0.17);
            assert!(beats[2].0.abs() < 0.001 && beats[2].2.abs() > 0.22);
            assert_eq!(beats[2].2.is_sign_positive(), seed == 0);
            assert!(beats[3].2.abs() < 0.01);
        }
    }

    #[test]
    fn interruption_eases_out_and_a_new_approach_restarts_the_gesture() {
        let mut pose = Welcome::default();
        for _ in 0..2 {
            for _ in 0..18 {
                pose.advance(true, 0, 1. / 30.);
            }
            assert!(pose.nod > 0.14);
            pose.advance(false, 0, 1. / 30.);
            assert!(pose.nod > 0.05 && pose.nod < 0.13);
            for _ in 0..30 {
                pose.advance(false, 0, 1. / 30.);
            }
            assert_eq!([pose.nod, pose.turn, pose.wrist, pose.lean], [0.; 4]);
        }
    }
}
