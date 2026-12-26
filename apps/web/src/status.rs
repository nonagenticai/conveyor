//! The shell's status rail and the destination map (#1456).
//!
//! One rail on every screen: the live stream's own state, the tenant andon cord, who is present
//! and working, and the pending approval and meeting counts — each read through an existing
//! action and gated by the caller's manifest, never a second fetch path. The map is an overlay
//! over the same table the sidebar renders, so the two cannot drift; it adds no route.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::api::{InvokeOptions, Page};
use crate::sse::{self, StreamState};
use crate::state::AppCtx;

// ── the one destination table ─────────────────────────────────────────────────────────────────

/// One room in the building directory: a destination's home room (GEMBA-WALK-SPEC §4.1) or a
/// room whose slice has no route yet (`href: None`, the reason in `note`).
pub struct Room {
    pub label: &'static str,
    pub href: Option<&'static str>,
    pub note: &'static str,
}

/// One level of the building: the Operations side and the Change Management side.
pub struct Floor {
    pub code: &'static str,
    pub title: &'static str,
    pub ops: &'static [Room],
    pub change: &'static [Room],
}

const fn room(label: &'static str, href: &'static str) -> Room {
    Room {
        label,
        href: Some(href),
        note: "",
    }
}

const fn not_live(label: &'static str, note: &'static str) -> Room {
    Room {
        label,
        href: None,
        note,
    }
}

/// The accessible building directory (GEMBA-WALK-SPEC §4.1): nine levels top-down, every `NAV`
/// destination in exactly one home room. The Rust test `every_nav_destination_has_one_home_room`
/// proves the one-home rule; a room without a route names the honest gate.
pub const BUILDING: &[Floor] = &[
    Floor {
        code: "S2",
        title: "Executive strategy",
        ops: &[
            room("Business Model Canvas", "/strategy/business-model-canvas"),
            room("Operating Model", "/strategy/operating-model"),
            room("Go-To-Market", "/strategy/go-to-market"),
        ],
        change: &[
            room("Sales pipeline", "/sales"),
            room("Marketing & GTM", "/marketing"),
        ],
    },
    Floor {
        code: "S1",
        title: "Leadership & architecture",
        ops: &[
            room("System architecture", "/architecture"),
            room("Architecture capability", "/design/adm"),
            room("Requirements", "/design/requirements"),
            room("Architecture", "/design/models"),
            room("Data governance", "/data"),
            room("Copilot", "/copilot"),
            room("Knowledge design", "/knowledge"),
            room("Sources & retrieval", "/knowledge/sources"),
            room("Memory", "/knowledge/memory"),
        ],
        change: &[],
    },
    Floor {
        code: "T2",
        title: "Departments & portfolios",
        ops: &[
            room("Organisation", "/organisation"),
            room("Org chart", "/organisation/chart"),
            room("RACI", "/organisation/raci"),
            room("Jobs", "/jobs"),
            room("Project types", "/project-types"),
            room("Agents", "/agents"),
            room("Tools", "/tools"),
        ],
        change: &[
            room("Portfolio", "/portfolio"),
            room("Improve", "/improve"),
            room("Evals", "/evals"),
            room("Improvement", "/evals/improvement"),
            room("Benchmarks", "/evals/benchmarks"),
        ],
    },
    Floor {
        code: "T1",
        title: "Staff & programmes",
        ops: &[
            room("Members", "/settings/members"),
            room("Roles & permissions", "/settings/roles"),
            room("Services", "/settings/services"),
        ],
        change: &[
            room("Research protocols", "/research/protocols"),
            room("Research corpus", "/research/corpus"),
            room("Research screening", "/research/screening"),
            room("Research evidence", "/research/evidence"),
            room("Research analysis", "/research/analysis"),
            room("Research outputs", "/research/outputs"),
            room("Business research", "/research/business"),
            room("Plan", "/plan"),
            room("Risks", "/risks"),
            room("Governance", "/governance"),
            room("Programme", "/programme"),
            room("Validation", "/validation"),
            room("Proofs", "/proofs"),
            room("Execution room", "/execution"),
            room("Decisions", "/decisions"),
            room("Modes", "/modes"),
            room("Runs", "/runs"),
            room("Meetings", "/meetings"),
            room("Procedures", "/procedures"),
            room("Build", "/build/processes"),
            room("Process map", "/build/process-map"),
            room("Authoring", "/authoring"),
            room("Storyboards", "/storyboards"),
            room("Content studio", "/studio"),
            room("Content workbench", "/content"),
            room("Documents", "/documents"),
            room("Review", "/review"),
            room("Projects", "/projects"),
            room("Repositories", "/repositories"),
            room("Development", "/development"),
            room("Issue backlog", "/issues"),
            room("Outputs", "/outputs"),
            room("Measure", "/measure"),
            room("Metering", "/metering"),
            room("Spend", "/spend"),
            room("Usage & cache", "/measure/usage"),
            room("Prompt audit", "/measure/prompt-audit"),
            room("Prompt recipes", "/recipes"),
        ],
    },
    Floor {
        code: "O2",
        title: "IT services & projects",
        ops: &[room("Operations", "/operations"), room("Halt", "/halt")],
        change: &[room("Board", "/boards")],
    },
    Floor {
        code: "O1",
        title: "Teams & work packages",
        ops: &[
            room("Today", "/"),
            room("Search", "/search"),
            room("Approvals", "/approvals"),
            room("Audit", "/audit"),
            room("Feedback", "/feedback"),
        ],
        change: &[],
    },
    Floor {
        code: "B1",
        title: "Conveyor application intelligence",
        ops: &[
            room("Platform", "/platform"),
            room("Admin", "/settings/admin"),
        ],
        change: &[],
    },
    Floor {
        code: "B2",
        title: "Cluster intelligence",
        ops: &[not_live("Cluster", "no read exists — the honest gate")],
        change: &[],
    },
    Floor {
        code: "B3",
        title: "Hardware & OS intelligence",
        ops: &[not_live(
            "Hosts",
            "no dedicated route — host reads live on /platform",
        )],
        change: &[],
    },
];

