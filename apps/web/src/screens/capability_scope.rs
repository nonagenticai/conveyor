//! Capability scope — the programme envelope (SPEC_V2 §0, D80–D86) on `/programme?tab=scope`.
//!
//! Two same-origin public records, no action and no route of its own:
//! - `/scope.json` — the authored envelope (`design-scope/v1`), generated from
//!   `docs/design/scope.js` by `scripts/build-scope-json.cjs` and served with the web bundle;
//! - `/design/data/coverage.json` — the measured programme coverage record (a build output;
//!   404/410/503 means it has not been built here).
//!
//! Every project status is the coverage record's own value. When the record is absent the
//! status reads **not measured** — never green, never a fixture.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCredentials, RequestInit, RequestMode, Response};

use crate::components::StatusPill;

/// Why a public pack record could not be read.
#[derive(Clone, Debug, PartialEq)]
enum ScopeError {
    /// 404/410/503: the record has not been published (or, for coverage, not built).
    Published { path: &'static str, status: u16 },
    /// Any other non-success status, or a transport/parse failure.
    Failed { path: &'static str, message: String },
}

impl ScopeError {
    fn message(&self) -> String {
        match self {
            ScopeError::Published { path, status } => format!(
                "the record {path} is not published (HTTP {status}); the design pack has not been built for this origin"
            ),
            ScopeError::Failed { path, message } => {
                format!("the record {path} could not be read: {message}")
            }
        }
    }
}

fn js(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

/// GET one same-origin public record. No bearer and no tenant header: these paths are public
/// reads served by the same API origin.
async fn get_json(path: &'static str) -> Result<Value, ScopeError> {
    let fail = |message: String| ScopeError::Failed { path, message };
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
    if matches!(status, 404 | 410 | 503) {
        return Err(ScopeError::Published { path, status });
    }
    if !response.ok() {
        return Err(fail(format!("HTTP {status}")));
    }
    let text = JsFuture::from(response.text().map_err(|e| fail(js(e)))?)
        .await
        .map_err(|e| fail(js(e)))?
        .as_string()
        .ok_or_else(|| fail("the response body is not text".into()))?;
    serde_json::from_str(&text).map_err(|e| fail(format!("invalid JSON: {e}")))
}

/// The measured coverage record's per-project status and name.
#[derive(Clone, Debug, Default)]
struct Coverage {
    statuses: HashMap<String, String>,
    names: HashMap<String, String>,
}

impl Coverage {
    fn from_document(document: &Value) -> Option<Self> {
        let projects = document.get("projects")?.as_array()?;
        let mut out = Coverage::default();
        for row in projects {
            let Some(key) = row.get("key").and_then(Value::as_str) else {
                continue;
            };
            if let Some(status) = row.get("status").and_then(Value::as_str)
                && !status.is_empty()
            {
                out.statuses.insert(key.to_owned(), status.to_owned());
            }
            if let Some(name) = row.get("name").and_then(Value::as_str)
                && !name.is_empty()
            {
                out.names.insert(key.to_owned(), name.to_owned());
            }
        }
        Some(out)
    }

    fn name(&self, key: &str) -> String {
        self.names
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }

    fn status(&self, key: &str) -> Option<&str> {
        self.statuses.get(key).map(String::as_str)
    }
}

/// The scope envelope and, when the pack built one, the coverage record beside it.
#[derive(Clone, Debug)]
struct ScopeData {
    scope: Value,
    coverage: Option<Coverage>,
}

async fn load() -> Result<ScopeData, ScopeError> {
    let scope = get_json("/scope.json").await?;
    let coverage = match get_json("/design/data/coverage.json").await {
        Ok(document) => Coverage::from_document(&document),
        Err(ScopeError::Published { .. }) => None,
        Err(error) => return Err(error),
    };
    Ok(ScopeData { scope, coverage })
}

/// A layer or domain project entry: the scope record names each project by its key string;
/// an object row with `key`/`project` is accepted too.
fn key_of(row: &Value) -> String {
    match row {
        Value::String(key) => key.clone(),
        _ => row
            .get("key")
            .or_else(|| row.get("project"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    }
}

fn list<'a>(scope: &'a Value, key: &str) -> &'a [Value] {
    scope
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn text_at(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn status_cell(coverage: Option<&Coverage>, key: &str) -> AnyView {
    match coverage.and_then(|record| record.status(key)) {
        Some(status) => view! {
            <StatusPill status=status.to_owned()/>
        }
        .into_any(),
        None => view! {
            <span class="muted" data-testid="scope-status-not-measured">"not measured"</span>
        }
        .into_any(),
    }
}

/// One project row under a layer or a domain: key, resolved name, measured status.
fn project_row(coverage: Option<&Coverage>, key: &str) -> AnyView {
    let name = coverage
        .map(|record| record.name(key))
        .unwrap_or_else(|| key.to_owned());
    let status = status_cell(coverage, key);
    view! {
        <tr data-testid="scope-project-row" data-project=key.to_owned()>
            <td class="mono">{key.to_owned()}</td>
            <td>{name}</td>
            <td>{status}</td>
        </tr>
    }
    .into_any()
}

fn project_table(coverage: Option<&Coverage>, keys: &[Value]) -> AnyView {
    if keys.is_empty() {
        return view! { <p class="muted">"No project in this group."</p> }.into_any();
    }
    view! {
        <table class="table">
            <thead>
                <tr><th>"Key"</th><th>"Project"</th><th>"Status"</th></tr>
            </thead>
            <tbody>
                {keys
                    .iter()
                    .map(|row| project_row(coverage, &key_of(row)))
                    .collect_view()}
            </tbody>
        </table>
    }
    .into_any()
}

#[component]
pub fn CapabilityScopeTab() -> impl IntoView {
    let data = LocalResource::new(load);
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <div class="scope-tab" data-testid="programme-scope">
            {move || match data.get() {
                None => view! { <p class="muted">"Loading the capability scope…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert" data-testid="scope-error">
                        <h2>"That did not load"</h2>
                        <p>{error.message()}</p>
                        <button class="btn" on:click=move |_| retry.run(())>"Try again"</button>
                    </div>
                }.into_any(),
                Some(Ok(data)) => view! { <ScopeBody data=data/> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn ScopeBody(data: ScopeData) -> impl IntoView {
    let scope = data.scope;
    let coverage = data.coverage;
    let measured_at = text_at(&scope, "measured_at");
    let decisions = list(&scope, "decisions")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" · ");

    let ribbon = match &coverage {
        Some(_) => format!("coverage record loaded — measured {measured_at}"),
        None => "no coverage record on this origin — every status reads not measured, never green"
            .to_owned(),
    };
    let ribbon_tone = if coverage.is_some() {
        "notice"
    } else {
        "muted"
    };

    let layers = list(&scope, "layers")
        .iter()
        .map(|layer| {
            let name = text_at(layer, "name");
            let purpose = text_at(layer, "purpose");
            let rows = text_at(layer, "rows");
            let projects = layer
                .get("projects")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let table = project_table(coverage.as_ref(), projects);
            view! {
                <article class="panel" data-testid="scope-layer">
                    <div class="panel-head">
                        <h3>{name}</h3>
                    </div>
                    <div class="panel-body">
                        <p>{purpose}</p>
                        <p class="muted mono">{rows}</p>
                        {table}
                    </div>
                </article>
            }
        })
        .collect_view();

    let surfaces = list(&scope, "surfaces")
        .iter()
        .map(|surface| {
            view! {
                <tr>
                    <td>
                        <strong>{text_at(surface, "name")}</strong>
                        <div class="muted mono">{text_at(surface, "where")}</div>
                    </td>
                    <td>{text_at(surface, "stack")}</td>
                    <td>{text_at(surface, "contract")}</td>
                </tr>
            }
        })
        .collect_view();

    let products = list(&scope, "products")
        .iter()
        .map(|product| {
            view! {
                <tr>
                    <td>
                        <strong>{text_at(product, "name")}</strong>
                        <div class="muted">{text_at(product, "role")}</div>
                    </td>
                    <td>{text_at(product, "scope")}</td>
                    <td>{text_at(product, "note")}</td>
                </tr>
            }
        })
        .collect_view();

    let domains = list(&scope, "domains")
        .iter()
        .map(|domain| {
            let name = text_at(domain, "name");
            let projects = domain
                .get("projects")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let rows = projects
                .iter()
                .map(|row| project_row(coverage.as_ref(), &key_of(row)))
                .collect_view();
            view! {
                <tbody data-testid="scope-domain">
                    <tr><th colspan="3">{name}</th></tr>
                    {rows}
                </tbody>
            }
        })
        .collect_view();

    let loop_rows = list(&scope, "loop")
        .iter()
        .enumerate()
        .map(|(index, step)| {
            view! {
                <tr>
                    <td class="mono">{format!("{}. {}", index + 1, text_at(step, "step"))}</td>
                    <td class="mono">{text_at(step, "records")}</td>
                    <td>{text_at(step, "note")}</td>
                </tr>
            }
        })
        .collect_view();

    let assessments = list(&scope, "assessments")
        .iter()
        .filter_map(|row| row.as_array())
        .map(|fields| {
            let name = fields.first().and_then(Value::as_str).unwrap_or_default();
            let what = fields.get(1).and_then(Value::as_str).unwrap_or_default();
            let href = fields.get(2).and_then(Value::as_str).unwrap_or_default();
            let target = if href.starts_with("https://") || href.starts_with("http://") {
                href.to_owned()
            } else {
                format!("/design/{href}")
            };
            view! {
                <tr>
                    <td><strong>{name.to_owned()}</strong></td>
                    <td>{what.to_owned()}</td>
                    <td>
                        <a href=target target="_blank" rel="noopener">
                            "open ↗"
                        </a>
                        <div class="muted mono">{href.to_owned()}</div>
                    </td>
                </tr>
            }
        })
        .collect_view();

    let non_goals = list(&scope, "non_goals")
        .iter()
        .filter_map(Value::as_str)
        .map(|line| view! { <li>{line.to_owned()}</li> })
        .collect_view();

    view! {
        <section class="panel" data-testid="scope-panel">
            <div class="panel-head">
                <h2>"Capability scope"</h2>
                <span class="muted mono">{format!("design-scope/v1 · {decisions}")}</span>
            </div>
            <div class="panel-body">
                <p class="muted">
                    "The programme envelope: one multi-agent framework carrying an outcome from
                    strategy to completed work package, and the product applications it serves
                    (SPEC_V2 §0). Every status is the measured coverage record, never this
                    page's prose."
                </p>
                <p class=ribbon_tone data-testid="scope-coverage-ribbon">{ribbon}</p>

                <h3>"The outcome chain"</h3>
                <div data-testid="scope-layers">{layers}</div>

                <h3>"Interaction surfaces"</h3>
                <table class="table" data-testid="scope-surfaces">
                    <thead>
                        <tr><th>"Surface"</th><th>"What it is"</th><th>"Contract"</th></tr>
                    </thead>
                    <tbody>{surfaces}</tbody>
                </table>
                <p class="muted">
                    "A conversation product is an MCP client, not a fourth surface (D83)."
                </p>

                <h3>"Product applications"</h3>
                <table class="table" data-testid="scope-products">
                    <thead>
                        <tr><th>"Application"</th><th>"Conveyor authors"</th><th>"Boundary"</th></tr>
                    </thead>
                    <tbody>{products}</tbody>
                </table>

                <h3>"Capability domains and their projects"</h3>
                <table class="table" data-testid="scope-domains">
                    <thead>
                        <tr><th>"Key"</th><th>"Project"</th><th>"Status"</th></tr>
                    </thead>
                    {domains}
                </table>

                <h3>"The measurement and improvement loop"</h3>
                <table class="table" data-testid="scope-loop">
                    <thead>
                        <tr><th>"Step"</th><th>"Rows"</th><th>"What it means"</th></tr>
                    </thead>
                    <tbody>{loop_rows}</tbody>
                </table>
                <p class="muted">
                    "A configuration change without an instrument is refused (P5, D85–D86)."
                </p>

                <h3>"Architecture and analysis"</h3>
                <table class="table" data-testid="scope-assessments">
                    <thead>
                        <tr><th>"Document"</th><th>"What it answers"</th><th>"Read"</th></tr>
                    </thead>
                    <tbody>{assessments}</tbody>
                </table>

                <h3>"Non-goals"</h3>
                <ul class="steps" data-testid="scope-non-goals">{non_goals}</ul>
            </div>
        </section>
    }
}
