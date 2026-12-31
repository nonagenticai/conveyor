//! Camera collision uses a finite lens clearance and the current shoulder ray.
//! Only distance is filtered, so a change of heading cannot drag the lens through a wall.
use super::{
    collision::{Aabb2, COLLEAGUE_RADIUS, CollisionMap},
    lift::Lift,
    locomotion::recover_boom_distance,
    traversal::floor_base,
};
use crate::building::{StationKind, station_collider_size};
use bevy_math::Vec3;

/// Lead a runner into the open side of the frame. Only measured motion
/// contributes, so pushing against a wall returns to the standing shot.
#[derive(Default)]
pub struct RunShot {
    pub width: f32,
    pub lead: f32,
}

impl RunShot {
    pub fn advance(&mut self, speed: f32, lateral: f32, dt: f32) {
        use super::locomotion::{JOG_SPEED, WALK_SPEED};
        let run = ((speed - WALK_SPEED) / (JOG_SPEED - WALK_SPEED)).clamp(0., 1.);
        let ease = 1. - (-6. * dt).exp();
        self.width += (run - self.width) * ease;
        self.lead += (run * lateral.clamp(-1., 1.) - self.lead) * ease;
    }
}

/// A continuous orbit composed relative to the actor, so the portrait is
/// always on the face even when a guided walk turns a corner. Filter the
/// two projections separately to avoid a discontinuity at ±π.
#[derive(Default)]
pub struct FilmShot {
    pub weight: f32,
    front: f32,
    profile: f32,
}

impl FilmShot {
    pub fn advance(&mut self, active: bool, facing: f32, lateral: f32, dt: f32) {
        let target = f32::from(active);
        let rate = if active { 3.2 } else { 6.5 };
        self.weight += (target - self.weight) * (1. - (-rate * dt).exp());
        if (target - self.weight).abs() < 0.001 {
            self.weight = target;
        }
        let ease = if self.weight == 0. {
            1.
        } else {
            1. - (-3.5 * dt).exp()
        };
        self.front += (facing.clamp(-1., 1.) - self.front) * ease;
        self.profile += (lateral.clamp(-1., 1.) - self.profile) * ease;
    }

    /// Start above the shoulders for the room reveal, pass at eye level,
    /// then push in just below the eyeline as the face turns into view.
    pub fn distance(&self, user_distance: f32) -> f32 {
        3.15 - 0.75 * self.front + (user_distance - 3.4).clamp(-0.45, 0.85)
    }

    pub fn pitch(&self) -> f32 {
        0.10 - 0.16 * self.front
    }

    /// The aim point moves up while tightening. Keep the nose room in
    /// proportion to the projected frame, not a fixed world-space offset.
    pub fn composition(&self, reach: f32, aspect: f32, zoom: f32) -> (f32, f32, f32) {
        let portrait = (1.1 - aspect).clamp(0., 0.65);
        let face = self.front.max(0.);
        let height = 1.03 + 0.22 * face;
        let height = height + (1.47 - height) * zoom;
        // Tight clearances need the widest available lens. Use the actual
        // collision-limited distance to avoid cropping through a shoulder.
        let half_height = 1.33 - 0.48 * self.front + 0.19 * portrait;
        let degrees = (2. * (half_height / reach.max(0.1)).atan())
            .to_degrees()
            .clamp(32., 55.);
        let half_width = reach * (degrees.to_radians() * 0.5).tan() * aspect.min(1.85);
        let lead = self.profile * half_width * 0.28 * (1. - 0.68 * zoom);
        (height, lead, degrees)
    }
}

/// Optical magnification and shoulder travel are independent of boom length.
/// Scale angular input by the same ratio as the perspective projection.
pub struct Framing {
    /// Remains composed while the user pauses the film pan.
    pub film: bool,
    magnification: f32,
    clean_zoom: f32,
    side: f32,
    left: bool,
}

const MAGNIFICATION: f32 = 2.4;

impl Default for Framing {
    fn default() -> Self {
        Self {
            film: false,
            magnification: 1.,
            clean_zoom: 1.,
            side: 1.,
            left: false,
        }
    }
}

