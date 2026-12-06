//! The wasm app entry: mounts the Bevy app into the host canvas.
//!
//! The app is `DefaultPlugins` plus the `world` part's plugin: the nine-floor scene, the
//! third-person boom camera, room picking and the per-floor load/unload.

pub mod quality;

use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::prelude::*;
use wasm_bindgen::prelude::*;

use crate::destinations::plugin::DestinationsPlugin;
use crate::model::{CANVAS_ID, TITLE};
use crate::platform::plugin::PlatformPlugin;
use crate::shell::ShellPlugin;
use crate::ui::render::UiPlugin;
use crate::world::WorldPlugin;

use quality::{RenderProfile, TestProfilePlugin};

/// The game's entry point, called by the thin host bridge after the wasm module initialises.
///
/// `profile` is the test-only render profile the host page asked for (#1581): `low` on the
/// GPU-less e2e runner, `full` everywhere else. The bridge passes `window.__walkGameProfile`,
/// which only `e2e/server.mjs` injects, so the product always boots `Full`.
#[wasm_bindgen]
pub fn run(profile: &str) {
    console_error_panic_hook::set_once();
    let profile = RenderProfile::from_name(profile);
    quality::remember_profile(profile);
    App::new()
        .insert_resource(profile)
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    // The game ships raw assets and has no asset processor, so the `.meta` probe could
                    // only ever 404 — and a failed request is a browser console error, which the e2e
                    // specs treat as a broken page. Measured 2026-12-04: three 404s, one per load
                    // attempt of `assets/models/cesium_man.glb.meta`, reddened both `world.spec.ts` and
                    // `look.spec.ts`.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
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
                }),
        )
        .add_plugins(WorldPlugin)
        // #1581: the test-only render profile. A no-op unless the page asked for `low`.
        .add_plugins(TestProfilePlugin)
        // LOOK-3: the real CC0 assets are adopted over the generated art as they load.
        .add_plugins(crate::look::LookPlugin)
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
