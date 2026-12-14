//! The UI lab (F-UI4): every widget family, live and drivable (P4.1).
//!
//! F2 opens a modal with four tabs. `Widgets` renders the list, the table and the scroll area;
//! `Form` renders the schema form and the destructive confirmation; `Feedback` shows the toasts
//! and refusals; `Input` the text fields. The e2e spec drives this surface — it is how "every
//! widget family renders and accepts input" is measured, and it is also the template the
//! destinations part follows.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, SelectedTab, ValueChange};

use crate::ui::render::Theme;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::LabMarker;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::confirm::{self, ConfirmSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::render::widgets::panel::{self, PanelSpec};
use crate::ui::render::widgets::scroll::{self, ScrollSpec};
use crate::ui::render::widgets::table::{self, TableColumn, TableRowSpec, TableSpec};
use crate::ui::render::widgets::tabs::{self, TabItem, TabKey};
use crate::ui::render::widgets::toast::{ToastKind, Toasts};
use crate::ui::schema::{FieldKind, FieldSpec};
use crate::ui::tokens::Tokens;

/// The lab's live state.
#[derive(Resource, Default)]
pub struct LabState {
    /// The selected tab's key.
    pub tab: Option<&'static str>,
    /// The dialog.
    pub dialog: Option<Entity>,
    /// The node holding the selected tab's content.
    pub content: Option<Entity>,
    /// The tab strip.
    pub tabs: Option<Entity>,
    /// The widgets tab's list selection.
    pub list_selected: Option<usize>,
    /// The widgets tab's table selection.
    pub table_selected: Option<usize>,
}

/// Opens the lab on its first tab.
pub fn open(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    state: &mut LabState,
) {
    state.tab = None;
    state.content = None;
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: "lab",
            title: "UI lab".to_string(),
            width: 780.0,
        },
    );
    commands.entity(dialog).insert(LabMarker);
    state.dialog = Some(dialog);
    let items = [
        TabItem {
            key: "lab.tab.widgets",
            label: "Widgets".to_string(),
        },
        TabItem {
            key: "lab.tab.form",
            label: "Form".to_string(),
        },
        TabItem {
            key: "lab.tab.feedback",
            label: "Feedback".to_string(),
        },
        TabItem {
            key: "lab.tab.input",
            label: "Input".to_string(),
        },
    ];
    let (tabs_entity, _) = tabs::spawn_tabs(commands, dialog, tokens, "lab.tabs", &items, 0);
    state.tabs = Some(tabs_entity);
}

/// Rebuilds the content when the selected tab changes.
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    stack: Res<ModalStack>,
    mut state: ResMut<LabState>,
    mut forms: ResMut<Forms>,
    selections: Query<&SelectedTab>,
    tab_keys: Query<&TabKey>,
) {
    if !stack.is_open("lab") {
        return;
    }
    let Some(tabs_entity) = state.tabs else {
        return;
    };
    let Ok(selected) = selections.get(tabs_entity) else {
        return;
    };
    let Some(key) = tabs::selected_key(selected, &tab_keys) else {
        return;
    };
    if state.tab == Some(key) && state.content.is_some() {
        return;
    }
    state.tab = Some(key);
    if let Some(content) = state.content.take() {
        commands.entity(content).despawn();
    }
    let Some(dialog) = state.dialog else {
        return;
    };
    let title = match key {
        "lab.tab.form" => "Schema forms and confirmations",
        "lab.tab.feedback" => "Toasts, refusals and confirmations",
        "lab.tab.input" => "Text input, keys and the clipboard",
        _ => "Lists, tables and scrolling",
    };
    let content = panel::spawn_panel(
        &mut commands,
        dialog,
        &theme.tokens,
        PanelSpec {
            eyebrow: Some("UI lab".to_string()),
            title: Some(title.to_string()),
            subtitle: None,
            header: None,
        },
    );
    state.content = Some(content);
    match key {
        "lab.tab.form" => spawn_form_tab(&mut commands, content, &theme.tokens, &mut forms),
        "lab.tab.feedback" => spawn_feedback_tab(&mut commands, content, &theme.tokens),
        "lab.tab.input" => spawn_input_tab(&mut commands, content, &theme.tokens),
        _ => spawn_widgets_tab(&mut commands, content, &theme.tokens),
    }
}

