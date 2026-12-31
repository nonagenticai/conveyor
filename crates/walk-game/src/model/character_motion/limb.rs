//! Two-bone arm targets in the chest's frame: +Y up the spine, +Z out of the
//! breastbone and +X towards the character's left. The idle clips only ever
//! hang the arms, so every raised hand is placed here and not by adding angles
//! to a clip, which leaves the elbow straight and the hand out in front.

use bevy_math::{Quat, Vec3};

use crate::model::routine::Activity;

/// The rest pose of one arm, left side. The right is its mirror in X.
struct Arm {
    clavicle: (Vec3, Quat),
    upper: (f32, Quat),
    lower: (f32, Quat),
    hand: (f32, Quat),
    /// Head joint above the chest, and the size of the head relative to Sam's.
    head: Vec3,
    scale: f32,
}

const SAM: Arm = Arm {
    clavicle: (
        Vec3::new(0.022, 0.2491, 0.0892),
        Quat::from_xyzw(0.0071, 0.0372, -0.7665, 0.6411),
    ),
    upper: (0.1645, Quat::from_xyzw(-0.0201, 0.0232, -0.3293, 0.9437)),
    lower: (0.2435, Quat::from_xyzw(0.394, 0.0329, 0.0278, 0.9181)),
    hand: (0.2555, Quat::from_xyzw(0.1079, 0.384, -0.023, 0.9167)),
    head: Vec3::new(0., 0.4081, 0.1448),
    scale: 1.,
};

const MAYA: Arm = Arm {
    clavicle: (
        Vec3::new(0.0209, 0.2089, 0.0253),
        Quat::from_xyzw(0.0036, 0.0182, -0.7539, 0.6568),
    ),
    upper: (0.1196, Quat::from_xyzw(-0.0118, 0.0107, -0.3401, 0.9403)),
    lower: (0.2129, Quat::from_xyzw(0.3592, -0.0121, -0.0067, 0.9332)),
    hand: (0.1984, Quat::from_xyzw(0.1136, 0.4166, -0.0147, 0.9018)),
    head: Vec3::new(0., 0.3635, 0.056),
    scale: 0.88,
};

/// Out of the palm in the left hand's own frame, from the finger roots.
const PALM: Vec3 = Vec3::new(0.634, -0.06, 0.77);

/// What a raised hand is doing. Each is one fixed pose the renderer eases into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// Forearm across the chest, watch face up.
    Watch,
    /// Fingertips on the ear cup.
    Headphones,
    /// A phone held low in front of the chest.
    Screen,
    /// A phone against the ear.
    Call,
    /// A mug at rest, and at the lips.
    Mug,
    Sip,
    /// The shaft of an umbrella, just in front of the shoulder.
    Umbrella,
}

/// Local rotations for the three driven joints.
#[derive(Clone, Copy, Debug, Default)]
pub struct Limb {
    pub upper: Quat,
    pub lower: Quat,
    pub hand: Quat,
}

impl Limb {
    pub fn blend(self, other: Self, t: f32) -> Self {
        Self {
            upper: self.upper.slerp(other.upper, t),
            lower: self.lower.slerp(other.lower, t),
            hand: self.hand.slerp(other.hand, t),
        }
    }
}

/// The thing in someone's right hand. It is put away before the next is
/// picked up, so a phone never turns into a cup halfway to the mouth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grip {
    holding: Activity,
    raised: f32,
    sip: f32,
}

impl Grip {
    pub fn advance(&mut self, wanted: Activity, sip: f32, dt: f32) {
        let up = wanted == self.holding && wanted != Activity::Rest;
        let step = dt / 0.75;
        self.raised = (self.raised + if up { step } else { -step }).clamp(0., 1.);
        if self.raised == 0. {
            self.holding = wanted;
        }
        self.sip = if self.holding == Activity::Coffee {
            sip
        } else {
            0.
        };
    }

    pub fn weight(&self) -> f32 {
        self.raised * self.raised * (3. - 2. * self.raised)
    }

