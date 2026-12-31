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
            let recorded = item["created_at"]
                .as_str()
                .map(|s| activity::excerpt(s, 36));
            let http = item["http_status"].as_i64();
            details.push((evidence, error, recorded, http));
        }
    }
    let Ok(calls) = activity::calls(page, &run.id) else {
        message(commands, body, t, "Unreadable tool history.");
        return;
    };
    if let Some(status) = h.call_status
        && calls.iter().any(|c| c.status != status)
    {
        message(
            commands,
            body,
            t,
            "The ledger returned a different status. Refresh the run.",
        );
        return;
    }
    let peak = calls
        .iter()
        .take(5)
        .map(|call| call.latency_ms)
        .max()
        .unwrap_or(0);
    let evidence_count = details.iter().filter(|(doc, ..)| doc.is_some()).count();
    let heading = format!(
        "Calls   /   Page {}   /   {} with evidence",
        h.cursors.len() + 1,
        evidence_count
    );
    let title = style::spawn_line(commands, body, t, TextRole::Eyebrow, heading);
    commands
        .entity(title)
        .insert(UiKey::new("world.activity.page"));
    if details.len() > 1 && peak > 0 {
        style::spawn_line(
            commands,
            body,
            t,
            TextRole::Hint,
            format!("Latency on this page · 0 to {peak} ms"),
        );
    }
    {
        let nav = row(commands, body, t);
        let filter = h
            .call_status
            .map_or_else(|| "Filter".to_owned(), |value| value.replace('_', " "));
        let choose = control(commands, nav, t, "filter", &filter);
        if h.call_status.is_some() {
            commands.entity(choose).insert(ButtonKind::Primary);
        }
        filters(commands, body, choose);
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
    let multiple = details.len() > 1;
    for (i, (c, (evidence, error, recorded, http))) in calls.into_iter().zip(details).enumerate() {
        let tint = visual::status(t, &c.status);
        let card = visual::inset(commands, body, t, tint);
        let label = format!("{} v{}", activity::excerpt(&c.tool, 96), c.toolkit_version);
        let summary = if multiple {
            // The compact call list keeps all outcomes visible and one set of
            // actions expanded. Expanding a call never fetches or submits.
            let button = control(
                commands,
                card,
                t,
                &format!("inspect.{i}"),
                &format!("{}   /   {}", i + 1, activity::excerpt(&label, 32)),
            );
            commands.entity(button).entry::<Node>().and_modify(|mut n| {
                n.justify_content = JustifyContent::FlexStart;
                n.padding = UiRect::axes(px(6.), px(4.));
            });
            Some(button)
        } else {
            None
        };
        let mut line = format!("{} · {} ms", c.status.replace('_', " "), c.latency_ms);
        if let Some(code) = http {
            line.push_str(&format!(" · HTTP {code}"));
        }
        if evidence.is_some() {
            line.push_str(" · Evidence");
        }
        if let Some(error) = error {
            line.push_str(" · ");
            line.push_str(&error);
        }
        let status = style::spawn_line(commands, card, t, TextRole::Label, &line);
        commands.entity(status).insert((
            TextColor(style::color(tint)),
            UiKey::new(format!("{KEY}.outcome.{i}")),
        ));
        if multiple && peak > 0 && c.latency_ms >= 0 {
            visual::bar(
                commands,
                card,
                t,
                tint,
                0.,
                c.latency_ms as f32 / peak as f32,
            );
        }
        let detail = commands
            .spawn((
                CallDetail(i),
                Node {
                    display: if i == 0 { Display::Flex } else { Display::None },
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.),
                    ..default()
                },
            ))
            .id();
        commands.entity(card).add_child(detail);
        if let Some(button) = summary {
            expand(commands, body, button, i);
        }
        let title = style::spawn_line(commands, detail, t, TextRole::Body, label);
        commands.entity(title).insert(TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        });
        if let Some(when) = recorded {
            style::spawn_line(commands, detail, t, TextRole::Hint, when);
        }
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
        let actions = row(commands, detail, t);
        if let Some(document) = evidence {
            let button = control(commands, actions, t, &format!("evidence.{i}"), "Evidence");
            let tool = activity::excerpt(&c.tool, 80);
            let detail = line;
            commands.entity(button).observe(
                move |_: On<Activate>,
                      history: Query<&History>,
                      mut commands: Commands,
                      theme: Res<Theme>,
                      stack: Res<ModalStack>| {
                    let Ok(h) = history.get(body) else { return };
                    if !in_ledger(h, &stack) {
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
                    let status = style::spawn_line(&mut commands, body, t, TextRole::Hint, &detail);
                    commands
                        .entity(status)
                        .insert(TextColor(style::color(tint)));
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

pub(super) fn in_ledger(h: &History, stack: &ModalStack) -> bool {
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

#[derive(Component)]
struct CallDetail(usize);

fn expand(commands: &mut Commands, body: Entity, button: Entity, i: usize) {
    commands.entity(button).observe(
        move |_: On<Activate>,
              history: Query<&History>,
              stack: Res<ModalStack>,
              mut entries: Query<(&CallDetail, &mut Node)>| {
            if !history.get(body).is_ok_and(|h| in_ledger(h, &stack)) {
                return;
            }
            for (detail, mut node) in &mut entries {
                node.display = if detail.0 == i {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        },
    );
}

/// Filters are a server predicate over the entire run. A cursor can only be
/// reused with the predicate which produced it.
fn filters(commands: &mut Commands, body: Entity, button: Entity) {
    commands.entity(button).observe(
        move |_: On<Activate>,
              history: Query<&History>,
              stack: Res<ModalStack>,
              mut commands: Commands,
              theme: Res<Theme>| {
            let Ok(h) = history.get(body) else { return };
            if !in_ledger(h, &stack) {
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
                "Filter this run by outcome",
            );
            for (status, caption) in [
                (None, "All calls"),
                (Some("ok"), "Successful"),
                (Some("pending"), "Pending"),
                (Some("refused"), "Refused"),
                (Some("check_failed"), "Check failed"),
                (Some("precondition_failed"), "Precondition failed"),
                (Some("backend_error"), "Backend error"),
            ] {
                let key = format!("filter.{}", status.unwrap_or("all"));
                let choice = control(&mut commands, body, t, &key, caption);
                if h.call_status == status {
                    commands.entity(choice).insert(ButtonKind::Primary);
                }
                navigate(&mut commands, body, choice, Step::Filter(status));
            }
        },
    );
}

/// The catalogue and tool form replace the ledger body in the same modal.
/// Return to the same run and cursor without implying a new tool call.
pub(super) fn return_to_run(commands: &mut Commands, body: Entity, t: &Tokens) {
    let back = control(commands, body, t, "return", "Back to run");
    commands.entity(back).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              stack: Res<ModalStack>,
              mut forms: ResMut<Forms>,
              mut commands: Commands,
              theme: Res<Theme>| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if stack.top() != Some(KEY) || !h.current() || !runtime::granted("runs.list") {
                return;
            }
            forms.0.remove(FORM);
            h.draft = None;
            h.catalog = default();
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

enum Step {
    Filter(Option<&'static str>),
    Older(String),
    Newer,
    Reload,
}

fn navigate(commands: &mut Commands, body: Entity, button: Entity, step: Step) {
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              theme: Res<Theme>,
              stack: Res<ModalStack>| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if !in_ledger(&h, &stack) {
                return;
            }
            match &step {
                Step::Filter(status) => {
                    h.call_status = *status;
                    h.cursors.clear();
                }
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
