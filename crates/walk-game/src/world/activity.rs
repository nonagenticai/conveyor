//! Job history is fetched only on demand. Every request owns a fresh reply slot,
//! so switching runs or closing a desk discards even a slow response.
mod compare;
mod discovery;
mod ledger;
mod result;
mod trace;
pub(super) mod visual;
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use super::input::station_seat;
use crate::destinations::plugin::PendingStationDestination;
use crate::model::activity::{self, Call, Run};
use crate::platform::runtime;
use crate::ui::render::widgets::{
    button::{self, ButtonKind, ButtonSpec},
    form::{self, FormSpec, Forms},
    modal::{self, ModalSpec, ModalStack},
};
use crate::ui::render::{
    Theme,
    focus::UiKey,
    style::{self, TextRole},
};
use crate::ui::schema::{FieldKind, FieldSpec};
use crate::ui::tokens::Tokens;

pub(super) const KEY: &str = "world.activity";
const FORM: &str = "world.activity.call";
type Reply = Arc<Mutex<Option<Result<Value, String>>>>;

#[derive(Component)]
pub(super) struct ActivityPanel {
    session: (String, String),
}

#[derive(Component)]
pub(super) struct History {
    session: (String, String),
    room: String,
    job: String,
    runs: Vec<Run>,
    index: usize,
    cursors: Vec<String>,
    call_status: Option<&'static str>,
    ledger_visible: bool,
    request: &'static str,
    reply: Reply,
    draft: Option<(String, bool)>,
    catalog: discovery::Catalog,
    comparison: Option<compare::Pending>,
}

impl History {
    fn current(&self) -> bool {
        runtime::session_key().as_ref() == Some(&self.session)
            && station_seat(&self.room).is_ok_and(|s| s.binding_id.as_ref() == Some(&self.job))
    }

    fn fetch(&mut self, action: &'static str, input: Value) {
        self.comparison = None;
        self.request = action;
        self.reply = Reply::default();
        let reply = self.reply.clone();
        let session = self.session.clone();
        spawn_local(async move {
            if runtime::session_key() != Some(session) {
                return;
            }
            let result = if runtime::granted(action) {
                runtime::invoke_action(action, input, None, None)
                    .await
                    .map_err(|p| {
                        if action == "tools.call" {
                            p.text()
                        } else {
                            p.line()
                        }
                    })
            } else {
                Err(format!("Your role cannot use {action}."))
            };
            *reply.lock().unwrap() = Some(result);
        });
    }

    fn select(&mut self, index: usize) {
        self.index = index;
        self.call_status = None;
        self.cursors.clear();
        self.load_calls();
    }

    fn load_calls(&mut self) {
        let mut page = json!({"limit":5});
        if let Some(cursor) = self.cursors.last() {
            page["cursor"] = json!(cursor);
        }
        let mut input = json!({"run_id":self.runs[self.index].id,"page":page});
        if let Some(status) = self.call_status {
            input["status"] = json!(status);
        }
        self.fetch("tool_calls.list", input);
    }
}

fn control(commands: &mut Commands, parent: Entity, t: &Tokens, key: &str, label: &str) -> Entity {
    let button = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key: format!("{KEY}.{key}"),
            label: label.into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(button).entry::<Node>().and_modify(|mut n| {
        n.min_height = Val::Px(44.);
        n.padding = UiRect::axes(px(8.), px(5.));
    });
    button
}

pub(super) fn launcher(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    room: &str,
    name: &str,
) {
    let Ok(seat) = station_seat(room) else { return };
    let Some(job) = seat.binding_id.filter(|s| !s.is_empty()) else {
        return;
    };
    let Some(session) = runtime::session_key() else {
        return;
    };
    if !runtime::granted("runs.list") {
        return;
    }
    let room = room.to_owned();
    let name = name.to_owned();
    let launch = control(commands, parent, t, "open", "Runs and tool history");
    commands.entity(launch).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>| {
            if stack.is_open(KEY) {
                return;
            }
            if runtime::session_key().as_ref() == Some(&session)
                && station_seat(&room).is_ok_and(|s| s.binding_id.as_ref() == Some(&job))
            {
                open(&mut commands, &theme, &mut stack, &room, &name);
            }
        },
    );
}

pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    name: &str,
) {
    if stack.is_open(KEY) || !runtime::granted("runs.list") {
        return;
    }
    let Some(session) = runtime::session_key() else {
        return;
    };
    let Some(job) = station_seat(room)
        .ok()
        .and_then(|s| s.binding_id)
        .filter(|id| !id.is_empty())
    else {
        return;
    };
    let mut history = History {
        session,
        room: room.to_owned(),
        job,
        runs: vec![],
        index: 0,
        cursors: vec![],
        call_status: None,
        ledger_visible: false,
        request: "",
        reply: default(),
        draft: None,
        catalog: default(),
        comparison: None,
    };
    if !history.current() {
        return;
    }
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: format!("{name} · Job activity"),
            width: 570.,
        },
    );
    // Keep the underlying toolbox text from bleeding through the ledger.
    let panel = t.panel;
    let padding = UiRect::all(px(t.space[3]));
    commands
        .entity(dialog)
        .insert((
            ActivityPanel {
                session: history.session.clone(),
            },
            BackgroundColor(Color::srgb(panel.r, panel.g, panel.b)),
            bevy::ui_widgets::ScrollArea,
        ))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.overflow = Overflow::scroll_y();
            node.padding = padding;
        });
    let back = control(
        commands,
        dialog,
        t,
        "back",
        if stack.is_open(super::toolbox::KEY) {
            "Back to tools"
        } else {
            "Back to conversation"
        },
    );
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
    let body = commands
        .spawn(Node {
            flex_shrink: 0.,
            width: percent(100.),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(t.space[1]),
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(body);
    history.fetch("runs.list", json!({"limit":200}));
    message(
        commands,
        body,
        t,
        "Checking the 200 most recent tenant runs...",
    );
    commands.entity(body).insert(history);
}

fn message(commands: &mut Commands, body: Entity, t: &Tokens, line: &str) {
    let label = style::spawn_line(
        commands,
        body,
        t,
        TextRole::Body,
        line.chars().take(280).collect::<String>(),
    );
    commands.entity(label).insert((
        UiKey::new("world.activity.status"),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
}

fn show_run(commands: &mut Commands, body: Entity, t: &Tokens, h: &History) {
    let run = &h.runs[h.index];
    let tone = visual::status(t, &run.status);
    let summary = visual::inset(commands, body, t, tone);
    let heading = style::spawn_line(
        commands,
        summary,
        t,
        TextRole::Eyebrow,
        format!(
            "Job run {} of {} · {}",
            h.index + 1,
            h.runs.len(),
            run.status
        ),
    );
    commands.entity(heading).insert((
        TextColor(style::color(tone)),
        UiKey::new("world.activity.selected"),
    ));
    let label = style::spawn_line(
        commands,
        summary,
        t,
        TextRole::Body,
        format!(
            "{} · Attempt {}\n{} · {}",
            run.executor_kind.as_deref().unwrap_or("Run"),
            run.attempt,
            run.created_at,
            run.id.chars().take(8).collect::<String>()
        ),
    );
    commands
        .entity(label)
        .insert(UiKey::new("world.activity.run"));
    visual::runs(commands, body, t, h);
    let row = row(commands, body, t);
    refresh(commands, body, row, t);
    for (key, label, index) in [
        ("newer", "Newer", h.index.checked_sub(1)),
        ("older", "Older", Some(h.index + 1)),
    ] {
        let Some(index) = index.filter(|i| *i < h.runs.len()) else {
            continue;
        };
        let nav = control(commands, row, t, key, label);
        select_run(commands, body, nav, index);
    }
    compare::launcher(commands, body, row, t, h);
    if runtime::granted("runs.get") {
        trace::launcher(commands, row, body, t);
        let open = control(commands, row, t, "detail", "Open run");
        let path = format!("/runs/{}", run.id);
        commands.entity(open).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut pending: ResMut<PendingStationDestination>,
                  history: Query<&History>| {
                if stack.top() == Some(KEY)
                    && runtime::granted("runs.get")
                    && history.get(body).is_ok_and(History::current)
                {
                    modal::close_modal(&mut commands, &mut stack, KEY);
                    modal::close_modal(&mut commands, &mut stack, super::toolbox::KEY);
                    // Activity opens over the inbox too: the run screen must not sit behind it.
                    modal::close_modal(&mut commands, &mut stack, super::seat_collab::KEY);
                    pending.0 = Some(path.clone());
                }
            },
        );
    }
    discovery::launch(commands, body, t, h);
}

fn select_run(commands: &mut Commands, body: Entity, nav: Entity, index: usize) {
    commands.entity(nav).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              stack: Res<ModalStack>,
              theme: Res<Theme>| {
            if let Ok(mut h) = history.get_mut(body)
                && stack.top() == Some(KEY)
                && h.current()
                && runtime::granted("runs.list")
                && index < h.runs.len()
            {
                commands.entity(body).despawn_children();
                message(
                    &mut commands,
                    body,
                    &theme.tokens,
                    "Loading tool history...",
                );
                h.select(index);
            }
        },
    );
}

fn row(commands: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(t.space[1]),
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(row);
    row
}

fn refresh(commands: &mut Commands, body: Entity, parent: Entity, t: &Tokens) {
    let reload = control(commands, parent, t, "refresh", "Refresh");
    commands.entity(reload).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              theme: Res<Theme>| {
            if let Ok(mut h) = history.get_mut(body)
                && h.current()
                && h.draft.is_none()
                && runtime::granted("runs.list")
            {
                commands.entity(body).despawn_children();
                message(&mut commands, body, &theme.tokens, "Refreshing job runs...");
                h.fetch("runs.list", json!({"limit":200}));
            }
        },
    );
}

