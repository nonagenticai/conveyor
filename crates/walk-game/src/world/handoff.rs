//! Queue-to-position requests. A physical chair conveys no authority:
//! re-read the holder and recipient in the current tenant before writing.
pub(super) mod review;
use super::input::station_seat;
use crate::{
    model::{
        inbox::Position,
        observations::uuid,
        requests::{self, Request},
    },
    platform::runtime,
    ui::{
        render::{
            Theme,
            focus::UiKey,
            style::{self, TextRole},
            widgets::{
                button::{self, ButtonKind, ButtonSpec},
                modal::{self, ModalSpec, ModalStack},
            },
        },
        tokens::Tokens,
    },
};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, ScrollArea},
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use wasm_bindgen_futures::spawn_local;

const KEY: &str = "world.handoff";
const LIST: &str = "collaboration.list";
const SEND: &str = "collaboration.request";
const ANSWER: &str = "collaboration.answer";

fn holds(p: &Position) -> bool {
    p.holder_user_id
        .as_deref()
        .is_some_and(|id| uuid(id) && runtime::with(|rt| rt.principal_id() == Some(id)))
}

pub(super) fn can_request(room: &str) -> bool {
    runtime::granted(SEND) && station_seat(room).is_ok_and(|p| holds(&p))
}

type Session = (String, String);
type Reply = Arc<Mutex<Progress>>;
#[derive(Default)]
enum Progress {
    #[default]
    Checking,
    Sending,
    Done(Result<Response, String>),
}
enum Response {
    Recipients(Vec<Position>),
    Page(Vec<Request>, Option<String>),
    Receipt(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Audience {
    #[default]
    All,
    Holders,
    Jobs,
}
impl Audience {
    fn accepts(self, position: &Position) -> bool {
        match self {
            Self::All => true,
            Self::Holders => position.holder_user_id.as_deref().is_some_and(uuid),
            Self::Jobs => position.binding_id.as_deref().is_some_and(uuid),
        }
    }
}

#[derive(Clone)]
enum Action {
    Browse(Audience, usize),
    ToggleOpen,
    Confirm(Option<(usize, &'static str)>),
    Recipients,
    List(bool, Option<String>),
    Pick(usize),
    Send(&'static str),
    Answer(usize, &'static str),
}

#[derive(Component)]
pub(super) struct Panel {
    session: Session,
    room: String,
    seat: Position,
    card: Option<(String, String)>,
    peers: Vec<Position>,
    picked: Option<usize>,
    audience: Audience,
    page: usize,
    open_only: bool,
    confirm: Option<(usize, &'static str)>,
    rows: Vec<Request>,
    incoming: bool,
    next: Option<String>,
    pending: Option<Reply>,
    notice: String,
    dirty: bool,
}

impl Panel {
    fn current(&self) -> bool {
        runtime::session_key().as_ref() == Some(&self.session)
            && station_seat(&self.room).is_ok_and(|p| p.id == self.seat.id)
            && if self.card.is_some() {
                can_request(&self.room)
            } else {
                runtime::granted(LIST)
            }
    }

    fn act(&mut self, action: Action) {
        if self.pending.is_some() || !self.current() {
            return;
        }
        self.dirty = true;
        let mut recipient = None;
        let (name, body) = match action {
            Action::Browse(audience, page) => {
                self.audience = audience;
                self.page = page;
                self.picked = None;
                return;
            }
            Action::ToggleOpen => {
                self.open_only = !self.open_only;
                return;
            }
            Action::Confirm(choice) => {
                self.confirm = choice;
                return;
            }
            Action::Recipients => {
                self.page = 0;
                self.audience = Audience::All;
                self.picked = None;
                ("positions.list", json!({}))
            }
            Action::Pick(i) => {
                self.picked = Some(i);
                return;
            }
            Action::List(incoming, cursor) => {
                self.incoming = incoming;
                self.confirm = None;
                self.rows.clear();
                self.next = None;
                let mut body = json!({"limit":12});
                body[if incoming {
                    "to_position_id"
                } else {
                    "from_position_id"
                }] = json!(self.seat.id);
                if let Some(after) = cursor {
                    body["cursor"] = json!(after);
                }
                (LIST, body)
            }
            Action::Send(kind) => {
                let Some(to) = self.picked.and_then(|i| self.peers.get(i)) else {
                    return;
                };
                let Some((card, _)) = &self.card else { return };
                let Some(body) = requests::request(&self.seat.id, &to.id, card, kind) else {
                    return;
                };
                recipient = Some(to.clone());
                (SEND, body)
            }
            Action::Answer(i, verdict) => {
                if self.confirm.take() != Some((i, verdict)) {
                    return;
                }
                let Some(body) = self
                    .rows
                    .get(i)
                    .and_then(|r| r.answer(&self.seat.id, verdict))
                else {
                    return;
                };
                (ANSWER, body)
            }
        };
        let (session, room, id) = (
            self.session.clone(),
            self.room.clone(),
            self.seat.id.clone(),
        );
        let reply: Reply = default();
        self.pending = Some(reply.clone());
        self.notice = if name == SEND || name == ANSWER {
            "Checking your position…"
        } else {
            "Loading… "
        }
        .into();
        spawn_local(async move {
            let result = perform(&session, &room, &id, name, body, recipient, &reply).await;
            *reply.lock().unwrap() = Progress::Done(result);
        });
    }
}

fn eligible(p: &Position) -> bool {
    p.status != "closed"
        && uuid(&p.id)
        && (p.holder_user_id.as_deref().is_some_and(uuid)
            || p.binding_id.as_deref().is_some_and(uuid))
}

async fn perform(
    session: &Session,
    room: &str,
    id: &str,
    name: &str,
    body: Value,
    recipient: Option<Position>,
    reply: &Reply,
) -> Result<Response, String> {
    // The panel holds the only other handle, so closing the dialog before a write cancels it.
    let valid = || {
        Arc::strong_count(reply) > 1
            && runtime::session_key().as_ref() == Some(session)
            && runtime::granted(name)
            && station_seat(room).is_ok_and(|p| p.id == id)
    };
    if !valid() {
        return Err("Reopen the seat.".into());
    }
    if name != LIST {
        let data = runtime::invoke_action("positions.list", json!({}), None, None)
            .await
            .map_err(|p| p.line())?;
        let mut peers: Vec<Position> =
            serde_json::from_value(data).map_err(|_| "Unreadable positions.")?;
        if !valid()
            || !peers
                .iter()
                .any(|p| p.id == id && eligible(p) && holds(p) && p.matches_station(room))
        {
            return Err("Only the current position holder can send or answer a request.".into());
        }
        if name == "positions.list" {
            peers.retain(|p| p.id != id && eligible(p));
            peers.sort_by(|a, b| a.title.cmp(&b.title).then(a.id.cmp(&b.id)));
            return Ok(Response::Recipients(peers));
        }
        if let Some(to) = recipient
            && !peers.iter().any(|p| {
                p.id == to.id
                    && eligible(p)
                    && p.title == to.title
                    && p.holder_user_id == to.holder_user_id
                    && p.binding_id == to.binding_id
            })
        {
            return Err("Recipient changed. Reopen this card to choose again.".into());
        }
        *reply.lock().unwrap() = Progress::Sending;
    }
    let data = runtime::invoke_action(name, body.clone(), None, None)
        .await
        .map_err(|p| p.line())?;
    if name == LIST {
        let rows: Vec<Request> =
            serde_json::from_value(data["items"].clone()).map_err(|_| "Unreadable requests.")?;
        if !rows
            .iter()
            .all(|r| r.scoped(id, body.get("to_position_id").is_some()))
        {
            return Err("Unexpected position in request list.".into());
        }
        return Ok(Response::Page(
            rows,
            data["next_cursor"]
                .as_str()
                .filter(|s| uuid(s))
                .map(String::from),
        ));
    }
    let row: Request =
        serde_json::from_value(data).map_err(|_| "No receipt. Check Requests before retrying.")?;
    if row.scoped(id, name == ANSWER)
        && (if name == ANSWER {
            body["id"] == row.id && row.verdict.as_deref() == body["verdict"].as_str()
        } else {
            body["kind"] == row.kind
                && body["to_position_id"] == row.to_position_id
                && row.subject_kind == "card"
                && body["subject_id"] == row.subject_id
        })
    {
        Ok(Response::Receipt(format!(
            "{} · {}",
            row.kind,
            row.verdict.as_deref().unwrap_or("Request sent")
        )))
    } else {
        Err("Unexpected receipt. Check Requests before retrying.".into())
    }
}

pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    card: &str,
    title: &str,
) {
    if can_request(room) && uuid(card) {
        show(
            commands,
            theme,
            stack,
            room,
            Some((card.into(), title.into())),
        );
    }
}

pub(super) fn inbox(commands: &mut Commands, theme: &Theme, stack: &mut ModalStack, room: &str) {
    show(commands, theme, stack, room, None);
}

fn show(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    card: Option<(String, String)>,
) {
    if stack.is_open(KEY) {
        return;
    }
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: if card.is_some() {
                "Share work"
            } else {
                "Position requests"
            }
            .into(),
            width: 490.,
        },
    );
    let close = button::spawn_button(
        commands,
        dialog,
        t,
        &ButtonSpec {
            key: "world.handoff.close".into(),
            label: "Back".into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY)
        },
    );
    let seat = match station_seat(room) {
        Ok(p) => p,
        Err(reason) => {
            style::spawn_line(commands, dialog, t, TextRole::Body, reason);
            return;
        }
    };
    let Some(session) = runtime::session_key() else {
        return;
    };
    if card.is_none() && !runtime::granted(LIST) {
        style::spawn_line(
            commands,
            dialog,
            t,
            TextRole::Body,
            "Your role cannot read collaboration requests.",
        );
        return;
    }
    let body = commands
        .spawn((
            ScrollArea,
            Node {
                min_height: px(0.),
                overflow: Overflow::scroll_y(),
                flex_direction: FlexDirection::Column,
                row_gap: px(8.),
                ..default()
            },
        ))
        .id();
    commands.entity(dialog).add_child(body);
    let mut panel = Panel {
        session,
        room: room.into(),
        seat,
        card,
        peers: vec![],
        picked: None,
        page: 0,
        audience: Audience::All,
        open_only: false,
        confirm: None,
        rows: vec![],
        incoming: true,
        next: None,
        pending: None,
        notice: String::new(),
        dirty: true,
    };
    panel.act(if panel.card.is_some() {
        Action::Recipients
    } else {
        Action::List(true, None)
    });
    commands.entity(body).insert(panel);
}

fn control(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    action: Action,
) {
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
    commands
        .entity(button)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.min_height = px(44.);
            node.flex_shrink = 0.;
        });
    commands.entity(button).observe(
        move |_: On<Activate>, mut panels: Query<&mut Panel>, stack: Res<ModalStack>| {
            if stack.top() == Some(KEY)
                && let Ok(mut panel) = panels.get_mut(parent)
            {
                panel.act(action.clone());
            }
        },
    );
}

pub(super) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    mut panels: Query<(Entity, &mut Panel)>,
    seat: Res<crate::model::seating::PlayerSeat>,
    offer: Res<crate::building::scene::SeatOffer>,
    building: Res<super::BuildingData>,
) {
    let t = &theme.tokens;
    for (body, mut p) in &mut panels {
        if !p.current() || !seat.seated() || p.room != offer.room {
            modal::close_modal(&mut commands, &mut stack, KEY);
            continue;
        }
        let progress = p
            .pending
            .as_ref()
            .map(|r| std::mem::take(&mut *r.lock().unwrap()));
        let result = match progress {
            Some(Progress::Done(result)) => Some(result),
            Some(Progress::Sending) => {
                p.notice = "Sending. Closing this window will not stop it.".into();
                p.dirty = true;
                None
            }
            _ => None,
        };
        if let Some(result) = result {
            p.pending = None;
            p.notice.clear();
            p.dirty = true;
            match result {
                Ok(Response::Recipients(peers)) => {
                    p.peers = peers;
                    if p.peers.is_empty() {
                        p.notice = "No other staffed positions.".into();
                    }
                }
                Ok(Response::Page(rows, next)) => {
                    p.rows = rows;
                    p.next = next;
                    if p.rows.is_empty() {
                        p.notice = "No requests.".into();
                    }
                }
                Ok(Response::Receipt(line)) | Err(line) => {
                    p.notice = line;
                    p.rows.clear();
                    p.peers.clear();
                    p.picked = None;
                    p.next = None;
                }
            }
        }
        if !p.dirty {
            continue;
        }
        p.dirty = false;
        commands
            .entity(body)
            .despawn_children()
            .insert(ScrollPosition::default());
        let label =
            |c: &mut Commands, text: &str| style::spawn_line(c, body, t, TextRole::Body, text);
        label(&mut commands, &p.seat.title);
        if !p.notice.is_empty() {
            let line = label(&mut commands, &p.notice);
            commands
                .entity(line)
                .insert(UiKey::new("world.handoff.status"));
        }
        if p.pending.is_some() {
            continue;
        }
        if let Some((_, title)) = &p.card {
            label(&mut commands, title);
            if let Some(recipient) = p.picked.and_then(|i| p.peers.get(i)) {
                label(
                    &mut commands,
                    &format!(
                        "Send to {} · {}",
                        recipient.title,
                        crate::model::messages::short_id(&recipient.id)
                    ),
                );
                label(
                    &mut commands,
                    "A request leaves card ownership and approvals unchanged.",
                );
                for (kind, text) in [
                    ("review", "Request review"),
                    ("co_assignment", "Request joint work"),
                    ("handoff", "Send handoff request"),
                ] {
                    control(&mut commands, body, t, kind, text, Action::Send(kind));
                }
                control(
                    &mut commands,
                    body,
                    t,
                    "change",
                    "Change recipient",
                    Action::Recipients,
                );
            } else {
                if p.peers.is_empty() {
                    continue;
                }
                let mut counters = Vec::new();
                for (filter, key, name) in [
                    (Audience::All, "all", "All"),
                    (Audience::Holders, "people", "With holder"),
                    (Audience::Jobs, "jobs", "With job"),
                ] {
                    let count = p.peers.iter().filter(|peer| filter.accepts(peer)).count();
                    counters.push((filter, key, format!("{name} · {count}")));
                }
                let tabs = commands
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(4.),
                        flex_shrink: 0.,
                        ..style::row_node(t)
                    })
                    .id();
                commands.entity(body).add_child(tabs);
                for (filter, key, title) in counters {
                    let choice = button::spawn_button(
                        &mut commands,
                        tabs,
                        t,
                        &ButtonSpec {
                            key: format!("{KEY}.filter.{key}"),
                            label: title,
                            kind: if p.audience == filter {
                                ButtonKind::Primary
                            } else {
                                ButtonKind::Default
                            },
                        },
                    );
                    commands
                        .entity(choice)
                        .entry::<Node>()
                        .and_modify(|mut n| n.min_height = px(44.));
                    commands.entity(choice).observe(
                        move |_: On<Activate>, mut panels: Query<&mut Panel>| {
                            if let Ok(mut panel) = panels.get_mut(body) {
                                panel.act(Action::Browse(filter, 0));
                            }
                        },
                    );
                }
                let shown = p
                    .peers
                    .iter()
                    .enumerate()
                    .filter(|(_, peer)| p.audience.accepts(peer))
                    .collect::<Vec<_>>();
                const PAGE: usize = 8;
                if shown.is_empty() {
                    label(&mut commands, "No matching positions.");
                }
                if shown.len() > PAGE {
                    label(
                        &mut commands,
                        &format!(
                            "Positions · Page {} of {}",
                            p.page + 1,
                            shown.len().div_ceil(PAGE)
                        ),
                    );
                    if p.page > 0 {
                        control(
                            &mut commands,
                            body,
                            t,
                            "prev-recipients",
                            "Previous positions",
                            Action::Browse(p.audience, p.page - 1),
                        );
                    }
                    if (p.page + 1) * PAGE < shown.len() {
                        control(
                            &mut commands,
                            body,
                            t,
                            "next-recipients",
                            "Next positions",
                            Action::Browse(p.audience, p.page + 1),
                        );
                    }
                }
                for &(i, peer) in shown.iter().skip(p.page * PAGE).take(PAGE) {
                    let kind = match (peer.holder_user_id.is_some(), peer.binding_id.is_some()) {
                        (true, true) => "Holder + job",
                        (true, false) => "Holder",
                        _ => "Job",
                    };
                    control(
                        &mut commands,
                        body,
                        t,
                        &format!("position.{i}"),
                        &format!(
                            "{} · {} · {}",
                            peer.title,
                            kind,
                            crate::model::messages::short_id(&peer.id)
                        ),
                        Action::Pick(i),
                    );
                }
            }
        } else {
            for (incoming, key, title) in [(true, "in", "Received"), (false, "out", "Sent")] {
                control(
                    &mut commands,
                    body,
                    t,
                    key,
                    title,
                    Action::List(incoming, None),
                );
            }
            label(
                &mut commands,
                if p.incoming {
                    "Received · Answering records a reply only."
                } else {
                    "Sent requests"
                },
            );
            if !p.rows.is_empty() {
                let replied = p.rows.iter().filter(|r| r.verdict.is_some()).count();
                label(
                    &mut commands,
                    &format!(
                        "This page · {} waiting · {replied} answered",
                        p.rows.len() - replied
                    ),
                );
                super::activity::visual::bar(
                    &mut commands,
                    body,
                    t,
                    t.accent_secondary,
                    0.,
                    replied as f32 / p.rows.len() as f32,
                );
            }
            if p.rows.iter().any(|r| r.verdict.is_some()) {
                control(
                    &mut commands,
                    body,
                    t,
                    "only-open",
                    if p.open_only {
                        "Show all requests"
                    } else {
                        "Show unanswered only"
                    },
                    Action::ToggleOpen,
                );
            }
            if let Some((i, verdict)) = p.confirm
                && let Some(request) = p.rows.get(i)
            {
                let who =
                    super::input::position_label(&request.from_position_id).unwrap_or_else(|| {
                        crate::model::messages::short_id(&request.from_position_id).into()
                    });
                label(
                    &mut commands,
                    &format!(
                        "Record {verdict} for {} from {who} on {} {}? This reply is final.",
                        request.kind,
                        request.subject_kind,
                        crate::model::messages::short_id(&request.subject_id)
                    ),
                );
                control(
                    &mut commands,
                    body,
                    t,
                    "confirm",
                    "Record reply",
                    Action::Answer(i, verdict),
                );
                control(
                    &mut commands,
                    body,
                    t,
                    "cancel",
                    "Go back",
                    Action::Confirm(None),
                );
                continue;
            }
            for (i, r) in p.rows.iter().enumerate() {
                if p.open_only && r.verdict.is_some() {
                    continue;
                }
                let other = if p.incoming {
                    &r.from_position_id
                } else {
                    &r.to_position_id
                };
                let who = super::input::position_label(other)
                    .unwrap_or_else(|| crate::model::messages::short_id(other).to_owned());
                let detail = label(
                    &mut commands,
                    &format!(
                        "{} · {} · {} {}\n{} · {}",
                        r.kind,
                        who,
                        r.subject_kind,
                        crate::model::messages::short_id(&r.subject_id),
                        r.created_at,
                        r.verdict.as_deref().unwrap_or("Awaiting reply")
                    ),
                );
                commands
                    .entity(detail)
                    .insert(UiKey::new(format!("{KEY}.row.{i}")));
                review::actions(&mut commands, body, t, i, r, other, &building);
                if p.incoming && holds(&p.seat) && runtime::granted(ANSWER) && r.verdict.is_none() {
                    for (verdict, text) in [
                        ("accepted", "Accept request"),
                        ("declined", "Decline request"),
                    ] {
                        control(
                            &mut commands,
                            body,
                            t,
                            &format!("{verdict}.{i}"),
                            text,
                            Action::Confirm(Some((i, verdict))),
                        );
                    }
                }
            }
            if let Some(cursor) = &p.next {
                control(
                    &mut commands,
                    body,
                    t,
                    "next",
                    "Next page",
                    Action::List(p.incoming, Some(cursor.clone())),
                );
            }
        }
    }
}
