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
    ecs::system::SystemParam,
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, ScrollArea},
};
use wasm_bindgen::prelude::wasm_bindgen;

const KEY: &str = "showcase";
/// The length of one beat in the staged contract run, in seconds.
const BEAT: f32 = 0.32;

// A cached MediaQueryList follows OS preference changes during play.
#[wasm_bindgen]
extern "C" {
    type MotionQuery;
    #[wasm_bindgen(js_namespace = window, js_name = matchMedia, catch)]
    fn motion_query(query: &str) -> Result<MotionQuery, wasm_bindgen::JsValue>;
    #[wasm_bindgen(method, getter)]
    fn matches(this: &MotionQuery) -> bool;
}

thread_local! {
    static REDUCE: Option<MotionQuery> = motion_query("(prefers-reduced-motion: reduce)").ok();
}

fn reduced_motion() -> bool {
    REDUCE.with(|query| query.as_ref().is_none_or(MotionQuery::matches))
}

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
        // A parameterised screen opens the same view as its list: compare on the literal
        // segments only (`/projects/:project_id` -> `/projects`, `/design/models/:model_id` ->
        // `/design/models`).
        let base: String = path
            .split('/')
            .filter(|part| !part.starts_with(':'))
            .collect::<Vec<_>>()
            .join("/");
        match base.as_str() {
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
    /// The inspected symbol, or none to follow the pilot's outcome.
    element: Option<usize>,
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
                    width: 1360.,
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

/// What the board needs beyond the view state: its pictures, the run's clock
/// and the focus to carry across a rebuild.
#[derive(SystemParam)]
pub(super) struct Playback<'w, 's> {
    time: Res<'w, Time>,
    images: ResMut<'w, Assets<Image>>,
    focus: ResMut<'w, InputFocus>,
    keys: Query<'w, 's, (Entity, &'static UiKey)>,
    pressed: Query<'w, 's, (), With<Pressed>>,
    stamps: Query<'w, 's, (Entity, &'static mut bdd::Landing, &'static mut UiTransform)>,
    art: Local<'s, Option<bdd::Art>>,
    clock: Local<'s, f32>,
    refocus: Local<'s, Option<String>>,
}

impl Playback<'_, '_> {
    /// A rebuild replaces the focused control. Give focus to its successor.
    fn restore_focus(&mut self) {
        let Some(key) = self.refocus.take() else {
            return;
        };
        let lost = self.focus.get().is_none_or(|e| !self.keys.contains(e));
        if lost && let Some((e, _)) = self.keys.iter().find(|(_, k)| k.0 == key) {
            self.focus.set(e, FocusCause::Auto);
        }
    }

    fn advance(&mut self, commands: &mut Commands, state: &mut ResMut<Showcase>) {
        let delta = self.time.delta_secs();
        bdd::land(delta, &mut self.stamps, commands);
        if !state.pilot.running() {
            *self.clock = 0.;
            return;
        }
        *self.clock = (*self.clock + delta).min(BEAT);
        // A rebuild under a held pointer would swallow its click.
        if *self.clock >= BEAT && self.pressed.is_empty() {
            *self.clock = 0.;
            state.pilot.advance();
            if let Some(step) = state.pilot.reading() {
                state.step = step;
            }
        }
    }
}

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
    mut playback: Playback,
) {
    if !stack.is_open(KEY) {
        if previous.take().is_some() {
            *state = default();
            *playback.refocus = None;
        }
        return;
    }
    if !runtime::demo_available() {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    let Ok(parent) = canvas.single() else { return };
    playback.restore_focus();
    playback.advance(&mut commands, &mut state);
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
    *playback.refocus = playback
        .focus
        .get()
        .and_then(|e| playback.keys.get(e).ok())
        .map(|(_, key)| key.0.clone());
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
        let ink = TextColor(style::color(if state.pilot.verified() {
            tokens.success
        } else {
            tokens.sunset
        }));
        for (key, role, line) in [
            ("pilot", style::TextRole::Body, state.pilot.status()),
            ("gate", style::TextRole::Subtitle, state.pilot.gate()),
        ] {
            let e = style::spawn_line(&mut commands, body, tokens, role, line);
            commands
                .entity(e)
                .insert((UiKey::new(format!("showcase.{key}")), ink));
        }
    }
    let draw = match state.view {
        View::Library => library,
        View::Strategy => strategy::draw,
        View::Schedule => gantt::draw,
        View::Architecture => architecture::draw,
        View::Contract => {
            let art = playback
                .art
                .get_or_insert_with(|| bdd::Art::new(&mut playback.images));
            bdd::draw(&mut commands, body, tokens, compact, &state, art);
            return;
        }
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
