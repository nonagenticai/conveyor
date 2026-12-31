//! Scroll areas (F-UI4): `bevy_ui_widgets::ScrollArea` plus the keyboard path.
//!
//! The widget handles the wheel and `ScrollIntoView`; this module adds PageUp/PageDown (and
//! Up/Down when the area itself has focus) so a long record is reachable without a pointer,
//! and the token surface.

use bevy::input_focus::InputFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

use super::ScrollMarker;

/// What a scroll area shows.
pub struct ScrollSpec {
    /// The stable key.
    pub key: &'static str,
    /// The lines, top to bottom.
    pub lines: Vec<String>,
    /// The visible height in logical pixels.
    pub height: f32,
}

/// Spawns a scroll area as a child of `parent` and returns it.
pub fn spawn_scroll(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &ScrollSpec,
) -> Entity {
    let area = commands
        .spawn((
            ScrollArea,
            ScrollPosition::default(),
            TabIndex(0),
            UiKey::new(spec.key),
            ScrollMarker,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(spec.height),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(tokens.space[1])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(tokens.field_border)),
        ))
        .id();
    for line in &spec.lines {
        style::spawn_line(commands, area, tokens, TextRole::Body, line.clone());
    }
    commands.entity(parent).add_child(area);
    area
}

/// Scrolls the focused area with PageUp/PageDown (a page) and Up/Down (a line).
pub(crate) fn keyboard_scroll(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    mut areas: Query<(&mut ScrollPosition, &ComputedNode), With<ScrollArea>>,
) {
    let Some(entity) = focus.get() else {
        return;
    };
    let Ok((mut position, computed)) = areas.get_mut(entity) else {
        return;
    };
    let scale = computed.inverse_scale_factor;
    let page = computed.size().y * scale * 0.8;
    let mut delta = 0.0_f32;
    if keys.just_pressed(KeyCode::PageDown) {
        delta += page;
    }
    if keys.just_pressed(KeyCode::PageUp) {
        delta -= page;
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        delta += 40.0;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        delta -= 40.0;
    }
    if delta == 0.0 {
        return;
    }
    let max = (computed.content_size().y - computed.size().y).max(0.0) * scale;
    position.0.y = (position.0.y + delta).clamp(0.0, max);
}

/// The owner supplies its own surface, including when the theme changes.
#[derive(Component)]
pub(crate) struct CustomSurface;

/// Paint default scroll fields without replacing full-screen workstation backgrounds.
#[allow(clippy::type_complexity)]
pub(crate) fn paint(
    theme: Res<Theme>,
    mut areas: Query<
        &mut BackgroundColor,
        (
            With<ScrollArea>,
            Without<bevy::ui_widgets::ModalDialog>,
            Without<CustomSurface>,
        ),
    >,
) {
    for mut background in &mut areas {
        background.0 = style::color(theme.tokens.field);
    }
}
