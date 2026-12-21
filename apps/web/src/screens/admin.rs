//! Admin — the registry, jobs, the audit log, the licence and the unconfigured externals
//! (S12 screen 9).
//!
//! The screen is a read surface with one write (`jobs.retry`). It shows what the service
//! actually reports: a tab whose upstream is not configured renders the reason, never zeros,
//! and the action detail is `actions.describe`'s own schema rather than a second description.

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, age, short_id};
use crate::records::RecordsPanel;
use crate::screens::v2_data::read_all_items;
use crate::screens::walk_reads::WalkReads;
use crate::sheet::ActionSheet;
use crate::state::AppCtx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Actions,
    Records,
    Jobs,
    Audit,
    Licence,
    Workers,
    Billing,
}

impl Tab {
    const ALL: [Tab; 7] = [
        Tab::Actions,
        Tab::Records,
        Tab::Jobs,
        Tab::Audit,
        Tab::Licence,
        Tab::Workers,
        Tab::Billing,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::Actions => "Actions",
            Tab::Records => "Records",
            Tab::Jobs => "Jobs",
            Tab::Audit => "Audit",
            Tab::Licence => "Licence",
            Tab::Workers => "Workers",
            Tab::Billing => "Billing",
        }
    }

    fn action(self) -> &'static str {
        match self {
            Tab::Actions => "actions.list",
            Tab::Records => "actions.list",
            Tab::Jobs => "jobs.list",
            Tab::Audit => "audit.list",
            Tab::Licence => "licences.get",
            Tab::Workers => "workers.list",
            Tab::Billing => "billing.summary",
        }
    }
}

const JOB_STATUSES: [&str; 5] = ["pending", "running", "succeeded", "failed", "dead"];

#[derive(Clone, Debug, Deserialize)]
struct ActionManifest {
    #[serde(default)]
    actions: Vec<ActionEntry>,
}

#[derive(Clone, Debug, Deserialize)]
struct ActionEntry {
    name: String,
    version: u32,
    kind: String,
    #[serde(default)]
    scopes: Vec<String>,
    idempotent: bool,
    timeout_ms: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct ActionSpec {
    name: String,
    version: u32,
    kind: String,
    #[serde(default)]
    scopes: Vec<String>,
    effect: String,
    confirm: String,
    tenancy: String,
    spec_hash: String,
    input: Value,
    output: Value,
}

#[derive(Clone, Debug, Deserialize)]
struct JobView {
    id: String,
    kind: String,
    status: String,
    attempts: i32,
    max_attempts: i32,
    #[serde(default)]
    last_error: Option<String>,
    run_after: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize)]
struct AuditView {
    id: String,
    #[serde(default)]
    actor_id: Option<String>,
    actor_kind: String,
    action: String,
    status: String,
    #[serde(default)]
    resource_type: Option<String>,
    #[serde(default)]
    resource_id: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize)]
struct LicenceView {
    app_key: String,
    status: String,
    #[serde(default)]
    expires_at: Option<DateTime<Utc>>,
    checked_at: DateTime<Utc>,
}

/// One `(kind, status)` bucket of the conveyor's durable queue (`workers.list`).
#[derive(Clone, Debug, Deserialize)]
struct WorkerQueueRow {
    kind: String,
    status: String,
    count: i64,
}

/// One host the conveyor's agent may reach (`workers.list`).
#[derive(Clone, Debug, Deserialize)]
struct WorkerHostRow {
    name: String,
    role: String,
    mechanism: String,
    #[serde(default)]
    units: Vec<String>,
    enabled: bool,
}

/// The worker inventory: the queue's depth and the host registry. Internal, not external.
#[derive(Clone, Debug, Deserialize)]
struct WorkersView {
    #[serde(default)]
    queue: Vec<WorkerQueueRow>,
    #[serde(default)]
    hosts: Vec<WorkerHostRow>,
}

/// The latest runner attempt dispatched for a leased job (`workers.leases`).
#[derive(Clone, Debug, Deserialize)]
struct RunnerAttemptRow {
    attempt: i32,
    image: String,
    job_name: String,
    status: String,
}

