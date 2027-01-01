//! The bridge panel (F-UI6): what the session is, what the manifest grants, the read model,
//! the route, the live stream and the last refusal — plus the buttons that drive the flows.
//!
//! It is built from the frozen UI API (`ui/render/widgets`) only, so the destinations part
//! gets the same widget set; every node is keyed, which is how `ui_json().nodes` gives the
//! e2e spec the real rectangle to click. The panel is deliberately not a destination screen:
//! P6 replaces it with the 49 destinations, and this panel becomes their status strip.

use bevy::input_focus::AutoFocus;
use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::platform::runtime::{self, Status};
use crate::platform::tenant::Membership;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;

/// The panel's root (rebuilt whenever the runtime's revision moves).
#[derive(Component)]
pub struct PlatformRoot;

/// The keys the e2e bridge spec clicks. Frozen with this file.
pub const SIGN_IN: &str = "platform.signin";
/// The primary write button.
pub const CREATE: &str = "platform.create";
/// The `If-Match` write button.
pub const EDIT: &str = "platform.edit";
/// The sign-out button (#4430).
pub const SIGN_OUT: &str = "platform.signout";
/// Opens the whole card on a phone, where a settled session shows only a name.
pub const ACCOUNT: &str = "platform.account";
/// Clears the last server refusal from the account panel (or its dialog).
pub const DISMISS: &str = "platform.dismiss";

/// The phone's account dialog.
const DIALOG: &str = "account";

/// What the account dialog was built from.
#[derive(Clone, PartialEq)]
pub(crate) struct Account {
    principal: Option<(String, String)>,
    tenant: Option<String>,
    slug: String,
    memberships: Vec<Membership>,
    status: Status,
    problem: Option<String>,
    notice: Option<String>,
    can_create: bool,
    can_edit: bool,
}

impl Account {
    fn current() -> Self {
        let (principal, tenant, slug, memberships) = runtime::with(|rt| {
            (
                rt.principal.clone(),
                rt.tenant.clone(),
                rt.tenant_slug.clone(),
                rt.memberships.clone(),
            )
        });
        let (status, _, _, problem, notice) = state_now();
        Self {
            principal,
            tenant,
            slug,
            memberships,
            status,
            problem,
            notice,
            can_create: can_create(),
            can_edit: can_edit(),
        }
    }
}

/// The session as the panel and the dialog both read it: status, title, workspace slug, the
/// last refusal and the session notice.
fn state_now() -> (
    Status,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    runtime::with(|rt| {
        let status = rt.status;
        let title = match (&rt.principal, status) {
            (_, Status::TenantRequired) => "Choose a workspace".to_string(),
            (Some((display, _)), Status::SignedIn) if !display.is_empty() => display.clone(),
            _ => match status {
                Status::Booting => "Connecting".to_string(),
                Status::SignedOut => {
                    if rt.error.is_some() {
                        "Signed out".to_string()
                    } else {
                        "Guest session".to_string()
                    }
                }
                Status::TenantRequired => unreachable!(),
                Status::SignedIn => "Signed in".to_string(),
                Status::NoWorkspace => "No workspace membership".to_string(),
                Status::Error => "Sign-in unavailable".to_string(),
            },
        };
        let subtitle = (!rt.tenant_slug.is_empty()).then(|| rt.tenant_slug.clone());
        let problem = rt.problem.as_ref().map(|problem| problem.text());
        let notice = rt
            .error
            .clone()
            .filter(|text| !text.is_empty() && status != Status::Booting);
        (status, title, subtitle, problem, notice)
    })
}

/// The short label the beside-location card shows for a state that still needs attention.
fn compact_title(status: Status, title: &str) -> String {
    match status {
        Status::TenantRequired => "Workspace".to_string(),
        Status::NoWorkspace => "No workspace".to_string(),
        Status::Error => "Can't sign in".to_string(),
        Status::Booting => "Connecting".to_string(),
        Status::SignedOut => "Signed out".to_string(),
        Status::SignedIn => short_name(title),
    }
}

