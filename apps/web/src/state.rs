//! Shared reactive state: session, manifest, active tenant, the Advanced switch and the theme.
//!
//! Advanced is one global signal (persisted in `localStorage`), not a per-screen settings
//! panel: it deepens every screen at once with ids, versions, action names and raw JSON.
//! The theme has the same shape: one root attribute (`data-theme`) every studio token keys from.

use std::collections::HashSet;

use leptos::prelude::*;
use serde_json::Value;

use crate::api::{ApiError, Client, Invocation, InvokeOptions, Manifest};
use crate::auth::{self, Config};
use crate::models::Me;
use crate::sse::StreamState;

pub const ADVANCED_KEY: &str = "conveyor.advanced";
pub const TENANT_KEY: &str = "conveyor.active_tenant";
pub const THEME_KEY: &str = "conveyor.theme";
/// The assumed role view preset (GEMBA-WALK-SPEC §3): a per-viewer preference, never a privilege.
pub const VIEW_ROLE_KEY: &str = "conveyor.view_role";

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub token: RwSignal<Option<String>>,
    pub tenant: RwSignal<Option<String>>,
    pub me: RwSignal<Option<Me>>,
    pub manifest: RwSignal<Option<Manifest>>,
    /// The manifest's action names as a set: `has_action` is called from every screen on every
    /// render (712 call sites), so the lookup is O(1) instead of a linear scan.
    pub action_index: RwSignal<HashSet<String>>,
    pub config: RwSignal<Option<Config>>,
    pub advanced: RwSignal<bool>,
    pub theme: RwSignal<Option<String>>,
    pub palette_open: RwSignal<bool>,
    /// The shell subscription's own state (#1456 P1); the status rail renders it.
    pub stream: RwSignal<StreamState>,
    /// The destination map overlay's open state (#1456 P5).
    pub map_open: RwSignal<bool>,
    /// The Records inspector overlay (#1641 P2), available to every principal.
    pub records_open: RwSignal<bool>,
    /// The notifications inbox overlay's open state (#2737).
    pub inbox_open: RwSignal<bool>,
    /// The assumed role view preset (#2737). It changes the view, never the authority in `role()`.
    pub view_role: RwSignal<Option<String>>,
    pub toast: RwSignal<Option<String>>,
    /// The conversation selected in the chat rail (SPEC_V2 §6.9). The canvas host renders this
    /// conversation's current surface; the rail's turns and composer follow it.
    pub conversation: RwSignal<Option<String>>,
    /// Bumped on every conversation/subject SSE frame and after a chat write, so the rail and
    /// the canvas host refetch the server's rows (they hold no snapshot).
    pub conversation_events: RwSignal<u32>,
    /// The approval id the active conversation's latest turn proposed; the rail decides it
    /// through `approvals.decide`.
    pub chat_proposal: RwSignal<Option<String>>,
    /// The chat rail drawer state at <=1100px.
    pub rail_open: RwSignal<bool>,
}

impl AppCtx {
    pub fn new() -> Self {
        Self {
            token: RwSignal::new(None),
            tenant: RwSignal::new(local_get(TENANT_KEY)),
            me: RwSignal::new(None),
            manifest: RwSignal::new(None),
            action_index: RwSignal::new(HashSet::new()),
            config: RwSignal::new(None),
            advanced: RwSignal::new(local_get(ADVANCED_KEY).as_deref() == Some("1")),
            theme: RwSignal::new(
                local_get(THEME_KEY)
                    .filter(|theme| theme == "light" || theme == "dark")
                    .or_else(preferred_theme),
            ),
            palette_open: RwSignal::new(false),
            stream: RwSignal::new(StreamState::Connecting),
            map_open: RwSignal::new(false),
            records_open: RwSignal::new(false),
            inbox_open: RwSignal::new(false),
            view_role: RwSignal::new(
                local_get(VIEW_ROLE_KEY).filter(|role| !role.trim().is_empty()),
            ),
            toast: RwSignal::new(None),
            conversation: RwSignal::new(None),
            conversation_events: RwSignal::new(0),
            chat_proposal: RwSignal::new(None),
            rail_open: RwSignal::new(false),
        }
    }

