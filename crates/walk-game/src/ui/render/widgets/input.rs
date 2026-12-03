//! Text input (F-UI4): `bevy_ui_widgets::TextInput` with the field block around it.
//!
//! The widget brings the whole editing contract — typing, selection, Home/End, word movement,
//! copy/cut/paste through `bevy_clipboard`, and IME composition (the browser's composition
//! events become `bevy_window::Ime`; the pending composition is exposed by
//! `EditableText::is_composing`) — plus the async paste handling wasm needs. This module adds the
//! label, the hint, the key, the token styling and the focus ring.

use bevy::input_focus::InputFocus;
use bevy::input_focus::InputFocusVisible;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::TextInput;

use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

use super::InputMarker;

/// What a field shows.
pub struct InputSpec {
    /// The stable key (`lab.form.name`).
    pub key: String,
    /// The visible label.
    pub label: String,
    /// The hint under the field (empty for none).
    pub hint: String,
    /// The initial text.
    pub initial: String,
    /// Whether the field accepts newlines (a text area).
    pub multiline: bool,
}

/// Spawns a labelled text field as a child of `parent`; returns (the block, the editable node).
///
/// The block is where a form adds its error line; the editable node is the entity to read
/// (`EditableText::value`) and to focus.
pub fn spawn_input(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &InputSpec,
) -> (Entity, Entity) {
    let block = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    style::spawn_line(commands, block, tokens, TextRole::Label, spec.label.clone());
    let editable = if spec.multiline {
        EditableText {
            allow_newlines: true,
            visible_lines: Some(4.0),
            ..EditableText::new(&spec.initial)
        }
    } else {
        EditableText::new(&spec.initial)
    };
    let input = commands
        .spawn((
            TextInput,
            editable,
            TextCursorStyle::default(),
            TextFont::from_font_size(tokens.font_body),
            TextColor(style::color(tokens.ink)),
            TextLayout {
                justify: Justify::Left,
                linebreak: LineBreak::WordBoundary,
            },
            TabIndex(0),
            UiKey::new(spec.key.clone()),
            InputMarker,
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(30.0),
                padding: UiRect::axes(Val::Px(tokens.space[1]), Val::Px(tokens.space[0])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(tokens.field_border)),
        ))
        .id();
    commands.entity(block).add_child(input);
    if !spec.hint.is_empty() {
        style::spawn_line(commands, block, tokens, TextRole::Hint, spec.hint.clone());
    }
    commands.entity(parent).add_child(block);
    (block, input)
}

/// Paints the input surfaces and their focus rings.
pub(crate) fn paint(
    theme: Res<Theme>,
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    mut inputs: Query<(Entity, &mut BackgroundColor, &mut BorderColor), With<TextInput>>,
) {
    let tokens = &theme.tokens;
    let focused = if visible.0 { focus.get() } else { None };
    for (entity, mut background, mut border) in &mut inputs {
        background.0 = style::color(tokens.field);
        let edge = if focused == Some(entity) {
            tokens.focus
        } else {
            tokens.field_border
        };
        *border = BorderColor::all(style::color(edge));
    }
}