/// Clearing the last refusal has no dedicated runtime call; `with` is the public accessor, and
/// the revision bump is what [`sync`] rebuilds the panel on.
fn dismiss_problem() {
    runtime::with(|rt| {
        rt.problem = None;
        rt.revision += 1;
    });
}

fn can_create() -> bool {
    runtime::granted("decisions.create")
}

fn can_edit() -> bool {
    runtime::granted("decisions.update") && runtime::with(|rt| rt.selected.is_some())
}

/// The name for the collapsed card. Its row clips what is still too wide.
fn short_name(name: &str) -> String {
    if name.chars().count() <= 15 {
        return name.to_string();
    }
    let start: String = name.chars().take(12).collect();
    format!("{}…", start.trim_end())
}

/// Rebuilds the panel when the runtime changed.
pub fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    existing: Query<Entity, With<PlatformRoot>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut last: Local<Option<(u64, bool, bool)>>,
) {
    let layout = (
        runtime::revision(),
        style::compact_viewport(&windows, &scale),
        // The HUD keeps a place beside the location for this card down to the same width.
        style::tiny_viewport(&windows, &scale),
    );
    if !existing.is_empty() && *last == Some(layout) && !theme.is_changed() {
        return;
    }
    *last = Some(layout);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    spawn(&mut commands, &theme.tokens, layout.1, layout.2);
}

/// Keeps the open account dialog true to the session. It closes when the person, the workspace
/// or the layout changes, and rebuilds in place when the state (a refusal, a notice, the
/// memberships) or the theme changes.
pub(crate) fn account(
    mut commands: Commands,
    theme: Res<Theme>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut stack: ResMut<ModalStack>,
    mut shown: Local<Option<Account>>,
) {
    if !stack.is_open(DIALOG) {
        *shown = None;
        return;
    }
    let now = Account::current();
    let same = shown
        .as_ref()
        .is_none_or(|was| was.principal == now.principal && was.tenant == now.tenant);
    if !same || !style::compact_viewport(&windows, &scale) {
        modal::close_modal(&mut commands, &mut stack, DIALOG);
        *shown = None;
        return;
    }
    if theme.is_changed() || shown.as_ref().is_some_and(|was| *was != now) {
        // Rebuilding under another dialog would put this one on top of it.
        if stack.top() != Some(DIALOG) {
            return;
        }
        modal::close_modal(&mut commands, &mut stack, DIALOG);
        open_account(&mut commands, &theme.tokens, &mut stack);
    }
    *shown = Some(now);
}

fn open_account(commands: &mut Commands, tokens: &Tokens, stack: &mut ModalStack) {
    if stack.top().is_some() {
        return;
    }
    let (status, title, subtitle, problem, notice) = state_now();
    let offline = status == Status::Error
        && problem.is_none()
        && subtitle.is_none()
        && runtime::demo_available();
    let refused = problem.is_some();
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: DIALOG,
            title,
            width: 320.,
        },
    );
    if let Some(slug) = subtitle {
        style::spawn_line(commands, dialog, tokens, TextRole::Hint, slug);
    }
    if let Some(problem) = problem {
        style::spawn_line(commands, dialog, tokens, TextRole::Hint, problem);
    }
    if let Some(notice) = notice.filter(|_| !offline) {
        let line = style::spawn_line(commands, dialog, tokens, TextRole::Hint, notice);
        commands.entity(line).insert(UiKey::new("account.notice"));
    }
    if status == Status::NoWorkspace {
        style::spawn_line(
            commands,
            dialog,
            tokens,
            TextRole::Hint,
            "Your account is not a member of any workspace. Ask an administrator to add you, or sign out.",
        );
    }
    let row = commands
        .spawn(Node {
            flex_shrink: 0.,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(tokens.space[1]),
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(dialog).add_child(row);
    let mut buttons = spawn_state_actions(commands, row, tokens, status, offline, refused);
    let close = button::spawn_button(
        commands,
        dialog,
        tokens,
        &ButtonSpec {
            key: "account.close".to_string(),
            label: "Close  Esc".to_string(),
            kind: ButtonKind::Primary,
        },
    );
    buttons.push(close);
    for action in buttons {
        commands
            .entity(action)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.min_height = Val::Px(44.);
                node.flex_shrink = 0.;
            });
    }
    commands.entity(close).insert(AutoFocus).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, DIALOG);
        },
    );
}

