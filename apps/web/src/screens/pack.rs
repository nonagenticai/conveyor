//! The public design-pack records the console reads over same-origin GETs (issue #2668).
//!
//! Three studio pages read JSON the server already serves — no action exists and none is added:
//! the live standards record (`/design/data/standards.json`), the live issue registry
//! (`/design/data/issues.json`) and the build-control snapshot (`/design/docs/control.json`).
//! A 404/410/503 is the named "not published" state, never an empty table; the standards
//! response's freshness headers (`X-Record-Version`, `X-Record-Lag`, `X-Record-Age-Seconds`) are
//! rendered as facts beside the rows.

use serde_json::Value;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCredentials, RequestInit, RequestMode, Response};

/// One served pack record and its freshness headers (standards only; absent elsewhere).
#[derive(Clone, Debug, PartialEq)]
pub struct PackRead {
    pub body: Value,
    pub record_version: Option<String>,
    pub record_lag: Option<String>,
    pub record_age: Option<String>,
}

/// Why a pack record could not be read. Both variants are shown verbatim; neither is an error
/// colour without a fact.
#[derive(Clone, Debug, PartialEq)]
pub enum PackError {
    /// The server answered 404/410/503: the record has not been published yet.
    Unpublished { path: String, status: u16 },
    /// The issue list is not loaded yet (`issue-registry-not-loaded`): a neutral notice.
    IssueRegistryNotLoaded { path: String },
    /// The public tenant has no usable repository (`issue-registry-unconfigured`).
    IssueRegistryUnconfigured { path: String },
    /// Any other non-success status, or a transport/parse failure.
    Failed { path: String, message: String },
}

impl PackError {
    pub fn message(&self) -> String {
        match self {
            PackError::Unpublished { path, status } => format!(
                "the record {path} is not published (HTTP {status}); the design pack has not been built or the record worker has not run"
            ),
            PackError::IssueRegistryNotLoaded { .. } => {
                "the issue list is not loaded yet; it will appear here once the first load has finished".to_owned()
            }
            PackError::IssueRegistryUnconfigured { .. } => {
                "no usable repository is set up for the issue list".to_owned()
            }
            PackError::Failed { path, message } => {
                format!("the record {path} could not be read: {message}")
            }
        }
    }
}

fn js(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

/// GET one same-origin pack record. No bearer and no tenant header: these paths are public reads
/// served by the same API origin (`crates/api/src/design.rs`).
pub async fn get(path: &str) -> Result<PackRead, PackError> {
    let fail = |message: String| PackError::Failed {
        path: path.to_owned(),
        message,
    };
    let window = web_sys::window().ok_or_else(|| fail("no window".into()))?;
    let init = RequestInit::new();
    init.set_method("GET");
    init.set_mode(RequestMode::SameOrigin);
    init.set_credentials(RequestCredentials::SameOrigin);
    let request = Request::new_with_str_and_init(path, &init).map_err(|e| fail(js(e)))?;
    let response = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| fail(js(e)))?;
    let response: Response = response
        .dyn_into()
        .map_err(|_| fail("fetch did not return a Response".into()))?;
    let status = response.status();
    if !response.ok() {
        if matches!(status, 404 | 410 | 503) {
            let text = JsFuture::from(response.text().map_err(|e| fail(js(e)))?)
                .await
                .map_err(|e| fail(js(e)))?
                .as_string()
                .unwrap_or_default();
            let kind = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|body| body.get("type").and_then(Value::as_str).map(str::to_owned))
                .unwrap_or_default();
            if status == 503 && kind == "issue-registry-not-loaded" {
                return Err(PackError::IssueRegistryNotLoaded {
                    path: path.to_owned(),
                });
            }
            if status == 503 && kind == "issue-registry-unconfigured" {
                return Err(PackError::IssueRegistryUnconfigured {
                    path: path.to_owned(),
                });
            }
            return Err(PackError::Unpublished {
                path: path.to_owned(),
                status,
            });
        }
        return Err(fail(format!("HTTP {status}")));
    }
    let header = |name: &str| response.headers().get(name).ok().flatten();
    let record_version = header("x-record-version");
    let record_lag = header("x-record-lag");
    let record_age = header("x-record-age-seconds");
    let text = JsFuture::from(response.text().map_err(|e| fail(js(e)))?)
        .await
        .map_err(|e| fail(js(e)))?
        .as_string()
        .ok_or_else(|| fail("the response body is not text".into()))?;
    let body: Value =
        serde_json::from_str(&text).map_err(|e| fail(format!("invalid JSON: {e}")))?;
    Ok(PackRead {
        body,
        record_version,
        record_lag,
        record_age,
    })
}

