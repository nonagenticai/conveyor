//! The test-only render profile (#1581).
//!
//! The Playwright suite runs on a GPU-less GitHub runner, where Chrome falls back to
//! SwiftShader and every frame is shaded on the CPU: #1482 measured 5–20 s per protocol call
//! and a full suite that needs 2.5–4 h. The interaction specs assert ECS/UI state, not pixels,
//! so the suite can run them against a cheaper renderer without changing one assertion.
//!
//! The profile is selected per request: `e2e/server.mjs` sees the `x-walk-profile: low` header
//! the interaction Playwright project sends, and injects `window.__walkGameProfile` before
//! `boot.js`. Production never sends the header, the served page never carries the global, and
//! `run()` therefore boots `Full`. Nothing here is exposed as a setter and nothing changes what
//! the full-quality path draws.
//!
//! What low disables (all runtime, all on the existing scene): MSAA (Bevy's default is 4×
//! samples per pixel), the camera's fragment passes (Bloom, Vignette, ChromaticAberration,
//! LensDistortion, DistanceFog), the filmic curve (Tonemapping::None), the sun's shadow map,
//! and lighting for every `StandardMaterial` (unlit). The environment map stays: `look::apply`
//! inserts the baked HDRI on the camera after startup, and with unlit materials it costs
//! nothing per fragment.

use std::sync::atomic::{AtomicU8, Ordering};

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::DistanceFog;
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, LensDistortion, Vignette};
use bevy::prelude::*;
use wasm_bindgen::prelude::*;

/// The render profile the app boots with. `Full` is the product; `Low` is the suite's.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenderProfile {
    Full,
    Low,
}

impl RenderProfile {
    /// The profile named by the host bridge's argument; anything but `low` is the product.
    pub fn from_name(name: &str) -> Self {
        if name == "low" { Self::Low } else { Self::Full }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Low => "low",
        }
    }
}

/// The profile the page asked for, readable by `profile_json` outside the ECS (the e2e hook
/// must answer before and independently of any system). 0 = full, 1 = low.
static PROFILE: AtomicU8 = AtomicU8::new(0);

fn remember(profile: RenderProfile) {
    PROFILE.store(
        match profile {
            RenderProfile::Full => 0,
            RenderProfile::Low => 1,
        },
        Ordering::Relaxed,
    );
}

/// Records the boot profile for the JSON hook; `run()` calls it before the app exists.
pub(crate) fn remember_profile(profile: RenderProfile) {
    remember(profile);
}

/// The read-only profile fact the e2e specs assert (`window.__walkGame.profile()`).
#[wasm_bindgen]
pub fn profile_json() -> String {
    let name = if PROFILE.load(Ordering::Relaxed) == 1 {
        RenderProfile::Low.name()
    } else {
        RenderProfile::Full.name()
    };
    format!("{{\"profile\":\"{name}\"}}")
}

/// Applies the low profile when the page asked for it; a no-op otherwise.
pub struct TestProfilePlugin;

impl Plugin for TestProfilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, apply_low_profile.run_if(low))
            .add_systems(Update, (enforce_lights, enforce_materials).run_if(low));
    }
}

fn low(profile: Res<RenderProfile>) -> bool {
    *profile == RenderProfile::Low
}

/// Startup: the camera and the sun exist; strip the passes and the samples from them.
fn apply_low_profile(mut commands: Commands, cameras: Query<Entity, With<Camera3d>>) {
    for camera in &cameras {
        commands
            .entity(camera)
            .remove::<Bloom>()
            .remove::<Vignette>()
            .remove::<ChromaticAberration>()
            .remove::<LensDistortion>()
            .remove::<DistanceFog>()
            .insert(Msaa::Off)
            .insert(Tonemapping::None);
    }
}

/// The sun is spawned before this system and no other system turns its shadows back on; the
/// guard keeps the component unchanged once it is off.
fn enforce_lights(mut lights: Query<&mut DirectionalLight>) {
    for mut light in &mut lights {
        if light.shadow_maps_enabled {
            light.shadow_maps_enabled = false;
        }
    }
}

/// Materials are added per floor (`building::scene`) and by `look::apply`; every add or modify
/// is flipped unlit once. Reading `unlit` does not mark the asset changed, so a material that
/// is already unlit is left untouched and the scan does not re-extract it every frame.
fn enforce_materials(
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for event in events.read() {
        let id = match event {
            AssetEvent::Added { id } | AssetEvent::Modified { id } => *id,
            _ => continue,
        };
        let Some(mut material) = materials.get_mut(id) else {
            continue;
        };
        if !material.unlit {
            material.unlit = true;
        }
    }
}
