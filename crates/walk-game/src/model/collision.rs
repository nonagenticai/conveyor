//! Circle-vs-AABB movement resolution: the floor's collision map and the avatar's sweep.
//!
//! The map is plain data (no renderer, no physics engine) so the native tests pin the behaviour
//! the browser spec then proves: a step is resolved one axis at a time against the solids whose
//! perpendicular extent the avatar already overlaps, which stops it at the solid's face and lets
//! it slide along the other axis. The rendered floor is the source of the solids — `building`
//! registers one box per solid it actually spawns — so what you see is what stops you.
//!
//! The avatar is a circle in plan; heights are not simulated (one floor at a time, flat ground).

use crate::model::layout::{SLAB_D, SLAB_W, SLAB_X, SLAB_Z};

/// The avatar's collision radius in metres (the capsule's half-width plus a little).
pub const AVATAR_RADIUS: f32 = 0.32;
pub const COLLEAGUE_RADIUS: f32 = 0.28;

/// The interior wall thickness: the shell's walls are inset by this much from the slab edge.
pub const WALL_THICKNESS: f32 = 0.3;

/// A character's horizontal footprint on the current storey.
#[derive(Debug, Clone, Copy)]
pub struct CharacterBody {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

impl CharacterBody {
    pub fn overlaps(self, x: f32, z: f32, radius: f32) -> bool {
        let reach = self.radius + radius;
        (self.x - x).powi(2) + (self.z - z).powi(2) < reach * reach
    }
}

/// An axis-aligned rectangle in the floor's plan (world x and z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb2 {
    pub min_x: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_z: f32,
}

impl Aabb2 {
    /// A box centred on `(cx, cz)` with full width `w` and depth `d`.
    pub fn from_centre(cx: f32, cz: f32, w: f32, d: f32) -> Self {
        Self {
            min_x: cx - w / 2.0,
            min_z: cz - d / 2.0,
            max_x: cx + w / 2.0,
            max_z: cz + d / 2.0,
        }
    }

    /// A box from its corners.
    pub fn from_bounds(min_x: f32, min_z: f32, max_x: f32, max_z: f32) -> Self {
        Self {
            min_x,
            min_z,
            max_x,
            max_z,
        }
    }

    /// The box grown by `r` on every side (the circle's footprint).
    pub fn expand(self, r: f32) -> Self {
        Self {
            min_x: self.min_x - r,
            min_z: self.min_z - r,
            max_x: self.max_x + r,
            max_z: self.max_z + r,
        }
    }

    /// Whether a point lies inside the box (edges inclusive).
    pub fn contains(self, x: f32, z: f32) -> bool {
        x >= self.min_x && x <= self.max_x && z >= self.min_z && z <= self.max_z
    }

    /// First contact along the segment, in units of its length.
    pub fn segment_entry(self, from: [f32; 2], to: [f32; 2]) -> Option<f32> {
        let mut enter = 0.0_f32;
        let mut leave = 1.0_f32;
        for (start, delta, min, max) in [
            (from[0], to[0] - from[0], self.min_x, self.max_x),
            (from[1], to[1] - from[1], self.min_z, self.max_z),
        ] {
            if delta.abs() < 1e-5 {
                if start < min || start > max {
                    return None;
                }
                continue;
            }
            let a = (min - start) / delta;
            let b = (max - start) / delta;
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
            if leave < enter {
                return None;
            }
        }
        Some(enter)
    }
}

/// The walkable interior of a floor: the slab inset by the shell's walls.
pub fn floor_bounds() -> Aabb2 {
    Aabb2::from_bounds(
        SLAB_X + WALL_THICKNESS,
        SLAB_Z + WALL_THICKNESS,
        SLAB_X + SLAB_W - WALL_THICKNESS,
        SLAB_Z + SLAB_D - WALL_THICKNESS,
    )
}

/// One floor's solids plus the interior bound. Rebuilt by `world::scene::spawn_floor` and filled by
/// `building::scene::furnish` from the geometry it spawns.
#[derive(Debug, Clone, PartialEq, bevy_ecs::prelude::Resource)]
pub struct CollisionMap {
    /// Every solid on the active floor.
    pub solids: Vec<Aabb2>,
    /// The walkable rectangle (the avatar is also kept inside it).
    pub bounds: Aabb2,
}