impl Framing {
    /// Optical zoom in HUD-free view. Logarithmic steps compose across
    /// frames, so two small spreads have the same effect as one large one.
    pub fn adjust_lens(&mut self, clean: bool, log_ratio: f32) {
        self.clean_zoom = if clean {
            (self.clean_zoom * log_ratio.exp()).clamp(1., MAGNIFICATION)
        } else {
            1.
        };
    }

    pub fn swap(&mut self) {
        self.left = !self.left;
    }

    pub fn advance(&mut self, held: bool, dt: f32) {
        let approach = |value: &mut f32, goal: f32, rate: f32| {
            *value = goal + (*value - goal) * (-rate * dt).exp();
            if (*value - goal).abs() < 0.001 {
                *value = goal;
            }
        };
        approach(
            &mut self.magnification,
            if held { MAGNIFICATION } else { self.clean_zoom },
            13.,
        );
        approach(&mut self.side, if self.left { -1. } else { 1. }, 10.);
    }

    pub fn shoulder(&self) -> f32 {
        self.side
    }

    pub fn zoom_weight(&self) -> f32 {
        (self.magnification - 1.) / (MAGNIFICATION - 1.)
    }

    pub fn sensitivity(&self) -> f32 {
        self.magnification.recip()
    }

    pub fn fov(&self, degrees: f32) -> f32 {
        // The conversation camera already uses a telephoto lens.
        let wide = (55_f32.to_radians() * 0.5).tan();
        degrees
            .to_radians()
            .min(2. * (wide * self.sensitivity()).atan())
    }
}

const LENS: f32 = 0.18;

#[derive(Default)]
pub struct CameraArm {
    previous: Option<f32>,
    hold: f32,
    hidden: bool,
}

impl CameraArm {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn hide_avatar(&mut self, reach: f32, clearance: f32) -> bool {
        self.hidden = reach < clearance + if self.hidden { 0.16 } else { 0. };
        self.hidden
    }