/// The allowed tab for a raw `?tab=` value, or the default.
pub fn tab_value(raw: Option<String>, allowed: &[&str], default: &str) -> String {
    match raw {
        Some(value) if allowed.iter().any(|key| *key == value) => value,
        _ => default.to_owned(),
    }
}

/// The text of a JSON value at a key, or "—".
pub fn text(value: &Value, key: &str) -> String {
    match value.get(key) {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => "—".to_owned(),
    }
}

// ---------------------------------------------------------------------------------------------
// The three tabs. Each reads one pack record and renders it, or its named unpublished state.
// ---------------------------------------------------------------------------------------------

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;
use leptos_router::hooks::use_query_map;

use crate::components::StatusPill;
use crate::state::AppCtx;

fn pct(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn list_at<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// Render one pack error as the named state.
fn pack_error(error: &PackError) -> impl IntoView {
    let message = error.message();
    view! {
        <p class="notice" role="alert" data-testid="pack-unpublished">{message}</p>
    }
}

// --- Standards ------------------------------------------------------------------------------

fn standards_href(
    standard: &str,
    status: &str,
    due: &str,
    mandatory: &str,
    project: &str,
) -> String {
    let mut parts = vec!["/documents?tab=standards".to_owned()];
    for (key, value) in [
        ("standard", standard),
        ("status", status),
        ("due", due),
        ("mandatory", mandatory),
        ("project", project),
    ] {
        if !value.is_empty() {
            parts.push(format!("{key}={}", pct(value)));
        }
    }
    parts.join("&")
}

#[component]
pub fn StandardsTab() -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    let read = LocalResource::new(move || async move { get("/design/data/standards.json").await });

    let current = move |key: &'static str| query.get().get(key).unwrap_or_default();
    let go = Callback::new(move |(key, value): (&'static str, String)| {
        let q = query.get_untracked();
        let next = |name: &str| -> String {
            if name == key {
                value.clone()
            } else {
                q.get(name).unwrap_or_default()
            }
        };
        let href = standards_href(
            &next("standard"),
            &next("status"),
            &next("due"),
            &next("mandatory"),
            &next("project"),
        );
        navigate(
            &href,
            NavigateOptions {
                replace: true,
                ..Default::default()
            },
        );
    });
    view! {
        <section class="screen" data-testid="standards-tab" aria-label="Standards">
            <p class="muted">
                "The programme's standards record: every artefact with its standard, subject, status and due state, from the served record. The record's version and lag are the server's headers."
            </p>
            {move || match read.get() {
                None => view! { <p class="muted">"Reading the standards record…"</p> }.into_any(),
                Some(Err(error)) => pack_error(&error).into_any(),
                Some(Ok(record)) => {
                    let artefacts = list_at(&record.body, "artefacts").to_vec();
                    let standard_now = current("standard");
                    let status_now = current("status");
                    let due_now = current("due");
                    let mandatory_now = current("mandatory");
                    let project_now = current("project");
                    let standards: Vec<String> = {
                        let mut seen: Vec<String> = artefacts
                            .iter()
                            .filter_map(|a| a.get("standard").and_then(Value::as_str))
                            .map(str::to_owned)
                            .collect();
                        seen.sort();
                        seen.dedup();
                        seen
                    };
                    let rows: Vec<Value> = artefacts
                        .iter()
                        .filter(|a| {
                            if !standard_now.is_empty() && text(a, "standard") != standard_now { return false; }
                            if !status_now.is_empty() && text(a, "status") != status_now { return false; }
                            let due = a.get("due_state").and_then(Value::as_str).unwrap_or("due");
                            if !due_now.is_empty() && due != due_now { return false; }
                            let required = a.get("mandatory").and_then(Value::as_bool).unwrap_or(true);
                            if mandatory_now == "required" && !required { return false; }
                            if mandatory_now == "optional" && required { return false; }
                            if !project_now.is_empty() {
                                let key = a.get("subject").and_then(|s| s.get("project_key")).and_then(Value::as_str).unwrap_or("");
                                if !project_now.split(',').any(|p| p.trim() == key) { return false; }
                            }
                            true
                        })
                        .cloned()
                        .collect();
                    let freshness = match (&record.record_version, &record.record_lag, &record.record_age) {
                        (Some(v), lag, age) => format!(
                            "record v{v} · lag {} · age {} s",
                            lag.as_deref().unwrap_or("—"),
                            age.as_deref().unwrap_or("—")
                        ),
                        (None, _, _) => "record version not reported (published pack fallback)".to_owned(),
                    };
                    view! {
                        <div class="filterbar" data-testid="standards-filters">
                            <label class="filter">
                                <span>"Standard"</span>
                                <select on:change=move |ev| go.run(("standard", event_target_value(&ev)))>
                                    <option value="" selected={standard_now.is_empty()}>"all"</option>
                                    {standards.iter().map(|s| {
                                        let s = s.clone();
                                        let selected = s == standard_now;
                                        view! { <option value=s.clone() selected=selected>{s.clone()}</option> }
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="filter">
                                <span>"Status"</span>
                                <select on:change=move |ev| go.run(("status", event_target_value(&ev)))>
                                    <option value="" selected={status_now.is_empty()}>"all"</option>
                                    {["evidenced", "partial", "absent"].into_iter().map(|s| {
                                        view! { <option value=s selected={s == status_now}>{s}</option> }
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="filter">
                                <span>"Due"</span>
                                <select on:change=move |ev| go.run(("due", event_target_value(&ev)))>
                                    <option value="" selected={due_now.is_empty()}>"all"</option>
                                    {["due", "scheduled"].into_iter().map(|s| {
                                        view! { <option value=s selected={s == due_now}>{s}</option> }
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="filter">
                                <span>"Mandatory"</span>
                                <select on:change=move |ev| go.run(("mandatory", event_target_value(&ev)))>
                                    <option value="" selected={mandatory_now.is_empty()}>"all"</option>
                                    {["required", "optional"].into_iter().map(|s| {
                                        view! { <option value=s selected={s == mandatory_now}>{s}</option> }
                                    }).collect_view()}
                                </select>
                            </label>
                        </div>
                        <p class="muted mono" data-testid="standards-freshness">{freshness}</p>
                        <p class="muted" data-testid="standards-count">
                            {format!("{} of {} artefact(s)", rows.len(), artefacts.len())}
                        </p>
                        {if artefacts.is_empty() {
                            view! { <p class="muted">"The standards record carries no artefact."</p> }.into_any()
                        } else if rows.is_empty() {
                            view! { <p class="muted">"No artefact matches the selected filters."</p> }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="standards-list">
                                    <thead>
                                        <tr><th>"Artefact"</th><th>"Standard"</th><th>"Subject"</th><th>"Status"</th><th>"Due"</th><th>"Class"</th><th>"Record"</th></tr>
                                    </thead>
                                    <tbody>
                                        {rows.iter().map(|a| {
                                            let id = text(a, "id");
                                            let subject = a.get("subject").cloned().unwrap_or(Value::Null);
                                            let required = a.get("mandatory").and_then(Value::as_bool).unwrap_or(true);
                                            let href = format!("/design/docs/standards/{id}.html");
                                            view! {
                                                <tr>
                                                    <td><a href=href target="_blank" rel="noopener">{text(a, "category")}</a></td>
                                                    <td>{text(a, "standard")}</td>
                                                    <td>{text(&subject, "title")}</td>
                                                    <td><StatusPill status=text(a, "status")/></td>
                                                    <td>{a.get("due_state").and_then(Value::as_str).unwrap_or("due").to_owned()}</td>
                                                    <td>{if required { "required" } else { "optional" }}</td>
                                                    <td class="mono">{text(a, "package_key")}</td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                    }.into_any()
                }
            }}
        </section>
    }
}

// --- Contribute -----------------------------------------------------------------------------

const READY_LABEL: &str = "status:ready";
const CLAIMED_LABEL: &str = "status:claimed";
const BLOCKED_LABEL: &str = "status:blocked";

fn label_names(issue: &Value) -> Vec<String> {
    list_at(issue, "labels")
        .iter()
        .filter_map(|l| l.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

#[component]
pub fn ContributeTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let read = LocalResource::new(move || async move {
        let _tenant = ctx.tenant.get();
        let projects: std::collections::HashMap<i64, String> = {
            let client = ctx.client();
            match crate::screens::v2::load_projects(&client).await {
                Ok(rows) => {
                    let mut map = std::collections::HashMap::new();
                    for project in rows {
                        for n in list_at(&project.meta, "issues") {
                            if let Some(number) = n.as_i64() {
                                map.insert(number, project.key.clone());
                            }
                        }
                    }
                    map
                }
                Err(_) => std::collections::HashMap::new(),
            }
        };
        (get("/design/data/issues.json").await, projects)
    });

    view! {
        <section class="screen" data-testid="contribute-tab" aria-label="Contribute">
            <p class="muted">
                "Open work in the issue registry, grouped by status label and owning project: ready to claim, claimed, and blocked."
            </p>
            {move || match read.get() {
                None => view! { <p class="muted">"Reading the issue registry…"</p> }.into_any(),
                Some((Err(error), _)) => match &error {
                    PackError::IssueRegistryNotLoaded { .. } => view! {
                        <p class="notice" role="status" data-testid="contribute-not-loaded">
                            "The issue list is not loaded yet. It will appear here once the first load has finished."
                        </p>
                    }.into_any(),
                    PackError::IssueRegistryUnconfigured { .. } => view! {
                        <p class="notice" role="status" data-testid="contribute-unconfigured">
                            "No usable repository is set up, so the issue list cannot be loaded."
                        </p>
                    }.into_any(),
                    _ => pack_error(&error).into_any(),
                },
                Some((Ok(record), owners)) => {
                    let issues: Vec<Value> = list_at(&record.body, "issues")
                        .iter()
                        .filter(|i| {
                            i.get("state")
                                .and_then(Value::as_str)
                                .is_some_and(|state| state.eq_ignore_ascii_case("open"))
                        })
                        .cloned()
                        .collect();
                    let source = record
                        .body
                        .get("source")
                        .and_then(Value::as_str)
                        .or_else(|| {
                            record
                                .body
                                .get("provenance")
                                .and_then(|p| p.get("source"))
                                .and_then(Value::as_str)
                        })
                        .unwrap_or("unknown")
                        .to_owned();
                    let stale = record.body.get("stale").and_then(Value::as_bool).unwrap_or(false);
                    let generated = record
                        .body
                        .get("provenance")
                        .and_then(|p| p.get("generated_at"))
                        .and_then(Value::as_str)
                        .unwrap_or("—")
                        .to_owned();
                    let mut groups: Vec<(&str, &str, Vec<Value>)> = vec![
                        (READY_LABEL, "Ready to claim", Vec::new()),
                        (CLAIMED_LABEL, "Claimed", Vec::new()),
                        (BLOCKED_LABEL, "Blocked", Vec::new()),
                    ];
                    for issue in issues {
                        let labels = label_names(&issue);
                        for (label, _, rows) in groups.iter_mut() {
                            if labels.iter().any(|l| l == label) {
                                rows.push(issue.clone());
                            }
                        }
                    }
                    let project_groups: Vec<(&str, Vec<Value>)> = vec![
                        (READY_LABEL, groups[0].2.clone()),
                        (CLAIMED_LABEL, groups[1].2.clone()),
                        (BLOCKED_LABEL, groups[2].2.clone()),
                    ];
                    let owners_clone = owners.clone();
                    view! {
                        <p class="muted mono" data-testid="contribute-source">
                            {format!("source: {source} · generated: {generated}{}", if stale { " · STALE stored copy" } else { "" })}
                        </p>
                        {project_groups.into_iter().map(|(label, rows)| {
                            let title = match label { READY_LABEL => "Ready to claim", CLAIMED_LABEL => "Claimed", _ => "Blocked" };
                            let by_project = {
                                let mut map: std::collections::BTreeMap<String, Vec<Value>> = std::collections::BTreeMap::new();
                                for row in rows {
                                    let number = row.get("number").and_then(Value::as_i64).unwrap_or(0);
                                    let key = owners_clone.get(&number).cloned().unwrap_or_else(|| "Unassigned".to_owned());
                                    map.entry(key).or_default().push(row);
                                }
                                map
                            };
                            view! {
                                <section data-testid=format!("contribute-{}", label)>
                                <h2>{format!("{title} ({})", by_project.values().map(Vec::len).sum::<usize>())}</h2>
                                {if by_project.is_empty() {
                                    view! { <p class="muted">"No open issue in this group."</p> }.into_any()
                                } else {
                                    view! {
                                        {by_project.into_iter().map(|(key, items)| {
                                            view! {
                                                <h3>{key}</h3>
                                                <ul class="list">
                                                    {items.into_iter().map(|issue| {
                                                        let number = issue.get("number").and_then(Value::as_i64).unwrap_or(0);
                                                        let url = text(&issue, "url");
                                                        let title = text(&issue, "title");
                                                        view! {
                                                            <li>
                                                                <a href=url target="_blank" rel="noopener">{format!("#{number} {title}")}</a>
                                                            </li>
                                                        }
                                                    }).collect_view()}
                                                </ul>
                                            }
                                        }).collect_view()}
                                    }.into_any()
                                }}
                                </section>
                            }
                        }).collect_view()}
                    }.into_any()
                }
            }}
        </section>
    }
}

// --- Control --------------------------------------------------------------------------------

const CONTROL_GROUPS: [&str; 6] = [
    "failure",
    "cancelled",
    "in-progress",
    "success",
    "skipped",
    "unknown",
];

fn check_bucket(check: &Value) -> String {
    if let Some(bucket) = check.get("bucket").and_then(Value::as_str) {
        return bucket.to_owned();
    }
    let status = check.get("status").and_then(Value::as_str).unwrap_or("");
    let conclusion = check
        .get("conclusion")
        .and_then(Value::as_str)
        .unwrap_or("");
    if status != "completed" {
        return "in-progress".to_owned();
    }
    let bucket = match conclusion {
        "success" => "success",
        "cancelled" => "cancelled",
        "failure" | "timed_out" | "startup_failure" | "action_required" => "failure",
        "skipped" | "neutral" | "stale" => "skipped",
        _ => "unknown",
    };
    bucket.to_owned()
}

/// Collapse repeated runs of one check to the latest: by completed_at, started_at, then id.
fn latest_checks(pr: &Value) -> Vec<(String, String)> {
    let mut order: std::collections::BTreeMap<(String, String), (String, String, i64, String)> =
        std::collections::BTreeMap::new();
    for check in list_at(pr, "checks") {
        let name = check
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("unnamed")
            .to_owned();
        let kind = check
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("check")
            .to_owned();
        let done = check
            .get("completed_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let start = check
            .get("started_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let id = check.get("id").and_then(Value::as_i64).unwrap_or(0);
        let bucket = check_bucket(check);
        let key = (kind, name);
        let candidate = (done, start, id, bucket);
        let replace = match order.get(&key) {
            None => true,
            Some(current) => {
                (&candidate.0, &candidate.1, candidate.2) > (&current.0, &current.1, current.2)
            }
        };
        if replace {
            order.insert(key, candidate);
        }
    }
    let mut out: Vec<(String, String)> = order
        .into_iter()
        .map(|((_, name), (_, _, _, bucket))| (name, bucket))
        .collect();
    out.sort();
    out
}

fn is_stale(measured_at: &str, stale_after_seconds: i64, now_ms: f64) -> bool {
    match chrono::DateTime::parse_from_rfc3339(measured_at) {
        Ok(measured) => {
            let measured_ms = measured.timestamp_millis() as f64;
            now_ms - measured_ms > (stale_after_seconds as f64) * 1000.0
        }
        Err(_) => false,
    }
}

#[component]
pub fn ControlTab() -> impl IntoView {
    let read = LocalResource::new(move || async move { get("/design/docs/control.json").await });

    view! {
        <section class="screen" data-testid="control-tab" aria-label="Build control">
            <p class="muted">
                "The build's published control snapshot: work in progress, open pull requests by terminal check state, coverage and record agreement. A cancelled run is not a failure; an unknown reading is not zero."
            </p>
            {move || match read.get() {
                None => view! { <p class="muted">"Reading the control snapshot…"</p> }.into_any(),
                Some(Err(error)) => pack_error(&error).into_any(),
                Some(Ok(record)) => {
                    let body = &record.body;
                    if body.get("schema").and_then(Value::as_str) != Some("conveyor-control/v1") {
                        return view! {
                            <p class="notice" role="alert" data-testid="control-unreadable">
                                "The control file does not carry the conveyor-control/v1 schema; no queue is stated."
                            </p>
                        }.into_any();
                    }
                    let measured_at = body.get("measured_at").and_then(Value::as_str).unwrap_or("").to_owned();
                    let stale_after = body.get("stale_after_seconds").and_then(Value::as_i64).unwrap_or(6 * 3600);
                    let now_ms = js_sys::Date::now();
                    let stale = is_stale(&measured_at, stale_after, now_ms);
                    let wip = body.get("wip").cloned().unwrap_or(Value::Null);
                    let count = |key: &str| -> String {
                        match wip.get(key) {
                            Some(Value::Number(n)) => n.to_string(),
                            Some(Value::Bool(b)) => b.to_string(),
                            Some(Value::String(s)) => s.clone(),
                            _ => "unknown".to_owned(),
                        }
                    };
                    let coverage = body.get("coverage").cloned().unwrap_or(Value::Null);
                    let agreement = body.get("agreement").cloned().unwrap_or(Value::Null);
                    let coverage_text = match coverage.get("ok").and_then(Value::as_bool) {
                        Some(true) => "covered".to_owned(),
                        Some(false) => "zero categories".to_owned(),
                        None => "unknown".to_owned(),
                    };
                    let agreement_text = match agreement.get("ok").and_then(Value::as_bool) {
                        Some(true) => "agreement".to_owned(),
                        Some(false) => "disagree".to_owned(),
                        None => "unknown".to_owned(),
                    };
                    let pulls_known = body
                        .get("pull_requests")
                        .is_some_and(|value| !value.is_null());
                    let pulls = if pulls_known {
                        list_at(body, "pull_requests").to_vec()
                    } else {
                        Vec::new()
                    };
                    let errors: Vec<String> = list_at(body, "errors")
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect();
                    let queue_entries = body
                        .get("merge_queue")
                        .and_then(|q| q.get("entries"))
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let claim_branches = body
                        .get("claims")
                        .and_then(|c| c.get("branches"))
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let unit_rows = body
                        .get("units")
                        .and_then(|u| u.get("items"))
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let grouped: Vec<(&str, &str, Vec<Value>)> = CONTROL_GROUPS
                        .iter()
                        .map(|group| {
                            let rows: Vec<Value> = pulls
                                .iter()
                                .filter(|pr| pr.get("state").and_then(Value::as_str).unwrap_or("unknown") == *group)
                                .cloned()
                                .collect();
                            (*group, *group, rows)
                        })
                        .collect();
                    view! {
                        <p class="muted mono" data-testid="control-freshness">
                            {format!("measured {measured_at}{}", if stale { " · STALE (older than stale_after_seconds)" } else { "" })}
                        </p>
                        <h2>"Work in progress"</h2>
                        <table class="table" data-testid="control-wip">
                            <tbody>
                                <tr><th>"Open pull requests"</th><td>{count("open_pull_requests")}</td></tr>
                                <tr><th>"Real failing pull requests"</th><td>{count("failing_pull_requests")}</td></tr>
                                <tr><th>"Cancelled-only pull requests"</th><td>{count("cancelled_only_pull_requests")}</td></tr>
                                <tr><th>"Holds (janitor veto)"</th><td>{count("holds")}</td></tr>
                                <tr><th>"Open units"</th><td>{count("open_units")}</td></tr>
                                <tr><th>"Claim branches"</th><td>{count("claim_branches")}</td></tr>
                                <tr><th>"Cap / active lanes"</th><td>{format!("{} / {}", count("cap"), count("active_lanes"))}</td></tr>
                            </tbody>
                        </table>
                        <h2>"Readings"</h2>
                        <table class="table" data-testid="control-readings">
                            <tbody>
                                <tr><th>"Category coverage"</th><td data-testid="control-coverage">{coverage_text}</td></tr>
                                <tr><th>"Record agreement"</th><td data-testid="control-agreement">{agreement_text}</td></tr>
                            </tbody>
                        </table>
                        {(!errors.is_empty()).then(|| view! {
                            <div class="notice" role="alert" data-testid="control-errors">
                                <strong>"Unread fields at publish time"</strong>
                                <ul>
                                    {errors.into_iter().map(|e| view! { <li>{e}</li> }).collect_view()}
                                </ul>
                            </div>
                        })}
                        <h2>"Merge queue"</h2>
                        {if queue_entries.is_empty() {
                            view! { <p class="muted" data-testid="control-queue">"No merge-queue entry measured."</p> }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="control-queue">
                                    <thead><tr><th>"Pos"</th><th>"Pull request"</th><th>"State"</th></tr></thead>
                                    <tbody>
                                        {queue_entries.into_iter().map(|e| view! {
                                            <tr><td>{text(&e, "position")}</td><td>{format!("#{} {}", text(&e, "number"), text(&e, "title"))}</td><td>{text(&e, "state")}</td></tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                        <h2>"Claim branches"</h2>
                        {if claim_branches.is_empty() {
                            view! { <p class="muted" data-testid="control-claims">"No claim branch measured."</p> }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="control-claims">
                                    <thead><tr><th>"Branch"</th><th>"Issue"</th><th>"Head"</th></tr></thead>
                                    <tbody>
                                        {claim_branches.into_iter().map(|b| view! {
                                            <tr><td class="mono">{text(&b, "ref")}</td><td>{format!("#{}", text(&b, "issue"))}</td><td class="mono">{text(&b, "head_sha")}</td></tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                        <h2>"Open units"</h2>
                        {if unit_rows.is_empty() {
                            view! { <p class="muted" data-testid="control-units">"No open unit measured."</p> }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="control-units">
                                    <thead><tr><th>"Unit"</th><th>"Title"</th><th>"Status"</th></tr></thead>
                                    <tbody>
                                        {unit_rows.into_iter().map(|u| view! {
                                            <tr><td>{format!("#{}", text(&u, "number"))}</td><td>{text(&u, "title")}</td><td>{text(&u, "status")}</td></tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                        <h2>"Pull requests by check state"</h2>
                        {if !pulls_known {
                            view! {
                                <p class="notice" role="alert" data-testid="control-pulls-unknown">
                                    "The open pull requests could not be read at publish time; no queue state is stated."
                                </p>
                            }.into_any()
                        } else {
                        grouped.into_iter().map(|(group, _, rows)| {
                            view! {
                                <h3 data-testid=format!("control-group-{group}")>{format!("{group} ({})", rows.len())}</h3>
                                {if rows.is_empty() {
                                    view! { <p class="muted">"No pull request in this group."</p> }.into_any()
                                } else {
                                    view! {
                                        <table class="table" data-testid=format!("control-checks-{group}")>
                                            <thead><tr><th>"Pull request"</th><th>"Checks (latest run each)"</th></tr></thead>
                                            <tbody>
                                                {rows.into_iter().map(|pr| {
                                                    let number = pr.get("number").and_then(Value::as_i64).unwrap_or(0);
                                                    let title = text(&pr, "title");
                                                    let checks = latest_checks(&pr);
                                                    view! {
                                                        <tr>
                                                            <td>{format!("#{number} {title}")}</td>
                                                            <td>
                                                                {checks.into_iter().map(|(name, bucket)| {
                                                                    view! {
                                                                        <span class="badge" data-bucket=bucket.clone()>{format!("{name}: {bucket}")}</span>
                                                                        " "
                                                                    }
                                                                }).collect_view()}
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any()
                                }}
                            }
                        }).collect_view().into_any()
                        }}
                    }.into_any()
                }
            }}
        </section>
    }
}
