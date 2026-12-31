//! Garment patterns in bind space. Front and back occupy separate halves
//! of the dye map so the placket, hardware and pockets stay on the chest.
use crate::model::character_motion::identity::OUTFITS;
use bevy::prelude::*;

pub(super) const DYES: [[u8; 3]; OUTFITS] = [
    [24, 136, 139], // the player's petrol jacket
    [105, 53, 74],
    [62, 94, 146],
    [178, 92, 56],
    [44, 80, 83],
    [111, 92, 151],
    [195, 183, 157],
    [127, 165, 182],
    [191, 138, 64],
    [70, 74, 84],
    [104, 112, 76],
    [46, 60, 104],
    [206, 204, 194],
];

pub(super) fn project(mesh: &mut Mesh, maya: bool) {
    // Split the two small shared garments once, retaining normals,
    // UV0, and skin weights. Adjacent triangles can then use opposite panels
    // without interpolating across the whole atlas at a side seam.
    mesh.duplicate_vertices();
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return;
    };
    let mut uv = Vec::with_capacity(positions.len());
    let mut tangents = Vec::with_capacity(positions.len());
    let centre = if maya { 0.035 } else { 0.012 };
    for (triangle, directions) in positions
        .as_chunks::<3>()
        .0
        .iter()
        .zip(normals.as_chunks::<3>().0)
    {
        let depth = triangle.iter().map(|p| p[2]).sum::<f32>() / 3.;
        let panel = if depth > centre { 0. } else { 0.5 };
        // The GLBs have no tangents. Across a row of the projection the
        // tangent is perpendicular to both +Y and the surface normal.
        // Mirrored back panels need opposite handedness so +V stays up.
        // Keep one sign per triangle to avoid zero crossings at the seams.
        let sign = if directions.iter().map(|n| n[2]).sum::<f32>() < 0. {
            -1.
        } else {
            1.
        };
        for (&[x, y, _], &normal) in triangle.iter().zip(directions) {
            let tangent = (Vec3::Y.cross(Vec3::from_array(normal)) * sign).normalize_or(Vec3::X);
            tangents.push(tangent.extend(sign).to_array());
            let height = if maya {
                (y - 0.91) / 0.51
            } else {
                (y - 0.88) / 0.645
            };
            uv.push([0.5 + x / 1.10, panel + 0.5 * height.clamp(0.01, 0.99)]);
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
}

const IVORY: [u8; 3] = [234, 224, 199];
const BRASS: [u8; 3] = [222, 174, 106];
const TRIM: [u8; 3] = [32, 42, 52];

fn family(style: usize) -> usize {
    if matches!(style, 1 | 4 | 9) {
        3
    } else {
        style % 3
    }
}

// Return both dye and relief so the normal map follows the folded lapel,
// including its notch and the stitched edge along the inset shirt.
fn tailored(x: i32, v: i32, front: bool) -> (Option<[u8; 3]>, i32, f32) {
    let a = x.abs();
    if front {
        let opening = (v - 90) * 2 / 5;
        let edge = a - opening;
        if edge < 0 {
            let collar = v - 204 - (a - 30).abs();
            if collar > 0 {
                return (Some(IVORY), if collar < 3 { -48 } else { 6 }, 1.);
            }
            return (Some(IVORY), if a < 8 { -31 } else { -16 }, 0.);
        }
        let notch = (23 - 3 * (v - 198).abs()).max(0);
        let width = ((v - 90) / 2).min(46) - notch;
        if edge < width {
            let seam = edge.min(width - edge);
            return if seam < 3 {
                (None, -24, -0.5)
            } else {
                (None, 19, 1.5)
            };
        }
        if x > 64 && x < 128 && (v - x / 15 - 158).abs() <= 3 {
            return (Some(IVORY), 0, 0.8);
        }
        if a < 14 && v < 90 {
            let dy = v - if v > 61 { 78 } else { 44 };
            if x * x + 5 * dy * dy < 56 {
                return (Some(BRASS), -dy * 10, 1.3);
            }
            return (None, -16, 0.45);
        }
    } else if a < 3 {
        return (None, -21, -0.48);
    }
    (None, if a % 18 <= 1 { 12 } else { 0 }, 0.)
}

// x is lateral distance in millimetres. v runs from hem to neck in 256 rows.
// The sleeves and outer seams share a pattern across both panels.
fn pattern(style: usize, x: i32, v: i32, front: bool) -> ([u8; 3], i32) {
    let dye = DYES[style];
    let a = x.abs();
    if family(style) == 3 {
        let (trim, shade, _) = tailored(x, v, front);
        return (trim.unwrap_or(dye), shade);
    }
    let yoke = v - 187 - a.min(169) / 6 + (a - 169).max(0) / 2;
    let cuff = a - 460 - (v - 90) * 7 / 4;
    if !(16..244).contains(&v) || cuff > 0 {
        let edge = if cuff > 0 { cuff / 2 } else { v.min(255 - v) };
        if style.is_multiple_of(3) && matches!(edge, 4 | 5 | 9) {
            return (IVORY, -16);
        }
        return (dye, -48 + (a / 2 % 3) * 7);
    }

    // Double-needle side panels, continuous from the front to the back.
    // The seams taper toward the waist, then flare into the ribbed hem.
    let seam = a - panel_edge(v);
    if v < 185 && seam.abs() <= 5 {
        let stitch = seam.abs() >= 3 && v % 4 < 2;
        return (
            dye,
            if stitch {
                27
            } else if seam.abs() <= 1 {
                -35
            } else {
                -10
            },
        );
    }
    if v == 18 || v == 21 || (yoke == -5 && a < 166) {
        return (dye, if (a / 5) % 2 == 0 { 22 } else { -14 });
    }
    match style % 3 {
        0 => {
            // Sports jacket with a double welt and a stitched back chevron.
            if front && a < 8 {
                return if a < 3 {
                    (IVORY, -(v % 3) * 22)
                } else {
                    (TRIM, 0)
                };
            }
            if front && (43..94).contains(&v) {
                let welt = a - (v - 43) / 2 - 74;
                if welt.abs() <= 6 {
                    return if v >= 86 { (BRASS, 0) } else { (TRIM, 0) };
                }
            }
            if !front && a < 36 && matches!(v - a / 5, 211..=214 | 219..=222) {
                return (IVORY, 0);
            }
            if front && (52..134).contains(&a) && (172..177).contains(&v) {
                return if a < 66 { (BRASS, 0) } else { (TRIM, 0) };
            }
            match yoke {
                1..=6 | 11..=12 => (IVORY, 0),
                7..=10 | -2..=0 => (TRIM, 0),
                13.. => (dye, -43),
                _ => (dye, 0),
            }
        }
        _ => {
            // Utility overshirt and windowpane shirt. Keep the yoke and
            // pocket flaps on straight grain, the body on a fine twill.
            let checks = style % 3 == 2;
            if front && a < 14 {
                let dy = v % 25 - 12;
                if x * x + 5 * dy * dy <= 43 {
                    return (if checks { IVORY } else { BRASS }, -dy * 10);
                }
                return (dye, if a > 10 { -52 } else { -16 });
            }
            if front && (42..133).contains(&a) && (123..177).contains(&v) && (!checks || x > 0) {
                let flap = v - (a - 87).abs() / 7;
                if flap > 155 {
                    return (dye, if flap < 159 { -58 } else { 14 });
                }
                return (
                    dye,
                    if v < 126 || !(47..129).contains(&a) {
                        -42
                    } else {
                        -10
                    },
                );
            }
            if yoke >= 0 {
                return (dye, if yoke < 3 { -54 } else { -19 });
            }
            let tone = if checks {
                let line = |p| match p {
                    0..=1 => 37,
                    2..=4 => -28,
                    _ => 0,
                };
                line(a / 2 % 23) + line(v % 20)
            } else {
                0
            };
            (dye, tone)
        }
    }
}

fn panel_edge(v: i32) -> i32 {
    139 + (v - 69).abs() / 7
}

#[derive(Default)]
pub(in crate::world) struct Fabrics {
    dyes: [Option<Handle<Image>>; DYES.len()],
    relief: [Option<Handle<Image>>; 4],
}

impl Fabrics {
    pub(super) fn apply(
        &mut self,
        style: usize,
        material: &mut StandardMaterial,
        images: &mut Assets<Image>,
    ) {
        let family = family(style);
        let dye = self.dyes[style].get_or_insert_with(|| images.add(fabric(style)));
        let relief = self.relief[family].get_or_insert_with(|| images.add(normal_map(family)));
        material.base_color_texture = Some(dye.clone());
        material.normal_map_texture = Some(relief.clone());
        material.base_color_channel = bevy::mesh::UvChannel::Uv1;
        material.normal_map_channel = bevy::mesh::UvChannel::Uv1;
        material.uv_transform = bevy::math::Affine2::IDENTITY;
        material.base_color = Color::WHITE;
        material.perceptual_roughness = [0.62, 0.81, 0.86, 0.74][family];
    }
}

// Smooth compact ridges. Height and width are measured in texture pixels,
// about 2 mm on the upper body. Keep creases asymmetrical across the spine.
fn ridge(distance: f32, width: f32) -> f32 {
    let edge = (1. - (distance / width).powi(2)).max(0.);
    edge * edge
}

fn height(family: usize, x: i32, v: i32, front: bool) -> f32 {
    let a = x.abs();
    let cuff = a - 460 - (v - 90) * 7 / 4;
    if family == 3 {
        return tailored(x, v, front).2;
    }
    if !(16..244).contains(&v) || cuff > 0 {
        return 0.21 * (a / 2 % 3) as f32;
    }

    let y = v as f32;
    let u = a as f32;
    let side = x.signum() as f32;
    let mut h = -0.68 * ridge((v - 187 - a.min(169) / 6 + (a - 169).max(0) / 2) as f32, 2.);
    // The sleeve pulls towards the elbow. The body bunches just above
    // the waistband and forms diagonal tension lines at the armholes.
    if a > 188 {
        let elbow = u - 351. - 0.66 * (y - 138.);
        h += 2.2 * ridge(elbow, 18.) - 1.5 * ridge(elbow + 22., 14.);
    } else {
        let waist = y - 43. - 0.0014 * u * u - 0.036 * x as f32;
        let shoulder = y - 122. - 0.39 * u + 6. * side;
        let ease = ridge(u - 92., 97.);
        h += ease
            * (2.3 * ridge(waist, 12.) - 1.65 * ridge(waist + 10., 6.)
                + 1.15 * ridge(waist - 25. + 0.14 * u, 8.)
                - 1.28 * ridge(shoulder, 8.)
                + 1.65 * ridge(shoulder - 12., 14.));
        if v < 185 {
            h -= 0.85 * ridge(u - panel_edge(v) as f32, 5.);
        }
        if front {
            if family == 0 {
                h += 0.86 * ridge(u, 8.);
                if (43..94).contains(&v) {
                    h -= 1.15 * ridge(u - 74. - (y - 43.) * 0.5, 6.);
                }
            } else {
                h += 0.67 * ridge(u, 14.) + 1.14 * ridge(u, 7.) * ridge((v % 25 - 12) as f32, 3.);
                if (42..133).contains(&a) && (123..177).contains(&v) && (family == 1 || x > 0) {
                    h += 0.56 + 0.95 * ridge(y - (u - 87.).abs() / 7. - 159., 3.);
                }
            }
        }
    }
    h
}

fn normal_map(family: usize) -> Image {
    // Differentiate each half independently so the collar of one panel
    // cannot emboss the opposite hem. Mips suppress distant thread shimmer.
    let mut pixels = Vec::with_capacity(512 * 512 * 4);
    let mut field = vec![0.; 512 * 256];
    for front in [true, false] {
        for (i, sample) in field.iter_mut().enumerate() {
            let v = (i / 512) as i32;
            let col = (i % 512) as i32;
            let x = (2 * col - 511) * 550 / 512;
            let twill = ((col + v * 2) % 5 - 2) as f32;
            *sample = height(family, x, v, front) + twill * 0.042;
        }
        for i in 0..field.len() {
            let dx = if i.is_multiple_of(512) || i % 512 == 511 {
                0.
            } else {
                field[i - 1] - field[i + 1]
            };
            let dy = if (512..255 * 512).contains(&i) {
                field[i - 512] - field[i + 512]
            } else {
                0.
            };
            let normal = Vec3::new(dx, dy, 2.).normalize();
            pixels.extend(normal.to_array().map(|n| (128. + n * 127.) as u8));
            pixels.push(255);
        }
    }
    crate::building::materials::image(512, 512, pixels, false, false)
}

fn fabric(style: usize) -> Image {
    let mut pixels = Vec::with_capacity(512 * 512 * 4);
    for row in 0..512 {
        let v = row % 256;
        for col in 0..512 {
            let x = (2 * col - 511) * 550 / 512;
            let (rgb, shade) = pattern(style, x, v, row < 256);
            let twill = ((col + v * 2) % 5) * 3 - 6;
            // Darken the recessed waist fold slightly in ambient light.
            let waist = v as f32 - 33. - 0.0014 * (x * x) as f32 - 0.036 * x as f32;
            let crease = (-16. * ridge(waist, 7.) * ridge(x.abs() as f32 - 92., 97.)) as i32;
            pixels.extend(rgb.map(|c| (i32::from(c) + shade + twill + crease).clamp(0, 255) as u8));
            pixels.push(255);
        }
    }
    crate::building::materials::image(512, 512, pixels, true, false)
}
