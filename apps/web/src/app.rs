//! The application root: one boot, then the nine-destination shell.
//!
//! The boot is deliberately small: load `/config.json`, finish an OIDC redirect if there is
//! one, read `/api/me`, read the role-filtered manifest. Everything after that is a screen.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions, Manifest, Problem};
use crate::auth;
use crate::components::{ErrorPanel, short_id};
use crate::palette::Palette;
use crate::records::RecordsOverlay;
use crate::screens::admin::AdminScreen;
use crate::screens::agents::AgentsScreen;
use crate::screens::approvals::Approvals;
use crate::screens::architecture::ArchitectureScreen;
use crate::screens::audit::AuditScreen;
use crate::screens::authoring::Authoring;
use crate::screens::benchmarks::{BenchmarkRunDetail, Benchmarks};
use crate::screens::boards::{BoardIndex, BoardScreen};
use crate::screens::chat::{ChatRail, fetch_surface};
use crate::screens::cockpit::Cockpit;
use crate::screens::content::ContentWorkbenchScreen;
use crate::screens::copilot::CopilotScreen;
use crate::screens::data_governance::DataGovernanceScreen;
use crate::screens::decision_inbox::DecisionInboxScreen;
use crate::screens::development::DevelopmentScreen;
use crate::screens::documents::DocumentsScreen;
use crate::screens::evals::{EvalDetail, Evals};
use crate::screens::execution::ExecutionScreen;
use crate::screens::feedback::FeedbackScreen;
use crate::screens::governance::GovernanceScreen;
use crate::screens::halt::HaltScreen;
use crate::screens::improve::Improve;
use crate::screens::improvement::Improvement;
use crate::screens::issues::IssuesScreen;
use crate::screens::jobs::JobsScreen;
use crate::screens::knowledge::KnowledgeScreen;
use crate::screens::marketing::MarketingScreen;
use crate::screens::measure::MeasureScreen;
use crate::screens::meetings::{MeetingRoomScreen, MeetingsScreen};
use crate::screens::members::Members;
use crate::screens::metering::Metering;
use crate::screens::models::{ModelDetail, ModelsScreen};
use crate::screens::modes::ModesScreen;
use crate::screens::operations::Operations;
use crate::screens::org_chart::{OrgChartScreen, PositionSeatScreen, RaciScreen};
use crate::screens::organisation::OrganisationScreen;
use crate::screens::outputs::OutputsScreen;
use crate::screens::plan::PlanScreen;
use crate::screens::platform::Platform;
use crate::screens::procedures::ProceduresScreen;
use crate::screens::process_map::{ProcessMapDetail, ProcessMapList};
use crate::screens::processes::{ProcessDetail, ProcessesScreen};
use crate::screens::project_types::ProjectTypesScreen;
use crate::screens::projects::{ProjectWorkspace, ProjectsIndex};
use crate::screens::prompt_audit::PromptAuditScreen;
use crate::screens::proofs::ProofsScreen;
use crate::screens::recipes::RecipesScreen;
use crate::screens::repositories::RepositoriesScreen;
use crate::screens::requirements::{RequirementDetail, RequirementsScreen};
use crate::screens::research::{
    BusinessResearchScreen, ResearchAnalysisScreen, ResearchCorpusScreen, ResearchEvidenceScreen,
    ResearchOutputsScreen, ResearchProtocolsScreen, ResearchScreeningScreen,
};
use crate::screens::review::ReviewScreen;
use crate::screens::risks::RisksScreen;
use crate::screens::roles::Roles;
use crate::screens::run_detail::RunDetail;
use crate::screens::runs::RunQueue;
use crate::screens::sales::SalesScreen;
use crate::screens::search::SearchScreen;
use crate::screens::services::Services;
use crate::screens::sign_in::SignIn;
use crate::screens::spend::SpendScreen;
use crate::screens::storyboard_review::{StoryboardReview, Storyboards};
use crate::screens::strategy::{BusinessModelCanvasScreen, GoToMarketScreen, OperatingModelScreen};
use crate::screens::studio::{StudioEditorScreen, StudioScreen};
use crate::screens::system_architecture::SystemArchitectureScreen;
use crate::screens::today::Today;
use crate::screens::tools::Tools;
use crate::screens::usage::Usage;
use crate::screens::v2::{PortfolioScreen, ProgrammeScreen, WorkPackageBoardScreen};
use crate::screens::validation::ValidationScreen;
use crate::state::AppCtx;
use crate::status::{
    DestinationMap, InboxButton, NAV, RolePresetPicker, ShellInbox, StatusRail, permitted,
};
use crate::surface::{SurfaceAction, SurfaceView};

async fn run_boot(ctx: AppCtx) -> Result<(), ApiError> {
    let config = auth::load_config().await;
    ctx.config.set(config.clone());
    let mut token = None;
    if let Some(config) = &config {
        token = auth::complete_login(config).await?;
        // A page reload has no callback code: silently exchange the stored refresh token so
        // the in-memory access token is restored before `/api/me` is read.
        if token.is_none() {
            token = auth::resume_session(config).await;
        }
    }
    ctx.token.set(token);

    // A tenant persisted by an older session may no longer be a membership. Retry once
    // without it; with one membership the server resolves the row itself. A stale or forged
    // header answers 403 `active_tenant_not_permitted` or 400 `active_tenant_invalid`.
    let client = ctx.client();
    let me = match auth::load_me(&client).await {
        Ok(me) => me,
        Err(error)
            if ctx.tenant.get_untracked().is_some()
                && matches!(&error, ApiError::Forbidden(_) | ApiError::Invalid { .. }) =>
        {
            ctx.tenant.set(None);
            crate::state::local_remove(crate::state::TENANT_KEY);
            auth::load_me(&ctx.client()).await?
        }
        Err(error) => return Err(error),
    };
    // An authenticated principal with zero memberships (a platform admin whose tenant was not
    // created yet) has no workspace to read a manifest for: leave the manifest empty; the
    // shell renders the Platform screen without a tenant-scoped request.
    if me.memberships.is_empty() {
        ctx.tenant.set(None);
        crate::state::local_remove(crate::state::TENANT_KEY);
        ctx.me.set(Some(me));
        ctx.set_manifest(Manifest::default());
        return Ok(());
    }
    // A caller with SEVERAL memberships and none selected gets a 400 from any tenant-scoped
    // route — including the manifest. Pick one (the remembered choice is already in the
    // signal; otherwise the server's active tenant, else the first membership) so the shell
    // can boot and the switcher can change it. A super-admin is not required to be a member
    // of anything, so this is a default, never a requirement.
    if ctx.tenant.get_untracked().is_none()
        && let Some(chosen) = me
            .active_tenant
            .clone()
            .or_else(|| me.memberships.first().cloned())
    {
        crate::state::local_set(crate::state::TENANT_KEY, &chosen.tenant_id);
        ctx.tenant.set(Some(chosen.tenant_id));
    }
    ctx.me.set(Some(me));
    let manifest: Manifest = ctx.client().manifest().await?;
    ctx.set_manifest(manifest);
    Ok(())
}

