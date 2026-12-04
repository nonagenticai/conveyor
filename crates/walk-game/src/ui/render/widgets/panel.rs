//! A panel: the padded, bordered column every surface sits on (F-UI4).

use bevy::prelude::*;

use crate::ui::tokens::Tokens;

use super::PanelMarker;
use crate::ui::render::style::{self, TextRole};

/// What a panel shows above its children.
#[derive(Default)]
pub struct PanelSpec {
    /// The eyebrow line (small caps, accent).
    pub eyebrow: Option<String>,
    /// The title line.
    pub title: Option<String>,
    /// The subtitle line.
    pub subtitle: Option<String>,
    /// An optional image header (LOOK-3's adapted sunset plate).
    pub header: Option<Handle<Image>>,
}

/// Spawns a panel as a child of `parent` and returns it.
pub fn spawn_panel(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: PanelSpec,
) -> Entity {
    let (background, border) = style::panel_colours(tokens);
    let entity = commands
        .spawn((
            style::panel_node(tokens, tokens.space[3]),
            background,
            border,
            PanelMarker,
        ))
        .id();
    if let Some(header) = spec.header {
        let image = commands
            .spawn((
                ImageNode::new(header),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(72.0),
                    border: UiRect::bottom(Val::Px(2.0)),
                    ..default()
                },
                BorderColor::all(style::color(tokens.accent)),
            ))
            .id();
        commands.entity(entity).add_child(image);
    }
    if let Some(eyebrow) = spec.eyebrow {
        style::spawn_line(commands, entity, tokens, TextRole::Eyebrow, eyebrow);
    }
    if let Some(title) = spec.title {
        style::spawn_line(commands, entity, tokens, TextRole::Title, title);
    }
    if let Some(subtitle) = spec.subtitle {
        style::spawn_line(commands, entity, tokens, TextRole::Subtitle, subtitle);
    }
    commands.entity(parent).add_child(entity);
    entity
}
