//! Preview the building's people without taking the directory's floor shortcut.
use crate::building::workstations::{self, Workspace};
use crate::model::round::{ROUTES, Round};
use bevy::ecs::system::SystemParam;
use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::model::{building::Building, navigation::ClickWalk, seating::PlayerSeat};
use crate::ui::render::{
    Theme,
    focus::UiKey,
    style::{self, TextRole},
    widgets::{
        button::{self, ButtonKind, ButtonSpec},
        modal::{self, ModalSpec, ModalStack},
    },
};
use crate::ui::tokens::Tokens;
use crate::world::{
    ActiveFloor, BuildingData, Selection, WorldPrompt, pulse::Pulse, travel::Travel,
};

const KEY: &str = "directory.roster";
const PAGE: usize = 3;
const WORKSPACES_PER_PAGE: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    People,
    Round,
    Jobs,
    Work(Option<usize>),
}

#[derive(Component)]
struct Preview {
    floor: u32,
    page: usize,
    tab: Tab,
    guide: Vec<Workspace>,
    guide_page: usize,
    job_page: usize,
    job_pages: usize,
    round_page: usize,
    floors: Entity,
    paging: Entity,
    shown: Option<(u32, usize, bool, Tab)>,
    jobs_order: Vec<String>,
}

#[derive(Component)]
struct Job {
    room: String,
    label: String,
}

#[derive(Component)]
struct FloorChoice(u32);

#[derive(Component)]
struct TabChoice(Tab);

#[derive(SystemParam)]
pub(crate) struct Roster<'w, 's> {
    previews: Query<'w, 's, (Entity, &'static mut Preview)>,
    jobs: Query<'w, 's, (&'static Job, &'static mut Text)>,
    choices: Query<'w, 's, (&'static FloorChoice, &'static mut ButtonKind)>,
    tabs: Query<'w, 's, (&'static TabChoice, &'static mut ButtonKind), Without<FloorChoice>>,
    round: Res<'w, Round>,
    pulse: Res<'w, Pulse>,
    seat: Res<'w, PlayerSeat>,
    travel: Res<'w, Travel>,
}

fn available(seat: &PlayerSeat, travel: &Travel) -> bool {
    seat.walks() && travel.stairs.is_none() && !travel.lift.locks_movement()
}

fn action(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    id: &str,
    label: &str,
    kind: ButtonKind,
) -> Entity {
    let e = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key: format!("directory.{id}"),
            label: label.to_owned(),
            kind,
        },
    );
    commands.entity(e).entry::<Node>().and_modify(|mut n| {
        n.min_height = Val::Px(44.);
        n.flex_shrink = 0.;
    });
    e
}