fn spawn(commands: &mut Commands, tokens: &Tokens, narrow: bool, tiny: bool) {
    let (status, title, subtitle, problem, notice) = state_now();
    let settled = status == Status::SignedIn && problem.is_none() && notice.is_none();
    let guest = status == Status::SignedOut && problem.is_none() && notice.is_none();
    let compact = narrow && !tiny;
    let collapsed = narrow && settled;
    let compact_error =
        status == Status::Error && problem.is_none() && subtitle.is_none() && compact;
    // Any other unresolved state keeps the same beside-location card as the settled account:
    // the compact card opens the whole dialog, so it never covers the navigation rows.
    let compact_attention = compact && !settled && !guest && !compact_error;
    let beside_location = compact;
    // This boot never reached the server: there is no session to end and nothing to explain, and
    // the card must stay above the navigation row.
    let offline = compact_error && runtime::demo_available();
    let refused = problem.is_some();
    let title = if offline {
        "Offline".to_string()
    } else if compact_error {
        "Can't sign in".to_string()
    } else if collapsed {
        short_name(&title)
    } else if compact_attention {
        compact_title(status, &title)
    } else {
        title
    };
    let horizontal = (guest || collapsed) && !beside_location;
    let (background, border) = style::panel_colours(tokens);
    let panel = commands
        .spawn((
            PlatformRoot,
            TabGroup::new(2),
            GlobalZIndex(20),
            ScrollArea,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(if beside_location {
                    16.
                } else if narrow {
                    154.
                } else {
                    58.
                }),
                right: Val::Px(16.0),
                width: Val::Px(if beside_location {
                    116.
                } else if horizontal {
                    200.
                } else {
                    232.
                }),
                flex_direction: if horizontal {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                align_items: if horizontal {
                    AlignItems::Center
                } else {
                    AlignItems::Stretch
                },
                column_gap: Val::Px(8.),
                max_width: Val::Percent(88.0),
                max_height: Val::Vh(40.0),
                overflow: Overflow::scroll_y(),
                ..style::panel_node(
                    tokens,
                    if guest || collapsed || compact_error || compact_attention {
                        6.
                    } else {
                        9.
                    },
                )
            },
            background,
            border,
        ))
        .id();
    let mut heading_node = style::row_node(tokens);
    if horizontal {
        heading_node.width = Val::Auto;
        heading_node.flex_grow = 1.;
    }
    if collapsed || compact_attention {
        heading_node.min_width = Val::Px(0.);
        heading_node.overflow = Overflow::clip();
    }
    let heading = commands.spawn(heading_node).id();
    commands.entity(panel).add_child(heading);
    let dot = commands
        .spawn((
            Node {
                width: Val::Px(6.0),
                height: Val::Px(6.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(style::color(match status {
                Status::Error => tokens.danger,
                Status::SignedIn if settled => tokens.success,
                _ => tokens.sunset,
            })),
        ))
        .id();
    commands.entity(heading).add_child(dot);
    let label = style::spawn_line(
        commands,
        heading,
        tokens,
        if beside_location || collapsed {
            TextRole::Hint
        } else {
            TextRole::Body
        },
        title,
    );
    commands.entity(label).insert(Node {
        flex_grow: 1.0,
        min_width: Val::Px(0.0),
        ..default()
    });
    if collapsed || (compact_attention && status == Status::SignedIn) {
        commands
            .entity(label)
            .insert((UiKey::new("platform.name"), TextLayout::no_wrap()));
    }
    if !compact_attention {
        if let Some(subtitle) = subtitle.filter(|_| !collapsed) {
            style::spawn_line(commands, panel, tokens, TextRole::Hint, subtitle);
        }
        if let Some(problem) = problem {
            style::spawn_line(commands, panel, tokens, TextRole::Hint, problem);
        }
        if let Some(notice) = notice.filter(|_| !offline) {
            let line = style::spawn_line(commands, panel, tokens, TextRole::Hint, notice);
            commands.entity(line).insert(UiKey::new("platform.notice"));
        }
        if status == Status::NoWorkspace {
            style::spawn_line(
                commands,
                panel,
                tokens,
                TextRole::Hint,
                "Your account is not a member of any workspace. Ask an administrator to add you, or sign out.",
            );
        }
    }

    let mut button_row = style::row_node(tokens);
    button_row.flex_wrap = FlexWrap::Wrap;
    if horizontal {
        button_row.width = Val::Auto;
        button_row.flex_shrink = 0.;
    }
    let row = commands.spawn(button_row).id();
    commands.entity(panel).add_child(row);

    if compact_attention || collapsed {
        spawn_account_button(commands, row, tokens, beside_location);
    } else {
        match status {
            Status::SignedOut | Status::Error => {
                let sign_in = spawn_sign_in(commands, row, tokens);
                if narrow {
                    commands
                        .entity(sign_in)
                        .entry::<Node>()
                        .and_modify(move |mut n| {
                            n.min_height = Val::Px(44.);
                            if beside_location {
                                n.flex_grow = 1.;
                            }
                        });
                }
                if status == Status::Error && !offline {
                    spawn_sign_out(commands, row, tokens);
                }
            }
            Status::TenantRequired => {
                // One button per membership the server named; the rule re-checks the id, so the
                // click can only ever select a real row (#1546).
                spawn_tenant_choices(commands, row, tokens);
            }
            Status::SignedIn => {
                spawn_session_actions(commands, row, tokens);
            }
            Status::NoWorkspace => {
                spawn_sign_out(commands, row, tokens);
            }
            Status::Booting => {}
        }
        if refused {
            spawn_dismiss(commands, row, tokens);
        }
    }
}

/// The phone's account button: opens the whole card in a dialog beside the location.
fn spawn_account_button(
    commands: &mut Commands,
    row: Entity,
    tokens: &Tokens,
    beside_location: bool,
) -> Entity {
    let account = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: ACCOUNT.to_string(),
            label: "Account".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(account)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.min_height = Val::Px(44.);
            if beside_location {
                n.flex_grow = 1.;
            }
        });
    commands.entity(account).observe(
        |_: On<Activate>,
         mut commands: Commands,
         theme: Res<Theme>,
         mut stack: ResMut<ModalStack>| {
            open_account(&mut commands, &theme.tokens, &mut stack);
        },
    );
    account
}

