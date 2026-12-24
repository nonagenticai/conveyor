//! Follow server-issued cursors within one run. Keep only the evidence needed
//! for inspection. Never carry the ledger's input into a new call.
use super::*;

pub(super) fn page(
    commands: &mut Commands,
    body: Entity,
    t: &Tokens,
    h: &History,
    mut page: Value,
) {
    let run = &h.runs[h.index];
    let next = page["next_cursor"]
        .as_str()
        .filter(|s| !s.is_empty() && !h.cursors.iter().any(|c| c == s))
        .map(str::to_owned);
    // Align details with the same run filter as activity::calls, including
    // when an unrelated ledger row precedes the first matching call.
    let mut details = Vec::new();
    if let Some(items) = page.get_mut("items").and_then(Value::as_array_mut) {
        for item in items.iter_mut().filter(|v| v["run_id"] == run.id).take(5) {
            let evidence = item
                .get_mut("evidence")
                .map(Value::take)
                .filter(|v| !v.is_null());
            let error = item["error_class"]
                .as_str()
                .map(|s| activity::excerpt(s, 48));
            details.push((evidence, error));
        }
    }
    let Ok(calls) = activity::calls(page, &run.id) else {
        message(commands, body, t, "Unreadable tool history.");
        return;
    };
    let heading = format!("Tool calls   /   Page {}", h.cursors.len() + 1);
    style::spawn_line(commands, body, t, TextRole::Eyebrow, heading);
    if !h.cursors.is_empty() || next.is_some() {
        let nav = row(commands, body, t);
        if !h.cursors.is_empty() {
            let newer = control(commands, nav, t, "newerCalls", "Newer calls");
            navigate(commands, body, newer, Step::Newer);
        }
        if let Some(cursor) = next {
            let older = control(commands, nav, t, "olderCalls", "Older calls");
            navigate(commands, body, older, Step::Older(cursor));
        }
    }
    if calls.is_empty() {
        message(commands, body, t, "No matching tool calls on this page.");
    }
    for (i, (c, (evidence, error))) in calls.into_iter().zip(details).enumerate() {
        let tint = match c.status.as_str() {
            "ok" => t.accent_secondary,
            "pending" => t.sunset,
            _ => t.danger,
        };
        let card = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(Val::Px(9.), Val::Px(6.)),
                    row_gap: Val::Px(4.),
                    border: UiRect::left(Val::Px(3.)),
                    border_radius: BorderRadius::all(Val::Px(5.)),
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(style::color(t.field)),
                BorderColor::all(style::color(tint)),
            ))
            .id();
        commands.entity(body).add_child(card);
        let title = style::spawn_line(
            commands,
            card,
            t,
            TextRole::Body,
            format!("{} v{}", activity::excerpt(&c.tool, 96), c.toolkit_version),
        );
        commands.entity(title).insert(TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        });
        let mut line = format!("{} · {} ms", c.status.replace('_', " "), c.latency_ms);
        if let Some(error) = error {
            line.push_str(" · ");
            line.push_str(&error);
        }
        let status = style::spawn_line(commands, card, t, TextRole::Label, line);
        commands.entity(status).insert((
            TextColor(style::color(tint)),
            UiKey::new(format!("{KEY}.outcome.{i}")),
        ));
        let can_prepare = c.can_prepare(run) && runtime::granted("tools.call");
        let question = c
            .question(run)
            .filter(|_| runtime::granted("messages.post"));
        let reference = c.reference(run).filter(|link| {
            runtime::granted("documents.compose") && crate::model::observations::linkable(link)
        });
        if !can_prepare && evidence.is_none() && question.is_none() && reference.is_none() {
            continue;
        }
        let actions = row(commands, card, t);
        if let Some(document) = evidence {
            let button = control(commands, actions, t, &format!("evidence.{i}"), "Evidence");
            let tool = activity::excerpt(&c.tool, 80);
            commands.entity(button).observe(
                move |_: On<Activate>,
                      history: Query<&History>,
                      mut commands: Commands,
                      theme: Res<Theme>| {
                    let Ok(h) = history.get(body) else { return };
                    if !h.current()
                        || h.request != "tool_calls.list"
                        || !runtime::granted("tool_calls.list")
                        || !runtime::granted("runs.list")
                    {
                        return;
                    }
                    let t = &theme.tokens;
                    commands.entity(body).despawn_children();
                    let back = control(&mut commands, body, t, "ledger", "Back to calls");
                    navigate(&mut commands, body, back, Step::Reload);
                    style::spawn_line(
                        &mut commands,
                        body,
                        t,
                        TextRole::Subtitle,
                        format!("Evidence · {tool}"),
                    );
                    result::inspect(&mut commands, body, t, document.clone());
                },
            );
        }
        if let Some(draft) = question {
            let ask = control(commands, actions, t, &format!("ask.{i}"), "Ask about call");
            question_action(commands, body, ask, draft.clone(), None);
            let other = control(
                commands,
                actions,
                t,
                &format!("consult.{i}"),
                "Ask a colleague",
            );
            commands.entity(other).observe(
                move |_: On<Activate>, history: Query<&History>, mut commands: Commands,
                theme: Res<Theme>, stack: Res<ModalStack>, building: Res<super::super::BuildingData>| {
                    let Ok(h) = history.get(body) else { return };
                    if !can_ask(h, &stack) { return; }
                    let t = &theme.tokens;
                    commands.entity(body).despawn_children();
                    let back = control(&mut commands, body, t, "ledger", "Back to calls");
                    navigate(&mut commands, body, back, Step::Reload);
                    style::spawn_line(&mut commands, body, t, TextRole::Subtitle, "Second opinion");
                    message(&mut commands, body, t, "Choose a seat to review your question. The draft includes the tool, run and call IDs. It omits inputs and results.");
                    let mut count = 0;
                    for room in &building.0.rooms {
                        if room.id == h.room { continue; }
                        let Ok(seat) = station_seat(&room.id) else { continue };
                        let floor = &building.0.levels[room.level as usize].code;
                        let label = format!("{floor} · {} · {}", room.agent, activity::excerpt(&seat.title, 32));
                        let button = control(&mut commands, body, t, &format!("recipient.{}", room.id), &label);
                        question_action(&mut commands, body, button, draft.clone(), Some((room.id.clone(), seat.id)));
                        count += 1;
                    }
                    if count == 0 {
                        message(&mut commands, body, t, "No other desks have a position on record.");
                    }
                },
            );
        }
        if let Some(call) = reference {
            let note = control(
                commands,
                actions,
                t,
                &format!("observe.{i}"),
                "Record observation",
            );
            let source = super::super::notebook::Source {
                call,
                job: h.job.clone(),
            };
            commands.entity(note).observe(
                move |_: On<Activate>,
                      history: Query<&History>,
                      mut commands: Commands,
                      theme: Res<Theme>,
                      mut stack: ResMut<ModalStack>,
                      mut forms: ResMut<Forms>,
                      building: Res<super::super::BuildingData>| {
                    let Ok(h) = history.get(body) else {
                        return;
                    };
                    if !in_ledger(h, &stack)
                        || !runtime::granted("documents.compose")
                        || h.job != source.job
                        || h.runs[h.index].id != source.call.run_id
                    {
                        return;
                    }
                    if let Some(room) = building.0.rooms.iter().find(|r| r.id == h.room) {
                        let floor = &building.0.levels[room.level as usize].code;
                        super::super::notebook::open(
                            &mut commands,
                            &theme,
                            &mut stack,
                            &mut forms,
                            &h.room,
                            &format!("{floor} · {}", room.label),
                            Some(source.clone()),
                            super::super::notebook::Seed::None,
                        );
                    }
                },
            );
        }
        if can_prepare {
            prepare_action(commands, body, actions, t, i, c);
        }
    }
}

