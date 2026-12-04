//! The widget families the destinations build on (F-UI4).
//!
//! Each family is a small builder over `bevy_ui` nodes plus the official headless behaviour from
//! `bevy_ui_widgets` (button, list, tabs, dialog, scroll area, text input) and a paint system
//! driven by the active [`crate::ui::render::Theme`]. The marker components below are what the
//! `ui_json` surface counts, so "every widget family is present" is read from live entities,
//! never from a plan.

use bevy::prelude::*;

pub mod button;
pub mod confirm;
pub mod form;
pub mod input;
pub mod list;
pub mod modal;
pub mod panel;
pub mod scroll;
pub mod table;
pub mod tabs;
pub mod toast;

/// A panel (the base surface).
#[derive(Component)]
pub struct PanelMarker;

/// A tab strip.
#[derive(Component)]
pub struct TabsMarker;

/// A list box.
#[derive(Component)]
pub struct ListMarker;

/// A table.
#[derive(Component)]
pub struct TableMarker;

/// A schema-driven form.
#[derive(Component)]
pub struct FormMarker;

/// A text input.
#[derive(Component)]
pub struct InputMarker;

/// A scroll area.
#[derive(Component)]
pub struct ScrollMarker;

/// Any modal layer (palette, directory, lab, confirm, sheet).
#[derive(Component)]
pub struct ModalMarker;

/// The toast layer.
#[derive(Component)]
pub struct ToastMarker;

/// The game bar.
#[derive(Component)]
pub struct HudMarker;

/// The command palette's body.
#[derive(Component)]
pub struct PaletteMarker;

/// The floor directory's body.
#[derive(Component)]
pub struct DirectoryMarker;

/// The UI lab's body.
#[derive(Component)]
pub struct LabMarker;
