//! Reusable furniture assemblies. Merge by finish before uploading so each
//! chair costs three entities including the wheels, arms and upholstery.
use super::Art;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

pub(super) struct Furniture {
    upholstery: Handle<Mesh>,
    chassis: Handle<Mesh>,
    steel: Handle<Mesh>,
    legs: Handle<Mesh>,
    keys: Handle<Mesh>,
    mouse: Handle<Mesh>,
    foliage: Handle<Mesh>,
    mug: Handle<Mesh>,
}

fn join(mesh: &mut Mesh, part: Mesh) {
    mesh.merge(&part).expect("indexed furniture triangles");
}

fn block(width: f32, height: f32, depth: f32, x: f32, y: f32, z: f32) -> Mesh {
    Mesh::from(Cuboid::new(width, height, depth)).translated_by(Vec3::new(x, y, z))
}

// Project a low-resolution unit sphere onto a rounded box (sum of
// fourth powers = 1). The gradient gives continuous normals at UV seams.
fn cushion() -> Mesh {
    let mut pad = Sphere::new(1.).mesh().uv(16, 10);
    for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        if let Some(VertexAttributeValues::Float32x3(vertices)) = pad.attribute_mut(attribute) {
            for vertex in vertices {
                let p = Vec3::from(*vertex);
                let squared = p * p;
                *vertex = if attribute == Mesh::ATTRIBUTE_POSITION {
                    (p / squared.length().sqrt()).to_array()
                } else {
                    (p * squared).normalize().to_array()
                };
            }
        }
    }
    pad
}