pub(super) fn launcher(commands: &mut Commands, parent: Entity, t: &Tokens, count: usize) {
    let people = action(
        commands,
        parent,
        t,
        "people",
        &format!("People   /   Visit {count} colleagues"),
        ButtonKind::Primary,
    );
    commands.entity(people).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>,
         active: Res<ActiveFloor>,
         building: Res<BuildingData>| {
            if stack.top() != Some("directory") {
                return;
            }
            let t = &theme.tokens;
            let dialog = modal::open_modal(
                &mut commands,
                t,
                &mut stack,
                ModalSpec {
                    key: KEY,
                    title: "Colleagues".into(),
                    width: 620.,
                },
            );
            let p = t.panel;
            commands
                .entity(dialog)
                .insert((ScrollArea, BackgroundColor(Color::srgb(p.r, p.g, p.b))))
                .entry::<Node>()
                .and_modify(|mut node| node.overflow = Overflow::scroll_y());
            let mut tabs_node = style::row_node(t);
            tabs_node.flex_wrap = FlexWrap::Wrap;
            tabs_node.flex_shrink = 0.;
            let tabs = commands.spawn(tabs_node).id();
            commands.entity(dialog).add_child(tabs);
            for (key, label, tab_kind) in [
                ("browse", "People", Tab::People),
                ("jobs", "Jobs", Tab::Jobs),
                ("round", "My round", Tab::Round),
                ("work", "Workspaces", Tab::Work(None)),
            ] {
                let tab = action(&mut commands, tabs, t, key, label, ButtonKind::Default);
                commands.entity(tab).insert(TabChoice(tab_kind)).observe(
                    move |_: On<Activate>, mut views: Query<&mut Preview>| {
                        if let Ok(mut view) = views.single_mut() {
                            view.tab = tab_kind;
                            view.job_page = 0;
                            view.round_page = 0;
                        }
                    },
                );
            }
            let mut row = style::row_node(t);
            row.flex_wrap = FlexWrap::Wrap;
            row.column_gap = Val::Px(5.);
            row.row_gap = Val::Px(5.);
            let choices = commands.spawn(row).id();
            commands.entity(dialog).add_child(choices);
            for level in &building.0.levels {
                let floor = level.index;
                let choice = action(
                    &mut commands,
                    choices,
                    t,
                    &format!("floor.{}", level.code),
                    &level.code,
                    ButtonKind::Default,
                );
                commands.entity(choice).entry::<Node>().and_modify(|mut n| {
                    n.flex_grow = 1.;
                    n.min_width = Val::Px(44.);
                });
                if floor == active.level {
                    commands.entity(choice).insert(AutoFocus);
                }
                commands.entity(choice).insert(FloorChoice(floor)).observe(
                    move |_: On<Activate>, mut previews: Query<&mut Preview>| {
                        if let Ok(mut view) = previews.single_mut() {
                            view.tab = Tab::People;
                            view.floor = floor;
                            view.page = 0;
                        }
                    },
                );
            }
            let nav = commands.spawn(style::row_node(t)).id();
            let body = commands
                .spawn((
                    Preview {
                        tab: Tab::People,
                        guide: workstations::workspace_guide(&building.0, active.level),
                        guide_page: 0,
                        job_page: 0,
                        job_pages: 1,
                        round_page: 0,
                        floors: choices,
                        paging: nav,
                        floor: active.level,
                        page: 0,
                        shown: None,
                        jobs_order: Vec::new(),
                    },
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(7.),
                        flex_shrink: 0.,
                        ..default()
                    },
                ))
                .id();
            commands.entity(dialog).add_child(body);
            commands.entity(dialog).add_child(nav);
            for (key, label, forward) in [("prev", "Previous", false), ("next", "Next", true)] {
                let button = action(
                    &mut commands,
                    nav,
                    t,
                    &format!("people.{key}"),
                    label,
                    ButtonKind::Default,
                );
                commands.entity(button).observe(
                    move |_: On<Activate>,
                          mut previews: Query<&mut Preview>,
                          building: Res<BuildingData>,
                          round: Res<Round>| {
                        if let Ok(mut view) = previews.single_mut() {
                            if view.tab == Tab::Work(None) {
                                let pages = view.guide.len().div_ceil(WORKSPACES_PER_PAGE).max(1);
                                view.guide_page =
                                    (view.guide_page + if forward { 1 } else { pages - 1 }) % pages;
                                return;
                            }
                            if matches!(view.tab, Tab::Jobs | Tab::Work(Some(_))) {
                                let pages = view.job_pages;
                                view.job_page =
                                    (view.job_page + if forward { 1 } else { pages - 1 }) % pages;
                                return;
                            }
                            if view.tab == Tab::Round {
                                let pages = round.pending.len().div_ceil(PAGE).max(1);
                                view.round_page =
                                    (view.round_page + if forward { 1 } else { pages - 1 }) % pages;
                                return;
                            }
                            let pages = building.0.rooms_on(view.floor).len().div_ceil(PAGE).max(1);
                            view.page = (view.page + if forward { 1 } else { pages - 1 }) % pages;
                        }
                    },
                );
            }
            let back = action(
                &mut commands,
                tabs,
                t,
                "people.back",
                "Back",
                ButtonKind::Ghost,
            );
            commands.entity(back).observe(
                |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
                    modal::close_modal(&mut commands, &mut stack, KEY)
                },
            );
        },
    );
}

fn job_rank(status: Option<&str>) -> u8 {
    match status {
        Some("waiting_approval") => 0,
        Some("failed") => 1,
        Some("running") => 2,
        _ => 3,
    }
}