impl Default for CollisionMap {
    fn default() -> Self {
        Self {
            solids: Vec::new(),
            bounds: floor_bounds(),
        }
    }
}

impl CollisionMap {
    /// Empties the map for a floor change; the bounds stay.
    pub fn clear(&mut self) {
        self.solids.clear();
    }

    /// Registers one solid.
    pub fn add(&mut self, solid: Aabb2) {
        self.solids.push(solid);
    }

    /// The number of registered solids (the look/health surface reports it).
    pub fn len(&self) -> usize {
        self.solids.len()
    }

    /// Whether the map has no solids.
    pub fn is_empty(&self) -> bool {
        self.solids.is_empty()
    }

    /// Resolves one movement step from `(x, z)` by `(dx, dz)` for a circle of `radius`.
    ///
    /// Each axis is swept separately; a solid blocks the step only when the circle already
    /// overlaps its perpendicular extent, so a wall never stops movement along itself. The result
    /// is then clamped to the walkable bound.
    pub fn resolve(&self, x: f32, z: f32, dx: f32, dz: f32, radius: f32) -> (f32, f32) {
        self.resolve_with_characters(x, z, dx, dz, radius, &[])
    }

    /// Sweep round bodies in the same pass as the room solids. Resolving each axis
    /// lets the player slide around a colleague as well as slide along a wall.
    pub fn resolve_with_characters(
        &self,
        x: f32,
        z: f32,
        dx: f32,
        dz: f32,
        radius: f32,
        characters: &[CharacterBody],
    ) -> (f32, f32) {
        let nx = self.sweep_axis(x, z, dx, radius, true, characters);
        let nz = self.sweep_axis(z, nx, dz, radius, false, characters);
        let bounds = self.bounds;
        (
            nx.clamp(bounds.min_x + radius, bounds.max_x - radius),
            nz.clamp(bounds.min_z + radius, bounds.max_z - radius),
        )
    }

