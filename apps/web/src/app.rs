//! The application root: one boot, then the nine-destination shell.
//!
//! The boot is deliberately small: load `/config.json`, finish an OIDC redirect if there is
//! one, read `/api/me`, read the role-filtered manifest. Everything after that is a screen.

use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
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

    view! {
        <Router>
            <div class="app">
                <TopBar/>
                <div class="layout">
                    <Sidebar/>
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
                </div>
                <Toast/>
                <Palette/>
            </div>
        </Router>
    }
}

#[component]
fn TopBar() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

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
    let toggle_advanced = move |_| {
        let next = !ctx.advanced.get_untracked();
        ctx.advanced.set(next);
        crate::state::local_set(crate::state::ADVANCED_KEY, if next { "1" } else { "0" });
    };

    view! {
        <header class="topbar">
            <div class="topbar-in">
                <A href="/" exact=true>
                    <span class="brand">
                        <span class="mark">"C"</span>
                        <span>"Conveyor"<small>"the work, not the workflow"</small></span>
                    </span>
                </A>
                <div class="spacer"></div>
                <button
                    class="btn search-btn"
                    on:click=move |_| ctx.palette_open.set(true)
                    title="Search screens, objects and actions"
                >
                    "Search " <kbd>"⌘K"</kbd>
                </button>
                {move || ctx.me.get().map(|me| {
                    let selected = ctx
                        .tenant
                        .get()
                        .or_else(|| me.active_tenant.as_ref().map(|t| t.tenant_id.clone()))
                        .unwrap_or_default();
                    view! {
                        <label class="tenant-switch">
                            <span class="sr-only">"Active tenant"</span>
                            <select on:change=on_tenant>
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
                        </label>
                        <span class="who">
                            {me.principal.display_name}
                        </span>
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
    view! {
        <nav class="rail" aria-label="Destinations">
            <div class="grp">"Portfolio & plan"</div>
            <ul class="rail-list">
                <li><A href="/" exact=true><span class="nav-item">"Today"</span></A></li>
                <li><A href="/portfolio"><span class="nav-item">"Portfolio"</span></A></li>
                {move || ctx.has_action("programmes.list").then(|| view! {
                    <li><A href="/programme"><span class="nav-item">"Programme"</span></A></li>
                })}
                <li><A href="/boards"><span class="nav-item">"Board"</span></A></li>
                <li><A href="/runs"><span class="nav-item">"Runs"</span></A></li>
                {move || ctx.has_action("industries.list").then(|| view! {
                    <li><A href="/organisation"><span class="nav-item">"Organisation"</span></A></li>
                })}
                {move || ctx.has_action("procedures.list").then(|| view! {
                    <li><A href="/procedures"><span class="nav-item">"Procedures"</span></A></li>
                })}
                {move || ctx.has_action("authoring.assets").then(|| view! {
                    <li><A href="/authoring"><span class="nav-item">"Authoring"</span></A></li>
                })}
                {move || ctx.has_action("metrics.flow").then(|| view! {
                    <li><A href="/improve"><span class="nav-item">"Improve"</span></A></li>
                })}
                {move || ctx.has_action("workers.list").then(|| view! {
                    <li><A href="/operations"><span class="nav-item">"Operations"</span></A></li>
                })}
                {move || ctx.has_action("runs.list").then(|| view! {
                    <li><A href="/execution"><span class="nav-item">"Execution room"</span></A></li>
                })}
                {move || ctx.has_action("approvals.list").then(|| view! {
                    <li><A href="/approvals"><span class="nav-item">"Approvals"</span></A></li>
                })}
                {move || ctx.has_action("wbs.list").then(|| view! {
                    <li><A href="/plan"><span class="nav-item">"Plan"</span></A></li>
                })}
                {move || ctx.has_action("meetings.list").then(|| view! {
                    <li><A href="/meetings"><span class="nav-item">"Meetings"</span></A></li>
                })}
            </ul>
            <div class="grp">"Organisation"</div>
            <ul class="rail-list">
                {move || ctx.has_action("jobs.list").then(|| view! {
                    <li><A href="/organisation"><span class="nav-item">"Organisation"</span></A></li>
                })}
                {move || ctx.has_action("positions.chart").then(|| view! {
                    <li><A href="/organisation/chart"><span class="nav-item">"Org chart"</span></A></li>
                })}
                {move || ctx.has_action("raci.matrix").then(|| view! {
                    <li><A href="/organisation/raci"><span class="nav-item">"RACI"</span></A></li>
                })}
                {move || ctx.has_action("tools.list").then(|| view! {
                    <li><A href="/tools"><span class="nav-item">"Tools"</span></A></li>
                })}
                {move || ctx.has_action("members.list").then(|| view! {
                    <li><A href="/settings/members"><span class="nav-item">"Members"</span></A></li>
                })}
                {move || ctx.has_action("roles.policy_get").then(|| view! {
                    <li><A href="/settings/roles"><span class="nav-item">"Roles & permissions"</span></A></li>
                })}
                {move || ctx.has_action("inference_endpoint.set").then(|| view! {
                    <li><A href="/settings/inference"><span class="nav-item">"Inference endpoint"</span></A></li>
                })}
            </ul>
            <div class="grp">"Procedures & authoring"</div>
            <ul class="rail-list">
                {move || ctx.has_action("processes.list").then(|| view! {
                    <li><A href="/build/processes"><span class="nav-item">"Build"</span></A></li>
                })}
                {move || ctx.has_action("process_maps.list").then(|| view! {
                    <li><A href="/build/process-map"><span class="nav-item">"Process map"</span></A></li>
                })}
                {move || ctx.has_action("procedures.list").then(|| view! {
                    <li><A href="/procedures"><span class="nav-item">"Procedures"</span></A></li>
                })}
                {move || ctx.has_action("authoring.assets").then(|| view! {
                    <li><A href="/authoring"><span class="nav-item">"Authoring"</span></A></li>
                })}
            </ul>
            <div class="grp">"Govern & design"</div>
            <ul class="rail-list">
                {move || ctx.has_action("requirements.list").then(|| view! {
                    <li><A href="/design/requirements"><span class="nav-item">"Requirements"</span></A></li>
                })}
                {move || ctx.has_action("models.list").then(|| view! {
                    <li><A href="/design/models"><span class="nav-item">"Architecture"</span></A></li>
                })}
                {move || ctx.has_action("architecture.profile_get").then(|| view! {
                    <li><A href="/design/adm"><span class="nav-item">"Architecture capability"</span></A></li>
                })}
                {move || ctx.has_action("models.list").then(|| view! {
                    <li><A href="/architecture"><span class="nav-item">"System architecture"</span></A></li>
                })}
                {move || ctx.has_action("actions.list").then(|| view! {
                    <li><A href="/settings/admin"><span class="nav-item">"Admin"</span></A></li>
                })}
            </ul>
            <div class="grp">"Knowledge & memory"</div>
            <ul class="rail-list">
                <li><A href="/search"><span class="nav-item">"Search"</span></A></li>
                {move || ctx.has_action("job_catalogue.list").then(|| view! {
                    <li><A href="/knowledge"><span class="nav-item">"Knowledge design"</span></A></li>
                })}
                {move || ctx.has_action("knowledge.query").then(|| view! {
                    <li><A href="/knowledge/sources"><span class="nav-item">"Sources & retrieval"</span></A></li>
                })}
                {move || ctx.has_action("memory.recall").then(|| view! {
                    <li><A href="/knowledge/memory"><span class="nav-item">"Memory"</span></A></li>
                })}
            </ul>
            <div class="grp">"Measure & improve"</div>
            <ul class="rail-list">
                {move || (ctx.has_action("metrics.usage")
                    || ctx.has_action("evals.list")
                    || ctx.has_action("inference_calls.list")).then(|| view! {
                    <li><A href="/measure"><span class="nav-item">"Measure"</span></A></li>
                })}
                {move || (ctx.has_action("coach.triage") || ctx.has_action("kata.open")).then(|| view! {
                    <li><A href="/improve"><span class="nav-item">"Improve"</span></A></li>
                })}
                {move || ctx.has_action("metrics.usage").then(|| view! {
                    <li><A href="/metering"><span class="nav-item">"Metering"</span></A></li>
                })}
                {move || (ctx.has_action("inference_usage.report")
                    && ctx.has_action("inference_calls.list")).then(|| view! {
                    <li><A href="/measure/usage"><span class="nav-item">"Usage & cache"</span></A></li>
                })}
                {move || ctx.has_action("prompt_audits.list").then(|| view! {
                    <li><A href="/measure/prompt-audit"><span class="nav-item">"Prompt audit"</span></A></li>
                })}
                {move || ctx.has_action("prompt_recipes.list").then(|| view! {
                    <li><A href="/recipes"><span class="nav-item">"Prompt recipes"</span></A></li>
                })}
                {move || ctx.has_action("benchmark_suites.list").then(|| view! {
                    <li><A href="/evals/benchmarks"><span class="nav-item">"Benchmarks"</span></A></li>
                })}
                {move || ctx.has_action("benchmark_runs.trend").then(|| view! {
                    <li><A href="/evals/improvement"><span class="nav-item">"Improvement"</span></A></li>
                })}
                {move || ctx.has_action("evals.list").then(|| view! {
                    <li><A href="/evals"><span class="nav-item">"Evals"</span></A></li>
                })}
                <li><A href="/copilot"><span class="nav-item">"Copilot"</span></A></li>
            </ul>
            <div class="grp">"Operations"</div>
            <ul class="rail-list">
                {move || ctx.has_action("ops.incident").then(|| view! {
                    <li><A href="/operations"><span class="nav-item">"Operations"</span></A></li>
                })}
                {move || ctx.is_super_admin().then(|| view! {
                    <li><A href="/platform"><span class="nav-item">"Platform"</span></A></li>
                })}
                {move || ctx.has_action("feedback.list").then(|| view! {
                    <li><A href="/feedback"><span class="nav-item">"Feedback"</span></A></li>
                })}
            </ul>
            <div class="rail-foot">
                <span class="muted mono">{move || format!("role: {}", role_label(&role()))}</span>
            </div>
        </nav>
    }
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