#[component]
pub fn App() -> impl IntoView {
    let ctx = AppCtx::new();
    provide_context(ctx);
    let boot = LocalResource::new(move || async move { run_boot(ctx).await });
    // A Memo, not a raw closure: `me` is replaced on every token recovery and on sign-out.
    // A raw `me.get()` branch would rebuild `<Shell/>` each time, remounting every screen and
    // resetting its SSE subscription (losing Last-Event-ID and opening a fresh stream).
    let no_workspace = Memo::new(move |_| {
        ctx.me
            .get()
            .is_some_and(|me| me.memberships.is_empty() && !me.is_super_admin)
    });

    view! {
        <ErrorBoundary fallback=crash_fallback>
            {move || match boot.get() {
                None => view! {
                    <div class="boot"><p class="muted">"Starting Conveyor…"</p></div>
                }.into_any(),
                Some(Ok(())) => view! {
                    {move || {
                        if no_workspace.get() {
                            view! { <NoWorkspace/> }.into_any()
                        } else {
                            view! { <Shell/> }.into_any()
                        }
                    }}
                }.into_any(),
                Some(Err(ApiError::Unauthenticated)) => view! { <SignIn/> }.into_any(),
                Some(Err(error)) => view! { <Fatal error=error/> }.into_any(),
            }}
        </ErrorBoundary>
    }
}

/// The top-level fallback for a panic or thrown error inside any view: a recoverable problem
/// panel instead of a blank page.
fn crash_fallback(errors: ArcRwSignal<Errors>) -> impl IntoView {
    let messages = move || {
        errors
            .get()
            .into_iter()
            .map(|(_, error)| error.to_string())
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let reload = move |_| {
        if let Some(window) = web_sys::window() {
            let _ = window.location().reload();
        }
    };
    view! {
        <main class="center">
            <div class="panel problem" role="alert" data-state="panic">
                <h1>"Conveyor hit an unexpected error"</h1>
                <p>{messages()}</p>
                <button class="btn" on:click=reload>"Reload"</button>
            </div>
        </main>
    }
}

/// Install the shell's global 401 recovery: refresh the token silently when a refresh token
/// is stored, otherwise redirect to Keycloak (or reload in dev-cookie mode).
fn install_unauthorized_handler(ctx: AppCtx) {
    crate::api::on_unauthorized(move || {
        // Clearing the session (sign-out) makes in-flight reads answer 401 with no principal.
        // Starting a recovery/login there would navigate away from the sign-out redirect and
        // abort it; a signed-out console has nothing to recover.
        if ctx.me.get_untracked().is_none() {
            return;
        }
        if !auth::begin_recovery() {
            return;
        }
        crate::api::recovery_started();
        let config = ctx.config.get_untracked();
        leptos::task::spawn_local(async move {
            let Some(config) = config else {
                crate::api::recovery_ended();
                if let Some(window) = web_sys::window() {
                    let _ = window.location().reload();
                }
                auth::end_recovery();
                return;
            };
            match auth::refresh_access_token(&config).await {
                Ok(Some(token)) => {
                    ctx.token.set(Some(token.clone()));
                    let client = ctx.client();
                    if let Ok(me) = auth::load_me(&client).await {
                        ctx.me.set(Some(me));
                    }
                    if let Ok(manifest) = client.manifest().await {
                        ctx.set_manifest(manifest);
                    }
                    crate::api::recovery_renewed(&token);
                    auth::end_recovery();
                }
                _ => {
                    crate::api::recovery_ended();
                    let oidc =
                        !config.issuer.trim().is_empty() && !config.client_id.trim().is_empty();
                    if oidc {
                        let _ = auth::begin_login(&config);
                    } else if let Some(window) = web_sys::window() {
                        let _ = window.location().reload();
                    }
                    auth::end_recovery();
                }
            }
        });
    });
}

/// Clear the console's in-memory session and the remembered tenant. Shared by the topbar and the
/// no-workspace panel; the identity-provider (or dev-cookie) half is `auth::sign_out`.
fn clear_local_session(ctx: AppCtx) {
    ctx.token.set(None);
    ctx.me.set(None);
    ctx.manifest.set(None);
    ctx.action_index.set(std::collections::HashSet::new());
    ctx.tenant.set(None);
    crate::state::local_remove(crate::state::TENANT_KEY);
    ctx.conversation.set(None);
}

/// The honest panel for an authenticated principal with zero workspace memberships who is not a
/// platform admin: no workspace to show, a Sign out control, never a false SignIn screen.
#[component]
fn NoWorkspace() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let error = RwSignal::new(Option::<String>::None);
    let sign_out = move |_| {
        let config = ctx.config.get_untracked();
        clear_local_session(ctx);
        error.set(None);
        leptos::task::spawn_local(async move {
            if let Err(failure) = auth::sign_out(config).await {
                error.set(Some(failure.to_string()));
            }
        });
    };
    view! {
        <main class="center">
            <div class="panel signin" data-testid="no-workspace">
                <div class="brand">
                    <span class="mark">"C"</span>
                    <span>"Conveyor"</span>
                </div>
                <h1>"No workspace membership"</h1>
                <p class="muted">
                    "Your account is authenticated but is not a member of any workspace. Ask an administrator to add you."
                </p>
                <button class="btn primary" data-testid="sign-out" on:click=sign_out>
                    "Sign out"
                </button>
                {move || error.get().map(|message| view! {
                    <p class="error" role="alert">{message}</p>
                })}
            </div>
        </main>
    }
}

/// Keep `document.title` on the current destination.
#[component]
fn RouteTitle() -> impl IntoView {
    let pathname = use_location().pathname;
    Effect::new(move |_| {
        let label = destination_label(&pathname.get());
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            document.set_title(&format!("{label} · Conveyor"));
        }
    });
}

