//! Grounded movement and the gait blend driven by measured world movement.

use bevy_math::{Vec2, Vec3};

use super::collision::{AVATAR_RADIUS, CharacterBody, CollisionMap};
use super::traversal::{StairFlight, StairLinks, stop_at_lift_door};

pub const WALK_SPEED: f32 = 1.62;
pub const JOG_SPEED: f32 = 3.10;
pub const STAIR_SPEED: f32 = 0.90;

/// Inputs to the grounded controller for one simulation step.
pub struct GroundStep<'a> {
    pub colliders: &'a CollisionMap,
    pub characters: &'a [CharacterBody],
    pub floor: u32,
    pub stairs: &'a StairLinks,
    pub intent: Vec2,
    pub running: bool,
    pub lift_doors: f32,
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
            dt,
        } = step;
        if dt <= 0.0 {
            return None;
        }

        let speed = if stairs.is_some() {
            STAIR_SPEED
        } else if running {
            JOG_SPEED
        } else {
            WALK_SPEED
        };
        let intent = intent.normalize_or_zero();
        let acceleration = if intent == Vec2::ZERO { 12.0 } else { 7.5 };
        let turn_factor = if self.velocity.length_squared() > 0.04 {
            0.45 + 0.55 * ((self.velocity.normalize().dot(intent) + 1.0) / 2.0)
        } else {
            1.0
        };
        let desired = intent * speed * turn_factor;
        let change = (desired - self.velocity).clamp_length_max(acceleration * dt);
        self.velocity += change;
        let displacement = self.velocity * dt;
        let (mut x, mut z) = colliders.resolve_with_characters(
            position.x,
            position.z,
            displacement.x,
            displacement.y,
            AVATAR_RADIUS,
            characters,
        );
        z = stop_at_lift_door(x, position.z, z, lift_doors);

        if stairs.is_none() {
            *stairs = stair_links.entering(floor, [position.x, position.z], [x, z]);
        }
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

// Travel equivalents from the source clips, in idle/relaxed/brisk/jog order.
const CLIP_SPEEDS: [f32; 4] = [0.0, 1.3, 1.7, 2.8];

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
}

impl Default for Gait {
    fn default() -> Self {
        Self {
            weights: [1.0, 0.0, 0.0, 0.0],
            phase: 0.0,
        }
    }
}

impl Gait {
    pub fn advance(
        &mut self,
        speed: f32,
        distance: f32,
        dt: f32,
        durations: [f32; 4],
        on_stairs: bool,
    ) {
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
            let cycle_distance = if on_stairs {
                // The source brisk loop contains four steps. Match their cadence
                // to four treads while the controller follows the flight.
                super::traversal::STAIR_TREAD * 4.0
            } else {
                target
                    .iter()
                    .zip(durations)
                    .zip(CLIP_SPEEDS)
                    .map(|((&weight, duration), pace)| weight * duration * pace)
                    .sum::<f32>()
                    / moving
            };
            self.phase = (self.phase + distance / cycle_distance.max(0.1)).rem_euclid(1.0);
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
        let durations = [6.0, 2.0, 1.733, 1.467];
        let mut gait = Gait::default();
        gait.advance(WALK_SPEED, 0.4, 0.25, durations, false);
        assert!(gait.weights[0] < 0.1);
        let phase = gait.phase;
        gait.advance(0.0, 0.0, 0.35, durations, false);
        assert!(gait.weights[0] > 0.98);
        assert_eq!(gait.phase, phase);
    }

    #[test]
    fn transition_to_jog_preserves_the_cycle_and_normalised_blend() {
        let durations = [6.0, 2.0, 1.733, 1.467];
        let mut gait = Gait::default();
        gait.advance(WALK_SPEED, 0.8, 0.5, durations, false);
        let phase = gait.phase;
        gait.advance(2.2, 0.0, 0.1, durations, false);
        assert_eq!(gait.phase, phase);
        assert!(gait.weights[2] > 0.0 && gait.weights[3] > 0.0);
        assert!((gait.weights.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
}
