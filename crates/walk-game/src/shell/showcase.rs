//! A local, disposable project. No bridge, grants, or tenant records in these views.
mod architecture;
mod bdd;
mod gantt;
mod strategy;

use crate::platform::runtime;
use crate::ui::{
    render::{
        Theme,
        focus::UiKey,
        style,
        widgets::{
            button::{self, ButtonKind, ButtonSpec},
            modal::{self, ModalSpec, ModalStack},
        },
    },
    tokens::Tokens,
};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, ScrollArea},
};

const KEY: &str = "showcase";

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum View {
    Library,
    Strategy,
    Schedule,
    Architecture,
    #[default]
    Contract,
}

impl View {
    fn for_path(path: &str) -> Self {
        match path {
            "/architecture" | "/build/process-map" | "/build/processes" | "/design/adm"
            | "/design/models" => Self::Architecture,
            "/programme" | "/portfolio" | "/plan" | "/projects" => Self::Schedule,
            p if p.starts_with("/strategy/")
                || matches!(p, "bmc" | "om" | "gtm" | "ceo" | "/marketing" | "/sales") =>
            {
                Self::Strategy
            }
            _ => Self::Contract,
        }
    }
}

#[derive(Resource, Default, PartialEq, Clone)]
pub(crate) struct Showcase {
    view: View,
    bdd: usize,
    step: usize,
    pilot: crate::model::pilot::Pilot,
    diagram: usize,
    element: usize,
    task: usize,
    critical: bool,
    strategy: usize,
    block: usize,
}

#[derive(Component)]
pub(super) struct Canvas;

pub(crate) fn launcher(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    path: &str,
) {
    if !runtime::demo_available() {
        return;
    }
    let view = View::for_path(path);
    let label = match (key, view) {
        ("hud.demo", _) => "Demo",
        (_, View::Library) => "Demo library",
        (_, View::Strategy) => "Demo strategy canvas",
        (_, View::Schedule) => "Demo Gantt chart",
        (_, View::Architecture) => "Demo diagrams",
        (_, View::Contract) => "Demo Gherkin board",
    };
    let diagram = usize::from(path.starts_with("/build/"));
    let strategy = match path {
        "om" | "/strategy/operating-model" => 1,
        "gtm" | "/strategy/go-to-market" => 2,
        _ => 0,
    };
    let button = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: key.into(),
            label: label.into(),
            kind: ButtonKind::Primary,
        },
    );
    commands
        .entity(button)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              mut state: ResMut<Showcase>| {
            if !runtime::demo_available() || stack.is_open(KEY) {
                return;
            }
            *state = Showcase {
                view,
                diagram,
                strategy,
                ..default()
            };
            let dialog = modal::open_modal(
                &mut commands,
                &theme.tokens,
                &mut stack,
                ModalSpec {
                    key: KEY,
                    title: "MERIDIAN   /   LOCAL DEMO".into(),
                    width: 1140.,
                },
            );
            commands
                .entity(dialog)
                .insert(BackgroundColor(Color::srgb_u8(12, 20, 34)))
                .remove::<ScrollArea>()
                .entry::<Node>()
                .and_modify(|mut n| {
                    n.padding = UiRect::all(px(12.));
                    n.row_gap = px(6.);
                    n.max_height = percent(96.);
                    n.height = px(740.);
                    n.overflow = Overflow::clip();
                });
            let canvas = commands
                .spawn((
                    Canvas,
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.,
                        min_height: px(0.),
                        row_gap: px(8.),
                        ..default()
                    },
                ))
                .id();
            commands.entity(dialog).add_child(canvas);
        },
    );
}