    #[allow(clippy::too_many_arguments)]
    pub fn resolve(
        &mut self,
        focus: Vec3,
        desired: Vec3,
        colliders: &CollisionMap,
        level: u32,
        shaft: bool,
        lift: &Lift,
        bystanders: &[Vec3],
        dt: f32,
    ) -> Vec3 {
        self.resolve_lifts(
            focus,
            desired,
            colliders,
            level,
            shaft,
            &[lift],
            bystanders,
            dt,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn resolve_lifts(
        &mut self,
        focus: Vec3,
        desired: Vec3,
        colliders: &CollisionMap,
        level: u32,
        shaft: bool,
        lifts: &[&Lift],
        bystanders: &[Vec3],
        dt: f32,
    ) -> Vec3 {
        let static_limit = clear_reach_lifts(focus, desired, colliders, level, shaft, lifts);
        let safe = crowd_reach(focus, desired, static_limit, bystanders);
        let previous = self.previous.unwrap_or(safe);
        // Brief occluder gaps between adjacent pillars should not drive a zoom cycle.
        self.hold = if safe < previous - 0.025 && safe + 0.02 < focus.distance(desired) {
            if safe < static_limit { 0.16 } else { 0.09 }
        } else {
            (self.hold - dt).max(0.)
        };
        let reach = if self.hold > 0. {
            previous.min(safe)
        } else {
            recover_boom_distance(previous, safe, dt * 0.44)
        };
        self.previous = Some(reach);
        focus + (desired - focus).normalize_or_zero() * reach
    }
}

/// Restrict the arm to the clear space between its pivot and passing bodies.
/// Feet are world-space roots, including the vertical drop of seated actors.
/// A soft band starts shortening the arm before a shoulder crosses the ray.
/// All limits use the original ray so the result is independent of actor order.
pub fn crowd_reach(focus: Vec3, eye: Vec3, limit: f32, bystanders: &[Vec3]) -> f32 {
    let dir = (eye - focus).normalize_or_zero();
    let mut reach = limit;
    const BAND: f32 = 0.32;
    for &feet in bystanders {
        // Overlapping volumes taper above the shoulders. This allows looking
        // over seated colleagues without clipping a standing actor's head.
        for (height, radius) in [
            (0.48, 0.22),
            (0.92, 0.24),
            (1.32, COLLEAGUE_RADIUS),
            (1.63, 0.17),
        ] {
            let center = feet + Vec3::Y * height - focus;
            let along = center.dot(dir);
            let pad = radius + LENS;
            if along <= 0. || along - pad >= reach {
                continue;
            }
            let miss = (center - dir * along).length();
            // Taper the guard at the pivot. An actor standing alongside
            // the player must not cause a zoom jump as the camera pans past.
            let band = BAND.min(along * 0.5);
            if miss >= pad + band {
                continue;
            }
            // The closest possible contact stays ahead of the lens throughout
            // the padded volume. Ease out to full reach on a grazing pass.
            let weight = ((miss - pad) / band).clamp(0., 1.);
            let weight = weight * weight * (3. - 2. * weight);
            let stop = (along - pad).max(0.);
            reach = reach.min(stop + (limit - stop) * weight);
        }
    }
    reach
}

// A raised lens can clear a chair independently of the adjacent desk
// or conference table. Unknown footprints remain full-height obstacles.
fn solid_height(solid: Aabb2) -> f32 {
    let width = solid.max_x - solid.min_x;
    let depth = solid.max_z - solid.min_z;
    let matches_size = |w: f32, d: f32| (width - w).abs() < 0.001 && (depth - d).abs() < 0.001;
    if matches_size(crate::building::CHAIR_WIDTH, crate::building::CHAIR_WIDTH) {
        return 1.07;
    }
    for kind in [
        StationKind::Desk,
        StationKind::Council,
        StationKind::Board,
        StationKind::Server,
    ] {
        let (w, d) = station_collider_size(kind);
        if matches_size(w, d) {
            return kind.height() + 0.12;
        }
    }
    f32::INFINITY
}

struct Ray {
    start: Vec3,
    delta: Vec3,
    fraction: f32,
}

impl Ray {
    fn limit(&mut self, axis: usize, low: f32, high: f32) {
        let step = self.delta[axis];
        if step.abs() > 1e-5 {
            let face = if step > 0. { high } else { low };
            self.fraction = self.fraction.min((face - self.start[axis]) / step);
        }
    }

    fn obstacle(&mut self, solid: Aabb2, height: f32) {
        let end = self.start + self.delta;
        if self.start.y.min(end.y) > height + LENS {
            return;
        }
        let start = [self.start.x, self.start.z];
        let finish = [end.x, end.z];
        let bounds = solid.expand(LENS);
        // The seated player's focus can be within its own movement footprint.
        if bounds.contains(start[0], start[1]) {
            return;
        }
        let Some(mut hit) = bounds.segment_entry(start, finish) else {
            return;
        };
        if self.start.y + self.delta.y * hit > height + LENS {
            if self.delta.y >= 0. {
                return;
            }
            hit = (height + LENS - self.start.y) / self.delta.y;
            let at = self.start + self.delta * hit;
            if !bounds.contains(at.x, at.z) {
                return;
            }
        }
        self.fraction = self.fraction.min(hit);
    }
}

pub fn clear_reach(
    focus: Vec3,
    desired: Vec3,
    colliders: &CollisionMap,
    level: u32,
    shaft: bool,
    lift: &Lift,
) -> f32 {
    clear_reach_lifts(focus, desired, colliders, level, shaft, &[lift])
}

/// The sightline to `desired` against the floor's solids and every lift car's doors and
/// cabin (#3586 BGG.11). The lobby and cabin limiter matches the shaft that was crossed.
pub fn clear_reach_lifts(
    focus: Vec3,
    desired: Vec3,
    colliders: &CollisionMap,
    level: u32,
    shaft: bool,
    lifts: &[&Lift],
) -> f32 {
    let offset = lifts
        .iter()
        .find(|lift| lift.locks_movement())
        .map(|lift| lift.car_offset)
        .unwrap_or(0.0);
    let mut ray = Ray {
        start: focus - Vec3::Y * (floor_base(level) + offset),
        delta: desired - focus,
        fraction: 1.,
    };
    let bounds = colliders.bounds.expand(-LENS);
    ray.limit(0, bounds.min_x, bounds.max_x);
    ray.limit(2, bounds.min_z, bounds.max_z);
    if !shaft {
        ray.limit(1, 0.40, 3.17);
        for &solid in &colliders.solids {
            ray.obstacle(solid, solid_height(solid));
        }
        for lift in lifts {
            let geometry = lift.shaft;
            let half = geometry.width() / 2.;
            // Match building::scene::animate_lift, including the portion of a
            // sliding door that projects outside the cabin footprint.
            for sign in [-1., 1.] {
                let x = geometry.x() + sign * half * (0.5 + lift.doors);
                ray.obstacle(
                    Aabb2::from_centre(x, geometry.door(), half, geometry.leaf_depth()),
                    2.6,
                );
                ray.obstacle(
                    Aabb2::from_centre(geometry.x() + sign * half, geometry.door(), 0.20, 0.24),
                    2.78,
                );
            }
            // Keep the lens below the lintel when passing through open doors.
            let cabin = geometry.cabin().expand(LENS);
            if cabin
                .segment_entry([focus.x, focus.z], [desired.x, desired.z])
                .is_some()
            {
                ray.limit(1, 0.36, 2.52 - LENS);
            }
        }
    }
    ray.delta.length() * ray.fraction.clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_shot_tracks_both_directions_and_settles_at_walk_speed() {
        use super::super::locomotion::{JOG_SPEED, WALK_SPEED};
        let mut shot = RunShot::default();
        for direction in [-1., 1.] {
            for _ in 0..60 {
                shot.advance(JOG_SPEED, direction, 1. / 60.);
            }
            assert!(shot.width > 0.99 && shot.lead * direction > 0.99);
        }
        for _ in 0..30 {
            shot.advance(WALK_SPEED, 1., 1. / 30.);
        }
        assert!(shot.width < 0.01 && shot.lead.abs() < 0.01);
    }
    use crate::model::traversal::{LIFT_DOOR, LIFT_X};
    #[test]
    fn lens_preserves_screen_speed_and_returns_to_the_original_view() {
        let mut frame = Framing::default();
        for _ in 0..60 {
            frame.advance(true, 1. / 60.);
        }
        let ratio = (frame.fov(55.) / 2.).tan() / (55_f32.to_radians() / 2.).tan();
        assert!((ratio - frame.sensitivity()).abs() < 1e-5);
        assert!((ratio.recip() - 2.4).abs() < 1e-5);
        assert_eq!(frame.fov(17.), 17_f32.to_radians());
        frame.advance(false, 1.);
        assert_eq!(frame.sensitivity(), 1.);
    }

    #[test]
    fn film_lens_holds_after_release_and_resets_on_exit() {
        let mut frame = Framing::default();
        for _ in 0..2 {
            frame.adjust_lens(true, 2_f32.ln() / 2.);
        }
        frame.advance(false, 1.);
        assert!((frame.sensitivity() - 0.5).abs() < 1e-5);
        frame.advance(true, 1.);
        assert_eq!(frame.zoom_weight(), 1.);
        frame.advance(false, 1.);
        assert!((frame.sensitivity() - 0.5).abs() < 1e-5);
        frame.adjust_lens(false, 0.);
        frame.advance(false, 1.);
        assert_eq!(frame.zoom_weight(), 0.);
    }

    #[test]
    fn film_lens_clamps_and_reverses_immediately() {
        let mut frame = Framing::default();
        for (step, weight) in [(10., 1.), (-10., 0.), (10., 1.)] {
            frame.adjust_lens(true, step);
            frame.advance(false, 1.);
            assert_eq!(frame.zoom_weight(), weight);
        }
    }

    #[test]
    fn shoulder_can_reverse_mid_swap_at_any_frame_rate() {
        let mut frame = Framing::default();
        frame.swap();
        frame.advance(true, 0.1);
        let mut slow = Framing::default();
        slow.swap();
        for _ in 0..6 {
            slow.advance(true, 1. / 60.);
        }
        assert!((frame.shoulder() - slow.shoulder()).abs() < 1e-5);
        assert!((-1.0..0.).contains(&frame.shoulder()));
        frame.swap();
        frame.advance(false, 1.);
        assert_eq!(frame.shoulder(), 1.);
    }

    fn reach(map: &CollisionMap, start: Vec3, end: Vec3, lift: &Lift) -> f32 {
        clear_reach(start, end, map, 8, false, lift)
    }
    #[test]
    fn lens_clears_desk_top_but_not_full_height_board() {
        let start = Vec3::new(0., 1.45, -6.);
        let end = start + Vec3::new(0., 1., 4.);
        for kind in [StationKind::Desk, StationKind::Board] {
            let mut map = CollisionMap::default();
            let (w, d) = station_collider_size(kind);
            map.add(Aabb2::from_centre(0., -4., w, d));
            let lift = Lift::default();
            assert!(reach(&map, start, start + Vec3::Z * 4., &lift) < 2.);
            assert_eq!(
                reach(&map, start, end, &lift) == start.distance(end),
                kind == StationKind::Desk
            );
        }
    }
    #[test]
    fn sees_through_open_car_but_respects_sliding_leaves() {
        let map = CollisionMap::default();
        let start = Vec3::new(LIFT_X, 1.5, LIFT_DOOR + 1.);
        let end = start - Vec3::Z * 3.;
        let mut lift = Lift::default();
        assert!(reach(&map, start, end, &lift) < 0.8);
        lift.doors = 0.5;
        assert_eq!(reach(&map, start, end, &lift), 3.);
        let side = Vec3::X * 0.65;
        assert!(reach(&map, start + side, end + side, &lift) < 0.8);
        lift.doors = 1.;
        assert_eq!(reach(&map, start + side, end + side, &lift), 3.);
    }
    #[test]
    fn sudden_wall_contact_is_safe_and_release_is_damped() {
        let mut arm = CameraArm::default();
        let mut map = CollisionMap::default();
        let start = Vec3::new(0., 1.5, -5.);
        let end = start + Vec3::Z * 3.;
        let solve = |arm: &mut CameraArm, map: &CollisionMap| {
            arm.resolve(start, end, map, 8, false, &Lift::default(), &[], 0.016)
        };
        assert_eq!(solve(&mut arm, &map), end);
        map.add(Aabb2::from_centre(0., -4., 1., 0.2));
        let blocked = solve(&mut arm, &map);
        assert!(blocked.z <= -4.27);
        map.clear();
        assert_eq!(solve(&mut arm, &map), blocked);
        for _ in 0..90 {
            solve(&mut arm, &map);
        }
        assert!(solve(&mut arm, &map).distance(end) < 0.001);
        assert!(arm.hide_avatar(0.35, 0.4));
        assert!(arm.hide_avatar(0.46, 0.4));
        assert!(!arm.hide_avatar(0.7, 0.4));
    }

    #[test]
    fn bystanders_only_block_between_the_lens_and_focus() {
        let start = Vec3::Y * 1.6;
        let end = start + Vec3::Z * 4.;
        let crossing = Vec3::Z * 2.;
        let near = crowd_reach(start, end, 4., &[crossing]);
        assert!((1.5..1.7).contains(&near));
        assert_eq!(crowd_reach(start, end, 4., &[-crossing, Vec3::Z * 5.]), 4.);
        assert_eq!(crowd_reach(start, end, 1., &[crossing]), 1.);
        assert_eq!(crowd_reach(start, end, 4., &[crossing, Vec3::Z * 3.]), near);
        assert_eq!(crowd_reach(start, end, 4., &[Vec3::Z * 3., crossing]), near);
        assert_eq!(crowd_reach(start, end + Vec3::Y * 2., 4., &[crossing]), 4.);
        assert_eq!(crowd_reach(start, end, 4., &[Vec3::new(0.6, 0., 0.05)]), 4.);
        let graze = crowd_reach(start, end, 4., &[crossing + Vec3::X * 0.56]);
        assert!(near < graze && graze < 4.);
    }

    #[test]
    fn brief_gap_between_walkers_does_not_extend_the_arm() {
        let mut arm = CameraArm::default();
        let start = Vec3::new(0., 1.5, -5.);
        let end = start + Vec3::Z * 3.;
        let map = CollisionMap::default();
        let mut step = |people: &[Vec3]| {
            arm.resolve(start, end, &map, 8, false, &Lift::default(), people, 0.033)
        };
        let crossing = [Vec3::new(0., 0., -3.)];
        assert_eq!(step(&[]), end);
        let close = step(&crossing);
        assert!(close.z < -3.3);
        for _ in 0..4 {
            assert_eq!(step(&[]), close);
        }
        assert_eq!(step(&crossing), close);
        for _ in 0..45 {
            step(&[]);
        }
        assert!(step(&[]).distance(end) < 0.001);
    }
}
