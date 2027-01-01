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

mod navigator;
pub(super) mod overview;
pub(super) use navigator::sync as sync_navigator;
mod records;

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::picking::{events::PointerClick, pointer::PointerButton};
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{Activate, ValueChange};
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::destinations::screens::{self, ScreenSpec};
use crate::destinations::state::{self, ArtefactsStatus, DescribeStatus, ReadStatus};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::table::{self, TableColumn, TableRowSpec, TableSpec};
use crate::ui::tokens::Tokens;

/// The screen panel's root.
#[derive(Component)]
pub struct ScreenRoot;

/// The most rows a read table draws. A read that answers with more is truncated here, and the
/// panel says so under the table ([`truncation_notice`]) — the dropped rows stay in the read
/// model and on the server, but the player is told, not left to infer a complete list.
const MAX_ROWS: usize = 60;

/// The notice under a truncated table: `Some("Showing 60 of 137")` when the read holds more
/// rows than [`MAX_ROWS`], and `None` while it fits. `total` is the row count taken BEFORE the
/// `.take`, so the number is the read's, not the table's.
fn truncation_notice(total: usize) -> Option<String> {
    (total > MAX_ROWS).then(|| format!("Showing {MAX_ROWS} of {total}"))
}

/// What a rebuild must not take from the player. `shell/inbox.rs` keeps the same three facts for
/// the mail panel; the destination screen keeps them because a poll landing mid-typing otherwise
/// costs the player their scroll position and the values they had typed.
#[derive(Debug, Default, PartialEq)]
pub(in crate::destinations) struct Preserved {
    /// The instance path the preserved state belongs to. A different path is a different screen:
    /// everything resets.
    open: Option<String>,
    /// The session it belongs to: text typed in one workspace never seeds another's form.
    session: Option<(String, String)>,
    /// Where the panel was scrolled (the root `ScrollPosition`'s y offset).
    scroll: f32,
    /// Typed values, by form key then field name.
    drafts: BTreeMap<String, BTreeMap<String, String>>,
}

impl Preserved {
    /// The drafts of one form, ready to seed a fresh widget.
    pub(in crate::destinations) fn drafts_for(&self, key: &str) -> BTreeMap<String, String> {
        self.drafts.get(key).cloned().unwrap_or_default()
    }

    /// Whether this state survives a rebuild onto `path`: the same instance in the same
    /// session, or none yet.
    fn keeps(&self, path: Option<&str>, session: Option<&(String, String)>) -> bool {
        self.open.as_deref() == path && self.session.as_ref() == session
    }
}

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

/// The control (and form) key of a screen action (`dest.action.<slug>`): the same leak-to-
/// `'static` slug as [`write_key`], over the action name rather than the route.
pub fn action_key(action: &str) -> &'static str {
    static_key(&format!("dest.action.{}", action_slug(action)))
}

/// The key segment an action name maps to (every non-alphanumeric character becomes `-`).
pub fn action_slug(action: &str) -> String {
    action
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect()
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
#[allow(clippy::too_many_arguments)]
pub(in crate::destinations) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    existing: Query<Entity, With<ScreenRoot>>,
    mut seen: ResMut<ScrollSeen>,
    inputs: Query<(&UiKey, &EditableText)>,
    focus: Res<bevy::input_focus::InputFocus>,
    mut forms: ResMut<Forms>,
    mut preserved: Local<Preserved>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut last_compact: Local<bool>,
    mut last: Local<(u64, usize, bool, &'static str, Option<String>)>,
) {
    let compact = style::compact_viewport(&windows, &scale);
    let revision = state::revision();
    let manifest = runtime::manifest_len();
    let open = state::is_open();
    // The session door is part of the panel's state: a boot, a tenant choice, a failed
    // manifest load or a rejected credential changes what the panel must draw without
    // touching the destination read model, so the status and its message are in the tuple
    // that wakes this system (otherwise a gate state would only repaint on the next read).
    let status = runtime::status().as_str();
    let error = runtime::error_message();
    // A door change is the player's answer (signed out → signed in, a tenant choice, a
    // rejected credential), so it repaints at once — the typing/read guards below protect a
    // form the session is not replacing.
    let door_moved = last.3 != status || last.4 != error;
    let stale = existing.is_empty() && open
        || !existing.is_empty() && !open
        || *last != (revision, manifest, open, status, error.clone())
        || theme.is_changed()
        || compact != *last_compact;
    if !stale {
        return;
    }
    // A refetch while the panel stands: rebuilding now would despawn the laid-out panel and
    // spawn it against an empty table, whose ScrollArea clamps the player's scroll to zero for
    // the load's duration — the rebuild that lands when the reads settle would then preserve
    // the clamp instead of the place (measured: the identity line returned to the top after
    // Refresh). Wait for the reads and rebuild once. The first open and a different screen
    // still rebuild at once: the loading panel is theirs to draw.
    let path = state::open_path();
    let session = runtime::session_key();
    // Two reasons not to rebuild onto the same screen while the player is mid-act: a read in
    // flight (the empty table clamps the scroll) and a field holding focus (the rebuild
    // despawns it, and the keystrokes after it land nowhere — measured: a convene title typed
    // between two stream ticks vanished). The panel waits; the next sync rebuilds once.
    let typing = focus.get().is_some_and(|entity| inputs.get(entity).is_ok());
    if !existing.is_empty()
        && preserved.keeps(path.as_deref(), session.as_ref())
        && !door_moved
        && (!state::reads_settled() || typing)
    {
        return;
    }
    *last_compact = compact;
    *last = (revision, manifest, open, status, error);
    // The player's place, read before the panel is torn down. A rebuild onto a different
    // instance is a different screen and keeps nothing; onto the same one it keeps the scroll
    // and the typed values.
    // The path is recorded even when nothing is kept. A screen opened for the first time has
    // nothing to preserve, but if its path is not written here the next rebuild compares an
    // empty `open` against the live path, reads every refetch as a different screen, and drops
    // the player's place — the one thing this struct exists to protect.
    let mut next = Preserved {
        open: path.clone(),
        session: session.clone(),
        ..Default::default()
    };
    if !door_moved && preserved.keeps(path.as_deref(), session.as_ref()) {
        // The tracker, not the live component: the wheel never bumps the revision that wakes
        // this sync, and a loading refetch clamps the ScrollArea to zero against the empty
        // table — the component at rebuild time is a clamp, not the player's place.
        next.scroll = seen.offset;
        next.drafts = drafts_of(&forms, &inputs);
        // A write that succeeded has been sent: its form starts clean, as the mail panel's does.
        if state::write_outcome().is_some_and(|outcome| outcome.ends_with(" succeeded")) {
            next.drafts.clear();
        }
    } else {
        // A different screen starts at the top, tracker included.
        seen.offset = 0.0;
    }
    // Same path: the panel root survives and only its body is rebuilt. Despawning the root
    // would take the ScrollArea with it, and a fresh spawn's clamp against an un-laid-out
    // content box pins the player's scroll to zero before the real content height exists —
    // the place the scenario promises to keep is lost on the rebuild, not on the refetch.
    let same_path = !existing.is_empty() && preserved.keeps(path.as_deref(), session.as_ref());
    *preserved = next;
    seen.pending_restore = true;
    seen.restore_frames = 0;
    let kept_root = existing.iter().next();
    if same_path {
        if let Some(root) = kept_root {
            commands.entity(root).despawn_children();
        }
    } else {
        for entity in &existing {
            commands.entity(entity).despawn();
        }
    }
    let Some(spec) = state::open_spec() else {
        return;
    };
    spawn(
        &mut commands,
        &theme.tokens,
        &spec,
        &mut forms,
        &preserved,
        kept_root.filter(|_| same_path),
        compact,
    );
}

/// The player's scroll offset, tracked every frame while the panel's content is laid out: the
/// wheel writes the ScrollArea's component, and a loading refetch clamps that component to zero
/// against the empty table. The tracker keeps the offset the player left, because `sync` runs
/// only on rebuilds and cannot see the wheel at all. Scheduled after `sync`: the rebuild spawns
/// with the tracked offset first, then this re-reads the fresh component.
#[derive(Resource, Default)]
pub(in crate::destinations) struct ScrollSeen {
    /// The offset the player left, read every settled frame.
    offset: f32,
    /// Set by a rebuild, held until the offset is re-written onto the panel once the reads
    /// settle. Between the two, the tracker must not read the component: the rebuild's own
    /// frames carry an un-laid-out content box, and the tracker would read a zero from that
    /// window back as the player's place (measured: 173 -> 0 across a rebuild).
    pending_restore: bool,
    /// Consecutive settled frames at zero on a box that overflows — a deliberate scroll to
    /// the top. A zero on a box that does not overflow is an un-laid-out frame, never the
    /// player's place.
    zero_streak: u8,
    /// Frames the restore has re-written the offset onto the panel, capped so a panel that
    /// can never hold it does not loop forever.
    restore_frames: u8,
}

pub(in crate::destinations) fn track_scroll(
    mut seen: ResMut<ScrollSeen>,
    roots: Query<(&ScrollPosition, &ComputedNode), With<ScreenRoot>>,
) {
    // The offset follows the panel, with one guard: a zero at zero counts only when the
    // content genuinely overflows the viewport. The rebuild's own frames — and the frames
    // before a fresh layout measures the re-spawned body — carry an empty or stale content
    // box, and a tracker that reads every settled frame takes a zero from one of those
    // windows back as the place the player left (measured: the offset fell to 0 across a
    // rebuild, and the restore then re-wrote the zero forever). Bevy 0.20 has no other
    // writer of this component on a focus change or a refetch: the wheel and the scrollbar
    // are the only inputs, so a zero on a box that does not overflow is never the player's.
    if !state::reads_settled() {
        return;
    }
    if let Some((position, computed)) = roots.iter().next() {
        let now = position.0.y;
        let overflowing =
            computed.content_size().y * computed.inverse_scale_factor > computed.size().y;
        if now == 0.0 && seen.offset > 0.0 {
            if overflowing {
                seen.zero_streak += 1;
                if seen.zero_streak < 2 {
                    return;
                }
            } else {
                return;
            }
        } else {
            seen.zero_streak = 0;
        }
        seen.offset = now;
    }
}

/// Re-writes the player's offset onto the panel once the reads settle: the rebuild, the loading
/// window and the focus change can each have pinned the component to zero in the meantime, and
/// the offset the player left is the one this keeps.
pub(in crate::destinations) fn restore_scroll(
    mut seen: ResMut<ScrollSeen>,
    mut roots: Query<&mut ScrollPosition, With<ScreenRoot>>,
) {
    if !seen.pending_restore || !state::reads_settled() {
        return;
    }
    // Re-write until the panel actually holds the offset: one write can land before the
    // layout pass measures the re-spawned body and be clamped away again. The frame cap
    // keeps a panel that can never hold it (content that fits) from looping forever.
    if let Ok(mut position) = roots.single_mut() {
        if position.y == seen.offset {
            seen.pending_restore = false;
        } else {
            position.y = seen.offset;
            seen.restore_frames += 1;
            if seen.restore_frames > 10 {
                seen.pending_restore = false;
            }
        }
    }
}

/// The typed values on screen, by form key then field name. Only the controls a form widget
/// registered are read, so the palette's and the lab's inputs are never swept up.
fn drafts_of(
    forms: &Forms,
    inputs: &Query<(&UiKey, &EditableText)>,
) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut drafts: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (key, text) in inputs.iter() {
        let Some((form, field)) = key.0.rsplit_once('.') else {
            continue;
        };
        if !forms.0.contains_key(form) {
            continue;
        }
        // `EditableText::value()` is platform-shaped — parley's `SplitString` on wasm, a
        // `String` natively — so read it the way `form.rs` reads it: through `to_string()`,
        // which both shapes carry. (Measured: the direct `is_empty()` native-checks green
        // and wasm-clippy-reds.)
        let value = text.value().to_string();
        if value.is_empty() {
            continue;
        }
        drafts
            .entry((*form).to_string())
            .or_default()
            .insert(field.to_string(), value);
    }
    drafts
}

