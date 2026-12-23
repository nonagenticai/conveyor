//! On-demand tenant drafts. Each dialog owns its reply slots, so a late
//! response cannot fill a different station's notebook or a reopened one.
use crate::destinations::plugin::PendingStationDestination;
use crate::model::{activity::CallReference, observations};
use crate::platform::runtime;
use crate::ui::render::{
    Theme,
    focus::UiKey,
    style::{self, TextRole},
    widgets::{
        button::{self, ButtonKind, ButtonSpec},
        form::{self, FormSpec, Forms},
        modal::{self, ModalSpec, ModalStack},
    },
};
use crate::ui::schema::{FieldKind, FieldSpec};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use wasm_bindgen_futures::spawn_local;

pub(super) const KEY: &str = "world.notebook";
const FORM: &str = "world.observation";
const WRITE: &str = "documents.compose";
type Session = (String, String);
type Reply<T> = Arc<Mutex<Option<Result<T, String>>>>;
struct Page {
    text: String,
    id: Option<String>,
    next: Option<String>,
    run: Option<String>,
    body: Option<String>,
    version: Option<i64>,
}

impl Page {
    fn message(text: impl Into<String>, next: Option<String>) -> Self {
        Self {
            text: text.into(),
            id: None,
            next,
            run: None,
            body: None,
            version: None,
        }
    }
}

/// What a freshly opened notebook starts with: a plain new note, an edit of the loaded
/// observation, or a round-summary draft naming the visited stops (#3527 BGG.3).
pub(super) enum Seed {
    None,
    Edit {
        id: String,
        version: i64,
        body: String,
    },
    Round(Vec<String>),
}

#[derive(Clone)]
pub(super) struct Source {
    pub call: CallReference,
    pub job: String,
}

impl Source {
    fn current(&self, room: &str) -> bool {
        runtime::granted("runs.list")
            && runtime::granted("tool_calls.list")
            && super::input::station_seat(room)
                .is_ok_and(|s| s.binding_id.as_ref() == Some(&self.job))
    }
}

fn readable() -> bool {
    runtime::granted("documents.list") && runtime::granted("documents.get")
}

#[derive(Component)]
pub(super) struct Notebook {
    room: String,
    station: String,
    session: Session,
    read: bool,
    write: bool,
    history: Entity,
    status: Entity,
    editor: Option<Entity>,
    latest: Option<Entity>,
    older: Option<Entity>,
    follow: Option<Entity>,
    unlink: Option<Entity>,
    current_id: Option<String>,
    following: bool,
    open_run: Option<Entity>,
    edit: Option<Entity>,
    summary: Option<Entity>,
    editing: Option<(String, i64)>,
    round_stops: Option<Vec<String>>,
    body: Option<String>,
    version: Option<i64>,
    run: Option<String>,
    source: Option<Source>,
    next: Option<String>,
    loading: Option<Reply<Page>>,
    saving: Option<Reply<()>>,
    retry: Option<runtime::DocumentDraft>,
}

impl Notebook {
    fn load(&mut self, cursor: Option<String>) {
        if !self.read {
            return;
        }
        let reply: Reply<Page> = default();
        self.loading = Some(reply.clone());
        self.next = None;
        let (room, session) = (self.room.clone(), self.session.clone());
        spawn_local(async move {
            let result = read_entry(&room, &session, cursor.as_deref()).await;
            *reply.lock().unwrap() = Some(result);
        });
    }
}