fn spawn_sign_in(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Entity {
    let sign_in = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: SIGN_IN.to_string(),
            label: "Sign in".to_string(),
            kind: ButtonKind::Primary,
        },
    );
    commands
        .entity(sign_in)
        .observe(|_: On<Activate>| runtime::sign_in());
    sign_in
}

/// One button per membership the server named; the rule re-checks the id, so the click can only
/// ever select a real row (#1546).
fn spawn_tenant_choices(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Vec<Entity> {
    let memberships = runtime::with(|rt| rt.memberships.clone());
    let mut buttons = Vec::new();
    for membership in memberships {
        let label = if membership.name.is_empty() {
            membership.slug.clone()
        } else {
            membership.name.clone()
        };
        let key = format!("platform.tenant.{}", membership.slug);
        let id = membership.id.clone();
        let choose = button::spawn_button(
            commands,
            parent,
            tokens,
            &ButtonSpec {
                key,
                label,
                kind: ButtonKind::Primary,
            },
        );
        commands
            .entity(choose)
            .observe(move |_: On<Activate>| runtime::choose_tenant(&id));
        buttons.push(choose);
    }
    buttons
}

/// The account dialog's controls for the current state, including Dismiss for a refusal.
fn spawn_state_actions(
    commands: &mut Commands,
    row: Entity,
    tokens: &Tokens,
    status: Status,
    offline: bool,
    refused: bool,
) -> Vec<Entity> {
    let mut buttons = match status {
        Status::SignedOut | Status::Error => {
            let mut buttons = vec![spawn_sign_in(commands, row, tokens)];
            if status == Status::Error && !offline {
                buttons.push(spawn_sign_out(commands, row, tokens));
            }
            buttons
        }
        Status::TenantRequired => spawn_tenant_choices(commands, row, tokens),
        Status::SignedIn => spawn_session_actions(commands, row, tokens),
        Status::NoWorkspace => vec![spawn_sign_out(commands, row, tokens)],
        Status::Booting => Vec::new(),
    };
    if refused {
        buttons.push(spawn_dismiss(commands, row, tokens));
    }
    buttons
}

fn spawn_dismiss(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Entity {
    let dismiss = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: DISMISS.to_string(),
            label: "Dismiss".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(dismiss)
        .observe(|_: On<Activate>| dismiss_problem());
    dismiss
}

/// The signed-in controls: the workspace switcher, the decision writes and sign out.
fn spawn_session_actions(commands: &mut Commands, row: Entity, tokens: &Tokens) -> Vec<Entity> {
    let memberships = runtime::memberships();
    let mut buttons = Vec::new();
    if memberships.len() > 1 {
        // Workspace switcher (#4430): one button per membership, only when there is
        // more than one; the active one is marked and every click names a real id.
        for membership in &memberships {
            let label = if membership.name.is_empty() {
                membership.slug.clone()
            } else {
                membership.name.clone()
            };
            let current = runtime::with(|rt| rt.tenant.as_deref() == Some(membership.id.as_str()));
            let label = if current {
                format!("{label} (current)")
            } else {
                label
            };
            let key = format!("platform.tenant.{}", membership.slug);
            let id = membership.id.clone();
            let choose = button::spawn_button(
                commands,
                row,
                tokens,
                &ButtonSpec {
                    key,
                    label,
                    kind: ButtonKind::Default,
                },
            );
            commands
                .entity(choose)
                .observe(move |_: On<Activate>| runtime::choose_tenant(&id));
            buttons.push(choose);
        }
    }
    if can_create() {
        let create = button::spawn_button(
            commands,
            row,
            tokens,
            &ButtonSpec {
                key: CREATE.to_string(),
                label: "Create decision".to_string(),
                kind: ButtonKind::Primary,
            },
        );
        commands
            .entity(create)
            .observe(|_: On<Activate>| runtime::create_decision());
        buttons.push(create);
    }
    if can_edit() {
        let edit = button::spawn_button(
            commands,
            row,
            tokens,
            &ButtonSpec {
                key: EDIT.to_string(),
                label: "Edit decision".to_string(),
                kind: ButtonKind::Default,
            },
        );
        commands
            .entity(edit)
            .observe(|_: On<Activate>| runtime::edit_decision());
        buttons.push(edit);
    }
    buttons.push(spawn_sign_out(commands, row, tokens));
    buttons
}

/// Sign out is offered in every authenticated state (and the error state, where a dev cookie
/// may still exist): the control ends both the local session and the IdP session.
fn spawn_sign_out(commands: &mut Commands, row: Entity, tokens: &Tokens) -> Entity {
    let sign_out = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: SIGN_OUT.to_string(),
            label: "Sign out".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(sign_out)
        .observe(|_: On<Activate>| runtime::sign_out());
    sign_out
}
