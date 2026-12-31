//! Tenant portfolio navigator. The same population snapshot powers desks and
//! this index, including records that did not fit on the visible floor.
mod render;

use super::PendingRoom;
use crate::destinations::population;
use crate::model::{
    portfolio_tree::{Entry, Membership, PortfolioTree},
    seating::PlayerSeat,
    staffing::{Definition, Position, Staffing},
    walls::{self, WallScope},
};
use crate::platform::{route::Route, runtime};
use crate::ui::{
    render::{
        Theme,
        focus::UiKey,
        style::{self, TextRole},
        widgets::{
            button::{self, ButtonKind, ButtonSpec},
            input::{self, InputSpec},
            modal::{self, ModalSpec, ModalStack},
        },
    },
    tokens::{Rgba, Tokens},
};
use crate::world::travel::Travel;
use bevy::{prelude::*, text::EditableText, ui_widgets::Activate};

const KEY: &str = "portfolio";
const PAGE: usize = 4;
type Session = (String, String);

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Portfolios,
    #[default]
    Programmes,
    Projects,
    Standalone,
    Positions,
    Jobs,
    Capabilities,
    Departments,
}

impl Tab {
    fn key(self) -> &'static str {
        match self {
            Self::Portfolios => "portfolio",
            Self::Programmes => "programme",
            Self::Projects | Self::Standalone => "project",
            Self::Positions => "position",
            Self::Jobs => "job",
            Self::Capabilities => "capability",
            Self::Departments => "department",
        }
    }

    fn definitions(self, staff: &Staffing) -> &[Definition] {
        match self {
            Self::Jobs => &staff.jobs,
            Self::Capabilities => &staff.capabilities,
            Self::Departments => &staff.departments,
            _ => &[],
        }
    }

    fn entries(self, tree: &PortfolioTree) -> &[Entry] {
        match self {
            Self::Portfolios => &tree.portfolios,
            Self::Programmes => &tree.programmes,
            Self::Projects | Self::Standalone => &tree.projects,
            _ => &[],
        }
    }
}

#[derive(Clone)]
struct Scope {
    tab: Tab,
    id: String,
}

impl Scope {
    fn entry<'a>(&self, tree: &'a PortfolioTree) -> Option<&'a Entry> {
        match self.tab {
            Tab::Portfolios => tree.portfolio(&self.id),
            Tab::Programmes => tree.programme(&self.id),
            Tab::Projects | Tab::Standalone => tree.project(&self.id),
            _ => None,
        }
    }

    fn includes(&self, entry: &Entry) -> bool {
        match self.tab {
            Tab::Portfolios => entry.portfolio_id.as_ref() == Some(&self.id),
            Tab::Projects | Tab::Standalone => {
                entry.id != self.id && entry.parent_project_id.as_ref() == Some(&self.id)
            }
            Tab::Programmes => {
                matches!(&entry.programme, Membership::Programme(id) if *id == self.id)
            }
            _ => false,
        }
    }

    fn members<'a>(&self, staff: &'a Staffing) -> Vec<&'a Position> {
        match self.tab {
            Tab::Capabilities => staff
                .positions
                .iter()
                .filter(|p| {
                    p.capability_id == self.id
                        || (p.scope_kind == "capability" && p.scope_id == self.id)
                })
                .collect(),
            Tab::Jobs => staff
                .positions
                .iter()
                .filter(|p| p.job_id == self.id)
                .collect(),
            _ => staff.for_scope(self.tab.key(), &self.id).iter().collect(),
        }
    }

    fn wall(&self) -> Option<walls::WallRoute> {
        let id = self.id.clone();
        let scope = match self.tab {
            Tab::Projects | Tab::Standalone => WallScope::Project { id },
            Tab::Programmes => WallScope::Programme { id },
            _ => return None,
        };
        walls::resolve(self.tab.key(), Some(&scope))
    }
}

#[derive(Default)]
struct View {
    tab: Tab,
    parent: Option<Scope>,
    page: usize,
    query: String,
    vacancies: bool,
}

#[derive(Clone)]
enum Action {
    Close,
    Back,
    Refresh,
    Tab(Tab),
    Details(Scope),
    Page(usize),
    Vacancies,
    Desk(String),
    Open,
}

#[derive(Resource, Default)]
pub(crate) struct PortfolioPanelState {
    session: Option<Session>,
    dialog: Option<Entity>,
    input: Option<(Entity, Entity)>,
    body: Option<Entity>,
    view: View,
    history: Vec<View>,
    shown: Option<(u64, bool)>,
    pending: Option<Action>,
    dragged: bool,
    notice: Option<&'static str>,
}

/// Jump from a population desk directly to the same scoped staff list.
/// A removed record stays unavailable instead of opening a similarly named one.
pub(crate) fn open_record(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut PortfolioPanelState,
    room: &str,
) {
    if stack.top().is_some() {
        return;
    }
    let Some((kind, id)) = room.split_once(':') else {
        return;
    };
    let tab = match kind {
        "portfolio" => Tab::Portfolios,
        "programme" => Tab::Programmes,
        "project" => Tab::Projects,
        _ => return,
    };
    toggle(commands, tokens, stack, panel);
    panel.view.tab = tab;
    panel.change_view(
        commands,
        Action::Details(Scope {
            tab,
            id: id.to_owned(),
        }),
    );
}

