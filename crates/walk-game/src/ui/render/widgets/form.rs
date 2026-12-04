//! Schema-driven forms (F-UI4): the field controls, the registry and the submit path.
//!
//! A form is a [`crate::ui::schema::FieldSpec`] list rendered with the widget families: text and
//! number fields are [`super::input`] controls, booleans are checkboxes (the widget's own
//! `checkbox_self_update` keeps `Checked`), enums are a list box. The submit button validates
//! through [`crate::ui::form::validate`]; a refusal shows every field error beside its field and
//! a refusal toast, verbatim. The last submitted object stays in the runtime for the caller
//! (the destinations part sends it through the platform bridge).

use std::collections::BTreeMap;

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::{Checked, Selected};
use bevy::ui_widgets::{Activate, Checkbox, ValueChange, checkbox_self_update};

use crate::ui::form::{self, FieldError, FieldValue};
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole, ascii};
use crate::ui::schema::{FieldKind, FieldSpec};
use crate::ui::tokens::Tokens;

use super::FormMarker;
use super::button::{ButtonKind, ButtonSpec, spawn_button};
use super::input::{InputSpec, spawn_input};
use super::list::{self, ListRowSpec, ListSpec};
use super::toast::{ToastKind, Toasts};

/// What a form asks for.
pub struct FormSpec {
    /// The form's stable key (`lab.form`); field keys are derived from it.
    pub key: &'static str,
    /// The fields, in display order.
    pub fields: Vec<FieldSpec>,
    /// The submit button's label.
    pub submit: String,
    /// Whether the widget toasts on validation (`{key}: submitted`). A screen that owns the
    /// submit — the destinations part — sets false and reports the server's outcome itself;
    /// toasting "submitted" before the server answered would claim more than the frame knows.
    pub notify: bool,
    /// The fields seeded with a held value (the board's row supplies the id and the row's own
    /// properties, so a sheet edits a record instead of asking the player to retype it).
    pub initial: std::collections::BTreeMap<String, String>,
}

/// One field's live controls.
pub struct FormSlot {
    /// The control that carries the value (the editable node, the checkbox, or the enum list).
    pub control: Entity,
    /// The error line under the field.
    pub error_line: Entity,
    /// The enum option rows, in order.
    pub options: Vec<Entity>,
}

/// A live form.
pub struct FormRuntime {
    /// The fields being asked for.
    pub fields: Vec<FieldSpec>,
    /// The controls per field name.
    pub slots: BTreeMap<String, FormSlot>,
    /// The last validation errors.
    pub errors: Vec<FieldError>,
    /// The last submitted object.
    pub submitted: Option<serde_json::Value>,
    /// Whether a submit is waiting for the validating system.
    pub pending: bool,
    /// How many submissions the form has seen.
    pub attempts: u32,
    /// Whether validation toasts (`FormSpec::notify`).
    pub notify: bool,
}

/// Every form, by key.
#[derive(Resource, Default)]
pub struct Forms(pub BTreeMap<&'static str, FormRuntime>);

impl Forms {
    /// The runtime for a form key.
    pub fn runtime(&self, key: &str) -> Option<&FormRuntime> {
        self.0.get(key)
    }

    /// Takes the validated object of a form (the caller owns the submit and reports the
    /// server's outcome); validation errors stay on the runtime so the field lines still paint.
    pub fn take_submitted(&mut self, key: &str) -> Option<serde_json::Value> {
        self.0
            .get_mut(key)
            .and_then(|runtime| runtime.submitted.take())
    }
}

/// An error line under one field.
#[derive(Component, Clone)]
pub struct FieldErrorLine {
    /// The form key.
    pub form: &'static str,
    /// The field name.
    pub field: String,
}

fn error_line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    form_key: &'static str,
    field: &str,
) -> Entity {
    let entity = commands
        .spawn((
            Text::new(String::new()),
            TextFont::from_font_size(tokens.font_hint),
            TextColor(style::color(tokens.danger)),
            TextLayout::default(),
            Node {
                width: Val::Percent(100.0),
                display: Display::None,
                ..default()
            },
            FieldErrorLine {
                form: form_key,
                field: field.to_string(),
            },
        ))
        .id();
    commands.entity(parent).add_child(entity);
    entity
}

