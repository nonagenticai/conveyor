//! Slice the read-only rack into comparable sections. Switching views never
//! reissues the worker or host reads, and never changes the selected host.
use super::*;
use crate::ui::{
    render::widgets::button::{self, ButtonKind, ButtonSpec},
    tokens::Rgba,
};
use bevy::ui::{BackgroundGradient, ColorStop, Gradient, InterpolationColorSpace, LinearGradient};
use bevy::ui_widgets::Activate;
#[derive(Clone, Copy, Component, PartialEq, Eq)]
pub(super) enum Section {
    Runs,
    Queue,
    Apps,
    Host,
}

#[derive(Component)]
struct Selector(Option<Section>);

/// A short reading on the selector lets the operator choose where to look
/// before expanding the full chain. Never infer health from a missing probe.
fn reading(section: Section, t: &Tokens) -> Option<(String, Rgba)> {
    let source = match section {
        Section::Runs => RUNS,
        Section::Queue | Section::Host => WORKERS,
        Section::Apps => DEPENDENCIES,
    };
    let value = match read_status(source)? {
        ReadStatus::Ready(value) => value,
        ReadStatus::Denied => return Some(("Not granted".into(), t.sunset)),
        ReadStatus::Idle | ReadStatus::Loading => return None,
        ReadStatus::Failed(_) => return Some(("Read failed".into(), t.danger)),
    };
    match section {
        Section::Runs => {
            let item = value.get("items").unwrap_or(&value).as_array()?.first()?;
            item["id"].as_str().filter(|s| !s.trim().is_empty())?;
            let status = item["status"].as_str()?.trim();
            if status.is_empty() || status.len() > 28 {
                return None;
            }
            let ink = match status {
                "failed" | "dead" => t.danger,
                "pending" | "queued" => t.sunset,
                "succeeded" => t.success,
                _ => t.accent_secondary,
            };
            Some((format!("Latest · {status}"), ink))
        }
        Section::Queue => {
            let queue = value["queue"].as_array()?;
            if queue.is_empty() {
                return None;
            }
            let count = queue.iter().try_fold(0u64, |sum, bucket| {
                bucket["status"].as_str().filter(|s| !s.trim().is_empty())?;
                sum.checked_add(bucket["count"].as_u64()?)
            })?;
            Some((format!("{count} jobs reported"), t.accent_secondary))
        }
        Section::Apps => {
            let (up, down, _, ink) = probes(&value, t)?;
            Some((format!("{up} up · {down} down"), ink))
        }
        Section::Host => match rack_chain::host_target(&value)? {
            HostTarget::HostUnit { host, .. } => Some((host, t.accent_secondary)),
            HostTarget::InvalidHost | HostTarget::InvalidUnit { .. } => {
                Some(("Target refused".into(), t.danger))
            }
            HostTarget::NoUnit { .. } => Some(("No unit".into(), t.sunset)),
            HostTarget::NoRegisteredHost => Some(("No host".into(), t.muted)),
        },
    }
}

fn probes(value: &Value, t: &Tokens) -> Option<(u64, u64, u64, Rgba)> {
    if rack_chain::dependency_rows(value).is_empty() {
        return None;
    }
    let summary = &value["summary"];
    let (up, down, total) = if summary.is_object() {
        (
            summary["up"].as_u64()?,
            summary["down"].as_u64()?,
            summary["total"].as_u64()?,
        )
    } else {
        let probes = value["dependencies"].as_array()?;
        let mut up = 0;
        let mut down = 0;
        for probe in probes {
            probe["key"].as_str().filter(|s| !s.trim().is_empty())?;
            match probe["status"].as_str()? {
                "up" => up += 1,
                "down" => down += 1,
                _ => return None,
            }
        }
        (up, down, probes.len() as u64)
    };
    let ink = if down > 0 {
        t.danger
    } else if up == total {
        t.success
    } else {
        t.sunset
    };
    (total > 0 && up.checked_add(down)? <= total).then_some((up, down, total, ink))
}