fn station_label(label: &str, room: &str, pulse: &Pulse) -> String {
    match pulse.status(room) {
        Some(status) => format!("{label}  /  Job {}", status.replace('_', " ")),
        None => label.to_owned(),
    }
}

impl Roster<'_, '_> {
    pub(super) fn refresh(mut self, commands: &mut Commands, t: &Tokens, building: &Building) {
        let Ok((body, mut view)) = self.previews.single_mut() else {
            return;
        };
        let can_visit = available(&self.seat, &self.travel);
        let page = match view.tab {
            Tab::Round => view.round_page,
            Tab::Jobs | Tab::Work(Some(_)) => view.job_page,
            Tab::Work(None) => view.guide_page,
            Tab::People => view.page,
        };
        let layout = (view.floor, page, can_visit, view.tab);
        // A pulse tick marks the resource changed even when no status moved. Rebuild the job
        // list only when the urgency order actually changed, so a click is never lost to a
        // rebuild that replaces the button between its press and release.
        let pulse_reordered = view.tab == Tab::Jobs && self.pulse.is_changed() && {
            let mut rooms: Vec<_> = building
                .rooms
                .iter()
                .filter(|r| self.pulse.status(&r.id).is_some())
                .collect();
            rooms.sort_by_key(|r| (job_rank(self.pulse.status(&r.id)), &r.agent));
            let ids: Vec<String> = rooms.iter().map(|r| r.id.clone()).collect();
            ids != view.jobs_order
        };
        if view.shown == Some(layout) && !self.round.is_changed() && !pulse_reordered {
            for (job, mut text) in &mut self.jobs {
                let line = station_label(&job.label, &job.room, &self.pulse);
                if line != text.0 {
                    text.0 = line;
                }
            }
            return;
        }
        let Some(level) = building.level(view.floor) else {
            return;
        };
        view.shown = Some(layout);
        for (tab, mut kind) in &mut self.tabs {
            *kind =
                if tab.0 == view.tab || matches!((tab.0, view.tab), (Tab::Work(_), Tab::Work(_))) {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                };
        }
        for (choice, mut kind) in &mut self.choices {
            *kind = if choice.0 == level.index {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            };
        }
        commands.entity(body).despawn_children();
        let jobs = view.tab == Tab::Jobs;
        let selected = match view.tab {
            Tab::Work(Some(i)) => Some(i),
            _ => None,
        };
        let mut rooms = if let Some(i) = selected {
            view.guide[i]
                .desks
                .iter()
                .map(|&idx| &building.rooms[idx])
                .collect()
        } else if jobs {
            building
                .rooms
                .iter()
                .filter(|r| self.pulse.status(&r.id).is_some())
                .collect()
        } else {
            building.rooms_on(view.floor)
        };
        let count = if view.tab == Tab::Round {
            self.round.pending.len()
        } else {
            rooms.len()
        };
        let pages = if view.tab == Tab::Work(None) {
            view.guide.len().div_ceil(WORKSPACES_PER_PAGE).max(1)
        } else {
            count.div_ceil(PAGE).max(1)
        };
        for (entity, hidden) in [
            (view.floors, view.tab != Tab::People),
            (view.paging, pages == 1),
        ] {
            commands
                .entity(entity)
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.display = if hidden { Display::None } else { Display::Flex }
                });
        }
        let page = page.min(pages - 1);
        if view.tab == Tab::Work(None) {
            let first = page * WORKSPACES_PER_PAGE;
            style::spawn_line(
                commands,
                body,
                t,
                TextRole::Subtitle,
                format!("Find a desk   /   {} of {}", page + 1, pages),
            );
            style::spawn_line(
                commands,
                body,
                t,
                TextRole::Hint,
                "Choose a workspace to see who can show you around. Access depends on your account.",
            );
            for (i, w) in view
                .guide
                .iter()
                .enumerate()
                .skip(first)
                .take(WORKSPACES_PER_PAGE)
            {
                let choice = action(
                    commands,
                    body,
                    t,
                    &format!("work{}", w.path),
                    &format!("{}   /   {}", w.title, w.desks.len()),
                    ButtonKind::Default,
                );
                commands.entity(choice).observe(
                    move |_: On<Activate>, mut previews: Query<&mut Preview>| {
                        if let Ok(mut view) = previews.single_mut() {
                            view.tab = Tab::Work(Some(i));
                            view.job_page = 0;
                        }
                    },
                );
            }
            return;
        }
        if view.tab == Tab::Round {
            view.round_page = page;
            round_view(
                commands,
                body,
                t,
                building,
                can_visit,
                &self.round,
                page,
                &self.pulse,
            );
            return;
        }
        if selected.is_some() {
            view.job_pages = pages;
            view.job_page = page;
        } else if jobs {
            view.job_pages = pages;
            view.job_page = page;
            if rooms.is_empty() {
                view.jobs_order.clear();
                let message = style::spawn_line(
                    commands,
                    body,
                    t,
                    TextRole::Body,
                    self.pulse.empty_message(),
                );
                commands
                    .entity(message)
                    .insert(UiKey::new("directory.jobs.empty"));
                return;
            }
            rooms.sort_by_key(|r| (job_rank(self.pulse.status(&r.id)), &r.agent));
            view.jobs_order = rooms.iter().map(|r| r.id.clone()).collect();
        } else {
            rooms.sort_by_key(|r| &r.agent);
        }
        let first = page * PAGE;
        let heading = format!(
            "{}   /   {}-{} of {}",
            if let Some(i) = selected {
                &view.guide[i].title
            } else if jobs {
                "Latest jobs by desk"
            } else {
                &level.title
            },
            first + 1,
            (first + PAGE).min(rooms.len()),
            rooms.len()
        );
        let title = style::spawn_line(commands, body, t, TextRole::Subtitle, heading);
        commands.entity(title).insert((
            UiKey::new("directory.people.floor"),
            TextColor(style::color(t.accent_secondary)),
        ));
        if jobs {
            let stops = crate::model::round::attention_stops(
                &self.round.pending,
                rooms.iter().filter_map(|room| {
                    let (binding, run) = self.pulse.job(&room.id)?;
                    Some((room.id.as_str(), binding, run.status.as_str()))
                }),
            );
            if !stops.is_empty() {
                let add = action(
                    commands,
                    body,
                    t,
                    "triage",
                    &format!("Add to round   /   Needs attention ({})", stops.len()),
                    ButtonKind::Primary,
                );
                let session = crate::platform::runtime::session_key();
                commands.entity(add).observe(
                    move |_: On<Activate>,
                          mut round: ResMut<Round>,
                          mut views: Query<&mut Preview>,
                          pulse: Res<Pulse>| {
                        if session.is_none() || session != crate::platform::runtime::session_key() {
                            return;
                        }
                        if let Ok(mut view) = views.single_mut() {
                            for id in &stops {
                                if !round.pending.contains(id)
                                    && matches!(
                                        pulse.status(id),
                                        Some("failed" | "waiting_approval")
                                    )
                                {
                                    round.toggle(id);
                                }
                            }
                            view.tab = Tab::Round;
                            view.round_page = 0;
                        }
                    },
                );
            }
        }
        if !can_visit {
            style::spawn_line(
                commands,
                body,
                t,
                TextRole::Body,
                "Stand up or finish travelling to start a visit.",
            );
        }
        for room in rooms.into_iter().skip(first).take(PAGE) {
            let Some(level) = building.level(room.level) else {
                continue;
            };
            let card = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.),
                        padding: UiRect::all(Val::Px(9.)),
                        border_radius: BorderRadius::all(Val::Px(6.)),
                        ..default()
                    },
                    BackgroundColor(style::color(t.field)),
                ))
                .id();
            commands.entity(body).add_child(card);
            let details = commands
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: Val::Px(0.),
                    min_width: Val::Px(0.),
                    row_gap: Val::Px(2.),
                    ..default()
                })
                .id();
            commands.entity(card).add_child(details);
            let name = style::spawn_line(commands, details, t, TextRole::Subtitle, &room.agent);
            commands.entity(name).insert((
                TextColor(style::color(t.parchment)),
                UiKey::new(format!("directory.name.{}", room.id)),
            ));
            let role = style::spawn_line(commands, details, t, TextRole::Body, &room.role);
            commands
                .entity(role)
                .insert(UiKey::new(format!("directory.role.{}", room.id)));
            let label = if let Some(i) = selected {
                let access =
                    if workstations::destination(&room.id) == Some(view.guide[i].path.as_str()) {
                        "Main workspace"
                    } else {
                        "Under Tools"
                    };
                format!("{}  /  {access}", level.code)
            } else if jobs {
                format!("{}  /  {}", level.code, style::ascii(&room.label))
            } else {
                style::ascii(&room.label)
            };
            let job = style::spawn_line(
                commands,
                details,
                t,
                TextRole::Hint,
                station_label(&label, &room.id, &self.pulse),
            );
            commands.entity(job).insert((
                UiKey::new(format!("directory.job.{}", room.id)),
                Job {
                    room: room.id.clone(),
                    label,
                },
            ));
            if jobs {
                let tint = match self.pulse.status(&room.id) {
                    Some("waiting_approval") => t.sunset,
                    Some("failed") => t.danger,
                    Some("running") => t.accent_secondary,
                    _ => t.muted,
                };
                commands
                    .entity(card)
                    .insert(BorderColor::all(style::color(tint)))
                    .entry::<Node>()
                    .and_modify(|mut n| n.border = UiRect::left(Val::Px(4.)));
            }
            let in_plan = self.round.pending.iter().position(|v| *v == room.id);
            let add = action(
                commands,
                card,
                t,
                &format!("add.{}", room.id),
                &in_plan.map_or_else(|| "Add".into(), |i| format!("#{}", i + 1)),
                if in_plan.is_some() {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            );
            let stop = room.id.clone();
            commands
                .entity(add)
                .observe(move |_: On<Activate>, mut round: ResMut<Round>| round.toggle(&stop));
            if !can_visit {
                continue;
            }
            let visit = action(
                commands,
                card,
                t,
                &format!("visit.{}", room.id),
                "Visit",
                ButtonKind::Primary,
            );
            let (floor, id, name, code) = (
                level.index,
                room.id.clone(),
                room.agent.clone(),
                level.code.clone(),
            );
            commands.entity(visit).observe(
                move |_: On<Activate>,
                      mut commands: Commands,
                      mut stack: ResMut<ModalStack>,
                      seat: Res<PlayerSeat>,
                      travel: Res<Travel>,
                      mut prompt: ResMut<WorldPrompt>,
                      mut selection: ResMut<Selection>,
                      mut walk: ResMut<ClickWalk>| {
                    if stack.top() != Some(KEY) || !available(&seat, &travel) {
                        return;
                    }
                    prompt.clear_dialogue();
                    selection.room = None;
                    walk.guide(floor, &id, &name, &code);
                    modal::close_modal(&mut commands, &mut stack, KEY);
                    modal::close_modal(&mut commands, &mut stack, "directory");
                },
            );
        }
    }
}

