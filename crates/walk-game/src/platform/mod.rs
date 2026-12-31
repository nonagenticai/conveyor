//! The platform bridge (plan §7.1 `bevy/platform`, F-UI6): config, PKCE, the action contract,
//! the problem mapping, SSE, routing/history and prefs.
//!
//! The **rules** are native and tested by `cargo test -p walk-game`: the manifest's
//! idempotency rule, the RFC 9457 mapping, the SSE frame parser, the route grammar, the PKCE
//! helpers and the request headers. The **mechanism** is the thin `web/platform.js` bridge the
//! wasm app calls through `js_sys` — fetch, an SSE chunk pump, WebCrypto, storage and history.
//! The wasm half ([`runtime`], [`panel`], [`plugin`]) keeps the session in memory and paints
//! the bridge panel; nothing in this module ever writes a token to storage or a URL (SPEC §9).

pub mod manifest;
pub mod pkce;
pub mod problem;
pub mod route;
pub mod session;
pub mod session_flow;
pub mod sse;
pub mod tenant;

#[cfg(target_arch = "wasm32")]
pub mod bridge;
#[cfg(target_arch = "wasm32")]
pub mod panel;
#[cfg(target_arch = "wasm32")]
pub mod plugin;
#[cfg(target_arch = "wasm32")]
pub mod runtime;
