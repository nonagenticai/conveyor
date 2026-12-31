//! A single shared draw mesh, built in millimetres in the head joint's frame.
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const PAD: [u8; 3] = [32, 29, 34];
const SHELL: [u8; 3] = [54, 63, 76];
const METAL: [u8; 3] = [228, 172, 103];

fn finish(mesh: &mut Mesh, rgb: [u8; 3]) {
    let [r, g, b] = rgb;
    let color = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; mesh.count_vertices()]);
}

pub(super) fn build() -> Mesh {
    let mut band = Torus::new(89., 100.)
        .mesh()
        .angle_range(0.0..=PI)
        .major_resolution(32)
        .minor_resolution(10)
        .build()
        .rotated_by(Quat::from_rotation_x(-FRAC_PI_2))
        .scaled_by(Vec3::new(1., 1.08, 2.8))
        .translated_by(Vec3::Y * 69.);
    finish(&mut band, PAD);
    let mut add = |mut piece: Mesh, rgb| {
        finish(&mut piece, rgb);
        band.merge(&piece).expect("indexed headphone triangles");
    };
    for side in [-1_f32, 1.] {
        let centre = |x: f32, y| Vec3::new(side * x, y, 0.);
        let ring = |radius: f32, tube: f32, x| {
            Torus::new(radius - tube, radius + tube)
                .mesh()
                .major_resolution(24)
                .minor_resolution(8)
                .build()
                .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
                .scaled_by(Vec3::new(1., 1.18, 1.))
                .translated_by(centre(x, 19.))
        };
        add(ring(30., 11., 84.), PAD);
        add(
            Mesh::from(Cuboid::new(7., 35., 20.)).translated_by(centre(94.5, 58.)),
            METAL,
        );
        add(
            Sphere::new(1.)
                .mesh()
                .uv(24, 12)
                .scaled_by(Vec3::new(16., 45., 39.))
                .translated_by(centre(99., 19.)),
            SHELL,
        );
        add(ring(26., 1.8, 111.), METAL);
    }
    band
}

pub(super) fn fit(maya: bool, seed: usize) -> Transform {
    // Measured ear centres are 8 mm behind the origin. The smaller rig
    // has a lower crown. Clear the extra volume of swept and curly cuts.
    let cut = (seed >> 4) % 7;
    let height = match (maya, cut) {
        (true, 0) => 0.84,
        (true, _) => 0.94,
        (false, 0) => 1.,
        (false, 4) => 1.14,
        (false, _) => 1.09,
    };
    let width = if maya { 0.95 } else { 1. };
    Transform::from_xyz(0., 0., -0.008).with_scale(Vec3::new(width, height, width) * 0.001)
}
