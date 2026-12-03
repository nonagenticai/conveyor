//! Toasts (F-UI4): the transient feedback line under the shell.
//!
//! Three kinds: `Info` (a neutral note), `Success` (a completed act) and `Refusal` (a refused act,
//! shown with the server's own words where one exists — the UI never rewrites a refusal). The
//! layer is rebuilt only when its contents change (`dirty`), not every frame.

use bevy::prelude::*;
use bevy::ui::GlobalZIndex;

use crate::ui::render::Theme;
use crate::ui::render::style::{self, ascii};
use crate::ui::tokens::{Rgba, Tokens};

use super::ToastMarker;

/// How long a toast stays up.
pub const TOAST_SECONDS: f32 = 4.0;

/// The tone of a toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    /// A neutral note.
    Info,
    /// A completed act.
    Success,
    /// A refused act.
    Refusal,
}

/// One toast.
#[derive(Debug, Clone)]
pub struct ToastItem {
    /// The tone.
    pub kind: ToastKind,
    /// The line shown, verbatim.
    pub text: String,
    /// Seconds left before it clears.
    pub remaining: f32,
}

/// The toast queue.
#[derive(Resource, Default)]
pub struct Toasts {
    /// The live toasts, oldest first.
    pub items: Vec<ToastItem>,
    /// Set when the layer must be rebuilt.
    pub dirty: bool,
}

impl Toasts {
    /// Adds a toast.
    pub fn push(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.items.push(ToastItem {
            kind,
            text: text.into(),
            remaining: TOAST_SECONDS,
        });
        self.dirty = true;
    }
}

/// The toast layer root.
#[derive(Component)]
pub struct ToastLayer;

/// Ages the toasts and marks the layer dirty when one clears.
pub(crate) fn expire(time: Res<Time>, mut toasts: ResMut<Toasts>) {
    if toasts.items.is_empty() {
        return;
    }
    let delta = time.delta_secs();
    for item in &mut toasts.items {
        item.remaining -= delta;
    }
    let before = toasts.items.len();
    toasts.items.retain(|item| item.remaining > 0.0);
    if toasts.items.len() != before {
        toasts.dirty = true;
    }
}

/// Rebuilds the toast layer from the queue when it changed.
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut toasts: ResMut<Toasts>,
    layer: Query<Entity, With<ToastLayer>>,
) {
    if !toasts.dirty {
        return;
    }
    toasts.dirty = false;
    for entity in &layer {
        commands.entity(entity).despawn();
    }
    if toasts.items.is_empty() {
        return;
    }
    let tokens = &theme.tokens;
    let root = commands
        .spawn((
            ToastLayer,
            ToastMarker,
            GlobalZIndex(200),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(tokens.space[4]),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(tokens.space[0]),
                ..default()
            },
        ))
        .id();
    for item in &toasts.items {
        let (ink, surface, edge) = tone(tokens, item.kind);
        let row = commands
            .spawn((
                Node {
                    padding: UiRect::axes(Val::Px(tokens.space[3]), Val::Px(tokens.space[1])),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    max_width: Val::Px(760.0),
                    ..default()
                },
                BackgroundColor(style::color(surface)),
                BorderColor::all(style::color(edge)),
            ))
            .id();
        let text = commands
            .spawn((
                Text::new(ascii(&item.text)),
                TextFont::from_font_size(tokens.font_body),
                TextColor(style::color(ink)),
                TextLayout {
                    justify: Justify::Left,
                    linebreak: LineBreak::WordBoundary,
                },
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
            ))
            .id();
        commands.entity(row).add_child(text);
        commands.entity(root).add_child(row);
    }
}

fn tone(tokens: &Tokens, kind: ToastKind) -> (Rgba, Rgba, Rgba) {
    match kind {
        ToastKind::Info => (tokens.ink, tokens.button, tokens.panel_border),
        ToastKind::Success => (tokens.success, tokens.button, tokens.success),
        ToastKind::Refusal => (tokens.danger, tokens.button_danger, tokens.danger),
    }
}
