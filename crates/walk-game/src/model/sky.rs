//! The sky the interior is lit and reflected by, as plain pixel data.
//!
//! The game ships no HDRI. Bevy's `GeneratedEnvironmentMapLight` filters a source cubemap with a
//! compute shader, and WebGL2 has none, so the environment map is generated at boot instead. The
//! generation is pure — directions in, half-float texels out — so it is native-tested here and the
//! wasm side only has to wrap the bytes in `Image` assets.

/// The sun's Euler angles (XYZ, radians), shared by the sky and the `DirectionalLight` so the
/// disc in the reflections and the light that casts the shadows cannot drift apart.
pub const SUN_EULER: (f32, f32, f32) = (-0.35, -0.6, 0.0);

pub mod vault;
pub mod weather;

/// A 3-vector as `[x, y, z]`, so this module stays free of Bevy types.
pub type Dir = [f32; 3];

fn normalize(v: Dir) -> Dir {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
    [v[0] / length, v[1] / length, v[2] / length]
}

fn dot(a: Dir, b: Dir) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Dir, b: Dir) -> Dir {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add(a: Dir, b: Dir) -> Dir {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: Dir, k: f32) -> Dir {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// The direction from the scene toward the sun, for [`SUN_EULER`].
///
/// Bevy's `Quat::from_euler(EulerRot::XYZ, x, y, z)` is `Rx * Ry * Rz`, and a directional light
/// points along its local −Z, so the direction toward it is that rotation applied to +Z.
pub fn sun_direction() -> Dir {
    let (rx, ry, _rz) = SUN_EULER;
    let (sin_x, cos_x) = rx.sin_cos();
    let (sin_y, cos_y) = ry.sin_cos();
    // Rz leaves +Z fixed, Ry sends it to (sin y, 0, cos y), and Rx rotates that about X.
    normalize([sin_y, -cos_y * sin_x, cos_y * cos_x])
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The sky's radiance in a direction, in linear RGB.
///
/// The values are unbounded: the sun's disc is tens of times the sky's, which is what makes a
/// polished floor carry a hot glint rather than a flat sheen.
pub fn sky(dir: Dir) -> [f32; 3] {
    let dir = normalize(dir);
    let horizon = [1.85, 1.16, 0.72];
    let zenith = [0.30, 0.48, 0.92];
    let ground_near = [0.26, 0.19, 0.14];
    let ground_far = [0.035, 0.034, 0.040];

    let mut radiance = if dir[1] >= 0.0 {
        mix(horizon, zenith, dir[1].powf(0.62))
    } else {
        mix(ground_near, ground_far, (-dir[1]).powf(0.45))
    };

    // The city's glow sitting on the horizon, warm and just below it.
    let band = (-((dir[1] - 0.01) / 0.07).powi(2)).exp();
    radiance[0] += 0.30 * band;
    radiance[1] += 0.19 * band;
    radiance[2] += 0.11 * band;

    // The sun: a broad glow plus a tight disc, both around its own direction.
    let alignment = dot(dir, sun_direction()).max(0.0);
    let glow = alignment.powf(48.0) * 2.6;
    let disc = alignment.powf(2200.0) * 46.0;
    radiance[0] += glow + disc;
    radiance[1] += (glow + disc) * 0.88;
    radiance[2] += (glow + disc) * 0.70;

    radiance
}

/// The direction a cube face's texel looks along.
///
/// The faces are in wgpu's cube order (+X, −X, +Y, −Y, +Z, −Z) and `u`/`v` run over `[-1, 1]`
/// with `v` up the image. Adjacent faces agree on their shared edge, so a field sampled this way
/// never seams.
pub fn face_direction(face: usize, u: f32, v: f32) -> Dir {
    match face {
        0 => [1.0, v, -u],
        1 => [-1.0, v, u],
        2 => [u, 1.0, -v],
        3 => [u, -1.0, v],
        4 => [u, v, 1.0],
        _ => [-u, v, -1.0],
    }
}

/// The sky averaged over a cone of half-angle `spread` around `dir`.
///
/// The cheap stand-in for a prefiltered radiance map: a centre sample plus a ring, which for a
/// sky this smooth is indistinguishable from the real convolution at these face sizes.
pub fn cone(dir: Dir, spread: f32) -> [f32; 3] {
    let dir = normalize(dir);
    if spread <= 0.0 {
        return sky(dir);
    }
    let helper = if dir[1].abs() < 0.99 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let tangent = normalize(cross(dir, helper));
    let bitangent = cross(dir, tangent);
    let centre = sky(dir);
    let mut sum = [centre[0] * 2.0, centre[1] * 2.0, centre[2] * 2.0];
    for step in 0..8 {
        let angle = step as f32 / 8.0 * std::f32::consts::TAU;
        let sample = normalize(add(
            scale(dir, spread.cos()),
            scale(
                add(scale(tangent, angle.cos()), scale(bitangent, angle.sin())),
                spread.sin(),
            ),
        ));
        let value = sky(sample);
        sum[0] += value[0];
        sum[1] += value[1];
        sum[2] += value[2];
    }
    [sum[0] / 10.0, sum[1] / 10.0, sum[2] / 10.0]
}

/// Encode an `f32` as a half-precision float.
///
/// `half` is already in the lock through bevy, but a direct dependency would rewrite the lock for
/// one conversion; the encoder is twenty lines of bit arithmetic and is tested natively. Values
/// beyond half's range saturate to infinity, which the sky's brightest sample never reaches.
pub fn to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xFF) as i32;
    let mantissa = bits & 0x007F_FFFF;
    if exponent == 0xFF {
        // Infinity or NaN stays an infinity (the sky never produces one).
        return sign | 0x7C00;
    }
    let exponent = exponent - 127 + 15;
    if exponent >= 0x1F {
        return sign | 0x7C00;
    }
    if exponent <= 0 {
        // A subnormal half: shift the implicit bit back in and round.
        if exponent < -10 {
            return sign;
        }
        let shifted = (mantissa | 0x0080_0000) >> (1 - exponent);
        let rounded = (shifted + (1 << 12)) >> 13;
        return sign | rounded as u16;
    }
    let rounded = mantissa + (1 << 12);
    let mut half_exponent = exponent as u16;
    let mut half_mantissa = (rounded >> 13) as u16;
    if half_mantissa > 0x3FF {
        half_mantissa = 0;
        half_exponent += 1;
        if half_exponent >= 0x1F {
            return sign | 0x7C00;
        }
    }
    sign | (half_exponent << 10) | half_mantissa
}

/// One cube's texels: six faces, and every face's mip chain contiguous.
///
/// That is the order wgpu's `LayerMajor` upload expects, and each texel is four half-floats.
/// `spread(level)` is the prefilter cone's half-angle, so the same buffer feeds both the sharp
/// specular map and the fully convolved diffuse one.
pub fn cube(size: u32, levels: u32, spread: impl Fn(u32) -> f32) -> Vec<u8> {
    let mut data = Vec::new();
    for face in 0..6 {
        for level in 0..levels {
            let face_size = (size >> level).max(1);
            let spread_angle = spread(level);
            for y in 0..face_size {
                for x in 0..face_size {
                    let u = (x as f32 + 0.5) / face_size as f32 * 2.0 - 1.0;
                    let v = 1.0 - (y as f32 + 0.5) / face_size as f32 * 2.0;
                    let radiance = cone(face_direction(face, u, v), spread_angle);
                    for channel in radiance {
                        data.extend_from_slice(&to_f16(channel).to_le_bytes());
                    }
                    // Opaque alpha: the environment is radiance and the shader ignores it.
                    data.extend_from_slice(&to_f16(1.0).to_le_bytes());
                }
            }
        }
    }
    data
}

/// Add the room's broad reflected light to the diffuse cube once, before
/// upload. Both the temporary sky and the downloaded HDRI describe outdoor
/// light. Neither contains the warm light returning from the stone under
/// the windows, or the cooler bounce off the plaster on the opposite wall.
/// A normal-dependent contribution lets a turning face catch the light
/// without raising exposure on the sunlit floor or bleaching reflections.
pub fn add_interior_bounce(size: u32, data: &mut [u8]) {
    use bevy_math::Vec3;
    let edge = size as usize;
    let coord = |n: usize| (n as f32 + 0.5) * 2. / size as f32 - 1.;
    let stone = Vec3::new(-0.33, -0.72, 0.61).normalize();
    let plaster = Vec3::new(0.58, 0.12, -0.81).normalize();
    for (i, texel) in data.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        let normal = Vec3::from_array(face_direction(
            i / (edge * edge),
            coord(i % edge),
            -coord(i / edge % edge),
        ))
        .normalize();
        // Broad cosine lobes wrap past the terminator of the direct sun.
        let wrap = |axis| ((normal.dot(axis) + 0.42) / 1.42).max(0.);
        let bounce =
            Vec3::new(1.34, 0.82, 0.44) * wrap(stone) + Vec3::new(0.36, 0.46, 0.58) * wrap(plaster);
        for (channel, gain) in texel
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(bounce.to_array())
        {
            // The maps carry positive linear RGBA16F. Rebase the five
            // exponent bits and align the ten mantissa bits for f32.
            // Treat subnormal or invalid radiance as black. Leave alpha alone.
            let bits = u16::from_le_bytes(*channel);
            let incoming = if (0x0400..0x7c00).contains(&bits) {
                f32::from_bits(((bits as u32) << 13) + ((127 - 15) << 23))
            } else {
                0.
            };
            channel.copy_from_slice(&to_f16(incoming + gain).to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interior_bounce_warms_downward_normals_and_keeps_alpha() {
        let mut data = to_f16(1.).to_le_bytes().repeat(6 * 4);
        add_interior_bounce(1, &mut data);
        let value = |face: usize, channel: usize| {
            let at = face * 8 + channel * 2;
            u16::from_le_bytes([data[at], data[at + 1]])
        };
        for face in 0..6 {
            assert_eq!(value(face, 3), to_f16(1.));
            for channel in 0..3 {
                assert!((to_f16(1.)..to_f16(3.)).contains(&value(face, channel)));
            }
        }
        assert!(value(3, 0) > value(3, 2));
        assert!(value(3, 0) > value(2, 0));
        assert!(value(5, 2) > value(5, 0));
    }

    #[test]
    fn the_half_encoder_matches_the_bit_patterns_that_matter() {
        assert_eq!(to_f16(0.0), 0x0000);
        assert_eq!(to_f16(1.0), 0x3C00);
        assert_eq!(to_f16(-1.0), 0xBC00);
        assert_eq!(to_f16(2.0), 0x4000);
        assert_eq!(to_f16(0.5), 0x3800);
        assert_eq!(to_f16(65504.0), 0x7BFF);
        // One ulp above 1.0 in half precision.
        assert_eq!(to_f16(1.0 + 1024f32.recip()), 0x3C01);
        // A value past half's exponent saturates rather than wrapping.
        assert_eq!(to_f16(1.0e9), 0x7C00);
    }

    #[test]
    fn the_sun_direction_is_the_light_rotations_z_axis() {
        // The same rotation, done with the algebra Bevy's Quat::from_euler(XYZ) performs.
        let direction = sun_direction();
        assert!((length(direction) - 1.0).abs() < 1e-5);
        // X = −0.35 tips the axis up, Y = −0.6 swings it away from +Z toward −X.
        assert!(
            direction[1] > 0.2,
            "the sun is above the horizon: {direction:?}"
        );
        assert!(direction[0] < -0.4, "the sun is to the west: {direction:?}");
        assert!(direction[2] > 0.6, "the sun is to the south: {direction:?}");
    }

    fn length(v: Dir) -> f32 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }

    #[test]
    fn the_sky_is_warm_at_the_horizon_and_cool_overhead() {
        let overhead = sky([0.0, 1.0, 0.0]);
        let horizon = sky([0.0, 0.02, 1.0]);
        assert!(
            overhead[2] > overhead[0],
            "the zenith is blue: {overhead:?}"
        );
        assert!(horizon[0] > horizon[2], "the horizon is warm: {horizon:?}");
        assert!(
            horizon[0] > overhead[0],
            "the horizon is brighter than the zenith"
        );
    }

    #[test]
    fn the_sun_direction_carries_the_brightest_sample() {
        let sun = sky(sun_direction());
        let elsewhere = sky([0.0, 1.0, 0.0]);
        assert!(
            sun[0] > elsewhere[0] * 8.0,
            "the disc {sun:?} should dwarf the sky {elsewhere:?}"
        );
    }

    #[test]
    fn adjacent_faces_agree_on_their_shared_edge() {
        // +X's edge at u = 1 is −Z's edge at u = −1.
        let a = normalize(face_direction(0, 1.0, 0.3));
        let b = normalize(face_direction(5, -1.0, 0.3));
        assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
        // +Y's edge at v = −1 is +Z's edge at v = 1.
        let c = normalize(face_direction(2, 0.4, -1.0));
        let d = normalize(face_direction(4, 0.4, 1.0));
        assert!((c[0] - d[0]).abs() < 1e-6 && (c[2] - d[2]).abs() < 1e-6);
    }

    #[test]
    fn the_cube_holds_every_face_at_every_mip() {
        let data = cube(8, 4, |_| 0.0);
        let texels: u32 = (0..4).map(|level| 6 * (8 >> level) * (8 >> level)).sum();
        assert_eq!(data.len() as u32, texels * 8);
    }

    #[test]
    fn a_cone_does_not_depend_on_the_length_of_its_direction() {
        // `cube` passes `face_direction`, whose corner vectors are up to √3 long.
        let unit = normalize([1.0, 1.0, 1.0]);
        let corner = face_direction(4, 1.0, 1.0);
        let from_unit = cone(unit, 0.5);
        let from_corner = cone(corner, 0.5);
        for channel in 0..3 {
            assert!(
                (from_unit[channel] - from_corner[channel]).abs() < 1e-4,
                "unit {from_unit:?} vs corner {from_corner:?}"
            );
        }
    }

    #[test]
    fn a_wider_cone_flattens_the_sun() {
        let sun = sun_direction();
        let sharp = cone(sun, 0.0);
        let blurred = cone(sun, 0.5);
        assert!(
            blurred[0] < sharp[0] * 0.5,
            "blurred {blurred:?} should be far below sharp {sharp:?}"
        );
    }
}

/// Local lighting preview. Keep linear progress so reversing midway retraces
/// the same light curve, independent of the frame rate.
#[derive(Default, Debug)]
pub struct SkyFade {
    enabled: bool,
    progress: f32,
}

impl SkyFade {
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn advance(&mut self, seconds: f32) {
        let step = seconds / 2.4;
        self.progress = (self.progress + if self.enabled { step } else { -step }).clamp(0., 1.);
    }

    pub fn blend(&self) -> f32 {
        let t = self.progress;
        t * t * (3. - 2. * t)
    }
}

#[cfg(test)]
mod twilight_tests {
    use super::SkyFade;

    #[test]
    fn changing_direction_keeps_the_current_light() {
        let mut sky = SkyFade::default();
        sky.toggle();
        sky.advance(1.2);
        assert_eq!(sky.blend(), 0.5);
        sky.toggle();
        assert_eq!(sky.blend(), 0.5);
        sky.advance(2.);
        assert_eq!(sky.blend(), 0.);
    }

    #[test]
    fn lighting_uses_elapsed_time_and_stops_at_full_strength() {
        let mut sky = SkyFade::default();
        sky.toggle();
        for _ in 0..72 {
            sky.advance(1. / 60.);
        }
        assert!((sky.blend() - 0.5).abs() < 0.00001);
        sky.advance(3.);
        assert_eq!(sky.blend(), 1.);
    }
}