/// The non-blank session notice stored on an ended session (#4430, #4766), if any.
fn notice_on(message: Option<String>) -> Option<String> {
    message.filter(|text| !text.trim().is_empty())
}

/// Whether a signed-out screen must show that notice instead of the guest tour. An expired
/// session carries `EXPIRED_NOTICE`, so it is never mistaken for a guest (#4766); an ordinary
/// sign-out stores no notice and falls back to the guest pages.
fn is_signed_out_notice(status: runtime::Status, notice: Option<&str>) -> bool {
    status == runtime::Status::SignedOut && notice.is_some_and(|text| !text.trim().is_empty())
}

pub(super) fn delivery_open() -> bool {
    state::open_spec().is_some_and(|s| {
        matches!(
            s.path.as_str(),
            "/portfolio"
                | "/portfolio/:programme_id"
                | "/programme"
                | "/projects"
                | "/projects/:project_id"
        )
    })
}

fn spawn(
    commands: &mut Commands,
    tokens: &Tokens,
    spec: &ScreenSpec,
    forms: &mut Forms,
    preserved: &Preserved,
    kept_root: Option<Entity>,
    compact: bool,
) {
    let root = kept_root.unwrap_or_else(|| {
        commands
            .spawn((
                ScreenRoot,
                crate::ui::render::widgets::scroll::CustomSurface,
                bevy::ui_widgets::ScrollArea,
                ScrollPosition(Vec2::new(0.0, preserved.scroll)),
                bevy::input_focus::tab_navigation::TabIndex(0),
                UiKey::new("dest.screen"),
                GlobalZIndex(40),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.),
                    right: px(0.),
                    top: px(0.),
                    bottom: px(0.),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(tokens.space[2]),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BackgroundColor(navigator::surface(tokens)),
                BorderColor::all(style::color(tokens.panel_border)),
            ))
            .id()
    });

    // Keep the existing ScrollArea on resize and only change its insets.
    let inset = if compact {
        tokens.space[1]
    } else {
        tokens.space[4]
    };
    commands
        .entity(root)
        .insert(BackgroundColor(navigator::surface(tokens)))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.padding = UiRect {
                bottom: px(24.),
                ..UiRect::horizontal(px(inset))
            };
        });
    let runtime_desk = matches!(spec.path.as_str(), "/operations" | "/platform");
    let header = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.,
                row_gap: Val::Px(tokens.space[0]),
                padding: UiRect::vertical(Val::Px(tokens.space[1])),
                border: UiRect::bottom(Val::Px(1.0)),
                ..style::row_node(tokens)
            },
            BorderColor::all(style::color(tokens.panel_border)),
            // The header stays pinned while the panel scrolls: Close and Refresh remain
            // reachable at any offset. Without it a scrolled panel pushes the header out of
            // the pointer band, and every Refresh click wheel-scrolls back to the top first —
            // the player's place is lost before the refetch even starts (measured: the #2147
            // diagnostic trace, `dest.screen` 34 -> 0 inside the click window).
            bevy::ui::IgnoreScroll(BVec2::new(true, true)),
            BackgroundColor(navigator::surface(tokens)),
            GlobalZIndex(41),
        ))
        .id();
    commands.entity(header).insert(UiKey::new("dest.header"));
    commands.entity(root).add_child(header);
    let mast = commands
        .spawn(Node {
            width: if compact { percent(100.) } else { Val::Auto },
            flex_grow: 1.,
            flex_basis: if compact { percent(100.) } else { px(0.) },
            min_width: px(0.),
            column_gap: px(14.),
            align_items: AlignItems::Center,
            ..default()
        })
        .id();
    commands.entity(header).add_child(mast);
    if !compact {
        let mark = commands
            .spawn(Node {
                column_gap: px(3.),
                height: px(34.),
                align_items: AlignItems::End,
                flex_shrink: 0.,
                ..default()
            })
            .id();
        commands.entity(mast).add_child(mark);
        for (height, tint) in [
            (16., tokens.accent),
            (33., tokens.sunset),
            (24., tokens.accent_secondary),
        ] {
            let bar = commands
                .spawn((
                    Node {
                        width: px(6.),
                        height: px(height),
                        border_radius: BorderRadius::all(px(2.)),
                        ..default()
                    },
                    BackgroundColor(style::color(tint)),
                ))
                .id();
            commands.entity(mark).add_child(bar);
        }
    }
    let title = style::spawn_line(commands, mast, tokens, TextRole::Title, &spec.title);
    commands.entity(title).insert((
        UiKey::new("dest.title"),
        crate::look::DisplayFont,
        Node {
            min_width: px(0.),
            width: percent(100.),
            flex_basis: px(0.),
            flex_grow: 1.,
            ..default()
        },
        TextLayout {
            linebreak: LineBreak::WordBoundary,
            ..default()
        },
    ));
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
            scope: route.scope,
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
    commands.entity(refresh).observe(|_: On<Activate>| {
        if delivery_open() {
            super::population::refresh();
        }
        state::refetch();
    });
    // The wall switcher stays reachable from inside a destination: it carries the current
    // record scope to another operating wall without leaving the deep link (#3658).
    let walls = button::spawn_button(
        commands,
        header,
        tokens,
        &ButtonSpec {
            key: "dest.walls".to_string(),
            label: "Walls".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(walls).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<crate::ui::render::widgets::modal::ModalStack>,
         mut panel: ResMut<crate::shell::walls::WallsPanelState>| {
            crate::shell::walls::toggle(&mut commands, &theme.tokens, &mut stack, &mut panel);
        },
    );

    let sections = navigator::launcher(commands, header, tokens);
    for button in [close, refresh, walls, sections] {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(move |mut n| {
                if compact {
                    n.min_height = px(44.);
                    n.flex_grow = 1.;
                    n.padding = UiRect::all(px(6.));
                }
            });
    }
    let identity = destination_line(spec, preserved.open.as_deref());
    let line = style::spawn_line(commands, root, tokens, TextRole::Eyebrow, identity);
    commands.entity(line).insert((
        UiKey::new("dest.identity"),
        TextColor(style::color(tokens.accent_secondary)),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    if !runtime_desk && !spec.lede.is_empty() {
        style::spawn_line(
            commands,
            root,
            tokens,
            TextRole::Subtitle,
            spec.lede.clone(),
        );
    }

    // The session gate: every state is rendered honestly, and nothing below — the note, the
    // reads, the writes, the console — is drawn until a signed-in session has its manifest.
    let status = runtime::status();
    // A notice stored on the ended session (#4430, #4766): the expiry sentence when a renewal
    // was refused, or another reason the sign-in failed. A signed-out page that carries one is
    // not a guest, and must never wear the demo label.
    let notice = notice_on(runtime::error_message());
    match status {
        runtime::Status::SignedIn if runtime::manifest_len() > 0 => {}
        runtime::Status::Booting => {
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                "Loading your session…".to_string(),
            );
            commands
                .entity(line)
                .insert(UiKey::new("dest.gate.booting"));
            return;
        }
        runtime::Status::SignedOut | runtime::Status::Error
            if state::is_demo() && !is_signed_out_notice(status, notice.as_deref()) =>
        {
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Label,
                "Demo data — sign in for your tenant".to_string(),
            );
            commands.entity(line).insert(UiKey::new("dest.demo.label"));
            let sign_in = button::spawn_button(
                commands,
                root,
                tokens,
                &ButtonSpec {
                    key: "dest.signin".to_string(),
                    label: "Sign in".to_string(),
                    kind: ButtonKind::Ghost,
                },
            );
            commands.entity(sign_in).observe(|_: On<Activate>| {
                runtime::sign_in();
            });
            crate::shell::showcase::launcher(commands, root, tokens, "dest.showcase", &spec.path);
            let params = state::open_params();
            if !super::demo::known(&spec.path, &params) {
                spawn_missing(commands, root, tokens, spec, &params);
                return;
            }
            if let Some((title, example)) = super::demo::brief::brief(&spec.path, &params) {
                let card = overview::card(commands, root, tokens, tokens.accent_secondary);
                style::spawn_line(commands, card, tokens, TextRole::Subtitle, title);
                style::spawn_line(commands, card, tokens, TextRole::Body, example);
            }
            if status == runtime::Status::Error {
                style::spawn_line(
                    commands,
                    root,
                    tokens,
                    TextRole::Hint,
                    "Offline. Only local examples are available.",
                );
            }
        }
        runtime::Status::TenantRequired => {
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Label,
                "Choose a tenant".to_string(),
            );
            commands.entity(line).insert(UiKey::new("dest.gate.tenant"));
            for m in runtime::memberships() {
                // The key carries the slug (the readable name); the click carries the id,
                // because `choose_tenant` re-checks the id against the caller's own rows
                // (#1546) and a slug is not an id.
                let slug = m.slug.clone();
                let id = m.id.clone();
                let name = if m.name.is_empty() {
                    m.slug.clone()
                } else {
                    m.name.clone()
                };
                let tenant = button::spawn_button(
                    commands,
                    root,
                    tokens,
                    &ButtonSpec {
                        key: format!("dest.tenant.{slug}"),
                        label: format!("{name} ({})", m.role),
                        kind: ButtonKind::Default,
                    },
                );
                commands.entity(tenant).observe(move |_: On<Activate>| {
                    runtime::choose_tenant(&id);
                });
            }
            return;
        }
        // An ended session that carries a notice — an expired session above all (#4766) —
        // says so on the open screen it lies over, and offers the way back in. The screen is
        // not the guest tour here: no demo label, no samples.
        runtime::Status::SignedOut if is_signed_out_notice(status, notice.as_deref()) => {
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Label,
                notice.clone().unwrap_or_default(),
            );
            commands.entity(line).insert(UiKey::new("dest.gate.error"));
            let sign_in = button::spawn_button(
                commands,
                root,
                tokens,
                &ButtonSpec {
                    key: "dest.signin".to_string(),
                    label: "Sign in".to_string(),
                    kind: ButtonKind::Primary,
                },
            );
            commands.entity(sign_in).observe(|_: On<Activate>| {
                runtime::sign_in();
            });
            return;
        }
        runtime::Status::Error | runtime::Status::SignedOut => {
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Label,
                runtime::error_message().unwrap_or_else(|| "The session failed.".to_string()),
            );
            commands.entity(line).insert(UiKey::new("dest.gate.error"));
            let retry = button::spawn_button(
                commands,
                root,
                tokens,
                &ButtonSpec {
                    key: "dest.retry".to_string(),
                    label: "Try again".to_string(),
                    kind: ButtonKind::Default,
                },
            );
            commands.entity(retry).observe(|_: On<Activate>| {
                runtime::boot();
            });
            let sign_in = button::spawn_button(
                commands,
                root,
                tokens,
                &ButtonSpec {
                    key: "dest.signin".to_string(),
                    label: "Sign in".to_string(),
                    kind: ButtonKind::Ghost,
                },
            );
            commands.entity(sign_in).observe(|_: On<Activate>| {
                runtime::sign_in();
            });
            return;
        }
        runtime::Status::NoWorkspace => {
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Label,
                "No workspace membership".to_string(),
            );
            commands
                .entity(line)
                .insert(UiKey::new("dest.gate.no-workspace"));
            let hint = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                "Your account is not a member of any workspace. Ask an administrator to add you, then sign in again.".to_string(),
            );
            commands
                .entity(hint)
                .insert(UiKey::new("dest.gate.no-workspace.detail"));
            let sign_out = button::spawn_button(
                commands,
                root,
                tokens,
                &ButtonSpec {
                    key: "dest.signout".to_string(),
                    label: "Sign out".to_string(),
                    kind: ButtonKind::Default,
                },
            );
            commands.entity(sign_out).observe(|_: On<Activate>| {
                runtime::sign_out();
            });
            return;
        }
        runtime::Status::SignedIn => {
            let who = runtime::principal_label().unwrap_or_else(|| "a signed-in user".to_string());
            let line = style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                format!(
                    "Signed in as {who}. Loading this workspace's actions — if nothing appears, sign in again or ask your administrator."
                ),
            );
            commands.entity(line).insert(UiKey::new("dest.gate.empty"));
            return;
        }
    }

    overview::sources(commands, root, tokens);
    super::programme::overview(commands, root, tokens, &spec.path);
    if let Some(note) = &spec.note {
        style::spawn_line(commands, root, tokens, TextRole::Body, note.clone());
    }

    // The screen's ordered action controls, and the open action's form under them. Drawn
    // before the storyboard/meetings/v1/v2 blocks so the actions stay together at the top. A
    // row action opens the same form, so the call also runs when only that form is open.
    if !spec.actions.is_empty() || state::action_state().is_some() {
        spawn_actions(commands, root, tokens, spec, forms, preserved);
    }

    if spec.path == "/search" {
        // The Search destination (#3547 BGG.7): one typed search.query read, grouped by arm.
        super::search::spawn(commands, root, tokens);
    } else if spec.path == "/projects/:project_id/wp/:card_id" {
        // The work-package gallery (#3586 BGG.9) and its review handoff (#3639 BGG.14–15):
        // story, scenarios, INVEST, evidence, approvals with decisions and seat delegations
        // from the screen's own settled reads.
        super::work_package::spawn(commands, root, tokens);
        super::handoff::spawn(commands, root, tokens);
    } else if spec.path == "/improve" || spec.path == "/evals/improvement" {
        // The Improve screen keeps its census reads, actions and write, and adds the Andon ->
        // coach -> Kata case chain and the Kata ledger (#3586 BGG.10).
        super::improve::spawn(commands, root, tokens);
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms, preserved);
        }
        for (index, read) in spec.reads.iter().enumerate() {
            spawn_read(commands, root, tokens, index, read, compact);
        }
    } else if spec.path == "/design/adm" || spec.path == "/architecture" {
        // The Architecture wall (#3665 BGG.18-19): grouped phases, artefacts, contracts,
        // waivers, reviews, organisation and board records from the screen's settled reads.
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms, preserved);
        }
        super::architecture::spawn(commands, root, tokens);
        for (index, read) in spec.reads.iter().enumerate() {
            spawn_read(commands, root, tokens, index, read, compact);
        }
    } else if is_storyboard(&spec.path) {
        // The storyboard destination (conveyor#1839): the board library and one board's
        // ordered panels and voice-over. The catalog still owns the two reads
        // (`storyboards.list`, `storyboards.get`); this path only decides what a settled read
        // draws, because the detail flattens scenes→panels and panels→vo_lines.
        spawn_storyboard(commands, root, tokens, spec);
    } else if spec.path == "/meetings" {
        // The Council overview (#3675 BGG.25): the meetings list plus the decision records,
        // ladder decisions and published minutes from the screen's settled reads.
        for (index, read) in spec.reads.iter().enumerate() {
            spawn_read(commands, root, tokens, index, read, compact);
        }
        super::council::spawn_overview(commands, root, tokens);
    } else if spec.path == "/meetings/:id" {
        super::meetings::panel::spawn_room(commands, root, tokens, forms);
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms, preserved);
        }
        super::council::spawn_meeting(commands, root, tokens, forms);
    } else if spec.path == "/projects/:project_id" {
        // The project wall (#3677 BGG.24): the write and the pre-existing project, programme
        // and WBS reads (the first three) draw as before; the appended baseline, register,
        // seat and RACI reads are rendered by the wall panel in its own sections, never
        // twice, while the state read dispatch keeps every read's screens.json index.
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms, preserved);
        }
        for (index, read) in spec.reads.iter().take(3).enumerate() {
            spawn_read(commands, root, tokens, index, read, compact);
        }
        super::project_wall::spawn(commands, root, tokens);
    } else if spec.sections.is_empty() {
        // The v1 path: the primary write, the runtime rack chain where the screen carries its
        // reads, then the read blocks.
        if runtime_desk {
            super::rack_chain::spawn(commands, root, tokens, compact);
        }
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms, preserved);
        }
        for (index, read) in spec.reads.iter().enumerate() {
            spawn_read(commands, root, tokens, index, read, compact);
        }
        // The portfolio and programme dashboards (#3672 BGG.20-21): the investment queue,
        // budget and capacity, timeline, benefits, metrics, stakeholders and organisation
        // grouped from the screen's settled reads.
        if spec.path == "/portfolio" {
            super::programme::spawn_portfolio(commands, root, tokens);
        } else if spec.path == "/portfolio/:programme_id" {
            super::programme::spawn_programme(commands, root, tokens);
        }
    } else {
        // The v2 path: the sections own the reads; the write (when present) follows them.
        let mut index = 0;
        for section in &spec.sections {
            match section {
                screens::Section::Table(read) => {
                    spawn_read(commands, root, tokens, index, read, compact);
                    index += 1;
                }
                screens::Section::Board(board) => {
                    crate::destinations::board::spawn_board(
                        commands,
                        root,
                        tokens,
                        forms,
                        preserved,
                        board,
                        index,
                        index + 1,
                    );
                    index += 2;
                }
            }
        }
        if spec.write.is_some() {
            spawn_write(commands, root, tokens, spec, forms, preserved);
        }
        if spec.path == "/board/:board_id" {
            // The board flow panel (#3676 BGG.22–23): lane WIP policy, flow and blocked
            // summaries, the board's coach queue and collaboration threads.
            super::board_flow::spawn(commands, root, tokens);
        }
    }

    if spec.console {
        spawn_console(commands, root, tokens, forms, preserved);
    }
    if !state::is_demo()
        && spec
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