async fn read_entry(room: &str, session: &Session, cursor: Option<&str>) -> Result<Page, String> {
    let allowed = || runtime::session_key().as_ref() == Some(session) && readable();
    if !allowed() {
        return Err("Reopen the notebook.".into());
    }
    let list = runtime::invoke_action(
        "documents.list",
        observations::page(room, cursor),
        None,
        None,
    )
    .await
    .map_err(|p| p.line())?;
    let items = list["items"].as_array().ok_or("Unreadable notebook.")?;
    let Some(doc) = items.first() else {
        return Ok(Page::message("No observations at this station yet.", None));
    };
    let next = list["next_cursor"]
        .as_str()
        .filter(|s| !s.is_empty() && Some(*s) != cursor)
        .map(String::from);
    let Some(id) = observations::document_id(room, doc) else {
        return Ok(Page::message("This entry is unavailable.", next));
    };
    if !allowed() {
        return Err("Reopen the notebook.".into());
    }
    let detail = runtime::invoke_action("documents.get", json!({"id":id}), None, None)
        .await
        .map_err(|p| p.line())?;
    let Some(text) = observations::entry(room, id, &detail) else {
        return Ok(Page::message("This entry is unavailable.", next));
    };
    let mut page = Page::message(text, next);
    page.id = observations::uuid(id).then(|| id.to_owned());
    page.body = detail["body"].as_str().map(str::to_owned);
    page.version = detail["version"].as_i64();
    if observations::parent_id(&detail).is_some() {
        // Follow every validated generation of the chain, bounded to four earlier stops
        // and checked against the same station (#3527 BGG.3).
        let mut ancestors = BTreeMap::new();
        let mut seen = vec![id.to_owned()];
        let mut cursor = observations::parent_id(&detail).map(str::to_owned);
        while let Some(parent) = cursor {
            if seen.contains(&parent) || ancestors.len() >= 4 {
                break;
            }
            seen.push(parent.clone());
            if !allowed() {
                return Err("Reopen the notebook.".into());
            }
            let Ok(row) =
                runtime::invoke_action("documents.get", json!({"id": parent.clone()}), None, None)
                    .await
            else {
                break;
            };
            if observations::document_id(room, &row).as_deref() != Some(parent.as_str()) {
                break;
            }
            cursor = observations::parent_id(&row).map(str::to_owned);
            ancestors.insert(parent, row);
        }
        let chain = observations::thread(room, &detail, &ancestors);
        if chain.len() > 1 {
            page.text = chain
                .iter()
                .enumerate()
                .map(|(index, (_, entry))| {
                    if index == 0 {
                        format!("Follow-up · {entry}")
                    } else {
                        format!("Earlier observation\n{entry}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n\n");
        }
    }
    if let Some(link) = observations::reference(&detail) {
        page.text
            .push_str(&format!("\n\nReference · {}", link.label()));
        page.run = Some(link.run_id);
    }
    Ok(page)
}

pub(super) fn attach(commands: &mut Commands, button: Entity, room: String, station: String) {
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              mut forms: ResMut<Forms>| {
            if stack.top().is_some() {
                return;
            }
            open(
                &mut commands,
                &theme,
                &mut stack,
                &mut forms,
                &room,
                &station,
                None,
                Seed::None,
            );
        },
    );
}

pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    forms: &mut Forms,
    room: &str,
    station: &str,
    source: Option<Source>,
    seed: Seed,
) {
    let t = &theme.tokens;
    let panel = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: "Field notebook".into(),
            width: 520.,
        },
    );
    commands
        .entity(panel)
        .insert(ScrollArea)
        .entry::<Node>()
        .and_modify(|mut n| n.overflow = Overflow::scroll_y());
    style::spawn_line(commands, panel, t, TextRole::Eyebrow, station);
    let session = runtime::session_key();
    let read = session.is_some() && readable();
    let write = session.is_some() && runtime::granted(WRITE);
    let message = if session.is_none() {
        "Sign in to a workspace to use station observations."
    } else if read {
        "Loading observations..."
    } else {
        "Your role cannot read station observations."
    };
    let linked = source.is_some();
    let message = if let Some(source) = &source {
        format!(
            "Reference · {}\nOnly your note and this reference will be shared. Inputs and results stay in the ledger.",
            source.call.label()
        )
    } else {
        message.to_owned()
    };
    let history = style::spawn_line(commands, panel, t, TextRole::Body, message);
    commands.entity(history).insert((
        UiKey::new("world.notebook.entry"),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    let nav = commands
        .spawn(Node {
            column_gap: px(6),
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(panel).add_child(nav);
    let mut action = |key: &str, label: &str| {
        let e = button::spawn_button(
            commands,
            nav,
            t,
            &ButtonSpec {
                key: format!("{KEY}.{key}"),
                label: label.into(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(e).entry::<Node>().and_modify(|mut n| {
            n.min_height = px(44);
            n.flex_grow = 1.;
        });
        e
    };
    let latest = (read && !linked).then(|| action("latest", "Latest"));
    let older = (read && !linked).then(|| action("older", "Older"));
    let open_run =
        (read && !linked && runtime::granted("runs.get")).then(|| action("run", "Open run"));
    let follow = (read && write && !linked).then(|| action("follow", "Follow up"));
    let unlink = (read && write && !linked).then(|| action("unlink", "Remove link"));
    let edit = (read
        && write
        && !linked
        && runtime::granted("documents.update")
        && !matches!(&seed, Seed::Edit { .. }))
    .then(|| action("edit", "Edit"));
    let summary = (read && write && !linked && !matches!(&seed, Seed::Round(_)))
        .then(|| action("summary", "Round summary"));
    let close = action("close", if linked { "Back to calls" } else { "Close" });
    for (button, enabled) in [(follow, true), (unlink, false)] {
        let Some(button) = button else {
            continue;
        };
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
        commands.entity(button).observe(
            move |_: On<Activate>,
                  mut books: Query<&mut Notebook>,
                  mut lines: Query<&mut Text>,
                  mut nodes: Query<&mut Node>| {
                let Ok(mut book) = books.single_mut() else {
                    return;
                };
                if book.loading.is_some()
                    || book.saving.is_some()
                    || book.editor.is_none()
                    || book.current_id.is_none()
                {
                    return;
                }
                book.following = enabled;
                if let Ok(mut line) = lines.get_mut(book.status) {
                    line.0 = if enabled {
                        "Following up on the entry above. Save creates a separate workspace draft."
                    } else {
                        "Saving a new observation without a link."
                    }
                    .into();
                }
                for (id, show) in [
                    (book.follow, !enabled),
                    (book.unlink, enabled),
                    (latest, !enabled),
                    (book.older, !enabled && book.next.is_some()),
                    (
                        book.open_run,
                        !enabled && book.run.is_some() && runtime::granted("runs.get"),
                    ),
                ] {
                    if let Some(id) = id
                        && let Ok(mut n) = nodes.get_mut(id)
                    {
                        n.display = if show { Display::Flex } else { Display::None };
                    }
                }
            },
        );
    }
    if let Some(button) = edit {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
        commands.entity(button).observe(
            |_: On<Activate>,
             books: Query<&Notebook>,
             mut commands: Commands,
             theme: Res<Theme>,
             mut stack: ResMut<ModalStack>,
             mut forms: ResMut<Forms>| {
                let Ok(book) = books.single() else {
                    return;
                };
                if stack.top() != Some(KEY) || book.loading.is_some() || book.saving.is_some() {
                    return;
                }
                let (Some(id), Some(version), Some(body)) =
                    (book.current_id.clone(), book.version, book.body.clone())
                else {
                    return;
                };
                let (room, station) = (book.room.clone(), book.station.clone());
                modal::close_modal(&mut commands, &mut stack, KEY);
                open(
                    &mut commands,
                    &theme,
                    &mut stack,
                    &mut forms,
                    &room,
                    &station,
                    None,
                    Seed::Edit { id, version, body },
                );
            },
        );
    }
    if let Some(button) = summary {
        commands.entity(button).observe(
            |_: On<Activate>,
             books: Query<&Notebook>,
             round: Res<crate::model::round::Round>,
             mut commands: Commands,
             theme: Res<Theme>,
             mut stack: ResMut<ModalStack>,
             mut forms: ResMut<Forms>| {
                let Ok(book) = books.single() else {
                    return;
                };
                if stack.top() != Some(KEY)
                    || book.loading.is_some()
                    || book.saving.is_some()
                    || round.visited.is_empty()
                {
                    return;
                }
                let (room, station) = (book.room.clone(), book.station.clone());
                let stops = round.visited.clone();
                modal::close_modal(&mut commands, &mut stack, KEY);
                open(
                    &mut commands,
                    &theme,
                    &mut stack,
                    &mut forms,
                    &room,
                    &station,
                    None,
                    Seed::Round(stops),
                );
            },
        );
    }
    if let Some(button) = open_run {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
        commands.entity(button).observe(
            |_: On<Activate>,
             books: Query<&Notebook>,
             mut stack: ResMut<ModalStack>,
             mut commands: Commands,
             mut pending: ResMut<PendingStationDestination>| {
                if let Ok(book) = books.single()
                    && stack.top() == Some(KEY)
                    && runtime::session_key().as_ref() == Some(&book.session)
                    && readable()
                    && runtime::granted("runs.get")
                    && book.loading.is_none()
                    && let Some(id) = &book.run
                {
                    pending.0 = Some(format!("/runs/{id}"));
                    modal::close_modal(&mut commands, &mut stack, KEY);
                }
            },
        );
    }
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY)
        },
    );
    let Some(session) = session else {
        return;
    };
    if let (Some(latest), Some(older)) = (latest, older) {
        commands
            .entity(older)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
        for (control, back) in [(latest, false), (older, true)] {
            commands.entity(control).observe(
                move |_: On<Activate>, mut books: Query<&mut Notebook>| {
                    if let Ok(mut book) = books.single_mut()
                        && !book.following
                        && book.saving.is_none()
                        && book.loading.is_none()
                        && (!back || book.next.is_some())
                    {
                        let cursor = if back { book.next.take() } else { None };
                        book.load(cursor);
                    }
                },
            );
        }
    }
    let mut initial = BTreeMap::new();
    let (editing, round_stops, status_text) = match &seed {
        Seed::None => (
            None,
            None,
            if write {
                "Saves a draft in Documents. Workspace members with access can read it."
            } else {
                "Your role cannot add observations."
            },
        ),
        Seed::Edit { id, version, body } => {
            initial.insert("body".to_owned(), body.clone());
            (
                Some((id.clone(), *version)),
                None,
                "Editing this observation. Save updates the same workspace draft.",
            )
        }
        Seed::Round(stops) => {
            if let Ok(draft) = observations::round_summary(room, station, stops) {
                if let Some(body) = draft["body"].as_str() {
                    initial.insert("body".to_owned(), body.to_owned());
                }
            }
            (
                None,
                Some(stops.clone()),
                "Round summary draft. Save writes it as a station observation.",
            )
        }
    };
    let status = style::spawn_line(commands, panel, t, TextRole::Hint, status_text);
    commands
        .entity(status)
        .insert(UiKey::new("world.notebook.status"));
    let editor = write.then(|| {
        form::spawn_form(
            commands,
            panel,
            t,
            forms,
            FormSpec {
                key: FORM,
                fields: vec![FieldSpec {
                    name: "body".into(),
                    label: "What did you observe?".into(),
                    hint: "Up to 500 characters. Leave out secrets.".into(),
                    required: true,
                    kind: FieldKind::LongText,
                }],
                submit: if matches!(&seed, Seed::Edit { .. }) {
                    "Save changes".into()
                } else {
                    "Save observation".into()
                },
                notify: false,
                initial,
            },
        )
    });
    if let Some(slot) = forms.runtime(FORM).and_then(|f| f.slots.get("body")) {
        let mut field = commands.entity(slot.control);
        field
            .entry::<Node>()
            .and_modify(|mut n| n.min_height = px(94));
        field
            .entry::<TextLayout>()
            .and_modify(|mut layout| layout.linebreak = LineBreak::WordOrCharacter);
    }
    let mut book = Notebook {
        room: room.to_owned(),
        station: station.to_owned(),
        session,
        read,
        write,
        history,
        status,
        editor,
        latest,
        older,
        follow,
        unlink,
        open_run,
        edit,
        summary,
        editing,
        round_stops,
        body: None,
        version: None,
        current_id: None,
        following: false,
        run: None,
        source,
        next: None,
        loading: None,
        saving: None,
        retry: None,
    };
    if !linked {
        book.load(None);
    }
    commands.entity(panel).insert(book);
}

pub(super) fn sync(
    mut commands: Commands,
    mut stack: ResMut<ModalStack>,
    mut forms: ResMut<Forms>,
    mut books: Query<&mut Notebook>,
    mut lines: Query<&mut Text>,
    mut nodes: Query<&mut Node>,
) {
    if !stack.is_open(KEY) {
        forms.0.remove(FORM);
        return;
    }
    let Ok(mut book) = books.single_mut() else {
        return;
    };
    if runtime::session_key().as_ref() != Some(&book.session)
        || book.read != readable()
        || book.write != runtime::granted(WRITE)
        || book.source.as_ref().is_some_and(|s| !s.current(&book.room))
    {
        forms.0.remove(FORM);
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    let mut line = |e: Entity, s: String| {
        if let Ok(mut text) = lines.get_mut(e)
            && text.0 != s
        {
            text.0 = s;
        }
    };
    if let Some(reply) = book.loading.as_ref().and_then(|r| r.lock().unwrap().take()) {
        book.loading = None;
        let page = reply.unwrap_or_else(|e| Page::message(e, None));
        line(book.history, page.text);
        book.next = page.next;
        book.run = page.run;
        book.current_id = page.id;
        book.body = page.body;
        book.version = page.version;
        for (button, visible) in [
            (book.latest, true),
            (book.older, book.next.is_some()),
            (
                book.follow,
                book.editor.is_some() && book.current_id.is_some(),
            ),
            (book.unlink, false),
            (
                book.edit,
                book.editor.is_some()
                    && book.current_id.is_some()
                    && book.body.is_some()
                    && book.version.is_some()
                    && runtime::granted("documents.update"),
            ),
            (
                book.open_run,
                book.run.is_some() && runtime::granted("runs.get"),
            ),
        ] {
            if let Some(button) = button
                && let Ok(mut n) = nodes.get_mut(button)
            {
                n.display = if visible {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        }
    }
    if book.loading.is_some() {
        line(book.history, "Loading observations...".into());
    }
    let Some(editor) = book.editor else {
        return;
    };
    if let Some(reply) = book.saving.as_ref().and_then(|r| r.lock().unwrap().take()) {
        book.saving = None;
        match reply {
            Ok(()) => {
                forms.0.remove(FORM);
                commands.entity(editor).despawn();
                book.editor = None;
                book.following = false;
                book.editing = None;
                book.round_stops = None;
                for button in [book.follow, book.unlink].into_iter().flatten() {
                    if let Ok(mut node) = nodes.get_mut(button) {
                        node.display = Display::None;
                    }
                }
                book.retry = None;
                line(
                    book.status,
                    "Saved to workspace Documents as a draft.".into(),
                );
                if book.source.is_none() {
                    book.load(None);
                }
                return;
            }
            Err(e) => {
                line(book.status, e);
                if let Ok(mut n) = nodes.get_mut(editor) {
                    n.display = Display::Flex;
                }
            }
        }
    }
    if let Some(input) = forms.take_submitted(FORM)
        && book.saving.is_none()
        && book.write
    {
        let text = input["body"].as_str().unwrap_or_default();
        if let Some((id, version)) = book.editing.clone() {
            let payload = match observations::edit_payload(&id, version, text) {
                Ok(payload) => payload,
                Err(e) => {
                    line(book.status, e.into());
                    return;
                }
            };
            let reply: Reply<()> = default();
            book.saving = Some(reply.clone());
            let session = book.session.clone();
            let room = book.room.clone();
            if let Ok(mut n) = nodes.get_mut(editor) {
                n.display = Display::None;
            }
            line(book.status, "Saving observation...".into());
            spawn_local(async move {
                if runtime::session_key() != Some(session) || !runtime::granted("documents.update")
                {
                    *reply.lock().unwrap() =
                        Some(Err("The station changed. Reopen this notebook.".into()));
                    return;
                }
                let result =
                    runtime::invoke_action("documents.update", payload, Some(version), None)
                        .await
                        .map_err(|p| p.line())
                        .and_then(|doc| {
                            observations::document_id(&room, &doc)
                                .map(|_| ())
                                .ok_or_else(|| {
                                    "Save unconfirmed. Check Documents before retrying.".into()
                                })
                        });
                *reply.lock().unwrap() = Some(result);
            });
            return;
        }
        let draft = match &book.source {
            _ if book.round_stops.is_some() => observations::round_summary(
                &book.room,
                &book.station,
                book.round_stops.as_deref().unwrap_or_default(),
            ),
            Some(source) => observations::linked(&book.room, &book.station, text, &source.call),
            None if book.following => observations::follow_up(
                &book.room,
                &book.station,
                text,
                book.current_id.as_deref().unwrap_or_default(),
            ),
            None => observations::compose(&book.room, &book.station, text),
        };
        let body = match draft {
            Ok(body) => body,
            Err(e) => {
                line(book.status, e.into());
                return;
            }
        };
        let parent = observations::parent_id(&body).map(str::to_owned);
        let draft = book
            .retry
            .take()
            .filter(|d| d.input == body)
            .unwrap_or_else(|| runtime::DocumentDraft::new(body));
        book.retry = Some(draft.clone());
        let reply: Reply<()> = default();
        book.saving = Some(reply.clone());
        let session = book.session.clone();
        let room = book.room.clone();
        if let Ok(mut n) = nodes.get_mut(editor) {
            n.display = Display::None;
        }
        line(book.status, "Saving observation...".into());
        let source = book.source.clone();
        spawn_local(async move {
            if runtime::session_key() != Some(session)
                || !runtime::granted(WRITE)
                || source.as_ref().is_some_and(|s| !s.current(&room))
            {
                *reply.lock().unwrap() =
                    Some(Err("The station changed. Reopen this notebook.".into()));
                return;
            }
            let result = draft
                .save()
                .await
                .map_err(|p| {
                    if p.status == 0 || p.status >= 500 {
                        "Save unconfirmed. Retry unchanged here or check Documents.".to_owned()
                    } else {
                        p.line()
                    }
                })
                .and_then(|doc| {
                    observations::document_id(&room, &doc)
                        .filter(|_| {
                            observations::parent_id(&doc) == parent.as_deref()
                                && observations::reference(&doc).as_ref()
                                    == source.as_ref().map(|s| &s.call)
                        })
                        .map(|_| ())
                        .ok_or_else(|| "Save unconfirmed. Check Documents before retrying.".into())
                });
            *reply.lock().unwrap() = Some(result);
        });
    }
}