fn spawn_widgets_tab(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    style::spawn_line(commands, parent, tokens, TextRole::Eyebrow, "LIST");
    let rows = vec![
        ListRowSpec {
            title: "Alpha".to_string(),
            subtitle: "First row".to_string(),
        },
        ListRowSpec {
            title: "Beta".to_string(),
            subtitle: "Second row".to_string(),
        },
        ListRowSpec {
            title: "Gamma".to_string(),
            subtitle: "Third row".to_string(),
        },
    ];
    let (list_entity, list_rows) = list::spawn_list(
        commands,
        parent,
        tokens,
        &ListSpec {
            key: "lab.list",
            rows,
            active: Some(0),
            max_height: 96.0,
        },
    );
    list::key_rows(commands, &list_rows, "lab.list");
    let observer_rows = list_rows;
    commands.entity(list_entity).observe(
        move |change: On<ValueChange<Entity>>,
              mut commands: Commands,
              mut state: ResMut<LabState>| {
            if let Some(index) = observer_rows.iter().position(|row| *row == change.value) {
                list::select_row(&mut commands, list_entity, &observer_rows, Some(index));
                state.list_selected = Some(index);
            }
        },
    );

    style::spawn_line(commands, parent, tokens, TextRole::Eyebrow, "TABLE");
    let spec = TableSpec {
        key: "lab.table",
        columns: vec![
            TableColumn {
                label: "Station".to_string(),
                width: 40.0,
            },
            TableColumn {
                label: "Kind".to_string(),
                width: 20.0,
            },
            TableColumn {
                label: "Agent".to_string(),
                width: 40.0,
            },
        ],
        rows: vec![
            TableRowSpec {
                cells: vec![
                    "Council".to_string(),
                    "council".to_string(),
                    "Ada Chen".to_string(),
                ],
            },
            TableRowSpec {
                cells: vec![
                    "Desk 103".to_string(),
                    "desk".to_string(),
                    "Sam Ortiz".to_string(),
                ],
            },
            TableRowSpec {
                cells: vec![
                    "Rack B1".to_string(),
                    "server".to_string(),
                    "Kai Ito".to_string(),
                ],
            },
        ],
        active: Some(0),
        height: 150.0,
        // The UI lab's table carries no row actions: the cell and its callback are the
        // destination tables' (#2352).
        ..Default::default()
    };
    let (table_entity, table_rows) = table::spawn_table(commands, parent, tokens, &spec);
    list::key_rows(commands, &table_rows, "lab.table");
    let observer_rows = table_rows;
    commands.entity(table_entity).observe(
        move |change: On<ValueChange<Entity>>,
              mut commands: Commands,
              mut state: ResMut<LabState>| {
            if let Some(index) = observer_rows.iter().position(|row| *row == change.value) {
                list::select_row(&mut commands, table_entity, &observer_rows, Some(index));
                state.table_selected = Some(index);
            }
        },
    );

    style::spawn_line(commands, parent, tokens, TextRole::Eyebrow, "SCROLL");
    let lines: Vec<String> = (1..=20).map(|line| format!("Scroll line {line}")).collect();
    scroll::spawn_scroll(
        commands,
        parent,
        tokens,
        &ScrollSpec {
            key: "lab.scroll",
            lines,
            height: 100.0,
        },
    );
}

