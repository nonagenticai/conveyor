//! Inspect one completed call. The document belongs to a descendant of the
//! history panel and disappears on refresh, session change or close.
use super::*;
use activity::{Inspect, ToolResult, excerpt, summary, tool_document};

#[derive(Component)]
struct Inspector(ToolResult);

pub(super) fn show(
    commands: &mut Commands,
    body: Entity,
    t: &Tokens,
    reply: Result<Value, String>,
) {
    let (mut heading, document) = match reply {
        Ok(page) => {
            let status = page["status"].as_str().unwrap_or("Response received");
            let title = format!("Tool result · {}", excerpt(status, 48));
            (title, tool_document(page))
        }
        Err(reason) => ("Tool call failed".to_owned(), Some(Value::String(reason))),
    };
    if let Some(data) = &document
        // Keep a compact summary for small replies. Only serialize a candidate
        // after ruling out large containers, strings and nested records.
        && let Some(object) = data.as_object().filter(|o| o.len() <= 4)
            && object.iter().all(|(key, v)| {
                key.len() <= 48 && !v.is_array() && !v.is_object()
                    && v.as_str().is_none_or(|s| s.len() <= 80)
            })
    {
        let short = data.to_string();
        if short.len() <= 180 {
            heading.push('\n');
            heading.push_str(&short);
        }
    }
    message(commands, body, t, &heading);
    if let Some(document) = document {
        let view = ToolResult::new(document);
        let panel = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(t.space[1]),
                width: Val::Percent(100.0),
                ..default()
            })
            .id();
        commands.entity(body).add_child(panel);
        render(commands, panel, t, &view);
        commands.entity(panel).insert(Inspector(view));
    }

    let back = control(commands, body, t, "refresh", "Refresh run history");
    commands.entity(back).observe(
        move |_: On<Activate>,
              mut history: Query<&mut History>,
              mut commands: Commands,
              theme: Res<Theme>| {
            if let Ok(mut h) = history.get_mut(body)
                && h.current()
                && h.request == "tools.call"
                && runtime::granted("runs.list")
            {
                commands.entity(body).despawn_children();
                message(&mut commands, body, &theme.tokens, "Refreshing job runs...");
                h.fetch("runs.list", json!({"limit":200}));
            }
        },
    );
}

fn render(commands: &mut Commands, panel: Entity, t: &Tokens, view: &ToolResult) {
    let (page, pages) = view.pages();
    let location = format!("{} · {page} / {pages}", view.location());
    let path = style::spawn_line(commands, panel, t, TextRole::Eyebrow, location);
    commands.entity(path).insert((
        UiKey::new("world.activity.result.path"),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    let nav = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(t.space[1]),
            ..style::row_node(t)
        })
        .id();
    commands.entity(panel).add_child(nav);
    let mut button = |parent, key: &str, label: &str, action: Inspect| {
        let target = control(commands, parent, t, key, label);
        observe(commands, target, panel, action);
    };
    if !view.at_root() {
        button(nav, "result.up", "Back", Inspect::Up);
    }
    if view.text().is_none() {
        button(nav, "result.raw", "JSON", Inspect::Raw);
    } else if view.can_browse() {
        button(nav, "result.browse", "Browse", Inspect::Browse);
    }
    if page > 1 {
        button(nav, "prevResult", "Previous", Inspect::Previous);
    }
    if page < pages {
        button(nav, "nextResult", "Next", Inspect::Next);
    }
    if let Some(raw) = view.text() {
        // The usual HUD punctuation substitutions would alter JSON strings.
        let line = style::spawn_line(commands, panel, t, TextRole::Body, "");
        commands.entity(line).insert((
            UiKey::new("world.activity.result"),
            Text::new(raw),
            TextLayout {
                linebreak: LineBreak::AnyCharacter,
                ..default()
            },
        ));
        return;
    }
    // Show two representative columns on narrow screens. Opening any record
    // reveals its own complete field list, including heterogeneous keys.
    let columns = view
        .current()
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_object)
        .map(|row| row.keys().take(2).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut rows = vec![];
    if !columns.is_empty() {
        rows.push((
            None,
            "Row".to_owned(),
            columns.iter().map(|k| excerpt(k, 12)).collect::<Vec<_>>(),
        ));
    }
    for (i, key, value) in view.entries() {
        let (label, cells) = if !columns.is_empty() && value.is_object() {
            (
                format!("#{}", i + 1),
                columns
                    .iter()
                    .map(|key| value.get(key.as_str()).map_or_else(|| "-".into(), summary))
                    .collect(),
            )
        } else {
            (key, vec![summary(value)])
        };
        rows.push((Some(i), label, cells));
    }
    for (index, label, cells) in rows {
        let row = commands.spawn(style::row_node(t)).id();
        commands.entity(panel).add_child(row);
        let width = if columns.is_empty() { 43. } else { 23. };
        let left = commands
            .spawn(Node {
                width: Val::Percent(width),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        commands.entity(row).add_child(left);
        if let Some(i) = index {
            let key = format!("result.open.{i}");
            let target = control(commands, left, t, &key, &excerpt(&label, 11));
            observe(commands, target, panel, Inspect::Open(i));
        } else {
            style::spawn_line(commands, left, t, TextRole::Label, label);
        }
        let count = cells.len();
        for (col, value) in cells.into_iter().enumerate() {
            let role = if index.is_some() {
                TextRole::Body
            } else {
                TextRole::Label
            };
            let cell = style::spawn_line(commands, row, t, role, value);
            commands.entity(cell).insert((
                UiKey::new(format!(
                    "world.activity.result.cell.{}.{col}",
                    index.map_or_else(|| "head".into(), |i| i.to_string())
                )),
                Node {
                    width: Val::Percent((91. - width) / count as f32),
                    ..default()
                },
                TextLayout {
                    linebreak: LineBreak::AnyCharacter,
                    ..default()
                },
            ));
        }
    }
}

fn observe(commands: &mut Commands, target: Entity, panel: Entity, action: Inspect) {
    commands.entity(target).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut inspectors: Query<&mut Inspector>,
              history: Query<&History>| {
            let Ok(mut inspector) = inspectors.get_mut(panel) else {
                return;
            };
            if !history
                .single()
                .is_ok_and(|h| h.current() && h.request == "tools.call")
                || !runtime::granted("tools.call")
                || !runtime::granted("runs.list")
            {
                return;
            }
            inspector.0.navigate(action);
            commands.entity(panel).despawn_children();
            render(&mut commands, panel, &theme.tokens, &inspector.0);
        },
    );
}
