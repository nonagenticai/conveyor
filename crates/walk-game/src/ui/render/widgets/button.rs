//! Buttons (F-UI4): the headless `bevy_ui_widgets::Button` behaviour with token styling.
//!
//! The widget emits `Activate` (an entity event) on click or Enter/Space, which the caller
//! observes; this module owns only the look, the focus ring and the key.

use bevy::input_focus::InputFocus;
use bevy::input_focus::InputFocusVisible;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{InteractionDisabled, Pressed};
use bevy::ui_widgets::Button as WidgetButton;

use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, ascii};
use crate::ui::tokens::{Rgba, Tokens};

/// The visual weight of a button.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonKind {
    /// The default surface.
    #[default]
    Default,
    /// The confirm/act surface (teal).
    Primary,
    /// Text-only (transparent) for the chrome.
    Ghost,
    /// Destructive (red).
    Danger,
}

/// What a button shows and how it is keyed.
pub struct ButtonSpec {
    /// The stable key `ui_json` publishes (and the e2e spec clicks by).
    pub key: String,
    /// The label.
    pub label: String,
    /// The weight.
    pub kind: ButtonKind,
}

fn colours(tokens: &Tokens, kind: ButtonKind) -> (Rgba, Rgba) {
    match kind {
        ButtonKind::Default => (tokens.button, tokens.panel_border),
        ButtonKind::Primary => (tokens.button_primary, tokens.accent),
        ButtonKind::Ghost => (Rgba::with_alpha(0.0, 0.0, 0.0, 0.0), tokens.panel_border),
        ButtonKind::Danger => (tokens.button_danger, tokens.danger),
    }
}

/// Spawns a button as a child of `parent` and returns it; the caller observes `Activate` on it.
pub fn spawn_button(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &ButtonSpec,
) -> Entity {
    let (background, border) = colours(tokens, spec.kind);
    let entity = commands
        .spawn((
            WidgetButton,
            spec.kind,
            UiKey::new(spec.key.clone()),
            TabIndex(0),
            Node {
                padding: UiRect::axes(Val::Px(tokens.space[2]), Val::Px(tokens.space[1])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(style::color(background)),
            BorderColor::all(style::color(border)),
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(ascii(&spec.label)),
            TextFont::from_font_size(tokens.font_button),
            TextColor(style::color(tokens.ink)),
            TextLayout::default(),
            crate::look::CondensedFont,
        ))
        .id();
    commands.entity(entity).add_child(label);
    commands.entity(parent).add_child(entity);
    entity
}

/// Paints every button from the active tokens, its pressed/hovered state and the focus ring.
pub(crate) fn paint(
    theme: Res<Theme>,
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    mut buttons: Query<
        (
            Entity,
            &ButtonKind,
            Has<Pressed>,
            Has<Hovered>,
            Has<InteractionDisabled>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<WidgetButton>,
    >,
) {
    let tokens = &theme.tokens;
    let focused = if visible.0 { focus.get() } else { None };
    for (entity, kind, pressed, hovered, disabled, mut background, mut border) in &mut buttons {
        let (base, edge) = colours(tokens, *kind);
        let fill = if disabled {
            style::shade(base, 0.55)
        } else if pressed {
            style::shade(base, 0.78)
        } else if hovered {
            style::shade(base, 1.18)
        } else {
            base
        };
        let ring = if focused == Some(entity) {
            tokens.focus
        } else {
            edge
        };
        background.0 = style::color(fill);
        *border = BorderColor::all(style::color(ring));
    }
}