#[derive(Component)]
pub(super) struct Content;

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut stack: ResMut<ModalStack>,
    mut state: ResMut<Showcase>,
    canvas: Query<Entity, With<Canvas>>,
    scroll: Query<&ScrollPosition, With<Content>>,
    mut previous: Local<Option<(Showcase, bool)>>,
) {
    if !stack.is_open(KEY) {
        if previous.take().is_some() {
            *state = default();
        }
        return;
    }
    if !runtime::demo_available() {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    let Ok(parent) = canvas.single() else { return };
    let compact = windows.single().is_ok_and(|w| w.width() / scale.0 < 1136.);
    if !theme.is_changed()
        && previous
            .as_ref()
            .is_some_and(|(old, c)| old == &*state && *c == compact)
    {
        return;
    }
    let offset = if previous
        .as_ref()
        .is_some_and(|(old, c)| old.view == state.view && *c == compact)
    {
        scroll
            .single()
            .map(|pos| ScrollPosition(pos.0))
            .unwrap_or_default()
    } else {
        default()
    };
    *previous = Some((state.clone(), compact));
    commands.entity(parent).despawn_children();
    let tokens = &theme.tokens;
    let tabs = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(5.),
            row_gap: px(5.),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(parent).add_child(tabs);
    for (key, label, view) in [
        ("strategy", "Strategy", Some(View::Strategy)),
        ("gantt", "Gantt", Some(View::Schedule)),
        ("architecture", "Diagrams", Some(View::Architecture)),
        ("bdd", "Gherkin", Some(View::Contract)),
        ("library", "Library", Some(View::Library)),
        ("close", "Close", None),
    ] {
        let button = button::spawn_button(
            &mut commands,
            tabs,
            tokens,
            &ButtonSpec {
                key: format!("showcase.{key}"),
                label: label.into(),
                kind: if view == Some(state.view) {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            },
        );
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_height = px(44.);
                n.flex_grow = 1.;
                if compact {
                    n.padding = UiRect::axes(px(6.), px(3.));
                }
            });
        commands.entity(button).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut state: ResMut<Showcase>| {
                if let Some(view) = view {
                    state.view = view;
                } else {
                    modal::close_modal(&mut commands, &mut stack, KEY);
                }
            },
        );
    }
    let body = commands
        .spawn((
            Content,
            ScrollArea,
            offset,
            UiKey::new("showcase.body"),
            Node {
                overflow: Overflow::scroll_y(),
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                min_height: px(0.),
                row_gap: px(8.),
                ..default()
            },
        ))
        .id();
    commands.entity(parent).add_child(body);
    commands.entity(body).observe(
        move |drag: On<PointerDrag>,
              mut areas: Query<(&mut ScrollPosition, &ComputedNode)>,
              scale: Res<UiScale>| {
            if drag.distance.y.abs() >= 8.
                && matches!(drag.pointer.id, bevy::picking::pointer::PointerId::Touch(_))
                && let Ok((mut scroll, node)) = areas.get_mut(body)
            {
                let limit =
                    (node.content_size().y - node.size().y).max(0.) * node.inverse_scale_factor;
                scroll.0.y = (scroll.0.y - drag.delta.y / scale.0).clamp(0., limit);
            }
        },
    );
    if matches!(state.view, View::Strategy | View::Schedule) {
        let status = style::spawn_line(
            &mut commands,
            body,
            tokens,
            style::TextRole::Body,
            state.pilot.status(),
        );
        commands.entity(status).insert((
            UiKey::new("showcase.pilot"),
            TextColor(style::color(if state.pilot.verified() {
                tokens.success
            } else {
                tokens.sunset
            })),
        ));
    }
    let draw = match state.view {
        View::Library => library,
        View::Strategy => strategy::draw,
        View::Schedule => gantt::draw,
        View::Architecture => architecture::draw,
        View::Contract => bdd::draw,
    };
    draw(&mut commands, body, tokens, compact, &state);
    style::spawn_line(
        &mut commands,
        body,
        tokens,
        style::TextRole::Hint,
        "Fictional records. Close to reset this exercise.",
    );
}

fn library(c: &mut Commands, parent: Entity, t: &Tokens, compact: bool, _: &Showcase) {
    use crate::destinations::{demo, plugin::PendingDestination, screens};
    let mut catalog = screens::load();
    catalog.sort_by_key(|s| s.title.to_lowercase());
    style::spawn_line(
        c,
        parent,
        t,
        style::TextRole::Subtitle,
        format!("{} sample workstations   /   A-Z", catalog.len()),
    );
    let grid = c
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6.),
            column_gap: px(6.),
            flex_shrink: 0.,
            width: percent(100.),
            ..default()
        })
        .id();
    c.entity(parent).add_child(grid);
    for spec in catalog {
        let path = demo::sample_path(&spec.path);
        let label = match spec.path.as_str() {
            "/evals/:eval_id/:tab" => "Eval cases".into(),
            "/board/:board_id" => "Board / Access delivery".into(),
            "/projects/:project_id/wp/:card_id" => "Work package / 813".into(),
            _ => spec.title,
        };
        let open = button::spawn_button(
            c,
            grid,
            t,
            &ButtonSpec {
                key: format!("showcase.open{path}"),
                label,
                kind: ButtonKind::Default,
            },
        );
        c.entity(open).entry::<Node>().and_modify(move |mut n| {
            n.width = percent(if compact { 100. } else { 24. });
            n.min_height = px(44.);
            n.justify_content = JustifyContent::Start;
        });
        c.entity(open).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut pending: ResMut<PendingDestination>| {
                if runtime::demo_available() {
                    modal::close_modal(&mut commands, &mut stack, KEY);
                    pending.0 = Some(path.clone());
                }
            },
        );
    }
}
