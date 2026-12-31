//! The sky seen through the glass: a graded vault that wraps past both ends
//! of the curtain wall, and broken cloud lit from beneath by the low sun.

use super::{Dir, dot, mix, normalize, scale, sun_direction};
use crate::model::art;

/// Inside the flat backdrop plate at 160 m, which it replaces from view.
pub const RADIUS: f32 = 156.;
/// Half the horizontal sweep. Past a right angle, so no window shows an end.
const SWEEP: f32 = 2.05;
const LOWEST: f32 = -0.36;
const COLUMNS: usize = 72;
const ROWS: usize = 30;

/// Triangles coloured at their corners, with texture coordinates.
#[derive(Default)]
pub struct Vault {
    pub points: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub uvs: Vec<[f32; 2]>,
}

fn direction(azimuth: f32, elevation: f32) -> Dir {
    let (sin, cos) = azimuth.sin_cos();
    [
        sin * elevation.cos(),
        elevation.sin(),
        cos * elevation.cos(),
    ]
}

/// Displayed sky, below white everywhere except close to the sun.
pub fn gradient(dir: Dir) -> [f32; 3] {
    let dir = normalize(dir);
    let up = dir[1];
    let horizon = [0.88, 0.43, 0.22];
    let rose = [0.56, 0.31, 0.34];
    let blue = [0.10, 0.19, 0.43];
    let mut color = if up < 0. {
        mix(horizon, [0.55, 0.32, 0.25], -up * 5.)
    } else if up < 0.26 {
        mix(horizon, rose, (up / 0.26).powf(0.8))
    } else {
        mix(rose, blue, ((up - 0.26) / 0.5).powf(0.75))
    };
    // Turn away from the sun and the band cools through rose to slate.
    let toward = dot(dir, sun_direction()).max(0.);
    let cool = (1. - toward) * 0.55;
    color = mix(
        color,
        [color[0] * 0.62, color[1] * 0.78, color[2] * 1.18],
        cool,
    );
    let glow = 0.20 * toward.powi(7) + 0.62 * toward.powi(90);
    for (channel, tint) in color.iter_mut().zip([1., 0.56, 0.23]) {
        *channel += glow * tint;
    }
    color
}

/// The sunset photograph's upper sky, by rows of its 512: clear of the
/// skyline drawn along its middle.
const PLATE: (f32, f32) = (0.745, 0.995);

/// Approximate linear colour of the photograph at a height in `PLATE`.
fn photographed(t: f32) -> [f32; 3] {
    mix([0.93, 0.53, 0.72], [0.33, 0.30, 0.70], t)
}

impl Vault {
    fn quad(&mut self, corners: [Dir; 4], colors: [[f32; 4]; 4], uvs: [[f32; 2]; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.points.push(corners[i]);
            self.colors.push(colors[i]);
            self.uvs.push(uvs[i]);
        }
    }
}

/// The photograph carries fine tone and the vertices carry the grade.
pub fn vault() -> Vault {
    let mut out = Vault::default();
    let azimuth = |i: usize| (i as f32 / COLUMNS as f32 * 2. - 1.) * SWEEP;
    let elevation = |j: usize| {
        let t = j as f32 / ROWS as f32;
        LOWEST + (1.5 - LOWEST) * t
    };
    let graded = |dir: Dir, t: f32| {
        let (want, have) = (gradient(dir), photographed(t));
        [want[0] / have[0], want[1] / have[1], want[2] / have[2], 1.]
    };
    let height = |up: f32| (up.max(0.) / 1.5).sqrt();
    for i in 0..COLUMNS {
        for j in 0..ROWS {
            let spots = [(i + 1, j), (i, j), (i, j + 1), (i + 1, j + 1)];
            let dirs = spots.map(|(i, j)| direction(azimuth(i), elevation(j)));
            let heights = spots.map(|(_, j)| height(elevation(j)));
            let uvs = std::array::from_fn(|k| {
                let u = spots[k].0 as f32 / COLUMNS as f32;
                [u, PLATE.0 + (PLATE.1 - PLATE.0) * heights[k]]
            });
            out.quad(
                dirs.map(|dir| scale(dir, RADIUS)),
                std::array::from_fn(|k| graded(dirs[k], heights[k])),
                uvs,
            );
        }
    }
    // The disc, with a soft limb. By night the same tint makes it the moon.
    let sun = sun_direction();
    let side = normalize(super::cross([0., 1., 0.], sun));
    let over = super::cross(sun, side);
    let point = |angle: f32, spread: f32| {
        let (sin, cos) = angle.sin_cos();
        let rim = super::add(scale(side, cos * spread), scale(over, sin * spread));
        scale(normalize(super::add(sun, rim)), RADIUS - 1.)
    };
    let uv = [[0.5, PLATE.0]; 4];
    let bright = [3.4, 3.1, 0.95, 1.];
    let limb = graded(sun, 0.);
    for i in 0..28 {
        let (a, b) = (i as f32, (i + 1) as f32);
        let (a, b) = (
            a * std::f32::consts::TAU / 28.,
            b * std::f32::consts::TAU / 28.,
        );
        let (c, d) = (point(b, 0.019), point(a, 0.019));
        out.quad([point(0., 0.), c, d, point(0., 0.)], [bright; 4], uv);
        out.quad(
            [c, point(b, 0.025), point(a, 0.025), d],
            [bright, limb, limb, bright],
            uv,
        );
    }
    out
}