fn prepare_action(
    commands: &mut Commands,
    body: Entity,
    parent: Entity,
    t: &Tokens,
    i: usize,
    c: Call,
) {
    let prepare_button = control(commands, parent, t, &format!("prepare.{i}"), "Prepare");
    commands.entity(prepare_button).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut forms: ResMut<Forms>| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if !h.current() || !runtime::granted("tools.call") || !c.can_prepare(&h.runs[h.index]) {
                return;
            }
            prepare(
                &mut commands,
                body,
                &theme.tokens,
                &mut forms,
                &mut h,
                c.tool.clone(),
                None,
            );
        },
    );
}

fn prepare(
    commands: &mut Commands,
    body: Entity,
    t: &Tokens,
    forms: &mut Forms,
    h: &mut History,
    tool: String,
    contract: Option<(String, Option<Vec<FieldSpec>>)>,
) {
    let (hint, fields) = contract.unzip();
    let fields = fields.flatten();
    h.draft = Some((tool.clone(), fields.is_some()));

    commands.entity(body).despawn_children();
    ledger::return_to_run(commands, body, t);
    let detail = visual::inset(commands, body, t, t.sunset);
    style::spawn_line(commands, detail, t, TextRole::Eyebrow, "New tool call");
    let subject = format!("{}\nRun {}", tool, h.runs[h.index].id);
    let title = style::spawn_line(commands, detail, t, TextRole::Value, subject);
    commands.entity(title).insert(TextLayout {
        linebreak: LineBreak::WordOrCharacter,
        ..default()
    });
    if let Some(hint) = hint {
        let line = style::spawn_line(
            commands,
            body,
            t,
            TextRole::Hint,
            hint.chars().take(240).collect::<String>(),
        );
        commands
            .entity(line)
            .insert(UiKey::new("world.activity.fields"));
    }
    let warning =
        "A new call may change records or incur costs. The server checks the run's current grants.";
    style::spawn_line(commands, body, t, TextRole::Body, warning);
    let field = FieldSpec {
        name: "input".into(),
        label: "Tool input (JSON)".into(),
        hint: "Enter fresh arguments.".into(),
        required: true,
        kind: FieldKind::Json,
    };
    form::spawn_form(
        commands,
        body,
        t,
        forms,
        FormSpec {
            key: FORM,
            fields: fields.unwrap_or_else(|| vec![field]),
            initial: default(),
            notify: false,
            submit: "Send tool call".into(),
        },
    );
}

