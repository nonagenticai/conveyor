//! Bake complete stair flights by finish. All floors share the same five meshes.
use super::*;
use crate::model::traversal::STOREY_HEIGHT;

#[derive(Default)]
struct Assembly(Option<Mesh>);

impl Assembly {
    fn add(&mut self, size: Vec3, position: Vec3, angle: f32) {
        let part = Mesh::from(Cuboid::from_size(size))
            .rotated_by(Quat::from_rotation_x(angle))
            .translated_by(position);
        match &mut self.0 {
            Some(mesh) => mesh.merge(&part).expect("indexed stair boxes"),
            None => self.0 = Some(part),
        }
    }

    fn upload(self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        meshes.add(self.0.expect("stair finish has geometry"))
    }
}

pub(super) fn assembly(
    meshes: &mut Assets<Mesh>,
    art: &Art,
) -> [(Handle<Mesh>, Handle<StandardMaterial>); 5] {
    let width = STAIR_RIGHT - STAIR_LEFT;
    let run = STAIR_TOP - STAIR_BOTTOM;
    let length = run.hypot(STOREY_HEIGHT);
    let angle = -STOREY_HEIGHT.atan2(run);
    let mut stone = Assembly::default();
    let mut steel = Assembly::default();
    let mut frame = Assembly::default();
    let mut light = Assembly::default();
    let mut walnut = Assembly::default();

    for step in 0..STAIR_STEPS {
        let t = step as f32 + 0.5;
        let y = t * STAIR_RISER;
        let z = t * STAIR_TREAD;
        stone.add(
            Vec3::new(width, 0.26, STAIR_TREAD),
            Vec3::new(0., y - 0.13, z),
            0.,
        );
        // Recessed anti-slip stripe along the leading edge and paired
        // guide lights on the riser. Keep the walking surface at its original height.
        let edge = z - STAIR_TREAD * 0.5;
        steel.add(
            Vec3::new(width - 0.10, 0.022, 0.052),
            Vec3::new(0., y - 0.009, edge + 0.025),
            0.,
        );
        frame.add(
            Vec3::new(width - 0.10, 0.006, 0.017),
            Vec3::new(0., y, edge + 0.064),
            0.,
        );
        for side in [-1., 1.] {
            light.add(
                Vec3::new(0.20, 0.018, 0.012),
                Vec3::new(side * (width * 0.5 - 0.32), y - 0.056, edge),
                0.,
            );
        }
    }

    // Clad the exposed underside of the flight above the player. Slightly
    // inset both ends to keep the fascia within the stair opening.
    let slope = |x, y| Vec3::new(x, STOREY_HEIGHT * 0.5 + y, run * 0.5);
    walnut.add(
        Vec3::new(width - 0.04, 0.05, length - 0.12),
        slope(0., -0.37),
        angle,
    );
    for side in [-1., 1.] {
        let x = side * (width * 0.5 - 0.10);
        frame.add(Vec3::new(0.12, 0.18, length - 0.16), slope(x, -0.26), angle);
        light.add(
            Vec3::new(0.035, 0.012, length - 0.28),
            slope(x * 0.68, -0.407),
            angle,
        );
        // Walnut handrail, lower steel rail and continuous inset light.
        walnut.add(Vec3::new(0.083, 0.062, length), slope(x, 1.02), angle);
        steel.add(Vec3::new(0.033, 0.034, length), slope(x, 0.51), angle);
        light.add(
            Vec3::new(0.024, 0.016, length - 0.08),
            slope(x - side * 0.027, 0.976),
            angle,
        );
        for n in 0..=4 {
            let t = n as f32 * 0.25;
            frame.add(
                Vec3::new(0.052, 1.04, 0.052),
                Vec3::new(x, t * STOREY_HEIGHT + 0.5, t * run),
                0.,
            );
        }
    }
    [
        (stone.upload(meshes), art.concrete.clone()),
        (steel.upload(meshes), art.metal.clone()),
        (frame.upload(meshes), art.dark_metal.clone()),
        (light.upload(meshes), art.cove.clone()),
        (walnut.upload(meshes), art.wood.clone()),
    ]
}