/// One job holding a live lease (`workers.leases`).
#[derive(Clone, Debug, Deserialize)]
struct WorkerLeaseRow {
    id: String,
    kind: String,
    status: String,
    attempts: i32,
    max_attempts: i32,
    lease_until: DateTime<Utc>,
    #[serde(default)]
    runner: Option<RunnerAttemptRow>,
    #[serde(default)]
    run_id: Option<String>,
}

/// The answering process's build stamp; either field is null when the image was not stamped.
#[derive(Clone, Debug, Deserialize)]
struct BuildView {
    #[serde(default)]
    git_sha: Option<String>,
    #[serde(default)]
    build_time: Option<String>,
}

/// The live leases and the build that serves them (`workers.leases`, #1317).
#[derive(Clone, Debug, Deserialize)]
struct WorkersLeasesView {
    #[serde(default)]
    items: Vec<WorkerLeaseRow>,
    build: BuildView,
}

/// The Workers tab: the queue and hosts (critical) plus the lease read, which may be absent
/// from the role's manifest (`None`) or refused on its own (`Some(Err)`) without blanking them.
#[derive(Clone, Debug)]
struct WorkersTab {
    workers: WorkersView,
    leases: Option<Result<WorkersLeasesView, ApiError>>,
}

/// The ledger figure `billing.summary` reports over its window. Internal, not external.
#[derive(Clone, Debug, Deserialize)]
struct BillingView {
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    inference_calls: i64,
    tool_calls: i64,
    total_usd: f64,
}

#[derive(Clone)]
enum TabData {
    Actions(Vec<ActionEntry>),
    Records(Vec<String>),
    Jobs(Vec<JobView>),
    Audit(Vec<AuditView>),
    Licence(LicenceView),
    Workers(WorkersTab),
    Billing(BillingView),
}

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

