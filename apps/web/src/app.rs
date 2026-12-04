//! The application root: one boot, then the nine-destination shell.
//!
//! The boot is deliberately small: load `/config.json`, finish an OIDC redirect if there is
//! one, read `/api/me`, read the role-filtered manifest. Everything after that is a screen.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;
use wasm_bindgen::JsCast;

use crate::api::{ApiError, Manifest};
use crate::auth;
use crate::palette::Palette;
use crate::screens::admin::AdminScreen;
use crate::screens::agents::AgentsScreen;
use crate::screens::approvals::Approvals;
use crate::screens::architecture::ArchitectureScreen;
use crate::screens::authoring::Authoring;
use crate::screens::benchmarks::{BenchmarkRunDetail, Benchmarks};
use crate::screens::boards::{BoardIndex, BoardScreen};
use crate::screens::cockpit::Cockpit;
use crate::screens::copilot::CopilotScreen;
use crate::screens::decision_inbox::DecisionInboxScreen;
use crate::screens::evals::{EvalDetail, Evals};
use crate::screens::execution::ExecutionScreen;
use crate::screens::feedback::FeedbackScreen;
use crate::screens::improve::Improve;
use crate::screens::improvement::Improvement;
use crate::screens::inference::InferenceEndpoint;
use crate::screens::jobs::JobsScreen;
use crate::screens::knowledge::KnowledgeScreen;
use crate::screens::measure::MeasureScreen;
use crate::screens::meetings::{MeetingRoomScreen, MeetingsScreen};
use crate::screens::members::Members;
use crate::screens::memory::MemoryScreen;
use crate::screens::metering::Metering;
use crate::screens::models::{ModelDetail, ModelsScreen};
use crate::screens::operations::Operations;
use crate::screens::org_chart::{OrgChartScreen, PositionSeatScreen, RaciScreen};
use crate::screens::organisation::OrganisationScreen;
use crate::screens::plan::PlanScreen;
use crate::screens::platform::Platform;
use crate::screens::procedures::ProceduresScreen;
use crate::screens::process_map::{ProcessMapDetail, ProcessMapList};
use crate::screens::processes::{ProcessDetail, ProcessesScreen};
use crate::screens::project_types::ProjectTypesScreen;
use crate::screens::prompt_audit::PromptAuditScreen;
use crate::screens::recipes::RecipesScreen;
use crate::screens::requirements::{RequirementDetail, RequirementsScreen};
use crate::screens::roles::Roles;
use crate::screens::run_detail::RunDetail;
use crate::screens::runs::RunQueue;
use crate::screens::search::SearchScreen;
use crate::screens::sign_in::SignIn;
use crate::screens::sources::SourcesScreen;
use crate::screens::system_architecture::SystemArchitectureScreen;
use crate::screens::today::Today;
use crate::screens::tools::Tools;
use crate::screens::usage::Usage;
use crate::screens::v2::{PortfolioScreen, ProgrammeScreen};
use crate::screens::validation::ValidationScreen;
use crate::state::AppCtx;

async fn run_boot(ctx: AppCtx) -> Result<(), ApiError> {
    let config = auth::load_config().await;
    ctx.config.set(config.clone());
    let mut token = None;
    if let Some(config) = &config {
        token = auth::complete_login(config).await?;
    }
    ctx.token.set(token);

    // A tenant persisted by an older session may no longer be a membership. Retry once
    // without it; with one membership the server resolves the row itself.
    let client = ctx.client();
    let me = match auth::load_me(&client).await {
        Ok(me) => me,
        Err(ApiError::Forbidden(_)) if ctx.tenant.get_untracked().is_some() => {
            ctx.tenant.set(None);
            crate::state::local_remove(crate::state::TENANT_KEY);
            auth::load_me(&ctx.client()).await?
        }
        Err(error) => return Err(error),
    };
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
    ctx.manifest.set(Some(manifest));
    Ok(())
}

