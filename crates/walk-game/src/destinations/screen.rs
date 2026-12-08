//! The destination screen (P6, F-UI5): one generic panel over the catalog data.
//!
//! The panel is rebuilt from [`crate::destinations::state`] whenever the state revision, the
//! theme or the manifest moves. Every state the issue names is rendered honestly:
//!
//! - **loading** — `reading <action>…` while the request is in flight;
//! - **empty** — `No rows…` when the action answered with none;
//! - **error** — the server's refusal, verbatim (`platform::problem`'s mapping);
//! - **denied** — the action is absent from the manifest: no control is drawn at all;
//! - **happy** — the read tables, the schema form of the write, and the action console.
//!
//! The write form is the frozen widget family (`widgets::form`); its schema comes from
//! `actions.describe`. A destructive action renders an approval-id field and refuses an empty
//! one with the shell's own words (`APPROVAL_REQUIRED`) before any request is sent. The
//! submit is consumed by [`crate::destinations::plugin`] and sent through the platform bridge.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{Activate, ValueChange};

use crate::destinations::screens::{self, ScreenSpec};
use crate::destinations::state::{self, ArtefactsStatus, DescribeStatus, ReadStatus};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::table::{self, TableColumn, TableRowSpec, TableSpec};
use crate::ui::tokens::Tokens;

/// The screen panel's root.
#[derive(Component)]
pub struct ScreenRoot;

/// The most rows a read table draws (the rest stay in the read model; the table scrolls).
const MAX_ROWS: usize = 60;

thread_local! {
    /// The `&'static` form keys, one per screen (the widget's registry is keyed by `&'static
    /// str`; a key per screen is stable for the page's life).
    static FORM_KEYS: RefCell<BTreeMap<String, &'static str>> = const { RefCell::new(BTreeMap::new()) };
}

fn static_key(slug: &str) -> &'static str {
    FORM_KEYS.with(|keys| {
        let mut keys = keys.borrow_mut();
        if let Some(key) = keys.get(slug) {
            return *key;
        }
        let leaked: &'static str = Box::leak(slug.to_string().into_boxed_str());
        keys.insert(slug.to_string(), leaked);
        leaked
    })
}

/// The form key of a screen's write (`dest.<slug>.write`).
pub fn write_key(path: &str) -> &'static str {
    let slug: String = path
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect();
    static_key(&format!("dest.{slug}.write"))
}

/// The console's form key.
pub fn console_key() -> &'static str {
    static_key("dest.console.form")
}

/// The board action sheet's form key.
pub fn board_form_key() -> &'static str {
    static_key("dest.board.form")
}

/// Rebuilds the panel when the screen state, the theme or the manifest moved.
pub fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    existing: Query<Entity, With<ScreenRoot>>,
    mut forms: ResMut<Forms>,
    mut last: Local<(u64, usize, bool)>,
) {
    let revision = state::revision();
    let manifest = runtime::manifest_len();
    let open = state::is_open();
    let stale = existing.is_empty() && open
        || !existing.is_empty() && !open
        || *last != (revision, manifest, open)
        || theme.is_changed();
    if !stale {
        return;
    }
    *last = (revision, manifest, open);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    let Some(spec) = state::open_spec() else {
        return;
    };
    spawn(&mut commands, &theme.tokens, &spec, &mut forms);
}