/// The role a caller holds when none is named: a customer.
pub const DEFAULT_ROLE: &str = "customer";

/// The role the home room is read from: the caller's role, or `customer`.
pub fn home_role(role: Option<&str>) -> &str {
    role.map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_ROLE)
}

/// The console destination that is the caller's home room. A customer, and any role without its
/// own room, lands in the O1 lobby (Today); an admin/owner starts at the portfolio, a viewer at
/// outputs and a machine executor at Improve.
pub fn home_href(role: Option<&str>) -> &'static str {
    match home_role(role).to_ascii_lowercase().as_str() {
        "owner" | "admin" => "/portfolio",
        "viewer" => "/outputs",
        "kata_executor" => "/improve",
        _ => "/",
    }
}

/// The home room's label and href for a role.
pub fn home_room(role: Option<&str>) -> (&'static str, &'static str) {
    let href = home_href(role);
    let label = destination(href).map(|dest| dest.label).unwrap_or("Today");
    (label, href)
}

/// The destination record for one `NAV` href, if it is a destination.
fn destination(href: &str) -> Option<Dest> {
    NAV.iter()
        .flat_map(|group| group.items.iter())
        .find(|dest| dest.href == href)
        .copied()
}

/// The manifest gate on one destination. A destination whose gate is shut is omitted from the
/// sidebar and shown as unavailable on the map.
#[derive(Clone, Copy)]
pub enum Gate {
    Always,
    Action(&'static str),
    Any(&'static [&'static str]),
    All(&'static [&'static str]),
    SuperAdmin,
}

#[derive(Clone, Copy)]
pub struct Dest {
    pub label: &'static str,
    pub href: &'static str,
    pub exact: bool,
    pub gate: Gate,
}

pub struct Group {
    pub label: &'static str,
    pub items: &'static [Dest],
}

const fn gated(label: &'static str, href: &'static str, gate: Gate) -> Dest {
    Dest {
        label,
        href,
        exact: false,
        gate,
    }
}

const fn open(label: &'static str, href: &'static str) -> Dest {
    Dest {
        label,
        href,
        exact: false,
        gate: Gate::Always,
    }
}

