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
    noise_xy(x, y, period, period, seed)
}

/// Periodic value noise with a period per axis.
///
/// A pattern tiles only when each axis' frequency is a whole number of its period: the sound
/// grain's streaks run fine across `v` and broad across `u`, and one shared period cannot satisfy
/// both, so the fine axis and the broad axis each get their own.
pub fn noise_xy(x: f32, y: f32, period_x: u32, period_y: u32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let wrap = |v: i64, period: u32| (v.rem_euclid(period as i64)) as u32;
    let x0 = wrap(xi as i64, period_x);
    let y0 = wrap(yi as i64, period_y);
    let x1 = wrap(xi as i64 + 1, period_x);
    let y1 = wrap(yi as i64 + 1, period_y);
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

/// The floor is laid in this many slabs across the texture, in each axis.
pub const SLABS: f32 = 2.0;

/// The width of a grout joint, as a fraction of one slab.
const GROUT_WIDTH: f32 = 0.022;

/// How far into the grout a texel is: 0 on the slab, 1 in the joint, ramped over the joint's
/// width so the joint reads with a bevel rather than a one-texel line.
fn grout(u: f32, v: f32) -> f32 {
    let fu = (u * SLABS).fract();
    let fv = (v * SLABS).fract();
    let du = fu.min(1.0 - fu);
    let dv = fv.min(1.0 - fv);
    let d = du.min(dv);
    1.0 - smooth((d / GROUT_WIDTH).clamp(0.0, 1.0))
}

/// The per-slab tint of the stone: each slab is cut from a slightly different block.
fn slab_tint(u: f32, v: f32) -> f32 {
    let sx = (u * SLABS).floor() as u32;
    let sy = (v * SLABS).floor() as u32;
    0.86 + hash(sx, sy, 17) * 0.22
}

/// Polished stone slabs: a warm, large-format floor with grout joints and a faint cloud in the
/// stone. This is the surface the sun rakes across, so its relief is the grout bevel plus the
/// stone's own undulation.
pub fn stone_slabs(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let cloud = fbm(u * 6.0, v * 6.0, 6, 11, 4);
            let speck = noise(u * 64.0, v * 64.0, 64, 12);
            let joint = grout(u, v);
            // The stone: its slab's tint, a soft cloud, a fine aggregate speckle.
            let stone = slab_tint(u, v) * (0.94 + (cloud - 0.5) * 0.13 + (speck - 0.5) * 0.05);
            // The joint: a warm dark that reads as shadow between slabs.
            let value = stone * (1.0 - joint) + 0.24 * joint;
            data.extend_from_slice(&grey(value));
        }
    }
    data
}

