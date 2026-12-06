//! The UI part (`bevy/ui`, F-UI4): the design system, the widget families and the shell.
//!
//! The model modules compile natively — the tokens, the JSON-Schema form fields, the form
//! validation, the palette ranking and the keymap are pure data and are tested by
//! `cargo test -p walk-game` in `bevy.yml`. The Bevy rendering layer ([`render`]) is wasm-only,
//! and the shell ([`crate::shell`]) is built from it.
//!
//! The frozen API the destinations part consumes is recorded in `ui/API.md` (P4.3).

pub mod form;
pub mod keymap;
pub mod palette;
pub mod schema;
pub mod tokens;

#[cfg(target_arch = "wasm32")]
pub mod render;