/// The eight nav groups, transcribed from the shell's sidebar. The sidebar and the map both
/// render this table; a destination is added here once, never in two places.
pub const NAV: &[Group] = &[
    Group {
        label: "Portfolio & plan",
        items: &[
            Dest {
                label: "Today",
                href: "/",
                exact: true,
                gate: Gate::Always,
            },
            open("Portfolio", "/portfolio"),
            gated("Programme", "/programme", Gate::Action("programmes.list")),
            open("Projects", "/projects"),
            gated(
                "Repositories",
                "/repositories",
                Gate::Action("repositories.list"),
            ),
            gated(
                "Development",
                "/development",
                Gate::Action("development_projects.list"),
            ),
            open("Issue backlog", "/issues"),
            gated(
                "Outputs",
                "/outputs",
                Gate::Any(&[
                    "documents.list",
                    "models.list",
                    "architecture.artifacts_list",
                    "wbs.list",
                ]),
            ),
            gated("Plan", "/plan", Gate::Action("wbs.list")),
            gated("Risks", "/risks", Gate::Action("risks.dashboard")),
            gated(
                "Governance",
                "/governance",
                Gate::Any(&["governance.dashboard", "compliance.dashboard"]),
            ),
            open("Board", "/boards"),
            gated("Meetings", "/meetings", Gate::Action("meetings.list")),
            gated("Validation", "/validation", Gate::Action("programmes.list")),
            gated("Proofs", "/proofs", Gate::Action("proofs.catalogue")),
            gated("Execution room", "/execution", Gate::Action("runs.list")),
            gated(
                "Decisions",
                "/decisions",
                Gate::Any(&["ladder.list", "decision_policies.list"]),
            ),
            gated("Approvals", "/approvals", Gate::Action("approvals.list")),
            gated(
                "Modes",
                "/modes",
                Gate::Any(&[
                    "authority.autonomy",
                    "capabilities.list",
                    "capability_domains.list",
                ]),
            ),
            gated("Audit", "/audit", Gate::Action("audit.list")),
            open("Runs", "/runs"),
        ],
    },
    Group {
        label: "Organisation",
        items: &[
            gated("Organisation", "/organisation", Gate::Action("jobs.list")),
            gated(
                "Org chart",
                "/organisation/chart",
                Gate::Action("positions.chart"),
            ),
            gated("RACI", "/organisation/raci", Gate::Action("raci.matrix")),
            gated("Jobs", "/jobs", Gate::Action("job_catalogue.list")),
            gated("Agents", "/agents", Gate::Action("capability_agents.list")),
            gated("Tools", "/tools", Gate::Action("tools.list")),
            gated(
                "Project types",
                "/project-types",
                Gate::Action("project_requests.list"),
            ),
            gated("Members", "/settings/members", Gate::Action("members.list")),
            gated(
                "Roles & permissions",
                "/settings/roles",
                Gate::Action("roles.policy_get"),
            ),
            gated(
                "Services",
                "/settings/services",
                Gate::Any(&["service_endpoint.list", "service_endpoint.set"]),
            ),
        ],
    },
    Group {
        label: "Procedures & authoring",
        items: &[
            gated("Build", "/build/processes", Gate::Action("processes.list")),
            gated(
                "Process map",
                "/build/process-map",
                Gate::Action("process_maps.list"),
            ),
            gated("Procedures", "/procedures", Gate::Action("procedures.list")),
            gated("Authoring", "/authoring", Gate::Action("authoring.assets")),
            gated(
                "Storyboards",
                "/storyboards",
                Gate::Action("storyboards.list"),
            ),
            gated(
                "Content studio",
                "/studio",
                Gate::Any(&[
                    "produce.speech",
                    "media.transcribe",
                    "music.register",
                    "music.list",
                    "music.attach",
                    "media.record_browser",
                    "media.run_gherkin",
                    "produce.redesign",
                    "decks.render",
                    "media.produce_video",
                    "media.compile_video",
                    "media.thumbnail",
                    "media.probe_video",
                    "review.inbox",
                ]),
            ),
            gated(
                "Content workbench",
                "/content",
                Gate::Action("content.page_list"),
            ),
        ],
    },
    Group {
        label: "Govern & design",
        items: &[
            gated(
                "Requirements",
                "/design/requirements",
                Gate::Action("requirements.list"),
            ),
            gated(
                "Architecture",
                "/design/models",
                Gate::Action("models.list"),
            ),
            gated(
                "Architecture capability",
                "/design/adm",
                Gate::Action("architecture.profile_get"),
            ),
            gated(
                "System architecture",
                "/architecture",
                Gate::Action("models.list"),
            ),
            gated(
                "Data governance",
                "/data",
                Gate::Any(&[
                    "data.catalog_list",
                    "data.lineage_query",
                    "data.master_list",
                ]),
            ),
            gated("Documents", "/documents", Gate::Action("documents.list")),
            gated("Review", "/review", Gate::Action("review.artifacts")),
            gated("Admin", "/settings/admin", Gate::Action("actions.list")),
        ],
    },
    Group {
        label: "Knowledge & memory",
        items: &[
            open("Search", "/search"),
            gated(
                "Knowledge design",
                "/knowledge",
                Gate::Action("job_catalogue.list"),
            ),
            gated(
                "Sources & retrieval",
                "/knowledge/sources",
                Gate::Action("knowledge.query"),
            ),
            gated("Memory", "/knowledge/memory", Gate::Action("memory.recall")),
        ],
    },
    Group {
        label: "Measure & improve",
        items: &[
            gated(
                "Improve",
                "/improve",
                Gate::Any(&["coach.triage", "kata.open"]),
            ),
            gated(
                "Measure",
                "/measure",
                Gate::Any(&["metrics.usage", "evals.list", "inference_calls.list"]),
            ),
            gated("Metering", "/metering", Gate::Action("metrics.usage")),
            gated(
                "Spend",
                "/spend",
                Gate::Any(&["billing.rollup", "billing.summary"]),
            ),
            gated(
                "Usage & cache",
                "/measure/usage",
                Gate::All(&["inference_usage.report", "inference_calls.list"]),
            ),
            gated(
                "Prompt audit",
                "/measure/prompt-audit",
                Gate::Action("prompt_audits.list"),
            ),
            gated(
                "Prompt recipes",
                "/recipes",
                Gate::Action("prompt_recipes.list"),
            ),
            gated(
                "Benchmarks",
                "/evals/benchmarks",
                Gate::Action("benchmark_suites.list"),
            ),
            gated(
                "Improvement",
                "/evals/improvement",
                Gate::Action("benchmark_runs.trend"),
            ),
            gated("Evals", "/evals", Gate::Action("evals.list")),
            open("Copilot", "/copilot"),
        ],
    },
    Group {
        label: "Operations",
        items: &[
            gated("Operations", "/operations", Gate::Action("ops.incident")),
            gated(
                "Halt",
                "/halt",
                Gate::Any(&["authority.halt_set", "events.list", "audit.list"]),
            ),
            gated("Platform", "/platform", Gate::SuperAdmin),
            gated("Feedback", "/feedback", Gate::Action("feedback.list")),
        ],
    },
    Group {
        label: "Research",
        items: &[
            gated(
                "Research protocols",
                "/research/protocols",
                Gate::Action("research.protocol_list"),
            ),
            gated(
                "Research corpus",
                "/research/corpus",
                Gate::Action("research.corpus_get"),
            ),
            gated(
                "Research screening",
                "/research/screening",
                Gate::Action("research.screen_queue"),
            ),
            gated(
                "Research evidence",
                "/research/evidence",
                Gate::Action("research.claim_list"),
            ),
            gated(
                "Research analysis",
                "/research/analysis",
                Gate::Action("research.analysis_get"),
            ),
            gated(
                "Research outputs",
                "/research/outputs",
                Gate::Action("research.output_get"),
            ),
            gated(
                "Business research",
                "/research/business",
                Gate::Any(&[
                    "strategy.claim_research",
                    "strategy.brand_fact_research",
                    "strategy.claim_by_research",
                    "strategy.brand_fact_by_research",
                ]),
            ),
        ],
    },
    Group {
        label: "Strategy & growth",
        items: &[
            gated(
                "Business Model Canvas",
                "/strategy/business-model-canvas",
                Gate::Any(&["strategy.set_get", "models.list"]),
            ),
            gated(
                "Operating Model",
                "/strategy/operating-model",
                Gate::Any(&["strategy.set_get", "models.list"]),
            ),
            gated(
                "Go-To-Market",
                "/strategy/go-to-market",
                Gate::Any(&["strategy.set_get", "models.list", "campaign.list"]),
            ),
            gated(
                "Sales pipeline",
                "/sales",
                Gate::Any(&[
                    "pipeline.get",
                    "company.get",
                    "contact.get",
                    "contact.links",
                    "opportunity.get",
                    "deal.get",
                    "sdr.policy_get",
                    "lead.handover_list",
                ]),
            ),
            gated(
                "Marketing & GTM",
                "/marketing",
                Gate::Any(&[
                    "campaign.list",
                    "campaign.get",
                    "gtm.plan_list",
                    "gtm.plan_get",
                    "gtm.cadence_list",
                    "gtm.cadence_get",
                    "gtm.run_list",
                    "gtm.run_get",
                    "lead.handover_list",
                    "lead.qualification_get",
                    "lead.handover_get",
                ]),
            ),
        ],
    },
];

/// Whether the manifest shuts this gate. The same function gates the sidebar and the map.
pub fn permitted(ctx: &AppCtx, gate: Gate) -> bool {
    match gate {
        Gate::Always => true,
        Gate::Action(name) => ctx.has_action(name),
        Gate::Any(names) => names.iter().any(|name| ctx.has_action(name)),
        Gate::All(names) => names.iter().all(|name| ctx.has_action(name)),
        Gate::SuperAdmin => ctx.is_super_admin(),
    }
}