/// The stone floor's height field: the joint is cut below the slab's face.
pub fn stone_height(u: f32, v: f32) -> f32 {
    let cloud = fbm(u * 6.0, v * 6.0, 6, 11, 4);
    let speck = noise(u * 64.0, v * 64.0, 64, 12);
    (1.0 - grout(u, v)) * 0.85 + cloud * 0.10 + speck * 0.05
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
            // The grain runs along u: broad across the board, fine down its length. Each axis
            // needs its own period for the pattern to tile (it did not, measured 2026-12-03:
            // `wood seams at u`).
            let fibre = noise_xy(u * 3.0, v * 64.0, 3, 64, 32) * 0.10;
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
            let streak = noise_xy(u * 2.0, v * 96.0, 2, 96, 41);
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

/// The carpet's height field: the pile's tufts.
pub fn carpet_height(u: f32, v: f32) -> f32 {
    fbm(u * 28.0, v * 28.0, 28, 21, 3)
}

/// The timber's height field: the grain's ridges, running along u.
pub fn wood_height(u: f32, v: f32) -> f32 {
    let figure = fbm(u * 2.0, v * 2.0, 2, 31, 3);
    let t = v * 6.0 + figure * 1.4;
    let grain = 0.5 + 0.5 * (t * std::f32::consts::TAU).sin();
    grain * 0.8 + noise_xy(u * 3.0, v * 64.0, 3, 64, 32) * 0.2
}

/// The brushed metal's height field: long streaks along u.
pub fn brushed_height(u: f32, v: f32) -> f32 {
    noise_xy(u * 2.0, v * 96.0, 2, 96, 41)
}

/// The plaster's height field: the trowel's orange-peel, two scales deep.
pub fn plaster_height(u: f32, v: f32) -> f32 {
    fbm(u * 24.0, v * 24.0, 24, 52, 3) * 0.7 + fbm(u * 96.0, v * 96.0, 96, 53, 2) * 0.3
}

fn normalize3(x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    let length = (x * x + y * y + z * z).sqrt().max(1e-6);
    (x / length, y / length, z / length)
}

/// The tangent-space normal map of a tiling height field.
///
/// `height` is sampled on the texture's own lattice and its neighbours wrap at the texture edge,
/// so the normal map tiles exactly as the albedo it belongs to does. `strength` is the relief's
/// slope per texel: the same field read at 256 px and at 512 px then carries the same relief,
/// rather than flattening as the texel density rises.
///
/// The green channel is written for the +v tangent the mikktspace basis gives a mesh whose UVs
/// run with its axes, which is what every primitive in the game's building has.
pub fn normal_map(size: u32, height: impl Fn(f32, f32) -> f32, strength: f32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let step = 1.0 / size as f32;
    // Cache one sample per texel. Each height contributes to four normals,
    // and layered noise runs synchronously on the browser's main thread.
    let size = size as usize;
    let mut field = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            field.push(height(x as f32 * step, y as f32 * step));
        }
    }
    for y in 0..size {
        let row = y * size;
        let above = if y == 0 { size - 1 } else { y - 1 } * size;
        let below = (y + 1) % size * size;
        for x in 0..size {
            let left = if x == 0 { size - 1 } else { x - 1 };
            let right = (x + 1) % size;
            // The image's rows run down the v axis, so +y in the image is -v in tangent space.
            let dx = (field[row + right] - field[row + left]) * strength;
            let dy = (field[below + x] - field[above + x]) * strength;
            let (nx, ny, nz) = normalize3(-dx, dy, 1.0);
            data.extend_from_slice(&[
                byte(nx * 0.5 + 0.5),
                byte(ny * 0.5 + 0.5),
                byte(nz * 0.5 + 0.5),
                255,
            ]);
        }
    }
    data
}

