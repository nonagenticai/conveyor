//! Timing for social turns. These never move a body or change its task.

use bevy_ecs::component::Component;

/// Wait for a stable, visible neighbour. A brief pass across the boundary
/// between two desks should not start a chain of overlapping waves.
pub struct Welcome<T> {
    candidate: Option<T>,
    dwell: f32,
    cooldown: f32,
    owner: Option<T>,
}

impl<T> Default for Welcome<T> {
    fn default() -> Self {
        Self {
            candidate: None,
            owner: None,
            dwell: 0.,
            cooldown: 0.,
        }
    }
}

impl<T: Copy + Eq> Welcome<T> {
    pub fn advance(&mut self, nearest: Option<T>, dt: f32) -> Option<T> {
        self.cooldown = (self.cooldown - dt).max(0.);
        if self.candidate != nearest {
            self.dwell = 0.;
            self.candidate = nearest;
        }
        let id = nearest?;
        self.dwell += dt;
        if self.dwell < 0.2 || (self.cooldown > 0. && self.owner != nearest) {
            return None;
        }
        Some(id)
    }

    /// Called only on a real greeting edge. A colleague who already greeted
    /// the visitor will not delay a new neighbour's response.
    pub fn started(&mut self) {
        self.owner = self.candidate;
        self.cooldown = 0.9;
    }
}

#[derive(Component, Default)]
pub struct Turn {
    velocity: f32,
}

impl Turn {
    /// Lead with the eyes while the body gathers momentum. Shortest-arc
    /// steering crosses ±π continuously, even when the visitor walks behind.
    pub fn advance(&mut self, yaw: f32, target: f32, seated: bool, dt: f32) -> f32 {
        if dt <= 0. {
            return yaw;
        }
        let delta = target - yaw;
        let mut angle = delta.sin().atan2(delta.cos());
        if angle.abs() > 3. && self.velocity.abs() > 0.1 {
            angle = angle.abs().copysign(self.velocity);
        }
        let limit = if seated { 3.4 } else { 4.8 };
        let desired = (angle * 7.).clamp(-limit, limit);
        let acceleration = if seated { 16. } else { 24. };
        self.velocity += (desired - self.velocity).clamp(-acceleration * dt, acceleration * dt);
        let step = self.velocity * dt;
        if step.abs() >= angle.abs() && step * angle >= 0. {
            self.velocity = 0.;
            yaw + angle
        } else {
            yaw + step
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn fleeting_neighbours_do_not_wave_and_a_greeting_has_priority() {
        let mut welcome = Welcome::default();
        for n in 0..10 {
            assert_eq!(welcome.advance(Some(n), 0.1), None);
        }
        assert_eq!(welcome.advance(Some(9), 0.1), Some(9));
        welcome.started();
        assert_eq!(welcome.advance(Some(9), 0.1), Some(9));
        for _ in 0..6 {
            assert_eq!(welcome.advance(Some(2), 0.1), None);
        }
        assert_eq!(welcome.advance(None, 0.1), None);
        assert_eq!(welcome.advance(Some(2), 0.1), None);
        assert_eq!(welcome.advance(Some(2), 0.1), Some(2));
    }

    #[test]
    fn pivots_ease_into_a_half_turn_and_settle_across_the_yaw_seam() {
        for dt in [1. / 60., 1. / 30., 0.1] {
            for seated in [false, true] {
                let mut turn = Turn::default();
                let mut yaw = 0.;
                for i in 0..(2. / dt) as usize {
                    let target = if i == 0 { PI - 0.01 } else { -PI + 0.01 };
                    let next = turn.advance(yaw, target, seated, dt);
                    assert!(next >= yaw - 1e-5);
                    assert!((next - yaw) / dt <= if seated { 3.401 } else { 4.801 });
                    if i == 0 {
                        assert!(next <= 24.01 * dt * dt);
                    }
                    yaw = next;
                }
                assert!((yaw - PI - 0.01).abs() < 0.002);
            }
        }
    }
}
