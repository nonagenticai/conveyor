//! Comparison starts from the same job-filtered run snapshot as the ledger.
//! A tool comparison is an explicit read with a fresh slot per pair.
use super::*;
use activity::CallSample;

type Samples = Result<[CallSample; 2], String>;

pub(super) struct Pending {
    target: Entity,
    reply: Arc<Mutex<Option<Samples>>>,
}

fn distinct(h: &History, i: usize) -> bool {
    h.runs.get(i).is_some_and(|r| r.id != h.runs[h.index].id)
}

pub(super) fn launcher(
    commands: &mut Commands,
    body: Entity,
    nav: Entity,
    t: &Tokens,
    h: &History,
) {
    // Prefer the preceding run in time, then the next newer run for the oldest entry.
    if let Some(i) = (h.index + 1..h.runs.len())
        .chain((0..h.index).rev())
        .find(|&i| distinct(h, i))
    {
        choice(commands, body, nav, t, "compare", "Compare", i);
    }
}

fn choice(
    commands: &mut Commands,
    body: Entity,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    index: usize,
) {
    let b = control(commands, parent, t, key, label);
    commands.entity(b).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              stack: Res<ModalStack>,
              theme: Res<Theme>,
              mut commands: Commands| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if stack.top() != Some(KEY)
                || !h.current()
                || !runtime::granted("runs.list")
                || !distinct(&h, index)
            {
                return;
            }
            h.comparison = None;
            commands.entity(body).despawn_children();
            render(&mut commands, body, &theme.tokens, &h, index);
        },
    );
}

/// Compare only two finished intervals, never estimate a running duration
/// from the browser clock. Browser timestamps have millisecond resolution.
fn duration(run: &Run) -> Option<f64> {
    let start = js_sys::Date::parse(run.started_at.as_deref()?);
    let elapsed = js_sys::Date::parse(run.finished_at.as_deref()?) - start;
    (elapsed.is_finite() && elapsed >= 0.).then_some(elapsed)
}

fn elapsed(ms: f64) -> String {
    if ms < 1000. {
        format!("{ms:.0} ms")
    } else {
        format!("{:.3} s", ms / 1000.)
    }
}

fn column(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    run: &Run,
    index: usize,
    side: &str,
    peak: f64,
) {
    let tone = visual::status(t, &run.status);
    let col = visual::inset(commands, parent, t, tone);
    // Allow two equal columns at phone width, stacking at high UI zoom.
    commands.entity(col).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_basis = px(125.);
        n.flex_grow = 1.;
        n.flex_shrink = 1.;
        n.min_width = px(0.);
    });
    let head = style::spawn_line(
        commands,
        col,
        t,
        TextRole::Eyebrow,
        format!("{side}  /  #{}", index + 1),
    );
    commands.entity(head).insert(TextColor(style::color(tone)));
    let duration = duration(run);
    let summary = format!(
        "{}\n{}\nAttempt {}\n{}\n{}",
        activity::excerpt(&run.id, 12),
        run.status.replace('_', " "),
        run.attempt,
        run.executor_kind.as_deref().unwrap_or("Executor unknown"),
        duration
            .map(elapsed)
            .unwrap_or_else(|| "No duration".into())
    );
    let line = style::spawn_line(commands, col, t, TextRole::Body, summary);
    commands.entity(line).insert((
        UiKey::new(format!("{KEY}.compare.{}", side.to_ascii_lowercase())),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    if peak > 0.
        && let Some(ms) = duration
    {
        visual::bar(commands, col, t, tone, 0., (ms / peak) as f32);
    }
    let timestamp = style::spawn_line(
        commands,
        col,
        t,
        TextRole::Hint,
        format!("Created\n{}", run.created_at),
    );
    commands.entity(timestamp).insert(TextLayout {
        linebreak: LineBreak::WordOrCharacter,
        ..default()
    });
    if let Some(error) = &run.error_class {
        let line = style::spawn_line(
            commands,
            col,
            t,
            TextRole::Hint,
            activity::excerpt(error, 48),
        );
        commands.entity(line).insert((
            TextColor(style::color(t.danger)),
            TextLayout {
                linebreak: LineBreak::WordOrCharacter,
                ..default()
            },
        ));
    }
}

fn render(commands: &mut Commands, body: Entity, t: &Tokens, h: &History, other: usize) {
    ledger::return_to_run(commands, body, t);
    let selected = &h.runs[h.index];
    let reference = &h.runs[other];
    let pair = row(commands, body, t);
    commands
        .entity(pair)
        .entry::<Node>()
        .and_modify(|mut n| n.align_items = AlignItems::Stretch);
    let times = duration(selected).zip(duration(reference));
    let peak = times.map_or(0., |(a, b)| a.max(b));
    column(commands, pair, t, selected, h.index, "Selected", peak);
    column(commands, pair, t, reference, other, "Reference", peak);
    let mut changes = vec![if selected.status == reference.status {
        "Same status".to_owned()
    } else {
        format!(
            "Status differs · {} vs {}",
            selected.status.replace('_', " "),
            reference.status.replace('_', " ")
        )
    }];
    let delta = selected.attempt.saturating_sub(reference.attempt);
    if delta != 0 {
        changes.push(format!("Attempt number {delta:+}"));
    }
    if let Some((a, b)) = times {
        changes.push(if a == b {
            "Same duration".into()
        } else {
            format!(
                "Selected run was {} {}",
                elapsed((a - b).abs()),
                if a > b { "longer" } else { "shorter" }
            )
        });
    }
    message(commands, body, t, &changes.join("\n"));
    let nav = row(commands, body, t);
    if let Some(i) = (0..other).rev().find(|&i| distinct(h, i)) {
        choice(
            commands,
            body,
            nav,
            t,
            "compare.newer",
            "Newer reference",
            i,
        );
    }
    if let Some(i) = (other + 1..h.runs.len()).find(|&i| distinct(h, i)) {
        choice(
            commands,
            body,
            nav,
            t,
            "compare.older",
            "Older reference",
            i,
        );
    }
    let inspect = control(commands, nav, t, "compare.inspect", "View reference");
    select_run(commands, body, inspect, other);
    if runtime::granted("tool_calls.list") {
        let target = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6.),
                ..default()
            })
            .id();
        commands.entity(body).add_child(target);
        let b = control(commands, target, t, "compare.calls", "Compare tool calls");
        commands.entity(b).observe(
            move |_: On<Activate>,
                  mut history: Query<&mut History>,
                  mut commands: Commands,
                  stack: Res<ModalStack>,
                  theme: Res<Theme>| {
                let Ok(mut h) = history.get_mut(body) else {
                    return;
                };
                if !ledger::in_ledger(&h, &stack) || !distinct(&h, other) || h.comparison.is_some()
                {
                    return;
                }
                commands.entity(target).despawn_children();
                style::spawn_line(
                    &mut commands,
                    target,
                    &theme.tokens,
                    TextRole::Hint,
                    "Reading calls for both runs…",
                );
                request(&mut h, other, target);
            },
        );
    }
}