pub(super) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    mut panels: Query<(&ActivityPanel, &mut Visibility)>,
    mut history: Query<(Entity, &mut History)>,
    mut forms: ResMut<Forms>,
) {
    let session = runtime::session_key();
    if panels
        .iter()
        .any(|(panel, _)| Some(&panel.session) != session.as_ref())
    {
        modal::close_modal(&mut commands, &mut stack, KEY);
        forms.0.remove(FORM);
        return;
    }
    for (_, mut visibility) in &mut panels {
        visibility.set_if_neq(if stack.top() == Some(KEY) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Ok((body, mut h)) = history.single_mut() else {
        forms.0.remove(FORM);
        return;
    };
    let t = &theme.tokens;
    if !h.current()
        || !runtime::granted("runs.list")
        || h.ledger_visible && !runtime::granted("tool_calls.list")
        || h.request == "runs.get" && !runtime::granted("runs.get")
        || matches!(h.request, "tool_bindings.list" | "tools.list" | "tools.get")
            && !(runtime::granted("tool_bindings.list") && runtime::granted("tools.list"))
        || h.request == "tools.get" && !runtime::granted("tools.get")
        || (h.request == "tools.call" || h.draft.is_some()) && !runtime::granted("tools.call")
    {
        commands.entity(body).despawn_children().remove::<History>();
        message(
            &mut commands,
            body,
            t,
            "Seat or permissions changed. Reopen this station.",
        );
        forms.0.remove(FORM);
        return;
    }
    if let Some(object) = forms.take_submitted(FORM)
        && let Some((tool, guided)) = h.draft.take()
    {
        forms.0.remove(FORM);
        commands.entity(body).despawn_children();
        message(&mut commands, body, t, "Submitting tool call...");
        let run = &h.runs[h.index];
        let args = if guided { &object } else { &object["input"] };
        let input = json!({"run_id":run.id,"tool":tool,"input":args});
        h.fetch("tools.call", input);
        return;
    }
    compare::sync(&mut commands, t, &mut h);
    let response = h.reply.lock().unwrap().take();
    let Some(result) = response else { return };
    commands.entity(body).despawn_children();
    if h.request == "tools.call" {
        result::show(&mut commands, body, t, result);
        return;
    }
    if h.request == "tool_calls.list" {
        show_run(&mut commands, body, t, &h);
    }
    if h.request == "runs.list" && result.is_err() {
        refresh(&mut commands, body, body, t);
    }
    if matches!(
        h.request,
        "runs.get" | "tool_bindings.list" | "tools.list" | "tools.get"
    ) && result.is_err()
    {
        ledger::return_to_run(&mut commands, body, t);
    }
    let page = match result {
        Ok(value) => value,
        Err(reason) => {
            message(&mut commands, body, t, &reason);
            return;
        }
    };
    match h.request {
        "runs.get" => trace::receive(&mut commands, body, t, &h, page),
        "runs.list" => match activity::runs(page, &h.job) {
            Ok(runs) if runs.is_empty() => {
                refresh(&mut commands, body, body, t);
                message(
                    &mut commands,
                    body,
                    t,
                    "No matching job in the 200 most recent tenant runs.",
                )
            }
            Ok(runs) => {
                let index = h
                    .runs
                    .get(h.index)
                    .and_then(|current| runs.iter().position(|r| r.id == current.id))
                    .unwrap_or(0);
                h.runs = runs;
                h.select(index);
                message(&mut commands, body, t, "Loading tool history...");
            }
            Err(_) => message(&mut commands, body, t, "Unreadable run history."),
        },
        "tool_calls.list" => {
            if runtime::granted("tool_calls.list") {
                h.ledger_visible = true;
                ledger::page(&mut commands, body, t, &h, page);
            } else {
                message(
                    &mut commands,
                    body,
                    t,
                    "Your role cannot use tool_calls.list.",
                );
            }
        }
        "tool_bindings.list" | "tools.list" | "tools.get" => {
            discovery::receive(&mut commands, body, t, &mut h, &mut forms, page)
        }
        _ => {}
    }
}
