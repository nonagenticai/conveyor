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

/// The interior wall thickness: the shell's walls are inset by this much from the slab edge.
pub const WALL_THICKNESS: f32 = 0.3;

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
        let nx = self.sweep_axis(x, z, dx, radius, true);
        let nz = self.sweep_axis(z, nx, dz, radius, false);
        let bounds = self.bounds;
        (
            nx.clamp(bounds.min_x + radius, bounds.max_x - radius),
            nz.clamp(bounds.min_z + radius, bounds.max_z - radius),
        )
    }

    /// One axis of the sweep. `along_x` selects the moving axis; `other` is the perpendicular
    /// coordinate the circle already occupies.
    fn sweep_axis(&self, pos: f32, other: f32, delta: f32, radius: f32, along_x: bool) -> f32 {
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
            let face_min = min - radius;
            let face_max = max + radius;
            if delta > 0.0 && pos <= face_min && target > face_min {
                target = target.min(face_min);
            } else if delta < 0.0 && pos >= face_max && target < face_max {
                target = target.max(face_max);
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