fn is_current(path: &str, destination: &Dest) -> bool {
    if destination.exact || destination.href == "/" {
        path == destination.href
    } else {
        path == destination.href || path.starts_with(&format!("{}/", destination.href))
    }
}

// ── the rail's reads ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct AndonState {
    pub engaged: bool,
    pub engaged_by: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Presence {
    pub run_id: String,
    pub agent: Option<String>,
    pub status: String,
    pub working: bool,
    pub long_running: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counts {
    pub approvals: Option<usize>,
    pub approvals_more: bool,
    pub meetings: Option<usize>,
    pub meetings_more: bool,
    /// Open `review.inbox` items; `None` when the action is absent from the manifest.
    pub review: Option<usize>,
    /// Documents with a pending publish request.
    pub publish_requests: Option<usize>,
}

fn text_at(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn parse_andon(output: &Value) -> AndonState {
    AndonState {
        engaged: output
            .get("engaged")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        engaged_by: text_at(output, "engaged_by"),
        reason: text_at(output, "reason").unwrap_or_default(),
    }
}

fn parse_presence(output: &Value) -> Vec<Presence> {
    output
        .get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    Some(Presence {
                        run_id: text_at(item, "run_id")?,
                        agent: text_at(item, "agent"),
                        status: text_at(item, "status").unwrap_or_default(),
                        working: item
                            .get("working")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        long_running: item
                            .get("long_running")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn page_count(output: &Value) -> Option<(usize, bool)> {
    let page: Page<Value> = serde_json::from_value(output.clone()).ok()?;
    Some((page.items.len(), page.next_cursor.is_some()))
}

fn stream_label(state: StreamState) -> &'static str {
    match state {
        StreamState::Connecting => "connecting",
        StreamState::Live => "live",
        StreamState::Stale => "stale",
    }
}

// ── the rail ─────────────────────────────────────────────────────────────────────────────────

/// The status rail: one line on every screen, rendered in the shell's statusbar.
#[component]
pub fn StatusRail() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    // Two independent refresh clocks: the cord and the queue counts move on andon/approval
    // events, the presence list moves on presence events. A busy tenant's run transitions then
    // cost one presence read, never four reads on every frame.
    let refresh_andon = RwSignal::new(0u32);
    let refresh_presence = RwSignal::new(0u32);
    let andon = RwSignal::new(None::<AndonState>);
    let presence = RwSignal::new(Vec::<Presence>::new());
    let counts = RwSignal::new(Counts::default());
    let refusal = RwSignal::new(None::<String>);

    // The cord and the queue counts. A read the manifest denies is never attempted; a failed
    // read leaves the previous value and does not blank the rail.
    Effect::new(move |_| {
        let _ = ctx.tenant.get();
        let _ = ctx.me.get();
        let _ = refresh_andon.get();
        let client = ctx.client();
        if client.tenant.is_none() {
            return;
        }
        let read_andon = ctx.has_action("andon.state");
        let read_approvals = ctx.has_action("approvals.list");
        let read_meetings = ctx.has_action("meetings.list");
        let read_review = ctx.has_action("review.inbox");
        let read_publish = ctx.has_action("documents.list");
        leptos::task::spawn_local(async move {
            if read_andon {
                if let Ok(invocation) = client
                    .invoke("andon.state", json!({}), InvokeOptions::default())
                    .await
                {
                    andon.set(Some(parse_andon(&invocation.output)));
                }
            }
            let mut next = Counts::default();
            if read_approvals {
                if let Ok(invocation) = client
                    .invoke(
                        "approvals.list",
                        json!({ "status": "pending", "limit": 50 }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    if let Some((count, more)) = page_count(&invocation.output) {
                        next.approvals = Some(count);
                        next.approvals_more = more;
                    }
                }
            }
            if read_meetings {
                if let Ok(invocation) = client
                    .invoke(
                        "meetings.list",
                        json!({ "status": "scheduled", "limit": 50 }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    if let Some((count, more)) = page_count(&invocation.output) {
                        next.meetings = Some(count);
                        next.meetings_more = more;
                    }
                }
            }
            if read_publish {
                if let Ok(invocation) = client
                    .invoke(
                        "documents.list",
                        json!({ "publish_requested": true, "limit": 50 }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    if let Some((count, _)) = page_count(&invocation.output) {
                        next.publish_requests = Some(count);
                    }
                }
            }
            if read_review {
                if let Ok(invocation) = client
                    .invoke("review.inbox", json!({}), InvokeOptions::default())
                    .await
                {
                    next.review = Some(
                        invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .map(Vec::len)
                            .unwrap_or(0),
                    );
                }
            }
            counts.set(next);
        });
    });

    // Presence: one read per run transition.
    Effect::new(move |_| {
        let _ = ctx.tenant.get();
        let _ = ctx.me.get();
        let _ = refresh_presence.get();
        if !ctx.has_action("presence.list") {
            return;
        }
        let client = ctx.client();
        if client.tenant.is_none() {
            return;
        }
        leptos::task::spawn_local(async move {
            if let Ok(invocation) = client
                .invoke("presence.list", json!({}), InvokeOptions::default())
                .await
            {
                presence.set(parse_presence(&invocation.output));
            }
        });
    });

    // One shell subscription on the topics the manifest grants. A topic the principal cannot
    // read would fail the whole stream and leave the rail stale, so it is not named.
    let subscription = RwSignal::new(None::<sse::Subscription>);
    Effect::new(move |_| {
        let Some(tenant) = ctx.active_tenant() else {
            return;
        };
        subscription.update(|slot| {
            if let Some(old) = slot.take() {
                old.abort();
            }
        });
        let mut topics = vec!["tenant".to_owned()];
        if ctx.has_action("presence.list") {
            topics.push(format!("presence:{}", tenant.tenant_id));
        }
        if ctx.has_action("approvals.list") {
            topics.push("approval".to_owned());
        }
        let stream = ctx.stream;
        let on_frame = move |frame: Result<sse::Frame, crate::api::ApiError>| match frame {
            Ok(frame) if frame.event == "resync" => {
                refresh_andon.update(|count| *count += 1);
                refresh_presence.update(|count| *count += 1);
            }
            Ok(frame)
                if frame.event.starts_with("andon.") || frame.event.starts_with("approval.") =>
            {
                refresh_andon.update(|count| *count += 1);
            }
            Ok(frame) if frame.event.starts_with("presence") => {
                refresh_presence.update(|count| *count += 1);
            }
            _ => {}
        };
        match sse::subscribe_reported(
            ctx.client(),
            topics.join(","),
            None,
            on_frame,
            move |state| stream.set(state),
        ) {
            Ok(sub) => subscription.set(Some(sub)),
            Err(error) => ctx.report(&error),
        }
    });

    on_cleanup(move || {
        subscription.update(|slot| {
            if let Some(old) = slot.take() {
                old.abort();
            }
        });
    });

    view! {
        <div class="status-rail" data-testid="status-rail">
            <span
                class="rail-stream"
                data-testid="stream-state"
                data-stream=move || stream_label(ctx.stream.get())
                aria-live="polite"
            >
                "stream: " {move || stream_label(ctx.stream.get())}
            </span>
            <span
                class="rail-andon"
                data-testid="andon-state"
                data-engaged=move || {
                    andon
                        .get()
                        .map(|state| state.engaged.to_string())
                        .unwrap_or_else(|| "unknown".to_owned())
                }
            >
                {move || match andon.get() {
                    None => "andon: —".to_owned(),
                    Some(state) if state.engaged => {
                        let who = state
                            .engaged_by
                            .unwrap_or_else(|| "a principal".to_owned());
                        if state.reason.is_empty() {
                            format!("andon: engaged by {who}")
                        } else {
                            format!("andon: engaged by {who} — {}", state.reason)
                        }
                    }
                    Some(_) => "andon: clear".to_owned(),
                }}
            </span>
            {move || {
                (ctx.has_action("andon.engage")
                    && !andon.get().map(|state| state.engaged).unwrap_or(true))
                    .then(|| {
                        let ctx = ctx;
                        let refusal = refusal;
                        let refresh_andon = refresh_andon;
                        view! {
                            <button
                                class="rail-act"
                                data-testid="andon-engage"
                                on:click=move |_| {
                                    let client = ctx.client();
                                    refusal.set(None);
                                    leptos::task::spawn_local(async move {
                                        match client
                                            .invoke(
                                                "andon.engage",
                                                json!({ "reason": "pulled from the shell status rail" }),
                                                InvokeOptions::default(),
                                            )
                                            .await
                                        {
                                            Ok(_) => refresh_andon.update(|count| *count += 1),
                                            Err(error) => refusal.set(Some(format!("andon.engage refused: {error}"))),
                                        }
                                    });
                                }
                            >
                                "Pull cord"
                            </button>
                        }
                    })
            }}
            {move || {
                (ctx.has_action("andon.release")
                    && andon.get().map(|state| state.engaged).unwrap_or(false))
                    .then(|| {
                        let ctx = ctx;
                        let refusal = refusal;
                        let refresh_andon = refresh_andon;
                        view! {
                            <button
                                class="rail-act"
                                data-testid="andon-release"
                                on:click=move |_| {
                                    let client = ctx.client();
                                    refusal.set(None);
                                    leptos::task::spawn_local(async move {
                                        match client
                                            .invoke("andon.release", json!({}), InvokeOptions::default())
                                            .await
                                        {
                                            Ok(_) => refresh_andon.update(|count| *count += 1),
                                            Err(error) => refusal.set(Some(format!("andon.release refused: {error}"))),
                                        }
                                    });
                                }
                            >
                                "Release"
                            </button>
                        }
                    })
            }}
            <span class="rail-presence" data-testid="presence">
                {move || {
                    let items = presence.get();
                    if items.is_empty() {
                        "presence: none live".to_owned()
                    } else {
                        let working = items.iter().filter(|item| item.working).count();
                        format!("presence: {working} working")
                    }
                }}
                {move || {
                    presence
                        .get()
                        .iter()
                        .map(|item| {
                            // Every live run is in the DOM (a spec reads its own run by id); the
                            // rail's `overflow: hidden` is what keeps the shell from scrolling.
                            // A run without an agent shows a short id, never a 36-character uuid.
                            let who = item.agent.clone().unwrap_or_else(|| {
                                let short: String = item.run_id.chars().take(8).collect();
                                format!("run {short}")
                            });
                            view! {
                                <span
                                    class="rail-presence-item"
                                    data-testid="presence-item"
                                    data-run-id=item.run_id.clone()
                                    data-status=item.status.clone()
                                    data-working=item.working.to_string()
                                    title=item.run_id.clone()
                                >
                                    {format!("{who} · {}", item.status.replace('_', " "))}
                                </span>
                            }
                        })
                        .collect_view()
                }}
            </span>
            {move || counts.get().approvals.map(|count| {
                let more = if counts.get().approvals_more { "+" } else { "" };
                view! {
                    <span data-testid="approvals-badge">
                        {format!("approvals: {count}{more}")}
                    </span>
                }
            })}
            {move || counts.get().meetings.map(|count| {
                let more = if counts.get().meetings_more { "+" } else { "" };
                view! {
                    <span data-testid="meetings-badge">
                        {format!("meetings: {count}{more}")}
                    </span>
                }
            })}
            {move || {
                let counts = counts.get();
                let total = counts.review.unwrap_or(0) + counts.publish_requests.unwrap_or(0);
                (counts.review.is_some() || counts.publish_requests.is_some()).then(|| view! {
                    <A href="/outputs?view=review">
                        <span data-testid="open-items" class="rail-act">
                            {format!("open items: {total}")}
                        </span>
                    </A>
                })
            }}
            <button
                class="rail-act"
                data-testid="map-open"
                on:click=move |_| ctx.map_open.set(true)
            >
                "Map"
            </button>
            {move || refusal.get().map(|text| view! {
                <span class="rail-refusal" role="alert" data-testid="rail-refusal">
                    {text}
                </span>
            })}
        </div>
    }
}

// ── the destination map ─────────────────────────────────────────────────────────────────────

/// The destination map: an overlay over [`NAV`], opened from the rail and the palette. It adds
/// no route and hides nothing — a destination whose read action the manifest lacks is shown as
/// unavailable.
#[component]
pub fn DestinationMap() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let pathname = use_location().pathname;

    let keydown =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            if event.key() == "Escape" && ctx.map_open.get_untracked() {
                event.prevent_default();
                ctx.map_open.set(false);
            }
        });
    if let Some(window) = web_sys::window() {
        let _ =
            window.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
    }
    // Mounted once for the app's lifetime, exactly like the palette's listener.
    keydown.forget();

    let close = move |_| ctx.map_open.set(false);
    let building = RwSignal::new(false);

    view! {
        {move || ctx.map_open.get().then(|| view! {
            <div class="palette-backdrop" data-testid="destination-map" on:click=close>
                <div
                    class="palette"
                    role="dialog"
                    aria-label="Destination map"
                    on:click=move |event| event.stop_propagation()
                >
                    <div class="row" role="tablist" aria-label="Destination map views">
                        <button type="button" class="tab" class:selected=move || !building.get() data-testid="destination-map-wings" on:click=move |_| building.set(false)>"Wings"</button>
                        <button type="button" class="tab" class:selected=move || building.get() data-testid="destination-map-building" on:click=move |_| building.set(true)>"Building"</button>
                    </div>
                    {move || if building.get() {
                        view! { <BuildingDirectory/> }.into_any()
                    } else { view! {
                    {NAV.iter().map(|group| {
                        let path = pathname.get();
                        let items: Vec<(Dest, bool, bool)> = group
                            .items
                            .iter()
                            .map(|destination| {
                                (
                                    *destination,
                                    permitted(&ctx, destination.gate),
                                    is_current(&path, destination),
                                )
                            })
                            .collect();
                        view! {
                            <div class="map-group">
                                <h3 class="nav-label">{group.label}</h3>
                                <ul class="palette-list">
                                    {items.into_iter().map(|(destination, available, current)| {
                                        if available {
                                            view! {
                                                <li>
                                                    <A href=destination.href exact=destination.exact>
                                                        <span
                                                            class="palette-item"
                                                            data-current=current.to_string()
                                                            on:click=move |_| ctx.map_open.set(false)
                                                        >
                                                            <span>{destination.label}</span>
                                                            <span class="muted mono">
                                                                {destination.href}
                                                            </span>
                                                        </span>
                                                    </A>
                                                </li>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <li>
                                                    <span
                                                        class="palette-item unavailable"
                                                        aria-disabled="true"
                                                        data-testid="map-unavailable"
                                                    >
                                                        <span>{destination.label}</span>
                                                        <span class="muted mono">"unavailable"</span>
                                                    </span>
                                                </li>
                                            }.into_any()
                                        }
                                    }).collect_view()}
                                </ul>
                            </div>
                        }
                    }).collect_view()}
                    }.into_any() }}
                </div>
            </div>
        })}
    }
}

// ── the notifications inbox and role view preset (#2737) ────────────────────────────────────
//
// The walk's HUD carries the inbox (`notifications.list`, unread over the polled deliveries)
// and a role preset assumed from the tenant's configured roles. The console shell carries the
// same two surfaces through the existing manifest-gated reads: the inbox is one overlay over
// the principal's own delivery rows, and the role preset is a view preference — it never
// changes the authority role or the manifest.

/// One configured role preset: the key the picker stores and the title the shell shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RolePreset {
    pub key: String,
    pub title: String,
}

fn push_preset(presets: &mut Vec<RolePreset>, seen: &mut BTreeSet<String>, key: &str, title: &str) {
    let key = key.trim();
    let title = title.trim();
    if key.is_empty() || title.is_empty() {
        return;
    }
    if seen.insert(key.to_owned()) {
        presets.push(RolePreset {
            key: key.to_owned(),
            title: title.to_owned(),
        });
    }
}

/// The tenant's configured roles, from the manifest-gated organisation reads.
///
/// GEMBA-WALK-SPEC §3: the catalogue is the tenant's own configuration of departments and
/// roles (`positions.*`, `departments.list` where the manifest exposes them). A seat's title
/// (or its `meta.role`) and a department's name are the presets; reading the manifest never
/// grants anything.
async fn read_role_presets(ctx: AppCtx) -> Result<Vec<RolePreset>, String> {
    let client = ctx.client();
    let mut presets = Vec::new();
    let mut seen = BTreeSet::new();
    let mut errors = Vec::new();
    if ctx.has_action("positions.list") {
        match client
            .invoke("positions.list", json!({}), InvokeOptions::default())
            .await
        {
            Ok(invocation) => {
                for row in crate::screens::v2_data::rows(&invocation.output) {
                    if row.get("status").and_then(Value::as_str) == Some("closed") {
                        continue;
                    }
                    let title = row
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let role = row
                        .get("meta")
                        .and_then(|meta| meta.get("role"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let label = if title.is_empty() {
                        role.clone()
                    } else {
                        title
                    };
                    let key = if role.is_empty() { label.clone() } else { role };
                    push_preset(&mut presets, &mut seen, &key, &label);
                }
            }
            Err(error) => errors.push(format!("positions.list: {error}")),
        }
    }
    if ctx.has_action("departments.list") {
        match client
            .invoke("departments.list", json!({}), InvokeOptions::default())
            .await
        {
            Ok(invocation) => {
                for row in crate::screens::v2_data::rows(&invocation.output) {
                    let name = row
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    push_preset(&mut presets, &mut seen, &name, &name);
                }
            }
            Err(error) => errors.push(format!("departments.list: {error}")),
        }
    }
    if presets.is_empty() && !errors.is_empty() {
        return Err(errors.join("; "));
    }
    Ok(presets)
}

/// The caller's own notifications, every page, as `notifications.list` answers them.
async fn read_notifications(ctx: AppCtx) -> Result<Vec<Value>, String> {
    let client = ctx.client();
    let mut items = Vec::new();
    let mut cursor = None::<String>;
    let mut seen = BTreeSet::new();
    loop {
        let input = match &cursor {
            Some(cursor) => json!({ "limit": 100, "cursor": cursor }),
            None => json!({ "limit": 100 }),
        };
        let invocation = client
            .invoke("notifications.list", input, InvokeOptions::default())
            .await
            .map_err(|error| error.to_string())?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        items.extend(crate::screens::v2_data::rows(&invocation.output));
        let Some(next) = next else {
            return Ok(items);
        };
        if !seen.insert(next.clone()) {
            return Err("The notification list repeated a page.".to_owned());
        }
        cursor = Some(next);
    }
}

/// The shell's manifest-gated inbox control: a delivery this role cannot read is never offered.
#[component]
pub fn InboxButton() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        {move || ctx.has_action("notifications.list").then(|| view! {
            <button
                class="icon-button"
                data-testid="inbox-open"
                aria-label="Open the notifications inbox"
                title="Notifications inbox"
                on:click=move |_| ctx.inbox_open.set(true)
            >
                "✉"
            </button>
        })}
    }
}

/// The notifications inbox overlay: `notifications.list` rows rendered verbatim, no fixture.
#[component]
pub fn ShellInbox() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let open = ctx.inbox_open.get();
        let _tenant = ctx.tenant.get();
        let granted = ctx.has_action("notifications.list");
        async move {
            if !open || !granted {
                return Ok(Vec::new());
            }
            read_notifications(ctx).await
        }
    });

    let keydown =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            if event.key() == "Escape" && ctx.inbox_open.get_untracked() {
                event.prevent_default();
                ctx.inbox_open.set(false);
            }
        });
    if let Some(window) = web_sys::window() {
        let _ =
            window.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
    }
    keydown.forget();

    let close = move |_| ctx.inbox_open.set(false);
    view! {
        {move || (ctx.inbox_open.get() && ctx.has_action("notifications.list")).then(|| view! {
            <div class="palette-backdrop" data-testid="inbox-backdrop" on:click=close>
                <div
                    class="palette"
                    role="dialog"
                    aria-label="Notifications inbox"
                    data-testid="inbox-panel"
                    on:click=move |event| event.stop_propagation()
                >
                    <div class="filterbar">
                        <span class="ph">
                            <span>"Notifications"</span>
                            <span class="muted">"Your deliveries from notifications.list"</span>
                        </span>
                        <button class="btn" data-testid="inbox-close" on:click=close>"Close"</button>
                    </div>
                    {move || match data.get() {
                        None => view! {
                            <p class="muted" data-testid="inbox-loading">"Loading notifications…"</p>
                        }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="inbox-error">
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(items)) if items.is_empty() => view! {
                            <p class="empty" data-testid="inbox-empty">
                                "No notifications for your principal."
                            </p>
                        }.into_any(),
                        Some(Ok(items)) => view! {
                            <ul class="palette-list" data-testid="inbox-list">
                                {items.into_iter().map(|row| {
                                    let id = row
                                        .get("id")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned();
                                    let state = row
                                        .get("state")
                                        .and_then(Value::as_str)
                                        .unwrap_or("unknown")
                                        .to_owned();
                                    let channel = row
                                        .get("channel_kind")
                                        .and_then(Value::as_str)
                                        .unwrap_or("—")
                                        .to_owned();
                                    let created = row
                                        .get("created_at")
                                        .and_then(Value::as_str)
                                        .unwrap_or("—")
                                        .to_owned();
                                    let last_error = row
                                        .get("last_error")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned();
                                    let short = crate::components::short_id(Some(id.as_str()));
                                    view! {
                                        <li
                                            class="palette-item"
                                            data-testid="inbox-row"
                                            data-id=id.clone()
                                            data-state=state.clone()
                                            data-channel=channel.clone()
                                        >
                                            <span class="mono">{short}</span>
                                            <span>
                                                {format!("{channel} · {}", state.replace('_', " "))}
                                            </span>
                                            <span class="muted mono">{created}</span>
                                            {(!last_error.is_empty()).then(|| view! {
                                                <span class="rail-refusal">{last_error.clone()}</span>
                                            })}
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any(),
                    }}
                </div>
            </div>
        })}
    }
}

/// The role view preset picker: the tenant's configured roles, chosen as a view only.
///
/// Selecting a preset stores a per-viewer preference and sets the shell's `data-view-role`
/// attribute; it emits no action and never modifies the manifest, the tenant or `ctx.role()`.
#[component]
pub fn RolePresetPicker() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let presets = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _me = ctx.me.get();
        let _manifest = ctx.manifest.get();
        async move { read_role_presets(ctx).await }
    });

    // The preset's visible view change: one root attribute, the same shape as `data-theme`.
    Effect::new(move |_| {
        let root = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element());
        let Some(root) = root else {
            return;
        };
        match ctx.view_role.get() {
            Some(role) => {
                let _ = root.set_attribute("data-view-role", &role);
            }
            None => {
                let _ = root.remove_attribute("data-view-role");
            }
        }
    });

    let on_change = move |event: web_sys::Event| {
        let value = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
            .map(|select| select.value())
            .unwrap_or_default();
        if value.is_empty() {
            ctx.clear_view_role();
        } else {
            ctx.assume_role(value);
        }
    };

    view! {
        <div
            class="role-preset"
            data-testid="role-preset-control"
            style="display:flex;flex-direction:column;gap:4px;margin-bottom:10px"
        >
            <label for="role-preset-select" class="muted mono">"perspective preset"</label>
            <select
                id="role-preset-select"
                data-testid="role-preset"
                aria-label="Perspective preset"
                title="Perspective preset"
                on:change=on_change
                style="width:100%"
            >
                <option value="" selected=move || ctx.assumed_role().is_none()>
                    "No preset"
                </option>
                {move || match presets.get() {
                    None => view! {
                        <option value="" disabled=move || true>"Loading roles…"</option>
                    }.into_any(),
                    Some(Err(error)) => view! {
                        <option value="" disabled=move || true>
                            {format!("Roles unavailable: {error}")}
                        </option>
                    }.into_any(),
                    Some(Ok(items)) => items.into_iter().map(|preset| {
                        let key = preset.key;
                        let title = preset.title;
                        let selected_key = key.clone();
                        view! {
                            <option
                                value=key
                                selected=move || {
                                    ctx.assumed_role().as_deref() == Some(selected_key.as_str())
                                }
                            >
                                {title}
                            </option>
                        }
                    }).collect_view().into_any(),
                }}
            </select>
            {move || ctx.assumed_role().map(|role| view! {
                <span class="muted mono" data-testid="assumed-role">
                    {format!("view: {role}")}
                </span>
            })}
        </div>
    }
}