/// A band of the vault for the cloud texture, just inside it.
pub fn canopy() -> Vault {
    let mut out = Vault::default();
    let (from, to) = (0.03, 1.0);
    let place = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 48., j as f32 / 12.);
        (
            scale(
                direction((u * 2. - 1.) * SWEEP, from + (to - from) * v),
                RADIUS - 4.,
            ),
            [u, v],
        )
    };
    for i in 0..48 {
        for j in 0..12 {
            let corners = [
                place(i + 1, j),
                place(i, j),
                place(i, j + 1),
                place(i + 1, j + 1),
            ];
            let colors = corners.map(|(at, _)| {
                let toward = dot(normalize(at), sun_direction()).max(0.).powi(3);
                let [r, g, b] = mix([0.62, 0.56, 0.72], [1.1, 0.92, 0.80], toward);
                [r, g, b, 1.]
            });
            out.quad(corners.map(|c| c.0), colors, corners.map(|c| c.1));
        }
    }
    out
}

/// Long streaks near the horizon opening into broken banks overhead. The
/// first row is the lowest. Straight alpha, sRGB.
pub fn clouds(width: u32, height: u32) -> Vec<u8> {
    let density = |u: f32, v: f32| {
        let warp = art::fbm(u * 6., v * 5., 6, 317, 3) - 0.5;
        // Perspective packs the banks together towards the horizon.
        let depth = 7. / (v + 0.22);
        let body = art::fbm(u * 9. + warp, depth + warp * 1.6, 9, 91, 5);
        let wisps = art::fbm(u * 14., v * 34. + warp * 3., 14, 53, 3);
        body * 0.76 + wisps * 0.24
    };
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let v = (y as f32 + 0.5) / height as f32;
        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let here = density(u, v);
            // The sun is below the deck: undersides glow, tops fall away.
            let below = density(u, (v - 0.035).max(0.));
            let lit = (0.45 + (here - below) * 4.2).clamp(0., 1.);
            let cover = ((here - 0.47) / 0.2).clamp(0., 1.);
            let ends = (v / 0.1).min(1.) * ((1. - v) / 0.25).min(1.);
            let alpha = cover * cover * (3. - 2. * cover) * ends * 0.86;
            let [r, g, b] = mix([128., 104., 132.], [255., 190., 146.], lit);
            pixels.extend([r as u8, g as u8, b as u8, (alpha * 255.) as u8]);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faces_inwards(vault: &Vault) -> bool {
        vault.points.as_chunks::<3>().0.iter().all(|t| {
            let edge = |k: usize| super::super::add(t[k], scale(t[0], -1.));
            let normal = super::super::cross(edge(1), edge(2));
            dot(normal, t[0]) <= 0.01
        })
    }

    #[test]
    fn both_shells_face_the_office_inside_the_backdrop_plate() {
        for shell in [vault(), canopy()] {
            assert!(faces_inwards(&shell));
            assert_eq!(shell.points.len(), shell.colors.len());
            assert_eq!(shell.points.len(), shell.uvs.len());
            for p in &shell.points {
                let reach = dot(*p, *p).sqrt();
                assert!((RADIUS - 5.0..=RADIUS + 0.01).contains(&reach));
            }
        }
        // The shell reaches behind the plane of the glass on both sides.
        let ends = vault().points.iter().map(|p| p[2]).fold(0., f32::min);
        assert!(ends < -20.);
    }

    #[test]
    fn the_photograph_is_sampled_only_above_its_painted_skyline() {
        for [u, v] in vault().uvs {
            assert!((0. ..=1.).contains(&u));
            assert!(v * 512. > 379. && v < 1.);
        }
    }

    #[test]
    fn the_open_sky_never_clips_and_cools_with_height() {
        for i in 0..40 {
            for j in 0..20 {
                let dir = direction(i as f32 * 0.1 - 2., j as f32 * 0.07);
                if dot(dir, sun_direction()) < 0.94 {
                    assert!(gradient(dir).iter().all(|c| (0. ..1.05).contains(c)));
                }
            }
        }
        let low = gradient([0., 0.02, 1.]);
        let high = gradient([0., 1., 0.2]);
        assert!(low[0] > low[2] && high[2] > high[0]);
    }

    #[test]
    fn clouds_leave_open_sky_and_fade_out_at_both_edges() {
        let (w, h) = (128, 64);
        let pixels = clouds(w, h);
        assert_eq!(pixels.len(), (w * h * 4) as usize);
        let alpha = |x: u32, y: u32| pixels[((y * w + x) * 4 + 3) as usize];
        let all = || (0..w).flat_map(|x| (0..h).map(move |y| (x, y)));
        let cover = all().filter(|&(x, y)| alpha(x, y) > 100).count() as f32;
        let open = all().filter(|&(x, y)| alpha(x, y) < 12).count() as f32;
        let total = (w * h) as f32;
        assert!((0.08..0.62).contains(&(cover / total)), "{}", cover / total);
        assert!(open / total > 0.2, "{}", open / total);
        for x in 0..w {
            assert!(alpha(x, 0) < 30 && alpha(x, h - 1) < 30);
        }
    }
}
