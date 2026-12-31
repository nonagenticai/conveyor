//! The LOOK-3 visual pass (issue #1407): real CC0 assets adopted over the generated art.
//!
//! The pass is deliberately additive. `world` and `building` keep their generated fallbacks;
//! this module loads the downloaded bytes (`web/assets/look/…`), and its systems replace the
//! sky, the maps, the fonts and the exterior dressing as each asset lands. A failed fetch
//! therefore leaves the previous look intact instead of a blank game.

pub mod apply;
pub mod assets;
mod fronds;
mod heavens;

use bevy::asset::AssetApp;
use bevy::prelude::*;

pub use apply::{CondensedFont, DisplayFont};

/// Registers the look's asset loader, handles and adoption systems.
pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<assets::SkyCube>()
            .register_asset_loader(assets::SkyCubeLoader)
            .add_systems(Startup, (assets::load, fronds::build))
            .add_systems(Update, (fronds::sway, heavens::raise, heavens::weather))
            .add_systems(
                Update,
                (
                    apply::adopt_sky,
                    apply::adopt_backdrop,
                    apply::upgrade_textures,
                    apply::apply_fonts,
                    apply::track_models,
                    apply::dress_floors,
                    apply::dress_palms,
                    apply::track_palms,
                ),
            );
    }
}