fn spawn_form_tab(commands: &mut Commands, parent: Entity, tokens: &Tokens, forms: &mut Forms) {
    let fields = vec![
        FieldSpec {
            name: "name".to_string(),
            label: "Name".to_string(),
            hint: "The record's name".to_string(),
            required: true,
            kind: FieldKind::Text,
        },
        FieldSpec {
            name: "count".to_string(),
            label: "Count".to_string(),
            hint: "An integer from 1 to 9".to_string(),
            required: true,
            kind: FieldKind::Integer {
                minimum: Some(1),
                maximum: Some(9),
            },
        },
        FieldSpec {
            name: "acknowledge".to_string(),
            label: "Acknowledge the note".to_string(),
            hint: String::new(),
            required: false,
            kind: FieldKind::Boolean,
        },
        FieldSpec {
            name: "mode".to_string(),
            label: "Mode".to_string(),
            hint: "Choose one".to_string(),
            required: true,
            kind: FieldKind::Enum {
                options: vec!["fast".to_string(), "slow".to_string()],
            },
        },
    ];
    form::spawn_form(
        commands,
        parent,
        tokens,
        forms,
        FormSpec {
            key: "lab.form",
            fields,
            submit: "Submit".to_string(),
            notify: true,
            initial: Default::default(),
        },
    );
    let row = commands.spawn(style::row_node(tokens)).id();
    let destructive = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: "lab.destructive".to_string(),
            label: "Destructive submit".to_string(),
            kind: ButtonKind::Danger,
        },
    );
    commands.entity(parent).add_child(row);
    commands.entity(destructive).observe(
        |_activate: On<Activate>,
         mut commands: Commands,
         mut stack: ResMut<ModalStack>,
         theme: Res<Theme>| {
            confirm::open(
                &mut commands,
                &theme.tokens,
                &mut stack,
                ConfirmSpec {
                    key: "lab.confirm",
                    title: "Confirm the destructive action".to_string(),
                    body: "This write is destructive; it needs an approval id.".to_string(),
                    confirm: "Submit with approval".to_string(),
                    require_approval: true,
                    success: "destructive action approved".to_string(),
                },
            );
        },
    );
}

fn spawn_feedback_tab(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let row = commands.spawn(style::row_node(tokens)).id();
    let info = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: "lab.toast.info".to_string(),
            label: "Show toast".to_string(),
            kind: ButtonKind::Default,
        },
    );
    let refusal = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: "lab.toast.refusal".to_string(),
            label: "Show refusal".to_string(),
            kind: ButtonKind::Danger,
        },
    );
    let open_confirm = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: "lab.toast.confirm".to_string(),
            label: "Open confirm".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(parent).add_child(row);
    commands
        .entity(info)
        .observe(|_activate: On<Activate>, mut toasts: ResMut<Toasts>| {
            toasts.push(ToastKind::Info, "a toast from the shell");
        });
    commands
        .entity(refusal)
        .observe(|_activate: On<Activate>, mut toasts: ResMut<Toasts>| {
            toasts.push(
                ToastKind::Refusal,
                "The approval is stale; ask the owner for a new one.",
            );
        });
    commands.entity(open_confirm).observe(
        |_activate: On<Activate>,
         mut commands: Commands,
         mut stack: ResMut<ModalStack>,
         theme: Res<Theme>| {
            confirm::open(
                &mut commands,
                &theme.tokens,
                &mut stack,
                ConfirmSpec {
                    key: "lab.confirm",
                    title: "Confirm".to_string(),
                    body: "Confirm to continue.".to_string(),
                    confirm: "Confirm".to_string(),
                    require_approval: false,
                    success: "confirmed".to_string(),
                },
            );
        },
    );
}

fn spawn_input_tab(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    input::spawn_input(
        commands,
        parent,
        tokens,
        &InputSpec {
            key: "lab.input.first".to_string(),
            label: "First name".to_string(),
            hint: "Type, then Ctrl/Cmd+C to copy and Ctrl/Cmd+V to paste".to_string(),
            initial: String::new(),
            multiline: false,
        },
    );
    input::spawn_input(
        commands,
        parent,
        tokens,
        &InputSpec {
            key: "lab.input.note".to_string(),
            label: "Note".to_string(),
            hint: "Line breaks are allowed".to_string(),
            initial: String::new(),
            multiline: true,
        },
    );
}