/// The retired inference-only settings page (conveyor#160): `/settings/inference` now redirects
/// to the services screen that carries every registrable service.
#[component]
fn LegacyInferenceRoute() -> impl IntoView {
    let navigate = use_navigate();
    Effect::new(move |_| {
        navigate("/settings/services", NavigateOptions::default());
    });
    view! { <p class="muted">"Moved to /settings/services."</p> }
}

#[component]
fn Fatal(error: ApiError) -> impl IntoView {
    view! {
        <main class="center">
            <div class="panel problem" role="alert">
                <h1>"Conveyor could not start"</h1>
                <p>{error.to_string()}</p>
            </div>
        </main>
    }
}

#[component]
fn Shell() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let nav_open = RwSignal::new(false);
    // Memo so a same-valued `me` replacement during recovery does not remount the rail.
    let chatless = Memo::new(move |_| ctx.me.get().is_some_and(|me| me.memberships.is_empty()));
    install_unauthorized_handler(ctx);

    // One switch, not twenty panels: the design's progressive-disclosure mechanism is a root
    // attribute every screen reads, not a per-screen setting.
    Effect::new(move |_| {
        let advanced = ctx.advanced.get();
        let root = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element());
        if let Some(root) = root {
            if advanced {
                let _ = root.set_attribute("data-adv", "on");
            } else {
                let _ = root.remove_attribute("data-adv");
            }
        }
    });

    // The theme is a root attribute too: every studio token flips from it.
    Effect::new(move |_| {
        let theme = ctx.theme.get();
        let root = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element());
        if let Some(root) = root {
            match theme {
                Some(theme) => {
                    let _ = root.set_attribute("data-theme", &theme);
                }
                None => {
                    let _ = root.remove_attribute("data-theme");
                }
            }
        }
    });

    // The router intercepts every same-origin anchor click (leptos_router's global click
    // listener) and scrolls to the fragment without moving focus. Activating the skip link
    // must put keyboard focus on the main region, so prevent that navigation and focus #main
    // directly.
    let skip_to_main = move |event: web_sys::MouseEvent| {
        event.prevent_default();
        let Some(main) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("main"))
        else {
            return;
        };
        if let Some(main) = main.dyn_ref::<web_sys::HtmlElement>() {
            let _ = main.focus();
        }
    };

    view! {
        <Router>
            <RouteTitle/>
            <div
                class="app"
                class:nav-open=move || nav_open.get()
                class:rail-open=move || ctx.rail_open.get()
            >
                <a class="skip-link" href="#main" on:click=skip_to_main>"Skip to content"</a>
                <Sidebar/>
                <div
                    class="nav-scrim"
                    hidden=move || !nav_open.get()
                    on:click=move |_| nav_open.set(false)
                ></div>
                <div class="shell">
                    <TopBar nav_open=nav_open/>
                    <main class="content" id="main" tabindex="-1">
                        <Canvas/>
                    </main>
                    <footer class="statusbar">
                        <span>
                            {move || {
                                format!(
                                    "role: {}",
                                    role_label(&ctx.role().unwrap_or_else(|| "member".to_owned())),
                                )
                            }}
                        </span>
                        <StatusRail/>
                        <span class="mono">
                            {move || {
                                ctx.active_tenant()
                                    .map(|tenant| tenant.tenant_id)
                                    .unwrap_or_default()
                            }}
                        </span>
                        <span class="muted">"Web"</span>
                    </footer>
                </div>
                <div
                    class="rail-scrim"
                    hidden=move || !ctx.rail_open.get()
                    on:click=move |_| ctx.rail_open.set(false)
                ></div>
                {move || {
                    (!chatless.get()).then(|| view! { <ChatRail/> })
                }}
                <Toast/>
                <Palette/>
                <RecordsOverlay/>
                <ShellInbox/>
                <DestinationMap/>
            </div>
        </Router>
    }
}

/// A refusal shown on the canvas: the RFC 9457 problem's sentence plus its machine `type` code
/// (`surface_mismatch`, `unknown_surface_action`, `invalid_context`, the action's own code).
#[derive(Clone, Debug, PartialEq, Eq)]
struct SurfaceNotice {
    message: String,
    code: Option<String>,
}

/// A recorded surface outcome shown on the canvas, with the machine state named on
/// `data-state` (a recorded decision, a pending quorum, a saved request, a turn).
#[derive(Clone, Debug, PartialEq, Eq)]
struct SurfaceStatus {
    message: String,
    state: &'static str,
}

