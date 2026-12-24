//! Grounded movement and the gait blend driven by measured world movement.

use bevy_math::{Vec2, Vec3};

use super::collision::{AVATAR_RADIUS, CharacterBody, CollisionMap};
use super::traversal::{Shaft, StairFlight, StairLinks};

pub const WALK_SPEED: f32 = 1.62;
pub const JOG_SPEED: f32 = 3.10;
pub const STAIR_SPEED: f32 = 0.90;

pub const STICK_DEAD_ZONE: f32 = 0.14;
pub const STICK_JOG_START: f32 = 0.76;

/// Radial input in pad radii. A broad walking band makes it possible to
/// hold a steady pace around furniture. Only the outer edge asks for a jog.
pub fn thumbstick(offset: Vec2) -> Vec2 {
    let radius = offset.length();
    let walk = WALK_SPEED / JOG_SPEED;
    let pace = walk * ((radius - STICK_DEAD_ZONE) / (0.56 - STICK_DEAD_ZONE)).clamp(0., 1.)
        + (1. - walk) * ((radius - STICK_JOG_START) / (1. - STICK_JOG_START)).clamp(0., 1.);
    offset.normalize_or_zero() * pace
}

/// Inputs to the grounded controller for one simulation step.
pub struct GroundStep<'a> {
    pub colliders: &'a CollisionMap,
    pub characters: &'a [CharacterBody],
    pub floor: u32,
    pub stairs: &'a StairLinks,
    /// Magnitude requests a fraction of the selected pace.
    pub intent: Vec2,
    pub running: bool,
    /// How far the main lift's leaves are open (0 closed .. 1 open).
    pub lift_doors: f32,
    /// How far the Kata tower lift's leaves are open.
    pub kata_doors: f32,
    pub dt: f32,
}

/// Motion resolved against the current floor and its occupants.
#[derive(Debug, Default)]
pub struct GroundMotion {
    velocity: Vec2,
    /// Actual speed after collision, in world units per second.
    pub speed: f32,
    /// Actual displacement in the latest step, in the x/z plane.
    pub direction: Vec2,
    /// Normalized input direction, before collision.
    pub intent: Vec2,
}

impl GroundMotion {
    /// Advances the body and its stair support. Returns the new floor when a flight lands.
    pub fn step(
        &mut self,
        position: &mut Vec3,
        stairs: &mut Option<StairFlight>,
        step: GroundStep<'_>,
    ) -> Option<u32> {
        let GroundStep {
            colliders,
            characters,
            floor,
            stairs: stair_links,
            intent,
            running,
            lift_doors,
            kata_doors,
            dt,
        } = step;
        if dt <= 0.0 {
            return None;
        }

        let mut speed = intent.length().min(1.) * if running { JOG_SPEED } else { WALK_SPEED };
        if stairs.is_some() {
            speed = speed.min(STAIR_SPEED);
        }
        let intent = intent.normalize_or_zero();
        self.velocity = steer_velocity(self.velocity, intent, speed, dt);
        let displacement = self.velocity * dt;
        // A flight has its own rail bounds. The departure floor stays
        // loaded until landing, but its planar solids (notably the S2
        // guard above the S1 exit) must not extend down the stairwell.
        let (mut x, z) = if stairs.is_some() {
            (position.x + displacement.x, position.z + displacement.y)
        } else {
            let (x, z) = colliders.resolve_with_characters(
                position.x,
                position.z,
                displacement.x,
                displacement.y,
                AVATAR_RADIUS,
                characters,
            );
            let z = Shaft::Main.stop_at_lift_door(x, position.z, z, lift_doors);
            let z = Shaft::Kata.stop_at_lift_door(x, position.z, z, kata_doors);
            *stairs = stair_links.entering(floor, [position.x, position.z], [x, z]);
            (x, z)
        };
        let landing = if let Some(flight) = *stairs {
            let rails = walk_stairs::rails(AVATAR_RADIUS);
            x = x.clamp(*rails.start(), *rails.end());
            position.y = flight.support_y(z);
            flight.landing(z)
        } else {
            None
        };
        if landing.is_some() {
            *stairs = None;
        }

        self.direction = Vec2::new(x - position.x, z - position.z);
        self.velocity = self.direction / dt;
        self.speed = self.velocity.length();
        self.intent = intent;
        position.x = x;
        position.z = z;
        landing.filter(|&level| level != floor)
    }
}