#[component]
pub fn App() -> impl IntoView {
    let ctx = AppCtx::new();
    provide_context(ctx);
    let boot = LocalResource::new(move || async move { run_boot(ctx).await });

    view! {
        {move || match boot.get() {
            None => view! {
                <div class="boot"><p class="muted">"Starting Conveyor…"</p></div>
            }.into_any(),
            Some(Ok(())) => view! { <Shell/> }.into_any(),
            Some(Err(ApiError::Unauthenticated)) => view! { <SignIn/> }.into_any(),
            Some(Err(error)) => view! { <Fatal error=error/> }.into_any(),
        }}
    }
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

    view! {
        <Router>
            <div class="app" class:nav-open=move || nav_open.get()>
                <Sidebar/>
                <div
                    class="nav-scrim"
                    hidden=move || !nav_open.get()
                    on:click=move |_| nav_open.set(false)
                ></div>
                <div class="shell">
                    <TopBar nav_open=nav_open/>
                    <main class="content">
                        <Routes fallback=|| view! { <p class="muted">"No such page."</p> }>
                            <Route path=path!("/") view=Today/>
                            <Route path=path!("/boards") view=BoardIndex/>
                            <Route path=path!("/board/:board_id") view=BoardScreen/>
                            <Route path=path!("/card/:card_id") view=Cockpit/>
                            <Route path=path!("/runs") view=RunQueue/>
                            <Route path=path!("/approvals") view=Approvals/>
                            <Route path=path!("/runs/:run_id") view=RunDetail/>
                            <Route path=path!("/design/requirements") view=RequirementsScreen/>
                            <Route path=path!("/design/requirements/:id") view=RequirementDetail/>
                            <Route path=path!("/design/models") view=ModelsScreen/>
                            <Route path=path!("/architecture") view=SystemArchitectureScreen/>
                            <Route path=path!("/design/models/:model_id") view=ModelDetail/>
                            <Route path=path!("/build/processes") view=ProcessesScreen/>
                            <Route path=path!("/build/processes/:process_id") view=ProcessDetail/>
                            <Route path=path!("/build/process-map") view=ProcessMapList/>
                            <Route path=path!("/build/process-map/:map_id") view=ProcessMapDetail/>
                            <Route path=path!("/search") view=SearchScreen/>
                            <Route path=path!("/measure/usage") view=Usage/>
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
                            <Route path=path!("/settings/inference") view=InferenceEndpoint/>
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
                            <Route path=path!("/plan") view=PlanScreen/>
                            <Route path=path!("/meetings") view=MeetingsScreen/>
                            <Route path=path!("/meetings/:id") view=MeetingRoomScreen/>
                            <Route path=path!("/validation") view=ValidationScreen/>
                            <Route path=path!("/metering") view=Metering/>
                            <Route path=path!("/tools") view=Tools/>
                            <Route path=path!("/design/adm") view=ArchitectureScreen/>
                            <Route path=path!("/knowledge") view=KnowledgeScreen/>
                            <Route path=path!("/knowledge/sources") view=SourcesScreen/>
                            <Route path=path!("/knowledge/memory") view=MemoryScreen/>
                            <Route path=path!("/measure") view=MeasureScreen/>
                            <Route path=path!("/feedback") view=FeedbackScreen/>
                        </Routes>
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
                <Toast/>
                <Palette/>
            </div>
        </Router>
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
                    class="search-button"
                    aria-label="Search screens, objects and actions"
                    on:click=move |_| ctx.palette_open.set(true)
                >
                    "Search workspace " <kbd>"⌘ K"</kbd>
                </button>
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
                }
            })}
            <nav>
                <div class="nav-group">
                    <div class="nav-label">"Portfolio & plan"</div>
                    <NavLink href="/" exact=true>"Today"</NavLink>
                    <NavLink href="/portfolio">"Portfolio"</NavLink>
                    {move || ctx.has_action("programmes.list").then(|| view! {
                        <NavLink href="/programme">"Programme"</NavLink>
                    })}
                    <NavLink href="/boards">"Board"</NavLink>
                    <NavLink href="/runs">"Runs"</NavLink>
                    {move || ctx.has_action("industries.list").then(|| view! {
                        <NavLink href="/organisation">"Organisation"</NavLink>
                    })}
                    {move || ctx.has_action("procedures.list").then(|| view! {
                        <NavLink href="/procedures">"Procedures"</NavLink>
                    })}
                    {move || ctx.has_action("authoring.assets").then(|| view! {
                        <NavLink href="/authoring">"Authoring"</NavLink>
                    })}
                    {move || ctx.has_action("metrics.flow").then(|| view! {
                        <NavLink href="/improve">"Improve"</NavLink>
                    })}
                    {move || ctx.has_action("workers.list").then(|| view! {
                        <NavLink href="/operations">"Operations"</NavLink>
                    })}
                    {move || ctx.has_action("runs.list").then(|| view! {
                        <NavLink href="/execution">"Execution room"</NavLink>
                    })}
                    {move || ctx.has_action("approvals.list").then(|| view! {
                        <NavLink href="/approvals">"Approvals"</NavLink>
                    })}
                    {move || ctx.has_action("wbs.list").then(|| view! {
                        <NavLink href="/plan">"Plan"</NavLink>
                    })}
                    {move || ctx.has_action("meetings.list").then(|| view! {
                        <NavLink href="/meetings">"Meetings"</NavLink>
                    })}
                </div>
                <div class="nav-group">
                    <div class="nav-label">"Organisation"</div>
                    {move || ctx.has_action("jobs.list").then(|| view! {
                        <NavLink href="/organisation">"Organisation"</NavLink>
                    })}
                    {move || ctx.has_action("positions.chart").then(|| view! {
                        <NavLink href="/organisation/chart">"Org chart"</NavLink>
                    })}
                    {move || ctx.has_action("raci.matrix").then(|| view! {
                        <NavLink href="/organisation/raci">"RACI"</NavLink>
                    })}
                    {move || ctx.has_action("tools.list").then(|| view! {
                        <NavLink href="/tools">"Tools"</NavLink>
                    })}
                    {move || ctx.has_action("members.list").then(|| view! {
                        <NavLink href="/settings/members">"Members"</NavLink>
                    })}
                    {move || ctx.has_action("roles.policy_get").then(|| view! {
                        <NavLink href="/settings/roles">"Roles & permissions"</NavLink>
                    })}
                    {move || ctx.has_action("inference_endpoint.set").then(|| view! {
                        <NavLink href="/settings/inference">"Inference endpoint"</NavLink>
                    })}
                </div>
                <div class="nav-group">
                    <div class="nav-label">"Procedures & authoring"</div>
                    {move || ctx.has_action("processes.list").then(|| view! {
                        <NavLink href="/build/processes">"Build"</NavLink>
                    })}
                    {move || ctx.has_action("process_maps.list").then(|| view! {
                        <NavLink href="/build/process-map">"Process map"</NavLink>
                    })}
                    {move || ctx.has_action("procedures.list").then(|| view! {
                        <NavLink href="/procedures">"Procedures"</NavLink>
                    })}
                    {move || ctx.has_action("authoring.assets").then(|| view! {
                        <NavLink href="/authoring">"Authoring"</NavLink>
                    })}
                </div>
                <div class="nav-group">
                    <div class="nav-label">"Govern & design"</div>
                    {move || ctx.has_action("requirements.list").then(|| view! {
                        <NavLink href="/design/requirements">"Requirements"</NavLink>
                    })}
                    {move || ctx.has_action("models.list").then(|| view! {
                        <NavLink href="/design/models">"Architecture"</NavLink>
                    })}
                    {move || ctx.has_action("architecture.profile_get").then(|| view! {
                        <NavLink href="/design/adm">"Architecture capability"</NavLink>
                    })}
                    {move || ctx.has_action("models.list").then(|| view! {
                        <NavLink href="/architecture">"System architecture"</NavLink>
                    })}
                    {move || ctx.has_action("actions.list").then(|| view! {
                        <NavLink href="/settings/admin">"Admin"</NavLink>
                    })}
                </div>
                <div class="nav-group">
                    <div class="nav-label">"Knowledge & memory"</div>
                    <NavLink href="/search">"Search"</NavLink>
                    {move || ctx.has_action("job_catalogue.list").then(|| view! {
                        <NavLink href="/knowledge">"Knowledge design"</NavLink>
                    })}
                    {move || ctx.has_action("knowledge.query").then(|| view! {
                        <NavLink href="/knowledge/sources">"Sources & retrieval"</NavLink>
                    })}
                    {move || ctx.has_action("memory.recall").then(|| view! {
                        <NavLink href="/knowledge/memory">"Memory"</NavLink>
                    })}
                </div>
                <div class="nav-group">
                    <div class="nav-label">"Measure & improve"</div>
                    {move || (ctx.has_action("metrics.usage")
                        || ctx.has_action("evals.list")
                        || ctx.has_action("inference_calls.list")).then(|| view! {
                        <NavLink href="/measure">"Measure"</NavLink>
                    })}
                    {move || (ctx.has_action("coach.triage") || ctx.has_action("kata.open")).then(|| view! {
                        <NavLink href="/improve">"Improve"</NavLink>
                    })}
                    {move || ctx.has_action("metrics.usage").then(|| view! {
                        <NavLink href="/metering">"Metering"</NavLink>
                    })}
                    {move || (ctx.has_action("inference_usage.report")
                        && ctx.has_action("inference_calls.list")).then(|| view! {
                        <NavLink href="/measure/usage">"Usage & cache"</NavLink>
                    })}
                    {move || ctx.has_action("prompt_audits.list").then(|| view! {
                        <NavLink href="/measure/prompt-audit">"Prompt audit"</NavLink>
                    })}
                    {move || ctx.has_action("prompt_recipes.list").then(|| view! {
                        <NavLink href="/recipes">"Prompt recipes"</NavLink>
                    })}
                    {move || ctx.has_action("benchmark_suites.list").then(|| view! {
                        <NavLink href="/evals/benchmarks">"Benchmarks"</NavLink>
                    })}
                    {move || ctx.has_action("benchmark_runs.trend").then(|| view! {
                        <NavLink href="/evals/improvement">"Improvement"</NavLink>
                    })}
                    {move || ctx.has_action("evals.list").then(|| view! {
                        <NavLink href="/evals">"Evals"</NavLink>
                    })}
                    <NavLink href="/copilot">"Copilot"</NavLink>
                </div>
                <div class="nav-group">
                    <div class="nav-label">"Operations"</div>
                    {move || ctx.has_action("ops.incident").then(|| view! {
                        <NavLink href="/operations">"Operations"</NavLink>
                    })}
                    {move || ctx.is_super_admin().then(|| view! {
                        <NavLink href="/platform">"Platform"</NavLink>
                    })}
                    {move || ctx.has_action("feedback.list").then(|| view! {
                        <NavLink href="/feedback">"Feedback"</NavLink>
                    })}
                </div>
            </nav>
            <div class="sidebar-bottom">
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
        ("/settings/inference", "Inference endpoint"),
        ("/settings/admin", "Admin"),
        ("/design/requirements", "Requirements"),
        ("/design/models", "Architecture"),
        ("/design/adm", "Architecture capability"),
        ("/knowledge/sources", "Sources & retrieval"),
        ("/knowledge/memory", "Memory"),
        ("/knowledge", "Knowledge design"),
        ("/architecture", "System architecture"),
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
        ("/programme", "Programme"),
        ("/boards", "Board"),
        ("/board", "Board"),
        ("/card", "Card"),
        ("/runs", "Runs"),
        ("/approvals", "Approvals"),
        ("/plan", "Plan"),
        ("/execution", "Execution room"),
        ("/operations", "Operations"),
        ("/platform", "Platform"),
        ("/feedback", "Feedback"),
        ("/copilot", "Copilot"),
        ("/improve", "Improve"),
        ("/metering", "Metering"),
        ("/tools", "Tools"),
        ("/search", "Search"),
        ("/jobs", "Jobs"),
        ("/agents", "Agents"),
        ("/decisions", "Decisions"),
        ("/project-types", "Project types"),
        ("/validation", "Validation"),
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
