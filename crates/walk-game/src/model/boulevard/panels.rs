//! Coloured triangles for the scenery outside. The light is baked into the
//! vertices, so a whole district is one unlit draw and no lamp costs a slot.

use crate::model::sky::sun_direction;
use bevy_math::Vec3;

pub(crate) type Paint = [f32; 4];

pub(crate) fn paint(color: Vec3) -> Paint {
    [color.x, color.y, color.z, 1.]
}

/// Dusk light arriving on a surface: a cool sky, a warm street, the low sun
/// and the daylight our own glass tower returns to the facades opposite it.
pub(crate) fn light(normal: Vec3) -> Vec3 {
    let up = normal.y * 0.5 + 0.5;
    let sun = normal.dot(Vec3::from_array(sun_direction())).max(0.);
    Vec3::new(0.22, 0.18, 0.17).lerp(Vec3::new(0.46, 0.52, 0.66), up)
        + Vec3::new(1.5, 0.88, 0.44) * sun
        + Vec3::new(0.33, 0.30, 0.31) * (-normal.z).max(0.)
}

/// Repeatable variation in `0..1` for the element at this index.
pub(crate) fn vary(a: usize, b: usize, seed: usize) -> f32 {
    let mut n = (a as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((b as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add((seed as u32).wrapping_mul(0xC2B2_AE3D));
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) >> 8) as f32 / 16_777_216.
}

#[derive(Default)]
pub(crate) struct Panels {
    pub points: Vec<[f32; 3]>,
    pub colors: Vec<Paint>,
}

impl Panels {
    /// Corners run anticlockwise seen from the front.
    pub fn quad(&mut self, corners: [Vec3; 4], colors: [Paint; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.points.push(corners[i].to_array());
            self.colors.push(colors[i]);
        }
    }

    fn faces(centre: Vec3, size: Vec3) -> impl Iterator<Item = (Vec3, [Vec3; 4])> {
        let half = size * 0.5;
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        (0..6).map(move |face| {
            let i = face / 2;
            let sign = if face % 2 == 0 { -1. } else { 1. };
            let a = half * axes[(i + 1) % 3] * sign;
            let b = half * axes[(i + 2) % 3];
            let p = centre + sign * half * axes[i];
            (sign * axes[i], [p - a - b, p + a - b, p + a + b, p - a + b])
        })
    }

    /// A box of one flat colour, for lamps and lettering.
    pub fn block(&mut self, centre: Vec3, size: Vec3, color: Paint) {
        for (_, corners) in Self::faces(centre, size) {
            self.quad(corners, [color; 4]);
        }
    }

    /// A box shaded by the dusk light, darkening towards the foot of each
    /// side where it meets whatever it stands on.
    pub fn solid(&mut self, centre: Vec3, size: Vec3, albedo: Vec3) {
        let contact = 0.42 * size.y.min(1.);
        self.shaded(centre, size, |normal, p| {
            let low = normal.y == 0. && p.y < centre.y;
            albedo * light(normal) * if low { 1. - contact } else { 1. }
        });
    }

    /// A box lit by any function of the face's normal and the corner's place.
    pub fn shaded(&mut self, centre: Vec3, size: Vec3, shade: impl Fn(Vec3, Vec3) -> Vec3) {
        for (normal, corners) in Self::faces(centre, size) {
            let colors = corners.map(|p| paint(shade(normal, p).min(Vec3::ONE)));
            self.quad(corners, colors);
        }
    }

    /// Light falling on level ground, brightest under the lamp. Additive.
    pub fn pool(&mut self, centre: Vec3, reach_x: f32, reach_z: f32, color: Vec3) {
        const STEPS: usize = 18;
        let rim = |i: usize| {
            let (sin, cos) = (i as f32 / STEPS as f32 * std::f32::consts::TAU).sin_cos();
            Vec3::new(cos * reach_x, 0., sin * reach_z)
        };
        // Two rings approximate the falloff better than one straight fade.
        let (core, soft) = (paint(color), paint(color * 0.3));
        for i in 0..STEPS {
            let (a, b) = (rim(i), rim(i + 1));
            let (c, d) = (centre + a * 0.45, centre + b * 0.45);
            self.quad([centre, d, c, centre], [core, soft, soft, core]);
            self.quad(
                [c, d, centre + b, centre + a],
                [soft, soft, [0.; 4], [0.; 4]],
            );
        }
    }

    /// Copy another shape in, turned by whole quarter turns about Y.
    pub fn append(&mut self, other: &Self, at: Vec3, quarter_turns: usize) {
        self.points.extend(other.points.iter().map(|&[x, y, z]| {
            let turned = match quarter_turns % 4 {
                0 => Vec3::new(x, y, z),
                1 => Vec3::new(z, y, -x),
                2 => Vec3::new(-x, y, -z),
                _ => Vec3::new(-z, y, x),
            };
            (at + turned).to_array()
        }));
        self.colors.extend_from_slice(&other.colors);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Area-weighted normal of every triangle, with its centre.
    pub(crate) fn triangles(panels: &Panels) -> Vec<(Vec3, Vec3)> {
        panels
            .points
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(Vec3::from_array);
                ((a + b + c) / 3., (b - a).cross(c - a))
            })
            .collect()
    }

    #[test]
    fn boxes_face_outwards_and_stay_below_white() {
        let centre = Vec3::new(4., 2., -7.);
        for shaded in [false, true] {
            let mut panels = Panels::default();
            if shaded {
                panels.solid(centre, Vec3::new(1., 2., 3.), Vec3::splat(0.95));
            } else {
                panels.block(centre, Vec3::new(1., 2., 3.), [0.4; 4]);
            }
            assert_eq!(panels.points.len(), 36);
            for (at, normal) in triangles(&panels) {
                assert!(normal.dot(at - centre) > 0.);
            }
            assert!(
                panels
                    .colors
                    .iter()
                    .flatten()
                    .all(|c| (0. ..=1.).contains(c))
            );
        }
    }

    #[test]
    fn pools_face_up_and_fade_to_nothing_at_the_rim() {
        let mut panels = Panels::default();
        panels.pool(Vec3::ZERO, 3., 2., Vec3::ONE);
        assert!(triangles(&panels).iter().all(|(_, n)| n.y >= 0.));
        for (point, color) in panels.points.iter().zip(&panels.colors) {
            let edge = (point[0] / 3.).hypot(point[2] / 2.);
            assert!(edge < 0.9 || color[0] == 0.);
        }
    }

    #[test]
    fn quarter_turns_match_a_rotation_about_y() {
        let mut arrow = Panels::default();
        arrow.quad([Vec3::X; 4], [[1.; 4]; 4]);
        for (turns, expected) in [(0, Vec3::X), (1, -Vec3::Z), (2, -Vec3::X), (3, Vec3::Z)] {
            let mut turned = Panels::default();
            turned.append(&arrow, Vec3::ZERO, turns);
            assert_eq!(Vec3::from_array(turned.points[0]), expected);
        }
    }

    #[test]
    fn sunward_walls_are_warm_and_shaded_walls_are_cool() {
        let lit = light(-Vec3::X);
        let shade = light(Vec3::X);
        assert!(lit.x > lit.z);
        assert!(shade.z > shade.x);
        assert!(lit.x > shade.x * 2.);
    }
}
