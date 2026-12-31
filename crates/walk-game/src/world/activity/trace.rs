//! An on-demand view of the selected run's procedure, in the order returned
//! by runs.get. Keep step outputs for inspection but never retain inputs.
use super::*;

const PAGE: usize = 4;

#[derive(serde::Deserialize)]
struct Trace {
    steps: Vec<Step>,
}

#[derive(serde::Deserialize)]
struct Step {
    position: i32,
    attempt: i32,
    action: String,
    status: String,
    output: Option<Value>,
    started_at: Option<String>,
    finished_at: Option<String>,
}

pub(super) fn launcher(commands: &mut Commands, row: Entity, body: Entity, t: &Tokens) {
    let button = control(commands, row, t, "trace", "Steps");
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              stack: Res<ModalStack>,
              mut commands: Commands,
              theme: Res<Theme>| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if stack.top() != Some(KEY)
                || !h.current()
                || !runtime::granted("runs.list")
                || !runtime::granted("runs.get")
            {
                return;
            }
            commands.entity(body).despawn_children();
            message(
                &mut commands,
                body,
                &theme.tokens,
                "Reading recorded steps…",
            );
            let input = json!({"id":h.runs[h.index].id});
            h.fetch("runs.get", input);
        },
    );
}

pub(super) fn receive(commands: &mut Commands, body: Entity, t: &Tokens, h: &History, page: Value) {
    let id = &h.runs[h.index].id;
    if page["run"]["id"].as_str() != Some(id.as_str())
        || page["run"]["job_binding_id"].as_str() != Some(h.job.as_str())
    {
        ledger::return_to_run(commands, body, t);
        return message(
            commands,
            body,
            t,
            "This reply does not match the selected run and job.",
        );
    }
    let Ok(trace) = serde_json::from_value::<Trace>(page) else {
        ledger::return_to_run(commands, body, t);
        return message(commands, body, t, "The run steps could not be read.");
    };
    render(commands, body, t, &Arc::new(trace), 0);
}

#[derive(Clone, Copy)]
enum View {
    Page(usize),
    Output(usize),
}

fn observe(commands: &mut Commands, button: Entity, body: Entity, trace: &Arc<Trace>, view: View) {
    let trace = trace.clone();
    commands.entity(button).observe(
        move |_: On<Activate>,
              history: Query<&History>,
              mut commands: Commands,
              stack: Res<ModalStack>,
              theme: Res<Theme>| {
            if stack.top() != Some(KEY)
                || !runtime::granted("runs.list")
                || !runtime::granted("runs.get")
                || !history
                    .get(body)
                    .is_ok_and(|h| h.current() && h.request == "runs.get")
            {
                return;
            }
            commands.entity(body).despawn_children();
            let t = &theme.tokens;
            match view {
                View::Page(start) => render(&mut commands, body, t, &trace, start),
                View::Output(i) => {
                    let step = &trace.steps[i];
                    let back = control(&mut commands, body, t, "steps", "Back to steps");
                    observe(
                        &mut commands,
                        back,
                        body,
                        &trace,
                        View::Page(i / PAGE * PAGE),
                    );
                    style::spawn_line(
                        &mut commands,
                        body,
                        t,
                        TextRole::Subtitle,
                        format!(
                            "Step {} · Attempt {} · {}",
                            step.position, step.attempt, step.action
                        ),
                    );
                    if let Some(output) = &step.output {
                        result::inspect(&mut commands, body, t, output.clone());
                    }
                }
            }
        },
    );
}

fn render(commands: &mut Commands, body: Entity, t: &Tokens, trace: &Arc<Trace>, start: usize) {
    ledger::return_to_run(commands, body, t);
    let steps = &trace.steps;
    if steps.is_empty() {
        return message(commands, body, t, "No steps recorded for this run.");
    }
    let end = (start + PAGE).min(steps.len());
    let completed = steps.iter().filter(|s| s.status == "succeeded").count();
    let heading = format!(
        "Attempts {}-{end} of {} · {completed} succeeded",
        start + 1,
        steps.len()
    );
    message(commands, body, t, &heading);
    visual::bar(
        commands,
        body,
        t,
        t.success,
        0.,
        completed as f32 / steps.len() as f32,
    );
    if steps.len() > PAGE {
        let nav = row(commands, body, t);
        for (key, label, page) in [
            ("prevSteps", "Previous", start.checked_sub(PAGE)),
            ("nextSteps", "Next", (end < steps.len()).then_some(end)),
        ] {
            if let Some(page) = page {
                let b = control(commands, nav, t, key, label);
                observe(commands, b, body, trace, View::Page(page));
            }
        }
    }
    for (i, step) in steps.iter().enumerate().take(end).skip(start) {
        let tone = visual::status(t, &step.status);
        let card = visual::inset(commands, body, t, tone);
        let status = style::spawn_line(
            commands,
            card,
            t,
            TextRole::Eyebrow,
            format!(
                "Step {} · Attempt {} · {}",
                step.position, step.attempt, step.status
            ),
        );
        commands.entity(status).insert((
            UiKey::new(format!("{KEY}.step.{i}")),
            TextColor(style::color(tone)),
        ));
        let action = style::spawn_line(commands, card, t, TextRole::Body, &step.action);
        commands.entity(action).insert(TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        });
        if let Some(time) = &step.finished_at {
            style::spawn_line(
                commands,
                card,
                t,
                TextRole::Hint,
                format!("Finished {time}"),
            );
        } else if let Some(time) = &step.started_at {
            style::spawn_line(commands, card, t, TextRole::Hint, format!("Started {time}"));
        }
        if step.output.is_some() && step.status == "succeeded" {
            let button = control(commands, card, t, &format!("output.{i}"), "Inspect output");
            observe(commands, button, body, trace, View::Output(i));
        }
    }
}
