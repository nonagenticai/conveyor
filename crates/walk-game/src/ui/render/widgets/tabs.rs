//! A tab strip (F-UI4): `bevy_ui_widgets` `TabList`/`Tab` behaviour with token styling.
//!
//! Selection lives on the list's `SelectedTab` (the widget's own self-update observer keeps it
//! in sync with clicks and Enter/Space); the strip's derived `Selected` state paints the active
//! tab. The shell maps the selected tab's [`TabKey`] back to a screen.

use bevy::input_focus::InputFocus;
use bevy::input_focus::InputFocusVisible;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Selected;
use bevy::ui_widgets::{SelectedTab, Tab, TabList, tablist_self_update};

use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, ascii};
use crate::ui::tokens::Tokens;

use super::TabsMarker;

/// One tab.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabKey(pub &'static str);

/// What a tab strip shows.
pub struct TabItem {
    /// The tab's stable key (`lab.tab.form`), also its `ui_json` name.
    pub key: &'static str,
    /// The visible label.
    pub label: String,
}

/// Spawns a tab strip as a child of `parent`; returns the list and its tab entities.
pub fn spawn_tabs(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &'static str,
    items: &[TabItem],
    active: usize,
) -> (Entity, Vec<Entity>) {
    let list = commands
        .spawn((
            TabList::default(),
            UiKey::new(key),
            TabsMarker,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(tokens.space[0]),
                border: UiRect::bottom(Val::Px(1.0)),
                ..default()
            },
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    let mut tabs = Vec::with_capacity(items.len());
    for item in items {
        let tab = commands
            .spawn((
                Tab,
                TabKey(item.key),
                UiKey::new(item.key),
                Node {
                    padding: UiRect::axes(Val::Px(tokens.space[2]), Val::Px(tokens.space[0] + 2.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.button)),
                BorderColor::all(style::color(tokens.panel_border)),
            ))
            .id();
        let label = commands
            .spawn((
                Text::new(ascii(&item.label)),
                TextFont::from_font_size(tokens.font_button),
                TextColor(style::color(tokens.ink)),
                TextLayout::default(),
            ))
            .id();
        commands.entity(tab).add_child(label);
        commands.entity(list).add_child(tab);
        tabs.push(tab);
    }
    commands
        .entity(list)
        .insert(SelectedTab(tabs.get(active).copied()));
    commands.entity(list).observe(tablist_self_update);
    commands.entity(parent).add_child(list);
    (list, tabs)
}

/// The key of the selected tab, if the selection still names a live tab.
pub fn selected_key(selected: &SelectedTab, keys: &Query<&TabKey>) -> Option<&'static str> {
    selected
        .0
        .and_then(|entity| keys.get(entity).ok())
        .map(|key| key.0)
}

/// Paints the tabs and the focus ring.
pub(crate) fn paint(
    theme: Res<Theme>,
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    mut tabs: Query<
        (
            Entity,
            Has<Selected>,
            Has<Hovered>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Tab>,
    >,
) {
    let tokens = &theme.tokens;
    let focused = if visible.0 { focus.get() } else { None };
    for (entity, selected, hovered, mut background, mut border) in &mut tabs {
        let fill = if selected {
            tokens.button_primary
        } else if hovered {
            style::shade(tokens.button, 1.2)
        } else {
            tokens.button
        };
        let edge = if focused == Some(entity) {
            tokens.focus
        } else if selected {
            tokens.accent
        } else {
            tokens.panel_border
        };
        background.0 = style::color(fill);
        *border = BorderColor::all(style::color(edge));
    }
}