/// Every page of the live leases, keeping the build identity from the first page.
async fn load_leases(client: &Client) -> Result<WorkersLeasesView, ApiError> {
    let mut items = Vec::new();
    let mut build: Option<BuildView> = None;
    let mut cursor: Option<String> = None;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..50 {
        let mut input = json!({ "limit": 50 });
        if let Some(next) = cursor.as_deref() {
            if !next.is_empty() {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                input["cursor"] = json!(next);
            }
        }
        let invocation = client
            .invoke("workers.leases", input, InvokeOptions::default())
            .await?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let page: WorkersLeasesView = parse(invocation.output, "leases")?;
        if next
            .as_deref()
            .is_some_and(|next| !next.is_empty() && seen.contains(next))
        {
            break;
        }
        if build.is_none() {
            build = Some(page.build);
        }
        items.extend(page.items);
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(WorkersLeasesView {
        items,
        build: build.unwrap_or(BuildView {
            git_sha: None,
            build_time: None,
        }),
    })
}

/// The time left on a live lease, compactly. A lease in the read is in the future by definition.
fn lease_remaining(at: DateTime<Utc>) -> String {
    let seconds = (at - Utc::now()).num_seconds().max(0);
    match seconds {
        0..=59 => format!("in {seconds}s"),
        60..=3_599 => format!("in {}m {:02}s", seconds / 60, seconds % 60),
        _ => format!("in {}h {:02}m", seconds / 3_600, (seconds % 3_600) / 60),
    }
}

fn load(
    ctx: AppCtx,
    tab: RwSignal<Tab>,
    job_status: RwSignal<Option<String>>,
) -> LocalResource<Result<TabData, ApiError>> {
    LocalResource::new(move || {
        // Every reactive input is read before the first await.
        let _tenant = ctx.tenant.get();
        let selected = tab.get();
        let job_filter = job_status.get();
        // The lease read is optional per role; read the manifest before the first await.
        let has_leases = ctx.has_action("workers.leases");
        let client = ctx.client();
        async move {
            match selected {
                Tab::Actions | Tab::Records => {
                    let manifest: ActionManifest = parse(
                        client
                            .invoke("actions.list", json!({}), InvokeOptions::default())
                            .await?
                            .output,
                        "actions",
                    )?;
                    if selected == Tab::Records {
                        Ok(TabData::Records(
                            manifest
                                .actions
                                .into_iter()
                                .map(|action| action.name)
                                .collect(),
                        ))
                    } else {
                        Ok(TabData::Actions(manifest.actions))
                    }
                }
                Tab::Jobs => {
                    let mut input = json!({"limit": 50});
                    if let Some(status) = job_filter {
                        input["status"] = json!(status);
                    }
                    let items: Vec<JobView> =
                        read_all_items::<JobView>(&client, "jobs.list", input).await?;
                    Ok(TabData::Jobs(items))
                }
                Tab::Audit => {
                    // The latest page only: the audit log is append-only, so walking every page
                    // on a tab switch would read the whole history for a recent-activity view.
                    let page: Page<AuditView> = parse(
                        client
                            .invoke("audit.list", json!({"limit": 50}), InvokeOptions::default())
                            .await?
                            .output,
                        "audit",
                    )?;
                    Ok(TabData::Audit(page.items))
                }
                Tab::Licence => {
                    let licence: LicenceView = parse(
                        client
                            .invoke("licences.get", json!({}), InvokeOptions::default())
                            .await?
                            .output,
                        "licence",
                    )?;
                    Ok(TabData::Licence(licence))
                }
                Tab::Workers => {
                    let workers: WorkersView = parse(
                        client
                            .invoke("workers.list", json!({}), InvokeOptions::default())
                            .await?
                            .output,
                        "workers",
                    )?;
                    let leases = if has_leases {
                        Some(load_leases(&client).await)
                    } else {
                        None
                    };
                    Ok(TabData::Workers(WorkersTab { workers, leases }))
                }
                Tab::Billing => Ok(TabData::Billing(parse(
                    client
                        .invoke("billing.summary", json!({}), InvokeOptions::default())
                        .await?
                        .output,
                    "billing",
                )?)),
            }
        }
    })
}

#[component]
pub fn AdminScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let tab = RwSignal::new(Tab::Actions);
    let job_status = RwSignal::new(Option::<String>::None);
    let data = load(ctx, tab, job_status);
    let retry = Callback::new(move |_| data.refetch());
    let detail = RwSignal::new(Option::<Result<ActionSpec, String>>::None);
    let notice = RwSignal::new(Option::<String>::None);

    let on_retry_job = Callback::new(move |job_id: String| {
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "jobs.retry",
                    json!({"id": job_id}),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => data.refetch(),
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    let describe = Callback::new(move |name: String| {
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "actions.describe",
                    json!({"name": name}),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => match parse::<ActionSpec>(invocation.output, "action") {
                    Ok(spec) => detail.set(Some(Ok(spec))),
                    Err(error) => detail.set(Some(Err(error.to_string()))),
                },
                Err(error) => detail.set(Some(Err(error.to_string()))),
            }
        });
    });

    view! {
        <section class="screen">
            {move || {
                if !ctx.has_action("actions.list") {
                    return view! {
                        <Planned
                            title="Admin is planned".to_owned()
                            detail="actions.list is not in this role's manifest; the operator surface is admin-only.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1>"Admin"</h1>
                            <p class="muted">"The registry, the worker queue, the audit trail and the entitling licence — read from the service, not remembered."</p>
                        </div>
                        <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
                    </header>
                    <nav class="tabs" aria-label="Admin tabs">
                        {Tab::ALL.into_iter().map(|entry| {
                            view! {
                                <button
                                    class=move || if tab.get() == entry { "tab on" } else { "tab" }
                                    on:click=move |_| {
                                        tab.set(entry);
                                        detail.set(None);
                                    }
                                    disabled=move || !ctx.has_action(entry.action())
                                >{entry.label()}</button>
                            }
                        }).collect_view()}
                    </nav>
                    {move || notice.get().map(|message| view! {
                        <div class="callout warn" role="status"><p>{message}</p></div>
                    })}
                    {move || match data.get() {
                        None => view! { <p class="muted">"Reading the admin surface…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <ErrorPanel error=error on_retry=retry/>
                        }.into_any(),
                        Some(Ok(body)) => view! {
                            <AdminBody
                                body=body
                                job_status=job_status
                                detail=detail
                                describe=describe
                                on_retry_job=on_retry_job
                                on_retry=retry
                            />
                        }.into_any(),
                    }}
                }
                .into_any()
            }}
        <WalkReads title="Admin".to_owned() actions=vec!["tenants.get"]/>
        </section>
    }
}

