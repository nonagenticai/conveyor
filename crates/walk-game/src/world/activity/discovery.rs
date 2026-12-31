//! Published operations matching the selected job's enabled toolkit versions.
use super::*;
use activity::{Grant, Operation};

#[derive(Default)]
pub(super) struct Catalog {
    grants: Vec<Grant>,
    partial: bool,
    operations: Vec<Operation>,
    next: Option<String>,
    selected: Option<Operation>,
}

fn allowed() -> bool {
    runtime::granted("tool_bindings.list") && runtime::granted("tools.list")
}

pub(super) fn launch(commands: &mut Commands, body: Entity, t: &Tokens, h: &History) {
    if !allowed() || h.runs[h.index].status != "running" {
        return;
    }
    let button = control(commands, body, t, "discover", "Explore job tools");
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              theme: Res<Theme>| {
            let Ok(mut h) = history.get_mut(body) else {
                return;
            };
            if !allowed() || !h.current() {
                return;
            }
            commands.entity(body).despawn_children();
            message(&mut commands, body, &theme.tokens, "Checking job tools...");
            let input = json!({"job_binding_id":h.job,"enabled":true,"page":{"limit":200}});
            h.fetch("tool_bindings.list", input);
        },
    );
}

const PAGE: usize = 3;

fn render(commands: &mut Commands, body: Entity, t: &Tokens, h: &History, start: usize) {
    commands.entity(body).despawn_children();
    ledger::return_to_run(commands, body, t);
    let catalog = &h.catalog;
    style::spawn_line(
        commands,
        body,
        t,
        TextRole::Eyebrow,
        format!(
            "Job tools · Run {}",
            h.runs[h.index].id.chars().take(8).collect::<String>()
        ),
    );
    let description = format!(
        "{} matching operations on this page · {} enabled grants checked",
        catalog.operations.len(),
        catalog.grants.len()
    );
    style::spawn_line(commands, body, t, TextRole::Hint, description);
    if catalog.partial {
        style::spawn_line(
            commands,
            body,
            t,
            TextRole::Hint,
            "Showing matches for the first 200 grants.",
        );
    }
    if catalog.operations.is_empty() {
        message(
            commands,
            body,
            t,
            "No matching operations on this catalogue page.",
        );
    }
    for (i, op) in catalog.operations.iter().enumerate().skip(start).take(PAGE) {
        let tint = visual::effect(t, &op.effect);
        let panel = visual::inset(commands, body, t, tint);
        let label = format!("{} v{}", op.name(), op.toolkit_version);
        let kind = style::spawn_line(
            commands,
            panel,
            t,
            TextRole::Eyebrow,
            format!("{}   /   {}", i + 1, op.effect),
        );
        commands.entity(kind).insert(TextColor(style::color(tint)));
        if runtime::granted("tools.call") {
            let button = control(
                commands,
                panel,
                t,
                &format!("operation.{i}"),
                &format!("Prepare · {label}"),
            );
            let op = op.clone();
            commands.entity(button).observe(
                move |_: On<Activate>,
                      mut history: Query<&mut History>,
                      mut commands: Commands,
                      theme: Res<Theme>,
                      mut forms: ResMut<Forms>| {
                    let Ok(mut h) = history.get_mut(body) else {
                        return;
                    };
                    if !h.current()
                        || !allowed()
                        || !runtime::granted("tools.call")
                        || h.runs[h.index].status != "running"
                    {
                        return;
                    }
                    if runtime::granted("tools.get") {
                        commands.entity(body).despawn_children();
                        message(
                            &mut commands,
                            body,
                            &theme.tokens,
                            "Reading input fields...",
                        );
                        h.catalog.selected = Some(op.clone());
                        let input = json!({
                            "toolkit":op.toolkit,
                            "toolkit_version":op.toolkit_version,
                            "tool":op.tool,
                        });
                        h.fetch("tools.get", input);
                    } else {
                        let hint = format!("{} · Input schema unavailable", op.effect);
                        prepare(
                            &mut commands,
                            body,
                            &theme.tokens,
                            &mut forms,
                            &mut h,
                            op.name(),
                            Some((hint, None)),
                        );
                    }
                },
            );
        } else {
            style::spawn_line(commands, panel, t, TextRole::Body, label);
        }
        if let Some(summary) = &op.summary {
            style::spawn_line(
                commands,
                panel,
                t,
                TextRole::Hint,
                summary.chars().take(90).collect::<String>(),
            );
        }
    }
    if !runtime::granted("tools.call") {
        message(
            commands,
            body,
            t,
            "Your role can browse tools but cannot submit calls.",
        );
    }
    let row = row(commands, body, t);
    for (key, label, offset) in [
        ("previous", "Previous", start.checked_sub(PAGE)),
        (
            "next",
            "Next",
            (start + PAGE < catalog.operations.len()).then_some(start + PAGE),
        ),
    ] {
        let Some(offset) = offset else { continue };
        let nav = control(commands, row, t, key, label);
        commands.entity(nav).observe(
            move |_: On<Activate>,
                  history: Query<&History>,
                  mut commands: Commands,
                  theme: Res<Theme>| {
                if let Ok(h) = history.get(body)
                    && h.current()
                    && allowed()
                {
                    render(&mut commands, body, &theme.tokens, h, offset);
                }
            },
        );
    }
    if start + PAGE >= catalog.operations.len()
        && let Some(cursor) = catalog.next.clone()
    {
        let more = control(commands, row, t, "more", "Load more");
        commands.entity(more).observe(
            move |_: On<Activate>,
                  mut history: Query<&mut History>,
                  mut commands: Commands,
                  theme: Res<Theme>| {
                if let Ok(mut h) = history.get_mut(body)
                    && h.current()
                    && allowed()
                {
                    commands.entity(body).despawn_children();
                    message(&mut commands, body, &theme.tokens, "Checking more tools...");
                    h.fetch("tools.list", json!({"page":{"limit":200,"cursor":cursor}}));
                }
            },
        );
    }
}

