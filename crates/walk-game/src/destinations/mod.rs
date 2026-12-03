//! The destinations part (plan §7.1 `bevy/destinations`, F-UI5): every census route as a game
//! screen.
//!
//! The route set is the frozen census (`docs/evidence/walk-census.json`, 56 routes across eight
//! rooms). [`registry`] is its native, tested half; the screens ([`screen`]) are wasm-only and
//! build on the frozen UI API (`ui/render/widgets`) and the platform bridge
//! (`platform::runtime::invoke` / `subscribe`). The parity instrument
//! (`scripts/build-walk-coverage.py --check --game`) proves the registry still equals the census.

pub mod registry;
