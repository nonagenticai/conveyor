//! Local performance only. Neither a gesture nor a trip to a chair indicates job status.
use super::collision::{COLLEAGUE_RADIUS, CollisionMap};
use super::seating::{PlayerSeat, SeatAssignment, SeatingPhase};
use bevy_ecs::component::Component;
use bevy_math::Vec2;

#[derive(Component)]
pub struct FloorRoutine {
    pub stride: Vec2,
    pub greeting: f32,
    pub welcoming: bool,
    home: Vec2,
    seed: usize,
    elapsed: f32,
    dwell: f32,
    near_for: f32,
    greeted: bool,
    inspecting: bool,
}

impl FloorRoutine {
    pub fn new(home: Vec2, seed: usize) -> Self {
        Self {
            stride: Vec2::ZERO,
            greeting: 0.,
            welcoming: false,
            home,
            seed,
            elapsed: 0.,
            dwell: 0.,
            near_for: 0.,
            greeted: false,
            inspecting: false,
        }
    }

    /// Keep a little hysteresis so walking along the edge of a group doesn't
    /// produce a repeated wave. Only the person being approached acknowledges us.
    pub fn notice(&mut self, distance: f32, approached: bool, dt: f32) {
        self.elapsed += dt;
        if distance > 4.2 {
            self.greeted = false;
        }
        if approached && !self.greeted && distance < 3.0 {
            self.greeted = true;
            self.welcoming = true;
            self.near_for = 0.;
        }
        self.near_for += dt;
        self.welcoming &= self.near_for < 2.8 && distance < 3.6 && approached;
        let t = self.near_for;
        self.greeting = if self.welcoming {
            ((t - 0.18) * 4.).clamp(0., 1.) * ((1.65 - t) * 3.).clamp(0., 1.)
        } else {
            (self.greeting - dt * 4.).max(0.)
        };
    }

    pub fn resting_yaw(&self, seated: bool) -> f32 {
        if seated {
            return std::f32::consts::PI;
        }
        // Look between the workstation and aisle, lingering at each end.
        let phase = self.seed as f32 * 2.4 + self.elapsed * (0.33 + (self.seed % 4) as f32 * 0.045);
        -1.60 + 0.91 * (phase.sin() * 1.8).tanh()
    }

    pub fn desk(
        &mut self,
        assignment: &mut SeatAssignment,
        position: &mut Vec2,
        map: &CollisionMap,
        player: &PlayerSeat,
        paused: bool,
        dt: f32,
    ) {
        let yielding = !player.walks() && player.seat == assignment.seat;
        if assignment.make_room(player) || (paused && !yielding) {
            return;
        }
        let before = assignment.phase;
        self.dwell += dt;
        match before {
            SeatingPhase::Seated if self.dwell >= 10. + (self.seed % 9) as f32 => {
                assignment.release()
            }
            SeatingPhase::Standing if !yielding && self.dwell >= 6. + (self.seed % 7) as f32 => {
                assignment.phase = SeatingPhase::Moving
            }
            // Straighten before taking the first step away from the chair.
            SeatingPhase::Returning if self.dwell < 0.32 && !yielding => return,
            _ => {}
        }
        if assignment.phase == before {
            assignment.advance(position, map, dt);
        }
        if before != assignment.phase {
            self.dwell = 0.;
        }
    }

    /// At boards and racks, step along the station to inspect it, then return.
    /// Sweep each step so a wall or neighbouring chair shortens the excursion.
    pub fn inspect(&mut self, position: &mut Vec2, map: &CollisionMap, dt: f32) {
        self.dwell += dt;
        let delay = if self.inspecting {
            4.
        } else {
            1. + (self.seed % 8) as f32
        };
        if self.dwell < delay {
            return;
        }
        let target = if self.inspecting {
            self.home
        } else {
            self.home + Vec2::Y * 0.94
        };
        let delta = (target - *position).clamp_length_max(0.82 * dt);
        let (x, z) = map.resolve(position.x, position.y, delta.x, delta.y, COLLEAGUE_RADIUS);
        let next = Vec2::new(x, z);
        if next.distance_squared(target) < 0.0001 || next.distance_squared(*position) < 1e-10 {
            self.inspecting = !self.inspecting;
            self.dwell = 0.;
        }
        *position = next;
    }
}

#[cfg(test)]
mod tests {
    use super::super::collision::Aabb2;
    use super::*;
    #[test]
    fn one_wave_per_approach() {
        let mut r = FloorRoutine::new(Vec2::ZERO, 0);
        r.notice(2., false, 0.5);
        assert_eq!(r.greeting, 0.);
        r.notice(2., true, 0.5);
        assert_eq!(r.greeting, 1.);
        r.notice(2., true, 3.);
        r.notice(3.1, true, 0.5);
        r.notice(2., true, 0.5);
        assert_eq!(r.greeting, 0.);
        r.notice(5., false, 1.);
        r.notice(2., true, 0.5);
        assert_eq!(r.greeting, 1.);
    }

    #[test]
    fn inspection_respects_solid_and_returns() {
        let mut p = Vec2::new(-6., 4.);
        let home = p;
        let mut r = FloorRoutine::new(home, 0);
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(-6., 5., 1., 0.4));
        for _ in 0..40 {
            r.inspect(&mut p, &map, 0.05);
        }
        assert!((4.4..4.53).contains(&p.y));
        for _ in 0..100 {
            r.inspect(&mut p, &map, 0.05);
        }
        assert!(p.distance(home) < 0.01);
    }

    #[test]
    fn repeated_desk_visits_respect_conversation_and_player_claim() {
        let mut p = Vec2::X;
        let mut r = FloorRoutine::new(p, 0);
        let mut seat = SeatAssignment::new(p, Vec2::ZERO, 0.);
        let map = CollisionMap::default();
        let mut player = PlayerSeat::default();
        let mut visits = 0;
        for _ in 0..500 {
            let was = seat.seated();
            r.desk(&mut seat, &mut p, &map, &player, false, 0.05);
            if !was && seat.seated() {
                visits += 1;
            }
        }
        assert_eq!(visits, 2);
        for _ in 0..300 {
            r.desk(&mut seat, &mut p, &map, &player, true, 0.05);
        }
        assert!(seat.seated());
        player.claim(Vec2::Y, Vec2::ZERO, "Visitor");
        for _ in 0..300 {
            r.desk(&mut seat, &mut p, &map, &player, true, 0.05);
        }
        assert_eq!(p, Vec2::X);
    }
}