pub(crate) fn toggle(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    panel: &mut PortfolioPanelState,
) {
    if stack.is_open(KEY) {
        close(commands, stack, panel, false);
        return;
    }
    if !matches!(stack.top(), None | Some("directory")) {
        return;
    }
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: KEY,
            title: "Portfolio & staffing".into(),
            width: 850.,
        },
    );
    let padding = UiRect::all(px(tokens.space[2]));
    commands
        .entity(dialog)
        .entry::<Node>()
        .and_modify(move |mut n| n.padding = padding);
    // ScrollArea handles wheels. A finger can start a swipe on a card or
    // one of its buttons without also opening the underlying record.
    commands.entity(dialog).observe(
        move |drag: On<PointerDrag>,
              mut panel: ResMut<PortfolioPanelState>,
              mut scrolls: Query<(&mut ScrollPosition, &ComputedNode)>,
              scale: Res<UiScale>| {
            if drag.distance.y.abs() < 8.
                || !matches!(drag.pointer.id, bevy::picking::pointer::PointerId::Touch(_))
            {
                return;
            }
            if let Ok((mut scroll, node)) = scrolls.get_mut(dialog) {
                let max =
                    (node.content_size().y - node.size().y).max(0.) * node.inverse_scale_factor;
                scroll.0.y = (scroll.0.y - drag.delta.y / scale.0).clamp(0., max);
                panel.dragged = true;
            }
        },
    );
    *panel = PortfolioPanelState {
        dialog: Some(dialog),
        session: runtime::session_key(),
        ..default()
    };
}

fn close(
    commands: &mut Commands,
    stack: &mut ModalStack,
    panel: &mut PortfolioPanelState,
    leave: bool,
) {
    modal::close_modal(commands, stack, KEY);
    if leave {
        modal::close_modal(commands, stack, "directory");
    }
    *panel = default();
}

impl PortfolioPanelState {
    fn change_view(&mut self, commands: &mut Commands, action: Action) {
        match action {
            Action::Tab(tab) => {
                self.view.tab = tab;
                self.view.page = 0;
                self.view.vacancies = false;
                self.view.query.clear();
            }
            Action::Details(parent) => {
                self.history.push(std::mem::take(&mut self.view));
                self.view.parent = Some(parent);
                self.view.tab = Tab::Positions;
            }
            Action::Back => self.view = self.history.pop().unwrap_or_default(),
            Action::Page(page) => {
                self.view.page = page;
                return;
            }
            Action::Vacancies => {
                self.view.vacancies = !self.view.vacancies;
                self.view.page = 0;
                return;
            }
            _ => return,
        }
        if let Some((block, _)) = self.input.take() {
            commands.entity(block).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    mut panel: ResMut<PortfolioPanelState>,
    fields: Query<&EditableText, Changed<EditableText>>,
    mut pending: ResMut<PendingRoom>,
    seat: Res<PlayerSeat>,
    travel: Res<Travel>,
    building: Res<crate::world::BuildingData>,
) {
    let Some(dialog) = panel.dialog else { return };
    if !stack.is_open(KEY) {
        *panel = default();
        return;
    }
    if panel.session != runtime::session_key() {
        close(&mut commands, &mut stack, &mut panel, false);
        return;
    }
    let staff = population::staffing_snapshot();
    let stamp = (staff.revision, population::loading());
    if let Some(action) = panel.pending.take() {
        panel.notice = None;
        panel.shown = None;
        commands.entity(dialog).insert(ScrollPosition::default());
        match action {
            Action::Close => return close(&mut commands, &mut stack, &mut panel, false),
            Action::Refresh => population::refresh(),
            Action::Desk(id) => {
                if !seat.walks() || travel.stairs.is_some() || travel.lifts.locks_movement() {
                    panel.notice = Some("Stand up and finish travelling before switching desks.");
                } else if let Some(level) = population::focus_station(&id).or_else(|| {
                    // A position can sit in an authored room, which needs no paging.
                    let room = building.0.rooms.iter().find(|room| room.id == id)?;
                    Some(room.level)
                }) {
                    pending.0 = Some((level, id));
                    return close(&mut commands, &mut stack, &mut panel, true);
                } else {
                    panel.notice = Some(
                        "This desk is unavailable. Refresh the portfolio to check for changes.",
                    );
                }
            }
            Action::Open => {
                if let Some(scope) = &panel.view.parent
                    && scope.entry(&population::tree_snapshot()).is_some()
                    && let Some(wall) = scope.wall()
                {
                    close(&mut commands, &mut stack, &mut panel, true);
                    runtime::write_route(Route {
                        level: runtime::route_now().level,
                        room: None,
                        scope: wall.scope,
                        dest: Some(wall.dest),
                    });
                    return;
                }
                panel.notice = Some("This record is no longer available.");
            }
            other => panel.change_view(&mut commands, other),
        }
    }
    let t = &theme.tokens;
    if panel.session.is_some() {
        if let Some((_, field)) = panel.input {
            if let Ok(text) = fields.get(field) {
                let query = text.value().to_string();
                if query != panel.view.query {
                    panel.view.query = query;
                    panel.view.page = 0;
                    panel.shown = None;
                }
            }
        } else {
            panel.input = Some(input::spawn_input(
                &mut commands,
                dialog,
                t,
                &InputSpec {
                    key: "portfolio.search".into(),
                    label: "Search this list".into(),
                    hint: String::new(),
                    initial: panel.view.query.clone(),
                    multiline: false,
                },
            ));
        }
    }
    if panel.shown == Some(stamp) && !theme.is_changed() {
        return;
    }
    if let Some(old) = panel.body.take() {
        commands.entity(old).despawn();
    }
    let body = commands
        .spawn(Node {
            width: percent(100.),
            flex_direction: FlexDirection::Column,
            row_gap: px(t.space[1]),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(body);
    panel.body = Some(body);
    panel.shown = Some(stamp);
    render::Panel {
        commands: &mut commands,
        t,
        tree: &population::tree_snapshot(),
        staff: &staff,
        body,
    }
    .draw(&panel, stamp.1);
}