impl Furniture {
    pub(super) fn build(mut add: impl FnMut(Mesh) -> Handle<Mesh>) -> Self {
        let pad = cushion();
        let mut upholstery = pad
            .clone()
            .scaled_by(Vec3::new(0.26, 0.055, 0.245))
            .translated_by(Vec3::Y * 0.45);
        for (height, half_height, width, offset) in
            [(0.645, 0.122, 0.222, 0.218), (0.907, 0.154, 0.251, 0.246)]
        {
            join(
                &mut upholstery,
                pad.clone()
                    .scaled_by(Vec3::new(width, half_height, 0.047))
                    .rotated_by(Quat::from_rotation_x(0.11))
                    .translated_by(Vec3::new(0., height, offset)),
            );
        }
        let mut chassis = Mesh::from(Cylinder::new(0.046, 0.12)).translated_by(Vec3::Y * 0.131);
        let mut steel = Mesh::from(Cylinder::new(0.031, 0.306)).translated_by(Vec3::Y * 0.239);
        join(&mut steel, block(0.39, 0.043, 0.34, 0., 0.405, 0.));
        for n in 0..5 {
            let yaw = Quat::from_rotation_y(std::f32::consts::TAU * n as f32 / 5.);
            join(
                &mut chassis,
                block(0.042, 0.033, 0.255, 0., 0.102, 0.127)
                    .rotated_by(Quat::from_rotation_x(0.12))
                    .rotated_by(yaw),
            );
            join(
                &mut chassis,
                Cylinder::new(0.037, 0.04)
                    .mesh()
                    .resolution(10)
                    .build()
                    .rotated_by(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .translated_by(Vec3::new(0., 0.061, 0.247))
                    .rotated_by(yaw),
            );
        }
        join(&mut steel, block(0.076, 0.5, 0.03, 0., 0.65, 0.27));
        join(&mut steel, block(0.078, 0.035, 0.16, 0., 0.415, 0.2));
        join(&mut steel, block(0.534, 0.038, 0.045, 0., 0.415, 0.025));
        for side in [-1., 1.] {
            join(
                &mut steel,
                block(0.028, 0.204, 0.045, side * 0.254, 0.53, 0.025),
            );
            join(
                &mut upholstery,
                block(0.059, 0.032, 0.248, side * 0.254, 0.64, 0.),
            );
        }
        // Sit/stand frame with twin skids and a rear cable tray.
        let mut legs = block(1.38, 0.088, 0.133, 0., 0.683, -0.28);
        for side in [-1., 1.] {
            let x = side * 0.674;
            join(&mut legs, block(0.085, 0.692, 0.136, x, 0.384, -0.036));
            join(&mut legs, block(0.094, 0.035, 0.748, x, 0.045, 0.));
            join(&mut legs, block(0.112, 0.051, 0.632, x, 0.704, 0.));
        }
        let mut keys = block(0.162, 0.008, 0.022, 0., 0., 0.055);
        for row in 0..4 {
            for key in 0..15 {
                join(
                    &mut keys,
                    block(
                        0.024,
                        0.008,
                        0.021,
                        (key as f32 - 7.) * 0.027,
                        0.,
                        row as f32 * 0.027 - 0.055,
                    ),
                );
            }
        }
        // A small rosette of broad and upright leaves, baked into one
        // reusable mesh. All leaves grow from the same ceramic planter.
        let mut foliage = pad
            .clone()
            .scaled_by(Vec3::new(0.026, 0.10, 0.022))
            .translated_by(Vec3::Y * 0.095);
        for (count, tilt, span) in [(7, 1.05, 0.080), (5, 0.58, 0.094)] {
            for i in 0..count {
                let yaw = i as f32 * std::f32::consts::TAU / count as f32 + tilt;
                let leaf = pad
                    .clone()
                    .scaled_by(Vec3::new(0.031, span, 0.012))
                    .translated_by(Vec3::Y * span)
                    .rotated_by(Quat::from_euler(EulerRot::YXZ, yaw, tilt, 0.));
                join(&mut foliage, leaf);
            }
        }
        let mut mug = Mesh::from(Cylinder::new(0.045, 0.11));
        // Round handle, cut into the body so its join stays hidden.
        join(
            &mut mug,
            Torus::new(0.024, 0.036)
                .mesh()
                .major_resolution(18)
                .minor_resolution(6)
                .build()
                .rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .translated_by(Vec3::X * -0.045),
        );
        Self {
            mug: add(mug),
            foliage: add(foliage),
            upholstery: add(upholstery),
            chassis: add(chassis),
            steel: add(steel),
            legs: add(legs),
            keys: add(keys),
            mouse: add(pad.scaled_by(Vec3::new(0.032, 0.022, 0.053))),
        }
    }

    pub(super) fn chair(
        &self,
        parent: &mut ChildSpawnerCommands,
        art: &Art,
        x: f32,
        z: f32,
        reverse: bool,
    ) -> [Entity; 2] {
        let mut transform = Transform::from_xyz(x, 0., z);
        if reverse {
            transform.rotate_y(std::f32::consts::PI);
        }
        // The casters stay planted. Only the seat and upper frame swivel.
        parent.spawn((
            Mesh3d(self.chassis.clone()),
            MeshMaterial3d(art.dark_metal.clone()),
            transform,
            Pickable::IGNORE,
        ));
        [(&self.upholstery, &art.fabric), (&self.steel, &art.metal)].map(|(mesh, material)| {
            parent
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    transform,
                    Pickable::IGNORE,
                ))
                .id()
        })
    }

    pub(super) fn succulent(&self, parent: &mut ChildSpawnerCommands, art: &Art, x: f32, z: f32) {
        parent.spawn((
            Mesh3d(self.foliage.clone()),
            MeshMaterial3d(art.plant.clone()),
            Transform::from_xyz(x, 0.914, z),
            Pickable::IGNORE,
        ));
    }

    pub(super) fn desk(&self, parent: &mut ChildSpawnerCommands, art: &Art, x: f32, z: f32) {
        for (mesh, material, position) in [
            (&self.mug, &art.ceramic, Vec3::new(x - 0.5, 0.845, z + 0.16)),
            (&self.legs, &art.dark_metal, Vec3::new(x, 0., z)),
            (&self.keys, &art.baseboard, Vec3::new(x, 0.813, z + 0.12)),
            (
                &self.mouse,
                &art.dark_metal,
                Vec3::new(x + 0.3, 0.8, z + 0.12),
            ),
        ] {
            parent.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(position),
                Pickable::IGNORE,
            ));
        }
    }
}
