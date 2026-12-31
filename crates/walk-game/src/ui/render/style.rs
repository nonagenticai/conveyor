//! Token → Bevy conversion and the shared node/text builders (F-UI4).
//!
//! Every widget paints through these helpers, so a token change reaches every surface without
//! a per-widget colour literal. The builders return plain components; the widget modules add
//! the behaviour (markers, `TabIndex`, observers) on top.

use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, Gradient, InterpolationColorSpace, LinearGradient};

use crate::look::CondensedFont;
use crate::ui::tokens::{Rgba, Tokens};

/// A token colour as a Bevy colour.
pub fn color(rgba: Rgba) -> Color {
    Color::srgba(rgba.r, rgba.g, rgba.b, rgba.a)
}

/// A Bevy colour as `#rrggbb` (the status surface's comparison value).
pub fn to_hex(color_value: Color) -> String {
    let srgba = color_value.to_srgba();
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        channel(srgba.red),
        channel(srgba.green),
        channel(srgba.blue)
    )
}

/// Multiplies a token colour's channels (hover and pressed shades).
pub fn shade(rgba: Rgba, factor: f32) -> Rgba {
    Rgba {
        r: (rgba.r * factor).clamp(0.0, 1.0),
        g: (rgba.g * factor).clamp(0.0, 1.0),
        b: (rgba.b * factor).clamp(0.0, 1.0),
        a: rgba.a,
    }
}

/// The type roles the UI paints; each maps to a size and an ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRole {
    /// Small caps eyebrow above a title.
    Eyebrow,
    /// A panel or dialog title.
    Title,
    /// A subtitle under a title.
    Subtitle,
    /// Running text.
    Body,
    /// Hints, captions and footnotes.
    Hint,
    /// A field label.
    Label,
    /// A value or selected-row label.
    Value,
}

/// The size and ink of a role in the active token set.
pub fn role_style(tokens: &Tokens, role: TextRole) -> (f32, Rgba) {
    match role {
        TextRole::Eyebrow => (tokens.font_eyebrow, tokens.accent),
        TextRole::Title => (tokens.font_title, tokens.ink),
        TextRole::Subtitle => (tokens.font_subtitle, tokens.muted),
        TextRole::Body => (tokens.font_body, tokens.ink),
        TextRole::Hint => (tokens.font_hint, tokens.muted),
        TextRole::Label => (tokens.font_eyebrow, tokens.muted),
        TextRole::Value => (tokens.font_body, tokens.ink),
    }
}

/// Bevy's default font is the FiraMono subset, which lacks several typographic glyphs the data
/// uses (`·`, `−`, the curly quotes): render an ASCII equivalent rather than a tofu box.
pub fn ascii(text: &str) -> String {
    text.replace('·', "-")
        .replace(['−', '—'], "-")
        .replace(['’', '‘'], "'")
        .replace(['“', '”'], "\"")
        .replace('…', "...")
        .replace('◆', "*")
}

/// The text components for one wrapped line, full width of its panel.
pub fn line_bundle(tokens: &Tokens, role: TextRole, text: impl Into<String>) -> impl Bundle {
    let (size, ink) = role_style(tokens, role);
    (
        Text::new(ascii(&text.into())),
        TextFont::from_font_size(size),
        TextColor(color(ink)),
        TextLayout {
            justify: Justify::Left,
            linebreak: LineBreak::WordBoundary,
        },
        // The panels float over a lit 3D scene; a one-pixel shadow keeps the small type
        // legible without drawing a box behind it.
        TextShadow {
            offset: Vec2::new(0.0, 1.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.55),
        },
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
    )
}

/// Spawns one wrapped line as a child of `parent`; returns the text entity.
pub fn spawn_line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    role: TextRole,
    text: impl Into<String>,
) -> Entity {
    let entity = commands.spawn(line_bundle(tokens, role, text)).id();
    // Labels, headings and hints wear the condensed HUD face; running copy stays on the body
    // face. The font itself is applied once the asset has parsed (`look::apply::apply_fonts`).
    if !matches!(role, TextRole::Body | TextRole::Value) {
        commands.entity(entity).insert(CondensedFont);
    }
    commands.entity(parent).add_child(entity);
    entity
}

/// The panel surface: a padded column with a one-pixel border and the token radius.
pub fn panel_node(tokens: &Tokens, padding: f32) -> Node {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(tokens.space[1]),
        padding: UiRect::all(Val::Px(padding)),
        border: UiRect::all(Val::Px(1.0)),
        border_radius: BorderRadius::all(Val::Px(tokens.radius)),
        ..default()
    }
}

/// The panel's background and border components for [`panel_node`].
pub fn panel_colours(tokens: &Tokens) -> (BackgroundColor, BorderColor) {
    (
        BackgroundColor(color(tokens.panel)),
        BorderColor::all(color(tokens.panel_border)),
    )
}

/// Switch the edge panels into their compact layout at the current UI scale.
pub(crate) fn compact_viewport(windows: &Query<&Window>, scale: &UiScale) -> bool {
    windows
        .single()
        .is_ok_and(|window| window.width() / scale.0 < 760.0)
}

/// A phone at a high text size: too narrow for the minimap and the controls to share a row.
pub(crate) fn tiny_viewport(windows: &Query<&Window>, scale: &UiScale) -> bool {
    windows
        .single()
        .is_ok_and(|window| window.width() / scale.0 < 300.0)
}

/// The sunset rule used on location, modal and workstation headers.
pub(crate) fn spawn_accent_rule(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let line = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(2.0),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundGradient(vec![Gradient::Linear(LinearGradient {
                color_space: InterpolationColorSpace::Srgba,
                angle: LinearGradient::TO_RIGHT,
                stops: vec![
                    ColorStop::new(color(tokens.accent), Val::Percent(0.0)),
                    ColorStop::new(color(tokens.sunset), Val::Percent(55.0)),
                    ColorStop::new(color(tokens.accent_secondary), Val::Percent(100.0)),
                ],
            })]),
        ))
        .id();
    commands.entity(parent).add_child(line);
}

/// A full-width row with centred items and a gap.
pub fn row_node(tokens: &Tokens) -> Node {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: Val::Px(tokens.space[1]),
        ..default()
    }
}

/// A flexible spacer that pushes following siblings to the end of a row.
pub fn spacer() -> Node {
    Node {
        flex_grow: 1.0,
        ..default()
    }
}
