//! Things people carry. Each is one small mesh with its colours baked into
//! the vertices, shared by everyone and hung from an animated joint.
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use crate::model::routine::Activity;

/// An object that is only in the hand some of the time.
#[derive(Component)]
pub(in crate::world) struct Held {
    pub(super) owner: Entity,
    pub(super) item: Item,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::world) enum Item {
    Phone,
    Cup,
    Umbrella,
}

impl Item {
    pub(super) fn used_in(self, activity: Activity) -> bool {
        match activity {
            Activity::Screen | Activity::Call => self == Self::Phone,
            Activity::Coffee => self == Self::Cup,
            Activity::Rest => false,
        }
    }
}

pub(super) struct Props {
    phone: Handle<Mesh>,
    cup: Handle<Mesh>,
    umbrella: Handle<Mesh>,
    lanyards: [Handle<Mesh>; 2],
    packs: [Handle<Mesh>; 2],
    paint: Handle<StandardMaterial>,
    canopies: [Handle<StandardMaterial>; 5],
}

const CANOPIES: [[u8; 3]; 5] = [
    [176, 52, 62],
    [42, 74, 128],
    [226, 184, 72],
    [54, 110, 98],
    [206, 210, 214],
];

fn tinted(mesh: impl Into<Mesh>, [r, g, b]: [u8; 3]) -> Mesh {
    let mut mesh = mesh.into();
    let colour = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
    let count = mesh.count_vertices();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![colour; count]);
    mesh
}

/// All parts carry the same four attributes, so a merge cannot fail.
fn join(parts: impl IntoIterator<Item = Mesh>) -> Mesh {
    let mut parts = parts.into_iter();
    let mut whole = parts.next().unwrap_or_else(|| Cuboid::default().into());
    for part in parts {
        if let Err(error) = whole.merge(&part) {
            warn!("prop part skipped: {error}");
        }
    }
    whole
}

/// A flat strip from one point to another. Always built upwards, so that its
/// broad side stays towards the front instead of twisting round the run.
fn strap(from: Vec3, to: Vec3, width: f32, colour: [u8; 3]) -> Mesh {
    let run = if to.y < from.y { from - to } else { to - from };
    tinted(
        Cuboid::new(width, run.length() + width * 0.4, 0.004),
        colour,
    )
    .rotated_by(Quat::from_rotation_arc(Vec3::Y, run.normalize_or(Vec3::Y)))
    .translated_by((from + to) * 0.5)
}

/// Where a strap lies on each rig's own top, from behind the shoulder over
/// the ridge and down the chest. Measured in the chest joint's frame.
const CORD_SAM: [Vec3; 6] = [
    Vec3::new(0.060, 0.278, -0.004),
    Vec3::new(0.060, 0.341, 0.060),
    Vec3::new(0.064, 0.311, 0.130),
    Vec3::new(0.058, 0.205, 0.163),
    Vec3::new(0.035, 0.110, 0.202),
    Vec3::new(0.004, 0.055, 0.196),
];
const CORD_MAYA: [Vec3; 6] = [
    Vec3::new(0.060, 0.270, -0.042),
    Vec3::new(0.060, 0.293, 0.004),
    Vec3::new(0.060, 0.262, 0.064),
    Vec3::new(0.055, 0.205, 0.106),
    Vec3::new(0.038, 0.105, 0.148),
    Vec3::new(0.004, 0.045, 0.138),
];
const STRAP_SAM: [Vec3; 7] = [
    Vec3::new(0.105, 0.262, -0.045),
    Vec3::new(0.105, 0.292, 0.000),
    Vec3::new(0.105, 0.328, 0.060),
    Vec3::new(0.105, 0.322, 0.098),
    Vec3::new(0.105, 0.255, 0.140),
    Vec3::new(0.105, 0.110, 0.196),
    Vec3::new(0.126, 0.000, 0.168),
];
const STRAP_MAYA: [Vec3; 6] = [
    Vec3::new(0.068, 0.255, -0.050),
    Vec3::new(0.068, 0.294, 0.000),
    Vec3::new(0.068, 0.286, 0.036),
    Vec3::new(0.068, 0.220, 0.100),
    Vec3::new(0.068, 0.105, 0.148),
    Vec3::new(0.084, 0.000, 0.120),
];

/// Both shoulders' runs along one of the paths above.
fn straps(path: &[Vec3], width: f32, colour: [u8; 3]) -> Vec<Mesh> {
    let mut parts = Vec::with_capacity(path.len() * 2);
    for mirror in [Vec3::ONE, Vec3::new(-1., 1., 1.)] {
        parts.extend(
            path.windows(2)
                .map(|run| strap(run[0] * mirror, run[1] * mirror, width, colour)),
        );
    }
    parts
}

fn lanyard(maya: bool) -> Mesh {
    const CORD: [u8; 3] = [214, 74, 128];
    let path = if maya { &CORD_MAYA } else { &CORD_SAM };
    let card = path[5] - Vec3::Y * 0.045;
    let mut parts = straps(path, 0.011, CORD);
    parts.extend([
        tinted(Cuboid::new(0.058, 0.084, 0.004), [236, 236, 230]).translated_by(card),
        tinted(Cuboid::new(0.058, 0.020, 0.005), CORD).translated_by(card + Vec3::Y * 0.030),
        tinted(Cuboid::new(0.024, 0.028, 0.005), [84, 92, 108])
            .translated_by(card - Vec3::new(0.012, 0.006, 0.)),
    ]);
    join(parts)
}