/// The middle region of the shell (SPEC_V2 §6.9): the active conversation's hydrated A2UI
/// surface with a "back to destination" control when it has one, otherwise the route's
/// destination. `/copilot` is the canvas home when no surface is shown.
#[component]
fn Canvas() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let pathname = use_location().pathname;
    let navigate = use_navigate();
    let surface = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _events = ctx.conversation_events.get();
        let id = ctx.conversation.get();
        let client = ctx.client();
        async move {
            match id {
                Some(id) => fetch_surface(&client, &id).await,
                None => Ok(None),
            }
        }
    });
    // `conversation_events` bumps refetch the surface on every conversation frame and write, but
    // a refetch that re-emits the same document must not rebuild `SurfaceView`: its reactive
    // data model holds unsubmitted input, so a rebuild from the server document would wipe what
    // the person is typing. `Memo` compares with `PartialEq` and only notifies the view when the
    // fetched state actually changed.
    let surface_state = Memo::new(move |_| surface.get());
    let surface_retry = Callback::new(move |_| surface.refetch());
    let dismissed = RwSignal::new(Option::<String>::None);
    let surface_notice = RwSignal::new(Option::<SurfaceNotice>::None);
    let surface_status = RwSignal::new(Option::<SurfaceStatus>::None);
    let last_conversation = RwSignal::new(ctx.conversation.get_untracked());
    Effect::new(move |_| {
        let current = ctx.conversation.get();
        if last_conversation.get_untracked() != current {
            last_conversation.set(current);
            dismissed.set(None);
            surface_notice.set(None);
            surface_status.set(None);
        }
    });

    // Keep `<DestinationRoutes/>` mounted at a stable position: the router completes a
    // navigation (browser history update) from inside the flat routes view's rebuild, so
    // remounting `<Routes>` from a pathname-reading closure drops that completion and the
    // address bar stays on the old path even though the new screen renders. The surface is a
    // sibling branch over the destination, which CSS hides (not unmounts) while shown; no
    // wrapper element sits between `<main>` and the route's own `.page`, which shell checks read.
    view! {
        <DestinationRoutes/>
        {move || {
            let path = pathname.get();
            if ctx.conversation.get().is_some() {
                match surface_state.get() {
                    Some(Err(error)) => {
                        return view! {
                            <div class="canvas-error canvas-overlay">
                                <ErrorPanel error=error on_retry=surface_retry/>
                            </div>
                        }.into_any();
                    }
                    Some(Ok(Some(info)))
                        if dismissed.get().as_deref() != Some(info.surface_id.as_str()) =>
                    {
                        let back_label = destination_label(&path).to_owned();
                        let surface_id = info.surface_id.clone();
                        let surface_id_back = info.surface_id.clone();
                        let document = info.document.clone();
                        let kind = info.kind.clone();
                        let subject_kind = info.subject_kind.clone();
                        let subject_id = info.subject_id.clone();
                        let on_back = Callback::new(move |_: ()| {
                            surface_notice.set(None);
                            surface_status.set(None);
                            dismissed.set(Some(surface_id_back.clone()))
                        });
                        let ctx_for_action = ctx;
                        let navigate_for_action = navigate.clone();
                        let on_action = Callback::new(move |action: SurfaceAction| {
                            let Some(conversation_id) =
                                ctx_for_action.conversation.get_untracked()
                            else {
                                surface_notice.set(Some(SurfaceNotice {
                                    message: "No conversation is open for this surface."
                                        .to_owned(),
                                    code: None,
                                }));
                                return;
                            };
                            let payload = action.payload();
                            let action_surface_id = action.surface_id.clone();
                            let client = ctx_for_action.client();
                            let navigate = navigate_for_action.clone();
                            surface_notice.set(None);
                            surface_status.set(None);
                            leptos::task::spawn_local(async move {
                                let path = format!(
                                    "/api/copilot/conversations/{conversation_id}/surface/actions"
                                );
                                match client.post_problem(&path, payload).await {
                                    Ok(value) => {
                                        let result = value.get("result").and_then(Value::as_str);
                                        if result == Some("route") {
                                            if let Some(route) =
                                                value.get("route").and_then(Value::as_str)
                                            {
                                                dismissed.set(Some(action_surface_id));
                                                surface_status.set(None);
                                                let route = route.to_owned();
                                                if route.starts_with('/') {
                                                    navigate(&route, NavigateOptions::default());
                                                } else if let Some(window) = web_sys::window() {
                                                    let _ = window.location().set_href(&route);
                                                }
                                            }
                                        } else {
                                            let (message, state) = if result == Some("turn") {
                                                ctx_for_action.chat_proposal.set(
                                                    value
                                                        .get("proposal_id")
                                                        .and_then(Value::as_str)
                                                        .map(str::to_owned),
                                                );
                                                ("Turn recorded.".to_owned(), "turn")
                                            } else if result == Some("decision") {
                                                ctx_for_action.chat_proposal.set(None);
                                                decision_summary(&value)
                                            } else {
                                                ("Action recorded.".to_owned(), "action-recorded")
                                            };
                                            surface_status.set(Some(SurfaceStatus {
                                                message,
                                                state,
                                            }));
                                            ctx_for_action
                                                .conversation_events
                                                .update(|count| *count += 1);
                                        }
                                    }
                                    Err((error, problem)) => {
                                        let (message, code) =
                                            refusal_message(&error, &problem);
                                        surface_status.set(None);
                                        surface_notice
                                            .set(Some(SurfaceNotice { message, code }));
                                    }
                                }
                            });
                        });
                        return view! {
                            <SurfaceCanvas
                                surface_id=surface_id
                                kind=kind
                                subject_kind=subject_kind
                                subject_id=subject_id
                                document=document
                                back_label=back_label
                                notice=surface_notice
                                status=surface_status
                                on_back=on_back
                                on_action=on_action
                            />
                        }
                        .into_any();
                    }
                    _ => {}
                }
            }
            ().into_any()
        }}
    }
}

#[component]
fn SurfaceCanvas(
    surface_id: String,
    kind: String,
    subject_kind: String,
    subject_id: Option<String>,
    document: Value,
    back_label: String,
    notice: RwSignal<Option<SurfaceNotice>>,
    status: RwSignal<Option<SurfaceStatus>>,
    on_back: Callback<()>,
    on_action: Callback<SurfaceAction>,
) -> impl IntoView {
    // Accept/decline belongs to a project request's intake surface only: a clarification
    // question has its own declared `answer` button and must not offer a premature decision.
    let intake_request = (kind == "intake" && subject_kind == "project_request")
        .then(|| subject_id.clone())
        .flatten();
    view! {
        <section
            class="canvas-surface canvas-overlay"
            data-testid="canvas-surface"
            data-surface-id=surface_id
        >
            <header class="canvas-surface-head">
                <div class="canvas-surface-title">
                    <span class="pill muted">{kind}</span>
                    <span class="muted">"Live surface"</span>
                </div>
                <button
                    type="button"
                    class="btn small"
                    data-testid="surface-back"
                    on:click=move |_| on_back.run(())
                >
                    {format!("Back to {back_label}")}
                </button>
            </header>
            {move || notice.get().map(|notice| view! {
                <div
                    class="callout warn"
                    role="alert"
                    data-testid="surface-notice"
                    data-state="refused"
                    data-code=notice.code.clone().unwrap_or_default()
                >
                    <p>{notice.message}</p>
                </div>
            })}
            {move || status.get().map(|status| view! {
                <div
                    class="callout"
                    role="status"
                    data-testid="surface-status"
                    data-state=status.state
                >
                    <p>{status.message}</p>
                </div>
            })}
            <SurfaceView document=document on_action=on_action/>
            {intake_request.map(|request_id| view! {
                <IntakeDecisionPanel request_id=request_id notice=notice status=status/>
            })}
        </section>
    }
}

