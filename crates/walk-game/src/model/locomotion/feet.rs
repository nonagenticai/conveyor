//! Two-link legs for the shipped GLBs. Their shoes are animated siblings
//! of Root, so rotating a thigh alone cannot move its ankle. Solve both
//! chains against the same targets, in metres before the scene's root scale.
use bevy_math::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{Gait, ramp};
use crate::model::seating::SEATED_DROP;
use crate::model::traversal::{STAIR_BOTTOM, STAIR_RISER, STAIR_STEPS, STAIR_TREAD};

#[derive(Clone, Copy, Default)]
pub struct Leg {
    pub thigh: Quat,
    pub calf: Quat,
    pub ankle: Vec3,
    pub shoe: Quat,
}

#[derive(Default)]
pub struct LowerBody {
    pub pelvis: Vec3,
    pub orientation: Quat,
    pub legs: [Leg; 2],
    anchors: [Option<(Vec2, f32)>; 2],
    release: [(Vec2, f32); 2],
}

// Bind-space positions and absolute rotations reconstructed from Root →
// pelvis → thigh → calf and the detached shoes in demo-{sam,maya}.glb.
struct Rig {
    scale: f32,
    pelvis: Vec3,
    tilt: f32,
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
    thigh: Quat,
    calf: Quat,
    shoe: Quat,
}

const SAM: Rig = Rig {
    scale: 1.0581554,
    pelvis: Vec3::new(0., 0.001005, 0.888043),
    tilt: -0.34874,
    hip: Vec3::new(0.104904, 0.883848, -0.011465),
    knee: Vec3::new(0.146634, 0.479346, 0.022123),
    ankle: Vec3::new(0.188491, 0.068754, 0.011379),
    thigh: Quat::from_xyzw(-0.970951, -0.040356, 0.230059, -0.051951),
    calf: Quat::from_xyzw(-0.998617, -0.050707, -0.004083, 0.013237),
    shoe: Quat::from_xyzw(0.852471, 0.018506, 0.004117, 0.522430),
};

const MAYA: Rig = Rig {
    scale: 1.143174,
    pelvis: Vec3::new(0., -0.019785, 0.764813),
    tilt: -0.64348,
    hip: Vec3::new(0.086799, 0.748571, 0.020917),
    knee: Vec3::new(0.124424, 0.407984, 0.044391),
    ankle: Vec3::new(0.153752, 0.061983, 0.022076),
    thigh: Quat::from_xyzw(-0.971791, -0.045670, 0.226795, -0.045823),
    calf: Quat::from_xyzw(-0.998580, -0.042366, 0.005116, 0.031894),
    shoe: Quat::from_xyzw(0.859049, 0.044089, 0.028836, 0.509175),
};

pub struct Step<'a> {
    pub gait: &'a Gait,
    pub maya: bool,
    pub position: Vec2,
    pub yaw: f32,
    pub sit: f32,
    pub pivot: [f32; 2],
    pub idle_shift: f32,
    pub stairs: bool,
}

// The controller rides a continuous ramp. The rendered tread tops sit
// half a riser above each step's lower edge. Round only the narrow region
// around a lip to avoid popping during pivots and diagonal approaches.
fn tread_height(index: f32) -> f32 {
    let count = STAIR_STEPS as f32;
    let edge = index.round().clamp(0., count);
    let below = (edge - 0.5).max(0.);
    let above = (edge + 0.5).min(count);
    below + (above - below) * ramp(index - edge, -0.09, 0.09)
}

// Infer both contact positions from the measured stride. Each stays fixed
// in world space while walking straight. Raise the foot before climbing a
// riser and hold it above the edge longer on the way down.
fn stair_lift(step: &Step<'_>, point: Vec2, u: f32, heading: Vec2, moving: f32) -> f32 {
    let root = (step.position.y - STAIR_BOTTOM) / STAIR_TREAD;
    let current = root + heading.rotate(point).y / STAIR_TREAD;
    let stride = heading.x * step.gait.stride * moving / STAIR_TREAD;
    let start = current - stride * ramp(u, 0., 1.);
    let from = tread_height(start);
    let to = tread_height(start + stride);
    let transfer = if to > from {
        ramp(u, 0., 0.60)
    } else {
        ramp(u, 0.40, 1.)
    };
    let support = from + (to - from) * transfer;
    (support - root.clamp(0., STAIR_STEPS as f32)) * STAIR_RISER
}

fn mirrored(q: Quat, sign: f32) -> Quat {
    Quat::from_xyzw(q.x, q.y * sign, q.z * sign, q.w).normalize()
}