fn request(h: &mut History, other: usize, target: Entity) {
    let reply: Arc<Mutex<Option<Samples>>> = default();
    h.ledger_visible = true;
    h.comparison = Some(Pending {
        target,
        reply: reply.clone(),
    });
    let ids = [h.runs[h.index].id.clone(), h.runs[other].id.clone()];
    let (session, room, job) = (h.session.clone(), h.room.clone(), h.job.clone());
    spawn_local(async move {
        let samples = async {
            let mut rows = [CallSample::default(), CallSample::default()];
            for (id, row) in ids.iter().zip(&mut rows) {
                if Arc::strong_count(&reply) == 1
                    || runtime::session_key().as_ref() != Some(&session)
                    || !runtime::granted("runs.list")
                    || !runtime::granted("tool_calls.list")
                    || !station_seat(&room).is_ok_and(|s| s.binding_id.as_ref() == Some(&job))
                {
                    return Err("The job or permissions changed.".into());
                }
                let input = json!({"run_id":id,"page":{"limit":CallSample::LIMIT}});
                let page = runtime::invoke_action("tool_calls.list", input, None, None)
                    .await
                    .map_err(|p| p.line())?;
                *row =
                    CallSample::read(page, id).map_err(|_| "Unreadable call data.".to_owned())?;
            }
            Ok(rows)
        }
        .await;
        *reply.lock().unwrap() = Some(samples);
    });
}

pub(super) fn sync(commands: &mut Commands, t: &Tokens, h: &mut History) {
    let Some(pending) = &h.comparison else { return };
    let target = pending.target;
    let result = pending.reply.lock().unwrap().take();
    let Some(result) = result else { return };
    h.comparison = None;
    commands.entity(target).despawn_children();
    let [a, b] = match result {
        Ok(samples) => samples,
        Err(reason) => {
            style::spawn_line(commands, target, t, TextRole::Body, reason);
            return;
        }
    };
    let heading = if a.more || b.more {
        format!(
            "Up to {} recent calls per run · Earlier calls omitted",
            CallSample::LIMIT
        )
    } else {
        "Recorded tool calls".into()
    };
    style::spawn_line(commands, target, t, TextRole::Eyebrow, heading);
    let sides = row(commands, target, t);
    for (name, sample) in [("Selected", &a), ("Reference", &b)] {
        let item = style::spawn_line(
            commands,
            sides,
            t,
            TextRole::Body,
            format!(
                "{name}\n{} calls\n{} OK\n{} pending\n{} other\n{}",
                sample.count,
                sample.succeeded,
                sample.pending,
                sample.count - sample.succeeded - sample.pending,
                sample
                    .average_ms()
                    .map(|ms| format!("{} mean", elapsed(ms)))
                    .unwrap_or_else(|| "No timing".into())
            ),
        );
        commands.entity(item).insert((
            UiKey::new(format!("{KEY}.compare.calls.{}", name.to_ascii_lowercase())),
            Node {
                flex_basis: px(125.),
                flex_grow: 1.,
                width: Val::Auto,
                ..default()
            },
        ));
    }
    style::spawn_line(
        commands,
        target,
        t,
        TextRole::Hint,
        "Mean latency excludes pending calls. Counts show selected / reference.",
    );
    let names = a
        .uses
        .keys()
        .chain(b.uses.keys())
        .collect::<std::collections::BTreeSet<_>>();
    let peak = a
        .uses
        .values()
        .chain(b.uses.values())
        .copied()
        .max()
        .unwrap_or(1) as f32;
    for name in names {
        let left = a.uses.get(name).copied().unwrap_or(0);
        let right = b.uses.get(name).copied().unwrap_or(0);
        let text = format!(
            "{} v{}   /   {left} vs {right}",
            activity::excerpt(&name.0, 56),
            name.1
        );
        let line = style::spawn_line(commands, target, t, TextRole::Value, text);
        commands.entity(line).insert(TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        });
        visual::bar(
            commands,
            target,
            t,
            t.accent_secondary,
            0.,
            left as f32 / peak,
        );
        visual::bar(commands, target, t, t.sunset, 0., right as f32 / peak);
    }
}
