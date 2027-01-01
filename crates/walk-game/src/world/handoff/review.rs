//! Inspect the actual work without losing the request list. The request
//! owns the response entity, so pagination discards its in-flight preview.
use super::{KEY, LIST, Panel, Session};
use crate::{
    destinations::plugin::PendingStationDestination,
    model::{board_flow, navigation::ClickWalk, requests::Request, seating::PlayerSeat},
    platform::runtime,
    ui::{
        render::{
            Theme,
            focus::UiKey,
            style::{self, TextRole},
            widgets::{
                button::{self, ButtonKind, ButtonSpec},
                modal::{self, ModalStack},
            },
        },
        tokens::Tokens,
    },
    world::{BuildingData, Selection, WorldPrompt, activity::visual, input::station_seat},
};
use bevy::{prelude::*, ui_widgets::Activate};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use wasm_bindgen_futures::spawn_local;

#[derive(Component)]
pub(crate) struct Preview {
    card: String,
    session: Session,
    reply: Arc<Mutex<Option<Result<Value, String>>>>,
}

#[derive(Resource, Default)]
pub(crate) struct Departure(Option<(Session, String, String)>);

fn control(commands: &mut Commands, parent: Entity, t: &Tokens, key: &str, label: &str) -> Entity {
    let b = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key: format!("{KEY}.{key}"),
            label: label.into(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(b).entry::<Node>().and_modify(|mut n| {
        n.min_height = px(44.);
        n.flex_grow = 1.;
    });
    b
}

#[allow(clippy::too_many_arguments)]
pub(super) fn actions(
    commands: &mut Commands,
    body: Entity,
    t: &Tokens,
    i: usize,
    r: &Request,
    other: &str,
    building: &BuildingData,
) {
    let target = super::super::input::position_room(other, building);
    let card = r.subject_kind == "card";
    if !card && target.is_none() {
        return;
    }
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(5.),
            flex_shrink: 0.,
            ..style::row_node(t)
        })
        .id();
    commands.entity(body).add_child(row);
    if card {
        let id = r.subject_id.clone();
        let preview = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4.),
                flex_shrink: 0.,
                ..default()
            })
            .id();
        commands.entity(body).add_child(preview);
        let inspect = control(commands, row, t, &format!("preview.{i}"), "Preview");
        commands.entity(inspect).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  theme: Res<Theme>,
                  stack: Res<ModalStack>,
                  panels: Query<&Panel>| {
                let Ok(panel) = panels.get(body) else { return };
                if stack.top() != Some(KEY) || !panel.current() || panel.pending.is_some() {
                    return;
                }
                let session = panel.session.clone();
                let card = id.clone();
                let state = Preview {
                    card: card.clone(),
                    session: session.clone(),
                    reply: default(),
                };
                let reply = state.reply.clone();
                commands.entity(preview).despawn_children().insert(state);
                style::spawn_line(
                    &mut commands,
                    preview,
                    &theme.tokens,
                    TextRole::Hint,
                    "Reading card…",
                );
                spawn_local(async move {
                    if runtime::session_key() != Some(session) || !runtime::granted(LIST) {
                        return;
                    }
                    let result = runtime::get_json(&format!("/api/cards/{card}"))
                        .await
                        .map_err(|p| p.line());
                    *reply.lock().unwrap() = Some(result);
                });
            },
        );
        let open = control(commands, row, t, &format!("open.{i}"), "Open card");
        let path = format!("/card/{}", r.subject_id);
        commands.entity(open).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut pending: ResMut<PendingStationDestination>,
                  panels: Query<&Panel>| {
                if stack.top() == Some(KEY)
                    && panels
                        .get(body)
                        .is_ok_and(|p| p.current() && p.pending.is_none())
                {
                    modal::close_modal(&mut commands, &mut stack, KEY);
                    pending.0 = Some(path.clone());
                }
            },
        );
    }
    if let Some(room) = target {
        let id = other.to_owned();
        let visit = control(commands, row, t, &format!("visit.{i}"), "Visit desk");
        commands.entity(visit).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  panels: Query<&Panel>,
                  mut seat: ResMut<PlayerSeat>,
                  mut trip: ResMut<Departure>,
                  building: Res<BuildingData>| {
                let Ok(panel) = panels.get(body) else { return };
                if stack.top() == Some(KEY)
                    && panel.pending.is_none()
                    && panel.current()
                    && building.0.rooms.iter().any(|r| r.id == room)
                    && station_seat(&room).is_ok_and(|p| p.id == id)
                    && seat.release()
                {
                    if room.starts_with("position:") {
                        crate::destinations::population::focus_station(&room);
                    }
                    trip.0 = Some((panel.session.clone(), room.clone(), id.clone()));
                    modal::close_modal(&mut commands, &mut stack, KEY);
                }
            },
        );
    }
}

