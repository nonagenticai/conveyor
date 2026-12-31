//! A workstation's live section index. Resolve targets against the current
//! layout, including nested dashboard cards, so zoom and wrapping are safe.
use super::*;
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
const KEY: &str = "dest.navigator";

#[derive(Component)]
pub(in crate::destinations) struct Source(pub usize, pub String);
#[derive(Component)]
pub(in crate::destinations) struct Index {
    session: Option<(String, String)>,
    path: Option<String>,
    request: u64,
    search: Entity,
    body: Entity,
    displayed: Option<(String, usize, u64)>,
    page: usize,
    records: Option<usize>,
    all_tables: bool,
}

pub(super) fn surface(t: &Tokens) -> Color {
    Color::srgb(t.panel.r, t.panel.g, t.panel.b)
}

pub(super) fn launcher(c: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    control(c, parent, t, None)
}

pub(super) fn browse(c: &mut Commands, parent: Entity, t: &Tokens, index: usize) {
    control(c, parent, t, Some(index));
}

fn control(c: &mut Commands, parent: Entity, t: &Tokens, records: Option<usize>) -> Entity {
    let (key, label, title) = if let Some(i) = records {
        (
            format!("dest.browse.{i}"),
            "Search rows",
            "Search loaded records",
        )
    } else {
        (
            "dest.sections".to_owned(),
            "Sections",
            "Find in workstation",
        )
    };
    let b = button::spawn_button(
        c,
        parent,
        t,
        &ButtonSpec {
            key,
            label: label.into(),
            kind: ButtonKind::Default,
        },
    );
    c.entity(b).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>| {
            if stack.top().is_some() || !state::is_open() {
                return;
            }
            let t = &theme.tokens;
            let dialog = modal::open_modal(
                &mut commands,
                t,
                &mut stack,
                ModalSpec {
                    key: KEY,
                    title: title.into(),
                    width: 620.,
                },
            );
            commands.entity(dialog).insert(BackgroundColor(surface(t)));
            let row = commands.spawn(overview::wrapping_row(t)).id();
            commands.entity(dialog).add_child(row);
            if records.is_none() {
                jump(&mut commands, row, t, "top", "Top", None);
                let tabs = commands.spawn(overview::wrapping_row(t)).id();
                commands.entity(dialog).add_child(tabs);
                let buttons = [(false, "Sections"), (true, "Records")].map(|(all, label)| {
                    button::spawn_button(
                        &mut commands,
                        tabs,
                        t,
                        &ButtonSpec {
                            key: format!("dest.jump.{}", label.to_lowercase()),
                            label: label.into(),
                            kind: if all {
                                ButtonKind::Default
                            } else {
                                ButtonKind::Primary
                            },
                        },
                    )
                });
                for (i, tab) in buttons.into_iter().enumerate() {
                    commands.entity(tab).entry::<Node>().and_modify(|mut node| {
                        node.flex_grow = 1.;
                        node.min_height = px(44.);
                    });
                    commands.entity(tab).observe(
                        move |_: On<Activate>,
                              mut panels: Query<&mut Index>,
                              mut kinds: Query<&mut ButtonKind>| {
                            let Ok(mut panel) = panels.single_mut() else {
                                return;
                            };
                            panel.all_tables = i == 1;
                            panel.page = 0;
                            panel.displayed = None;
                            for b in buttons {
                                if let Ok(mut kind) = kinds.get_mut(b) {
                                    *kind = if b == tab {
                                        ButtonKind::Primary
                                    } else {
                                        ButtonKind::Default
                                    };
                                }
                            }
                        },
                    );
                }
            }
            let close = button::spawn_button(
                &mut commands,
                row,
                t,
                &ButtonSpec {
                    key: "dest.jump.cancel".into(),
                    label: "Close".into(),
                    kind: ButtonKind::Ghost,
                },
            );
            commands.entity(close).observe(
                |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
                    modal::close_modal(&mut commands, &mut stack, KEY);
                },
            );
            let (_, search) = input::spawn_input(
                &mut commands,
                dialog,
                t,
                &InputSpec {
                    key: "dest.jump.filter".into(),
                    label: if records.is_some() {
                        "Find a value in any displayed column"
                    } else {
                        "Filter sections or search table values"
                    }
                    .into(),
                    hint: String::new(),
                    initial: String::new(),
                    multiline: false,
                },
            );
            let body = commands
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5.),
                    flex_shrink: 0.,
                    ..default()
                })
                .id();
            commands.entity(dialog).add_child(body).insert(Index {
                session: runtime::session_key(),
                path: state::open_path(),
                request: state::read_request(),
                search,
                body,
                displayed: None,
                page: 0,
                records,
                all_tables: false,
            });
        },
    );
    b
}

