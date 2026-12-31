//! A single aircraft crossing the bay, far beyond the towers. The body, two rotors and navigation lamps each use one mesh.
//! Baked vertex colours keep the distant aircraft out of the light budget.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;

// Metres along the crossing, height above the water and distance out. The
// path clears every tower and the sky vault hides both ends.
const SPEED: f32 = 9.;
const ALTITUDE: f32 = 37.;
const OFFSHORE: f32 = 114.;
const WEAVE: f32 = 3.;
const TURN: f32 = 0.28;

#[wasm_bindgen]
extern "C" {
    type MotionPreference;
    #[wasm_bindgen(js_namespace = window, js_name = matchMedia, catch)]
    fn preference(query: &str) -> Result<MotionPreference, wasm_bindgen::JsValue>;
    #[wasm_bindgen(method, getter)]
    fn matches(this: &MotionPreference) -> bool;
}

thread_local! {
    static REDUCE: Option<MotionPreference> = preference("(prefers-reduced-motion: reduce)").ok();
}

#[derive(Component)]
pub(super) enum Aircraft {
    Airframe,
    MainRotor,
    TailRotor,
    Navigation,
    Beacon,
}

const INK: Vec3 = Vec3::new(0.012, 0.019, 0.031);
const PAINT: Vec3 = Vec3::new(0.74, 0.67, 0.53);
const CORAL: Vec3 = Vec3::new(0.95, 0.105, 0.028);
const HUB: Vec3 = Vec3::new(0., 1.41, 0.);
const TAIL: Vec3 = Vec3::new(-6.02, 0.76, -0.21);

