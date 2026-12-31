//! Render a bounded page even for very large tenants. Counts describe only
//! the current snapshot, and a denied positions read cannot imply vacancy.
use super::*;

pub(super) struct Panel<'a, 'w, 's> {
    pub(super) commands: &'a mut Commands<'w, 's>,
    pub(super) t: &'a Tokens,
    pub(super) tree: &'a PortfolioTree,
    pub(super) staff: &'a Staffing,
    pub(super) body: Entity,
}

fn joined(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("  /  ")
}

fn quantity(n: usize, noun: &str) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {noun}{plural}")
}

fn matches(query: &str, values: &[&str]) -> bool {
    query.is_empty()
        || values
            .iter()
            .any(|value| value.to_lowercase().contains(query))
}

fn position_matches(p: &Position, query: &str) -> bool {
    matches(
        query,
        &[
            &p.title,
            &p.role,
            &p.occupant,
            &p.status,
            &p.scope_kind,
            &p.scope_name,
            &p.chain,
        ],
    )
}

impl Panel<'_, '_, '_> {
    fn row(&mut self, parent: Entity) -> Entity {
        let row = self
            .commands
            .spawn(Node {
                flex_shrink: 0.,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(self.t.space[0]),
                row_gap: px(self.t.space[0]),
                ..style::row_node(self.t)
            })
            .id();
        self.commands.entity(parent).add_child(row);
        row
    }

    fn line(
        &mut self,
        parent: Entity,
        key: &str,
        label: impl Into<String>,
        role: TextRole,
        color: Rgba,
    ) {
        let e = style::spawn_line(self.commands, parent, self.t, role, label);
        self.commands.entity(e).insert((
            UiKey::new(format!("portfolio.{key}")),
            TextColor(style::color(color)),
            TextLayout {
                linebreak: LineBreak::WordOrCharacter,
                ..default()
            },
        ));
    }

    fn button(&mut self, row: Entity, key: &str, label: &str, selected: bool, action: Action) {
        let button = button::spawn_button(
            self.commands,
            row,
            self.t,
            &ButtonSpec {
                key: format!("portfolio.{key}"),
                label: label.to_string(),
                kind: if selected {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            },
        );
        self.commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.min_height = px(42.);
                node.flex_shrink = 0.;
                node.max_width = percent(100.);
            });
        self.commands
            .entity(button)
            .observe(
                |_: On<PointerPress>, mut panel: ResMut<PortfolioPanelState>| panel.dragged = false,
            )
            .observe(
                move |_: On<Activate>,
                      stack: Res<ModalStack>,
                      keys: Res<ButtonInput<KeyCode>>,
                      mut panel: ResMut<PortfolioPanelState>| {
                    let key_activation = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]);
                    if (!panel.dragged || key_activation)
                        && stack.top() == Some(KEY)
                        && panel.pending.is_none()
                    {
                        panel.pending = Some(action.clone());
                    }
                },
            );
    }

    // The title column wraps above the action on small screens. Widths are
    // logical UI units, so zoom and device scale use the same flow.
    fn card(&mut self, tint: Rgba) -> (Entity, Entity) {
        let row = self.row(self.body);
        let padding = UiRect::all(px(self.t.space[1]));
        self.commands
            .entity(row)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.padding = padding;
                n.border = UiRect::left(px(3.));
                n.border_radius = BorderRadius::all(px(5.));
            });
        self.commands.entity(row).insert((
            BackgroundColor(style::color(self.t.wood)),
            BorderColor::all(style::color(tint)),
        ));
        let column = self
            .commands
            .spawn(Node {
                flex_basis: px(172.),
                min_width: px(0.),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: px(3.),
                ..default()
            })
            .id();
        self.commands.entity(row).add_child(column);
        (row, column)
    }

    fn page(&mut self, view: &View, count: usize) -> usize {
        let pages = count.div_ceil(PAGE).max(1);
        let page = view.page.min(pages - 1);
        let label = if count == 0 {
            if view.query.trim().is_empty() {
                "No matching records loaded"
            } else {
                "No search results"
            }
            .to_owned()
        } else {
            format!(
                "{}-{} of {} loaded   /   Page {} of {}",
                page * PAGE + 1,
                ((page + 1) * PAGE).min(count),
                count,
                page + 1,
                pages
            )
        };
        self.line(self.body, "count", label, TextRole::Label, self.t.muted);
        if pages > 1 {
            let row = self.row(self.body);
            if page > 0 {
                self.button(row, "previous", "Previous", false, Action::Page(page - 1));
            }
            if page + 1 < pages {
                self.button(row, "next", "Next", false, Action::Page(page + 1));
            }
        }
        page * PAGE
    }

    pub(super) fn draw(&mut self, panel: &PortfolioPanelState, loading: bool) {
        let view = &panel.view;
        let row = self.row(self.body);
        self.button(row, "close", "Close", false, Action::Close);
        if !panel.history.is_empty() {
            self.button(row, "back", "Back", false, Action::Back);
        }
        if panel.session.is_none() {
            self.line(
                self.body,
                "signed-out",
                "Sign in and select a tenant to view its portfolio and staffing.",
                TextRole::Body,
                self.t.muted,
            );
            return;
        }
        if !loading {
            self.button(row, "refresh", "Refresh", false, Action::Refresh);
        }
        if let Some(parent) = &view.parent {
            if parent.wall().is_some() && parent.entry(self.tree).is_some() {
                self.button(row, "open", "Open record", true, Action::Open);
            }
            if parent.entry(self.tree).is_some() {
                self.button(
                    row,
                    "desk",
                    "Find desk",
                    false,
                    Action::Desk(format!("{}:{}", parent.tab.key(), parent.id)),
                );
            }
        }
        if let Some(msg) = panel.notice {
            self.line(self.body, "notice", msg, TextRole::Body, self.t.sunset);
        }
        if loading {
            self.line(
                self.body,
                "loading",
                "Refreshing tenant records...",
                TextRole::Label,
                self.t.accent_secondary,
            );
        }
        if let Some(parent) = &view.parent {
            if !self.detail(parent, view.tab) {
                return;
            }
        } else {
            let tabs = self.row(self.body);
            for (tab, key, label) in [
                (Tab::Portfolios, "portfolios", "Portfolios"),
                (Tab::Programmes, "programmes", "Programmes"),
                (Tab::Projects, "projects", "Projects"),
                (Tab::Standalone, "standalone", "Standalone"),
                (Tab::Positions, "positions", "Positions"),
                (Tab::Departments, "departments", "Departments"),
                (Tab::Jobs, "jobs", "Jobs"),
                (Tab::Capabilities, "capabilities", "Capabilities"),
            ] {
                self.button(tabs, key, label, tab == view.tab, Action::Tab(tab));
            }
        }
        let query = view.query.trim().to_lowercase();
        match view.tab {
            Tab::Departments | Tab::Jobs | Tab::Capabilities => self.definitions(view, &query),
            Tab::Positions => self.positions(view, &query),
            _ => self.entries(view, &query),
        }
        if !self.staff.status.is_empty() {
            self.line(
                self.body,
                "staffing-status",
                &self.staff.status,
                TextRole::Hint,
                self.t.sunset,
            );
        }
        for (i, warning) in self.tree.warnings.iter().enumerate() {
            self.line(
                self.body,
                &format!("warning.{i}"),
                warning,
                TextRole::Hint,
                self.t.sunset,
            );
        }
    }

    fn detail(&mut self, scope: &Scope, selected: Tab) -> bool {
        let title = scope.entry(self.tree).map(|entry| &entry.name).or_else(|| {
            scope
                .tab
                .definitions(self.staff)
                .iter()
                .find(|d| d.id == scope.id)
                .map(|d| &d.name)
        });
        let Some(title) = title else {
            self.line(
                self.body,
                "missing",
                "The selected record is no longer visible. Go back to the list.",
                TextRole::Body,
                self.t.sunset,
            );
            return false;
        };
        self.line(
            self.body,
            "detail.name",
            format!("{}  /  {title}", scope.tab.key().to_uppercase()),
            TextRole::Body,
            self.t.ink,
        );
        if let Some(entry) = scope.entry(self.tree) {
            let (label, tint) = self.context(scope.tab, entry);
            self.line(self.body, "detail.scope", label, TextRole::Subtitle, tint);
            if let Some(id) = &entry.owner_user_id {
                self.line(
                    self.body,
                    "owner",
                    format!("Owner  /  {}", self.staff.member(id).unwrap_or(id)),
                    TextRole::Label,
                    self.t.ink,
                );
            }
            if let Some(id) = &entry.parent_project_id {
                self.line(
                    self.body,
                    "parent",
                    format!(
                        "Parent project  /  {}",
                        self.tree.project(id).map(|e| e.name.as_str()).unwrap_or(id)
                    ),
                    TextRole::Label,
                    self.t.muted,
                );
            }
        }
        let is_project = matches!(scope.tab, Tab::Projects | Tab::Standalone);
        let children = self
            .tree
            .projects
            .iter()
            .filter(|p| scope.includes(p))
            .count();
        if matches!(scope.tab, Tab::Programmes | Tab::Portfolios) || (is_project && children > 0) {
            let row = self.row(self.body);
            self.button(
                row,
                "children.positions",
                "Direct staff",
                selected == Tab::Positions,
                Action::Tab(Tab::Positions),
            );
            if scope.tab == Tab::Portfolios {
                self.button(
                    row,
                    "children.programmes",
                    "Programmes",
                    selected == Tab::Programmes,
                    Action::Tab(Tab::Programmes),
                );
            }
            self.button(
                row,
                "children.projects",
                &format!(
                    "{}  {children}",
                    if is_project {
                        "Child projects"
                    } else {
                        "Projects"
                    }
                ),
                selected == Tab::Projects,
                Action::Tab(Tab::Projects),
            );
            if scope.tab == Tab::Portfolios {
                self.button(
                    row,
                    "children.standalone",
                    "Standalone",
                    selected == Tab::Standalone,
                    Action::Tab(Tab::Standalone),
                );
            }
        }
        true
    }

    fn context(&self, tab: Tab, e: &Entry) -> (String, Rgba) {
        let projects = || self.tree.projects.iter();
        match tab {
            Tab::Projects | Tab::Standalone => {
                let tint = match e.programme {
                    Membership::Standalone => self.t.sunset,
                    Membership::Unknown => self.t.muted,
                    Membership::Programme(_) => self.t.accent_secondary,
                };
                (
                    joined(&[&self.tree.membership(e), &self.tree.portfolio_name(e)]),
                    tint,
                )
            }
            Tab::Portfolios => {
                let programmes = self
                    .tree
                    .programmes
                    .iter()
                    .filter(|p| p.portfolio_id.as_ref() == Some(&e.id))
                    .count();
                let total = projects()
                    .filter(|p| p.portfolio_id.as_ref() == Some(&e.id))
                    .count();
                let standalone = projects()
                    .filter(|p| {
                        p.portfolio_id.as_ref() == Some(&e.id)
                            && p.programme == Membership::Standalone
                    })
                    .count();
                (
                    format!(
                        "{}   /   {}   /   {standalone} standalone",
                        quantity(programmes, "programme"),
                        quantity(total, "project")
                    ),
                    self.t.accent,
                )
            }
            _ => {
                let count = projects()
                    .filter(|p| matches!(&p.programme,Membership::Programme(id) if *id==e.id))
                    .count();
                (
                    format!(
                        "{}   /   {}",
                        self.tree.portfolio_name(e),
                        quantity(count, "linked project")
                    ),
                    self.t.accent_secondary,
                )
            }
        }
    }

    fn entries(&mut self, view: &View, query: &str) {
        let mut rows: Vec<_> = view
            .tab
            .entries(self.tree)
            .iter()
            .filter(|e| view.parent.as_ref().is_none_or(|parent| parent.includes(e)))
            .filter(|e| view.tab != Tab::Standalone || e.programme == Membership::Standalone)
            .filter(|e| {
                query.is_empty()
                    || matches(
                        query,
                        &[&e.name, &e.key, &e.status, &self.tree.portfolio_name(e)],
                    )
                    || (matches!(view.tab, Tab::Projects | Tab::Standalone)
                        && matches(query, &[&self.tree.membership(e)]))
                    || e.owner_user_id
                        .as_deref()
                        .and_then(|id| self.staff.member(id))
                        .is_some_and(|owner| matches(query, &[owner]))
                    || self
                        .staff
                        .for_scope(view.tab.key(), &e.id)
                        .iter()
                        .any(|p| position_matches(p, query))
            })
            .collect();
        // Filter after search, before pagination. A position attached to a
        // child project never counts as a vacancy in its parent programme.
        if self.staff.positions_available {
            let staff = self.staff;
            let with_vacancy = |e: &Entry| {
                staff
                    .for_scope(view.tab.key(), &e.id)
                    .iter()
                    .any(|p| p.vacant)
            };
            let count = rows.iter().filter(|e| with_vacancy(e)).count();
            if count > 0 || view.vacancies {
                let row = self.row(self.body);
                self.button(
                    row,
                    "gaps",
                    &format!("With vacancies  {count}"),
                    view.vacancies,
                    Action::Vacancies,
                );
            }
            if view.vacancies {
                rows.retain(|e| with_vacancy(e));
            }
        }
        let start = self.page(view, rows.len());
        for (i, e) in rows.into_iter().skip(start).take(PAGE).enumerate() {
            let (context, tint) = self.context(view.tab, e);
            let (row, col) = self.card(tint);
            self.line(
                col,
                &format!("name.{i}"),
                joined(&[&e.name, &e.key, &e.status]),
                TextRole::Body,
                self.t.ink,
            );
            self.line(
                col,
                &format!("scope.{i}"),
                context,
                TextRole::Subtitle,
                tint,
            );
            if let Some(owner) = e
                .owner_user_id
                .as_deref()
                .and_then(|id| self.staff.member(id))
            {
                self.line(
                    col,
                    &format!("owner.{i}"),
                    format!("Owner  /  {owner}"),
                    TextRole::Hint,
                    self.t.ink,
                );
            }
            let positions = self.staff.for_scope(view.tab.key(), &e.id);
            let vacant = positions.iter().filter(|p| p.vacant).count();
            let caption = if !self.staff.positions_available {
                "Staffing unavailable".to_string()
            } else if positions.is_empty() {
                "No direct positions loaded".to_string()
            } else {
                format!(
                    "{}  /  {vacant} vacant",
                    quantity(positions.len(), "direct position")
                )
            };
            self.line(
                col,
                &format!("staff.{i}"),
                caption,
                TextRole::Label,
                self.t.muted,
            );
            if !positions.is_empty() {
                self.coverage(col, positions.len(), vacant);
            }
            self.button(
                row,
                &format!("details.{i}"),
                "Details",
                false,
                Action::Details(Scope {
                    tab: view.tab,
                    id: e.id.clone(),
                }),
            );
        }
    }

    fn coverage(&mut self, parent: Entity, total: usize, vacant: usize) {
        let bar = self
            .commands
            .spawn((
                Node {
                    width: percent(100.),
                    height: px(3.),
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(style::color(self.t.sunset)),
            ))
            .id();
        let occupied = self
            .commands
            .spawn((
                Node {
                    width: percent(100. * (total - vacant) as f32 / total as f32),
                    height: percent(100.),
                    ..default()
                },
                BackgroundColor(style::color(self.t.accent_secondary)),
            ))
            .id();
        self.commands.entity(parent).add_child(bar);
        self.commands.entity(bar).add_child(occupied);
    }

    fn positions(&mut self, view: &View, query: &str) {
        if !self.staff.positions_available {
            self.line(
                self.body,
                "denied",
                "Position data unavailable for this session.",
                TextRole::Body,
                self.t.sunset,
            );
            return;
        }
        let mut rows: Vec<_> = match &view.parent {
            Some(scope) => scope.members(self.staff),
            None => self.staff.positions.iter().collect(),
        };
        rows.retain(|p| position_matches(p, query));
        let vacancies = rows.iter().filter(|p| p.vacant).count();
        if !rows.is_empty() {
            self.coverage(self.body, rows.len(), vacancies);
        }
        let row = self.row(self.body);
        self.line(
            row,
            "assigned",
            format!("{} assigned", rows.len() - vacancies),
            TextRole::Subtitle,
            self.t.accent_secondary,
        );
        self.button(
            row,
            "vacancies",
            &format!("Vacant  {vacancies}"),
            view.vacancies,
            Action::Vacancies,
        );
        if view.vacancies {
            rows.retain(|p| p.vacant);
        }
        let start = self.page(view, rows.len());
        for (i, p) in rows.into_iter().skip(start).take(PAGE).enumerate() {
            let tint = if p.vacant {
                self.t.sunset
            } else {
                self.t.accent_secondary
            };
            let (row, col) = self.card(tint);
            self.line(
                col,
                &format!("position.{i}"),
                joined(&[&p.title, &p.status]),
                TextRole::Body,
                self.t.ink,
            );
            self.line(
                col,
                &format!("occupant.{i}"),
                joined(&[&p.occupant, &p.role]),
                TextRole::Subtitle,
                tint,
            );
            self.line(
                col,
                &format!("assignment.{i}"),
                joined(&[&p.scope_kind, &p.scope_name, &p.chain]),
                TextRole::Label,
                self.t.muted,
            );
            if let Some(manager) = self.staff.manager(p) {
                self.line(
                    col,
                    &format!("reports.{i}"),
                    format!("Reports to  /  {}  /  {}", manager.title, manager.occupant),
                    TextRole::Hint,
                    self.t.muted,
                );
            }
            if p.status == "active" {
                self.button(
                    row,
                    &format!("desk.{i}"),
                    "Find desk",
                    false,
                    Action::Desk(format!("position:{}", p.id)),
                );
            }
        }
    }

    fn definitions(&mut self, view: &View, query: &str) {
        let items = view.tab.definitions(self.staff);
        let rows: Vec<_> = items
            .iter()
            .filter(|d| matches(query, &[&d.name, &d.code, &d.status]))
            .collect();
        let start = self.page(view, rows.len());
        for (i, d) in rows.into_iter().skip(start).take(PAGE).enumerate() {
            let (row, col) = self.card(self.t.accent);
            self.line(
                col,
                &format!("name.{i}"),
                joined(&[&d.name, &d.code, &d.status]),
                TextRole::Body,
                self.t.ink,
            );
            let scope = self
                .tree
                .portfolio(&d.portfolio_id)
                .map(|p| p.name.as_str())
                .unwrap_or("");
            let count = if self.staff.positions_available {
                quantity(d.positions, "linked position")
            } else {
                "Staffing unavailable".into()
            };
            self.line(
                col,
                &format!("staff.{i}"),
                joined(&[scope, &count]),
                TextRole::Subtitle,
                self.t.accent_secondary,
            );
            self.button(
                row,
                &format!("details.{i}"),
                "Details",
                false,
                Action::Details(Scope {
                    tab: view.tab,
                    id: d.id.clone(),
                }),
            );
        }
    }
}