    /// The object to draw. It appears as the hand comes up from the side.
    pub fn object(&self) -> Activity {
        if self.raised > 0.3 {
            self.holding
        } else {
            Activity::Rest
        }
    }

    /// Eyes drop to a phone's screen, and the head tips back a little to sip.
    pub fn head(&self) -> f32 {
        self.weight()
            * match self.holding {
                Activity::Screen => 0.36,
                Activity::Coffee => -0.12 * self.sip,
                _ => 0.,
            }
    }

    pub fn limb(&self, maya: bool) -> Option<Limb> {
        let hold = match self.holding {
            Activity::Rest => return None,
            Activity::Screen => Hold::Screen,
            Activity::Call => Hold::Call,
            Activity::Coffee => Hold::Mug,
        };
        let limb = hold.solve(maya, 1);
        Some(if self.sip > 0. {
            limb.blend(Hold::Sip.solve(maya, 1), self.sip)
        } else {
            limb
        })
    }
}

fn mirror(q: Quat, sign: f32) -> Quat {
    Quat::from_xyzw(q.x, q.y * sign, q.z * sign, q.w).normalize()
}

#[cfg(test)]
fn flip(v: Vec3, sign: f32) -> Vec3 {
    Vec3::new(v.x * sign, v.y, v.z)
}

impl Hold {
    /// Wrist, elbow direction, palm normal and finger direction, left side.
    fn target(self, arm: &Arm) -> [Vec3; 4] {
        let k = arm.scale;
        let head = |x: f32, y: f32, z: f32| arm.head + Vec3::new(x, y, z) * k;
        // Between the shoulders, on the skin of the breastbone.
        let chest = |x: f32, y: f32, z: f32| {
            Vec3::new(
                x * k,
                arm.head.y - 0.408 * k + y * k,
                arm.head.z - 0.145 * k + z * k,
            )
        };
        match self {
            Self::Watch => [
                chest(0.045, 0.075, 0.37),
                Vec3::new(0.7, -1., 0.1),
                Vec3::new(0., -1., -0.45),
                Vec3::new(-1., 0.05, 0.25),
            ],
            Self::Headphones => [
                head(0.165, -0.085, 0.065),
                Vec3::new(0.9, -0.8, 0.35),
                Vec3::new(-1., 0., -0.2),
                Vec3::new(-0.25, 1., -0.35),
            ],
            Self::Screen => [
                chest(0.105, 0.085, 0.36),
                Vec3::new(0.55, -1., -0.1),
                Vec3::new(-0.15, 0.55, -0.8),
                Vec3::new(-0.3, 0.8, 0.5),
            ],
            Self::Call => [
                head(0.135, -0.125, 0.075),
                Vec3::new(0.75, -1., 0.3),
                Vec3::new(-1., 0.1, -0.1),
                Vec3::new(-0.05, 1., -0.3),
            ],
            Self::Mug => [
                chest(0.155, 0.045, 0.345),
                Vec3::new(0.5, -1., -0.2),
                Vec3::new(-1., 0., -0.15),
                Vec3::new(-0.25, 0.1, 1.),
            ],
            Self::Sip => [
                head(0.110, -0.135, 0.165),
                Vec3::new(1., -0.9, 0.2),
                Vec3::new(-1., 0.1, -0.35),
                Vec3::new(-0.45, 0.35, 0.6),
            ],
            Self::Umbrella => [
                chest(0.17, 0.13, 0.33),
                Vec3::new(0.5, -1., -0.2),
                Vec3::new(-1., 0., -0.1),
                Vec3::new(-0.2, 0.25, 1.),
            ],
        }
    }

