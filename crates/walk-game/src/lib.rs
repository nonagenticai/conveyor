//! The Gemba Walk game: the Bevy-only web client for the nine-floor building.
//!
//! The crate is the wasm-only sibling of `walk-world` (ECS §2): the native simulation stays
//! render-free, and the Bevy app modules here are gated to `wasm32` so a host build never
//! links a renderer. The native half is `model`, the plain data the app and the tests share.
//!
//! Part map (plan §7.1): `world` is this part (app entry, scene lifecycle, camera, picking);
//! `building` is the nine-floor content (station kinds, fixtures, the live inventory); `ui`,
//! `platform`, `destinations` and `verify` are separate file-disjoint part branches.

// Bevy's system queries are filter-wrapped by design; the lint fires on the legitimate
// `(With<A>, Without<B>)` duplication guards that make two queries disjoint.
#![allow(clippy::type_complexity)]

pub mod building;
pub mod destinations;
pub mod model;
pub mod platform;
pub mod ui;

#[cfg(target_arch = "wasm32")]
pub mod app;
#[cfg(target_arch = "wasm32")]
pub mod bridge;
#[cfg(target_arch = "wasm32")]
pub mod look;
#[cfg(target_arch = "wasm32")]
pub mod shell;
#[cfg(target_arch = "wasm32")]
pub mod world;
