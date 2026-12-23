//! Face profiles sculpted in the source skins' bind space. Retain the joint
//! weights, UVs and head attachments so the same expression rig works on each.
use bevy::{mesh::VertexAttributeValues::Float32x3, prelude::*};

#[derive(Default)]
pub(in crate::world) struct Faces {
    // At most eight additional body meshes across the entire building.
    skins: [[Option<Handle<Mesh>>; PROFILES.len()]; 2],
}

impl Faces {
    pub(super) fn fit(
        &mut self,
        maya: bool,
        seed: usize,
        instance: &mut Mesh3d,
        meshes: &mut Assets<Mesh>,
    ) {
        // Use different bits from the hair, complexion and wardrobe choices.
        let index = (seed >> 21) % PROFILES.len();
        let slot = &mut self.skins[usize::from(maya)][index];
        if slot.is_none() {
            let Some(mut mesh) = meshes.get(instance.id()).cloned() else {
                return;
            };
            let Some(Float32x3(mut normals)) = mesh.remove_attribute(Mesh::ATTRIBUTE_NORMAL) else {
                return;
            };
            let Some(Float32x3(vertices)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else {
                return;
            };
            let mut colors = vec![[1_f32; 4]; vertices.len()];
            let profile = PROFILES[index];
            // Normalize to millimetres below the eye line. The smaller face
            // has a 70 mm eye-to-mouth span compared to Sam's 79 mm.
            let (eye, scale) = if maya {
                (1.553, 70. / 79.)
            } else {
                (1.656, 1.)
            };
            for ((vertex, normal), color) in vertices.iter_mut().zip(&mut normals).zip(&mut colors)
            {
                let p = Vec3::from_array(*vertex);
                let local = Vec3::new(p.x, (eye - p.y) / scale, p.z) * 1000.;
                if !(10.0..=155.0).contains(&local.y) || local.x.abs() > 84. || local.z < 34. {
                    continue;
                }
                let delta = |q| profile.offset(q);
                *vertex = (p + delta(local) * 0.001).to_array();
                // Transform the original smooth normal by the cofactor of
                // the deformation gradient. Differencing over 1 mm keeps
                // duplicate seam vertices lit alike, even on the nose.
                let diff = |axis: Vec3| delta(local + axis * 0.5) - delta(local - axis * 0.5);
                let dx = Vec3::X + diff(Vec3::X);
                let dy = Vec3::Y - diff(Vec3::Y) / scale;
                let dz = Vec3::Z + diff(Vec3::Z);
                let [x, y, z] = *normal;
                *normal = (x * dy.cross(dz) + y * dz.cross(dx) + z * dx.cross(dy))
                    .normalize_or(Vec3::from_array(*normal))
                    .to_array();
                *color = profile.tint(local, maya).extend(1.).to_array();
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            *slot = Some(meshes.add(mesh));
        }
        instance.0 = slot.as_ref().unwrap().clone();
    }
}

#[derive(Clone, Copy)]
struct Profile {
    jaw: f32,
    chin: f32,
    cheek: f32,
    nose: f32,
    warmth: f32,
    shadow: f32,
}

// Geometry controls are in millimetres. Positive chin values lengthen the
// lower face and bring the point of the chin forward.
const PROFILES: [Profile; 4] = [
    Profile {
        jaw: -6.,
        chin: 4.,
        cheek: 4.,
        nose: 3.,
        warmth: 0.19,
        shadow: 0.,
    },
    Profile {
        jaw: 8.,
        chin: 2.,
        cheek: -2.,
        nose: -3.,
        warmth: 0.08,
        shadow: 0.38,
    },
    Profile {
        jaw: 4.,
        chin: -5.,
        cheek: 3.,
        nose: -2.,
        warmth: 0.15,
        shadow: 0.,
    },
    Profile {
        jaw: -3.,
        chin: 6.,
        cheek: -3.,
        nose: 5.,
        warmth: 0.10,
        shadow: 0.22,
    },
];

fn ramp(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

impl Profile {
    fn offset(self, p: Vec3) -> Vec3 {
        let x = p.x.abs();
        // Fade before the narrow triangles of the ears on both skins.
        let mask = ramp((p.z - 34.) / 48.) * ramp((69. - x) / 20.);
        let jaw = self.jaw * ramp((x - 19.) / 31.) * ramp(1. - (p.y - 91.).abs() / 62.);
        let cheek = self.cheek * ramp((x - 26.) / 27.) * ramp(1. - (p.y - 39.).abs() / 28.);
        let chin = self.chin * ramp((39. - x) / 25.) * ramp(1. - (p.y - 120.).abs() / 30.);
        // Leave the eye sockets, spectacle bridge and oral cavity fixed.
        let nose = self.nose
            * ramp(1. - x / 22.)
            * ramp(1. - (p.y - 39.).abs() / 24.)
            * ramp((p.z - 126.) / 24.);
        mask * Vec3::new(
            p.x.signum() * (jaw + cheek),
            -chin,
            nose + chin * 0.54 + cheek * 0.6,
        )
    }

    fn tint(self, p: Vec3, maya: bool) -> Vec3 {
        // Local warmth over the cheekbones. The lower-face shadow fades
        // before the lips, neck and ears and follows the animated jaw.
        let x = p.x.abs();
        let cheek = ramp(1. - (x - 43.).abs() / 30.) * ramp(1. - (p.y - 40.).abs() / 29.);
        let mask = ramp((p.z - 52.) / 50.) * ramp((80. - x) / 20.);
        let shade = if maya {
            0.
        } else {
            self.shadow
                * ramp((p.y - 50.) / 28.)
                * ramp((144. - p.y) / 27.)
                * ramp(((p.y - 78.).abs() + x * 0.45 - 15.) / 13.)
        };
        Vec3::ONE
            - mask
                * (Vec3::new(0.06, 0.86, 0.72) * self.warmth * cheek
                    + Vec3::new(1., 0.91, 0.76) * shade)
    }
}
