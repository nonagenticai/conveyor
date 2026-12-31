//! A local gesture towards the device belonging to the current speaker.
//! Both people use the same physical target, viewed from their own eye lines.

use bevy_math::{Vec2, Vec3, Vec3Swizzles};

use super::pulse;

#[derive(Default)]
pub struct Presentation {
    pub eyes: Vec2,
    pub head: Vec2,
    pub chest: f32,
    pub hands: [f32; 2],
    pub direction: Vec2,
}

impl Presentation {
    /// Target relative to the observer's eyes in their +Z forward frame.
    /// The shoulder trails the gaze. The visitor follows the hand a little
    /// later and returns to the speaker before the next reply.
    pub fn advance(&mut self, local: Option<Vec3>, visitor: bool, turn: f32, dt: f32) {
        if local.is_none()
            && self.hands.iter().all(|v| *v < 0.0001)
            && self.chest.abs() < 0.0001
            && self.head.length_squared() < 1e-8
            && self.eyes.length_squared() < 1e-8
        {
            *self = Self::default();
            return;
        }
        let target = local.unwrap_or_default();
        let range = target.xz().length();
        let yaw = target.x.atan2(target.z);
        let pitch = (-target.y).atan2(range);
        // Don't indicate a remote workstation during an aisle encounter.
        // Taper at the edge of comfortable reach to avoid a snap on turns.
        let (max_yaw, max_range) = if visitor { (1.65, 4.5) } else { (2.45, 2.75) };
        let visibility = ((max_yaw - yaw.abs()) * 3.).clamp(0., 1.)
            * ((max_range - range) * 2.).clamp(0., 1.)
            * ((range - 0.3) * 5.).clamp(0., 1.);
        let beat = (turn - 1.6).max(0.) % 17.2;
        let look = visibility
            * if visitor {
                pulse(beat, 1.4, 3.8)
            } else {
                pulse(beat, 0.65, 3.35)
            };
        let reach = if visitor {
            0.
        } else {
            visibility * pulse(beat, 1.12, 3.76)
        };
        let aim = Vec2::new(yaw.clamp(-1.65, 1.65), pitch.clamp(-0.3, 0.5));
        let ease = |rate: f32| 1. - (-rate * dt).exp();
        let chest = if visitor { 0.19 } else { 0.38 };
        self.chest += (aim.x * chest * look - self.chest) * ease(7.);
        self.head += (aim * Vec2::new(0.85 - chest, 0.78) * look - self.head) * ease(14.);
        let residual = aim * look - self.head - Vec2::X * self.chest;
        self.eyes += (residual.clamp_length_max(0.24) - self.eyes) * ease(35.);
        // The left shoulder is on the character's positive X side. Keep
        // the last direction while lowering the hand after an interruption.
        if reach > 0. {
            self.direction = Vec2::new(
                (yaw - self.chest).clamp(-1.72, 1.72),
                (0.25 + target.y).atan2(range).clamp(-0.46, 0.29),
            );
        }
        let side = usize::from(yaw < 0.);
        for (i, hand) in self.hands.iter_mut().enumerate() {
            let weight = if i == side { reach } else { 0. };
            *hand += (weight - *hand) * ease(13.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_points_with_near_hand_and_visitor_looks_later() {
        for sign in [-1., 1.] {
            let mut host = Presentation::default();
            let mut guest = Presentation::default();
            let target = Some(Vec3::new(sign, -0.5, 1.));
            for i in 0..250 {
                let t = i as f32 / 60.;
                host.advance(target, false, t, 1. / 60.);
                guest.advance(target, true, t, 1. / 60.);
                if i == 170 {
                    assert!(host.head.x.abs() > 0.05);
                    assert_eq!(guest.head, Vec2::ZERO);
                }
            }
            let side = usize::from(sign < 0.);
            assert!(host.hands[side] > 0.9);
            assert_eq!(host.hands[1 - side], 0.);
            assert_eq!(guest.hands, [0.; 2]);
            assert!(guest.head.x * sign > 0.4);
            assert!(guest.head.y > 0.);
            host.advance(None, false, 0., 1.);
            assert!(host.hands[side] < 0.001 && host.head.length() < 0.001);
        }
    }

    #[test]
    fn missing_remote_and_behind_devices_leave_the_pose_alone() {
        for device in [None, Some(Vec3::NEG_Z), Some(4. * Vec3::Z)] {
            let mut host = Presentation::default();
            host.advance(device, false, 4., 1.);
            assert_eq!(host.hands, [0.; 2]);
            assert_eq!(host.head, Vec2::ZERO);
        }
    }
}