// ── the screen's ordered action controls ──────────────────────────────────────────────────

/// Whether the server's meeting detail names the signed-in principal as the recorded chair.
/// The meeting room's chair-only action (`meetings.close`) is drawn only when this holds, so
/// a participant never sees the close control even with the grant (BGG.25, #3675).
fn meeting_chair_recorded() -> bool {
    let ReadStatus::Ready(detail) = state::read_status(0) else {
        return false;
    };
    let attendance: &[serde_json::Value] = detail
        .get("attendance")
        .and_then(serde_json::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let principal = runtime::with(|rt| rt.principal_id().map(str::to_owned));
    crate::model::council::recorded_chair(attendance, principal.as_deref())
}

/// A guest link to a record the samples do not hold: say so, and offer the list it belongs to.
fn spawn_missing(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    spec: &ScreenSpec,
    params: &BTreeMap<String, String>,
) {
    let line = style::spawn_line(
        commands,
        root,
        tokens,
        TextRole::Body,
        super::demo::missing(params),
    );
    commands
        .entity(line)
        .insert(UiKey::new("dest.demo.missing"));
    let list = super::demo::list_route(&spec.path);
    let back = button::spawn_button(
        commands,
        root,
        tokens,
        &ButtonSpec {
            key: "dest.demo.list".to_string(),
            label: "Back to the list".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(back)
        .observe(move |_: On<Activate>| navigate(&list));
}

/// Whether an action is available to draw. The demo answers the actions its store models, so
/// a demo action the store does not model already says so in its describe; a live session
/// answers with its manifest, so an ungranted action draws no control at all. `meetings.close`
/// is chair-only: the server's recorded chair seat is required beside the grant.
fn action_available(action: &str) -> bool {
    if action == "meetings.close" && !meeting_chair_recorded() {
        return false;
    }
    if state::is_demo() {
        super::demo::describe(action).is_some()
    } else {
        runtime::granted(action)
    }
}

/// The screen's ordered action row, and — when one is open — its form below the row.
///
/// Each control carries [`action_key`] (its button key and, when open, its form key); the
/// click opens the action by its index in `spec.actions`, so `plugin.rs` can submit the form
/// the panel drew. The form's fields are the describe's own, plus the approval id when the
/// action is destructive; its outcome line is the server's last sentence when there is one.
fn spawn_actions(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    spec: &ScreenSpec,
    forms: &mut Forms,
    preserved: &Preserved,
) {
    let available: Vec<(usize, &screens::ActionSpec)> = spec
        .actions
        .iter()
        .enumerate()
        .filter(|(_, action)| action_available(&action.action))
        .collect();
    // A row action opens the same form as a screen action, so the open form must draw even
    // when this screen has no screen-level actions of its own.
    if !available.is_empty() {
        let row = commands.spawn(overview::wrapping_row(tokens)).id();
        commands.entity(root).add_child(row);
        commands.entity(row).insert(UiKey::new("dest.actions"));
        for (index, action) in available {
            let control = button::spawn_button(
                commands,
                row,
                tokens,
                &ButtonSpec {
                    key: action_key(&action.action).to_string(),
                    label: action.label().to_string(),
                    kind: if action.destructive {
                        ButtonKind::Danger
                    } else {
                        ButtonKind::Default
                    },
                },
            );
            commands
                .entity(control)
                .observe(move |_: On<Activate>| state::action_open(index));
        }
    }
    let Some(open) = state::action_state() else {
        return;
    };
    let key = action_key(&open.spec.action);
    let section = overview::card(
        commands,
        root,
        tokens,
        if open.form.destructive {
            tokens.danger
        } else {
            tokens.accent
        },
    );
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        format!("Action · {}", open.spec.action),
    );
    commands
        .entity(section)
        .insert(UiKey::new("dest.open_action"));
    let mut fields = open.form.fields.clone();
    if open.form.destructive {
        fields.push(state::approval_field());
    }
    // The resolved prefill seeds the fields, not only the submit: a required id the player never
    // types (the row's own id) is filled in, so the widget's validation does not refuse the
    // record the click came from. What the player typed wins over it.
    let mut initial = prefill_initial(&open.input);
    initial.extend(preserved.drafts_for(key));
    form::spawn_form(
        commands,
        section,
        tokens,
        forms,
        FormSpec {
            key,
            fields,
            submit: open.spec.label().to_string(),
            notify: false,
            initial,
        },
    );
    if let Some(outcome) = &open.form.outcome {
        style::spawn_line(commands, section, tokens, TextRole::Hint, outcome.clone());
    }
    // The player can leave an action without submitting it (the same courtesy the board sheet
    // has); the form state is cleared, so the panel rebuilds without it.
    let close = button::spawn_button(
        commands,
        section,
        tokens,
        &ButtonSpec {
            key: "dest.action.close".to_string(),
            label: "Close".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(close).observe(|_: On<Activate>| {
        state::action_close();
    });
}

// ── the storyboard destination (conveyor#1839) ────────────────────────────────────────────

/// Whether a screen is one of the storyboard destination's two routes. The catalog carries
/// `/storyboards` and `/storyboards/:id` as separate rows, so the matched route — not a
/// `ctx.params` lookup — selects the library or the board. The detail's `$id` is resolved by
/// `screens::resolve_input` before `storyboards.get` is invoked.
fn is_storyboard(path: &str) -> bool {
    path == "/storyboards" || path == "/storyboards/:id"
}

/// The storyboard destination's panel.
fn spawn_storyboard(commands: &mut Commands, root: Entity, tokens: &Tokens, spec: &ScreenSpec) {
    if spec.path == "/storyboards" {
        spawn_storyboard_library(commands, root, tokens);
    } else {
        spawn_storyboard_detail(commands, root, tokens);
    }
}

/// The honest gate: the action is absent from the manifest, so the heading names it and no
/// control is drawn. The read model is `Denied`, and `state` issued no request for it.
fn spawn_storyboard_planned(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    heading: &str,
    hint: &str,
) {
    let line = style::spawn_line(commands, root, tokens, TextRole::Label, heading.to_string());
    commands
        .entity(line)
        .insert(UiKey::new("dest.storyboards.planned"));
    style::spawn_line(commands, root, tokens, TextRole::Hint, hint.to_string());
}

fn spawn_storyboard_library(commands: &mut Commands, root: Entity, tokens: &Tokens) {
    if !state::is_demo() && !runtime::granted("storyboards.list") {
        spawn_storyboard_planned(
            commands,
            root,
            tokens,
            "Storyboards is planned",
            "storyboards.list is not in this role's manifest; the screen appears when the content family is granted.",
        );
        return;
    }
    match state::read_status(0) {
        ReadStatus::Idle => {
            style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                "waiting…".to_string(),
            );
        }
        ReadStatus::Loading => {
            style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                "reading storyboards.list…".to_string(),
            );
        }
        ReadStatus::Denied => {
            spawn_storyboard_planned(
                commands,
                root,
                tokens,
                "Storyboards is planned",
                "storyboards.list is not in this role's manifest; the screen appears when the content family is granted.",
            );
        }
        ReadStatus::Failed(message) => {
            let line = style::spawn_line(commands, root, tokens, TextRole::Body, message);
            commands
                .entity(line)
                .insert(UiKey::new("dest.storyboards.problem"));
        }
        ReadStatus::Ready(value) => {
            let items = screens::rows(&value);
            if items.is_empty() {
                style::spawn_line(
                    commands,
                    root,
                    tokens,
                    TextRole::Hint,
                    "No storyboard in this tenant yet. One is created through storyboards.create."
                        .to_string(),
                );
                return;
            }
            let rows: Vec<TableRowSpec> = items
                .iter()
                .take(MAX_ROWS)
                .map(|row| TableRowSpec {
                    cells: vec![
                        screens::cell(row, "key"),
                        screens::cell(row, "title"),
                        storyboard_brief(row.get("draft")),
                        storyboard_brief(row.get("approved")),
                    ],
                })
                .collect();
            let (table, _rows) = table::spawn_table(
                commands,
                root,
                tokens,
                &TableSpec {
                    key: static_key("dest.storyboards.library"),
                    columns: storyboard_columns(&["Key", "Title", "Draft", "Approved"]),
                    rows,
                    active: None,
                    height: 220.0,
                    row_actions: Vec::new(),
                    on_row_action: None,
                },
            );
            let _ = table;
            spawn_truncated(
                commands,
                root,
                tokens,
                items.len(),
                "dest.storyboards.library.truncated",
            );
            // The library's rows link the live version; a row without one is not a link (the JS
            // destination's `target ? <a> : <span>`). The detail route is written, so the
            // platform's `route_sync` opens it and history keeps the Back entry.
            for (index, row) in items.iter().take(MAX_ROWS).enumerate() {
                let Some(target) = storyboard_target(row) else {
                    continue;
                };
                let dest = format!("/storyboards/{target}");
                let open = button::spawn_button(
                    commands,
                    root,
                    tokens,
                    &ButtonSpec {
                        key: format!("dest.storyboards.open.{index}"),
                        label: format!("Open {}", screens::cell(row, "key")),
                        kind: ButtonKind::Ghost,
                    },
                );
                commands.entity(open).observe(move |_: On<Activate>| {
                    let route = runtime::route_now();
                    runtime::write_route(crate::platform::route::Route {
                        level: route.level,
                        room: route.room,
                        scope: route.scope,
                        dest: Some(dest.clone()),
                    });
                });
            }
        }
    }
}

fn spawn_storyboard_detail(commands: &mut Commands, root: Entity, tokens: &Tokens) {
    let back = button::spawn_button(
        commands,
        root,
        tokens,
        &ButtonSpec {
            key: "dest.storyboards.back".to_string(),
            label: "< All storyboards".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(back).observe(|_: On<Activate>| {
        let route = runtime::route_now();
        runtime::write_route(crate::platform::route::Route {
            level: route.level,
            room: route.room,
            scope: route.scope,
            dest: Some("/storyboards".to_string()),
        });
    });
    if !state::is_demo() && !runtime::granted("storyboards.get") {
        spawn_storyboard_planned(
            commands,
            root,
            tokens,
            "Not yet live",
            "storyboards.get is not in this principal's manifest",
        );
        return;
    }
    match state::read_status(0) {
        ReadStatus::Idle => {
            style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                "waiting…".to_string(),
            );
        }
        ReadStatus::Loading => {
            style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                "reading storyboards.get…".to_string(),
            );
        }
        ReadStatus::Denied => {
            spawn_storyboard_planned(
                commands,
                root,
                tokens,
                "Not yet live",
                "storyboards.get is not in this principal's manifest",
            );
        }
        ReadStatus::Failed(message) => {
            let line = style::spawn_line(commands, root, tokens, TextRole::Body, message);
            commands
                .entity(line)
                .insert(UiKey::new("dest.storyboards.problem"));
        }
        ReadStatus::Ready(board) => {
            let title = screens::cell(&board, "title");
            let key = screens::cell(&board, "key");
            let version = screens::cell(&board, "version");
            let status = screens::cell(&board, "status");
            let lock = screens::cell(&board, "lock_version");
            style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Label,
                format!("{title} · {key}"),
            );
            style::spawn_line(
                commands,
                root,
                tokens,
                TextRole::Hint,
                format!("v{version} · {status} · lock {lock}"),
            );
            let panels = storyboard_panels(&board);
            let rows: Vec<TableRowSpec> = panels
                .iter()
                .map(|(scene, panel)| TableRowSpec {
                    cells: vec![
                        scene.clone(),
                        screens::cell(panel, "action_description"),
                        format!(
                            "{} · {}",
                            screens::cell(panel, "shot_size"),
                            screens::cell(panel, "shot_number")
                        ),
                        format!("{} s", screens::cell(panel, "duration_seconds")),
                        storyboard_approved(panel),
                    ],
                })
                .collect();
            let (table, _rows) = table::spawn_table(
                commands,
                root,
                tokens,
                &TableSpec {
                    key: static_key("dest.storyboards.panels"),
                    columns: storyboard_columns(&[
                        "Scene", "Panel", "Shot", "Duration", "Approved",
                    ]),
                    rows,
                    active: None,
                    height: 260.0,
                    row_actions: Vec::new(),
                    on_row_action: None,
                },
            );
            let _ = table;
            let mut lines: Vec<&Value> = Vec::new();
            for (_, panel) in &panels {
                if let Some(items) = panel.get("vo_lines").and_then(Value::as_array) {
                    lines.extend(items.iter());
                }
            }
            if !lines.is_empty() {
                let rows: Vec<TableRowSpec> = lines
                    .iter()
                    .map(|line| TableRowSpec {
                        cells: vec![
                            screens::cell(line, "text"),
                            screens::cell(line, "seconds"),
                            screens::cell(line, "voice_pack"),
                            screens::cell(line, "speed"),
                        ],
                    })
                    .collect();
                let (table, _rows) = table::spawn_table(
                    commands,
                    root,
                    tokens,
                    &TableSpec {
                        key: static_key("dest.storyboards.vo"),
                        columns: storyboard_columns(&[
                            "Voice-over",
                            "Seconds",
                            "Voice pack",
                            "Speed",
                        ]),
                        rows,
                        active: None,
                        height: 220.0,
                        row_actions: Vec::new(),
                        on_row_action: None,
                    },
                );
                let _ = table;
            }
            // The review's write controls (conveyor#1904): approve, move, save and audition,
            // drawn only for the actions this principal's manifest grants.
            spawn_storyboard_writes(commands, root, tokens, &board, &panels);
        }
    }
}

/// Equal-width columns, the JS tables' own layout (`100 / columns`).
fn storyboard_columns(labels: &[&str]) -> Vec<TableColumn> {
    let width = 100.0 / labels.len() as f32;
    labels
        .iter()
        .map(|label| TableColumn {
            label: (*label).to_string(),
            width,
        })
        .collect()
}

/// The JS destination's `brief`: `v<version> · <status>` for a draft/approved pointer, else an
/// em dash. The library row carries objects (`draft`, `approved`), not flat columns.
fn storyboard_brief(brief: Option<&Value>) -> String {
    let Some(brief) = brief.filter(|value| value.is_object()) else {
        return "—".to_string();
    };
    let version = brief.get("version").and_then(Value::as_i64);
    let status = brief.get("status").and_then(Value::as_str);
    match (version, status) {
        (Some(version), Some(status)) => format!("v{version} · {status}"),
        _ => "—".to_string(),
    }
}

/// The board id a library row opens: its draft, else its approved version (the JS
/// destination's `row.draft?.id ?? row.approved?.id`).
fn storyboard_target(row: &Value) -> Option<String> {
    ["draft", "approved"].iter().find_map(|key| {
        row.get(*key)
            .and_then(|brief| brief.get("id"))
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
    })
}

/// The board's panels in scene order, with the scene title: the JS destination's
/// `for scene of board.scenes { for panel of scene.panels }` flattening.
fn storyboard_panels(board: &Value) -> Vec<(String, &Value)> {
    let mut out = Vec::new();
    let Some(scenes) = board.get("scenes").and_then(Value::as_array) else {
        return out;
    };
    for scene in scenes {
        let title = screens::cell(scene, "title");
        if let Some(panels) = scene.get("panels").and_then(Value::as_array) {
            for panel in panels {
                out.push((title.clone(), panel));
            }
        }
    }
    out
}

/// The panel's approval cell: the JS destination's `panel.approved_by ? "approved" : "—"`,
/// naming the approver when the view carries one (the issue's SB.2 asks to see it).
fn storyboard_approved(panel: &Value) -> String {
    match panel.get("approved_by") {
        Some(Value::String(approver)) if !approver.is_empty() => {
            format!("approved · {approver}")
        }
        _ => "—".to_string(),
    }
}

/// The identity line: the census room, the owner, and **the route the player is on**. A
/// parameterised destination names the concrete instance (`/card/7c9e…`), not the template
/// (`/card/:card_id`) — the header is how the player tells two records of one route apart, and
/// the template tells them nothing.
/// The notice under a table the read outgrew: nothing while the read fits, and
/// `Showing 60 of 137` when it does not. The count is the read's, taken before the `.take`.
fn spawn_truncated(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    total: usize,
    key: &str,
) {
    let Some(notice) = truncation_notice(total) else {
        return;
    };
    let line = style::spawn_line(commands, parent, tokens, TextRole::Hint, notice);
    commands.entity(line).insert(UiKey::new(key.to_string()));
}

fn destination_line(spec: &ScreenSpec, instance: Option<&str>) -> String {
    let census = crate::destinations::registry::load();
    let row = crate::destinations::registry::find(&census, &spec.path);
    let route = instance
        .filter(|path| !path.is_empty())
        .unwrap_or(&spec.path);
    let mut parts = vec!["GEMBA WALK".to_string()];
    if let Some(row) = row {
        parts.push(row.room.to_uppercase());
    }
    parts.push(route.to_owned());
    parts.join(" · ")
}

fn spawn_read(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    index: usize,
    read: &screens::ReadSpec,
    compact: bool,
) {
    let heading = if read.title.is_empty() {
        if read.is_action() {
            read.action.clone()
        } else {
            read.get.clone().unwrap_or_default()
        }
    } else {
        read.title.clone()
    };
    let status = state::read_status(index);
    let block = overview::read_card(commands, root, tokens, index, &heading, &status);
    commands
        .entity(block)
        .insert(navigator::Source(index, heading.clone()));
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
                format!("Your role does not grant {}.", read.action),
            );
        }
        ReadStatus::Failed(message) => {
            let line = style::spawn_line(commands, block, tokens, TextRole::Body, message);
            commands
                .entity(line)
                .insert(UiKey::new(format!("dest.read.{index}.problem")));
        }
        ReadStatus::Ready(value) => {
            if read.action == "meetings.list" {
                super::meetings::panel::spawn_list(commands, block, tokens, &value);
                return;
            }
            let rows = read.table_rows(&value);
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
            if rows.len() > 3 {
                navigator::browse(commands, block, tokens, index);
            }
            let filters = overview::distribution(commands, block, tokens, index, read, &rows);
            let columns = records::columns(read);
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
            // The route each row opens, computed before the rows exist so the observer can own a
            // plain String and the table widget stays unaware of navigation.
            let row_routes: Vec<Option<String>> = rows
                .iter()
                .take(MAX_ROWS)
                .map(|row| {
                    read.row_route
                        .as_deref()
                        .and_then(|template| screens::row_route_for(template, row))
                })
                .collect();
            // Each row's action cell: one control per row action the read names. The widget
            // keys the drawn button `dest.row.<read>.<cell>.<row>.<slug>` and hands the pair
            // back through the callback, so a click lands on this read's own action.
            // The key's cell index is the drawn ordinal, so a filtered-out grant never leaves a
            // gap; the callback keeps the spec's own index, which is what `row_action_open` looks
            // up, and what must stay stable when another action is ungranted.
            let row_actions: Vec<table::RowActionCell> = read
                .row_actions
                .iter()
                .enumerate()
                .filter(|(_, row_action)| action_available(&row_action.action))
                .enumerate()
                .map(
                    |(cell_index, (action_index, row_action))| table::RowActionCell {
                        label: row_action.label.clone(),
                        key: format!("dest.row.{index}.{cell_index}"),
                        action_index,
                        slug: action_slug(&row_action.action),
                    },
                )
                .collect();
            let row_action = std::sync::Arc::new(move |row_index: usize, action_index: usize| {
                state::row_action_open(index, row_index, action_index);
            }) as std::sync::Arc<dyn Fn(usize, usize) + Send + Sync>;
            let (table, row_entities) = records::spawn(
                commands,
                block,
                tokens,
                &TableSpec {
                    key: static_key(&format!("dest.read.{index}.table")),
                    columns,
                    rows: table_rows,
                    active: None,
                    height: 220.0,
                    row_actions,
                    on_row_action: Some(row_action),
                },
                compact,
            );
            overview::bind_filters(commands, filters, table, &row_entities);
            spawn_truncated(
                commands,
                block,
                tokens,
                rows.len(),
                &format!("dest.read.{index}.truncated"),
            );
            // A row that names a record opens it. The observer sits on the row, not on a cell, so
            // a click anywhere in the row lands — the event reaches the row from the deepest hit,
            // exactly as the map's clickable plan does.
            for (entity, route) in row_entities.iter().zip(row_routes.iter()) {
                let Some(path) = route.clone() else {
                    continue;
                };
                commands
                    .entity(*entity)
                    .observe(move |mut click: On<PointerClick>| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        click.propagate(false);
                        navigate(&path);
                    });
            }
        }
    }
}