pub(super) fn receive(
    commands: &mut Commands,
    body: Entity,
    t: &Tokens,
    h: &mut History,
    forms: &mut Forms,
    page: Value,
) {
    if !allowed() {
        return message(commands, body, t, "Tool permissions changed.");
    }
    match h.request {
        "tool_bindings.list" => {
            let Ok((grants, partial)) = activity::job_grants(page, &h.job) else {
                return message(commands, body, t, "Unreadable job grants.");
            };
            if grants.is_empty() {
                return message(commands, body, t, "No enabled job toolkits.");
            }
            h.catalog = Catalog {
                grants,
                partial,
                ..default()
            };
            h.fetch("tools.list", json!({"page":{"limit":200}}));
            message(commands, body, t, "Finding published operations...");
        }
        "tools.list" => {
            let Ok((ops, next)) = activity::operations(page, &h.catalog.grants) else {
                return message(commands, body, t, "Unreadable tool catalogue.");
            };
            h.catalog.operations = ops;
            h.catalog.next = next;
            render(commands, body, t, h, 0);
        }
        "tools.get" => {
            let Some(op) = h.catalog.selected.take() else {
                return;
            };
            if !runtime::granted("tools.call") || !runtime::granted("tools.get") {
                return message(commands, body, t, "Tool permissions changed.");
            }
            let Some(fields) = op.contract_hint(&page) else {
                return message(commands, body, t, "Could not verify the input contract.");
            };
            prepare(
                commands,
                body,
                t,
                forms,
                h,
                op.name(),
                Some((
                    format!("{} v{} · {fields}", op.effect, op.toolkit_version),
                    activity::input_fields(&page["input_schema"]),
                )),
            );
        }
        _ => {}
    }
}
