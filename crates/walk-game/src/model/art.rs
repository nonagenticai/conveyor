//! The procedural pixel data the game's materials and sky are built from.
//!
//! No external art ships with the game: every texture is generated here at boot, from a
//! deterministic integer hash, so the wasm budget stays flat and the look is reproducible. The
//! functions are pure (no Bevy types) and native-tested — the wasm side wraps the same bytes in
//! `Image` assets.
//!
//! Every pattern tiles: the noise lattice wraps at its period, and the stripe and gradient
//! terms use whole cycles across the texture, so a tiled `uv_transform` shows no seams.

/// The default square texture size, in pixels.
pub const TEX: u32 = 256;

/// The city backdrop's width and height: a wide skyline plate.
pub const BACKDROP_W: u32 = 512;
pub const BACKDROP_H: u32 = 256;

/// One lattice sample of a deterministic integer hash, in `[0, 1)`.
fn hash(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(2_246_822_519));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Periodic value noise: `period` lattice cells across the sample space.
pub fn noise(x: f32, y: f32, period: u32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let wrap = |v: i64| (v.rem_euclid(period as i64)) as u32;
    let x0 = wrap(xi as i64);
    let y0 = wrap(yi as i64);
    let x1 = wrap(xi as i64 + 1);
    let y1 = wrap(yi as i64 + 1);
    let (u, v) = (smooth(xf), smooth(yf));
    let a = hash(x0, y0, seed);
    let b = hash(x1, y0, seed);
    let c = hash(x0, y1, seed);
    let d = hash(x1, y1, seed);
    (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
}

/// Sum of octaves of [`noise`], normalised to `[0, 1]`.
pub fn fbm(x: f32, y: f32, period: u32, seed: u32, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    let mut freq = 1.0;
    for octave in 0..octaves {
        sum += noise(
            x * freq,
            y * freq,
            period * (1 << octave),
            seed + octave * 13,
        ) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// A grey RGBA pixel.
fn grey(value: f32) -> [u8; 4] {
    let v = byte(value);
    [v, v, v, 255]
}

/// Terrazzo: a warm polished floor with dark chips and light flecks.
pub fn terrazzo(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let cloud = fbm(u * 4.0, v * 4.0, 4, 11, 3);
            let speck = noise(u * 36.0, v * 36.0, 36, 12);
            let chip = noise(u * 15.0, v * 15.0, 15, 13);
            let mut value = 0.74 + (cloud - 0.5) * 0.12;
            if chip > 0.88 {
                value = 0.46 + (chip - 0.88) * 2.0;
            }
            if speck > 0.92 {
                value = 0.96;
            }
            data.extend_from_slice(&grey(value));
        }
    }
    data
}

/// A carpet: fine fibre noise with a faint weave, low contrast.
pub fn carpet(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let fibres = fbm(u * 28.0, v * 28.0, 28, 21, 3);
            let weave = (x as f32 * std::f32::consts::PI / 2.0).sin().abs() * 0.02;
            data.extend_from_slice(&grey(0.60 + (fibres - 0.5) * 0.16 + weave));
        }
    }
    data
}

/// Wood: a straight grain along the texture's u axis, with a gentle figure.
pub fn wood(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let figure = fbm(u * 2.0, v * 2.0, 2, 31, 3);
            let t = v * 6.0 + figure * 1.4;
            let grain = 0.5 + 0.5 * (t * std::f32::consts::TAU).sin();
            let fibre = noise(u * 3.0, v * 64.0, 64, 32) * 0.10;
            data.extend_from_slice(&grey(0.60 + grain * 0.18 + fibre));
        }
    }
    data
}

/// Brushed metal: long horizontal streaks.
pub fn brushed(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let streak = noise(u * 2.0, v * 96.0, 96, 41);
            data.extend_from_slice(&grey(0.68 + (streak - 0.5) * 0.30));
        }
    }
    data
}

/// Painted plaster for the walls: broad, soft variation.
pub fn plaster(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let broad = fbm(u * 6.0, v * 6.0, 6, 51, 4);
            data.extend_from_slice(&grey(0.82 + (broad - 0.5) * 0.10));
        }
    }
    data
}

/// A metallic-roughness map: roughness in G (the material multiplies it by 1.0), metallic in B.
/// The floor's polish varies across the slab, which is what makes the sheen read as worn stone.
pub fn roughness_map(size: u32, base: f32, spread: f32, seed: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let variation = fbm(u * 8.0, v * 8.0, 8, seed, 4);
            let r = (base + (variation - 0.5) * spread).clamp(0.0, 1.0);
            data.extend_from_slice(&[0, byte(r), 0, 255]);
        }
    }
    data
}

