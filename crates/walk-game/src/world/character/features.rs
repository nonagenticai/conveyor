//! Face profiles sculpted in the source skins' bind space. Retain the joint
//! weights, UVs and head attachments so the same expression rig works on each.
use crate::model::character_motion::identity::{BROWS, FACES};
use bevy::{mesh::VertexAttributeValues::Float32x3, prelude::*};

#[derive(Default)]
pub(in crate::world) struct Faces {
    // One body mesh per profile and model across the entire building.
    skins: [[Option<Handle<Mesh>>; FACES]; 2],
    brows: [[Option<Handle<Mesh>>; BROWS]; 2],
}

impl Faces {
    // Deform the brow cards before skinning. The common animated joint
    // can still lift both brows together and tilt them during speech.
    pub(super) fn brows(
        &mut self,
        maya: bool,
        index: usize,
        instance: &mut Mesh3d,
        meshes: &mut Assets<Mesh>,
    ) {
        // Arch, outer rise in mm, and thickness relative to the source.
        let styles = [
            (2.8, -0.8, 0.88),
            (-1.2, 1.8, 1.30),
            (1.3, 2.4, 1.1),
            (0., -1.6, 1.2),
        ];
        let index = index % styles.len();
        let slot = &mut self.brows[usize::from(maya)][index];
        if slot.is_none() {
            let Some(mut mesh) = meshes.get(instance.id()).cloned() else {
                return;
            };
            let Some(Float32x3(vertices)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else {
                return;
            };
            let (arch, rise, thickness) = styles[index];
            let line = if maya { 1.565 } else { 1.666 };
            for [x, y, z] in vertices {
                let t = ((x.abs() - 0.010) / 0.050).clamp(0., 1.);
                let bend = arch * ramp(1. - (t - 0.63).abs() / 0.55) + rise * t;
                *y += bend * 0.001 + (*y - line) * (thickness - 1.);
                *z += 0.0007;
            }
            *slot = Some(meshes.add(mesh));
        }
        instance.0 = slot.as_ref().unwrap().clone();
    }

    pub(super) fn fit(
        &mut self,
        maya: bool,
        index: usize,
        instance: &mut Mesh3d,
        meshes: &mut Assets<Mesh>,
    ) {
        let index = index % PROFILES.len();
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
    beard: Beard,
    lip: f32,
}

#[derive(Clone, Copy)]
enum Beard {
    None,
    Trimmed,
    Goatee,
}

// Geometry controls are in millimetres. Positive chin values lengthen the
// lower face and bring the point of the chin forward.
const PROFILES: [Profile; FACES] = [
    Profile {
        jaw: -6.,
        chin: 4.,
        cheek: 4.,
        nose: 3.,
        warmth: 0.19,
        beard: Beard::None,
        lip: 0.22,
    },
    Profile {
        jaw: 8.,
        chin: 2.,
        cheek: -2.,
        nose: -3.,
        warmth: 0.08,
        beard: Beard::Trimmed,
        lip: 0.12,
    },
    Profile {
        jaw: 4.,
        chin: -5.,
        cheek: 3.,
        nose: -2.,
        warmth: 0.15,
        beard: Beard::None,
        lip: 0.44,
    },
    Profile {
        jaw: -3.,
        chin: 6.,
        cheek: -3.,
        nose: 5.,
        warmth: 0.10,
        beard: Beard::Goatee,
        lip: 0.32,
    },
    // Broad and soft, then long and narrow.
    Profile {
        jaw: 10.,
        chin: -3.,
        cheek: 5.,
        nose: 1.,
        warmth: 0.17,
        beard: Beard::None,
        lip: 0.30,
    },
    Profile {
        jaw: -8.,
        chin: -2.,
        cheek: -4.,
        nose: -4.,
        warmth: 0.12,
        beard: Beard::None,
        lip: 0.50,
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
        // Follow the mouth corners and the cupid's bow in eye-relative
        // millimetres. Keep pigment off the inner mouth and nose.
        let mouth = (p.y - 78. + 2.5 * ramp(x / 24.)).abs();
        let lips =
            ramp((10. - mouth - 0.18 * x) / 5.) * ramp((28. - x) / 9.) * ramp((p.z - 124.) / 14.);
        let pigment = self.lip * if maya { 1. } else { 0.35 };
        let shade = if maya {
            0.
        } else {
            self.beard.coverage(p, mouth)
        };
        let skin = Vec3::ONE
            - mask
                * (Vec3::new(0.06, 0.86, 0.72) * self.warmth * cheek
                    + Vec3::new(0.26, 1., 0.66) * pigment * lips);
        skin.lerp(Vec3::new(0.09, 0.12, 0.15), shade)
    }
}

impl Beard {
    // Paint the skinned vertices once. Keep coverage continuous across
    // the UV seams and clear of the lips even as the jaw opens.
    fn coverage(self, p: Vec3, mouth: f32) -> f32 {
        let x = p.x.abs();
        let outline = match self {
            Self::None => return 0.,
            Self::Trimmed => ramp((p.y - 92. + 0.85 * x) / 16.),
            Self::Goatee => ramp((p.y - 79.) / 17.) * ramp((31. - x) / 11.),
        };
        let moustache = ramp((9. - (p.y - 61. - 0.30 * x).abs()) / 6.)
            * ramp((31. - x) / 9.)
            * ramp((x + 2.) / 7.);
        let clear_lips = ramp((mouth + 0.28 * x - 10.) / 6.).max(ramp((x - 23.) / 7.));
        let jaw = ramp((p.z - 38.) / 45.) * ramp((81. - x) / 17.) * ramp((148. - p.y) / 24.);
        0.89 * jaw * clear_lips * outline.max(moustache)
    }
}