fn spawn(commands: &mut Commands, tokens: &Tokens, spec: &ScreenSpec, forms: &mut Forms) {
    let root = commands
        .spawn((
            ScreenRoot,
            bevy::ui_widgets::ScrollArea,
            ScrollPosition::default(),
            bevy::input_focus::tab_navigation::TabIndex(0),
            UiKey::new("dest.screen"),
            GlobalZIndex(40),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                right: Val::Px(24.0),
                top: Val::Px(64.0),
                bottom: Val::Px(20.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[2]),
                padding: UiRect::all(Val::Px(tokens.space[3])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();

    let header = commands.spawn(style::row_node(tokens)).id();
    commands.entity(root).add_child(header);
    let close = button::spawn_button(
        commands,
        header,
        tokens,
        &ButtonSpec {
            key: "dest.close".to_string(),
            label: "Close".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(close).observe(|_: On<Activate>| {
        let route = runtime::route_now();
        runtime::write_route(crate::platform::route::Route {
            level: route.level,
            room: route.room,
            dest: None,
        });
    });
    let refresh = button::spawn_button(
        commands,
        header,
        tokens,
        &ButtonSpec {
            key: "dest.refresh".to_string(),
            label: "Refresh".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(refresh)
        .observe(|_: On<Activate>| state::refetch());

    // The identity line: the census room, the owner and the destination's own path.
    let identity = destination_line(spec);
    style::spawn_line(commands, root, tokens, TextRole::Eyebrow, identity);
    let title = commands
        .spawn(style::line_bundle(
            tokens,
            TextRole::Title,
            spec.title.clone(),
        ))
        .id();
    commands.entity(title).insert(UiKey::new("dest.title"));
    commands.entity(root).add_child(title);
    if !spec.lede.is_empty() {
        style::spawn_line(
            commands,
            root,
            tokens,
            TextRole::Subtitle,
            spec.lede.clone(),
        );
    }

    if runtime::manifest_len() == 0 && runtime::status() != runtime::Status::SignedIn {
        style::spawn_line(
            commands,
            root,
            tokens,
            TextRole::Hint,
            "Sign in from the platform panel to load this destination.",
        );
    }

    if let Some(note) = &spec.note {
        style::spawn_line(commands, root, tokens, TextRole::Body, note.clone());
    }

    if spec.sections.is_empty() {
        // The v1 path: the primary write, then the read blocks.
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms);
        }
        for (index, read) in spec.reads.iter().enumerate() {
            spawn_read(commands, root, tokens, index, read);
        }
    } else {
        // The v2 path: the sections own the reads; the write (when present) follows them.
        let mut index = 0;
        for section in &spec.sections {
            match section {
                screens::Section::Table(read) => {
                    spawn_read(commands, root, tokens, index, read);
                    index += 1;
                }
                screens::Section::Board(board) => {
                    crate::destinations::board::spawn_board(
                        commands,
                        root,
                        tokens,
                        forms,
                        board,
                        index,
                        index + 1,
                    );
                    index += 2;
                }
            }
        }
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms);
        }
    }

    if spec.console {
        spawn_console(commands, root, tokens, forms);
    }
    if spec
        .planned
        .iter()
        .any(|name| !runtime::granted(name.as_str()))
    {
        spawn_planned(commands, root, tokens, spec);
    }
    spawn_artefacts(commands, root, tokens);

    style::spawn_line(
        commands,
        root,
        tokens,
        TextRole::Hint,
        "Esc closes · Back returns · the platform panel signs in and out",
    );
}

fn destination_line(spec: &ScreenSpec) -> String {
    let census = crate::destinations::registry::load();
    let row = crate::destinations::registry::find(&census, &spec.path);
    let mut parts = vec![format!("Destination · {}", spec.path)];
    if let Some(row) = row {
        parts.push(format!("{} room", row.room));
        parts.push(format!("owner {}", row.owner));
    }
    if let Some(level) = spec.level {
        parts.push(format!("floor {level}"));
    }
    parts.join(" · ")
}

fn spawn_read(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    index: usize,
    read: &screens::ReadSpec,
) {
    let block = commands
        .spawn((
            UiKey::new(format!("dest.read.{index}")),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                ..default()
            },
        ))
        .id();
    commands.entity(root).add_child(block);
    let heading = if read.title.is_empty() {
        if read.is_action() {
            read.action.clone()
        } else {
            read.get.clone().unwrap_or_default()
        }
    } else {
        read.title.clone()
    };
    style::spawn_line(commands, block, tokens, TextRole::Label, heading.clone());

    let status = state::read_status(index);
    match status {
        ReadStatus::Idle => {
            style::spawn_line(commands, block, tokens, TextRole::Hint, "waiting…");
        }
        ReadStatus::Loading => {
            style::spawn_line(
                commands,
                block,
                tokens,
                TextRole::Hint,
                if read.is_action() {
                    format!("reading {}…", read.action)
                } else {
                    "reading…".to_string()
                },
            );
        }
        ReadStatus::Denied => {
            style::spawn_line(
                commands,
                block,
                tokens,
                TextRole::Hint,
                format!(
                    "not today: {} is not granted to this role, so no control is drawn",
                    read.action
                ),
            );
        }
        ReadStatus::Failed(message) => {
            let line = style::spawn_line(commands, block, tokens, TextRole::Body, message);
            commands
                .entity(line)
                .insert(UiKey::new(format!("dest.read.{index}.problem")));
        }
        ReadStatus::Ready(value) => {
            let rows = screens::rows(&value);
            if rows.is_empty() {
                style::spawn_line(
                    commands,
                    block,
                    tokens,
                    TextRole::Hint,
                    format!(
                        "No rows in {}.",
                        if heading.is_empty() {
                            "this read"
                        } else {
                            &heading
                        }
                    ),
                );
                return;
            }
            if read.columns.is_empty() {
                for row in rows.iter().take(3) {
                    style::spawn_line(commands, block, tokens, TextRole::Value, row.to_string());
                }
                return;
            }
            let width = 100.0 / read.columns.len() as f32;
            let columns: Vec<TableColumn> = read
                .columns
                .iter()
                .map(|column| TableColumn {
                    label: column.label.clone(),
                    width,
                })
                .collect();
            let table_rows: Vec<TableRowSpec> = rows
                .iter()
                .take(MAX_ROWS)
                .map(|row| TableRowSpec {
                    cells: read
                        .columns
                        .iter()
                        .map(|column| screens::cell(row, &column.key))
                        .collect(),
                })
                .collect();
            let (table, _rows) = table::spawn_table(
                commands,
                block,
                tokens,
                &TableSpec {
                    key: static_key(&format!("dest.read.{index}.table")),
                    columns,
                    rows: table_rows,
                    active: None,
                    height: 220.0,
                },
            );
            let _ = table;
        }
    }
}

fn spawn_write(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    spec: &ScreenSpec,
    forms: &mut Forms,
) {
    let Some(write) = &spec.write else {
        return;
    };
    let section = commands
        .spawn((
            UiKey::new("dest.write"),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                ..default()
            },
        ))
        .id();
    commands.entity(root).add_child(section);
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        format!("Write · {}", write.action),
    );
    if !runtime::granted(&write.action) {
        style::spawn_line(
            commands,
            section,
            tokens,
            TextRole::Hint,
            format!(
                "not today: {} is not granted to this role, so no control is drawn",
                write.action
            ),
        );
        return;
    }
    let Some(form_state) = state::write_form() else {
        return;
    };
    match &form_state.describe {
        DescribeStatus::Loading => {
            style::spawn_line(
                commands,
                section,
                tokens,
                TextRole::Hint,
                "describing the action…",
            );
        }
        DescribeStatus::Failed(message) => {
            style::spawn_line(commands, section, tokens, TextRole::Body, message.clone());
        }
        DescribeStatus::Ready => {
            style::spawn_line(
                commands,
                section,
                tokens,
                TextRole::Hint,
                format!(
                    "{} · {}",
                    if form_state.effect.is_empty() {
                        "write"
                    } else {
                        &form_state.effect
                    },
                    if form_state.destructive {
                        "destructive: an approval id is required"
                    } else {
                        "no approval required"
                    }
                ),
            );
            let fields = state::write_fields();
            if fields.is_empty() {
                style::spawn_line(
                    commands,
                    section,
                    tokens,
                    TextRole::Hint,
                    "This action takes no input.",
                );
            }
            form::spawn_form(
                commands,
                section,
                tokens,
                forms,
                FormSpec {
                    key: write_key(&spec.path),
                    fields,
                    submit: write.label.clone(),
                    notify: false,
                    initial: BTreeMap::new(),
                },
            );
        }
    }
    spawn_outcome_line(commands, section, tokens, "dest.write.outcome");
}