/// Spawns a form as a child of `parent`, registers its runtime and returns the root.
pub fn spawn_form(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    spec: FormSpec,
) -> Entity {
    let key = spec.key;
    let root = commands
        .spawn((
            FormMarker,
            UiKey::new(key),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                ..default()
            },
        ))
        .id();
    let mut slots: BTreeMap<String, FormSlot> = BTreeMap::new();
    for field in &spec.fields {
        let control_key = format!("{key}.{}", field.name);
        let mut options = Vec::new();
        let control = match &field.kind {
            FieldKind::Boolean => {
                let row = commands
                    .spawn((Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(tokens.space[1]),
                        ..default()
                    },))
                    .id();
                let checkbox = commands
                    .spawn((
                        Checkbox,
                        UiKey::new(control_key.clone()),
                        TabIndex(0),
                        Node {
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(style::color(tokens.field)),
                        BorderColor::all(style::color(tokens.field_border)),
                    ))
                    .id();
                commands.entity(checkbox).observe(checkbox_self_update);
                let label = commands
                    .spawn((
                        Text::new(ascii(&field.label)),
                        TextFont::from_font_size(tokens.font_body),
                        TextColor(style::color(tokens.ink)),
                        TextLayout::default(),
                    ))
                    .id();
                commands.entity(row).add_child(checkbox);
                commands.entity(row).add_child(label);
                commands.entity(root).add_child(row);
                checkbox
            }
            FieldKind::Enum { options: values } => {
                style::spawn_line(commands, root, tokens, TextRole::Label, field.label.clone());
                let rows: Vec<ListRowSpec> = values
                    .iter()
                    .map(|value| ListRowSpec {
                        title: value.clone(),
                        subtitle: String::new(),
                    })
                    .collect();
                let (list_entity, row_entities) = list::spawn_list(
                    commands,
                    root,
                    tokens,
                    &ListSpec {
                        key: "form.enum",
                        rows,
                        active: None,
                        max_height: 132.0,
                    },
                );
                // The list key must be this field's, not the shared placeholder: the bridge
                // reads `values`/focus by key and two enum fields in one form must not collide.
                commands
                    .entity(list_entity)
                    .insert(UiKey::new(control_key.clone()));
                for (index, row) in row_entities.iter().enumerate() {
                    commands
                        .entity(*row)
                        .insert(UiKey::new(format!("{control_key}.option.{index}")));
                }
                let observer_rows = row_entities.clone();
                commands.entity(list_entity).observe(
                    move |change: On<ValueChange<Entity>>, mut commands: Commands| {
                        if let Some(index) =
                            observer_rows.iter().position(|row| *row == change.value)
                        {
                            list::select_row(
                                &mut commands,
                                list_entity,
                                &observer_rows,
                                Some(index),
                            );
                        }
                    },
                );
                options = row_entities;
                list_entity
            }
            _ => {
                let multiline = matches!(field.kind, FieldKind::LongText | FieldKind::Json);
                let (block, control) = spawn_input(
                    commands,
                    root,
                    tokens,
                    &InputSpec {
                        key: control_key.clone(),
                        label: field.label.clone(),
                        hint: field.hint.clone(),
                        initial: spec.initial.get(&field.name).cloned().unwrap_or_default(),
                        multiline,
                    },
                );
                let line = error_line(commands, block, tokens, key, &field.name);
                slots.insert(
                    field.name.clone(),
                    FormSlot {
                        control,
                        error_line: line,
                        options: Vec::new(),
                    },
                );
                continue;
            }
        };
        let line = error_line(commands, root, tokens, key, &field.name);
        slots.insert(
            field.name.clone(),
            FormSlot {
                control,
                error_line: line,
                options,
            },
        );
    }
    let submit = spawn_button(
        commands,
        root,
        tokens,
        &ButtonSpec {
            key: format!("{key}.submit"),
            label: spec.submit,
            kind: ButtonKind::Primary,
        },
    );
    commands
        .entity(submit)
        .observe(move |_activate: On<Activate>, mut forms: ResMut<Forms>| {
            if let Some(runtime) = forms.0.get_mut(key) {
                runtime.pending = true;
            }
        });
    commands.entity(parent).add_child(root);
    forms.0.insert(
        key,
        FormRuntime {
            fields: spec.fields,
            slots,
            errors: Vec::new(),
            submitted: None,
            pending: false,
            attempts: 0,
            notify: spec.notify,
        },
    );
    root
}

/// Validates every form that has a pending submit.
pub(crate) fn process(
    mut forms: ResMut<Forms>,
    inputs: Query<&EditableText>,
    checked: Query<&Checked>,
    selected: Query<(), With<Selected>>,
    mut toasts: ResMut<Toasts>,
) {
    for (key, runtime) in forms.0.iter_mut() {
        if !runtime.pending {
            continue;
        }
        runtime.pending = false;
        runtime.attempts += 1;
        let mut values: BTreeMap<String, FieldValue> = BTreeMap::new();
        for field in &runtime.fields {
            let Some(slot) = runtime.slots.get(&field.name) else {
                continue;
            };
            let value = match &field.kind {
                FieldKind::Boolean => FieldValue::Bool(checked.get(slot.control).is_ok()),
                FieldKind::Enum { .. } => FieldValue::Choice(
                    slot.options
                        .iter()
                        .position(|row| selected.get(*row).is_ok()),
                ),
                _ => FieldValue::Text(
                    inputs
                        .get(slot.control)
                        .map(|text| text.value().to_string())
                        .unwrap_or_default(),
                ),
            };
            values.insert(field.name.clone(), value);
        }
        match form::validate(&runtime.fields, &values) {
            Ok(object) => {
                runtime.submitted = Some(object);
                runtime.errors.clear();
                if runtime.notify {
                    toasts.push(ToastKind::Success, format!("{key}: submitted"));
                }
            }
            Err(errors) => {
                runtime.submitted = None;
                runtime.errors = errors;
                toasts.push(ToastKind::Refusal, format!("{key}: refused"));
            }
        }
    }
}

/// Shows or hides each field's error line from the runtime's errors.
pub(crate) fn paint_errors(
    theme: Res<Theme>,
    forms: Res<Forms>,
    mut lines: Query<(&FieldErrorLine, &mut Text, &mut TextColor, &mut Node)>,
) {
    for (line, mut text, mut colour, mut node) in &mut lines {
        let message = forms
            .0
            .get(line.form)
            .and_then(|runtime| runtime.errors.iter().find(|error| error.name == line.field))
            .map(|error| error.message)
            .unwrap_or_default();
        if text.0 != message {
            text.0 = message.to_string();
        }
        colour.0 = style::color(theme.tokens.danger);
        let display = if message.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
    }
}

/// Paints the checkbox surfaces from their `Checked` state.
pub(crate) fn paint_checkbox(
    theme: Res<Theme>,
    mut boxes: Query<(&mut BackgroundColor, Has<Checked>), With<Checkbox>>,
) {
    for (mut background, checked) in &mut boxes {
        background.0 = style::color(if checked {
            theme.tokens.accent
        } else {
            theme.tokens.field
        });
    }
}