    /// One axis of the sweep. `along_x` selects the moving axis; `other` is the perpendicular
    /// coordinate the circle already occupies.
    fn sweep_axis(
        &self,
        pos: f32,
        other: f32,
        delta: f32,
        radius: f32,
        along_x: bool,
        characters: &[CharacterBody],
    ) -> f32 {
        if delta == 0.0 {
            return pos;
        }
        let mut target = pos + delta;
        for solid in &self.solids {
            let (min, max, other_min, other_max) = if along_x {
                (solid.min_x, solid.max_x, solid.min_z, solid.max_z)
            } else {
                (solid.min_z, solid.max_z, solid.min_x, solid.max_x)
            };
            if other <= other_min - radius || other >= other_max + radius {
                continue;
            }
            // The circle reaches less far along this axis as it passes a corner.
            let corner_offset = (other_min - other).max(other - other_max);
            let reach = if corner_offset > 0.0 {
                (radius * radius - corner_offset * corner_offset)
                    .max(0.0)
                    .sqrt()
            } else {
                radius
            };
            let face_min = min - reach;
            let face_max = max + reach;
            // The centre may already be a fraction inside the contact band
            // after rounding a corner. Block further penetration without
            // pushing it backwards. Along a flat face the parallel axis
            // remains free because its centre is within the solid's span.
            if delta > 0.0 && (pos < min || pos <= face_min) {
                target = target.min(face_min.max(pos));
            } else if delta < 0.0 && (pos > max || pos >= face_max) {
                target = target.max(face_max.min(pos));
            }
        }
        for body in characters {
            let (centre, cross) = if along_x {
                (body.x, body.z)
            } else {
                (body.z, body.x)
            };
            let reach = radius + body.radius;
            let offset = other - cross;
            if offset.abs() >= reach {
                continue;
            }
            let half = (reach * reach - offset * offset).sqrt();
            if delta > 0.0 && pos < centre {
                target = target.min((centre - half).max(pos));
            } else if delta < 0.0 && pos > centre {
                target = target.max((centre + half).min(pos));
            }
        }
        target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desk() -> Aabb2 {
        // A desk at the origin: 1.8 wide, 1.0 deep.
        Aabb2::from_centre(0.0, 0.0, 1.8, 1.0)
    }

    #[test]
    fn a_character_stops_an_entire_swept_step() {
        let map = CollisionMap::default();
        let colleague = CharacterBody {
            x: 0.0,
            z: 0.0,
            radius: COLLEAGUE_RADIUS,
        };
        let (x, z) = map.resolve_with_characters(0.0, 2.0, 0.0, -4.0, AVATAR_RADIUS, &[colleague]);
        assert_eq!(x, 0.0);
        assert!((z - AVATAR_RADIUS - COLLEAGUE_RADIUS).abs() < 1e-5);
    }

    #[test]
    fn a_character_allows_a_sidestep_and_can_be_passed() {
        let map = CollisionMap::default();
        let colleague = CharacterBody {
            x: 0.0,
            z: 0.0,
            radius: COLLEAGUE_RADIUS,
        };
        let (x, z) = map.resolve_with_characters(
            0.0,
            AVATAR_RADIUS + COLLEAGUE_RADIUS,
            0.7,
            -1.5,
            AVATAR_RADIUS,
            &[colleague],
        );
        assert!((x - 0.7).abs() < 1e-5);
        assert!(z < -0.8);
    }

    #[test]
    fn an_overlapping_spawn_can_walk_away_from_a_character() {
        let map = CollisionMap::default();
        let colleague = CharacterBody {
            x: 0.0,
            z: 0.0,
            radius: COLLEAGUE_RADIUS,
        };
        let blocked = map.resolve_with_characters(0.0, 0.3, 0.0, -0.2, AVATAR_RADIUS, &[colleague]);
        let away = map.resolve_with_characters(0.0, 0.3, 0.0, 0.5, AVATAR_RADIUS, &[colleague]);
        assert!((blocked.1 - 0.3).abs() < 1e-5);
        assert!((away.1 - 0.8).abs() < 1e-5);
    }

    #[test]
    fn an_open_aisle_does_not_block() {
        let map = CollisionMap::default();
        let (x, z) = map.resolve(0.0, 4.6, 0.6, -0.4, AVATAR_RADIUS);
        assert!((x - 0.6).abs() < 1e-4);
        assert!((z - 4.2).abs() < 1e-4);
    }

    #[test]
    fn a_desk_stops_a_step_at_its_face() {
        let mut map = CollisionMap::default();
        map.add(desk());
        // Walking north (negative z) towards the desk's south face at z = 0.5.
        let (_, z) = map.resolve(0.0, 1.0, 0.0, -0.1, AVATAR_RADIUS);
        assert!(
            (z - 0.9).abs() < 1e-4,
            "a short step stays short of the face"
        );
        let (_, z) = map.resolve(0.0, 1.0, 0.0, -0.8, AVATAR_RADIUS);
        assert!(
            (z - (0.5 + AVATAR_RADIUS)).abs() < 1e-4,
            "the step stops on the face plus the radius, got {z}"
        );
    }

    #[test]
    fn a_wall_slides_instead_of_sticking() {
        let mut map = CollisionMap::default();
        // The south wall at z = 12.0..12.6.
        map.add(Aabb2::from_bounds(-20.0, 12.0, 20.0, 12.6));
        let mut x: f32 = 0.0;
        let mut z: f32 = 11.0;
        for _ in 0..20 {
            let (nx, nz) = map.resolve(x, z, 0.3, 0.3, AVATAR_RADIUS);
            x = nx;
            z = nz;
        }
        assert!(x > 5.0, "the parallel component kept moving, x = {x}");
        assert!(
            (z - (12.0 - AVATAR_RADIUS)).abs() < 1e-4,
            "the wall face stops the perpendicular component, z = {z}"
        );
    }

    #[test]
    fn a_solid_beside_the_path_does_not_block() {
        let mut map = CollisionMap::default();
        map.add(desk());
        // Walking north at x = 3.0: clear of the desk's half-width plus the radius.
        let (x, z) = map.resolve(3.0, 1.0, 0.0, -1.0, AVATAR_RADIUS);
        assert!((x - 3.0).abs() < 1e-4);
        assert!(
            (z - 0.0).abs() < 1e-4,
            "free movement past the desk, z = {z}"
        );
    }

    #[test]
    fn the_bounds_keep_the_avatar_inside_the_walls() {
        let map = CollisionMap::default();
        let bounds = map.bounds;
        let (x, z) = map.resolve(
            bounds.max_x - 0.1,
            bounds.max_z - 0.1,
            5.0,
            5.0,
            AVATAR_RADIUS,
        );
        assert!((x - (bounds.max_x - AVATAR_RADIUS)).abs() < 1e-4);
        assert!((z - (bounds.max_z - AVATAR_RADIUS)).abs() < 1e-4);
        let (x, z) = map.resolve(
            bounds.min_x + 0.1,
            bounds.min_z + 0.1,
            -5.0,
            -5.0,
            AVATAR_RADIUS,
        );
        assert!((x - (bounds.min_x + AVATAR_RADIUS)).abs() < 1e-4);
        assert!((z - (bounds.min_z + AVATAR_RADIUS)).abs() < 1e-4);
    }

    #[test]
    fn a_corner_does_not_trap_the_avatar() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_bounds(-0.9, -0.5, 0.9, 0.5));
        // Pressed into the desk's south-east corner, a diagonal step still slides out along x.
        let (x, z) = map.resolve(0.0, 0.82, 0.4, -0.4, AVATAR_RADIUS);
        assert!(x > 0.3, "the x component still moves: {x}");
        assert!((z - 0.82).abs() < 1e-4, "the z face still holds: {z}");
    }

    #[test]
    fn a_desk_corner_contacts_the_circle_at_its_rounded_edge() {
        let mut map = CollisionMap::default();
        map.add(desk());
        let z = 0.5 + 0.24;
        let (x, stopped_z) = map.resolve(1.3, z, -0.5, 0.0, AVATAR_RADIUS);
        let corner_distance = (x - 0.9).hypot(stopped_z - 0.5);
        assert!((corner_distance - AVATAR_RADIUS).abs() < 1e-5);
        assert!(x < 0.9 + AVATAR_RADIUS - 0.1);

        let (past_x, past_z) = map.resolve(x, stopped_z, -0.1, 0.1, AVATAR_RADIUS);
        assert_eq!(past_x, x);
        assert!(past_z > 0.5 + AVATAR_RADIUS);
        let (clear_x, _) = map.resolve(past_x, past_z, -0.5, 0.0, AVATAR_RADIUS);
        assert!((clear_x - (past_x - 0.5)).abs() < 1e-5);
    }

    #[test]
    fn shallow_face_overlap_allows_sliding_and_retreat_on_both_axes() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_bounds(0., 0., 1., 1.));
        for sign in [-1., 1.] {
            let contact = 0.5 + sign * (0.5 + AVATAR_RADIUS - 0.001);
            let inward = -sign * 0.03;
            assert_eq!(
                map.resolve(contact, 0.25, inward, 0.1, AVATAR_RADIUS),
                (contact, 0.35)
            );
            assert_eq!(
                map.resolve(0.25, contact, 0.1, inward, AVATAR_RADIUS),
                (0.35, contact)
            );
            assert_eq!(
                map.resolve(contact, 0.25, -inward, 0., AVATAR_RADIUS).0,
                contact - inward
            );
            assert_eq!(
                map.resolve(0.25, contact, 0., -inward, AVATAR_RADIUS).1,
                contact - inward
            );
        }
    }

    #[test]
    fn shallow_corner_overlap_slides_out_along_the_tangent() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_bounds(0., 0., 1., 1.));
        let edge = -AVATAR_RADIUS + 0.001;
        assert_eq!(map.resolve(0., edge, 0.02, 0., AVATAR_RADIUS), (0.02, edge));
        let p = -(AVATAR_RADIUS - 0.001) * std::f32::consts::FRAC_1_SQRT_2;
        assert_eq!(map.resolve(p, p, 0.02, 0.02, AVATAR_RADIUS), (p, p));
        let (x, z) = map.resolve(p, p, 0.02, -0.02, AVATAR_RADIUS);
        assert_eq!(x, p);
        assert!(z < p && x.hypot(z) >= AVATAR_RADIUS);
        assert!(map.resolve(x, z, 0.02, 0., AVATAR_RADIUS).0 > x);
    }

    #[test]
    fn zero_delta_is_a_no_op() {
        let mut map = CollisionMap::default();
        map.add(desk());
        assert_eq!(map.resolve(0.4, 0.9, 0.0, 0.0, AVATAR_RADIUS), (0.4, 0.9));
    }

    #[test]
    fn the_floor_bounds_are_inside_the_slab() {
        let bounds = floor_bounds();
        assert!(bounds.min_x > SLAB_X);
        assert!(bounds.max_x < SLAB_X + SLAB_W);
        assert!(bounds.min_z > SLAB_Z);
        assert!(bounds.max_z < SLAB_Z + SLAB_D);
    }
}