impl LowerBody {
    pub fn solve(&mut self, step: Step<'_>) {
        let rig = if step.maya { &MAYA } else { &SAM };
        let gait = step.gait;
        let moving = (1. - gait.weights[0]) * (1. - step.sit);
        let jog = if step.stairs { 0. } else { gait.weights[3] };
        let phase = (gait.phase - 7. / 52.) * 2.;
        let beat = phase * TAU;
        let turn = Quat::from_rotation_y(-0.10 * beat.sin() * moving);
        let pelvis_rotation = turn * Quat::from_rotation_x(rig.tilt);
        self.orientation = Quat::from_rotation_x(FRAC_PI_2) * pelvis_rotation;
        // Shift toward the supporting leg during a standing turn.
        let support = (step.pivot[1] - step.pivot[0]) * (1. - step.sit);
        let sway =
            0.033 * support + 0.023 * step.idle_shift - (0.036 - 0.022 * jog) * beat.cos() * moving;
        let mut drop = moving * (0.027 + 0.052 * beat.sin().powi(2))
            + jog * (0.059 - 0.108 * beat.sin().powi(2));
        let thigh = rig.knee - rig.hip;
        let shin = rig.ankle - rig.knee;
        let reach = thigh.length() + shin.length() - 0.004;
        let heading = Vec2::from_angle(-step.yaw);
        let mut hips = [Vec3::ZERO; 2];
        for (i, hip) in hips.iter_mut().enumerate() {
            let sign = if i == 0 { 1. } else { -1. };
            *hip = turn * Vec3::new(sign * rig.hip.x, rig.hip.y, rig.hip.z) + Vec3::X * sway;
            // t zero is mid-stance. During support the sole travels
            // backwards at exactly the controller's pace. During flight the
            // smoothstep adds one full stride with zero endpoint velocity.
            let t = (phase + 0.5 * i as f32 + 0.5).rem_euclid(1.);
            let half = 0.275 - 0.125 * jog;
            let u = ((t - half) / (1. - 2. * half)).clamp(0., 1.);
            let flight = (std::f32::consts::PI * u).sin().max(0.);
            let travel = gait.stride * (ramp(u, 0., 1.) - t) - 0.135 * jog * flight * flight;
            let width = 0.111 - moving * (0.041 + 0.015 * jog);
            let mut point = Vec2::new(sign * width, travel * moving);
            // Maintain a world-space anchor during flat contact, including
            // gentle turns and changes in speed. Release on pivots, stops,
            // teleports and stair transitions.
            let mut twist = 0.;
            if moving <= 0.85 || step.stairs {
                self.anchors[i] = None;
                self.release[i] = (Vec2::ZERO, 0.);
            } else if t <= half || t >= 1. - half {
                let (anchor, yaw) = *self.anchors[i]
                    .get_or_insert((step.position + heading.rotate(point), step.yaw));
                let local = Vec2::new(heading.x, -heading.y).rotate(anchor - step.position);
                let angle = yaw - step.yaw;
                // Keep the sole facing its landing direction while the hips
                // rotate. Limit knee torsion on tight corners and reversals.
                if local.distance(point) < 0.12 && sign * local.x > 0.025 {
                    twist = angle.sin().atan2(angle.cos()).clamp(-0.45, 0.45);
                    self.release[i] = (local - point, twist);
                    point = local;
                } else {
                    self.anchors[i] = None;
                    self.release[i] = (Vec2::ZERO, 0.);
                }
            } else {
                // Carry the contact correction through toe-off. Release
                // before mid-swing so the next heel strike is unconstrained.
                self.anchors[i] = None;
                let weight = 1. - ramp(u, 0., 0.5);
                point += self.release[i].0 * weight;
                twist = self.release[i].1 * weight;
            }
            // Recover heel first, then extend the knee and present the heel.
            let early = 1. - ramp(u, 0.23, 0.68);
            let pitch = moving
                * flight
                * if step.stairs {
                    0.12 * early - 0.04
                } else {
                    (0.53 + 0.83 * jog) * early - 0.19
                };
            let lift = if step.stairs {
                stair_lift(&step, point, u, heading, moving) + moving * flight * 0.092
            } else {
                moving * flight * (0.055 + early * (0.09 + 0.29 * jog))
            } + step.pivot[i] * 0.045 * (1. - step.sit);
            let leg = &mut self.legs[i];
            leg.shoe = Quat::from_rotation_y(twist)
                * Quat::from_rotation_x(pitch)
                * mirrored(rig.shoe, sign);
            leg.ankle = Vec3::new(
                point.x / rig.scale,
                rig.ankle.y + (lift + SEATED_DROP * step.sit) / rig.scale,
                rig.ankle.z + point.y / rig.scale + step.sit * thigh.length(),
            );
            // Lower the shared hip only as far as the longer reach requires.
            let delta = *hip - leg.ankle;
            let vertical = (reach * reach - delta.x * delta.x - delta.z * delta.z)
                .max(0.)
                .sqrt();
            drop = drop.max(delta.y - vertical);
        }
        self.pelvis = rig.pelvis + Vec3::new(sway, 0., -drop);
        for (i, leg) in self.legs.iter_mut().enumerate() {
            let sign = if i == 0 { 1. } else { -1. };
            let hip = hips[i] - Vec3::Y * drop;
            let target = leg.ankle - hip;
            let axis = target.normalize();
            let pole = Vec3::new(sign * 0.075, 0., 1.);
            let forward = (pole - axis * pole.dot(axis)).normalize();
            let along = (thigh.length_squared() - shin.length_squared() + target.length_squared())
                / (2. * target.length());
            let bend = (thigh.length_squared() - along * along).max(0.).sqrt();
            let knee = hip + axis * along + forward * bend;
            let reflect = Vec3::new(sign, 1., 1.);
            let upper =
                Quat::from_rotation_arc((thigh * reflect).normalize(), (knee - hip).normalize())
                    * mirrored(rig.thigh, sign);
            let lower = Quat::from_rotation_arc(
                (shin * reflect).normalize(),
                (leg.ankle - knee).normalize(),
            ) * mirrored(rig.calf, sign);
            leg.thigh = pelvis_rotation.inverse() * upper;
            leg.calf = upper.inverse() * lower;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::locomotion::{JOG_SPEED, WALK_SPEED};

    fn pose(gait: &Gait, maya: bool, z: f32, sit: f32) -> Step<'_> {
        Step {
            gait,
            maya,
            position: Vec2::Y * z,
            yaw: 0.,
            sit,
            pivot: [0.; 2],
            idle_shift: 0.,
            stairs: false,
        }
    }

    #[test]
    fn stair_support_matches_rendered_treads_and_landings() {
        for i in 0..STAIR_STEPS {
            let centre = i as f32 + 0.5;
            assert_eq!(tread_height(centre - 0.35), centre);
            assert_eq!(tread_height(centre + 0.35), centre);
        }
        assert_eq!(tread_height(-0.2), 0.);
        assert_eq!(tread_height(STAIR_STEPS as f32 + 0.2), STAIR_STEPS as f32);
    }

    #[test]
    fn stair_feet_stay_on_their_treads_and_clear_the_next_riser() {
        for (maya, rig) in [(true, &MAYA), (false, &SAM)] {
            for sign in [-1_f32, 1.] {
                let mut gait = Gait::default();
                gait.advance(super::super::STAIR_SPEED, 0., 1., true);
                let mut body = LowerBody::default();
                for tick in 0..=100 {
                    let t = tick as f32 / 100.;
                    gait.phase = 7. / 52. + (t - 0.5) * 0.5;
                    let root = 9.5 + sign * 2. * t;
                    let mut step = pose(&gait, maya, STAIR_BOTTOM + root * STAIR_TREAD, 0.);
                    step.stairs = true;
                    step.yaw = if sign < 0. { std::f32::consts::PI } else { 0. };
                    body.solve(step);
                    let ankle = body.legs[0].ankle;
                    let height = root * STAIR_RISER + (ankle.y - rig.ankle.y) * rig.scale;
                    if tick <= 27 || tick >= 73 {
                        let tread = if tick <= 27 { 9.5 } else { 9.5 + 2. * sign };
                        assert!((height - tread * STAIR_RISER).abs() < 0.001);
                        let z = root * STAIR_TREAD + sign * (ankle.z - rig.ankle.z) * rig.scale;
                        assert!((z - tread * STAIR_TREAD).abs() < 0.001);
                    }
                    if tick == 50 {
                        assert!(height > (9.5 + 2. * sign.max(0.)) * STAIR_RISER);
                    }
                    assert!(
                        body.legs
                            .iter()
                            .all(|l| l.thigh.is_normalized() && l.calf.is_normalized())
                    );
                }
            }
        }
    }

    #[test]
    fn planted_shoe_holds_heading_across_yaw_wrap_then_releases() {
        for (maya, rig) in [(true, &MAYA), (false, &SAM)] {
            let mut gait = Gait::default();
            gait.advance(WALK_SPEED, 0., 1., false);
            gait.phase = 7. / 52. + 0.25;
            let mut body = LowerBody::default();
            let world_shoe = |body: &LowerBody, yaw| Quat::from_rotation_y(yaw) * body.legs[0].shoe;
            let mut step = pose(&gait, maya, 0., 0.);
            step.yaw = 3.04;
            body.solve(step);
            let initial = world_shoe(&body, 3.04);
            let mut step = pose(&gait, maya, 0., 0.);
            step.yaw = -3.04;
            body.solve(step);
            assert!(world_shoe(&body, -3.04).angle_between(initial) < 0.002);
            gait.phase = 7. / 52.;
            body.solve(pose(&gait, maya, 0., 0.));
            let swing = body.legs[0].shoe * rig.shoe.inverse();
            assert!(swing.y.abs() < 1e-5);
        }
    }

    #[test]
    fn pivot_shifts_hips_away_from_the_lifted_foot() {
        let gait = Gait::default();
        for side in 0..2 {
            let mut body = LowerBody::default();
            let mut step = pose(&gait, false, 0., 0.);
            step.pivot[side] = 1.;
            body.solve(step);
            assert!(body.pelvis.x * body.legs[side].ankle.x < 0.);
            assert_eq!(body.legs[1 - side].ankle.y, SAM.ankle.y);
        }
    }

    #[test]
    fn stance_stays_in_world_space_and_jog_recovers_the_rear_heel() {
        for (speed, maya) in [(1.05, true), (WALK_SPEED, false), (JOG_SPEED, false)] {
            let rig = if maya { &MAYA } else { &SAM };
            let mut gait = Gait::default();
            let mut body = LowerBody::default();
            let mut previous: Option<f32> = None;
            let mut contacts = 0;
            let mut recovery = 0_f32;
            for frame in 0..240 {
                gait.advance(speed, speed / 60., 1. / 60., false);
                let z = speed * frame as f32 / 60.;
                body.solve(pose(&gait, maya, z, 0.));
                let shoe = body.legs[0].ankle;
                if frame > 60 && body.anchors[0].is_some() {
                    let foot = z + shoe.z * rig.scale;
                    if let Some(last) = previous {
                        assert!((foot - last).abs() < 1e-5);
                        contacts += 1;
                    }
                    previous = Some(foot);
                } else {
                    previous = None;
                }
                if shoe.z < -0.15 {
                    recovery = recovery.max(shoe.y - rig.ankle.y);
                }
                assert!(shoe.y >= rig.ankle.y && shoe.x > 0.);
                assert!(
                    body.legs
                        .iter()
                        .all(|l| l.thigh.is_normalized() && l.calf.is_normalized())
                );
            }
            assert!(contacts > 40);
            assert!(recovery > if speed == JOG_SPEED { 0.22 } else { 0.045 });
        }
    }

    #[test]
    fn toe_off_and_heel_strike_alternate_with_flat_support() {
        for (maya, rig) in [(true, &MAYA), (false, &SAM)] {
            let mut gait = Gait::default();
            gait.advance(WALK_SPEED, 0., 1., false);
            let mut body = LowerBody::default();
            for side in 0..2 {
                for (offset, direction) in [(-0.1, 1.), (0.1, -1.)] {
                    gait.phase = 7. / 52. + 0.25 * side as f32 + 0.5 * offset;
                    body.solve(pose(&gait, maya, 0., 0.));
                    let sign = if side == 0 { 1. } else { -1. };
                    let roll = body.legs[side].shoe * mirrored(rig.shoe, sign).inverse();
                    assert!(direction * roll.x > 0.05);
                    assert!(
                        body.legs[1 - side]
                            .shoe
                            .angle_between(mirrored(rig.shoe, -sign))
                            < 0.001
                    );
                }
            }
        }
    }

    #[test]
    fn sitting_keeps_shoes_grounded_through_both_rig_scales() {
        for (maya, rig) in [(true, &MAYA), (false, &SAM)] {
            let mut body = LowerBody::default();
            for frame in 0..=60 {
                let sit = frame as f32 / 60.;
                body.solve(pose(&Gait::default(), maya, 0., sit));
                for leg in body.legs {
                    assert!(
                        ((leg.ankle.y - rig.ankle.y) * rig.scale - SEATED_DROP * sit).abs() < 1e-5
                    );
                    assert!(leg.calf.is_normalized());
                }
            }
            assert!(body.legs[0].ankle.z > 0.34);
        }
    }
}
