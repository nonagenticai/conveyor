//! An unlit insert just in front of demo-monitor.glb's glass. The device underneath
//! remains the pick target. Each desk replaces its texture only on a status change.
use super::{BuildingData, character::DemoModel, pulse::Pulse};
use crate::building::{materials, scene::WorkstationDevice};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Screen {
    face: Entity,
    status: String,
}

pub(super) fn update(
    mut commands: Commands,
    building: Res<BuildingData>,
    pulse: Res<Pulse>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut desks: Query<(Entity, &WorkstationDevice, &DemoModel, Option<&mut Screen>)>,
) {
    for (device, desk, model, screen) in &mut desks {
        if !matches!(model, DemoModel::Monitor) {
            continue;
        }
        let status = pulse.status(&desk.room).unwrap_or("");
        if screen.as_ref().is_some_and(|s| s.status == status) {
            continue;
        }
        let Some(room) = building.0.rooms.iter().find(|r| r.id == desk.room) else {
            continue;
        };
        let pixels = display(&room.agent, &room.label, status);
        let texture = images.add(materials::image(192, 108, pixels, true, false));
        let material = MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            unlit: true,
            ..default()
        }));
        if let Some(mut screen) = screen {
            commands.entity(screen.face).insert(material);
            screen.status = status.to_owned();
        } else {
            let face = commands
                .spawn((
                    Mesh3d(meshes.add(Rectangle::new(0.527, 0.296))),
                    material,
                    Transform::from_xyz(0., 0.261, 0.0006),
                    bevy::light::NotShadowCaster,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(device).add_child(face).insert(Screen {
                face,
                status: status.to_owned(),
            });
        }
    }
}

// Five vertical columns per letter, low bit at the top. All text here is
// authored building data or a short status code, never a run's input/output.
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
        _ => [0; 5],
    }
}

fn display(name: &str, station: &str, status: &str) -> Vec<u8> {
    let mut pixels = [11, 17, 34, 255].repeat(192 * 108);
    let accent = match status {
        "failed" | "cancelled" => [255, 96, 132],
        "waiting_approval" | "queued" => [255, 184, 80],
        _ => [80, 232, 212],
    };
    let mut rect = |x: usize, y: usize, w: usize, h: usize, color: [u8; 3]| {
        for row in y..y + h {
            for col in x..x + w {
                let i = (row * 192 + col) * 4;
                pixels[i..i + 3].copy_from_slice(&color);
            }
        }
    };
    rect(0, 0, 192, 3, accent);
    rect(10, 12, 6, 7, [255, 55, 121]);
    rect(10, 74, 172, 23, [25, 43, 64]);
    rect(10, 74, 3, 23, accent);
    let mut text = |line: &str, x: usize, y: usize, size: usize, color: [u8; 3]| {
        for (i, c) in line.bytes().take((190 - x) / (6 * size)).enumerate() {
            for (dx, bits) in glyph(c.to_ascii_uppercase()).into_iter().enumerate() {
                for dy in 0..7 {
                    if bits & (1 << dy) != 0 {
                        rect(x + (6 * i + dx) * size, y + dy * size, size, size, color);
                    }
                }
            }
        }
    };
    text("Conveyor", 22, 12, 1, accent);
    text(
        name,
        10,
        32,
        if name.len() <= 15 { 2 } else { 1 },
        [249, 244, 226],
    );
    text(station, 10, 55, 1, [180, 203, 222]);
    let line = if status.is_empty() {
        "Workstation".into()
    } else {
        format!("Job - {}", status.replace('_', " "))
    };
    text(&line, 20, 82, 1, accent);
    pixels
}
