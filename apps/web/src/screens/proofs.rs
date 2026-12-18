//! Proofs — the tenant's proof catalogue, read from `proofs.catalogue` (#3027).
//!
//! The catalogue returns three recorded sections: the tenant's certificates (newest first), the
//! lake-verified extractions, and the named gaps. A named gap is rendered in its own panel and
//! is never presented as a proof; an empty catalogue renders an honest empty state rather than
//! inventing a certificate, and a refused read renders the server's problem verbatim.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Tile};
use crate::state::AppCtx;

#[derive(Clone, Debug, Default)]
struct ProofsData {
    certificates: Vec<Value>,
    gaps: Vec<Value>,
    extractions: usize,
}

fn array_field(value: &Value, key: &str) -> Vec<Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// A field as display text: an empty or absent string is `—`.
fn cert_text(row: &Value, key: &str) -> String {
    match row.get(key).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => value.to_owned(),
        _ => "—".to_owned(),
    }
}

/// The first non-empty string field among `keys`, or `—`.
fn first_text(row: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(value) = row.get(*key).and_then(Value::as_str) {
            if !value.trim().is_empty() {
                return value.to_owned();
            }
        }
    }
    "—".to_owned()
}

/// A gap's reason, falling back to another named detail field and finally its JSON shape so a
/// future gap field is still shown verbatim rather than silently dropped.
fn gap_detail(row: &Value) -> String {
    for key in ["reason", "detail", "message", "summary"] {
        if let Some(value) = row.get(key).and_then(Value::as_str) {
            if !value.trim().is_empty() {
                return value.to_owned();
            }
        }
    }
    row.to_string()
}

async fn load(ctx: AppCtx) -> Result<ProofsData, ApiError> {
    let client = ctx.client();
    let invocation = client
        .invoke(
            "proofs.catalogue",
            json!({ "limit": 200 }),
            InvokeOptions::default(),
        )
        .await?;
    let output = invocation.output;
    Ok(ProofsData {
        certificates: array_field(&output, "certificates"),
        gaps: array_field(&output, "gaps"),
        extractions: output
            .get("extractions")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
    })
}

#[component]
pub fn ProofsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());
    view! {
        <section class="screen" aria-labelledby="proofs-title" data-testid="proofs-screen">
            <header class="screen-head">
                <div>
                    <h1 id="proofs-title">"Proofs"</h1>
                    <p class="muted">
                        "The tenant's proof catalogue from proofs.catalogue — recorded certificates and the named gaps kept separate from proofs."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! { <ProofsBody data=data/> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn ProofsBody(data: ProofsData) -> impl IntoView {
    let certificates = data.certificates;
    let gaps = data.gaps;
    let cert_count = certificates.len();
    let gap_count = gaps.len();
    let extraction_count = data.extractions;
    view! {
        <div class="tiles" data-testid="proofs-summary">
            <Tile
                label="Certificates".to_owned()
                value=cert_count.to_string()
                detail="Recorded proof certificates".to_owned()
            />
            <Tile
                label="Named gaps".to_owned()
                value=gap_count.to_string()
                detail="Not proofs — no certificate yet".to_owned()
            />
            <Tile
                label="Lake-verified extractions".to_owned()
                value=extraction_count.to_string()
                detail="From the installed extraction index".to_owned()
            />
        </div>
        <section class="panel" data-testid="proofs-certificates">
            <div class="ph"><span>"Proof certificates"</span></div>
            {if certificates.is_empty() {
                view! {
                    <Empty message="No proof certificates are recorded in this tenant.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Theorem"</th>
                                    <th>"Verdict"</th>
                                    <th>"Link grade"</th>
                                    <th>"Trust"</th>
                                    <th>"Subject"</th>
                                    <th>"Specification"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {certificates
                                    .into_iter()
                                    .map(|row| {
                                        let theorem = cert_text(&row, "theorem");
                                        let verdict = cert_text(&row, "verdict");
                                        let tone = if verdict == "proven" { "ok" } else { "wait" };
                                        let link_grade = cert_text(&row, "link_grade");
                                        let trust = cert_text(&row, "trust");
                                        let subject_type = cert_text(&row, "subject_type");
                                        let subject_id = cert_text(&row, "subject_id");
                                        let spec_name = cert_text(&row, "spec_name");
                                        let spec_sha = cert_text(&row, "spec_sha256");
                                        let created = cert_text(&row, "created_at");
                                        view! {
                                            <tr
                                                data-testid="proofs-certificate"
                                                data-theorem=theorem.clone()
                                                data-link-grade=link_grade.clone()
                                            >
                                                <td><strong class="mono">{theorem.clone()}</strong></td>
                                                <td>
                                                    <span class=format!("pill {tone}")>{verdict}</span>
                                                </td>
                                                <td><span class="mono">{link_grade.clone()}</span></td>
                                                <td>{trust}</td>
                                                <td>
                                                    {subject_type}
                                                    <small class="muted mono">
                                                        {format!(" · {subject_id}")}
                                                    </small>
                                                </td>
                                                <td>
                                                    {spec_name}
                                                    <small class="muted mono">
                                                        {format!(" · {spec_sha}")}
                                                    </small>
                                                </td>
                                                <td><small class="mono">{created}</small></td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="proofs-gaps">
            <div class="ph"><span>"Named gaps"</span></div>
            {if gaps.is_empty() {
                view! { <Empty message="No named gaps are published.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Classification"</th>
                                    <th>"Subject"</th>
                                    <th>"Reason"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {gaps
                                    .into_iter()
                                    .map(|row| {
                                        let classification = first_text(
                                            &row,
                                            &["classification", "kind", "status"],
                                        );
                                        let subject = first_text(
                                            &row,
                                            &["subject", "id", "subject_id", "verify", "unit"],
                                        );
                                        let detail = gap_detail(&row);
                                        view! {
                                            <tr
                                                data-testid="proofs-gap"
                                                data-classification=classification.clone()
                                            >
                                                <td>
                                                    <span class="pill wait">{classification.clone()}</span>
                                                </td>
                                                <td><span class="mono">{subject}</span></td>
                                                <td><small>{detail}</small></td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
            <p class="muted" data-testid="proofs-gaps-note">
                "A named gap is never rendered as a proof: it lists what has no certificate yet."
            </p>
        </section>
    }
}
