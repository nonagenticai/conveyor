//! A reviewed instruction to a particular run on a particular card. A refresh
//! can invalidate the target, but cannot redirect a draft to a different run.
use super::{READ, Scope};
use crate::{
    building::scene::SeatOffer,
    model::{
        messages::short_id,
        seat_queue::{self, Card},
        seating::PlayerSeat,
    },
    platform::runtime,
    ui::render::{
        Theme,
        focus::UiKey,
        style::{self, TextRole},
        widgets::{
            button::{self, ButtonKind, ButtonSpec},
            input::{self, InputSpec},
            modal::{self, ModalSpec, ModalStack},
        },
    },
};
use bevy::{prelude::*, text::EditableText, ui_widgets::Activate};
use serde_json::json;
use std::sync::{Arc, Mutex};
use wasm_bindgen_futures::spawn_local;

const KEY: &str = "world.steer";
pub(super) const WRITE: &str = "runs.nudge";
const SENDING: &str = "Sending your guidance. Closing this window will not stop it.";

#[derive(Clone, Default)]
enum Progress {
    #[default]
    Checking,
    Sending,
    Done(Result<String, String>),
}
type Reply = Arc<Mutex<Progress>>;

#[derive(Component)]
pub(crate) struct Draft {
    scope: Scope,
    card: String,
    run: String,
    field: Entity,
    status: Entity,
    review: Entity,
    send: Entity,
    reviewed: Option<String>,
    pending: Option<Reply>,
    complete: bool,
    requested: Option<bool>,
}
pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    scope: &Scope,
    card: &Card,
) {
    let Some(run) = card.steerable() else { return };
    if !scope.current() || !runtime::granted(WRITE) || stack.is_open(KEY) {
        return;
    }
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: "Guide a live run".into(),
            width: 510.,
        },
    );
    style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Eyebrow,
        format!("{}   /   Run {}", scope.position.title, short_id(run)),
    );
    style::spawn_line(commands, dialog, t, TextRole::Subtitle, &card.card_name);
    style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Body,
        "The executor can use your message at the next step or tool boundary. Work already in progress continues.",
    );
    let (_, field) = input::spawn_input(
        commands,
        dialog,
        t,
        &InputSpec {
            key: format!("{KEY}.message"),
            label: "Your guidance".into(),
            hint: "Up to 2,000 characters".into(),
            multiline: true,
            initial: String::new(),
        },
    );
    let status = style::spawn_line(commands, dialog, t, TextRole::Body, "");
    commands
        .entity(status)
        .insert(UiKey::new(format!("{KEY}.status")));
    let mut button = |key: &str, label: &str, kind| {
        let id = button::spawn_button(
            commands,
            dialog,
            t,
            &ButtonSpec {
                key: format!("{KEY}.{key}"),
                label: label.into(),
                kind,
            },
        );
        commands.entity(id).entry::<Node>().and_modify(|mut n| {
            n.min_height = px(44.);
            n.flex_shrink = 0.;
        });
        id
    };
    let review = button("review", "Review guidance", ButtonKind::Primary);
    let send = button("send", "Send to this run", ButtonKind::Primary);
    let back = button("close", "Back to queue", ButtonKind::Default);
    commands
        .entity(send)
        .entry::<Node>()
        .and_modify(|mut n| n.display = Display::None);
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY)
        },
    );
    for (id, confirm) in [(review, false), (send, true)] {
        commands
            .entity(id)
            .observe(move |_: On<Activate>, mut drafts: Query<&mut Draft>| {
                if let Ok(mut draft) = drafts.get_mut(dialog)
                    && draft.pending.is_none()
                    && !draft.complete
                {
                    draft.requested = Some(confirm);
                }
            });
    }
    commands.entity(dialog).insert(Draft {
        scope: scope.clone(),
        card: card.card_id.clone(),
        run: run.into(),
        field,
        status,
        review,
        send,
        reviewed: None,
        pending: None,
        complete: false,
        requested: None,
    });
}