// Walking input explicitly cancels paths while the chair animates.
// Defer the route until the player has finished standing up.
#[allow(clippy::too_many_arguments)]
pub(crate) fn depart(
    mut trip: ResMut<Departure>,
    seat: Res<PlayerSeat>,
    mut walk: ResMut<ClickWalk>,
    building: Res<BuildingData>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
    keys: Res<ButtonInput<KeyCode>>,
    stack: Res<ModalStack>,
) {
    let Some((session, room, id)) = &trip.0 else {
        return;
    };
    if runtime::session_key().as_ref() != Some(session)
        || !station_seat(room).is_ok_and(|p| p.id == *id)
        || keys.any_pressed([
            KeyCode::Escape,
            KeyCode::KeyW,
            KeyCode::KeyS,
            KeyCode::KeyA,
            KeyCode::KeyD,
        ])
        || stack.top().is_some()
        || crate::destinations::state::is_open()
    {
        trip.0 = None;
        return;
    }
    if !seat.walks() {
        return;
    }
    if let Some(station) = building.0.rooms.iter().find(|r| r.id == *room)
        && let Some(floor) = building.0.level(station.level)
    {
        prompt.clear_dialogue();
        selection.room = None;
        walk.guide(station.level, room, &station.agent, &floor.code);
    }
    trip.0 = None;
}

pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    stack: Res<ModalStack>,
    previews: Query<(Entity, &Preview)>,
) {
    if stack.top() != Some(KEY) {
        return;
    }
    let t = &theme.tokens;
    for (entity, p) in &previews {
        if runtime::session_key().as_ref() != Some(&p.session) || !runtime::granted(LIST) {
            continue;
        }
        let Some(result) = p.reply.lock().unwrap().take() else {
            continue;
        };
        commands
            .entity(entity)
            .despawn_children()
            .remove::<Preview>();
        let value = match result {
            Ok(data) if data["card"]["id"] == p.card => data,
            other => {
                style::spawn_line(
                    &mut commands,
                    entity,
                    t,
                    TextRole::Body,
                    other.err().unwrap_or_else(|| "Card unavailable.".into()),
                );
                continue;
            }
        };
        let card = &value["card"];
        let summary = board_flow::checklist(&value);
        let tint = if summary.blocker.is_some() {
            t.danger
        } else {
            t.accent_secondary
        };
        let panel = visual::inset(&mut commands, entity, t, tint);
        let title = style::spawn_line(
            &mut commands,
            panel,
            t,
            TextRole::Subtitle,
            card["name"].as_str().unwrap_or("Untitled card"),
        );
        commands
            .entity(title)
            .insert(UiKey::new(format!("{KEY}.card.{}", p.card)));
        if let Some(description) = card["description"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
        {
            let mut short = description.chars().take(240).collect::<String>();
            if short.len() < description.len() {
                short.push('…');
            }
            style::spawn_line(&mut commands, panel, t, TextRole::Body, short);
        }
        if let Some((done, total)) = summary.progress {
            style::spawn_line(
                &mut commands,
                panel,
                t,
                TextRole::Label,
                format!("{done} of {total} tasks complete"),
            );
            visual::bar(
                &mut commands,
                panel,
                t,
                tint,
                0.,
                done as f32 / total as f32,
            );
        }
        if let Some(reason) = summary.blocker {
            let text = if reason.is_empty() {
                "Blocked task".to_string()
            } else {
                format!("Blocked · {reason}")
            };
            style::spawn_line(&mut commands, panel, t, TextRole::Body, text);
        }
        if let Some(last) = value["comments"].as_array().and_then(|a| a.last())
            && let Some(message) = last["body"].as_str()
        {
            let by = last["author_name"].as_str().unwrap_or("Latest comment");
            style::spawn_line(
                &mut commands,
                panel,
                t,
                TextRole::Hint,
                format!("{by} · {}", message.chars().take(160).collect::<String>()),
            );
        }
    }
}
