//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "animation.rs"]
mod animation;
#[path = "pptx.rs"]
mod pptx;
#[path = "render.rs"]
mod render;
#[path = "theme.rs"]
mod theme;

#[path = "support/mod.rs"]
mod support;