    /// Solve one arm. `side` is 0 for the left and 1 for the right.
    pub fn solve(self, maya: bool, side: usize) -> Limb {
        let arm = if maya { &MAYA } else { &SAM };
        let [wrist, pole, palm, fingers] = self.target(arm);
        let [clavicle, upper, lower, hand] = frames(arm);
        let shoulder = arm.clavicle.0 + clavicle * (Vec3::Y * arm.upper.0);
        let (l1, l2) = (arm.lower.0, arm.hand.0);
        // Stop short of a locked elbow and of folding the forearm flat.
        let reach = wrist - shoulder;
        let distance = reach
            .length()
            .clamp((l1 - l2).abs() + 0.10 * arm.scale, (l1 + l2) * 0.94);
        let axis = reach.normalize_or(Vec3::Z);
        let along = (l1 * l1 + distance * distance - l2 * l2) / (2. * distance);
        let out = (pole - axis * pole.dot(axis)).normalize_or(Vec3::NEG_Y);
        let elbow = axis * along + out * (l1 * l1 - along * along).max(0.).sqrt();
        // Swing each bone by the shortest arc from rest. The sleeve keeps the
        // twist it was modelled with, so the shoulder does not wring.
        let swing = Quat::from_rotation_arc(upper * Vec3::Y, elbow.normalize_or(Vec3::NEG_Y));
        let upper = swing * upper;
        let forearm = (axis * distance - elbow).normalize_or(Vec3::Z);
        let hinge = Quat::from_rotation_arc((swing * lower) * Vec3::Y, forearm);
        let lower = hinge * swing * lower;
        let hand = hinge * swing * hand;
        // Turn the palm by rolling the forearm, sharing it with the wrist.
        let now = hand * PALM;
        let flat = |v: Vec3| (v - forearm * v.dot(forearm)).normalize_or_zero();
        let (now, want) = (flat(now), flat(palm));
        let roll = forearm.dot(now.cross(want)).atan2(now.dot(want));
        let lower = Quat::from_axis_angle(forearm, roll * 0.55) * lower;
        let hand = Quat::from_axis_angle(forearm, roll) * hand;
        // Then cock the wrist part of the way towards the fingers' target.
        let bend = Quat::from_rotation_arc(hand * Vec3::Y, fingers.normalize_or(forearm));
        let (axis, angle) = bend.to_axis_angle();
        let hand = Quat::from_axis_angle(axis, angle.min(0.75)) * hand;
        let sign = if side == 0 { 1. } else { -1. };
        let local = |parent: Quat, child: Quat| mirror(parent.inverse() * child, sign);
        Limb {
            upper: local(clavicle, upper),
            lower: local(upper, lower),
            hand: local(lower, hand),
        }
    }
}

/// Rest orientations of clavicle, upper arm, forearm and hand in the chest.
fn frames(arm: &Arm) -> [Quat; 4] {
    let clavicle = arm.clavicle.1.normalize();
    let upper = clavicle * arm.upper.1.normalize();
    let lower = upper * arm.lower.1.normalize();
    [clavicle, upper, lower, lower * arm.hand.1.normalize()]
}

