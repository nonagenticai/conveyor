//! Render-only secondary motion. No simulation, permission or camera writes.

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

#[derive(Default)]
pub struct Reaction {
    elapsed: f32,
    release: f32,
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
        if engaged {
            self.elapsed += dt;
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
        let gesture = |lead: f32| {
            let mut hands = if walker {
                [0.0, 0.58 * pulse(follow + lead, 5.2, 6.42)]
            } else {
                [
                    0.72 * pulse(follow + lead, 1.5, 2.85),
                    0.94 * pulse(t + lead, 0.1, 1.38) + 0.54 * pulse(follow + lead, 2.4, 3.36),
                ]
            };
            if left {
                hands.swap(0, 1);
            }
            hands
        };
        let [l, r] = if engaged { gesture(0.15) } else { [0.; 2] };
        let blend = 1.0 - (-16.0 * dt).exp();
        self.nod += (nod - self.nod) * blend;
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

#[cfg(test)]
mod tests {
    use super::*;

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

/// Extra motion between conversations. Each colleague scans one side of the
/// room, shifts weight and briefly checks their wrist or loosens a shoulder.
/// The head leads the torso, and the hand drops before the eyes return.
#[derive(Default)]
pub struct IdlePose {
    pub yaw: f32,
    pub twist: f32,
    pub shift: f32,
    pub check: f32,
    pub glance_down: f32,
    pub shrug: f32,
}

impl IdlePose {
    pub fn sample(time: f32, seed: usize, weight: f32) -> Self {
        let pace = 0.87 + ((seed >> 5) % 29) as f32 * 0.01;
        let t = (time * pace + (seed % 181) as f32 * 0.1) % 18.5;
        let side = if seed & 4 == 0 { 1.0 } else { -1.0 };
        let scan = |t| side * (pulse(t, 0.2, 4.1) - 0.72 * pulse(t, 8.6, 11.6));
        let watch = if seed.is_multiple_of(2) { weight } else { 0.0 };
        let check = watch * pulse(t, 4.5, 7.7);
        let glance_down = watch * pulse(t, 4.85, 8.0);
        Self {
            yaw: 0.53 * weight * scan(t) + 0.34 * glance_down,
            twist: 0.22 * weight * scan(t - 0.32),
            shift: weight * side * (pulse(t, 1.0, 9.0) - pulse(t, 10.1, 18.3)),
            check,
            glance_down,
            shrug: (weight - watch) * pulse(t, 5.2, 7.2) + weight * pulse(t, 13.2, 14.5),
        }
    }
}

#[cfg(test)]
mod performance_tests {
    use super::*;

    #[test]
    fn gestures_release_and_only_watch_wearers_check_time() {
        let mut checks = 0;
        for i in 0..250 {
            let time = i as f32 * 0.1;
            let pose = IdlePose::sample(time, 2, 1.);
            if pose.check > 0.9 {
                checks += 1;
                assert!(pose.glance_down > 0.5);
            }
            assert_eq!(IdlePose::sample(time, 1, 1.).check, 0.);
            let muted = IdlePose::sample(time, 2, 0.);
            assert_eq!(
                [
                    muted.shift,
                    muted.yaw,
                    muted.twist,
                    muted.check,
                    muted.shrug
                ],
                [0.; 5]
            );
        }
        assert!(checks > 0);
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