/// The city backdrop: a dusk gradient with a lit skyline, drawn unlit on a far plane.
///
/// The plane's v axis runs up the wall and v = 0 samples the image's first row, so row 0 is
/// the plate's bottom: the ground and its haze. (The first browser pass wrote the image
/// top-down, which put the sky underground and the ground overhead — a dark navy void through
/// the glazing.)
pub fn backdrop(width: u32, height: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    let horizon = 0.30;
    for y in 0..height {
        let v = y as f32 / height as f32;
        for _x in 0..width {
            let (r, g, b) = if v < horizon {
                // The ground far below: dark asphalt, hazed towards the horizon.
                let haze = (v / horizon).powf(2.0);
                let base = 0.03 + 0.05 * haze;
                (base, base * 1.05, base * 1.15)
            } else {
                // The sky: warm at the horizon, deep blue at the zenith.
                let t = ((v - horizon) / (1.0 - horizon)).clamp(0.0, 1.0);
                (0.90 - 0.74 * t, 0.70 - 0.46 * t, 0.52 - 0.10 * t)
            };
            data.extend_from_slice(&[byte(r), byte(g), byte(b), 255]);
        }
    }
    // The skyline stands on the horizon line and rises into the sky above it.
    let horizon_row = (horizon * height as f32) as u32;
    let mut column = 0u32;
    while column < width {
        let cell = hash(column / 5, 7, 71);
        let tower_w = 8 + (cell * 30.0) as u32;
        let tower_h = ((0.05 + hash(column / 5, 9, 72) * 0.18) * height as f32) as u32;
        let start_row = horizon_row.saturating_sub(tower_h);
        let shade = 0.07 + hash(column / 5, 11, 73) * 0.07;
        for y in start_row..horizon_row.min(height) {
            for x in column..(column + tower_w).min(width) {
                let index = ((y * width + x) * 4) as usize;
                data[index] = byte(shade);
                data[index + 1] = byte(shade * 1.05);
                data[index + 2] = byte(shade * 1.3);
                // Lit windows on a 4x5 grid, warm or cool, most of them off.
                if x % 4 < 2 && y % 5 >= 2 && hash(x / 2, y / 2, 74) > 0.60 {
                    let glow = 0.55 + hash(x, y, 76) * 0.45;
                    if hash(x, y, 75) > 0.25 {
                        data[index] = byte(0.98 * glow);
                        data[index + 1] = byte(0.74 * glow);
                        data[index + 2] = byte(0.44 * glow);
                    } else {
                        data[index] = byte(0.55 * glow);
                        data[index + 1] = byte(0.70 * glow);
                        data[index + 2] = byte(0.88 * glow);
                    }
                }
            }
        }
        column += tower_w + 8 + (hash(column / 5, 13, 77) * 14.0) as u32;
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distinct(data: &[u8]) -> usize {
        let mut seen = [false; 256];
        for value in data.iter().step_by(4) {
            seen[*value as usize] = true;
        }
        seen.iter().filter(|seen| **seen).count()
    }

    #[test]
    fn every_pattern_is_the_requested_size_and_opaque() {
        for data in [
            terrazzo(TEX),
            carpet(TEX),
            wood(TEX),
            brushed(TEX),
            plaster(TEX),
            roughness_map(TEX, 0.3, 0.2, 1),
            backdrop(BACKDROP_W, BACKDROP_H),
        ] {
            assert_eq!(data.len() % 4, 0);
            assert!(data.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
        }
        assert_eq!(terrazzo(TEX).len(), (TEX * TEX * 4) as usize);
        assert_eq!(
            backdrop(BACKDROP_W, BACKDROP_H).len(),
            (BACKDROP_W * BACKDROP_H * 4) as usize
        );
    }

    #[test]
    fn the_patterns_are_deterministic() {
        assert_eq!(terrazzo(TEX), terrazzo(TEX));
        assert_eq!(wood(TEX), wood(TEX));
        assert_eq!(
            backdrop(BACKDROP_W, BACKDROP_H),
            backdrop(BACKDROP_W, BACKDROP_H)
        );
    }

    #[test]
    fn the_patterns_actually_vary() {
        for (name, data) in [
            ("terrazzo", terrazzo(TEX)),
            ("carpet", carpet(TEX)),
            ("wood", wood(TEX)),
            ("brushed", brushed(TEX)),
            ("plaster", plaster(TEX)),
            ("backdrop", backdrop(BACKDROP_W, BACKDROP_H)),
        ] {
            assert!(
                distinct(&data) > 12,
                "{name} has only {} distinct levels",
                distinct(&data)
            );
        }
    }

    #[test]
    fn the_noise_tiles_at_its_period() {
        for &(x, y) in &[(0.0, 0.0), (0.3, 1.7), (2.0, 3.0)] {
            let a = noise(x, y, 8, 5);
            let b = noise(x + 8.0, y, 8, 5);
            let c = noise(x, y + 8.0, 8, 5);
            assert!((a - b).abs() < 1e-6, "u seam at ({x}, {y})");
            assert!((a - c).abs() < 1e-6, "v seam at ({x}, {y})");
        }
    }

    #[test]
    fn the_roughness_map_keeps_metallic_at_zero() {
        for pixel in roughness_map(TEX, 0.3, 0.2, 3).as_chunks::<4>().0 {
            assert_eq!(pixel[2], 0, "the metal channel is 0");
        }
    }

    #[test]
    fn the_backdrop_writes_the_ground_first_and_the_sky_last() {
        let data = backdrop(BACKDROP_W, BACKDROP_H);
        // Row 0 is the bottom of the plate (the ground, dark); the last rows are the sky.
        let ground = &data[..4];
        let sky = &data[(((BACKDROP_H - 1) * BACKDROP_W) * 4) as usize..][..4];
        let sky_luma = sky[0] as u32 + sky[1] as u32 + sky[2] as u32;
        let ground_luma = ground[0] as u32 + ground[1] as u32 + ground[2] as u32;
        assert!(
            sky_luma > ground_luma,
            "sky {sky_luma} should be brighter than the ground {ground_luma}"
        );
    }
}