/// Build the fuselage along +X from successive elliptical sections.
/// Darken the keel and give the canopy a strip of reflected sky.
fn hull() -> Mesh {
    // Station, centre height, half-height and half-width.
    let sections = [
        (-6.25, 0.72, 0.08, 0.065),
        (-5.85, 0.7, 0.13, 0.12),
        (-2.28, 0.26, 0.25, 0.26),
        (-1.35, 0.12, 0.66, 0.66),
        (-0.96, 0.05, 0.80, 0.82),
        (-0.16, 0.01, 0.86, 0.88),
        (-0.045, 0.01, 0.86, 0.88),
        (0.78, 0.01, 0.85, 0.86),
        (0.89, 0.01, 0.84, 0.85),
        (1.34, -0.015, 0.76, 0.78),
        (1.89, -0.13, 0.54, 0.62),
        (2.18, -0.24, 0.32, 0.42),
        (2.33, -0.28, 0.075, 0.12),
        (2.34, -0.28, 0., 0.),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for pair in sections.windows(2) {
        let x = pair[0].0;
        for i in 0..20 {
            let at = |(x, y, h, w): (f32, f32, f32, f32), j: usize| {
                let (s, c) = (TAU * j as f32 / 20.).sin_cos();
                Vec3::new(x, y + h * c, w * s)
            };
            let a = at(pair[0], i);
            let b = at(pair[0], i + 1);
            let c = at(pair[1], i + 1);
            let d = at(pair[1], i);
            let normal = (b - a).cross(d - a).normalize_or_zero();
            let band = i.min(19 - i);
            let side_window = ((-0.96..-0.16).contains(&x) || (-0.045..0.78).contains(&x))
                && (2..=5).contains(&band);
            let windscreen = (0.89..2.18).contains(&x) && band <= 5;
            let color = if side_window || windscreen {
                INK.lerp(Vec3::new(0.11, 0.34, 0.47), normal.y.max(0.))
            } else if band == 6 || x < -5.85 {
                CORAL
            } else if band > 6 {
                INK
            } else {
                PAINT * (0.46 + 0.43 * normal.y)
            };
            let start = positions.len() as u32;
            for vertex in [a, b, c, d] {
                positions.push(vertex.to_array());
                normals.push(normal.to_array());
                colors.push(color.extend(1.).to_array());
            }
            indices.extend([start, start + 1, start + 2, start, start + 2, start + 3]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

// Merge struts and trim into their moving part at startup.
fn bar(a: Vec3, b: Vec3, height: f32, width: f32, color: Vec3) -> Mesh {
    let line = b - a;
    let mesh = Mesh::from(Cuboid::new(line.length(), height, width))
        .rotated_by(Quat::from_rotation_arc(Vec3::X, line.normalize()))
        .translated_by((a + b) * 0.5);
    let colors = vec![color.extend(1.).to_array(); mesh.count_vertices()];
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn airframe() -> Mesh {
    let mut mesh = hull();
    let mut add = |a, b, h, w, color| {
        mesh.merge(&bar(a, b, h, w, color))
            .expect("indexed airframe");
    };
    add(Vec3::Y * 0.8, HUB, 0.11, 0.11, INK);
    add(
        Vec3::new(2.07, -0.47, 0.),
        Vec3::new(2.25, -0.47, 0.),
        0.13,
        0.13,
        Vec3::new(6., 5., 3.),
    );
    // Swept stabiliser, cap and horizontal tailplane.
    add(
        Vec3::new(-5.65, 0., 0.),
        Vec3::new(-6.36, 1.58, 0.),
        0.4,
        0.12,
        CORAL,
    );
    add(
        Vec3::new(-6.34, 1.53, 0.),
        Vec3::new(-6.46, 1.78, 0.),
        0.4,
        0.12,
        PAINT,
    );
    add(
        Vec3::new(-4.84, 0.56, -1.05),
        Vec3::new(-4.84, 0.56, 1.05),
        0.08,
        0.44,
        INK,
    );
    for sign in [-1., 1.] {
        let skid = |x, y| Vec3::new(x, y, 0.89 * sign);
        for x in [-0.95, 0.95] {
            add(
                Vec3::new(x, -0.52, 0.41 * sign),
                skid(x, -1.21),
                0.08,
                0.08,
                INK,
            );
        }
        add(skid(-1.64, -1.2), skid(1.59, -1.2), 0.085, 0.085, INK);
        add(skid(1.57, -1.2), skid(1.94, -1.03), 0.085, 0.085, INK);
        let nacelle = |x, y| Vec3::new(x, y, 0.23 * sign);
        add(nacelle(-1.45, 0.8), nacelle(0.38, 0.9), 0.36, 0.42, CORAL);
        add(nacelle(-1.76, 0.8), nacelle(-1.4, 0.8), 0.23, 0.24, INK);
    }
    mesh
}

fn rotor(radius: f32, chord: f32) -> Mesh {
    let mut mesh = bar(-Vec3::X * chord, Vec3::X * chord, chord, chord * 2., INK);
    for blade in 0..4 {
        let axis = Quat::from_rotation_y(TAU * blade as f32 / 4.) * Vec3::X * radius;
        for (start, end, color) in [(0.01, 0.93, INK), (0.93, 1., PAINT)] {
            mesh.merge(&bar(axis * start, axis * end, 0.045, chord, color))
                .expect("indexed blades");
        }
    }
    mesh
}

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let finish = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let mut part = |kind, mesh, translation| {
        (
            kind,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(finish.clone()),
            Transform::from_translation(translation),
            NotShadowCaster,
            Pickable::IGNORE,
        )
    };
    let lamp = |site, color| {
        bar(
            site - Vec3::X * 0.09,
            site + Vec3::X * 0.09,
            0.13,
            0.13,
            color,
        )
    };
    let mut lights = lamp(Vec3::NEG_Z * 1.05, Vec3::new(7., 0.03, 0.01));
    lights
        .merge(&lamp(Vec3::Z * 1.05, Vec3::new(0.02, 6., 1.)))
        .expect("starboard");
    commands
        .spawn(part(Aircraft::Airframe, airframe(), Vec3::ZERO))
        .with_children(|parent| {
            parent.spawn(part(Aircraft::MainRotor, rotor(4.62, 0.18), HUB));
            parent.spawn(part(Aircraft::TailRotor, rotor(0.76, 0.095), TAIL));
            parent.spawn(part(
                Aircraft::Navigation,
                lights,
                Vec3::new(-4.84, 0.56, 0.),
            ));
            parent.spawn(part(
                Aircraft::Beacon,
                lamp(Vec3::ZERO, Vec3::new(12., 0.04, 0.01)),
                Vec3::new(-6.42, 1.83, 0.),
            ));
        });
}

pub(super) fn animate(
    time: Res<Time>,
    lighting: Res<super::lighting::Lighting>,
    mut aircraft: Query<(&Aircraft, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    // Heading follows the tangent. Bank into the horizontal acceleration
    // of the bend.
    let pass = (t + 9.) % 36. - 18.;
    let phase = pass * TURN;
    let still = REDUCE.with(|query| query.as_ref().is_some_and(MotionPreference::matches));
    let (sin, cos) = phase.sin_cos();
    let night = lighting.night.blend();
    for (part, mut pose) in &mut aircraft {
        match part {
            Aircraft::Airframe => {
                pose.translation =
                    Vec3::new(SPEED * pass, ALTITUDE + 0.48 * sin, OFFSHORE + WEAVE * cos);
                let yaw = (WEAVE * TURN * sin / SPEED).atan();
                let pitch = (0.48 * TURN * cos / SPEED).atan() - 0.06;
                let bank = (-WEAVE * TURN * TURN * cos / 9.81).atan();
                pose.rotation = Quat::from_euler(EulerRot::YZX, yaw, pitch, bank);
            }
            Aircraft::MainRotor => pose.rotation = Quat::from_rotation_y(35. * t),
            Aircraft::TailRotor => {
                pose.rotation = Quat::from_rotation_z(163. * t) * Quat::from_rotation_x(TAU * 0.25);
            }
            Aircraft::Navigation => {
                // Oversized so the lamps still register across the bay.
                pose.scale = Vec3::new(1.4 + 1.2 * night, 1.4 + 1.2 * night, 1.6);
            }
            Aircraft::Beacon => {
                let pulse = if still {
                    0.5
                } else {
                    (1. - ((t * 0.84).fract() - 0.5).abs() * 8.).max(0.)
                };
                pose.scale = Vec3::splat(0.08 + pulse * (2.4 + night * 1.6));
            }
        }
    }
}