fn top(node: &ComputedNode, transform: &UiGlobalTransform) -> f32 {
    (transform.affine().translation.y - node.size().y * 0.5) * node.inverse_scale_factor
}

fn jump(
    c: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    target: Option<String>,
) {
    let b = button::spawn_button(
        c,
        parent,
        t,
        &ButtonSpec {
            key: format!("dest.jump.{key}"),
            label: label.into(),
            kind: if target.is_some() {
                ButtonKind::Default
            } else {
                ButtonKind::Primary
            },
        },
    );
    c.entity(b).entry::<Node>().and_modify(|mut n| {
        n.min_height = px(42.);
        n.max_width = percent(100.);
    });
    c.entity(b).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              mut stack: ResMut<ModalStack>,
              mut seen: ResMut<ScrollSeen>,
              mut roots: Query<
            (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
            With<ScreenRoot>,
        >,
              items: Query<(&UiKey, &ComputedNode, &UiGlobalTransform)>| {
            if stack.top() != Some(KEY) {
                return;
            }
            let Ok((mut scroll, root, _)) = roots.single_mut() else {
                return;
            };
            let destination = if let Some(id) = &target {
                let Some((_, node, transform)) = items.iter().find(|(k, _, _)| k.0 == *id) else {
                    return;
                };
                let Some((_, head, ht)) = items.iter().find(|(k, _, _)| k.0 == "dest.header")
                else {
                    return;
                };
                let after = top(head, ht) + head.size().y * head.inverse_scale_factor + 10.;
                let max =
                    (root.content_size().y - root.size().y).max(0.) * root.inverse_scale_factor;
                (scroll.0.y + top(node, transform) - after).clamp(0., max)
            } else {
                0.
            };
            seen.offset = destination;
            seen.pending_restore = false;
            seen.zero_streak = 0;
            scroll.0.y = destination;
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
}

fn dashboard(key: &str) -> Option<&'static str> {
    Some(match key {
        "dest.actions" => "Available actions",
        "dest.open_action" => "Current action",
        "dest.write" => "Entry form",
        "dest.artefacts" => "Artefacts",
        "dest.meeting.agenda.section" => "Meeting agenda",
        "dest.meeting.attendance" => "Attendance",
        "dest.meeting.discussion" => "Discussion",
        "dest.search.count" => "Search results",
        "improve.cases.heading" => "Coach cases",
        "improve.katas.heading" => "Kata ledger",
        "improve.chain.heading" => "Case history",
        "improve.kata.detail.heading" => "Selected Kata",
        "wp.invest.heading" => "Readiness criteria",
        "wp.scenarios.heading" => "Acceptance scenarios",
        "wp.links.heading" => "Live records",
        "wp.handoff.heading" => "Review and handoff",
        "delivery.overview" => "Portfolio & staffing",
        "pf.heading" => "Investment & capacity",
        "pr.heading" => "Programme dashboard",
        "pw.project" => "Project wall",
        "pw.evidence" => "Delivery evidence",
        "dest.board" => "Kanban lanes",
        "board.policy.0" => "Lane limits",
        "board.flow.0" => "Flow metrics",
        "board.blocked.0" => "Blocked work",
        "rack.heading" => "Operations",
        "rack.run.heading" => "Runs",
        "rack.queue.heading" => "Workers & queues",
        "rack.stack.heading" => "Services & dependencies",
        "rack.host.heading" => "Host",
        "arch.focus" => "Architecture explorer",
        "arch.phases.0" => "Architecture phases",
        "arch.artifact.0" => "Artefact repository",
        "arch.contract.0" => "Contracts",
        "arch.waiver.0" => "Waivers",
        "arch.review.0" => "Reviews",
        "council.heading" => "Council",
        "dest.board.sheet" => "Selected card",
        _ => return None,
    })
}

pub(in crate::destinations) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    mut panels: Query<&mut Index>,
    fields: Query<&EditableText>,
    items: Query<(&UiKey, &ComputedNode, &UiGlobalTransform, Option<&Source>)>,
) {
    let Ok(mut panel) = panels.single_mut() else {
        return;
    };
    if stack.top() != Some(KEY) {
        return;
    }
    if panel.session != runtime::session_key()
        || panel.path != state::open_path()
        || panel.request != state::read_request()
    {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    let Ok(field) = fields.get(panel.search) else {
        return;
    };
    let query = field.value().to_string().trim().to_lowercase();
    if panel
        .displayed
        .as_ref()
        .is_some_and(|(q, _, _)| q != &query)
    {
        panel.page = 0;
    }
    let stamp = (query.clone(), panel.page, state::revision());
    if panel.displayed.as_ref() == Some(&stamp) && !theme.is_changed() {
        return;
    }
    let t = &theme.tokens;
    let body = panel.body;
    commands.entity(body).despawn_children();
    if panel.records.is_some() || panel.all_tables {
        // Only rendered tables are searchable. A dashboard can also own
        // raw reads that were never presented as columns to this player.
        let sources = items
            .iter()
            .filter_map(|(_, _, _, source)| {
                let Source(i, name) = source?;
                Some((*i, name.as_str()))
            })
            .collect::<BTreeMap<_, _>>();
        if let Some(spec) = state::open_spec() {
            let reads = spec.read_specs();
            state::with(|s| {
                let mut total = 0;
                let mut hits = Vec::new();
                for (index, title) in sources {
                    if panel.records.is_some_and(|i| i != index) {
                        continue;
                    }
                    let (Some(read), Some(ReadStatus::Ready(v))) =
                        (reads.get(index), s.reads.get(index))
                    else {
                        continue;
                    };
                    if read.columns.is_empty() {
                        continue;
                    }
                    for row in read.table_rows(v) {
                        total += 1;
                        if query.is_empty()
                            || read.columns.iter().any(|col| {
                                screens::cell(row, &col.key).to_lowercase().contains(&query)
                            })
                        {
                            hits.push((title, read, row));
                        }
                    }
                }
                records(&mut commands, t, &mut panel, &hits, total);
            });
        }
        panel.displayed = Some(stamp);
        return;
    }
    let mut links = Vec::new();
    for (key, node, transform, source) in &items {
        let (slug, label) = if let Some(Source(index, title)) = source {
            let count = state::with(|s| match s.reads.get(*index) {
                Some(ReadStatus::Ready(v)) => format!("{} rows", screens::rows(v).len()),
                Some(ReadStatus::Denied) => "Restricted".into(),
                Some(ReadStatus::Failed(_)) => "Unavailable".into(),
                _ => "Loading".into(),
            });
            (format!("read.{index}"), format!("{title}   /   {count}"))
        } else if let Some(title) = dashboard(&key.0) {
            (key.0.clone(), title.into())
        } else {
            continue;
        };
        if label.to_lowercase().contains(&query) {
            links.push((top(node, transform), key.0.clone(), slug, label));
        }
    }
    links.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    const PAGE: usize = 6;
    let pages = links.len().div_ceil(PAGE).max(1);
    panel.page = panel.page.min(pages - 1);
    let status = if links.is_empty() {
        if query.is_empty() {
            "This workspace has one section.".into()
        } else {
            "No matching sections.".into()
        }
    } else {
        format!(
            "{} sections   /   Page {} of {}",
            links.len(),
            panel.page + 1,
            pages
        )
    };
    style::spawn_line(&mut commands, body, t, TextRole::Hint, status);
    for (_, id, slug, label) in links.into_iter().skip(panel.page * PAGE).take(PAGE) {
        jump(&mut commands, body, t, &slug, &label, Some(id));
    }
    pager(&mut commands, t, body, panel.page, pages);
    panel.displayed = Some(stamp);
}

fn pager(commands: &mut Commands, t: &Tokens, body: Entity, page: usize, pages: usize) {
    if pages > 1 {
        let row = commands.spawn(overview::wrapping_row(t)).id();
        commands.entity(body).add_child(row);
        for (next, label) in [(false, "Previous"), (true, "Next")] {
            if (!next && page == 0) || (next && page + 1 == pages) {
                continue;
            }
            let b = button::spawn_button(
                commands,
                row,
                t,
                &ButtonSpec {
                    key: format!("dest.jump.{}", label.to_lowercase()),
                    label: label.into(),
                    kind: ButtonKind::Default,
                },
            );
            commands
                .entity(b)
                .observe(move |_: On<Activate>, mut panels: Query<&mut Index>| {
                    if let Ok(mut panel) = panels.single_mut() {
                        panel.page = if next {
                            panel.page + 1
                        } else {
                            panel.page.saturating_sub(1)
                        };
                    }
                });
        }
    }
}

/// Limit all matching and display to the catalog's columns, including for
/// loaded rows beyond the 60-row table preview. Never search hidden fields.
fn records(
    c: &mut Commands,
    t: &Tokens,
    panel: &mut Index,
    list: &[(&str, &screens::ReadSpec, &Value)],
    total: usize,
) {
    const SIZE: usize = 3;
    let pages = list.len().div_ceil(SIZE).max(1);
    panel.page = panel.page.min(pages - 1);
    let body = panel.body;
    let count = style::spawn_line(
        c,
        body,
        t,
        TextRole::Subtitle,
        format!(
            "{} of {} loaded   /   Page {} of {}",
            list.len(),
            total,
            panel.page + 1,
            pages
        ),
    );
    c.entity(count).insert(UiKey::new("dest.browse.count"));
    pager(c, t, body, panel.page, pages);
    if list.is_empty() {
        let message = if total == 0 {
            "No table rows loaded."
        } else {
            "No matches in displayed columns."
        };
        style::spawn_line(c, body, t, TextRole::Hint, message);
    }
    for (i, &(source, read, row)) in list.iter().skip(panel.page * SIZE).take(SIZE).enumerate() {
        let card = overview::card(c, body, t, t.accent_secondary);
        let heading = style::spawn_line(c, card, t, TextRole::Eyebrow, source);
        c.entity(heading).insert((
            UiKey::new(format!("dest.browse.source.{i}")),
            TextColor(style::color(t.accent_secondary)),
        ));
        for (j, col) in read.columns.iter().enumerate() {
            let pair = c
                .spawn(Node {
                    column_gap: px(8.),
                    flex_shrink: 0.,
                    ..style::row_node(t)
                })
                .id();
            c.entity(card).add_child(pair);
            let name = style::spawn_line(c, pair, t, TextRole::Hint, &col.label);
            c.entity(name).insert(Node {
                width: percent(32.),
                max_width: px(154.),
                ..default()
            });
            let cell = style::spawn_line(c, pair, t, TextRole::Body, screens::cell(row, &col.key));
            c.entity(cell).insert((
                UiKey::new(format!("dest.browse.cell.{i}.{j}")),
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0.),
                    min_width: px(0.),
                    ..default()
                },
                TextLayout {
                    linebreak: LineBreak::WordOrCharacter,
                    ..default()
                },
            ));
        }
        if let Some(path) = read
            .row_route
            .as_deref()
            .and_then(|route| screens::row_route_for(route, row))
        {
            let b = button::spawn_button(
                c,
                card,
                t,
                &ButtonSpec {
                    key: format!("dest.browse.open.{i}"),
                    label: "Open record".into(),
                    kind: ButtonKind::Default,
                },
            );
            c.entity(b).observe(
                move |_: On<Activate>,
                      mut commands: Commands,
                      mut stack: ResMut<ModalStack>,
                      index: Query<&Index>| {
                    if stack.top() == Some(KEY)
                        && index.single().is_ok_and(|p| {
                            p.path == state::open_path()
                                && p.session == runtime::session_key()
                                && p.request == state::read_request()
                        })
                    {
                        modal::close_modal(&mut commands, &mut stack, KEY);
                        navigate(&path);
                    }
                },
            );
        }
    }
}
