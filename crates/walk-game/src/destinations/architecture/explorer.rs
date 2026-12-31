//! Phase mix and exact contract lineage, scoped to the current wall.
//! Selecting a tile changes only this panel. No request or mutation.
use super::*;
use crate::{
    model::architecture_wall::Phase,
    ui::{
        render::{
            Theme,
            widgets::button::{self, ButtonKind, ButtonSpec},
        },
        tokens::Rgba,
    },
};
use bevy::ui_widgets::Activate;
use std::sync::Arc;

fn surface(commands: &mut Commands, parent: Entity, t: &Tokens, colour: Rgba) -> Entity {
    let pane = commands
        .spawn((
            Node {
                flex_shrink: 0.,
                border: UiRect::left(px(3.)),
                ..style::panel_node(t, t.space[2])
            },
            BackgroundColor(style::color(t.wood)),
            BorderColor::all(style::color(colour)),
        ))
        .id();
    commands.entity(parent).add_child(pane);
    pane
}

fn meter(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    n: Option<usize>,
    peak: usize,
    colour: Rgba,
) {
    let track = commands
        .spawn((
            Node {
                height: px(5.),
                width: percent(100.),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(2.)),
                ..default()
            },
            Pickable::IGNORE,
            BackgroundColor(style::color(t.field)),
        ))
        .id();
    commands.entity(parent).add_child(track);
    if let Some(n) = n.filter(|n| *n != 0) {
        let bar = commands
            .spawn((
                Node {
                    height: percent(100.),
                    width: percent(100. * n as f32 / peak as f32),
                    ..default()
                },
                Pickable::IGNORE,
                BackgroundColor(style::color(colour)),
            ))
            .id();
        commands.entity(track).add_child(bar);
    }
}