/// The accessible building directory: the nine levels and their home rooms from
/// `GEMBA-WALK-SPEC` §4.1. A room with a route opens its `NAV` destination; a room whose slice
/// has no route names that fact.
#[component]
fn BuildingDirectory() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let pathname = use_location().pathname;
    view! {
        <div data-testid="building-directory">
            {move || {
                let role = ctx.role();
                let (label, href) = home_room(role.as_deref());
                let role_text = home_role(role.as_deref()).to_owned();
                view! {
                    <p class="muted" data-testid="home-room">
                        "Home room: " <A href=href>{label}</A> " · role " <span class="mono">{role_text}</span>
                    </p>
                }
            }}
            {BUILDING.iter().map(|floor| {
                let sides = [("Operations", floor.ops), ("Change Management", floor.change)];
                view! {
                    <div class="map-group" data-testid=format!("floor-{}", floor.code)>
                        <h3 class="nav-label">{format!("{} · {}", floor.code, floor.title)}</h3>
                        {sides.into_iter().map(|(side, rooms)| view! {
                            <div>
                                <h4 class="muted">{side}</h4>
                                <ul class="palette-list">
                                    {rooms.iter().map(|room| {
                                        match room.href {
                                            Some(href) => {
                                                let path = pathname.get();
                                                let dest = destination(href);
                                                let available = dest.map(|d| permitted(&ctx, d.gate)).unwrap_or(false);
                                                let current = dest.map(|d| is_current(&path, &d)).unwrap_or(false);
                                                if available {
                                                    let exact = dest.map(|d| d.exact).unwrap_or(false);
                                                    view! {
                                                        <li>
                                                            <A href=href exact=exact>
                                                                <span class="palette-item" data-current=current.to_string() on:click=move |_| ctx.map_open.set(false)>
                                                                    <span>{room.label}</span>
                                                                    <span class="muted mono">{href}</span>
                                                                </span>
                                                            </A>
                                                        </li>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <li>
                                                            <span class="palette-item unavailable" aria-disabled="true">
                                                                <span>{room.label}</span>
                                                                <span class="muted mono">"unavailable"</span>
                                                            </span>
                                                        </li>
                                                    }.into_any()
                                                }
                                            }
                                            None => view! {
                                                <li>
                                                    <span class="palette-item unavailable" aria-disabled="true" data-testid="room-not-live">
                                                        <span>{room.label}</span>
                                                        <span class="muted">{format!("not yet live — {}", room.note)}</span>
                                                    </span>
                                                </li>
                                            }.into_any(),
                                        }
                                    }).collect_view()}
                                </ul>
                            </div>
                        }).collect_view()}
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sidebar and the map render one destination table; `/tools` must be in it and gated
    /// on the read it performs, so a role without `tools.list` never sees the destination.
    #[test]
    fn tools_destination_is_gated_on_tools_list() {
        let destination = NAV
            .iter()
            .flat_map(|group| group.items.iter())
            .find(|destination| destination.href == "/tools")
            .expect("the /tools destination is in the one destination table");
        assert_eq!(destination.label, "Tools");
        match destination.gate {
            Gate::Action(name) => assert_eq!(name, "tools.list"),
            _ => panic!("the /tools destination must be gated on tools.list"),
        }
    }
    /// The building directory's one-home rule: every NAV destination is in exactly one room,
    /// and every room href is a NAV destination.
    #[test]
    fn every_nav_destination_has_one_home_room() {
        use std::collections::HashMap;
        let mut homes: HashMap<&str, usize> = HashMap::new();
        for floor in BUILDING {
            for room in floor.ops.iter().chain(floor.change.iter()) {
                if let Some(href) = room.href {
                    *homes.entry(href).or_insert(0) += 1;
                }
            }
        }
        for dest in NAV.iter().flat_map(|group| group.items.iter()) {
            assert_eq!(
                homes.get(dest.href).copied(),
                Some(1),
                "NAV destination {} must appear in exactly one room",
                dest.href
            );
        }
        for (href, count) in &homes {
            assert_eq!(*count, 1, "room href {href} appears {count} times");
            assert!(
                NAV.iter()
                    .flat_map(|group| group.items.iter())
                    .any(|dest| dest.href == *href),
                "room href {href} is not a NAV destination"
            );
        }
    }
    /// The home room follows the caller's role and defaults to a customer in the O1 lobby.
    #[test]
    fn the_home_room_follows_the_role_and_defaults_to_customer() {
        assert_eq!(DEFAULT_ROLE, "customer");
        assert_eq!(home_href(None), "/");
        assert_eq!(home_href(Some("  ")), "/");
        assert_eq!(home_href(Some("customer")), "/");
        assert_eq!(home_href(Some("nobody")), "/");
        assert_eq!(home_room(None), ("Today", "/"));
        assert_eq!(home_href(Some("admin")), "/portfolio");
        assert_eq!(home_href(Some("viewer")), "/outputs");
        assert_eq!(home_href(Some("kata_executor")), "/improve");
        for role in [
            None,
            Some("customer"),
            Some("admin"),
            Some("viewer"),
            Some("kata_executor"),
        ] {
            let (_, href) = home_room(role);
            assert!(
                destination(href).is_some(),
                "home href {href} is not a NAV destination"
            );
        }
    }
}