/// The status sentence and canvas `data-state` after a surface action answered
/// `result: "decision"`.
///
/// * `intake.submit` returns the updated `project_request` (`Request saved · stage … · status …`,
///   state `request-saved`).
/// * `approve`/`reject`/`answer` return the decided `approval` (`ApprovalOut`): its `status`
///   distinguishes a recorded terminal decision (`approved` / `rejected`, state
///   `decision-recorded`) from a dual-control quorum still pending (`pending` with `approvals`
///   of `required_decisions`, state `quorum-pending`). The `voided` (state `approval-voided`)
///   and `expired` (state `approval-expired`) arms are defensive: the real `approvals.decide`
///   refuses a non-pending gate with a 409 `conflict`, so the route never answers 200 with that
///   status (the e2e spec asserts the 409 refusal).
fn decision_summary(value: &Value) -> (String, &'static str) {
    if let Some(request) = value
        .get("project_request")
        .filter(|request| !request.is_null())
    {
        let mut message = String::from("Request saved");
        if let Some(stage) = request
            .get("stage")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|stage| !stage.is_empty())
        {
            message.push_str(&format!(" · stage {stage}"));
        }
        if let Some(status) = request
            .get("status")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|status| !status.is_empty())
        {
            message.push_str(&format!(" · status {status}"));
        }
        return (message, "request-saved");
    }
    if let Some(approval) = value.get("approval").filter(|approval| !approval.is_null()) {
        let status = approval
            .get("status")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default();
        let approvals = approval.get("approvals").and_then(Value::as_u64);
        let required = approval.get("required_decisions").and_then(Value::as_u64);
        return match status {
            "pending" => {
                let mut message = String::from("Decision recorded · quorum still pending");
                if let (Some(done), Some(need)) = (approvals, required) {
                    message.push_str(&format!(" ({done} of {need})"));
                }
                (message, "quorum-pending")
            }
            "approved" => (
                "Decision recorded · approved".to_owned(),
                "decision-recorded",
            ),
            "rejected" => (
                "Decision recorded · rejected".to_owned(),
                "decision-recorded",
            ),
            "voided" => ("Approval voided".to_owned(), "approval-voided"),
            "expired" => ("Approval expired".to_owned(), "approval-expired"),
            "" => ("Decision recorded.".to_owned(), "decision-recorded"),
            other => (
                format!("Decision recorded · status {other}"),
                "decision-recorded",
            ),
        };
    }
    ("Action recorded.".to_owned(), "action-recorded")
}

/// Render one RFC 9457 problem as the canvas refusal text: the classified error sentence (the
/// server's `detail`) plus its machine `type` code in brackets when the sentence does not already
/// carry it.
fn refusal_message(error: &ApiError, problem: &Problem) -> (String, Option<String>) {
    let code = problem
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|kind| !kind.is_empty())
        .map(str::to_owned);
    let message = match &code {
        Some(kind) if !error.to_string().contains(kind.as_str()) => {
            format!("{error} [{kind}]")
        }
        _ => error.to_string(),
    };
    (message, code)
}

/// Accept/decline controls for a `project_request` shown beneath its intake surface.
///
/// The row is read through `project_requests.get` (when the manifest offers it); Accept invokes
/// `project_requests.approve` and Decline invokes `project_requests.reject`, both as the
/// signed-in caller. A refusal lands in the canvas `notice` (`surface-notice`) with its machine
/// code; a decision bumps `conversation_events` so the intake surface and the row both refetch.
#[component]
fn IntakeDecisionPanel(
    request_id: String,
    notice: RwSignal<Option<SurfaceNotice>>,
    status: RwSignal<Option<SurfaceStatus>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let busy = RwSignal::new(false);
    let request_id_for_read = request_id.clone();
    let request = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _events = ctx.conversation_events.get();
        let can_read = ctx.has_action("project_requests.get");
        let id = request_id_for_read.clone();
        let client = ctx.client();
        async move {
            if !can_read {
                return Ok::<Option<Value>, ApiError>(None);
            }
            let invocation = client
                .invoke(
                    "project_requests.get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });
    let retry = Callback::new(move |_| request.refetch());
    let request_id_for_decide = request_id.clone();
    let decide = Callback::new(move |(action, outcome): (&'static str, &'static str)| {
        let id = request_id_for_decide.clone();
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        status.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .client()
                .invoke_problem(action, json!({ "id": id }), InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    let row = invocation.output;
                    let request_status = row
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim()
                        .to_owned();
                    let stage = row
                        .get("stage")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim()
                        .to_owned();
                    let mut message = outcome.to_owned();
                    if !request_status.is_empty() {
                        message.push_str(&format!(" · status {request_status}"));
                    }
                    if !stage.is_empty() {
                        message.push_str(&format!(" · stage {stage}"));
                    }
                    status.set(Some(SurfaceStatus {
                        message,
                        state: "decision-recorded",
                    }));
                    ctx.conversation_events.update(|count| *count += 1);
                }
                Err((error, problem)) => {
                    let (message, code) = refusal_message(&error, &problem);
                    notice.set(Some(SurfaceNotice { message, code }));
                }
            }
            busy.set(false);
        });
    });
    let decidable = move || match request.get() {
        Some(Ok(Some(row))) => {
            // Accept/decline only where the server's approve precondition ("project_requests.approve")
            // would accept the row: draft or rejected, staged `proposed`, and every intake field set.
            let status_ok =
                row.get("status")
                    .and_then(Value::as_str)
                    .is_some_and(|request_status| {
                        request_status == "draft" || request_status == "rejected"
                    });
            let field_set = |key: &str| {
                row.get(key)
                    .and_then(Value::as_str)
                    .is_some_and(|value| !value.trim().is_empty())
            };
            let outputs_ok = row
                .get("outputs")
                .and_then(Value::as_array)
                .is_some_and(|items| !items.is_empty());
            let stage_ok = row.get("stage").and_then(Value::as_str) == Some("proposed");
            status_ok
                && stage_ok
                && field_set("objective")
                && field_set("size_estimate")
                && field_set("complexity")
                && field_set("autonomy")
                && outputs_ok
        }
        _ => false,
    };
    let can_approve = ctx.has_action("project_requests.approve");
    let can_decline = ctx.has_action("project_requests.reject");
    view! {
        <section class="panel" style="margin-top:12px" data-testid="intake-decision">
            <div class="ph">
                <span>"Project request"</span>
                <span class="muted mono">{short_id(Some(&request_id))}</span>
            </div>
            {move || match request.get() {
                Some(Ok(Some(row))) => {
                    let request_status = row
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_owned();
                    let stage = row
                        .get("stage")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_owned();
                    let objective = row
                        .get("objective")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim()
                        .to_owned();
                    view! {
                        <p class="muted" data-testid="intake-request-state">
                            {format!("{request_status} · stage {stage}")}
                        </p>
                        {(!objective.is_empty()).then(|| view! {
                            <p data-testid="intake-request-objective">{objective}</p>
                        })}
                    }
                    .into_any()
                }
                Some(Err(error)) => view! {
                    <div class="callout warn" role="alert" data-testid="intake-request-error">
                        <p>{error.to_string()}</p>
                        <button class="btn small" on:click=move |_| retry.run(())>
                            "Try again"
                        </button>
                    </div>
                }
                .into_any(),
                Some(Ok(None)) => ().into_any(),
                None => view! { <p class="muted">"Reading the request…"</p> }.into_any(),
            }}
            {(can_approve || can_decline).then(|| view! {
                <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:8px">
                    {can_approve.then(|| view! {
                        <button
                            type="button"
                            class="btn primary"
                            data-testid="intake-accept"
                            disabled=move || busy.get() || !decidable()
                            on:click=move |_| decide.run(("project_requests.approve", "Request accepted"))
                        >
                            "Accept request"
                        </button>
                    })}
                    {can_decline.then(|| view! {
                        <button
                            type="button"
                            class="btn"
                            data-testid="intake-decline"
                            disabled=move || busy.get() || !decidable()
                            on:click=move |_| decide.run(("project_requests.reject", "Request declined"))
                        >
                            "Decline request"
                        </button>
                    })}
                </div>
            })}
        </section>
    }
}

