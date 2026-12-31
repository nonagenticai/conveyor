//! A compact, paged drill-down that shares the tenant directory snapshot.
//! No title joins. A filtered page never changes the chart's denominator.
use super::{TextRole, Tokens, UiKey, state, style};
use crate::{
    destinations::population,
    model::{
        portfolio_tree::{Entry, Membership},
        staffing::Position,
        walls::{self, WallScope},
    },
    platform::{route::Route, runtime},
    ui::{
        render::widgets::button::{self, ButtonKind, ButtonSpec},
        tokens::Rgba,
    },
};
use bevy::{prelude::*, ui_widgets::Activate};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Programmes,
    Projects,
    Standalone,
    Unknown,
    ProjectVacancies,
    Blocked,
    Team,
    Vacant,
    Packages,
}

const PAGE: usize = 3;
thread_local! {
    static VIEW:Cell<Option<(u64,Tab,usize)>>=const{Cell::new(None)};
}

fn row(c: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    let e = c
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            row_gap: px(5.),
            ..style::row_node(t)
        })
        .id();
    c.entity(parent).add_child(e);
    e
}
fn card(c: &mut Commands, parent: Entity, t: &Tokens, ink: Rgba) -> Entity {
    let e = c
        .spawn((
            Node {
                flex_basis: px(225.),
                flex_grow: 1.,
                min_width: px(0.),
                width: Val::Auto,
                align_self: AlignSelf::Stretch,
                border: UiRect::top(px(3.)),
                row_gap: px(5.),
                ..style::panel_node(t, 9.)
            },
            BackgroundColor(style::color(t.field)),
            BorderColor::all(style::color(ink)),
        ))
        .id();
    c.entity(parent).add_child(e);
    e
}
fn text(
    c: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: impl Into<String>,
    role: TextRole,
) {
    let e = style::spawn_line(c, parent, t, role, label);
    c.entity(e).insert((
        UiKey::new(format!("delivery.{key}")),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
}
fn control(
    c: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    active: bool,
) -> Entity {
    let e = button::spawn_button(
        c,
        parent,
        t,
        &ButtonSpec {
            key: format!("delivery.{key}"),
            label: label.to_owned(),
            kind: if active {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        },
    );
    c.entity(e).entry::<Node>().and_modify(|mut n| {
        n.min_height = px(42.);
        n.flex_shrink = 0.;
        n.max_width = percent(100.);
    });
    e
}
fn change(c: &mut Commands, e: Entity, tab: Tab, page: usize) {
    let request = state::read_request();
    c.entity(e).observe(move |_: On<Activate>| {
        if state::read_request() == request {
            VIEW.set(Some((request, tab, page)));
            state::touch();
        }
    });
}
fn link(c: &mut Commands, parent: Entity, t: &Tokens, key: &str, label: &str, scope: WallScope) {
    let wall_key = if matches!(&scope, WallScope::WorkPackage { .. }) {
        "project"
    } else {
        scope.kind().key()
    };
    let Some(wall) = walls::resolve(wall_key, Some(&scope)) else {
        return;
    };
    let e = control(c, parent, t, key, label, false);
    c.entity(e).entry::<Node>().and_modify(|mut n| {
        n.align_self = AlignSelf::FlexStart;
    });
    let session = runtime::session_key();
    let request = state::read_request();
    c.entity(e).observe(move |_: On<Activate>| {
        if runtime::session_key() == session && state::read_request() == request {
            runtime::write_route(Route {
                level: runtime::route_now().level,
                room: None,
                scope: wall.scope.clone(),
                dest: Some(wall.dest.clone()),
            });
        }
    });
}

/// Common scale for project membership, direct staffing and evidence coverage.
pub(in crate::destinations) fn meter(
    c: &mut Commands,
    parent: Entity,
    _t: &Tokens,
    parts: &[(usize, Rgba)],
) {
    let total: usize = parts.iter().map(|(n, _)| n).sum();
    if total == 0 {
        return;
    }
    let rail = c
        .spawn(Node {
            width: percent(100.),
            height: px(7.),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    c.entity(parent).add_child(rail);
    for &(n, ink) in parts {
        if n > 0 {
            let part = c
                .spawn((
                    Node {
                        width: percent(100. * n as f32 / total as f32),
                        height: percent(100.),
                        ..default()
                    },
                    BackgroundColor(style::color(ink)),
                ))
                .id();
            c.entity(rail).add_child(part);
        }
    }
}

fn coverage(c: &mut Commands, parent: Entity, t: &Tokens, key: &str, seats: &[Position]) {
    let empty = seats.iter().filter(|s| s.vacant).count();
    let occupied = seats.len() - empty;
    if seats.is_empty() {
        text(
            c,
            parent,
            t,
            key,
            "No direct positions loaded",
            TextRole::Hint,
        );
        return;
    }
    text(
        c,
        parent,
        t,
        key,
        format!("Direct positions   /   {occupied} assigned   /   {empty} vacant"),
        TextRole::Label,
    );
    meter(
        c,
        parent,
        t,
        &[(occupied, t.accent_secondary), (empty, t.sunset)],
    );
}

pub(crate) fn overview(c: &mut Commands, parent: Entity, t: &Tokens, path: &str) {
    if !matches!(
        path,
        "/portfolio"
            | "/programme"
            | "/projects"
            | "/portfolio/:programme_id"
            | "/projects/:project_id"
    ) || runtime::session_key().is_none()
    {
        return;
    }
    let tree = population::tree_snapshot();
    let staff = population::staffing_snapshot();
    let params = state::open_params();
    let programme = params.get("programme_id");
    let project = params.get("project_id");
    let focus = programme
        .and_then(|id| tree.programme(id))
        .or_else(|| project.and_then(|id| tree.project(id)));
    let panel = c
        .spawn((
            Node {
                flex_shrink: 0.,
                ..style::panel_node(t, 12.)
            },
            BackgroundColor(style::color(t.wood)),
            BorderColor::all(style::color(t.panel_border)),
            UiKey::new("delivery.overview"),
        ))
        .id();
    c.entity(parent).add_child(panel);
    if staff.revision == 0 || population::loading() {
        text(
            c,
            panel,
            t,
            "loading",
            "Loading delivery records…",
            TextRole::Hint,
        );
        if staff.revision == 0 {
            return;
        }
    }
    let direct = if let Some(id) = programme {
        staff.for_scope("programme", id)
    } else if let Some(id) = project {
        staff.for_scope("project", id)
    } else {
        &[]
    };
    let scoped = programme.is_some() || project.is_some();
    // The directory drops a failed source and records its label in warnings.
    // Keep valid rows when only individual records were rejected.
    let available = |empty: bool, prefix: &str| {
        !empty
            || !tree
                .warnings
                .iter()
                .any(|message| message.starts_with(prefix))
    };
    let projects_available = available(tree.projects.is_empty(), "Projects · ");
    let programmes_available = available(tree.programmes.is_empty(), "Programmes · ");
    let projects: Vec<&Entry> = tree
        .projects
        .iter()
        .filter(|p| {
            if let Some(id) = project {
                return p.id != *id && p.parent_project_id.as_ref() == Some(id);
            }
            programme
                .is_none_or(|id| matches!(&p.programme,Membership::Programme(parent) if parent==id))
        })
        .collect();
    if let Some(entry) = focus {
        let mut trail = tree.portfolio_name(entry);
        if project.is_some() {
            trail.push_str(&format!("   /   {}", tree.membership(entry)));
        }
        text(c, panel, t, "trail", trail, TextRole::Subtitle);
        text(c, panel, t, "name", &entry.name, TextRole::Value);
        if let Some(id) = &entry.owner_user_id {
            text(
                c,
                panel,
                t,
                "owner",
                format!("Owner   /   {}", staff.member(id).unwrap_or(id)),
                TextRole::Hint,
            );
        }
    } else if (project.is_some() && projects_available)
        || (programme.is_some() && programmes_available)
    {
        text(
            c,
            panel,
            t,
            "missing",
            "Record unavailable in the current portfolio list.",
            TextRole::Hint,
        );
    }
    if scoped {
        if staff.positions_available {
            coverage(c, panel, t, "coverage", direct);
        } else {
            text(
                c,
                panel,
                t,
                "unavailable",
                "Direct staffing unavailable",
                TextRole::Hint,
            );
        }
    }
    if !tree.warnings.is_empty() {
        text(
            c,
            panel,
            t,
            "warning",
            tree.warnings.join("   /   "),
            TextRole::Hint,
        );
    }
    let mut tabs = Vec::new();
    if !scoped && programmes_available {
        tabs.push((
            Tab::Programmes,
            "programmes",
            "Programmes",
            tree.programmes.len(),
        ));
    }
    if !scoped && projects_available {
        let linked = projects
            .iter()
            .filter(|e| matches!(e.programme, Membership::Programme(_)))
            .count();
        let alone = projects
            .iter()
            .filter(|e| e.programme == Membership::Standalone)
            .count();
        let unknown = projects.len() - linked - alone;
        text(
            c,
            panel,
            t,
            "distribution",
            format!(
                "Loaded projects   /   {linked} programme-linked   /   {alone} standalone   /   {unknown} unknown"
            ),
            TextRole::Label,
        );
        meter(
            c,
            panel,
            t,
            &[
                (linked, t.accent_secondary),
                (alone, t.sunset),
                (unknown, t.muted),
            ],
        );
        tabs.push((Tab::Standalone, "standalone", "Standalone", alone));
        if unknown > 0 {
            tabs.push((Tab::Unknown, "unknown", "Unknown membership", unknown));
        }
    }
    if project.is_none() && projects_available {
        tabs.push((Tab::Projects, "projects", "Projects", projects.len()));
    } else if !projects.is_empty() {
        tabs.push((Tab::Projects, "projects", "Child projects", projects.len()));
    }
    // Count projects, not positions. Keep this independent of the current
    // programme's own staffing, which only includes direct assignments.
    let has_vacancy = |e: &Entry| staff.for_scope("project", &e.id).iter().any(|p| p.vacant);
    if staff.positions_available && project.is_none() {
        let count = projects.iter().filter(|e| has_vacancy(e)).count();
        if count > 0 {
            tabs.push((
                Tab::ProjectVacancies,
                "gaps",
                "Projects with vacancies",
                count,
            ));
        }
    }
    if scoped && staff.positions_available {
        tabs.push((Tab::Team, "team", "Team", direct.len()));
        tabs.push((
            Tab::Vacant,
            "vacant",
            "Vacant",
            direct.iter().filter(|p| p.vacant).count(),
        ));
    }
    let wbs =
        project.and_then(
            |_| match state::read_status(crate::destinations::project_wall::WBS) {
                state::ReadStatus::Ready(v) => Some(v),
                _ => None,
            },
        );
    let packages: Vec<_> = wbs
        .as_ref()
        .map(crate::destinations::screens::rows)
        .unwrap_or_default()
        .into_iter()
        .filter(|v| v["kind"] == "work_package")
        .collect();
    if wbs.is_some() {
        tabs.push((Tab::Packages, "packages", "Work packages", packages.len()));
        let blocked = packages.iter().filter(|p| p["status"] == "blocked").count();
        if blocked > 0 {
            tabs.push((Tab::Blocked, "blocked", "Blocked packages", blocked));
        }
    }
    if tabs.is_empty() {
        return;
    }
    let initial = if project.is_some()
        && (direct.is_empty() || !staff.positions_available)
        && !packages.is_empty()
    {
        Tab::Packages
    } else if project.is_some() {
        Tab::Team
    } else if path == "/projects" || programme.is_some() || tree.programmes.is_empty() {
        Tab::Projects
    } else {
        Tab::Programmes
    };
    let initial = if tabs.iter().any(|(s, ..)| *s == initial) {
        initial
    } else {
        tabs.first().map_or(initial, |t| t.0)
    };
    let (_, tab, page) = VIEW
        .get()
        .filter(|(request, tab, _)| {
            *request == state::read_request() && tabs.iter().any(|(s, ..)| s == tab)
        })
        .unwrap_or((state::read_request(), initial, 0));
    let nav = row(c, panel, t);
    if let Some(Membership::Programme(id)) = focus.map(|p| &p.programme)
        && tree.programme(id).is_some()
    {
        link(
            c,
            nav,
            t,
            "parent",
            "Open programme",
            WallScope::Programme { id: id.clone() },
        );
    }
    if let Some(parent) = focus.and_then(|e| e.parent_project_id.as_deref())
        && project.is_some_and(|id| id != parent)
        && tree.project(parent).is_some()
    {
        link(
            c,
            nav,
            t,
            "parent-project",
            "Parent project",
            WallScope::Project {
                id: parent.to_owned(),
            },
        );
    }
    let total = tabs.iter().find(|(s, ..)| *s == tab).map_or(0, |t| t.3);
    for (choice, key, label, count) in tabs {
        let button = control(c, nav, t, key, &format!("{label}  {count}"), tab == choice);
        change(c, button, choice, 0);
    }
    if total == 0 {
        if let Some(message) = match tab {
            Tab::Projects if programme.is_some() => {
                Some("No linked projects loaded for this programme.")
            }
            Tab::Projects => Some("No projects loaded."),
            Tab::Programmes => Some("No programmes loaded."),
            Tab::Standalone => Some("No standalone projects loaded."),
            Tab::Packages => Some("No work packages loaded."),
            Tab::Vacant => Some("No vacant positions in this team."),
            _ => None,
        } {
            text(c, panel, t, "empty", message, TextRole::Hint);
        }
        return;
    }
    let last = (total - 1) / PAGE;
    let page = page.min(last);
    if last > 0 {
        text(
            c,
            panel,
            t,
            "range",
            format!(
                "{}–{} of {total}  /  Page {} of {}",
                page * PAGE + 1,
                ((page + 1) * PAGE).min(total),
                page + 1,
                last + 1
            ),
            TextRole::Label,
        );
        if page > 0 {
            let b = control(c, nav, t, "prev", "Previous", false);
            change(c, b, tab, page - 1);
        }
        if page < last {
            let b = control(c, nav, t, "next", "Next", false);
            change(c, b, tab, page + 1);
        }
    }
    let deck = row(c, panel, t);
    if matches!(tab, Tab::Packages | Tab::Blocked)
        && let Some(id) = project
    {
        for (i, p) in packages
            .into_iter()
            .filter(|p| tab != Tab::Blocked || p["status"] == "blocked")
            .skip(page * PAGE)
            .take(PAGE)
            .enumerate()
        {
            let status = p["status"].as_str().unwrap_or("Status unknown");
            let tile = card(
                c,
                deck,
                t,
                match status {
                    "accepted" => t.accent_secondary,
                    "blocked" => t.sunset,
                    _ => t.muted,
                },
            );
            text(
                c,
                tile,
                t,
                &format!("package.status.{i}"),
                status.replace('_', " "),
                TextRole::Label,
            );
            text(
                c,
                tile,
                t,
                &format!("package.title.{i}"),
                p["title"].as_str().unwrap_or("Untitled work package"),
                TextRole::Body,
            );
            if let Some(card_id) = p["card_id"]
                .as_str()
                .filter(|s| crate::model::population::safe_record_id(s))
            {
                link(
                    c,
                    tile,
                    t,
                    &format!("package.open.{i}"),
                    "Inspect evidence",
                    WallScope::WorkPackage {
                        project_id: id.clone(),
                        card_id: card_id.to_owned(),
                    },
                );
            } else {
                text(
                    c,
                    tile,
                    t,
                    &format!("package.missing.{i}"),
                    "No usable card link",
                    TextRole::Hint,
                );
            }
        }
    } else if matches!(tab, Tab::Team | Tab::Vacant) {
        for (i, p) in direct
            .iter()
            .filter(|p| tab != Tab::Vacant || p.vacant)
            .skip(page * PAGE)
            .take(PAGE)
            .enumerate()
        {
            let tile = card(
                c,
                deck,
                t,
                if p.vacant {
                    t.sunset
                } else {
                    t.accent_secondary
                },
            );
            text(
                c,
                tile,
                t,
                &format!("position.{i}"),
                &p.title,
                TextRole::Body,
            );
            text(
                c,
                tile,
                t,
                &format!("occupant.{i}"),
                &p.occupant,
                TextRole::Subtitle,
            );
            if !p.role.is_empty() {
                text(c, tile, t, &format!("role.{i}"), &p.role, TextRole::Label);
            }
            if let Some(manager) = staff.manager(p) {
                text(
                    c,
                    tile,
                    t,
                    &format!("reports.{i}"),
                    format!("Reports to {}", manager.title),
                    TextRole::Hint,
                );
            }
        }
    } else {
        let groups = tab == Tab::Programmes;
        let entries: Vec<_> = if groups {
            tree.programmes.iter().collect()
        } else {
            projects
        };
        for (i, p) in entries
            .into_iter()
            .filter(|e| match tab {
                Tab::Standalone => e.programme == Membership::Standalone,
                Tab::Unknown => e.programme == Membership::Unknown,
                Tab::ProjectVacancies => has_vacancy(e),
                _ => true,
            })
            .skip(page * PAGE)
            .take(PAGE)
            .enumerate()
        {
            let tile = card(
                c,
                deck,
                t,
                if groups {
                    t.accent
                } else if p.programme == Membership::Standalone {
                    t.sunset
                } else {
                    t.accent_secondary
                },
            );
            let scope = if groups {
                WallScope::Programme { id: p.id.clone() }
            } else {
                WallScope::Project { id: p.id.clone() }
            };
            let context = if groups && !projects_available {
                tree.portfolio_name(p)
            } else if groups {
                let count = tree
                    .projects
                    .iter()
                    .filter(|e| matches!(&e.programme, Membership::Programme(id) if id == &p.id))
                    .count();
                format!(
                    "{}   /   {count} linked {}",
                    tree.portfolio_name(p),
                    if count == 1 { "project" } else { "projects" }
                )
            } else {
                tree.membership(p)
            };
            text(
                c,
                tile,
                t,
                &format!("context.{i}"),
                context,
                TextRole::Label,
            );
            text(c, tile, t, &format!("title.{i}"), &p.name, TextRole::Body);
            if let Some(owner) = p.owner_user_id.as_deref().and_then(|id| staff.member(id)) {
                text(
                    c,
                    tile,
                    t,
                    &format!("owner.{i}"),
                    format!("Owner  /  {owner}"),
                    TextRole::Subtitle,
                );
            }
            if !p.status.is_empty() {
                text(
                    c,
                    tile,
                    t,
                    &format!("status.{i}"),
                    p.status.replace('_', " "),
                    TextRole::Hint,
                );
            }
            if staff.positions_available {
                coverage(
                    c,
                    tile,
                    t,
                    &format!("coverage.{i}"),
                    staff.for_scope(scope.kind().key(), &p.id),
                );
            }
            let spacer = c.spawn(style::spacer()).id();
            c.entity(tile).add_child(spacer);
            link(
                c,
                tile,
                t,
                &format!("open.{i}"),
                if groups {
                    "Open programme"
                } else {
                    "Open project"
                },
                scope,
            );
        }
    }
}

pub(super) fn progress(
    c: &mut Commands,
    parent: Entity,
    t: &Tokens,
    row: &serde_json::Value,
    done: &str,
    total: &str,
) {
    if let (Some(a), Some(b)) = (row[done].as_u64(), row[total].as_u64())
        && a <= b
        && let Ok(b) = usize::try_from(b)
    {
        meter(
            c,
            parent,
            t,
            &[
                (a as usize, t.accent_secondary),
                (b - a as usize, t.panel_border),
            ],
        );
    }
}

pub(in crate::destinations) fn section(
    c: &mut Commands,
    parent: Entity,
    t: &Tokens,
    label: &str,
) -> Entity {
    let header = c
        .spawn((
            Node {
                width: percent(100.),
                padding: UiRect::axes(px(10.), px(7.)),
                flex_shrink: 0.,
                margin: UiRect::top(px(6.)),
                border: UiRect::left(px(3.)),
                ..default()
            },
            BackgroundColor(style::color(t.field)),
            BorderColor::all(style::color(t.accent_secondary)),
        ))
        .id();
    c.entity(parent).add_child(header);
    style::spawn_line(c, header, t, TextRole::Subtitle, label)
}
