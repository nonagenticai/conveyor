//! Restyle the original textured, alpha-cut hair cards in bind space. Leave
//! the separate hairline, brows, UV seams and shared source meshes alone.
use bevy::{mesh::VertexAttributeValues, prelude::*};

#[derive(Default)]
pub(in crate::world) struct Cuts {
    sam: [Option<Handle<Mesh>>; 6],
    maya: [Option<Handle<Mesh>>; 6],
}

impl Cuts {
    pub(super) fn fit(
        &mut self,
        part: &str,
        seed: usize,
        instance: &mut Mesh3d,
        meshes: &mut Assets<Mesh>,
    ) {
        let maya = match part {
            "Sam | anatomical body.short01" => false,
            "Maya | anatomical body.ponytail01" => true,
            _ => return,
        };
        // Keep the original close crop and long ponytail in rotation, plus six authored
        // silhouettes per model (#3527 BGG.4).
        let cut = (seed >> 4) % 7;
        if cut == 0 {
            return;
        }
        let styles = if maya { &mut self.maya } else { &mut self.sam };
        let slot = &mut styles[cut - 1];
        if slot.is_none() {
            let Some(mut mesh) = meshes.get(instance.id()).cloned() else {
                return;
            };
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            else {
                return;
            };
            let mut colors = Vec::with_capacity(vertices.len());
            for vertex in vertices {
                let p = Vec3::from_array(*vertex);
                colors.push(highlight(p, maya, cut).extend(1.).to_array());
                *vertex = if maya { ponytail(p, cut) } else { crop(p, cut) }.to_array();
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            if maya && cut == 1 {
                // A knot turns with the head. Copy a crown vertex's rig index
                // instead of letting the old tail follow the spine and arms.
                bind_knot(&mut mesh);
            }
            *slot = Some(meshes.add(mesh));
        }
        instance.0 = slot.as_ref().unwrap().clone();
    }
}

fn ramp(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

// Shade the original cards before styling. The texture still supplies
// individual strands and alpha. Keep the roots dark and graduate towards
// the tips, with silver at the temples of the swept cut.
fn highlight(p: Vec3, maya: bool, cut: usize) -> Vec3 {
    let eye = if maya { 1.553 } else { 1.656 };
    let crown = ramp((p.y - eye - 0.012) / 0.102);
    let tail = if maya { ramp((eye - p.y) / 0.24) } else { 0. };
    let lock = (p.x * 240. + p.z * 44.).cos();
    let tips = crown.max(tail);
    let shade = Vec3::splat(0.82 + tips * (0.50 + 0.17 * lock));
    match cut {
        2 | 3 => {
            let side = if cut == 2 { 1. } else { -1. };
            let streak = ramp(1. - (side * p.x - 0.027).abs() / 0.019);
            shade + Vec3::new(1.35, 0.94, 0.58) * streak * crown
        }
        5 => {
            let temple = ramp((p.x.abs() - 0.046) / 0.021) * ramp((p.z + 0.018) / 0.069);
            shade + Vec3::new(1.65, 2.26, 3.14) * temple * (1. - crown)
        }
        _ => shade,
    }
}

fn crop(p: Vec3, cut: usize) -> Vec3 {
    // Keep sideburns and temples fixed. Lift from the crown outwards
    // before sweeping sideways so the cards still meet the scalp.
    let crown = ramp((p.y - 1.677) / 0.097);
    let front = ramp((p.z + 0.030) / 0.155);
    match cut {
        1 => p + crown * Vec3::new(0.13 * p.x, 0.009 + 0.041 * front, -0.027 * front),
        2 | 3 => {
            let side = if cut == 2 { 1. } else { -1. };
            let part = ramp((0.055 + side * p.x) / 0.089);
            let sweep = front * (0.25 + 0.75 * part);
            p + crown
                * Vec3::new(
                    0.14 * p.x + side * 0.026 * sweep,
                    0.009 + 0.028 * sweep,
                    0.013 * sweep,
                )
        }
        4 => {
            // Rounded volume with irregular ridges along the original locks.
            let wave = (p.x * 184. + p.z * 57.).sin() * (p.z * 139.).cos();
            let radial = p - Vec3::new(0., 1.673, 0.042);
            p + radial * ramp((p.y - 1.646) / 0.084) * (0.26 + 0.058 * wave)
        }
        5 => {
            // Short swept undercut: lifted crown, tapered sides.
            let side = ramp((0.05 + p.x) / 0.12);
            p + crown
                * Vec3::new(
                    0.18 * p.x + 0.030 * side,
                    0.012 + 0.010 * front,
                    0.016 * front * side,
                )
        }
        _ => {
            // Centre-parted wave: asymmetric ridges along the locks.
            let part = ramp((p.x + 0.02) / 0.05);
            let wave = ((p.x * 210. + p.z * 41.).sin() * 0.5 + 0.5) * ramp((p.z + 0.06) / 0.12);
            p + crown
                * Vec3::new(
                    0.10 * p.x,
                    0.010 + 0.020 * wave * part,
                    0.024 * (1. - part) * front,
                )
        }
    }
}

fn ponytail(p: Vec3, cut: usize) -> Vec3 {
    let tail = ramp((-p.z - 0.040) / 0.030).max(ramp((1.46 - p.y) / 0.035));
    let length = ((1.588 - p.y) / 0.29).clamp(0., 1.);
    let crown = ramp((p.y - 1.574) / 0.096);
    let lift = Vec3::new(0.12 * p.x, 0.017, 0.) * crown;
    let delta = match cut {
        1 => {
            let bulk = (length * std::f32::consts::PI).sin();
            Vec3::new(
                p.x * 0.82 * bulk,
                length * 0.204,
                -0.026 * bulk + length * length * 0.030,
            )
        }
        2 | 3 => {
            let side = if cut == 2 { 1. } else { -1. };
            Vec3::new(
                side * (0.053 * length + 0.012 * (length * 7.).sin()),
                0.035 * length,
                -0.015 * length,
            )
        }
        4 => Vec3::new(
            p.x * 1.12 * ramp(length * 4.),
            length * 0.054,
            -0.014 * (length * 9.).sin(),
        ),
        5 => {
            // Mid-length tied tail with a broader sweep.
            Vec3::new(
                p.x * 0.60 * ramp(length * 3.),
                length * 0.130,
                0.024 * (length * 5.).sin(),
            )
        }
        _ => {
            // Low, full tail gathered behind the crown.
            Vec3::new(
                p.x * 0.35 * ramp(length * 2.),
                length * 0.170,
                -0.030 * ramp(length * 3.),
            )
        }
    };
    p + lift + tail * delta
}

fn bind_knot(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let Some(crown) = pos.iter().position(|p| p[1] > 1.67) else {
        return;
    };
    if let Some(VertexAttributeValues::Uint16x4(joints)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_INDEX)
    {
        let head = joints[crown];
        joints.fill(head);
    }
    if let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    {
        let head = weights[crown];
        weights.fill(head);
    }
}
