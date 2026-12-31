//! Open an existing card discussion before offering to create a new one.
//! Viewing a card never performs a write.
use super::{
    ButtonKind, ButtonSpec, ModalSpec, ModalStack, Scope, TextRole, Theme, UiKey, button, modal,
    style,
};
use crate::{
    building::scene::SeatOffer,
    model::{messages, observations::uuid, seating::PlayerSeat},
    platform::runtime,
};
use bevy::{prelude::*, ui_widgets::Activate};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use wasm_bindgen_futures::spawn_local;

const KEY: &str = "world.discussion";
const LIST: &str = "messages.list";
const NEW: &str = "messages.open_thread";
type Reply = Arc<Mutex<Option<Result<Value, String>>>>;

#[derive(Component)]
pub(crate) struct Topics {
    scope: Scope,
    card: String,
    title: String,
    pending: Option<Reply>,
    creating: bool,
    status: Entity,
    choices: Entity,
    selected: Option<String>,
}
impl Topics {
    fn fetch(&mut self, create: bool) {
        if self.pending.is_some() {
            return;
        }
        let reply: Reply = default();
        self.pending = Some(reply.clone());
        self.creating = create;
        let scope = self.scope.clone();
        let card = self.card.clone();
        spawn_local(async move {
            let action = if create { NEW } else { LIST };
            let mut input = messages::open_thread_input(&card, &scope.position.id);
            if !create {
                input["status"] = json!("open");
                input["limit"] = json!(50);
            }
            let result = if scope.current() && runtime::granted(action) && runtime::granted(LIST) {
                runtime::invoke_action(action, input, None, None)
                    .await
                    .map_err(|p| p.line())
            } else {
                Err("Your session or permissions changed.".into())
            };
            *reply.lock().unwrap() = Some(result);
        });
    }
}
pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    scope: &Scope,
    card: &super::Card,
) {
    if stack.is_open(KEY) || !runtime::granted(LIST) {
        return;
    }
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: "Card discussions".into(),
            width: 490.,
        },
    );
    style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Eyebrow,
        &scope.position.title,
    );
    style::spawn_line(commands, dialog, t, TextRole::Subtitle, &card.card_name);
    let status = style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Body,
        "Checking open threads…",
    );
    commands
        .entity(status)
        .insert(UiKey::new(format!("{KEY}.status")));
    let choices = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6.),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(choices);
    let back = button::spawn_button(
        commands,
        dialog,
        t,
        &ButtonSpec {
            key: format!("{KEY}.close"),
            label: "Back to queue".into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY)
        },
    );
    let mut panel = Topics {
        scope: scope.clone(),
        card: card.card_id.clone(),
        title: card.card_name.clone(),
        pending: None,
        creating: false,
        status,
        choices,
        selected: None,
    };
    panel.fetch(false);
    commands.entity(dialog).insert(panel);
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    seat: Res<PlayerSeat>,
    offer: Res<SeatOffer>,
    mut panels: Query<&mut Topics>,
    mut lines: Query<&mut Text>,
) {
    let Ok(mut panel) = panels.single_mut() else {
        return;
    };
    if !seat.seated()
        || offer.room != panel.scope.room
        || !panel.scope.current()
        || !runtime::granted(LIST)
    {
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    if stack.top() != Some(KEY) {
        return;
    }
    let Ok(mut status) = lines.get_mut(panel.status) else {
        return;
    };
    let result = panel
        .pending
        .as_ref()
        .and_then(|r| r.lock().unwrap().take());
    if let Some(result) = result {
        panel.pending = None;
        commands.entity(panel.choices).despawn_children();
        let created = panel.creating;
        let rows = result.and_then(|data| {
            messages::threads(&if created {
                json!({"threads":[data]})
            } else {
                data
            })
        });
        let rows = match rows {
            Ok(rows) => rows,
            Err(e) => {
                status.0 = e;
                return;
            }
        };
        if rows.iter().any(|r| {
            r.subject_kind != "card"
                || r.subject_id != panel.card
                || r.position_id != panel.scope.position.id
                || r.status != "open"
                || !uuid(&r.id)
        }) {
            status.0 = "A discussion does not match this card and position.".into();
            return;
        }
        if created {
            panel.selected = rows.first().map(|r| r.id.clone());
        } else {
            status.0 = if rows.is_empty() {
                "No open discussion for this seat and card."
            } else {
                "Choose an open discussion for this position."
            }
            .into();
            let mut choice = |key: String, label: String, id: Option<String>| {
                let b = button::spawn_button(
                    &mut commands,
                    panel.choices,
                    &theme.tokens,
                    &ButtonSpec {
                        key: format!("{KEY}.{key}"),
                        label,
                        kind: ButtonKind::Primary,
                    },
                );
                commands
                    .entity(b)
                    .entry::<Node>()
                    .and_modify(|mut n| n.min_height = px(44.));
                commands.entity(b).observe(
                    move |_: On<Activate>,
                          mut panels: Query<&mut Topics>,
                          stack: Res<ModalStack>| {
                        if stack.top() == Some(KEY)
                            && let Ok(mut p) = panels.single_mut()
                            && p.pending.is_none()
                            && p.selected.is_none()
                        {
                            if let Some(id) = &id {
                                p.selected = Some(id.clone());
                            } else if runtime::granted(NEW) {
                                p.fetch(true);
                            }
                        }
                    },
                );
            };
            for (i, row) in rows.iter().enumerate() {
                choice(
                    i.to_string(),
                    format!("Open thread {}", messages::short_id(&row.id)),
                    Some(row.id.clone()),
                );
            }
            if rows.is_empty() && runtime::granted(NEW) && runtime::granted("messages.post") {
                choice("new".into(), "Create card discussion".into(), None);
            }
        }
    }
    if panel.creating && panel.pending.is_some() {
        status.0 = "Creating discussion…".into();
    }
    if let Some(id) = panel.selected.take() {
        modal::close_modal(&mut commands, &mut stack, KEY);
        super::super::seat_collab::show(
            &mut commands,
            &theme,
            &mut stack,
            &panel.scope.room,
            &panel.scope.position.title,
            Some((id, panel.title.clone())),
        );
    }
}