/// Shed momentum before pushing off in a new direction. A hard reverse
/// should have the same stopping distance as releasing the controls.
fn steer_velocity(velocity: Vec2, intent: Vec2, speed: f32, dt: f32) -> Vec2 {
    let alignment = if velocity.length_squared() > 0.04 {
        velocity.normalize().dot(intent)
    } else {
        1.0
    };
    let turn_factor = 0.45 + 0.55 * ((alignment + 1.0) / 2.0);
    let desired = intent * speed * turn_factor;
    let braking = intent == Vec2::ZERO || alignment < -0.5;
    let acceleration = if braking { 12.0 } else { 7.5 };
    velocity + (desired - velocity).clamp_length_max(acceleration * dt)
}

pub mod feet;

/// Stop the shoulder camera at the obstruction this frame and ease out once there is room.
pub fn recover_boom_distance(previous: f32, clear: f32, dt: f32) -> f32 {
    if previous >= clear {
        return clear;
    }
    clear + (previous - clear) * (-15.0 * dt).exp()
}

#[derive(Debug)]
pub struct Gait {
    pub weights: [f32; 4],
    pub phase: f32,
    pub stride: f32,
}

impl Default for Gait {
    fn default() -> Self {
        Self {
            weights: [1.0, 0.0, 0.0, 0.0],
            phase: 0.0,
            stride: 1.1,
        }
    }
}

impl Gait {
    pub fn advance(&mut self, speed: f32, distance: f32, dt: f32, on_stairs: bool) {
        let moving = ramp(speed, 0.06, 0.52);
        let (brisk, jog) = if on_stairs {
            (1.0, 0.0)
        } else {
            (ramp(speed, 1.1, 1.72), ramp(speed, 1.75, 2.8))
        };
        let target = [
            1.0 - moving,
            moving * (1.0 - brisk),
            moving * brisk * (1.0 - jog),
            moving * jog,
        ];
        let blend = 1.0 - (-15.0 * dt).exp();
        for (weight, target) in self.weights.iter_mut().zip(target) {
            *weight += (target - *weight) * blend;
        }
        if moving > 0.0 {
            // One same-foot stride. Shorten slow approaches and avoid the
            // split stance of the source jog. Each clip spans two strides.
            self.stride = if on_stairs {
                2. * super::traversal::STAIR_TREAD
            } else {
                0.85 + 0.53 * ramp(speed, 0.25, 1.65) + 0.66 * jog
            };
            self.phase = (self.phase + distance / (2. * self.stride)).rem_euclid(1.);
        }
    }
}