pub(super) fn dependencies(commands: &mut Commands, parent: Entity, t: &Tokens, value: &Value) {
    if let Some((up, _, total, ink)) = probes(value, t) {
        meter(
            commands,
            parent,
            t,
            "rack.probes",
            &format!("Available   /   {up} of {total}"),
            up as f64 / total as f64,
            ink,
        );
    }
}

pub(super) fn nav(commands: &mut Commands, parent: Entity, t: &Tokens, basis: Val) {
    let row = wrap(commands, parent, t);
    for (key, label, section) in [
        ("all", "All systems", None),
        ("runs", "Runs", Some(Section::Runs)),
        ("queue", "Queue", Some(Section::Queue)),
        ("apps", "Dependencies", Some(Section::Apps)),
        ("host", "Host detail", Some(Section::Host)),
    ] {
        let control = button::spawn_button(
            commands,
            row,
            t,
            &ButtonSpec {
                key: format!("rack.filter.{key}"),
                label: label.into(),
                kind: if section.is_none() {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            },
        );
        let gap = t.space[0];
        commands
            .entity(control)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.flex_direction = FlexDirection::Column;
                node.flex_basis = px(124.);
                node.min_width = px(0.);
                node.max_width = percent(100.);
                node.min_height = px(58.);
                node.flex_grow = 1.;
                node.row_gap = px(gap);
            });
        if let Some((caption, ink)) = section.and_then(|part| reading(part, t)) {
            let label = line(
                commands,
                control,
                t,
                &format!("rack.signal.{key}"),
                caption,
                TextRole::Hint,
            );
            commands.entity(label).insert((
                TextColor(style::color(ink)),
                TextFont::from_font_size(17.),
                TextLayout {
                    justify: Justify::Center,
                    linebreak: LineBreak::WordOrCharacter,
                },
                Pickable::IGNORE,
            ));
        }
        commands.entity(control).insert(Selector(section)).observe(
            move |_: On<Activate>,
                  mut selectors: Query<(&Selector, &mut ButtonKind)>,
                  mut parts: Query<(&Section, &mut Node)>| {
                for (s, mut kind) in &mut selectors {
                    *kind = if s.0 == section {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Default
                    };
                }
                for (s, mut n) in &mut parts {
                    n.display = if section.is_none_or(|target| target == *s) {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    n.flex_basis = if section.is_some() {
                        percent(100.)
                    } else {
                        basis
                    };
                }
            },
        );
    }
}
pub(super) fn wrap(commands: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    let e = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            row_gap: px(t.space[1]),
            align_items: AlignItems::Stretch,
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(e);
    e
}

pub(super) fn section(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    basis: Val,
    part: Section,
) -> Entity {
    let tint = match part {
        Section::Runs => t.accent_secondary,
        Section::Queue => t.sunset,
        Section::Apps => t.success,
        Section::Host => t.accent,
    };
    let e = commands
        .spawn((
            part,
            Node {
                flex_grow: 1.,
                flex_basis: basis,
                min_width: px(0.),
                max_width: percent(100.),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(1.)),
                padding: UiRect::all(px(t.space[2])),
                row_gap: px(t.space[1]),
                border_radius: BorderRadius::all(px(12.)),
                ..default()
            },
            BackgroundColor(style::color(t.wood)),
            BackgroundGradient(vec![Gradient::Linear(LinearGradient {
                color_space: InterpolationColorSpace::Srgba,
                angle: LinearGradient::TO_RIGHT,
                stops: vec![
                    ColorStop::new(style::color(tint).with_alpha(0.085), percent(0.)),
                    ColorStop::new(style::color(tint).with_alpha(0.), percent(85.)),
                ],
            })]),
            BorderColor::all(style::color(t.panel_border)),
        ))
        .id();
    commands.entity(parent).add_child(e);
    let (key, title) = match part {
        Section::Runs => ("rack.run.heading", "Run activity"),
        Section::Queue => ("rack.queue.heading", "Service queue"),
        Section::Apps => ("rack.stack.heading", "Apps & dependencies"),
        Section::Host => ("rack.host.heading", "Host resources"),
    };
    let header = commands
        .spawn((
            Node {
                border: UiRect::bottom(px(1.)),
                padding: UiRect::bottom(px(10.)),
                column_gap: px(12.),
                ..style::row_node(t)
            },
            BorderColor::all(style::color(t.panel_border)),
        ))
        .id();
    commands.entity(e).add_child(header);
    icon(commands, header, part, tint);
    let name = line(commands, header, t, key, title, TextRole::Subtitle);
    commands.entity(name).insert((
        TextColor(style::color(tint)),
        TextFont::from_font_size(22.),
        TextLayout {
            linebreak: LineBreak::WordBoundary,
            ..default()
        },
        Node {
            width: percent(100.),
            flex_basis: px(0.),
            flex_grow: 1.,
            min_width: px(0.),
            ..default()
        },
    ));
    e
}