fn caption(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    role: TextRole,
    text: String,
    tint: Rgba,
) -> Entity {
    let e = style::spawn_line(commands, parent, t, role, text);
    commands.entity(e).insert((
        TextColor(style::color(tint)),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    e
}

fn detail(commands: &mut Commands, parent: Entity, t: &Tokens, phase: &Phase) {
    let title = caption(
        commands,
        parent,
        t,
        TextRole::Subtitle,
        format!("Phase {}  /  Profile and linked records", phase.code),
        t.accent_secondary,
    );
    commands.entity(title).insert(UiKey::new("arch.focus"));
    for requirement in &phase.requirement {
        caption(
            commands,
            parent,
            t,
            TextRole::Hint,
            requirement.clone(),
            t.muted,
        );
    }
    if let Some(docs) = &phase.artifacts
        && !docs.is_empty()
    {
        caption(
            commands,
            parent,
            t,
            TextRole::Body,
            format!("Artefacts   /   {}", docs.join("   ·   ")),
            t.ink,
        );
    }
    let Some(contracts) = &phase.contracts else {
        caption(
            commands,
            parent,
            t,
            TextRole::Hint,
            "Contract records unavailable".into(),
            t.sunset,
        );
        return;
    };
    if contracts.is_empty() {
        caption(
            commands,
            parent,
            t,
            TextRole::Hint,
            "No contracts in the loaded phase records".into(),
            t.muted,
        );
    }
    for (i, c) in contracts.iter().enumerate() {
        let card = surface(commands, parent, t, t.sunset);
        commands
            .entity(card)
            .insert(BackgroundColor(style::color(t.field)));
        let name = caption(
            commands,
            card,
            t,
            TextRole::Subtitle,
            format!("Contract   /   {}", c.title),
            t.ink,
        );
        commands
            .entity(name)
            .insert(UiKey::new(format!("arch.link.contract.{i}")));
        for doc in &c.artifacts {
            caption(
                commands,
                card,
                t,
                TextRole::Hint,
                format!("Linked artefact   /   {doc}"),
                t.accent_secondary,
            );
        }
        for (j, (review, waivers)) in c.reviews.iter().enumerate() {
            let nested = surface(commands, card, t, t.accent_secondary);
            let name = caption(
                commands,
                nested,
                t,
                TextRole::Body,
                format!("Review   /   {review}"),
                t.ink,
            );
            commands
                .entity(name)
                .insert(UiKey::new(format!("arch.link.review.{i}.{j}")));
            for (k, w) in waivers.iter().enumerate() {
                let e = caption(
                    commands,
                    nested,
                    t,
                    TextRole::Hint,
                    format!("Waiver   /   {w}"),
                    t.sunset,
                );
                commands
                    .entity(e)
                    .insert(UiKey::new(format!("arch.link.waiver.{i}.{j}.{k}")));
            }
        }
        if c.reviews.is_empty() && c.artifacts.is_empty() {
            caption(
                commands,
                card,
                t,
                TextRole::Hint,
                "No linked records in the loaded data".into(),
                t.muted,
            );
        }
    }
}

pub(super) fn spawn(commands: &mut Commands, parent: Entity, t: &Tokens, base: usize) {
    let phases = state::with(|s| {
        let ready = |index: usize| match s.reads.get(base + index) {
            Some(ReadStatus::Ready(v)) => Some(v),
            _ => None,
        };
        architecture_wall::phase_map(
            ready(PROFILE),
            ready(ARTIFACTS),
            ready(CONTRACTS),
            ready(REVIEWS),
            ready(WAIVERS),
        )
    });
    if phases.is_empty() {
        return;
    }
    let peak = phases
        .iter()
        .flat_map(|p| {
            [
                p.artifacts.as_ref().map(Vec::len),
                p.contracts.as_ref().map(Vec::len),
            ]
        })
        .flatten()
        .max()
        .unwrap_or(1)
        .max(1);
    let pane = surface(commands, parent, t, t.accent_secondary);
    caption(
        commands,
        pane,
        t,
        TextRole::Subtitle,
        "Phase explorer".into(),
        t.ink,
    );
    caption(commands,pane,t,TextRole::Hint,"Select a phase for requirements and contract links. Bars show loaded artefacts and contracts. A dash means unavailable.".into(),t.muted);
    let ribbon = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            row_gap: px(t.space[1]),
            ..style::row_node(t)
        })
        .id();
    commands.entity(pane).add_child(ribbon);
    let mut choices = Vec::new();
    for (i, p) in phases.iter().enumerate() {
        let tile = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_basis: px(125.),
                flex_grow: 1.,
                min_width: px(0.),
                max_width: px(256.),
                row_gap: px(4.),
                ..default()
            })
            .id();
        commands.entity(ribbon).add_child(tile);
        let b = button::spawn_button(
            commands,
            tile,
            t,
            &ButtonSpec {
                key: format!("arch.phase.{i}"),
                label: p.code.clone(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(b).entry::<Node>().and_modify(|mut node| {
            node.min_height = px(44.);
            node.padding = UiRect::all(px(5.));
        });
        choices.push(b);
        for (label, n, tint) in [
            (
                "Artefacts",
                p.artifacts.as_ref().map(Vec::len),
                t.accent_secondary,
            ),
            ("Contracts", p.contracts.as_ref().map(Vec::len), t.sunset),
        ] {
            let count = n.map_or_else(|| "-".into(), |v| v.to_string());
            let e = caption(
                commands,
                tile,
                t,
                TextRole::Label,
                format!("{label}   {count}"),
                tint,
            );
            commands.entity(e).insert(UiKey::new(format!(
                "arch.phase.{i}.{}",
                label.to_lowercase()
            )));
            meter(commands, tile, t, n, peak, tint);
        }
    }
    let body = commands
        .spawn(Node {
            width: percent(100.),
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.,
            row_gap: px(t.space[1]),
            ..default()
        })
        .id();
    commands.entity(pane).add_child(body);
    let revision = state::revision();
    let choices = Arc::new(choices);
    for (phase, &b) in phases.into_iter().zip(choices.iter()) {
        let controls = choices.clone();
        commands.entity(b).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  theme: Res<Theme>,
                  mut buttons: Query<&mut ButtonKind>| {
                if revision != state::revision() {
                    return;
                }
                let expand = buttons.get(b).is_ok_and(|k| *k != ButtonKind::Primary);
                for &id in controls.iter() {
                    if let Ok(mut kind) = buttons.get_mut(id) {
                        *kind = if id == b && expand {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Default
                        };
                    }
                }
                commands.entity(body).despawn_children();
                if expand {
                    detail(&mut commands, body, &theme.tokens, &phase);
                }
            },
        );
    }
}