/// The outcome line the paint system fills from the state (it never rebuilds the panel: a
/// refusal keeps the typed values on screen).
fn spawn_outcome_line(commands: &mut Commands, parent: Entity, tokens: &Tokens, key: &str) {
    let line = commands
        .spawn(style::line_bundle(tokens, TextRole::Body, String::new()))
        .id();
    commands.entity(line).insert(UiKey::new(key));
    commands.entity(parent).add_child(line);
}

/// Paints the write and console outcomes from the state each frame.
pub fn paint_outcomes(
    theme: Res<Theme>,
    mut lines: Query<(&UiKey, &mut Text, &mut TextColor, &mut Node)>,
) {
    let write = state::write_outcome();
    let console = state::console_state().and_then(|form| form.outcome);
    let artefact = state::download_outcome();
    let board = state::board_action_state().and_then(|action| action.form.outcome);
    for (key, mut text, mut colour, mut node) in &mut lines {
        let value = match key.0.as_str() {
            "dest.write.outcome" => write.clone(),
            "dest.console.outcome" => console.clone(),
            "dest.artefact.outcome" => artefact.clone(),
            "dest.board.outcome" => board.clone(),
            _ => continue,
        };
        let value = value.unwrap_or_default();
        if text.0 != value {
            text.0 = value.clone();
        }
        colour.0 = style::color(theme.tokens.ink);
        let display = if value.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
    }
}

