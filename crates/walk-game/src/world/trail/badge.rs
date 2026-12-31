//! Camera-facing route signs. Draw the five small textures once at startup.
use super::image;
use crate::model::navigation::{Turn, sign::Symbol};
use bevy::prelude::*;

pub(super) const SYMBOLS: [Symbol; 5] = [
    Symbol::Turn(Turn::Left),
    Symbol::Turn(Turn::Right),
    Symbol::Turn(Turn::Back),
    Symbol::Lift,
    Symbol::Pin,
];

fn stroke(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let dir = b - a;
    let along = ((p - a).dot(dir) / dir.length_squared()).clamp(0., 1.);
    p.distance(a + dir * along)
}

// Texture space has +Y down. All five pictograms have distinct silhouettes
// so the hint remains legible without distinguishing the accent colours.
fn glyph(symbol: Symbol, p: Vec2) -> bool {
    let v = Vec2::new;
    let width = 0.079;
    match symbol {
        Symbol::Turn(Turn::Back) => {
            let bow = v(p.x, p.y.min(0.)).length();
            (p.y < 0.34 && (bow - 0.25).abs() < width)
                || stroke(v((p.x - 0.25).abs(), p.y), v(0., 0.34), v(0.17, 0.15)) < width
        }
        Symbol::Turn(turn) => {
            let x = if turn == Turn::Left { -p.x } else { p.x };
            let p = v(x, p.y);
            stroke(p, v(-0.25, 0.36), v(-0.25, -0.12)) < width
                || stroke(p, v(-0.25, -0.12), v(0.34, -0.12)) < width
                || stroke(v(x, (p.y + 0.12).abs()), v(0.34, 0.), v(0.11, 0.23)) < width
        }
        Symbol::Lift => {
            let p = if p.x < 0. { p } else { -p };
            let x = (p.x + 0.22).abs();
            (x < 0.064 && p.y.abs() < 0.33)
                || stroke(v(x, p.y), v(0., -0.33), v(0.16, -0.14)) < 0.062
        }
        Symbol::Pin => {
            let r = p.length();
            r < 0.12 || (r - 0.37).abs() < 0.07
        }
    }
}

pub(super) fn material(images: &mut Assets<Image>, symbol: Symbol) -> StandardMaterial {
    let accent = match symbol {
        Symbol::Turn(_) => [255, 201, 88, 255],
        Symbol::Lift => [97, 255, 227, 255],
        Symbol::Pin => [255, 91, 165, 255],
    };
    let mut pixels = Vec::with_capacity(96 * 96 * 4);
    for row in 0..96 {
        for col in 0..96 {
            let p = (Vec2::new(col as f32, row as f32) - Vec2::new(47.5, 40.5)) / 48.;
            let r = p.length();
            let color = if r < 0.62 && glyph(symbol, p) {
                [251, 253, 255, 255]
            } else if (0.65..0.74).contains(&r) || (p.y >= 0.68 && p.x.abs() + p.y < 1.04) {
                accent
            } else if r < 0.81 || (p.y >= 0.68 && p.x.abs() + p.y < 1.13) {
                [8, 18, 30, 240]
            } else {
                [8, 18, 30, 0]
            };
            pixels.extend_from_slice(&color);
        }
    }
    StandardMaterial {
        base_color_texture: Some(images.add(image(96, 96, pixels, true, false))),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    }
}