#[component]
fn AdminBody(
    body: TabData,
    job_status: RwSignal<Option<String>>,
    detail: RwSignal<Option<Result<ActionSpec, String>>>,
    describe: Callback<String>,
    on_retry_job: Callback<String>,
    on_retry: Callback<()>,
) -> impl IntoView {
    match body {
        TabData::Actions(actions) => {
            let search = RwSignal::new(String::new());
            let sheet = RwSignal::new(None::<String>);
            view! {
                <div class="filterbar">
                    <label class="filter">
                        <span>"Find"</span>
                        <input
                            type="text"
                            placeholder="name or prefix…"
                            on:input=move |event| search.set(event_target_value(&event))
                        />
                    </label>
                </div>
                {move || {
                    let filter = search.get().to_lowercase();
                    let rows: Vec<ActionEntry> = actions
                        .iter()
                        .filter(|action| {
                            filter.is_empty() || action.name.to_lowercase().contains(&filter)
                        })
                        .cloned()
                        .collect();
                    let total = actions.len();
                    view! {
                        <p class="muted">
                            {format!("{} of {} actions this role may invoke.", rows.len(), total)}
                        </p>
                        <div style="overflow-x:auto">
                            <table class="table">
                                <thead><tr><th>"Action"</th><th>"Kind"</th><th>"Version"</th><th>"Scopes"</th><th>"Idempotent"</th><th>"Timeout"</th><th></th></tr></thead>
                                <tbody>
                                    {rows.into_iter().map(|action| {
                                        let name = action.name.clone();
                                        let sheet_name = action.name.clone();
                                        let scopes = action.scopes.join(", ");
                                        view! {
                                            <tr>
                                                <td class="mono">
                                                    <button class="link" on:click=move |_| describe.run(name.clone())>{action.name.clone()}</button>
                                                </td>
                                                <td>{action.kind.clone()}</td>
                                                <td class="num">{action.version}</td>
                                                <td class="muted">{scopes}</td>
                                                <td>{if action.idempotent { "yes" } else { "no" }}</td>
                                                <td class="num">{format!("{} ms", action.timeout_ms)}</td>
                                                <td>
                                                    <button
                                                        class="btn small"
                                                        data-testid="action-open-sheet"
                                                        on:click=move |_| sheet.set(Some(sheet_name.clone()))
                                                    >"Open"</button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }
                }}
                {move || sheet.get().map(|name| {
                    let header = name.clone();
                    view! {
                        <section class="panel" style="margin-top:12px">
                            <div class="ph">
                                <span class="mono">{header}</span>
                                <button class="btn small" on:click=move |_| sheet.set(None)>"Close"</button>
                            </div>
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(on_retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </section>
                    }
                })}
                {move || detail.get().map(|result| match result {
                    Err(error) => view! {
                        <div class="panel problem" role="alert"><p>{error}</p></div>
                    }.into_any(),
                    Ok(spec) => view! {
                        <section class="panel" style="margin-top:12px">
                            <div class="ph">
                                <span class="mono">{spec.name.clone()}</span>
                                <StatusPill status=spec.effect.clone()/>
                            </div>
                            <p class="muted">
                                {format!("v{} · {} · tenancy {} · confirm {} · hash {}", spec.version, spec.kind, spec.tenancy, spec.confirm, short_id(Some(&spec.spec_hash)))}
                            </p>
                            <p class="muted">{format!("scopes: {}", spec.scopes.join(", "))}</p>
                            <h3>"Input schema"</h3>
                            <pre class="code">{pretty(&spec.input)}</pre>
                            <h3>"Output schema"</h3>
                            <pre class="code">{pretty(&spec.output)}</pre>
                        </section>
                    }.into_any(),
                })}
            }.into_any()
        }
        TabData::Records(names) => view! {
            <RecordsPanel actions=names/>
        }.into_any(),
        TabData::Jobs(jobs) => view! {
            <div class="filterbar">
                <label class="filter">
                    <span>"Status"</span>
                    <select
                        on:change=move |event| {
                            let value = event_target_value(&event);
                            job_status.set(if value.is_empty() { None } else { Some(value) });
                        }
                    >
                        <option value="">"Every status"</option>
                        {JOB_STATUSES.into_iter().map(|status| view! {
                            <option value=status>{status}</option>
                        }).collect_view()}
                    </select>
                </label>
            </div>
            {if jobs.is_empty() {
                view! { <Empty message="No job matches this filter.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div style="overflow-x:auto">
                        <table class="table">
                            <thead><tr><th>"Job"</th><th>"Kind"</th><th>"Status"</th><th>"Attempts"</th><th>"Run after"</th><th>"Updated"</th><th>"Error"</th><th></th></tr></thead>
                            <tbody>
                                {jobs.into_iter().map(|job| {
                                    let retry_id = job.id.clone();
                                    let failed = job.status == "failed" || job.status == "dead";
                                    view! {
                                        <tr>
                                            <td class="mono">{short_id(Some(&job.id))}</td>
                                            <td>{job.kind.clone()}</td>
                                            <td><StatusPill status=job.status.clone()/></td>
                                            <td class="num">{format!("{}/{}", job.attempts, job.max_attempts)}</td>
                                            <td>{age(Some(job.run_after))}</td>
                                            <td>{age(Some(job.updated_at))}</td>
                                            <td class="muted">{job.last_error.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                            <td>
                                                {failed.then(|| view! {
                                                    <button class="btn small" on:click=move |_| on_retry_job.run(retry_id.clone())>"Retry"</button>
                                                })}
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
        }.into_any(),
        TabData::Audit(events) => view! {
            {if events.is_empty() {
                view! { <Empty message="No audit event in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div style="overflow-x:auto">
                        <table class="table">
                            <thead><tr><th>"When"</th><th>"Action"</th><th>"Status"</th><th>"Actor"</th><th>"Resource"</th><th>"Event"</th></tr></thead>
                            <tbody>
                                {events.into_iter().map(|event| view! {
                                    <tr>
                                        <td>{age(Some(event.created_at))}</td>
                                        <td class="mono">{event.action.clone()}</td>
                                        <td><StatusPill status=event.status.clone()/></td>
                                        <td>{format!("{} {}", event.actor_kind, short_id(event.actor_id.as_deref()))}</td>
                                        <td class="mono">{format!("{} {}", event.resource_type.unwrap_or_default(), short_id(event.resource_id.as_deref()))}</td>
                                        <td class="mono">{short_id(Some(&event.id))}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
            <p class="muted">
                "Latest 50 audit events (one page, newest first). The Audit screen pages through the full log."
            </p>
        }.into_any(),
        TabData::Licence(licence) => view! {
            <section class="panel">
                <div class="ph"><span>"Licence"</span><StatusPill status=licence.status.clone()/></div>
                <table class="table">
                    <tbody>
                        <tr><th>"App"</th><td class="mono">{licence.app_key.clone()}</td></tr>
                        <tr><th>"Status"</th><td>{licence.status.clone()}</td></tr>
                        <tr><th>"Expires"</th><td>{licence.expires_at.map(|at| at.to_rfc3339()).unwrap_or_else(|| "no expiry".to_owned())}</td></tr>
                        <tr><th>"Checked"</th><td>{format!("{} ({})", licence.checked_at.to_rfc3339(), age(Some(licence.checked_at)))}</td></tr>
                    </tbody>
                </table>
                <p class="muted">"The synced entitlement is authoritative; this screen never writes it."</p>
            </section>
        }.into_any(),
        TabData::Workers(tab) => {
            let queue = tab.workers.queue;
            let hosts = tab.workers.hosts;
            let leases = tab.leases;
            view! {
                <section class="panel">
                    <div class="ph"><span>"Workers"</span></div>
                    <p class="muted">
                        "The conveyor's own durable queue, the hosts its agent can reach, and the leases a worker holds right now."
                    </p>
                    <h3>"Queue"</h3>
                    {if queue.is_empty() {
                        view! { <Empty message="No queued work.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <div style="overflow-x:auto">
                                <table class="table">
                                    <thead><tr><th>"Kind"</th><th>"Status"</th><th>"Count"</th></tr></thead>
                                    <tbody>
                                        {queue.into_iter().map(|row| view! {
                                            <tr>
                                                <td class="mono">{row.kind}</td>
                                                <td><StatusPill status=row.status/></td>
                                                <td class="num">{row.count}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }.into_any()
                    }}
                    <h3>"Hosts"</h3>
                    {if hosts.is_empty() {
                        view! { <p class="muted">"No hosts are registered."</p> }.into_any()
                    } else {
                        view! {
                            <div style="overflow-x:auto">
                                <table class="table">
                                    <thead><tr><th>"Name"</th><th>"Role"</th><th>"Mechanism"</th><th>"Units"</th><th>"Enabled"</th></tr></thead>
                                    <tbody>
                                        {hosts.into_iter().map(|host| view! {
                                            <tr>
                                                <td class="mono">{host.name}</td>
                                                <td>{host.role}</td>
                                                <td>{host.mechanism}</td>
                                                <td class="mono">{host.units.join(", ")}</td>
                                                <td>{if host.enabled { "yes" } else { "no" }}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }.into_any()
                    }}
                    <h3>"Live leases"</h3>
                    {match leases {
                        None => view! {
                            <Planned
                                title="Live leases are planned".to_owned()
                                detail="workers.leases is not in this role's manifest; the lease and build read appears when it is granted.".to_owned()
                            />
                        }.into_any(),
                        Some(Err(error)) => view! {
                            <ErrorPanel error=error on_retry=on_retry/>
                        }.into_any(),
                        Some(Ok(leases)) => {
                            let sha = leases.build.git_sha.clone().unwrap_or_else(|| "not stamped".to_owned());
                            let built = leases.build.build_time.clone().unwrap_or_else(|| "—".to_owned());
                            view! {
                                <p class="muted">
                                    "Build "
                                    <span class="mono">{sha}</span>
                                    " · "
                                    <span class="mono">{built}</span>
                                </p>
                                {if leases.items.is_empty() {
                                    view! { <Empty message="No live lease.".to_owned()/> }.into_any()
                                } else {
                                    view! {
                                        <div style="overflow-x:auto">
                                            <table class="table" data-testid="admin-leases">
                                                <thead><tr>
                                                    <th>"Job"</th><th>"Kind"</th><th>"Status"</th>
                                                    <th>"Attempts"</th><th>"Lease expires"</th>
                                                    <th>"Runner"</th><th>"Run"</th>
                                                </tr></thead>
                                                <tbody>
                                                    {leases.items.into_iter().map(|row| {
                                                        let id = short_id(Some(&row.id));
                                                        let kind = row.kind;
                                                        let status = row.status;
                                                        let attempts = format!("{}/{}", row.attempts, row.max_attempts);
                                                        let expires = lease_remaining(row.lease_until);
                                                        let runner = row.runner.map(|attempt| {
                                                            format!("{} · {} · {}", attempt.image, attempt.job_name, attempt.status)
                                                        }).unwrap_or_else(|| "—".to_owned());
                                                        let run = row.run_id.clone().unwrap_or_else(|| "—".to_owned());
                                                        view! {
                                                            <tr>
                                                                <td class="mono">{id}</td>
                                                                <td class="mono">{kind}</td>
                                                                <td><StatusPill status=status/></td>
                                                                <td class="num">{attempts}</td>
                                                                <td>{expires}</td>
                                                                <td class="mono">{runner}</td>
                                                                <td class="mono">{run}</td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    }.into_any()
                                }}
                            }.into_any()
                        }
                    }}
                </section>
            }.into_any()
        }
        TabData::Billing(billing) => view! {
            <section class="panel">
                <div class="ph"><span>"Billing"</span></div>
                <p class="muted">"The ledger figure over its window; this screen never writes it."</p>
                <table class="table">
                    <tbody>
                        <tr><th>"Window"</th><td>{format!("{} → {}", billing.from.to_rfc3339(), billing.to.to_rfc3339())}</td></tr>
                        <tr><th>"Inference calls"</th><td class="num">{billing.inference_calls}</td></tr>
                        <tr><th>"Tool calls"</th><td class="num">{billing.tool_calls}</td></tr>
                        <tr><th>"Total"</th><td class="num">{format!("${:.6}", billing.total_usd)}</td></tr>
                    </tbody>
                </table>
            </section>
        }.into_any(),
    }
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}