#[component]
fn DestinationRoutes() -> impl IntoView {
    view! {
        <Routes fallback=|| view! { <p class="muted">"No such page."</p> }>
            <Route path=path!("/") view=Today/>
            <Route path=path!("/boards") view=BoardIndex/>
            <Route path=path!("/board/:board_id") view=BoardScreen/>
            <Route path=path!("/card/:card_id") view=Cockpit/>
            <Route path=path!("/runs") view=RunQueue/>
            <Route path=path!("/approvals") view=Approvals/>
            <Route path=path!("/modes") view=ModesScreen/>
            <Route path=path!("/audit") view=AuditScreen/>
            <Route path=path!("/halt") view=HaltScreen/>
            <Route path=path!("/runs/:run_id") view=RunDetail/>
            <Route path=path!("/design/requirements") view=RequirementsScreen/>
            <Route path=path!("/design/requirements/:id") view=RequirementDetail/>
            <Route path=path!("/design/models") view=ModelsScreen/>
            <Route path=path!("/architecture") view=SystemArchitectureScreen/>
            <Route path=path!("/data") view=DataGovernanceScreen/>
            <Route path=path!("/sales") view=SalesScreen/>
            <Route path=path!("/marketing") view=MarketingScreen/>
            <Route path=path!("/content") view=ContentWorkbenchScreen/>
            <Route path=path!("/strategy/business-model-canvas") view=BusinessModelCanvasScreen/>
            <Route path=path!("/strategy/operating-model") view=OperatingModelScreen/>
            <Route path=path!("/strategy/go-to-market") view=GoToMarketScreen/>
            <Route path=path!("/design/models/:model_id") view=ModelDetail/>
            <Route path=path!("/build/processes") view=ProcessesScreen/>
            <Route path=path!("/build/processes/:process_id") view=ProcessDetail/>
            <Route path=path!("/build/process-map") view=ProcessMapList/>
            <Route path=path!("/build/process-map/:map_id") view=ProcessMapDetail/>
            <Route path=path!("/search") view=SearchScreen/>
            <Route path=path!("/measure/usage") view=Usage/>
            <Route path=path!("/spend") view=SpendScreen/>
            <Route path=path!("/measure/prompt-audit") view=PromptAuditScreen/>
            <Route path=path!("/recipes") view=RecipesScreen/>
            <Route path=path!("/evals/benchmarks") view=Benchmarks/>
            <Route path=path!("/evals/benchmarks/run/:run_id") view=BenchmarkRunDetail/>
            <Route path=path!("/evals/improvement") view=Improvement/>
            <Route path=path!("/evals") view=Evals/>
            <Route path=path!("/evals/:eval_id") view=EvalDetail/>
            <Route path=path!("/evals/:eval_id/:tab") view=EvalDetail/>
            <Route path=path!("/settings/members") view=Members/>
            <Route path=path!("/settings/roles") view=Roles/>
            <Route path=path!("/settings/services") view=Services/>
            <Route path=path!("/settings/inference") view=LegacyInferenceRoute/>
            <Route path=path!("/settings/admin") view=AdminScreen/>
            <Route path=path!("/copilot") view=CopilotScreen/>
            <Route path=path!("/procedures") view=ProceduresScreen/>
            <Route path=path!("/authoring") view=Authoring/>
            <Route path=path!("/improve") view=Improve/>
            <Route path=path!("/operations") view=Operations/>
            <Route path=path!("/platform") view=Platform/>
            <Route path=path!("/portfolio") view=PortfolioScreen/>
            <Route path=path!("/portfolio/:programme_id") view=PortfolioScreen/>
            <Route path=path!("/programme") view=ProgrammeScreen/>
            <Route path=path!("/organisation") view=OrganisationScreen/>
            <Route path=path!("/organisation/chart") view=OrgChartScreen/>
            <Route path=path!("/organisation/raci") view=RaciScreen/>
            <Route path=path!("/organisation/positions/:id") view=PositionSeatScreen/>
            <Route path=path!("/jobs") view=JobsScreen/>
            <Route path=path!("/agents") view=AgentsScreen/>
            <Route path=path!("/decisions") view=DecisionInboxScreen/>
            <Route path=path!("/project-types") view=ProjectTypesScreen/>
            <Route path=path!("/execution") view=ExecutionScreen/>
            <Route path=path!("/outputs") view=OutputsScreen/>
            <Route path=path!("/projects") view=ProjectsIndex/>
            <Route path=path!("/projects/:project_id") view=ProjectWorkspace/>
            <Route path=path!("/projects/:project_id/wp/:card_id") view=WorkPackageBoardScreen/>
            <Route path=path!("/repositories") view=RepositoriesScreen/>
            <Route path=path!("/development") view=DevelopmentScreen/>
            <Route path=path!("/issues") view=IssuesScreen/>
            <Route path=path!("/plan") view=PlanScreen/>
            <Route path=path!("/risks") view=RisksScreen/>
            <Route path=path!("/governance") view=GovernanceScreen/>
            <Route path=path!("/meetings") view=MeetingsScreen/>
            <Route path=path!("/meetings/:id") view=MeetingRoomScreen/>
            <Route path=path!("/validation") view=ValidationScreen/>
            <Route path=path!("/proofs") view=ProofsScreen/>
            <Route path=path!("/research/protocols") view=ResearchProtocolsScreen/>
            <Route path=path!("/research/corpus") view=ResearchCorpusScreen/>
            <Route path=path!("/research/screening") view=ResearchScreeningScreen/>
            <Route path=path!("/research/evidence") view=ResearchEvidenceScreen/>
            <Route path=path!("/research/analysis") view=ResearchAnalysisScreen/>
            <Route path=path!("/research/outputs") view=ResearchOutputsScreen/>
            <Route path=path!("/research/business") view=BusinessResearchScreen/>
            <Route path=path!("/metering") view=Metering/>
            <Route path=path!("/tools") view=Tools/>
            <Route path=path!("/storyboards") view=Storyboards/>
            <Route path=path!("/storyboards/:id") view=StoryboardReview/>
            <Route path=path!("/studio") view=StudioScreen/>
            // M5V W4: the video editor is nested under the bench (`/studio/edit/:card_id`),
            // a one-line deviation from the design's `/studio/:card_id` because the
            // two-segment `:tool` bench already owns `/studio/<slug>`.
            <Route path=path!("/studio/edit/:card_id") view=StudioEditorScreen/>
            <Route path=path!("/studio/:tool") view=StudioScreen/>
            <Route path=path!("/design/adm") view=ArchitectureScreen/>
            <Route path=path!("/documents") view=DocumentsScreen/>
            <Route path=path!("/review") view=ReviewScreen/>
            <Route path=path!("/knowledge") view=KnowledgeScreen/>
            <Route path=path!("/knowledge/sources") view=KnowledgeScreen/>
            <Route path=path!("/knowledge/memory") view=KnowledgeScreen/>
            <Route path=path!("/measure") view=MeasureScreen/>
            <Route path=path!("/feedback") view=FeedbackScreen/>
        </Routes>
    }
}