fn spawn_console(commands: &mut Commands, root: Entity, tokens: &Tokens, forms: &mut Forms) {
    let section = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(root).add_child(section);
    style::spawn_line(commands, section, tokens, TextRole::Label, "Action console");
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Hint,
        "Every action the manifest grants, described from its own schema. Choose one.",
    );
    let names = runtime::manifest_names();
    if names.is_empty() {
        style::spawn_line(
            commands,
            section,
            tokens,
            TextRole::Hint,
            "The manifest is empty: sign in first.",
        );
        return;
    }
    let rows: Vec<ListRowSpec> = names
        .iter()
        .map(|name| ListRowSpec {
            title: name.clone(),
            subtitle: String::new(),
        })
        .collect();
    let (list_entity, row_entities) = list::spawn_list(
        commands,
        section,
        tokens,
        &ListSpec {
            key: "dest.console.list",
            rows,
            active: None,
            max_height: 240.0,
        },
    );
    list::key_rows(commands, &row_entities, "dest.console.action");
    let names_for_observer = names.clone();
    let row_entities_for_observer = row_entities.clone();
    commands.entity(list_entity).observe(
        move |change: On<ValueChange<Entity>>, mut commands: Commands| {
            if let Some(index) = row_entities_for_observer
                .iter()
                .position(|row| *row == change.value)
                && let Some(name) = names_for_observer.get(index)
            {
                list::select_row(
                    &mut commands,
                    list_entity,
                    &row_entities_for_observer,
                    Some(index),
                );
                state::console_select(name);
            }
        },
    );

    let Some(form_state) = state::console_state() else {
        return;
    };
    if form_state.action.is_empty() {
        return;
    }
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        format!("Invoke · {}", form_state.action),
    );
    match &form_state.describe {
        DescribeStatus::Loading => {
            style::spawn_line(
                commands,
                section,
                tokens,
                TextRole::Hint,
                "describing the action…",
            );
        }
        DescribeStatus::Failed(message) => {
            style::spawn_line(commands, section, tokens, TextRole::Body, message.clone());
        }
        DescribeStatus::Ready => {
            style::spawn_line(
                commands,
                section,
                tokens,
                TextRole::Hint,
                format!(
                    "{} · {}",
                    if form_state.effect.is_empty() {
                        "action"
                    } else {
                        &form_state.effect
                    },
                    if form_state.destructive {
                        "destructive: an approval id is required"
                    } else {
                        "no approval required"
                    }
                ),
            );
            let mut fields = form_state.fields.clone();
            if form_state.destructive {
                fields.push(state::approval_field());
            }
            if fields.is_empty() {
                style::spawn_line(
                    commands,
                    section,
                    tokens,
                    TextRole::Hint,
                    "This action takes no input.",
                );
            }
            form::spawn_form(
                commands,
                section,
                tokens,
                forms,
                FormSpec {
                    key: console_key(),
                    fields,
                    submit: format!("Invoke {}", form_state.action),
                    notify: false,
                    initial: BTreeMap::new(),
                },
            );
        }
    }
    spawn_outcome_line(commands, section, tokens, "dest.console.outcome");
}