/// Shoulder, elbow, wrist, fingertips and palm normal in the chest's frame.
#[cfg(test)]
fn chain(maya: bool, side: usize, limb: Limb) -> [Vec3; 5] {
    let arm = if maya { &MAYA } else { &SAM };
    let sign = if side == 0 { 1. } else { -1. };
    let clavicle = mirror(arm.clavicle.1, sign);
    let shoulder = flip(arm.clavicle.0, sign) + clavicle * (Vec3::Y * arm.upper.0);
    let upper = clavicle * limb.upper;
    let elbow = shoulder + upper * (Vec3::Y * arm.lower.0);
    let lower = upper * limb.lower;
    let wrist = elbow + lower * (Vec3::Y * arm.hand.0);
    let hand = lower * limb.hand;
    let tips = wrist + hand * (Vec3::Y * 0.17 * arm.scale);
    [shoulder, elbow, wrist, tips, hand * flip(PALM, sign)]
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Hold; 7] = [
        Hold::Watch,
        Hold::Headphones,
        Hold::Screen,
        Hold::Call,
        Hold::Mug,
        Hold::Sip,
        Hold::Umbrella,
    ];

    fn head(maya: bool) -> (Vec3, f32) {
        let arm = if maya { &MAYA } else { &SAM };
        (arm.head, arm.scale)
    }

    #[test]
    fn no_raised_hand_leaves_the_arm_straight_or_held_out_in_front() {
        for hold in ALL {
            for maya in [false, true] {
                for side in [0, 1] {
                    let [shoulder, elbow, wrist, ..] = chain(maya, side, hold.solve(maya, side));
                    let bend = (shoulder - elbow).angle_between(wrist - elbow).to_degrees();
                    assert!((28.0..115.).contains(&bend), "{hold:?} {maya} {bend}");
                    // The elbow stays by the ribs, never out at arm's length.
                    let (_, k) = head(maya);
                    assert!((elbow - shoulder).z < 0.21 * k, "{hold:?} {elbow}");
                    assert!(elbow.y < shoulder.y, "{hold:?} {elbow}");
                }
            }
        }
    }

    #[test]
    fn hands_clear_the_chest_and_mirror_exactly() {
        for hold in ALL {
            for maya in [false, true] {
                let left = chain(maya, 0, hold.solve(maya, 0));
                let right = chain(maya, 1, hold.solve(maya, 1));
                for (a, b) in left.into_iter().zip(right) {
                    assert!((flip(a, -1.) - b).length() < 1e-4, "{hold:?} {a} {b}");
                }
                let (head, k) = head(maya);
                let skin = head.z + 0.07 * k;
                for point in [left[2], left[3]] {
                    assert!(
                        point.z > skin || point.y > head.y - 0.14 * k,
                        "{hold:?} {maya} {point}"
                    );
                }
            }
        }
    }

    #[test]
    fn phones_and_cups_reach_the_face_with_the_palm_towards_it() {
        for maya in [false, true] {
            let (head, k) = head(maya);
            for hold in [Hold::Call, Hold::Headphones] {
                let [_, _, wrist, tips, palm] = chain(maya, 0, hold.solve(maya, 0));
                let ear = head + Vec3::new(0.08, 0.015, -0.01) * k;
                let hand = wrist.lerp(tips, 0.6);
                assert!(hand.distance(ear) < 0.12 * k, "{hold:?} {hand} {ear}");
                assert!(hand.x > 0.07 * k, "{hold:?} inside the head: {hand}");
                assert!(palm.x < -0.7, "{hold:?} {palm}");
            }
            // The cup stands five centimetres off the palm.
            let [_, _, wrist, tips, palm] = chain(maya, 0, Hold::Sip.solve(maya, 0));
            let cup = wrist.lerp(tips, 0.54) + palm * 0.05 * k;
            let mouth = head + Vec3::new(0., -0.05, 0.11) * k;
            assert!(cup.distance(mouth) < 0.11 * k, "{cup} {mouth}");
            assert!(cup.z > mouth.z + 0.03 * k, "{cup} inside the face");
        }
    }

    #[test]
    fn a_hand_is_emptied_before_it_picks_up_something_else() {
        let mut grip = Grip::default();
        let mut before = 0.;
        for i in 0..600 {
            let wanted = if i < 200 {
                Activity::Call
            } else {
                Activity::Coffee
            };
            let held = grip.object();
            grip.advance(wanted, 1., 1. / 60.);
            assert!((grip.weight() - before).abs() < 0.04);
            before = grip.weight();
            let now = grip.object();
            assert!(held == now || held == Activity::Rest || now == Activity::Rest);
            if i == 199 {
                assert_eq!((now, grip.weight()), (Activity::Call, 1.));
            }
        }
        assert_eq!(grip.object(), Activity::Coffee);
        for _ in 0..60 {
            grip.advance(Activity::Rest, 1., 1. / 60.);
        }
        assert_eq!(grip.weight(), 0.);
        assert!(grip.limb(true).is_none());
    }

    #[test]
    fn the_watch_crosses_the_chest_instead_of_pointing_ahead() {
        for maya in [false, true] {
            let [shoulder, _, wrist, tips, palm] = chain(maya, 0, Hold::Watch.solve(maya, 0));
            assert!(wrist.x < shoulder.x * 0.5, "{wrist}");
            assert!((tips - wrist).normalize().x < -0.6);
            assert!(palm.y < -0.6, "{palm}");
        }
    }
}