fn ramp(value: f32, start: f32, end: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_has_a_dead_zone_walk_band_and_bounded_jog() {
        for dir in [Vec2::X, -Vec2::Y, Vec2::new(0.6, -0.8)] {
            let speed = |radius: f32| thumbstick(dir * radius).dot(dir) * JOG_SPEED;
            assert_eq!(speed(0.12), 0.);
            assert!(speed(0.3) > 0. && speed(0.3) < WALK_SPEED);
            for r in [0.57, 0.68, 0.75] {
                assert!((speed(r) - WALK_SPEED).abs() < 0.001);
            }
            assert!(speed(0.9) > WALK_SPEED && speed(0.9) < JOG_SPEED);
            assert!(thumbstick(dir * 3.).abs_diff_eq(dir, 0.001));
        }
    }

    #[test]
    fn manual_stairs_clear_the_departure_guard_at_both_rails_and_centre() {
        use crate::model::{
            building::{Building, LEVELS},
            traversal::{STAIR_BOTTOM, STAIR_TOP, floor_base},
        };
        let stairs = Building::load().stairs;
        let rails = walk_stairs::rails(AVATAR_RADIUS);
        for floor in 0..LEVELS {
            let mut colliders = CollisionMap::default();
            colliders.solids.extend(stairs.landing_solids(floor));
            for x in [
                *rails.start(),
                (*rails.start() + *rails.end()) / 2.,
                *rails.end(),
            ] {
                for (mouth, direction, target) in [
                    (STAIR_TOP, -1., (floor + 1 < LEVELS).then_some(floor + 1)),
                    (STAIR_BOTTOM, 1., floor.checked_sub(1)),
                ] {
                    let mut pos = Vec3::new(x, floor_base(floor), mouth - direction * 0.5);
                    let mut flight = None;
                    let mut motion = GroundMotion::default();
                    let mut arrived = None;
                    for _ in 0..480 {
                        arrived = motion.step(
                            &mut pos,
                            &mut flight,
                            GroundStep {
                                colliders: &colliders,
                                characters: &[],
                                floor,
                                stairs: &stairs,
                                intent: Vec2::Y * direction,
                                running: false,
                                lift_doors: 0.,
                                kata_doors: 0.,
                                dt: 1. / 60.,
                            },
                        );
                        if arrived.is_some() {
                            break;
                        }
                    }
                    assert_eq!(arrived, target, "floor {floor}, x {x}, mouth {mouth}");
                    assert!(flight.is_none());
                    assert!((pos.y - floor_base(target.unwrap_or(floor))).abs() < 1e-5);
                    if target.is_none() {
                        assert!((mouth - pos.z) * direction >= AVATAR_RADIUS);
                    }
                }
            }
        }
    }

    #[test]
    fn reversing_a_jog_brakes_before_the_next_push_off() {
        for hz in [30, 60, 120] {
            let dt = 1.0 / hz as f32;
            let mut velocity = Vec2::X * JOG_SPEED;
            let mut overshoot = 0.;
            for _ in 0..hz {
                velocity = steer_velocity(velocity, -Vec2::X, JOG_SPEED, dt);
                overshoot += velocity.x.max(0.) * dt;
            }
            assert!((0.33..0.42).contains(&overshoot));
            assert_eq!(velocity, -Vec2::X * JOG_SPEED);
        }
    }

    #[test]
    fn the_camera_retracts_immediately_and_recovers_at_the_same_rate_across_frame_rates() {
        assert_eq!(recover_boom_distance(3.0, 0.6, 1.0 / 60.0), 0.6);
        let at_30_fps = recover_boom_distance(0.6, 3.0, 1.0 / 30.0);
        let halfway = recover_boom_distance(0.6, 3.0, 1.0 / 60.0);
        let at_60_fps = recover_boom_distance(halfway, 3.0, 1.0 / 60.0);
        assert!(0.6 < halfway && halfway < at_60_fps && at_60_fps < 3.0);
        assert!((at_30_fps - at_60_fps).abs() < 1e-5);
        assert_eq!(recover_boom_distance(at_60_fps, 0.0, 1.0 / 60.0), 0.0);
    }

    #[test]
    fn stopping_releases_the_gait_and_holds_foot_phase() {
        let mut gait = Gait::default();
        gait.advance(WALK_SPEED, 0.4, 0.25, false);
        assert!(gait.weights[0] < 0.1);
        let phase = gait.phase;
        gait.advance(0.0, 0.0, 0.35, false);
        assert!(gait.weights[0] > 0.98);
        assert_eq!(gait.phase, phase);
    }

    #[test]
    fn transition_to_jog_preserves_the_cycle_and_normalised_blend() {
        let mut gait = Gait::default();
        gait.advance(WALK_SPEED, 0.8, 0.5, false);
        let phase = gait.phase;
        gait.advance(2.2, 0.0, 0.1, false);
        assert_eq!(gait.phase, phase);
        assert!(gait.weights[2] > 0.0 && gait.weights[3] > 0.0);
        assert!((gait.weights.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
}