fn round_view(
    commands: &mut Commands,
    body: Entity,
    t: &Tokens,
    building: &Building,
    can_visit: bool,
    round: &Round,
    page: usize,
    pulse: &Pulse,
) {
    if round.pending.is_empty() {
        if round.met > 0 {
            style::spawn_line(
                commands,
                body,
                t,
                TextRole::Subtitle,
                format!("Round complete · {} visits", round.met),
            );
        }
        style::spawn_line(
            commands,
            body,
            t,
            TextRole::Body,
            "Choose a guided round or use Add under People to plan your own. Each visit pauses for conversation and desk work.",
        );
        for (i, (title, ids)) in ROUTES.iter().enumerate() {
            let floors: Vec<_> = ids
                .iter()
                .filter_map(|id| building.rooms.iter().find(|r| r.id == *id))
                .filter_map(|r| building.level(r.level))
                .map(|l| l.code.as_str())
                .collect();
            let choose = action(
                commands,
                body,
                t,
                &format!("route.{i}"),
                title,
                ButtonKind::Primary,
            );
            style::spawn_line(
                commands,
                body,
                t,
                TextRole::Hint,
                format!("{} stops   /   {}", ids.len(), floors.join("  >  ")),
            );
            commands
                .entity(choose)
                .observe(move |_: On<Activate>, mut round: ResMut<Round>| {
                    *round = Round::default();
                    for id in *ids {
                        round.toggle(id);
                    }
                });
        }
        return;
    }
    style::spawn_line(
        commands,
        body,
        t,
        TextRole::Subtitle,
        format!(
            "My round   /   {} visited   /   {} left",
            round.met,
            round.pending.len()
        ),
    );
    let row = commands.spawn(style::row_node(t)).id();
    commands.entity(body).add_child(row);
    if can_visit {
        let start = action(
            commands,
            row,
            t,
            "start",
            if round.met == 0 {
                "Start walk"
            } else {
                "Continue"
            },
            ButtonKind::Primary,
        );
        commands.entity(start).observe(
            |_: On<Activate>,
             mut commands: Commands,
             mut stack: ResMut<ModalStack>,
             seat: Res<PlayerSeat>,
             travel: Res<Travel>,
             mut prompt: ResMut<WorldPrompt>,
             mut selection: ResMut<Selection>,
             mut walk: ResMut<ClickWalk>,
             building: Res<BuildingData>,
             mut round: ResMut<Round>| {
                if stack.top() != Some(KEY)
                    || !available(&seat, &travel)
                    || !round.resume(&building.0, &mut walk)
                {
                    return;
                }
                prompt.clear_dialogue();
                selection.room = None;
                modal::close_modal(&mut commands, &mut stack, KEY);
                modal::close_modal(&mut commands, &mut stack, "directory");
            },
        );
    } else {
        style::spawn_line(
            commands,
            body,
            t,
            TextRole::Hint,
            "Stand up or finish travelling to walk.",
        );
    }
    let clear = action(commands, row, t, "clear", "Clear", ButtonKind::Ghost);
    commands
        .entity(clear)
        .observe(|_: On<Activate>, mut round: ResMut<Round>| *round = Round::default());
    style::spawn_line(
        commands,
        body,
        t,
        TextRole::Hint,
        "Cancelling a walk keeps your remaining stops.",
    );
    for (i, id) in round
        .pending
        .iter()
        .enumerate()
        .skip(page * PAGE)
        .take(PAGE)
    {
        let Some(room) = building.rooms.iter().find(|r| r.id == *id) else {
            continue;
        };
        let Some(level) = building.level(room.level) else {
            continue;
        };
        let row = commands.spawn(style::row_node(t)).id();
        commands.entity(body).add_child(row);
        let details = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                flex_basis: Val::Px(0.),
                min_width: Val::Px(0.),
                ..default()
            })
            .id();
        commands.entity(row).add_child(details);
        let line = style::spawn_line(
            commands,
            details,
            t,
            TextRole::Subtitle,
            format!(
                "{}   /   {}   /   {}",
                round.met + i + 1,
                level.code,
                room.agent
            ),
        );
        commands
            .entity(line)
            .insert(TextColor(style::color(t.accent_secondary)));
        if i > 0 {
            let first = action(
                commands,
                row,
                t,
                &format!("first.{id}"),
                "First",
                ButtonKind::Ghost,
            );
            let stop = id.clone();
            commands.entity(first).observe(
                move |_: On<Activate>,
                      mut round: ResMut<Round>,
                      mut previews: Query<&mut Preview>| {
                    round.prioritize(&stop);
                    if let Ok(mut view) = previews.single_mut() {
                        view.round_page = 0;
                    }
                },
            );
        }
        let remove = action(
            commands,
            row,
            t,
            &format!("remove.{id}"),
            "Remove",
            ButtonKind::Default,
        );
        let id = id.clone();
        commands
            .entity(remove)
            .observe(move |_: On<Activate>, mut round: ResMut<Round>| round.toggle(&id));
        let label = style::ascii(&room.label);
        let line = style::spawn_line(
            commands,
            details,
            t,
            TextRole::Body,
            station_label(&label, &room.id, pulse),
        );
        commands.entity(line).insert((
            Job {
                room: room.id.clone(),
                label,
            },
            UiKey::new(format!("directory.stop.{}", room.id)),
        ));
    }
}