    pub fn client(&self) -> Client {
        let manifest = self.manifest.get_untracked();
        Client {
            token: self.token.get_untracked(),
            tenant: self.tenant.get_untracked(),
            idempotency: manifest
                .as_ref()
                .map(Manifest::idempotency_entries)
                .unwrap_or_default(),
        }
    }

    /// The tenant currently acted in, from the server's `/api/me` answer.
    ///
    /// `active_tenant` is `None` until the caller names one; the locally remembered choice
    /// matches a membership first, then the server's answer (when it selected one).
    pub fn active_tenant(&self) -> Option<crate::models::MembershipView> {
        let me = self.me.get()?;
        let selected = self.tenant.get_untracked();
        me.memberships
            .iter()
            .find(|membership| Some(&membership.tenant_id) == selected.as_ref())
            .cloned()
            .or_else(|| me.active_tenant.clone())
            .or_else(|| me.memberships.first().cloned())
    }

    pub fn role(&self) -> Option<String> {
        self.active_tenant().map(|tenant| tenant.role)
    }

    /// The assumed role view preset, if one is selected. It is a view preference only; the
    /// authority role is [`AppCtx::role`] and the manifest still gates every control.
    pub fn assumed_role(&self) -> Option<String> {
        self.view_role.get()
    }

    /// Assume a role view preset. A session preference persisted in `localStorage`: no action is
    /// emitted and the manifest, tenant and authority role are untouched.
    pub fn assume_role(&self, role: String) {
        let role = role.trim().to_owned();
        if role.is_empty() {
            self.clear_view_role();
            return;
        }
        local_set(VIEW_ROLE_KEY, &role);
        self.view_role.set(Some(role));
    }

    pub fn clear_view_role(&self) {
        local_remove(VIEW_ROLE_KEY);
        self.view_role.set(None);
    }

    pub fn is_super_admin(&self) -> bool {
        self.me.get().map(|me| me.is_super_admin).unwrap_or(false)
    }

    /// Store the manifest and rebuild the action-name index `has_action` reads.
    pub fn set_manifest(&self, manifest: Manifest) {
        let index = crate::action_index::action_index(
            manifest.actions.iter().map(|action| action.name.clone()),
        );
        self.action_index.set(index);
        self.manifest.set(Some(manifest));
    }

    pub fn has_action(&self, name: &str) -> bool {
        self.action_index
            .with(|index| crate::action_index::has_action(index, name))
    }

    pub fn action_names(&self) -> Vec<String> {
        self.manifest
            .get()
            .map(|manifest| {
                manifest
                    .actions
                    .into_iter()
                    .map(|action| action.name)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Switch tenant, persist the choice, and re-read the two role-filtered documents.
    pub fn switch_tenant(&self, tenant_id: String) {
        self.tenant.set(Some(tenant_id.clone()));
        local_set(TENANT_KEY, &tenant_id);
        let ctx = *self;
        leptos::task::spawn_local(async move {
            let client = ctx.client();
            if let Ok(me) = auth::load_me(&client).await {
                ctx.me.set(Some(me));
            }
            if let Ok(manifest) = client.manifest().await {
                ctx.set_manifest(manifest);
            }
        });
    }

    pub async fn invoke(
        &self,
        name: &str,
        input: Value,
        options: InvokeOptions,
    ) -> Result<Invocation, ApiError> {
        self.client().invoke(name, input, options).await
    }

    pub fn report(&self, error: &ApiError) {
        self.toast.set(Some(error.to_string()));
    }
}

impl Default for AppCtx {
    fn default() -> Self {
        Self::new()
    }
}

pub fn local_get(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

pub fn local_set(key: &str, value: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, value);
    }
}

pub fn local_remove(key: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item(key);
    }
}

/// The operating system's colour-scheme preference, used when nothing is stored.
fn preferred_theme() -> Option<String> {
    let window = web_sys::window()?;
    let query = window.match_media("(prefers-color-scheme: dark)").ok()??;
    Some(if query.matches() { "dark" } else { "light" }.to_owned())
}