#[component]
fn TopBar(nav_open: RwSignal<bool>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let pathname = use_location().pathname;
    let navigate = use_navigate();
    let go_home = move |_| navigate("/", NavigateOptions::default());

    let toggle_advanced = move |_| {
        let next = !ctx.advanced.get_untracked();
        ctx.advanced.set(next);
        crate::state::local_set(crate::state::ADVANCED_KEY, if next { "1" } else { "0" });
    };
    let toggle_theme = move |_| {
        let next = if ctx.theme.get_untracked().as_deref() == Some("dark") {
            "light"
        } else {
            "dark"
        };
        ctx.theme.set(Some(next.to_owned()));
        crate::state::local_set(crate::state::THEME_KEY, next);
    };
    let sign_out = move |_| {
        let config = ctx.config.get_untracked();
        clear_local_session(ctx);
        leptos::task::spawn_local(async move {
            if let Err(error) = auth::sign_out(config).await {
                ctx.toast.set(Some(error.to_string()));
            }
        });
    };

    view! {
        <header class="topbar">
            <button
                class="icon-button mobile-menu"
                aria-label="Toggle navigation"
                aria-expanded=move || nav_open.get().to_string()
                on:click=move |_| nav_open.update(|open| *open = !*open)
            >
                "☰"
            </button>
            <div class="breadcrumb">
                <span class="tenant-mark">{move || tenant_mark(&ctx)}</span>
                <button type="button" on:click=go_home>
                    {move || {
                        ctx.active_tenant()
                            .map(|tenant| tenant.name)
                            .unwrap_or_default()
                    }}
                </button>
                <span class="slash">"/"</span>
                <span>{move || destination_label(&pathname.get())}</span>
            </div>
            <div class="top-actions">
                <button
                    type="button"
                    class="icon-button rail-toggle"
                    data-testid="chat-rail-toggle"
                    aria-label="Toggle chat rail"
                    aria-controls="chat-rail"
                    aria-expanded=move || ctx.rail_open.get().to_string()
                    on:click=move |_| ctx.rail_open.update(|open| *open = !*open)
                >
                    "Chat"
                </button>
                {move || ctx.config.get().and_then(|c| c.game_url).filter(|url| !url.trim().is_empty()).map(|url| view! {
                    <a class="search-button" href=url target="_blank" rel="noopener" data-testid="game-link">"Gemba Walk"</a>
                })}
                <button
                    class="search-button"
                    aria-label="Search screens, objects and actions"
                    on:click=move |_| ctx.palette_open.set(true)
                >
                    "Search workspace " <kbd>"⌘ K"</kbd>
                </button>
                <InboxButton/>
                <button
                    class="icon-button"
                    aria-label="Switch color theme"
                    on:click=toggle_theme
                >
                    "◐"
                </button>
                {move || ctx.me.get().map(|me| {
                    let name = me.principal.display_name;
                    view! {
                        <span class="user-avatar who" title=name.clone()>{initials(&name)}</span>
                    }
                })}
                <button
                    type="button"
                    class="sign-out-button"
                    data-testid="sign-out"
                    aria-label="Sign out"
                    title="Sign out"
                    on:click=sign_out
                >
                    "Sign out"
                </button>
                <button
                    class="toggle"
                    on:click=toggle_advanced
                    aria-pressed=move || ctx.advanced.get().to_string()
                    title="Show ids, versions, action names and raw JSON on every screen"
                >
                    <span class="switch"></span>
                    "Advanced"
                </button>
            </div>
        </header>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let role = move || ctx.role().unwrap_or_else(|| "member".to_owned());

    let on_tenant = move |event: web_sys::Event| {
        let tenant = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
            .map(|select| select.value())
            .unwrap_or_default();
        if !tenant.is_empty() {
            ctx.switch_tenant(tenant);
        }
    };

    view! {
        <aside id="sidebar" class="sidebar" aria-label="Main navigation">
            <div class="brand">
                <span class="brand-mark" aria-hidden="true">"C"</span>
                <div>
                    <div class="brand-word">"Conveyor"</div>
                    <div class="brand-sub">"the work, not the workflow"</div>
                </div>
            </div>
            {move || ctx.me.get().map(|me| {
                let selected = ctx
                    .tenant
                    .get()
                    .or_else(|| me.active_tenant.as_ref().map(|t| t.tenant_id.clone()))
                    .unwrap_or_default();
                if me.memberships.is_empty() {
                    view! {
                        <div class="tenant-switch">
                            <span class="tenant-mark">{tenant_mark(&ctx)}</span>
                            <select class="tenant-select" aria-label="Active tenant" disabled=true>
                                <option value="" selected=move || true>
                                    "No workspace membership"
                                </option>
                            </select>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="tenant-switch">
                            <span class="tenant-mark">{tenant_mark(&ctx)}</span>
                            <select class="tenant-select" aria-label="Active tenant" on:change=on_tenant>
                                {me.memberships.iter().map(|membership| {
                                    let id = membership.tenant_id.clone();
                                    let current = selected.clone();
                                    let id_for_selected = id.clone();
                                    let label = format!("{} · {}", membership.name, membership.slug);
                                    view! {
                                        <option
                                            value=id
                                            selected=move || current == id_for_selected
                                        >
                                            {label}
                                        </option>
                                    }
                                }).collect_view()}
                            </select>
                        </div>
                    }.into_any()
                }
            })}
            <nav>
                {move || NAV
                    .iter()
                    .map(|group| {
                        let items = group
                            .items
                            .iter()
                            .map(|destination| {
                                permitted(&ctx, destination.gate).then(|| {
                                    view! {
                                        <NavLink href=destination.href exact=destination.exact>
                                            {destination.label}
                                        </NavLink>
                                    }
                                })
                            })
                            .collect_view();
                        view! {
                            <div class="nav-group">
                                <div class="nav-label">{group.label}</div>
                                {items}
                            </div>
                        }
                    })
                    .collect_view()}
            </nav>
            <div class="sidebar-bottom">
                <RolePresetPicker/>
                <span class="muted mono">{move || format!("role: {}", role_label(&role()))}</span>
            </div>
        </aside>
    }
}

/// A destination link. The active state is both the `active` class (what `shell.css` styles)
/// and the router's own `aria-current="page"`; the class is derived from `use_location` because
/// `A`'s aria-current reflects its own matching, which this mirrors segment-for-segment.
#[component]
fn NavLink(href: &'static str, #[prop(optional)] exact: bool, children: Children) -> impl IntoView {
    let pathname = use_location().pathname;
    let class = move || {
        let path = pathname.get();
        let active = if exact || href == "/" {
            path == href
        } else {
            path == href || path.starts_with(&format!("{href}/"))
        };
        if active {
            "nav-link active"
        } else {
            "nav-link"
        }
    };
    view! {
        <A href=href exact=exact attr:class=class>
            {children()}
        </A>
    }
}

/// The breadcrumb and sidebar tenant mark: the active tenant's initial.
fn tenant_mark(ctx: &AppCtx) -> String {
    ctx.active_tenant()
        .and_then(|tenant| tenant.name.chars().next())
        .map(|character| character.to_uppercase().to_string())
        .unwrap_or_default()
}

/// The avatar's initials from a display name ("George Dekker" → "GD").
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    match (words.next(), words.last()) {
        (Some(first), Some(last)) => format!(
            "{}{}",
            first.chars().next().unwrap_or_default().to_uppercase(),
            last.chars().next().unwrap_or_default().to_uppercase()
        ),
        (Some(first), None) => first
            .chars()
            .next()
            .unwrap_or_default()
            .to_uppercase()
            .to_string(),
        (None, _) => String::new(),
    }
}

