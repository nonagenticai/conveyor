//! The wasm app entry: mounts the Bevy app into the host canvas.
//!
//! This is the hello-canvas slice of `bevy/world`: a lit cube proves the wasm build, the
//! canvas mount and the render path before the nine-floor scene replaces it.

use bevy::prelude::*;
use wasm_bindgen::prelude::*;

use crate::model::{CANVAS_ID, TITLE};

/// The game's entry point, called by the thin host bridge after the wasm module initialises.
#[wasm_bindgen]
pub fn run() {
    console_error_panic_hook::set_once();
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                canvas: Some(format!("#{CANVAS_ID}")),
                title: TITLE.to_string(),
                // The measured defect: without this the canvas keeps Bevy's default 1280x720
                // logical size inside a smaller viewport (clipped). The parent (body) has an
                // explicit height, so there is no child-sized feedback loop.
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, hello_scene)
        .run();
}

/// A camera, a cube and one light — the smallest scene that proves the render path.
fn hello_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(2.5, 2.5, 4.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.55, 0.75),
            ..default()
        })),
    ));
    commands.spawn((
        PointLight {
            intensity: 900_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 6.0, 3.0),
    ));
}
