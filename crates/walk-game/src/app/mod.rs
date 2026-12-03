//! The wasm app entry: mounts the Bevy app into the host canvas.
//!
//! The app is `DefaultPlugins` plus the `world` part's plugin: the nine-floor scene, the
//! third-person boom camera, room picking and the per-floor load/unload.

use bevy::prelude::*;
use wasm_bindgen::prelude::*;

use crate::destinations::plugin::DestinationsPlugin;
use crate::model::{CANVAS_ID, TITLE};
use crate::platform::plugin::PlatformPlugin;
use crate::shell::ShellPlugin;
use crate::ui::render::UiPlugin;
use crate::world::WorldPlugin;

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
        .add_plugins(WorldPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(ShellPlugin)
        // The destinations part binds the census routes to screens (P6): the palette entries,
        // the route↔screen systems and the submit path.
        .add_plugins(DestinationsPlugin)
        // The platform bridge boots after the world exists: its first read writes the route
        // and the panel, and its history systems mirror the world into the URL.
        .add_plugins(PlatformPlugin)
        .run();
}
