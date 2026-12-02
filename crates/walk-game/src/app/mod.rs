//! The wasm app entry: mounts the Bevy app into the host canvas.
//!
//! The Bevy plugins arrive with the render dependencies (plan §7.1, `bevy/world` step 3);
//! this entry is the one stable symbol the host bridge calls, so the bridge does not move
//! when the app grows.

/// The game's entry point, called by the thin host bridge.
pub fn run() {}
