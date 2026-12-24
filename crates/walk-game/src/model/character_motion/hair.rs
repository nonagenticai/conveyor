//! Two damped bends for the tied hair. The upper cards follow the head;
//! the loose ends lag farther and settle against the moving shoulders. The tie carries a
//! lateral counter-sway while the tip adds a walk-locked second harmonic (#3527 BGG.4).
use bevy_math::{Quat, Vec2};

#[derive(Default)]
struct Bend {
    angle: Vec2,
    velocity: Vec2,
}

impl Bend {
    fn step(&mut self, goal: Vec2, frequency: f32, dt: f32) {
        let acceleration =
            (goal - self.angle) * frequency * frequency - self.velocity * (1.25 * frequency);
        self.velocity += acceleration * dt;
        self.angle += self.velocity * dt;
    }

    fn rotation(&self) -> Quat {
        // Keep the tip outside the back even on a sudden stop.
        Quat::from_rotation_z(self.angle.x.clamp(-0.31, 0.31))
            * Quat::from_rotation_x(self.angle.y.clamp(-0.018, 0.18))
    }
}

#[derive(Default)]
pub struct Tail {
    yaw: Option<f32>,
    tie: Bend,
    tip: Bend,
}

impl Tail {
    pub fn advance(&mut self, yaw: f32, pace: f32, phase: f32, dt: f32) {
        if dt <= 0. {
            return;
        }
        let delta = yaw - self.yaw.replace(yaw).unwrap_or(yaw);
        // No impulse from crossing the yaw seam or resuming a suspended tab.
        if dt > 0.2 {
            self.tie = Bend::default();
            self.tip = Bend::default();
            return;
        }
        let turn = delta.sin().atan2(delta.cos()) / dt;
        let walk = (pace / 1.25).clamp(0., 1.);
        let counter = -0.022 * turn.clamp(-4., 4.) * walk;
        let sway = 0.054 * turn.clamp(-4., 4.)
            + walk * (0.11 * phase.sin() + 0.032 * (phase * 2.).cos())
            + counter;
        let lift = 0.24 * sway.abs()
            + walk * (0.075 - 0.052 * (phase * 2.).cos() + 0.018 * (phase * 3.).sin());
        let target = Vec2::new(sway, lift);
        // Bound the integration step on slow WebGL frames. Neither joint
        // rewrites the shared mesh or allocates per-frame vertex buffers.
        let steps = (dt * 120.).ceil() as usize;
        for _ in 0..steps {
            let h = dt / steps as f32;
            self.tie.step(target * 0.6, 22., h);
            let tip_goal = Vec2::new(
                self.tie.angle.x * 1.8 + 0.004 * turn.clamp(-4., 4.),
                self.tie.angle.y * 1.8,
            );
            self.tip.step(tip_goal, 14., h);
        }
    }

    pub fn upper(&self) -> Quat {
        self.tie.rotation()
    }
    pub fn lower(&self) -> Quat {
        self.tip.rotation()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn loose_end_lags_the_tie_then_settles() {
        for hz in [30, 60, 120] {
            let mut tail = Tail::default();
            let dt = 1. / hz as f32;
            tail.advance(0., 0., 0., dt);
            for i in 1..=hz / 15 {
                tail.advance(i as f32 * dt * 3., 0., 0., dt);
            }
            assert!(tail.tie.angle.x > tail.tip.angle.x && tail.tip.angle.x > 0.);
            for i in hz / 15 + 1..=hz / 2 {
                tail.advance(i as f32 * dt * 3., 0., 0., dt);
            }
            assert!(tail.tip.angle.x > 0.16 && tail.tip.angle.x < 0.2);
            for _ in 0..hz {
                tail.advance(1.5, 0., 0., dt);
            }
            assert!(tail.tie.angle.length() < 0.001 && tail.tip.angle.length() < 0.001);
        }
    }

    #[test]
    fn heading_wrap_and_hitches_do_not_whip_the_tail() {
        let mut tail = Tail::default();
        tail.advance(PI - 0.001, 0., 0., 0.02);
        tail.advance(-PI + 0.001, 0., 0., 0.02);
        assert!(tail.tie.angle.x > 0. && tail.tie.angle.x < 0.001);
        tail.advance(1., 1., 0., 1.);
        assert_eq!(tail.upper(), Quat::IDENTITY);
        assert_eq!(tail.lower(), Quat::IDENTITY);
    }

    #[test]
    fn lateral_counter_sway_and_tip_harmonic_keep_the_bounds() {
        let mut tail = Tail::default();
        let mut slow = Tail::default();
        let mut extent = [0_f32; 2];
        for i in 0..240 {
            let dt = 1. / 60.;
            let t = i as f32 * dt;
            // A sustained turn while walking must keep the lateral angle inside the clamp.
            tail.advance(t * 2.2, 1.25, t * 7., dt);
            slow.advance(t * 2.2, 1.25, t * 7., dt * 0.5);
            let lateral = tail.tip.angle.x;
            extent[0] = extent[0].min(lateral);
            extent[1] = extent[1].max(lateral);
            assert!(lateral.abs() <= 0.31, "lateral sway stays clamped");
            assert!(tail.tip.angle.y.abs() <= 0.18, "tip lift stays clamped");
        }
        // The second harmonic varies the walk sway rather than freezing it at one sign.
        assert!(extent[0] < -0.05 && extent[1] > 0.05);
    }

    #[test]
    fn walking_sways_in_both_directions_without_turning() {
        let mut tail = Tail::default();
        let mut extent = [0_f32; 2];
        for i in 0..180 {
            tail.advance(0., 1.25, i as f32 * 0.1, 1. / 60.);
            extent[0] = extent[0].min(tail.tip.angle.x);
            extent[1] = extent[1].max(tail.tip.angle.x);
        }
        assert!(extent[0] < -0.07 && extent[1] > 0.07);
    }
}
