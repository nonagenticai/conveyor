//! Unlit overlays on the original device meshes. The underlying device
//! remains the only pick target. All dashboards share the floor's run poll.
mod dashboard;

use super::{BuildingData, pulse::Pulse};
use crate::{
    building::{
        StationKind, materials,
        scene::{SeatOffer, WorkstationDevice},
    },
    model::{population::dynamic_kind, seating::PlayerSeat},
    platform::runtime,
};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Screen {
    face: Entity,
    rear: Option<Entity>,
    seated: bool,
    status: String,
    attempt: Option<i64>,
    /// The dashboard's texture and material, reused across re-renders so a status change
    /// replaces the pixels instead of leaking an image and a material each time.
    texture: Handle<Image>,
    material: Handle<StandardMaterial>,
}

// Desks use a metre-sized GLB. The three other devices are scaled unit
// cubes, so their child rectangles are specified in fractions of the bezel.
fn glass(kind: StationKind) -> (Rectangle, Transform) {
    match kind {
        StationKind::Desk => (
            Rectangle::new(0.527, 0.296),
            Transform::from_xyz(0., 0.261, 0.0006),
        ),
        // Clear the existing printed brief mounted 4 mm ahead of the metal.
        StationKind::Board => (
            Rectangle::new(0.978, 0.975),
            Transform::from_xyz(0., 0., 0.8),
        ),
        StationKind::Council | StationKind::Server => (
            Rectangle::new(0.977, 0.92),
            Transform::from_xyz(0., 0., 0.55),
        ),
    }
}

pub(super) fn update(
    mut commands: Commands,
    (building, pulse): (Res<BuildingData>, Res<Pulse>),
    (player, offer): (Res<PlayerSeat>, Res<SeatOffer>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut desks: Query<(Entity, &WorkstationDevice, Option<&mut Screen>)>,
) {
    let gate = if runtime::session_key().is_none() {
        Some("Sign in for jobs")
    } else if !runtime::granted("positions.list") || !runtime::granted("runs.list") {
        Some("Jobs restricted")
    } else {
        None
    };
    for (device, desk, screen) in &mut desks {
        let job = if gate.is_none() {
            pulse.job(&desk.room).map(|(_, run)| run)
        } else {
            None
        };
        let status = job.map_or(gate.unwrap_or("No job data"), |run| run.status.as_str());
        let attempt = job.map(|run| run.attempt);
        let seated = player.seated() && offer.room == desk.room;
        // Population refreshes can rename tenant stations but never change
        // the authored rooms. Keep their GPU textures across stream frames.
        if (!building.is_changed() || dynamic_kind(&desk.room).is_none())
            && screen
                .as_ref()
                .is_some_and(|s| s.status == status && s.attempt == attempt && s.seated == seated)
        {
            continue;
        }
        let Some(room) = building.0.rooms.iter().find(|r| r.id == desk.room) else {
            // A tenant station can disappear as its floor is rebuilt.
            if let Some(screen) = screen {
                commands.entity(screen.face).try_despawn();
                if let Some(rear) = screen.rear {
                    commands.entity(rear).try_despawn();
                }
                images.remove(&screen.texture);
                materials.remove(&screen.material);
                commands.entity(device).remove::<Screen>();
            }
            continue;
        };
        let Some(kind) = StationKind::from_code(&room.kind) else {
            continue;
        };
        let code = building
            .0
            .level(room.level)
            .map_or("", |level| level.code.as_str());
        let art = dashboard::display(room, code, kind, status, attempt, seated);
        let image = materials::image(art.width, art.height, art.pixels, true, false);
        if let Some(mut screen) = screen {
            // Reuse the texture (and the material that points at it) so a re-render replaces
            // the pixels instead of leaving the old image and material in the assets.
            let present = images.contains(&screen.texture);
            if present {
                if let Some(mut existing) = images.get_mut(&screen.texture) {
                    *existing = image;
                }
            } else {
                screen.texture = images.add(image);
                if let Some(mut material) = materials.get_mut(&screen.material) {
                    material.base_color_texture = Some(screen.texture.clone());
                }
            }
            screen.seated = seated;
            screen.status = status.to_owned();
            screen.attempt = attempt;
        } else {
            let texture = images.add(image);
            let material = materials.add(StandardMaterial {
                base_color_texture: Some(texture.clone()),
                unlit: true,
                ..default()
            });
            let handle = MeshMaterial3d(material.clone());
            let (rectangle, transform) = glass(kind);
            // The rear chair faces the back of the council console.
            // Share the front texture and leave the device collider alone.
            let rear = (kind == StationKind::Council).then(|| {
                let back = commands
                    .spawn((
                        Mesh3d(meshes.add(Rectangle::new(1.09, 1.18))),
                        handle.clone(),
                        Transform::from_xyz(0., -0.059, -6.25)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                        bevy::light::NotShadowCaster,
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(device).add_child(back);
                back
            });
            let face = commands
                .spawn((
                    Mesh3d(meshes.add(rectangle)),
                    handle,
                    transform,
                    bevy::light::NotShadowCaster,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(device).add_child(face).insert(Screen {
                face,
                rear,
                seated,
                status: status.to_owned(),
                attempt,
                texture,
                material,
            });
        }
    }
}

// Five vertical columns per letter, low bit at the top. All text here is
// room data or a short status code, never a run's input/output.
pub(crate) fn glyph(c: u8) -> [u8; 5] {
    const FONT: [[u8; 5]; 36] = [
        [126, 9, 9, 9, 126],
        [127, 73, 73, 73, 54],
        [62, 65, 65, 65, 34],
        [127, 65, 65, 34, 28],
        [127, 73, 73, 73, 65],
        [127, 9, 9, 9, 1],
        [62, 65, 73, 73, 122],
        [127, 8, 8, 8, 127],
        [0, 65, 127, 65, 0],
        [32, 64, 65, 63, 1],
        [127, 8, 20, 34, 65],
        [127, 64, 64, 64, 64],
        [127, 2, 12, 2, 127],
        [127, 4, 8, 16, 127],
        [62, 65, 65, 65, 62],
        [127, 9, 9, 9, 6],
        [62, 65, 81, 33, 94],
        [127, 9, 25, 41, 70],
        [38, 73, 73, 73, 50],
        [1, 1, 127, 1, 1],
        [63, 64, 64, 64, 63],
        [31, 32, 64, 32, 31],
        [127, 32, 24, 32, 127],
        [99, 20, 8, 20, 99],
        [3, 4, 120, 4, 3],
        [97, 81, 73, 69, 67],
        [62, 81, 73, 69, 62],
        [0, 66, 127, 64, 0],
        [98, 81, 73, 73, 70],
        [34, 65, 73, 73, 54],
        [24, 20, 18, 127, 16],
        [39, 69, 69, 69, 57],
        [62, 73, 73, 73, 50],
        [1, 113, 9, 5, 3],
        [54, 73, 73, 73, 54],
        [38, 73, 73, 73, 62],
    ];
    match c {
        b'A'..=b'Z' => FONT[(c - b'A') as usize],
        b'0'..=b'9' => FONT[26 + (c - b'0') as usize],
        b'-' => [8; 5],
        b'&' => [54, 73, 85, 34, 80],
        b'/' => [96, 16, 8, 4, 3],
        b'.' => [0, 96, 96, 0, 0],
        b',' => [0, 64, 32, 0, 0],
        b':' => [0, 54, 54, 0, 0],
        b'+' => [8, 8, 62, 8, 8],
        _ => [0; 5],
    }
}