/// Sends the player to a destination route. The same three lines the meeting list uses; it lives
/// here because the meeting panel is wasm-only and this screen is not.
fn navigate(path: &str) {
    let mut route = runtime::route_now();
    route.dest = Some(path.to_string());
    runtime::write_route(route);
}

fn spawn_write(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    spec: &ScreenSpec,
    forms: &mut Forms,
    preserved: &Preserved,
) {
    let Some(write) = &spec.write else {
        return;
    };
    if !state::is_demo() && !runtime::granted(&write.action) {
        let notice = style::spawn_line(
            commands,
            root,
            tokens,
            TextRole::Hint,
            format!("{} · Requires additional permissions", write.label),
        );
        commands.entity(notice).insert(UiKey::new("dest.write"));
        return;
    }
    let section = overview::card(commands, root, tokens, tokens.accent);
    commands.entity(section).insert(UiKey::new("dest.write"));
    style::spawn_line(commands, section, tokens, TextRole::Subtitle, &write.label);
    style::spawn_line(commands, section, tokens, TextRole::Hint, &write.action);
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
                    // The player's place: what they had typed survives a rebuild onto this same
                    // screen, so a poll landing mid-word costs them nothing.
                    initial: preserved.drafts_for(write_key(&spec.path)),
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
    let storyboard = state::with(|state| state.storyboard_outcome.clone());
    for (key, mut text, mut colour, mut node) in &mut lines {
        let value = match key.0.as_str() {
            "dest.write.outcome" => write.clone(),
            "dest.console.outcome" => console.clone(),
            "dest.artefact.outcome" => artefact.clone(),
            "dest.board.outcome" => board.clone(),
            "storyboard-write-error" => storyboard.clone(),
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

fn spawn_console(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    preserved: &Preserved,
) {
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
                    initial: preserved.drafts_for(console_key()),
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

// ── the storyboard review's write controls (conveyor#1904) ──────────────────────────────────

/// The review controls: approve one panel, move it up/down through the board, and edit or
/// audition a panel's voice-over. Every control is drawn only when the manifest grants its
/// action; a submit goes through the platform bridge. The typed text/seconds/speed live in the
/// `EditableText` controls (as the board form's do) and are read when the button fires, so a
/// refusal never rebuilds the panel and never clears them. The one outcome line is
/// `storyboard-write-error`: the server's sentence verbatim on a refusal, a short line otherwise.
fn spawn_storyboard_writes(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    board: &Value,
    panels: &[(String, &Value)],
) {
    let board_id = board
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if board_id.is_empty() || panels.is_empty() {
        return;
    }
    let approve = runtime::granted("storyboards.approve");
    let reorder = runtime::granted("storyboards.reorder");
    let save = runtime::granted("vo_lines.set");
    let audition = runtime::granted("produce.speech");
    if !(approve || reorder || save || audition) {
        return;
    }
    // The board's panels as `storyboards.reorder`'s compare-and-swap pairs, in read order.
    let order: Vec<(String, i64)> = panels
        .iter()
        .filter_map(|(_, panel)| {
            let id = panel.get("id").and_then(Value::as_str)?.to_string();
            let lock = panel
                .get("lock_version")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            Some((id, lock))
        })
        .collect();
    let last = panels.len().saturating_sub(1);

    let section = commands
        .spawn((
            UiKey::new("dest.storyboards.writes"),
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
        "Review controls",
    );
    spawn_outcome_line(commands, section, tokens, "storyboard-write-error");

    for (index, (_, panel)) in panels.iter().enumerate() {
        let Some(panel_id) = panel.get("id").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        if panel_id.is_empty() {
            continue;
        }
        let voice_pack = first_voice_pack(panel);
        let block = commands
            .spawn((
                UiKey::new(format!("dest.storyboards.panel.{index}")),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(tokens.space[1]),
                    padding: UiRect::axes(Val::Px(tokens.space[1]), Val::Px(tokens.space[0])),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
            ))
            .id();
        commands.entity(section).add_child(block);
        style::spawn_line(
            commands,
            block,
            tokens,
            TextRole::Hint,
            format!(
                "Panel {index} · {}",
                screens::cell(panel, "action_description")
            ),
        );

        let controls = commands.spawn(style::row_node(tokens)).id();
        commands.entity(block).add_child(controls);
        if approve {
            let button = button::spawn_button(
                commands,
                controls,
                tokens,
                &ButtonSpec {
                    key: format!("panel-{index}-approve"),
                    label: "Approve".to_string(),
                    kind: ButtonKind::Default,
                },
            );
            let board = board_id.clone();
            let panel = panel_id.clone();
            commands.entity(button).observe(move |_: On<Activate>| {
                storyboard_approve(board.clone(), panel.clone());
            });
        }
        if reorder {
            let up = button::spawn_button(
                commands,
                controls,
                tokens,
                &ButtonSpec {
                    key: format!("panel-{index}-up"),
                    label: "Move up".to_string(),
                    kind: ButtonKind::Ghost,
                },
            );
            let up_board = board_id.clone();
            let up_order = order.clone();
            commands.entity(up).observe(move |_: On<Activate>| {
                if index > 0 {
                    storyboard_reorder(up_board.clone(), up_order.clone(), index, index - 1);
                }
            });
            let down = button::spawn_button(
                commands,
                controls,
                tokens,
                &ButtonSpec {
                    key: format!("panel-{index}-down"),
                    label: "Move down".to_string(),
                    kind: ButtonKind::Ghost,
                },
            );
            let down_board = board_id.clone();
            let down_order = order.clone();
            commands.entity(down).observe(move |_: On<Activate>| {
                if index < last {
                    storyboard_reorder(down_board.clone(), down_order.clone(), index, index + 1);
                }
            });
        }

        // The voice-over fields: the values the save/audition read at click time. All are
        // single-line controls (the e2e selects-then-types), so the typed text is the whole value.
        // They are seeded from the panel's saved line: an editor that opens empty beside a line
        // the read just delivered invites the reviewer to overwrite it with a fragment, and a
        // save then stores the fragment. The last written line is the one the editor shows.
        let saved_line = panel
            .get("vo_lines")
            .and_then(Value::as_array)
            .and_then(|lines| lines.last());
        let number = |v: Option<&Value>| match v.and_then(Value::as_f64) {
            Some(n) => format!("{n}"),
            None => String::new(),
        };
        let saved_text = saved_line
            .and_then(|l| l.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let saved_seconds = number(saved_line.and_then(|l| l.get("seconds")));
        let saved_speed = number(saved_line.and_then(|l| l.get("speed")));
        let mut text_control = None;
        if save || audition {
            let (_, control) = input::spawn_input(
                commands,
                block,
                tokens,
                &InputSpec {
                    key: format!("vo-{index}-text"),
                    label: "Voice-over text".to_string(),
                    hint: String::new(),
                    initial: saved_text,
                    multiline: false,
                },
            );
            text_control = Some(control);
        }
        let mut seconds_control = None;
        let mut speed_control = None;
        if save {
            let (_, control) = input::spawn_input(
                commands,
                block,
                tokens,
                &InputSpec {
                    key: format!("vo-{index}-seconds"),
                    label: "Seconds".to_string(),
                    hint: String::new(),
                    initial: saved_seconds,
                    multiline: false,
                },
            );
            seconds_control = Some(control);
            let (_, control) = input::spawn_input(
                commands,
                block,
                tokens,
                &InputSpec {
                    key: format!("vo-{index}-speed"),
                    label: "Speed (0.5–2.0)".to_string(),
                    hint: String::new(),
                    initial: saved_speed,
                    multiline: false,
                },
            );
            speed_control = Some(control);
        }

        let actions = commands.spawn(style::row_node(tokens)).id();
        commands.entity(block).add_child(actions);
        if save {
            let button = button::spawn_button(
                commands,
                actions,
                tokens,
                &ButtonSpec {
                    key: format!("vo-{index}-save"),
                    label: "Save".to_string(),
                    kind: ButtonKind::Primary,
                },
            );
            let panel = panel_id.clone();
            let voice_pack = voice_pack.clone();
            commands.entity(button).observe(
                move |_: On<Activate>, inputs: Query<&EditableText>| {
                    let read = |entity: Option<Entity>| {
                        entity
                            .and_then(|entity| inputs.get(entity).ok())
                            .map(|text| text.value().to_string())
                            .unwrap_or_default()
                    };
                    storyboard_save(
                        panel.clone(),
                        read(text_control),
                        read(seconds_control),
                        read(speed_control),
                        voice_pack.clone(),
                    );
                },
            );
        }
        if audition {
            let button = button::spawn_button(
                commands,
                actions,
                tokens,
                &ButtonSpec {
                    key: format!("vo-{index}-audition"),
                    label: "Audition".to_string(),
                    kind: ButtonKind::Ghost,
                },
            );
            commands.entity(button).observe(
                move |_: On<Activate>, inputs: Query<&EditableText>| {
                    let typed = text_control
                        .and_then(|entity| inputs.get(entity).ok())
                        .map(|text| text.value().to_string())
                        .unwrap_or_default();
                    storyboard_audition(typed);
                },
            );
        }
    }
}

/// The panel's first voice-over line's voice pack, when it has one (the save reuses it).
fn first_voice_pack(panel: &Value) -> Option<String> {
    panel
        .get("vo_lines")
        .and_then(Value::as_array)
        .and_then(|lines| lines.first())
        .and_then(|line| line.get("voice_pack"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Records the review's outcome; `paint_outcomes` paints it in place each frame.
fn set_storyboard_outcome(outcome: Option<String>) {
    state::with(|state| state.storyboard_outcome = outcome);
}

/// Sends one review action through the platform bridge. A success (and a stale `412`, whose
/// lock the panel no longer holds) refreshes the read; a refusal is kept verbatim.
fn run_storyboard_action(action: &'static str, input: Value, success: String, refresh: bool) {
    let Some(sent) = state::sent() else {
        return;
    };
    set_storyboard_outcome(None);
    spawn_local(async move {
        let result = runtime::invoke_action(action, input, None, None).await;
        if !sent.current() {
            return;
        }
        match result {
            Ok(_) => {
                state::with(|state| {
                    state.writes += 1;
                    state.storyboard_outcome = Some(success);
                });
                if refresh {
                    state::refetch();
                }
            }
            Err(problem) => {
                let stale = problem.status == 412;
                let message = problem.text();
                state::with(|state| state.storyboard_outcome = Some(message));
                if stale {
                    state::refetch();
                }
            }
        }
    });
}

/// Approves one panel of the draft (`storyboards.approve {id, panel_id}`).
fn storyboard_approve(board_id: String, panel_id: String) {
    let input = json!({ "id": board_id, "panel_id": panel_id });
    run_storyboard_action(
        "storyboards.approve",
        input,
        "storyboards.approve succeeded".to_string(),
        true,
    );
}

/// Reorders the board by swapping two adjacent panels and keeping every other panel in place.
fn storyboard_reorder(board_id: String, order: Vec<(String, i64)>, from: usize, to: usize) {
    if from >= order.len() || to >= order.len() {
        return;
    }
    let mut order = order;
    order.swap(from, to);
    let panels: Vec<Value> = order
        .iter()
        .map(|(id, lock_version)| json!({ "id": id, "lock_version": lock_version }))
        .collect();
    let input = json!({ "id": board_id, "panels": panels });
    run_storyboard_action(
        "storyboards.reorder",
        input,
        "storyboards.reorder succeeded".to_string(),
        true,
    );
}

/// Saves one panel's voice-over line. The text is sent exactly as typed (never trimmed or
/// normalised); seconds and speed are parsed as numbers; the voice pack is the panel's existing
/// first line's, or null when the panel has none.
fn storyboard_save(
    panel_id: String,
    text: String,
    seconds_raw: String,
    speed_raw: String,
    voice_pack: Option<String>,
) {
    let Some(seconds) = parse_number(&seconds_raw) else {
        set_storyboard_outcome(Some("seconds must be a number".to_string()));
        return;
    };
    let speed = match speed_raw.trim() {
        "" => None,
        raw => match raw.parse::<f64>() {
            Ok(value) => Some(value),
            Err(_) => {
                set_storyboard_outcome(Some("speed must be a number".to_string()));
                return;
            }
        },
    };
    let line = json!({
        "text": text,
        "seconds": seconds,
        "voice_pack": voice_pack,
        "speed": speed,
    });
    let input = json!({ "panel_id": panel_id, "lines": [line] });
    run_storyboard_action(
        "vo_lines.set",
        input,
        "vo_lines.set succeeded".to_string(),
        true,
    );
}

/// Auditions a line through `produce.speech` with only the first 240 characters: it never calls
/// `vo_lines.set`, so an audition writes no row.
fn storyboard_audition(text: String) {
    let preview: String = text.chars().take(240).collect();
    let input = json!({ "text": preview });
    run_storyboard_action(
        "produce.speech",
        input,
        "produce.speech succeeded".to_string(),
        false,
    );
}

/// Parses a typed numeric field (an empty or non-numeric string is `None`).
fn parse_number(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok()
}
/// The form's initial field values from a resolved action input: a string seeds as-is, a
/// number/bool/object/array seeds as its JSON text (the `/settings/admin` settings document is an
/// object, and the JSON editor needs its text — the board sheet's row prefill stringifies the
/// same way), and null seeds nothing.
fn prefill_initial(input: &Value) -> std::collections::BTreeMap<String, String> {
    input
        .as_object()
        .map(|map| {
            map.iter()
                .filter_map(|(field, value)| match value {
                    Value::String(text) => Some((field.clone(), text.clone())),
                    Value::Null => None,
                    other => Some((field.clone(), other.to_string())),
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(path: &str) -> ScreenSpec {
        serde_json::from_value(serde_json::json!({ "path": path, "title": "A screen" }))
            .expect("a screen spec with a path and a title")
    }

    /// P1.3: the header names the route the player is on. A parameterised destination shows the
    /// concrete instance, never the template it was matched from.
    #[test]
    fn the_header_names_the_instance_not_the_template() {
        let line = destination_line(&spec("/card/:card_id"), Some("/card/7c9e6577"));
        assert!(
            line.contains("/card/7c9e6577"),
            "the header must name the instance: {line}"
        );
        assert!(
            !line.contains(":card_id"),
            "the template must not reach the header: {line}"
        );
    }

    /// P1.3: with no instance open there is nothing to name but the route itself.
    #[test]
    fn the_header_falls_back_to_the_route() {
        let line = destination_line(&spec("/feedback"), None);
        assert!(line.contains("Destination · /feedback"), "{line}");
        // An empty instance is no instance.
        let line = destination_line(&spec("/feedback"), Some(""));
        assert!(line.contains("Destination · /feedback"), "{line}");
    }

    /// P1.3: the census facts still ride along with the instance.
    #[test]
    fn the_header_keeps_the_census_facts() {
        let census = crate::destinations::registry::load();
        let Some(row) = census.first() else {
            return;
        };
        let line = destination_line(&spec(&row.path), Some("/instance"));
        assert!(line.contains(&format!("{} room", row.room)), "{line}");
        assert!(line.contains(&format!("owner {}", row.owner)), "{line}");
    }

    /// P4.2: a read that fits draws no notice; a read that outgrows the table says how much of
    /// it is on screen.
    #[test]
    fn a_truncated_table_says_so() {
        assert_eq!(truncation_notice(MAX_ROWS), None);
        assert_eq!(truncation_notice(MAX_ROWS - 1), None);
        assert_eq!(truncation_notice(0), None);
        assert_eq!(
            truncation_notice(MAX_ROWS + 1),
            Some(format!("Showing {MAX_ROWS} of {}", MAX_ROWS + 1))
        );
        assert_eq!(
            truncation_notice(137),
            Some("Showing 60 of 137".to_string())
        );
    }

    /// P: an action's control key is the screen's slug of the action name (`dest.action.<slug>`),
    /// stable for the page's life because the form registry is keyed by `&'static str`.
    #[test]
    fn an_action_key_slugs_the_action() {
        assert_eq!(
            action_key("job.releases.publish"),
            "dest.action.job-releases-publish"
        );
        assert_eq!(action_key("cards.update"), "dest.action.cards-update");
        assert_eq!(action_key("cards.update"), action_key("cards.update"));
    }

    /// #4766: an expired session is a signed-out state with a notice, never the guest tour; a
    /// guest's sign-out and a blank message are not a notice.
    #[test]
    fn a_signed_out_notice_replaces_the_guest_tour() {
        let expired = Some("Your session expired — sign in again.");
        assert!(is_signed_out_notice(runtime::Status::SignedOut, expired));
        assert!(!is_signed_out_notice(runtime::Status::SignedOut, None));
        assert!(!is_signed_out_notice(
            runtime::Status::SignedOut,
            Some("  ")
        ));
        assert!(!is_signed_out_notice(runtime::Status::SignedIn, expired));
        assert!(!is_signed_out_notice(runtime::Status::Error, expired));
        assert_eq!(notice_on(None), None);
        assert_eq!(notice_on(Some(String::new())), None);
        assert_eq!(
            notice_on(expired.map(str::to_string)),
            expired.map(str::to_string)
        );
    }

    /// P4.1: preserved state belongs to one instance. A different open path keeps nothing.
    #[test]
    fn preserved_state_is_per_instance() {
        let mut preserved = Preserved::default();
        assert!(
            preserved.keeps(None, None),
            "an empty panel keeps its emptiness"
        );
        assert!(!preserved.keeps(Some("/card/a"), None));

        preserved.open = Some("/card/a".to_string());
        preserved.scroll = 240.0;
        preserved.drafts.insert(
            "dest.a.write".to_string(),
            [("title".to_string(), "half a word".to_string())].into(),
        );

        assert!(preserved.keeps(Some("/card/a"), None));
        assert!(!preserved.keeps(Some("/card/b"), None));
        let other = ("tenant-b".to_string(), "u-1".to_string());
        assert!(
            !preserved.keeps(Some("/card/a"), Some(&other)),
            "another session keeps nothing"
        );
        assert!(
            !preserved.keeps(None, None),
            "closing the screen keeps nothing"
        );
        assert_eq!(preserved.drafts_for("dest.a.write")["title"], "half a word");
        assert!(preserved.drafts_for("dest.b.write").is_empty());
    }

    #[test]
    fn a_resolved_object_prefill_seeds_the_json_field() {
        let initial = prefill_initial(&json!({
            "settings": {"theme": "warm", "limits": {"max": 3}},
            "id": "abc",
            "count": 2,
            "nothing": null,
        }));
        let settings: Value =
            serde_json::from_str(initial.get("settings").expect("the object prefill seeds"))
                .unwrap();
        assert_eq!(
            settings,
            json!({"theme": "warm", "limits": {"max": 3}}),
            "the settings document seeds as JSON text"
        );
        assert_eq!(initial.get("id").map(String::as_str), Some("abc"));
        assert_eq!(initial.get("count").map(String::as_str), Some("2"));
        assert!(!initial.contains_key("nothing"), "null seeds nothing");
    }
}