async fn send(
    scope: Scope,
    card: String,
    run: String,
    message: String,
    reply: &Reply,
) -> Result<String, String> {
    // The draft holds the only other handle, so closing the dialog before the write cancels it.
    let allowed = || Arc::strong_count(reply) > 1 && scope.current() && runtime::granted(WRITE);
    if !allowed() {
        return Err("Reopen the position queue.".into());
    }
    let id = &scope.position.id;
    let rows = runtime::invoke_action(READ, json!({"position_id":id}), None, None)
        .await
        .map_err(|p| p.line())?;
    if !allowed()
        || !seat_queue::read(id, rows)?
            .iter()
            .any(|c| c.card_id == card && c.steerable() == Some(&run))
    {
        return Err("That run is no longer available on this card. Refresh the queue.".into());
    }
    *reply.lock().unwrap() = Progress::Sending;
    let output = runtime::invoke_action(WRITE, json!({"run_id":run,"message":message}), None, None)
        .await
        .map_err(|p| p.line())?;
    seat_queue::receipt(&output, &run, &message)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    mut stack: ResMut<ModalStack>,
    seat: Res<PlayerSeat>,
    offer: Res<SeatOffer>,
    mut drafts: Query<&mut Draft>,
    edits: Query<&EditableText>,
    mut text: Query<&mut Text>,
    mut buttons: Query<&mut Node>,
) {
    let Ok(mut d) = drafts.single_mut() else {
        return;
    };
    if !seat.seated()
        || offer.room != d.scope.room
        || !d.scope.current()
        || !runtime::granted(WRITE)
    {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    if stack.top() != Some(KEY) || d.complete {
        return;
    }
    let (Ok(edit), Ok(mut line)) = (edits.get(d.field), text.get_mut(d.status)) else {
        return;
    };
    let raw = edit.value().to_string();
    let progress = d.pending.as_ref().map(|r| r.lock().unwrap().clone());
    match progress {
        Some(Progress::Done(result)) => {
            d.pending = None;
            d.complete = result.is_ok();
            line.0 = result.unwrap_or_else(|e| e);
            d.reviewed = None;
        }
        Some(Progress::Sending) if line.0 != SENDING => line.0 = SENDING.into(),
        _ => {}
    }
    if d.pending.is_none() && d.reviewed.as_ref().is_some_and(|s| s != raw.trim()) {
        d.reviewed = None;
        line.0 = "Message changed. Review it again before sending.".into();
    }
    if let Some(confirm) = d.requested.take()
        && d.pending.is_none()
        && !d.complete
    {
        match seat_queue::instruction(&raw) {
            Err(e) => line.0 = e.into(),
            Ok(message) if !confirm => {
                d.reviewed = Some(message.to_owned());
                line.0 = format!(
                    "Send to run {} as {}?\n{}",
                    short_id(&d.run),
                    runtime::principal_label().unwrap_or_else(|| "your account".into()),
                    message
                );
            }
            Ok(message) if d.reviewed.as_deref() == Some(message) => {
                let reply: Reply = default();
                d.pending = Some(reply.clone());
                let (scope, card, run, message) = (
                    d.scope.clone(),
                    d.card.clone(),
                    d.run.clone(),
                    message.to_owned(),
                );
                line.0 = "Checking the live run…".into();
                spawn_local(async move {
                    let result = send(scope, card, run, message, &reply).await;
                    *reply.lock().unwrap() = Progress::Done(result);
                });
            }
            _ => {}
        }
    }
    for (id, show) in [
        (d.review, d.reviewed.is_none()),
        (d.send, d.reviewed.is_some()),
    ] {
        let display = if show && d.pending.is_none() && !d.complete {
            Display::Flex
        } else {
            Display::None
        };
        if let Ok(mut node) = buttons.get_mut(id)
            && node.display != display
        {
            node.display = display;
        }
    }
}