/// Append box-filtered RGBA8 mip levels to the decoded image. Reserve the
/// complete chain once, including thin levels of non-square textures.
pub fn mip_chain(mut data: Vec<u8>, width: u32, height: u32) -> (Vec<u8>, u32) {
    let (mut w, mut h) = (width as usize, height as usize);
    if w == 0 || h == 0 || data.len() != w * h * 4 {
        return (data, 1);
    }
    let levels = w.max(h).ilog2() + 1;
    let extra: usize = (1..levels)
        .map(|i| (w >> i).max(1) * (h >> i).max(1) * 4)
        .sum();
    data.reserve_exact(extra);
    let mut start = 0;
    for _ in 1..levels {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let next = data.len();
        let right = if w == 1 { 0 } else { 4 };
        let down = if h == 1 { 0 } else { 4 * w };
        for y in 0..nh {
            for x in 0..nw {
                let base = start + (y * 2 * w + x * 2) * 4;
                for i in base..base + 4 {
                    let sum = data[i] as u16
                        + data[i + right] as u16
                        + data[i + down] as u16
                        + data[i + down + right] as u16;
                    data.push((sum / 4) as u8);
                }
            }
        }
        start = next;
        w = nw;
        h = nh;
    }
    (data, levels)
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

/// Rain in a repeating four-metre tile. Wrap both edges, including the
/// windward edge, so a streak doesn't pop as it passes a tile boundary.
/// The glass layer uses stationary beads with a shadow and a bright rim.
pub fn rainfall(beads: bool) -> Vec<u8> {
    let mut tile = vec![0; 512 * 512 * 4];
    for pixel in tile.as_chunks_mut::<4>().0 {
        pixel[..3].fill(255);
    }
    let mut draw = |x: i32, y: i32, shade: u8, alpha: u8| {
        let offset = ((y & 511) * 512 + (x & 511)) as usize * 4;
        tile[offset..offset + 4].copy_from_slice(&[shade, shade, shade, alpha]);
    };
    for i in 0..if beads { 860 } else { 190 } {
        let x = (hash(i, 1, 237) * 512.) as i32;
        let y = (hash(i, 2, 237) * 512.) as i32;
        let size = hash(i, 3, 237);
        if beads {
            let r = 0.6 + size.powi(5) * 2.4;
            for dy in -4..=4 {
                for dx in -3..=3 {
                    let v = dy as f32 * 0.8 / r;
                    let d = (dx as f32 / r).powi(2) + v * v;
                    if d < 1. {
                        draw(
                            x + dx,
                            y + dy,
                            if v < 0. { 25 } else { 255 },
                            (60. + 160. * d) as u8,
                        );
                    }
                }
            }
        } else {
            let length = 9 + (size * 27.) as i32;
            for j in 0..length {
                let u = j as f32 * 0.18;
                let a = (j as f32 / length as f32) * (90. + 150. * size);
                draw(x + u as i32, y + j, 255, (a * (1. - u.fract())) as u8);
                draw(x + u as i32 + 1, y + j, 255, (a * u.fract()) as u8);
            }
        }
    }
    tile
}

/// A glass office elevation. Group neighbouring lights into suites, then
/// vary the blinds and reflections pane by pane behind the bronze framing.
pub fn facade() -> Vec<u8> {
    elevation(false)
}

/// Additive layer for the skyline. Only occupied suites emit through the blinds.
pub fn office_windows() -> Vec<u8> {
    elevation(true)
}

fn elevation(windows_only: bool) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(128 * 256 * 4);
    for y in 0..256 {
        for x in 0..128 {
            let bay = x / 16;
            let floor = y / 16;
            let suite = hash(bay / 2, floor, 213);
            let tint = (hash(bay, floor, 214) * 28.) as u8;
            let lit = suite > 0.69 && y % 16 > 5 + u32::from(tint) / 5 && x % 16 > 1 && x % 8 != 0;
            let [r, g, b] = if windows_only && !lit {
                [0, 0, 0]
            } else if y % 16 < 4 || x % 16 == 0 {
                [29, 38, 51]
            } else if y % 16 == 4 || x % 16 == 1 {
                [114, 105, 104]
            } else if x % 8 == 0 {
                [47, 54, 68]
            } else if lit {
                if suite > 0.9 {
                    [132 + tint, 164 + tint, 197 + tint]
                } else {
                    [224 + tint, 167 + tint, 99 + tint]
                }
            } else {
                let dusk = (x / 4) as u8 + tint;
                [46 + dusk, 65 + dusk / 2, 88 + dusk / 3]
            };
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
    }
    pixels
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
        let roof = (horizon_row + tower_h).min(height);
        let shade = 0.07 + hash(column / 5, 11, 73) * 0.07;
        for y in horizon_row..roof {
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

    #[test]
    fn mip_chain_keeps_the_base_and_filters_thin_levels_in_place() {
        let original: Vec<u8> = (0..32).collect();
        let (data, levels) = mip_chain(original.clone(), 4, 2);
        assert_eq!(levels, 3);
        assert_eq!(&data[..32], &original);
        assert_eq!(
            &data[32..],
            &[10, 11, 12, 13, 18, 19, 20, 21, 14, 15, 16, 17]
        );
        let (thin, _) = mip_chain(original, 1, 8);
        assert_eq!(&thin[thin.len() - 4..], &[14, 15, 16, 17]);
    }

    #[test]
    fn normal_map_samples_each_height_once_with_wrapped_edges() {
        let calls = std::cell::Cell::new(0);
        let map = normal_map(
            3,
            |u, v| {
                calls.set(calls.get() + 1);
                u + v
            },
            1.,
        );
        assert_eq!(calls.get(), 9);
        assert!(map[0] > 128 && map[1] < 128);
        assert!(map[16] < 128 && map[17] > 128);
    }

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
            stone_slabs(TEX),
            carpet(TEX),
            wood(TEX),
            brushed(TEX),
            plaster(TEX),
            roughness_map(TEX, 0.3, 0.2, 1),
            normal_map(TEX, stone_height, 4.0),
            backdrop(BACKDROP_W, BACKDROP_H),
            facade(),
        ] {
            assert_eq!(data.len() % 4, 0);
            assert!(data.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
        }
        assert_eq!(facade().len(), 128 * 256 * 4);
        assert_eq!(stone_slabs(TEX).len(), (TEX * TEX * 4) as usize);
        assert_eq!(
            backdrop(BACKDROP_W, BACKDROP_H).len(),
            (BACKDROP_W * BACKDROP_H * 4) as usize
        );
    }

    #[test]
    fn the_patterns_are_deterministic() {
        assert_eq!(stone_slabs(TEX), stone_slabs(TEX));
        assert_eq!(wood(TEX), wood(TEX));
        assert_eq!(facade(), facade());
        assert_eq!(
            backdrop(BACKDROP_W, BACKDROP_H),
            backdrop(BACKDROP_W, BACKDROP_H)
        );
    }

    #[test]
    fn the_patterns_actually_vary() {
        for (name, data) in [
            ("stone", stone_slabs(TEX)),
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
    fn the_normal_map_is_a_unit_vector_that_leans() {
        let data = normal_map(TEX, stone_height, 6.0);
        let mut leaned = 0;
        for pixel in data.as_chunks::<4>().0 {
            let (x, y, z) = (
                pixel[0] as f32 / 127.5 - 1.0,
                pixel[1] as f32 / 127.5 - 1.0,
                pixel[2] as f32 / 127.5 - 1.0,
            );
            let length = (x * x + y * y + z * z).sqrt();
            // The 8-bit quantisation leaves a little slack around the unit sphere.
            assert!((length - 1.0).abs() < 0.06, "normal of length {length}");
            assert!(
                z > 0.0,
                "a normal map's blue channel points out of the surface"
            );
            if x.abs() > 0.25 || y.abs() > 0.25 {
                leaned += 1;
            }
        }
        assert!(leaned > TEX * TEX / 20, "only {leaned} texels lean at all");
    }

    #[test]
    fn the_height_fields_tile_exactly() {
        // The normal map samples its neighbours with a wrap, so the relief only stays seamless
        // if the fields themselves are exactly periodic over the texture.
        for &(u, v) in &[(0.0, 0.0), (0.21, 0.66), (0.5, 0.13)] {
            for (name, field) in [
                ("stone", stone_height as fn(f32, f32) -> f32),
                ("carpet", carpet_height),
                ("wood", wood_height),
                ("brushed", brushed_height),
                ("plaster", plaster_height),
            ] {
                let here = field(u, v);
                assert!(
                    (here - field(u + 1.0, v)).abs() < 1e-5,
                    "{name} seams at u = {u}"
                );
                assert!(
                    (here - field(u, v + 1.0)).abs() < 1e-5,
                    "{name} seams at v = {v}"
                );
            }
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
    fn windows_match_suites_and_leave_mullions_dark() {
        let mask = office_windows();
        let base = facade();
        let mut count = 0;
        for (i, pixel) in mask.as_chunks::<4>().0.iter().enumerate() {
            if pixel[0] != 0 {
                assert_eq!(pixel, &base[i * 4..i * 4 + 4]);
                assert_ne!(i % 8, 0);
                assert!(i / 128 % 16 > 5);
                count += 1;
            }
        }
        assert!((1000..12000).contains(&count));
    }

    #[test]
    fn the_backdrop_writes_the_ground_first_and_the_sky_last() {
        let data = backdrop(BACKDROP_W, BACKDROP_H);
        let above_horizon = ((BACKDROP_H / 3) * BACKDROP_W * 4) as usize;
        let row = &data[above_horizon..][..(BACKDROP_W * 4) as usize];
        assert!(
            row.as_chunks::<4>().0.iter().any(|pixel| pixel[0] < 60),
            "missing towers"
        );
        assert!(
            row.as_chunks::<4>().0.iter().any(|pixel| pixel[0] > 200),
            "missing sky"
        );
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