fn meter(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    ratio: f64,
    ink: Rgba,
) {
    let e = super::line(commands, parent, t, key, label, TextRole::Label);
    commands
        .entity(e)
        .insert((TextColor(style::color(ink)), TextFont::from_font_size(16.)));
    let track = commands
        .spawn((
            Node {
                width: percent(100.),
                height: px(9.),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(5.)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(style::color(t.field_border)),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                width: percent(100. * ratio.clamp(0., 1.) as f32),
                height: percent(100.),
                ..default()
            },
            BackgroundColor(style::color(ink)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    commands.entity(parent).add_child(track);
}

pub(super) fn host(commands: &mut Commands, parent: Entity, t: &Tokens, value: &Value) {
    if rack_chain::host_metrics_rows(value).is_empty() {
        return;
    }
    // Load average is not CPU utilization. Show demand per core, not a percent.
    if let (Some(load), Some(cores)) = (
        value["cpu"]["load_1"].as_f64(),
        value["cpu"]["cores"].as_u64(),
    ) && cores > 0
        && load >= 0.
    {
        let demand = load / cores as f64;
        meter(
            commands,
            parent,
            t,
            "rack.usage.load",
            &format!("1 min load   /   {demand:.2} per core"),
            demand,
            if demand > 1. {
                t.sunset
            } else {
                t.accent_secondary
            },
        );
    }
    for (key, name) in [("memory", "Memory"), ("disk", "Disk")] {
        if let (Some(used), Some(total)) = (
            value[key]["used_bytes"].as_u64(),
            value[key]["total_bytes"].as_u64(),
        ) && total > 0
            && used <= total
        {
            let ratio = used as f64 / total as f64;
            meter(
                commands,
                parent,
                t,
                &format!("rack.usage.{key}"),
                &format!("{name}  /  {:.1}% used", 100. * ratio),
                ratio,
                t.accent_secondary,
            );
        }
    }
}

pub(super) fn queue(commands: &mut Commands, parent: Entity, t: &Tokens, value: &Value) {
    let Some(buckets) = value["queue"].as_array() else {
        return;
    };
    let mut statuses = BTreeMap::<&str, u64>::new();
    for row in buckets {
        if let (Some(status), Some(n)) = (row["status"].as_str(), row["count"].as_u64())
            && !status.is_empty()
            && n > 0
        {
            let count = statuses.entry(status).or_default();
            *count = count.saturating_add(n);
        }
    }
    let total = statuses.values().map(|n| *n as f64).sum::<f64>();
    for (i, (status, n)) in statuses.into_iter().take(10).enumerate() {
        let ink = match status {
            "failed" | "dead" => t.danger,
            "running" | "succeeded" => t.success,
            "pending" | "queued" => t.sunset,
            _ => t.accent_secondary,
        };
        meter(
            commands,
            parent,
            t,
            &format!("rack.queue.share.{i}"),
            &format!("{status}   /   {n} of {total:.0} jobs"),
            n as f64 / total,
            ink,
        );
    }
}

pub(super) fn runs(commands: &mut Commands, parent: Entity, t: &Tokens, value: &Value) {
    if state::is_demo() || !runtime::granted(RUN) {
        return;
    }
    let Some(items) = value.get("items").unwrap_or(value).as_array() else {
        return;
    };
    let row = wrap(commands, parent, t);
    for (index, run) in items.iter().take(5).enumerate() {
        let Some(id) = run["id"]
            .as_str()
            .filter(|id| crate::model::population::safe_record_id(id))
        else {
            continue;
        };
        let Some(status) = run["status"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let control = button::spawn_button(
            commands,
            row,
            t,
            &ButtonSpec {
                key: format!("rack.inspect.{index}"),
                label: format!("{}  /  {status}", rack_chain::short(id)),
                kind: ButtonKind::Default,
            },
        );
        let path = format!("/runs/{id}");
        commands.entity(control).observe(move |_: On<Activate>| {
            let now = runtime::route_now();
            runtime::write_route(crate::platform::route::Route {
                level: now.level,
                room: None,
                scope: now.scope,
                dest: Some(path.clone()),
            });
        });
    }
}

/// A small line icon in each instrument header. Shapes are intentionally
/// different so the four systems stay distinct in high contrast.
fn icon(commands: &mut Commands, parent: Entity, part: Section, tint: Rgba) {
    let frame = commands
        .spawn(Node {
            width: px(32.),
            height: px(32.),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(parent).add_child(frame);
    let mut draw = |x: f32, y: f32, w: f32, h: f32, filled: bool| {
        let shape = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(y),
                    width: px(w),
                    height: px(h),
                    border_radius: BorderRadius::all(px(2.)),
                    border: UiRect::all(px(2.)),
                    ..default()
                },
                BorderColor::all(style::color(tint)),
                BackgroundColor(if filled {
                    style::color(tint)
                } else {
                    Color::NONE
                }),
            ))
            .id();
        commands.entity(frame).add_child(shape);
    };
    match part {
        Section::Runs => {
            for (x, h) in [(2., 12.), (10., 23.), (18., 17.), (26., 27.)] {
                draw(x, 30. - h, 4., h, true);
            }
        }
        Section::Queue => {
            for (y, width) in [(4., 20.), (14., 16.), (24., 12.)] {
                draw(1., y, 5., 5., true);
                draw(10., y, width, 5., true);
            }
        }
        Section::Apps => {
            draw(14., 9., 4., 11., true);
            draw(5., 16., 22., 3., true);
            draw(10., 0., 12., 10., false);
            for x in [1., 21.] {
                draw(x + 3., 18., 4., 5., true);
                draw(x, 22., 10., 10., false);
            }
        }
        Section::Host => {
            for y in [2., 17.] {
                draw(1., y, 30., 12., false);
                draw(6., y + 4., 4., 4., true);
            }
        }
    }
}

pub(super) fn loading(commands: &mut Commands, parent: Entity, t: &Tokens, key: &str) {
    let caption = match key {
        "rack.runs" => "Fetching recent runs",
        "rack.jobs" => "Checking the queue",
        "rack.stack" => "Checking services",
        "rack.host.target" => "Locating the host",
        "rack.run" => "Fetching run details",
        "rack.workers" => "Checking workers",
        _ => "Waiting for probes",
    };
    line(
        commands,
        parent,
        t,
        &format!("{key}.loading"),
        caption,
        TextRole::Hint,
    );
    for w in [86.0_f32, 58.] {
        let rail = commands
            .spawn((
                Node {
                    height: px(9.),
                    width: percent(w),
                    border_radius: BorderRadius::all(px(5.)),
                    ..default()
                },
                BackgroundColor(style::color(t.panel_border)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(rail);
    }
}