fn backpack(maya: bool) -> Mesh {
    const CLOTH: [u8; 3] = [58, 66, 78];
    const TRIM: [u8; 3] = [188, 126, 74];
    let (size, lift, back) = if maya {
        (0.84, 0.080, -0.028)
    } else {
        (1., 0.095, 0.)
    };
    let mut parts = if maya {
        straps(&STRAP_MAYA, 0.027, CLOTH)
    } else {
        straps(&STRAP_SAM, 0.032, CLOTH)
    };
    parts.extend(
        [
            tinted(Capsule3d::new(0.125, 0.14), CLOTH)
                .scaled_by(Vec3::new(1.05, 1., 0.62))
                .translated_by(Vec3::Z * -0.115),
            tinted(Cuboid::new(0.19, 0.13, 0.05), [74, 83, 96])
                .translated_by(Vec3::new(0., -0.055, -0.180)),
            tinted(Cuboid::new(0.15, 0.008, 0.054), TRIM)
                .translated_by(Vec3::new(0., -0.005, -0.180)),
        ]
        .map(|part| {
            part.scaled_by(Vec3::splat(size))
                .translated_by(Vec3::new(0., lift, back))
        }),
    );
    join(parts)
}

impl Props {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let phone = join([
            tinted(Cuboid::new(0.071, 0.148, 0.008), [26, 27, 33]),
            tinted(Cuboid::new(0.065, 0.138, 0.0085), [142, 190, 222]),
        ]);
        let cup = join([
            tinted(
                ConicalFrustum {
                    radius_top: 0.040,
                    radius_bottom: 0.029,
                    height: 0.105,
                },
                [238, 232, 220],
            ),
            tinted(
                ConicalFrustum {
                    radius_top: 0.0385,
                    radius_bottom: 0.0345,
                    height: 0.042,
                },
                [150, 92, 58],
            )
            .translated_by(Vec3::NEG_Y * 0.004),
            tinted(Cylinder::new(0.042, 0.011), [44, 40, 42]).translated_by(Vec3::Y * 0.057),
        ]);
        // The grip is the origin. The canopy sits over the head behind it.
        let umbrella = join([
            tinted(Cylinder::new(0.008, 0.92), [70, 70, 76]).translated_by(Vec3::Y * 0.36),
            tinted(
                Cone {
                    radius: 0.58,
                    height: 0.23,
                }
                .mesh()
                .resolution(8)
                .build(),
                [255, 255, 255],
            )
            .translated_by(Vec3::Y * 0.76),
        ]);
        let cloth = StandardMaterial {
            perceptual_roughness: 0.62,
            ..default()
        };
        Self {
            phone: meshes.add(phone),
            cup: meshes.add(cup),
            umbrella: meshes.add(umbrella),
            lanyards: [false, true].map(|maya| meshes.add(lanyard(maya))),
            packs: [false, true].map(|maya| meshes.add(backpack(maya))),
            canopies: CANOPIES.map(|[r, g, b]| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb_u8(r, g, b),
                    ..cloth.clone()
                })
            }),
            paint: materials.add(cloth),
        }
    }

    /// Fitted to the chest already, so it hangs from the joint unmoved.
    fn worn(&self, commands: &mut Commands, chest: Entity, mesh: &Handle<Mesh>) {
        commands.entity(chest).with_child((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(self.paint.clone()),
            Transform::default(),
            Pickable::IGNORE,
            bevy::light::NotShadowCaster,
        ));
    }

    pub(super) fn lanyard(&self, commands: &mut Commands, chest: Entity, maya: bool) {
        self.worn(commands, chest, &self.lanyards[usize::from(maya)]);
    }

    pub(super) fn pack(&self, commands: &mut Commands, chest: Entity, maya: bool) {
        self.worn(commands, chest, &self.packs[usize::from(maya)]);
    }

    /// Phone and cup in the right hand, hidden until they are wanted.
    pub(super) fn hand(&self, commands: &mut Commands, hand: Entity, owner: Entity, maya: bool) {
        let size = if maya { 0.88 } else { 1. };
        // Out of the right palm, and from the little finger to the index.
        let out = Vec3::new(-0.634, -0.06, 0.77).normalize();
        let across = Vec3::new(0.715, 0.343, 0.615);
        let across = (across - out * across.dot(out)).normalize();
        let palm = Vec3::new(-0.003, 0.092, -0.010) * size;
        let phone = Mat3::from_cols(across, out.cross(across), out);
        let cup = Mat3::from_cols(across.cross(out), across, out);
        for (item, mesh, at, frame) in [
            (Item::Phone, &self.phone, palm + out * 0.024, phone),
            (Item::Cup, &self.cup, palm + out * 0.050, cup),
        ] {
            commands.entity(hand).with_child((
                Held { owner, item },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(self.paint.clone()),
                Transform::from_translation(at).with_rotation(Quat::from_mat3(&frame)),
                Visibility::Hidden,
                Pickable::IGNORE,
                bevy::light::NotShadowCaster,
            ));
        }
    }

    /// Carried in front of the right shoulder, tipped back over the head.
    pub(super) fn umbrella(
        &self,
        commands: &mut Commands,
        chest: Entity,
        owner: Entity,
        colour: usize,
    ) {
        commands.entity(chest).with_child((
            Held {
                owner,
                item: Item::Umbrella,
            },
            Mesh3d(self.umbrella.clone()),
            MeshMaterial3d(self.canopies[colour % self.canopies.len()].clone()),
            Transform::from_xyz(-0.13, 0.15, 0.40)
                .with_rotation(Quat::from_rotation_x(-0.16 * FRAC_PI_2)),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
}
