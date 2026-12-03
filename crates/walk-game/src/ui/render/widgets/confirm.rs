//! Confirmations (F-UI4): the destructive-action gate.
//!
//! The JS shell's rule, kept: a destructive action is never auto-approved. When
//! `require_approval` is set the dialog carries an approval-id field, and confirming with it
//! empty is refused with the shell's own words — the walk never acquires an approval on the
//! player's behalf.

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;

use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

use super::button::{ButtonKind, ButtonSpec, spawn_button};
use super::input::{InputSpec, spawn_input};
use super::modal::{self, ModalSpec, ModalStack};
use super::toast::{ToastKind, Toasts};

/// The refusal a destructive confirmation shows when the approval id is empty (the JS shell's
/// string, verbatim).
pub const APPROVAL_REQUIRED: &str = "an approval id is required for a destructive action";

/// What a confirmation asks.
pub struct ConfirmSpec {
    /// The layer key (`lab.confirm`).
    pub key: &'static str,
    /// The dialog title.
    pub title: String,
    /// The body line.
    pub body: String,
    /// The confirm button's label.
    pub confirm: String,
    /// Whether an approval id must be typed before confirming.
    pub require_approval: bool,
    /// The toast shown after a successful confirmation.
    pub success: String,
}

/// Opens a confirmation dialog; returns the dialog entity.
pub fn open(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    spec: ConfirmSpec,
) -> Entity {
    let key = spec.key;
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key,
            title: spec.title,
            width: 480.0,
        },
    );
    style::spawn_line(commands, dialog, tokens, TextRole::Body, spec.body);
    let approval = if spec.require_approval {
        let (_, input) = spawn_input(
            commands,
            dialog,
            tokens,
            &InputSpec {
                key: format!("{key}.approval"),
                label: "Approval id (required)".to_string(),
                hint: "The walk never acquires an approval on your behalf.".to_string(),
                initial: String::new(),
                multiline: false,
            },
        );
        Some(input)
    } else {
        None
    };
    let row = commands.spawn(style::row_node(tokens)).id();
    let confirm = spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: format!("{key}.confirm"),
            label: spec.confirm,
            kind: ButtonKind::Primary,
        },
    );
    let cancel = spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: format!("{key}.cancel"),
            label: "Cancel".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(dialog).add_child(row);
    commands.entity(cancel).observe(
        move |_activate: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, key);
        },
    );
    let success = spec.success;
    commands.entity(confirm).observe(
        move |_activate: On<Activate>,
              mut commands: Commands,
              mut stack: ResMut<ModalStack>,
              mut toasts: ResMut<Toasts>,
              inputs: Query<&EditableText>| {
            if let Some(approval) = approval {
                let value = inputs
                    .get(approval)
                    .map(|text| text.value().to_string())
                    .unwrap_or_default();
                if value.trim().is_empty() {
                    toasts.push(ToastKind::Refusal, APPROVAL_REQUIRED);
                    return;
                }
            }
            toasts.push(ToastKind::Success, success.clone());
            modal::close_modal(&mut commands, &mut stack, key);
        },
    );
    dialog
}
