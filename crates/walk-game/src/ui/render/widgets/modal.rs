//! Modal dialogs (F-UI4): the `bevy_ui_widgets` dialog/barrier contract with token styling.
//!
//! Structure is the widget crate's contract: the barrier is the screen-covering root, the dialog
//! is its child (`ModalDialog` requires `Dialog`, which requires a `TabGroup` made modal). Focus
//! is trapped in the dialog, Escape and a backdrop click arrive at the barrier as
//! `RequestClose`, and the observer below despawns the tree and clears the stack entry. Callers
//! add their content to the returned dialog entity and keep the layer key for toggling.

use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{ModalDialog, ModalDialogBarrier, RequestClose, ScrollArea};

use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

use super::ModalMarker;

/// One open layer.
#[derive(Debug, Clone, Copy)]
pub struct ModalLayer {
    /// The layer's stable key (`palette`, `directory`, `lab`, `confirm`).
    pub key: &'static str,
    /// The barrier root; despawning it closes the layer.
    pub root: Entity,
}

/// The open layers, bottom to top.
#[derive(Resource, Default)]
pub struct ModalStack {
    pub open: Vec<ModalLayer>,
}

impl ModalStack {
    /// Whether a layer with this key is open.
    pub fn is_open(&self, key: &str) -> bool {
        self.open.iter().any(|layer| layer.key == key)
    }

    /// The topmost layer's key.
    pub fn top(&self) -> Option<&'static str> {
        self.open.last().map(|layer| layer.key)
    }

    /// Forgets a layer (the observer despawns the tree).
    pub fn close(&mut self, key: &str) {
        self.open.retain(|layer| layer.key != key);
    }
}

/// What a modal shows above its content.
pub struct ModalSpec {
    /// The layer key.
    pub key: &'static str,
    /// The dialog title.
    pub title: String,
    /// The dialog width in logical pixels.
    pub width: f32,
}

/// Opens a modal; returns the dialog entity the caller fills.
pub fn open_modal(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    spec: ModalSpec,
) -> Entity {
    // A later modal must draw and pick above an earlier one (the lab's confirm above the lab):
    // equal global z-indices leave the order to the spawn sequence, which is not a contract.
    let depth = stack.open.len() as i32;
    let root = commands
        .spawn((
            ModalDialogBarrier,
            ModalMarker,
            GlobalZIndex(120 + depth),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(style::color(tokens.backdrop)),
        ))
        .id();
    let (background, border) = style::panel_colours(tokens);
    let dialog = commands
        .spawn((
            ModalDialog,
            ScrollArea,
            UiKey::new(spec.key),
            Node {
                width: Val::Px(spec.width),
                max_width: Val::Percent(94.0),
                max_height: Val::Percent(90.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                padding: UiRect::all(Val::Px(tokens.space[4])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                // Dialogs scroll instead of clipping when the viewport is narrow or the
                // interface zoom is raised to 200 percent (#3527 BGG.2).
                overflow: Overflow::scroll_y(),
                ..default()
            },
            background,
            border,
        ))
        .id();
    style::spawn_accent_rule(commands, dialog, tokens);
    let title = style::spawn_line(commands, dialog, tokens, TextRole::Title, spec.title);
    commands
        .entity(title)
        .remove::<crate::look::CondensedFont>()
        .insert(crate::look::DisplayFont);
    commands.entity(root).add_child(dialog);
    let key = spec.key;
    commands.entity(root).observe(
        move |_close: On<RequestClose>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            stack.close(key);
            commands.entity(root).despawn();
        },
    );
    stack.open.push(ModalLayer { key, root });
    dialog
}

/// Closes a modal by key, if it is open.
pub fn close_modal(commands: &mut Commands, stack: &mut ModalStack, key: &str) {
    if let Some(index) = stack.open.iter().position(|layer| layer.key == key) {
        let layer = stack.open.remove(index);
        commands.entity(layer.root).despawn();
    }
}