fn in_ledger(h: &History, stack: &ModalStack) -> bool {
    stack.top() == Some(KEY)
        && h.current()
        && h.request == "tool_calls.list"
        && runtime::granted("runs.list")
        && runtime::granted("tool_calls.list")
}

fn can_ask(h: &History, stack: &ModalStack) -> bool {
    in_ledger(h, stack) && runtime::granted("messages.post")
}

fn question_action(
    commands: &mut Commands,
    body: Entity,
    button: Entity,
    draft: String,
    recipient: Option<(String, String)>,
) {
    commands.entity(button).observe(
        move |_: On<Activate>,
              history: Query<&History>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              mut forms: ResMut<Forms>,
              building: Res<super::super::BuildingData>| {
            let Ok(h) = history.get(body) else { return };
            if !can_ask(h, &stack) {
                return;
            }
            let target = match &recipient {
                Some((room, id)) if station_seat(room).is_ok_and(|seat| seat.id == *id) => room,
                Some(_) => return,
                None => &h.room,
            };
            if let Some(room) = building.0.rooms.iter().find(|room| room.id == *target) {
                super::super::input::open_thread(
                    &mut commands,
                    &theme,
                    &mut stack,
                    &mut forms,
                    &room.id,
                    &room.agent,
                    Some(draft.clone()),
                );
            }
        },
    );
}

enum Step {
    Older(String),
    Newer,
    Reload,
}

fn navigate(commands: &mut Commands, body: Entity, button: Entity, step: Step) {
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              theme: Res<Theme>| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if !h.current()
                || h.request != "tool_calls.list"
                || !runtime::granted("tool_calls.list")
                || !runtime::granted("runs.list")
            {
                return;
            }
            match &step {
                Step::Older(cursor) => h.cursors.push(cursor.clone()),
                Step::Newer => {
                    h.cursors.pop();
                }
                Step::Reload => {}
            }
            commands.entity(body).despawn_children();
            message(
                &mut commands,
                body,
                &theme.tokens,
                "Loading tool history...",
            );
            h.load_calls();
        },
    );
}