/// The breadcrumb's page label for a route path, drawn from the nav's own vocabulary.
fn destination_label(path: &str) -> &'static str {
    const DESTINATIONS: &[(&str, &str)] = &[
        ("/organisation/chart", "Org chart"),
        ("/organisation/raci", "RACI"),
        ("/organisation/positions", "Organisation"),
        ("/organisation", "Organisation"),
        ("/settings/members", "Members"),
        ("/settings/roles", "Roles & permissions"),
        ("/settings/services", "Services"),
        ("/settings/inference", "Services"),
        ("/settings/admin", "Admin"),
        ("/design/requirements", "Requirements"),
        ("/design/models", "Architecture"),
        ("/design/adm", "Architecture capability"),
        ("/knowledge/sources", "Sources & retrieval"),
        ("/knowledge/memory", "Memory"),
        ("/knowledge", "Knowledge design"),
        ("/architecture", "System architecture"),
        ("/data", "Data governance"),
        ("/strategy/business-model-canvas", "Business Model Canvas"),
        ("/strategy/operating-model", "Operating Model"),
        ("/strategy/go-to-market", "Go-To-Market"),
        ("/sales", "Sales pipeline"),
        ("/marketing", "Marketing & GTM"),
        ("/build/processes", "Build"),
        ("/build/process-map", "Process map"),
        ("/evals/benchmarks", "Benchmarks"),
        ("/evals/improvement", "Improvement"),
        ("/evals", "Evals"),
        ("/measure/usage", "Usage & cache"),
        ("/measure/prompt-audit", "Prompt audit"),
        ("/measure", "Measure"),
        ("/meetings", "Meetings"),
        ("/procedures", "Procedures"),
        ("/authoring", "Authoring"),
        ("/portfolio", "Portfolio"),
        ("/outputs", "Outputs"),
        ("/projects", "Projects"),
        ("/programme", "Programme"),
        ("/boards", "Board"),
        ("/board", "Board"),
        ("/card", "Card"),
        ("/runs", "Runs"),
        ("/approvals", "Approvals"),
        ("/modes", "Modes"),
        ("/audit", "Audit"),
        ("/halt", "Halt"),
        ("/spend", "Spend"),
        ("/plan", "Plan"),
        ("/risks", "Risks"),
        ("/governance", "Governance"),
        ("/execution", "Execution room"),
        ("/operations", "Operations"),
        ("/platform", "Platform"),
        ("/feedback", "Feedback"),
        ("/copilot", "Copilot"),
        ("/improve", "Improve"),
        ("/metering", "Metering"),
        ("/tools", "Tools"),
        ("/storyboards", "Storyboards"),
        ("/studio", "Content studio"),
        ("/search", "Search"),
        ("/jobs", "Jobs"),
        ("/agents", "Agents"),
        ("/decisions", "Decisions"),
        ("/project-types", "Project types"),
        ("/validation", "Validation"),
        ("/proofs", "Proofs"),
        ("/research/protocols", "Research protocols"),
        ("/research/corpus", "Research corpus"),
        ("/research/screening", "Research screening"),
        ("/research/evidence", "Research evidence"),
        ("/research/analysis", "Research analysis"),
        ("/research/outputs", "Research outputs"),
        ("/research/business", "Business research"),
        ("/", "Today"),
    ];
    for &(prefix, label) in DESTINATIONS {
        if path == prefix || (prefix != "/" && path.starts_with(&format!("{prefix}/"))) {
            return label;
        }
    }
    "Workspace"
}

#[component]
fn Toast() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        {move || ctx.toast.get().map(|message| view! {
            <div class="toast" role="status">
                <span>{message}</span>
                <button class="btn small" on:click=move |_| ctx.toast.set(None)>"Dismiss"</button>
            </div>
        })}
    }
}

/// Permission labels are the owner's: the tenant owns itself; `admin` is the tenant-admin.
pub fn role_label(role: &str) -> &'static str {
    match role {
        "owner" | "admin" => "Tenant admin",
        "member" => "Member",
        "viewer" => "Viewer",
        "kata_executor" => "Machine",
        _ => "Member",
    }
}