/// The destination's planned actions: each a name and its gate, never a control. A name the
/// manifest grants is reachable through the console and is not repeated here.
fn spawn_planned(commands: &mut Commands, root: Entity, tokens: &Tokens, spec: &ScreenSpec) {
    let planned: Vec<&String> = spec
        .planned
        .iter()
        .filter(|name| !runtime::granted(name.as_str()))
        .collect();
    if planned.is_empty() {
        return;
    }
    let section = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(root).add_child(section);
    style::spawn_line(commands, section, tokens, TextRole::Label, "Planned");
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Hint,
        "Part of this destination's surface, but not available to this role: no control is drawn.",
    );
    for name in planned {
        let slug: String = name
            .chars()
            .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
            .collect();
        let row = commands
            .spawn((
                UiKey::new(format!("dest.planned.{slug}")),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(Val::Px(tokens.space[1]), Val::Px(tokens.space[0])),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
            ))
            .id();
        commands.entity(section).add_child(row);
        style::spawn_line(
            commands,
            row,
            tokens,
            TextRole::Value,
            format!("{name} — planned"),
        );
        style::spawn_line(
            commands,
            row,
            tokens,
            TextRole::Hint,
            "not available to this role; no control is drawn",
        );
    }
}

/// The job the console produced and its artefact list, read from `GET
/// /api/jobs/{id}/artefacts`. Each artefact is a name, its content type and size, and an
/// authenticated download control; a refusal (404 unknown job, 503 unconfigured store) is drawn
/// verbatim. Nothing is played inline: the Bevy pin enables neither audio nor a video decoder.
fn spawn_artefacts(commands: &mut Commands, root: Entity, tokens: &Tokens) {
    let Some(artefacts) = state::artefacts() else {
        return;
    };
    let section = commands
        .spawn((
            UiKey::new("dest.artefacts"),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                ..default()
            },
        ))
        .id();
    commands.entity(root).add_child(section);
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        format!("Job artefacts · {}", artefacts.job_id),
    );
    match &artefacts.status {
        ArtefactsStatus::Loading => {
            style::spawn_line(
                commands,
                section,
                tokens,
                TextRole::Hint,
                "reading the job's artefacts…",
            );
        }
        ArtefactsStatus::Failed(message) => {
            let line =
                style::spawn_line(commands, section, tokens, TextRole::Body, message.clone());
            commands
                .entity(line)
                .insert(UiKey::new("dest.artefacts.problem"));
        }
        ArtefactsStatus::Ready(rows) => {
            if rows.is_empty() {
                style::spawn_line(
                    commands,
                    section,
                    tokens,
                    TextRole::Hint,
                    "The job produced no artefacts.",
                );
            }
            for (index, row) in rows.iter().enumerate() {
                let name = row
                    .get("name")
                    .and_then(|value| value.as_str())
                    .unwrap_or("");
                let content_type = row
                    .get("content_type")
                    .and_then(|value| value.as_str())
                    .unwrap_or("");
                let bytes = row
                    .get("bytes")
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0);
                let line = style::spawn_line(
                    commands,
                    section,
                    tokens,
                    TextRole::Value,
                    format!("{name} — {content_type} — {}", screens::human_bytes(bytes)),
                );
                commands
                    .entity(line)
                    .insert(UiKey::new(format!("dest.artefact.{index}")));
                let download = button::spawn_button(
                    commands,
                    section,
                    tokens,
                    &ButtonSpec {
                        key: format!("dest.artefact.{index}.download"),
                        label: "Download".to_string(),
                        kind: ButtonKind::Ghost,
                    },
                );
                commands
                    .entity(download)
                    .observe(move |_: On<Activate>| state::download_artefact(index));
            }
        }
    }
    spawn_outcome_line(commands, section, tokens, "dest.artefact.outcome");
}
