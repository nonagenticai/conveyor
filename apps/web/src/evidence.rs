//! Typed gate evidence — one picker for every destructive flow (#572, #526).
//!
//! A destructive gate refuses to open without typed evidence (SPEC_V2 §5.4, conveyor#526).
//! This module is the console's single answer to that requirement: an operator picks a
//! qualifying record of any of the three kinds the server resolves — a governed asset, a
//! baseline or a Lean proof — or records an explicit, audited waiver reason. No browser prompt
//! exists anywhere on the path, and no request is retried automatically.
//!
//! The kind list is the server's (`crates/actions/src/pm/mod.rs::EVIDENCE_KINDS`):
//! `governed_asset | baseline | lean_proof`. Discovery per kind uses an existing read:
//! - governed asset: `search.query` (approved filter) or `governed_assets.list` when the text
//!   query is empty;
//! - baseline: `baselines.list` (a project's approved baselines) — no tenant-wide read exists;
//! - Lean proof: `proofs.catalogue` (proven certificates).
//!
//! Every kind also accepts a direct row id, for a caller who already holds the reference.
//!
//! [`EvidenceDialog`] wraps the same picker in the console's modal sheet; [`EvidencePanel`]
//! is the bare picker for a screen that places it inline (Operations' flag flip).
//! [`GateEvidence`] has no public constructor: a destructive call site receives it from the
//! picker, so a screen cannot omit the evidence argument by accident.

use leptos::prelude::*;
use serde_json::Value;

use crate::api::InvokeOptions;
use crate::components::error_text;
use crate::screens::v2_data::read_all_rows;
use crate::state::AppCtx;

/// The three typed evidence kinds the server resolves on `approvals.request`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceKind {
    /// An approved governed asset (`governed_assets.*`).
    GovernedAsset,
    /// An approved project baseline (`baselines.*`).
    Baseline,
    /// A proven Lean certificate (`proofs.*`).
    LeanProof,
}

impl EvidenceKind {
    /// Every kind the picker offers, in the server's order.
    pub const ALL: [Self; 3] = [Self::GovernedAsset, Self::Baseline, Self::LeanProof];

    /// The wire spelling the server accepts in `evidence[].kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GovernedAsset => "governed_asset",
            Self::Baseline => "baseline",
            Self::LeanProof => "lean_proof",
        }
    }

    /// The human label for the kind selector.
    pub fn label(self) -> &'static str {
        match self {
            Self::GovernedAsset => "Governed asset (approved)",
            Self::Baseline => "Baseline (approved)",
            Self::LeanProof => "Lean proof (proven)",
        }
    }

    /// Parse a selector value back to its kind.
    pub fn parse(raw: &str) -> Self {
        match raw {
            "baseline" => Self::Baseline,
            "lean_proof" => Self::LeanProof,
            _ => Self::GovernedAsset,
        }
    }

    /// The short label used beside an attached reference.
    pub fn short_label(self) -> &'static str {
        match self {
            Self::GovernedAsset => "governed asset",
            Self::Baseline => "baseline",
            Self::LeanProof => "Lean proof",
        }
    }

    /// The accessible name of the discovery input for this kind.
    pub fn search_label(self) -> &'static str {
        match self {
            Self::GovernedAsset => "Evidence search",
            Self::Baseline => "Baseline project id",
            Self::LeanProof => "Lean proof search",
        }
    }

    /// The discovery input's placeholder.
    pub fn search_placeholder(self) -> &'static str {
        match self {
            Self::GovernedAsset => "e.g. retention policy",
            Self::Baseline => "the project id whose baselines are read",
            Self::LeanProof => "theorem, spec or id",
        }
    }

    /// The discovery button's label for this kind.
    pub fn find_label(self) -> &'static str {
        match self {
            Self::GovernedAsset => "Find approved assets",
            Self::Baseline => "Find approved baselines",
            Self::LeanProof => "Find proven certificates",
        }
    }

    /// The field the discovery input carries: free text for assets, a project id for baselines,
    /// a filter for proofs.
    pub fn search_hint(self) -> &'static str {
        match self {
            Self::GovernedAsset => {
                "Searches approved governed assets; an empty query lists the first approved assets."
            }
            Self::Baseline => {
                "Lists one project's baselines and offers the approved rows; a direct id below also works."
            }
            Self::LeanProof => {
                "Lists proven Lean certificates from proofs.catalogue; a direct id below also works."
            }
        }
    }
}

/// One typed evidence reference the console attaches to a gate (`approvals.request.evidence`).
///
/// The server resolves it before the gate opens (`pm::resolve_evidence`) and stores what it
/// resolved on `meta.evidence`. `kind` is `governed_asset | baseline | lean_proof`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EvidenceRef {
    /// `governed_asset | baseline | lean_proof`.
    pub kind: String,
    /// The row in that kind's table.
    pub id: String,
}

impl EvidenceRef {
    /// A reference of `kind` to row `id`.
    pub fn new(kind: EvidenceKind, id: impl Into<String>) -> Self {
        Self {
            kind: kind.as_str().to_owned(),
            id: id.into(),
        }
    }

    /// The kind's display label, falling back to the raw kind for a value this client predates.
    pub fn kind_label(&self) -> String {
        match self.kind.as_str() {
            "governed_asset" => "governed asset".to_owned(),
            "baseline" => "baseline".to_owned(),
            "lean_proof" => "Lean proof".to_owned(),
            other => other.to_owned(),
        }
    }
}

/// What a destructive call site sends with its gate: the attached references and, only when no
/// evidence is attached, an explicit non-empty waiver reason.
///
/// There is no `Default` and no public constructor: every call site obtains the value from
/// [`EvidencePicker::gate_evidence`] (directly or through [`EvidenceDialog`]), which makes
/// "forgot to wire the evidence" a compile error at `approvals::run_destructive`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateEvidence {
    references: Vec<EvidenceRef>,
    waiver_reason: Option<String>,
}

impl GateEvidence {
    /// The typed references to send in `approvals.request.evidence`.
    pub fn refs(&self) -> &[EvidenceRef] {
        &self.references
    }

    /// The explicit waiver reason, when the operator chose the audited waiver and attached no
    /// typed evidence. A blank reason is never a waiver.
    pub fn waiver_reason(&self) -> Option<&str> {
        self.waiver_reason.as_deref()
    }
}

/// The picker's reactive state. Copy, so every closure can hold it.
#[derive(Clone, Copy)]
pub struct EvidencePicker {
    kind: RwSignal<EvidenceKind>,
    query: RwSignal<String>,
    hits: RwSignal<Vec<Value>>,
    attached: RwSignal<Vec<(EvidenceRef, String)>>,
    direct_id: RwSignal<String>,
    waiver: RwSignal<bool>,
    waiver_reason: RwSignal<String>,
    status: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
}

impl Default for EvidencePicker {
    fn default() -> Self {
        Self::new()
    }
}

impl EvidencePicker {
    /// A fresh picker: governed-asset kind selected, nothing attached, no waiver.
    pub fn new() -> Self {
        Self {
            kind: RwSignal::new(EvidenceKind::GovernedAsset),
            query: RwSignal::new(String::new()),
            hits: RwSignal::new(Vec::new()),
            attached: RwSignal::new(Vec::new()),
            direct_id: RwSignal::new(String::new()),
            waiver: RwSignal::new(false),
            waiver_reason: RwSignal::new(String::new()),
            status: RwSignal::new(None),
            busy: RwSignal::new(false),
        }
    }

    /// The explicit gate evidence for a destructive request.
    ///
    /// Attached typed evidence wins over the waiver: the server ignores a reason supplied
    /// alongside real evidence, and only an evidence-less gate can carry a waiver. A waiver
    /// with a blank reason is not sent (the server refuses it, and the picker says so).
    pub fn gate_evidence(&self) -> GateEvidence {
        let references = self
            .attached
            .get_untracked()
            .into_iter()
            .map(|(reference, _)| reference)
            .collect::<Vec<_>>();
        let waiver_reason = if references.is_empty() && self.waiver.get_untracked() {
            let reason = self.waiver_reason.get_untracked().trim().to_owned();
            (!reason.is_empty()).then_some(reason)
        } else {
            None
        };
        GateEvidence {
            references,
            waiver_reason,
        }
    }
}

fn short(value: &str) -> String {
    value.chars().take(8).collect()
}

/// The rows an array-or-page action output carries.
fn items_of(output: &Value, field: &str) -> Vec<Value> {
    output
        .get(field)
        .and_then(Value::as_array)
        .or_else(|| output.get("items").and_then(Value::as_array))
        .or_else(|| output.as_array())
        .cloned()
        .unwrap_or_default()
}

fn str_of(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The one-line description of a discovery hit for the current kind.
fn hit_summary(kind: EvidenceKind, row: &Value) -> String {
    let id = str_of(row, "id");
    match kind {
        EvidenceKind::GovernedAsset => {
            let title = row
                .get("title")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or("(untitled)");
            let key = row.get("key").and_then(Value::as_str).unwrap_or_default();
            if key.is_empty() {
                format!("{title} — {}", short(&id))
            } else {
                format!("{title} ({key}) — {}", short(&id))
            }
        }
        EvidenceKind::Baseline => {
            let kind = row
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("baseline");
            let project = str_of(row, "project_id");
            let approver = str_of(row, "approved_by");
            format!(
                "{kind} baseline · project {} · approved by {}",
                short(&project),
                if approver.is_empty() {
                    "—".to_owned()
                } else {
                    short(&approver)
                }
            )
        }
        EvidenceKind::LeanProof => {
            let theorem = row
                .get("theorem")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or("(unnamed theorem)");
            let spec = row
                .get("spec_name")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or("(unnamed spec)");
            let verdict = row
                .get("verdict")
                .and_then(Value::as_str)
                .unwrap_or("proven");
            format!("{theorem} · {spec} · {verdict} — {}", short(&id))
        }
    }
}

/// Discover qualifying rows for one evidence kind. Returns `(hits, status sentence)`.
async fn find_hits(
    ctx: AppCtx,
    kind: EvidenceKind,
    query: &str,
) -> Result<(Vec<Value>, String), String> {
    match kind {
        EvidenceKind::GovernedAsset => {
            if !query.is_empty() && ctx.has_action("search.query") {
                let invocation = ctx
                    .invoke(
                        "search.query",
                        serde_json::json!({
                            "q": query,
                            "types": ["governed_asset"],
                            "status": "approved",
                            "limit": 10,
                        }),
                        InvokeOptions::default(),
                    )
                    .await
                    .map_err(|error| format!("search.query refused: {}", error_text(&error)))?;
                let hits = items_of(&invocation.output, "items");
                let message = if hits.is_empty() {
                    "No approved governed asset matches that word.".to_owned()
                } else {
                    format!("{} approved asset(s) found.", hits.len())
                };
                Ok((hits, message))
            } else if ctx.has_action("governed_assets.list") {
                let client = ctx.client();
                let rows = read_all_rows(
                    &client,
                    "governed_assets.list",
                    serde_json::json!({ "status": "approved", "limit": 50 }),
                )
                .await
                .map_err(|error| format!("governed_assets.list refused: {}", error_text(&error)))?;
                let needle = query.to_lowercase();
                let hits = rows
                    .into_iter()
                    .filter(|row| {
                        if needle.is_empty() {
                            return true;
                        }
                        let haystack = format!(
                            "{} {} {}",
                            str_of(row, "title"),
                            str_of(row, "key"),
                            str_of(row, "id")
                        )
                        .to_lowercase();
                        haystack.contains(&needle)
                    })
                    .collect::<Vec<_>>();
                let message = if hits.is_empty() {
                    if query.is_empty() {
                        "No approved governed asset is recorded in this tenant.".to_owned()
                    } else {
                        "No approved governed asset matches that word.".to_owned()
                    }
                } else {
                    format!("{} approved asset(s) listed.", hits.len())
                };
                Ok((hits, message))
            } else {
                Err(
                    "Neither search.query nor governed_assets.list is in this role's manifest; \
                     attach a governed asset by id instead."
                        .to_owned(),
                )
            }
        }
        EvidenceKind::Baseline => {
            if query.is_empty() {
                return Err("A baseline list needs the owning project id.".to_owned());
            }
            if !ctx.has_action("baselines.list") {
                return Err(
                    "baselines.list is not in this role's manifest; attach a baseline by id \
                     instead."
                        .to_owned(),
                );
            }
            let invocation = ctx
                .invoke(
                    "baselines.list",
                    serde_json::json!({ "project_id": query }),
                    InvokeOptions::default(),
                )
                .await
                .map_err(|error| format!("baselines.list refused: {}", error_text(&error)))?;
            let hits = items_of(&invocation.output, "items")
                .into_iter()
                .filter(|row| {
                    row.get("approved_by")
                        .and_then(Value::as_str)
                        .is_some_and(|value| !value.is_empty())
                })
                .collect::<Vec<_>>();
            let message = if hits.is_empty() {
                "No approved baseline exists on that project.".to_owned()
            } else {
                format!("{} approved baseline(s) found.", hits.len())
            };
            Ok((hits, message))
        }
        EvidenceKind::LeanProof => {
            if !ctx.has_action("proofs.catalogue") {
                return Err(
                    "proofs.catalogue is not in this role's manifest; attach a Lean proof by id \
                     instead."
                        .to_owned(),
                );
            }
            let invocation = ctx
                .invoke(
                    "proofs.catalogue",
                    serde_json::json!({ "limit": 100 }),
                    InvokeOptions::default(),
                )
                .await
                .map_err(|error| format!("proofs.catalogue refused: {}", error_text(&error)))?;
            let needle = query.to_lowercase();
            let hits = items_of(&invocation.output, "certificates")
                .into_iter()
                .filter(|row| str_of(row, "verdict") == "proven")
                .filter(|row| {
                    if needle.is_empty() {
                        return true;
                    }
                    let haystack = format!(
                        "{} {} {}",
                        str_of(row, "theorem"),
                        str_of(row, "spec_name"),
                        str_of(row, "id")
                    )
                    .to_lowercase();
                    haystack.contains(&needle)
                })
                .collect::<Vec<_>>();
            let message = if hits.is_empty() {
                if query.is_empty() {
                    "No proven Lean certificate is recorded in this tenant.".to_owned()
                } else {
                    "No proven Lean certificate matches that filter.".to_owned()
                }
            } else {
                format!("{} proven certificate(s) found.", hits.len())
            };
            Ok((hits, message))
        }
    }
}

/// The bare typed-evidence picker: kind selector, discovery or direct id, attached list and the
/// explicit audited waiver control.
#[component]
pub fn EvidencePanel(ctx: AppCtx, picker: EvidencePicker) -> impl IntoView {
    let find = move |_event: web_sys::MouseEvent| {
        if picker.busy.get_untracked() {
            return;
        }
        let kind = picker.kind.get_untracked();
        let query = picker.query.get_untracked().trim().to_owned();
        picker.busy.set(true);
        picker
            .status
            .set(Some(format!("Finding {} evidence…", kind.short_label())));
        leptos::task::spawn_local(async move {
            match find_hits(ctx, kind, &query).await {
                Ok((hits, message)) => {
                    picker.hits.set(hits);
                    picker.status.set(Some(message));
                }
                Err(message) => {
                    picker.hits.set(Vec::new());
                    picker.status.set(Some(message));
                }
            }
            picker.busy.set(false);
        });
    };
    let attach_direct = move |_event: web_sys::MouseEvent| {
        let id = picker.direct_id.get_untracked().trim().to_owned();
        if id.is_empty() {
            picker.status.set(Some(
                "Type the evidence row's id before attaching.".to_owned(),
            ));
            return;
        }
        let kind = picker.kind.get_untracked();
        let reference = EvidenceRef::new(kind, id.clone());
        let label = format!("{} by id", kind.short_label());
        picker.attached.update(move |items| {
            if !items.iter().any(|(existing, _)| existing == &reference) {
                items.push((reference, label));
            }
        });
        picker.direct_id.set(String::new());
        picker.status.set(Some(format!(
            "Attached {} {}.",
            kind.short_label(),
            short(&id)
        )));
    };
    let kind_changed = move |event: web_sys::Event| {
        let kind = EvidenceKind::parse(&event_target_value(&event));
        picker.kind.set(kind);
        picker.hits.set(Vec::new());
        picker.status.set(None);
    };

    view! {
        <div class="evidence-picker" data-testid="evidence-picker">
            <div class="grid-2">
                <label class="field">
                    <span>"Evidence kind"</span>
                    <select
                        class="inp"
                        aria-label="Evidence kind"
                        data-testid="evidence-kind"
                        on:change=kind_changed
                    >
                        {EvidenceKind::ALL.into_iter().map(|kind| view! {
                            <option
                                value=kind.as_str()
                                selected=move || picker.kind.get() == kind
                            >
                                {kind.label()}
                            </option>
                        }).collect_view()}
                    </select>
                </label>
                <div class="field">
                    <span class="muted">{move || picker.kind.get().search_hint()}</span>
                </div>
            </div>
            <div class="grid-2">
                <label class="field">
                    <span>{move || match picker.kind.get() {
                        EvidenceKind::GovernedAsset => "Search approved assets",
                        EvidenceKind::Baseline => "Project id",
                        EvidenceKind::LeanProof => "Filter proven certificates",
                    }}</span>
                    <input
                        class="inp"
                        aria-label=move || picker.kind.get().search_label()
                        placeholder=move || picker.kind.get().search_placeholder()
                        prop:value=move || picker.query.get()
                        on:input=move |event| picker.query.set(event_target_value(&event))
                    />
                </label>
                <div class="field">
                    <span>" "</span>
                    <button
                        class="btn"
                        type="button"
                        data-testid="evidence-find"
                        disabled=move || picker.busy.get()
                        on:click=find
                    >
                        {move || picker.kind.get().find_label()}
                    </button>
                </div>
            </div>
            <ul class="steps" data-testid="evidence-hits">
                {move || {
                    let kind = picker.kind.get();
                    let hits = picker.hits.get();
                    if hits.is_empty() {
                        return vec![view! {
                            <li class="muted">"No search results yet."</li>
                        }.into_any()].into_iter().collect_view();
                    }
                    hits.into_iter().map(|hit| {
                        let id = str_of(&hit, "id");
                        let summary = hit_summary(kind, &hit);
                        let reference = EvidenceRef::new(kind, id.clone());
                        let label = summary.clone();
                        view! {
                            <li data-testid="evidence-hit" data-kind=kind.as_str() data-id=id.clone()>
                                <button
                                    class="btn small"
                                    type="button"
                                    data-testid="evidence-attach"
                                    on:click=move |_| {
                                        let reference = reference.clone();
                                        let label = label.clone();
                                        picker.attached.update(move |items| {
                                            if !items.iter().any(|(existing, _)| existing == &reference) {
                                                items.push((reference, label));
                                            }
                                        });
                                    }
                                >
                                    "Attach"
                                </button>
                                <span class="muted">{format!(" {summary}")}</span>
                            </li>
                        }.into_any()
                    }).collect_view()
                }}
            </ul>
            <div class="formrow">
                <label class="field" style="flex:1 1 220px">
                    <span>"Or attach a row id directly"</span>
                    <input
                        class="inp"
                        aria-label="Evidence id"
                        data-testid="evidence-direct-id"
                        placeholder="00000000-0000-0000-0000-000000000000"
                        prop:value=move || picker.direct_id.get()
                        on:input=move |event| picker.direct_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn small"
                    type="button"
                    data-testid="evidence-attach-id"
                    on:click=attach_direct
                >
                    "Attach by id"
                </button>
            </div>
            <p class="muted" data-testid="evidence-status" role="status">
                {move || picker.status.get().unwrap_or_default()}
            </p>
            <ul class="steps" data-testid="evidence-attached">
                {move || {
                    let items = picker.attached.get();
                    if items.is_empty() {
                        return vec![view! {
                            <li class="muted">"No evidence attached yet."</li>
                        }.into_any()].into_iter().collect_view();
                    }
                    items.into_iter().map(|(reference, label)| {
                        let remove = reference.clone();
                        let text = format!(
                            "{} — {label} ({})",
                            reference.kind_label(),
                            reference.id
                        );
                        let kind_attr = reference.kind.clone();
                        let id_attr = reference.id.clone();
                        view! {
                            <li data-testid="evidence-attached-item" data-kind=kind_attr data-id=id_attr>
                                <button
                                    class="btn small"
                                    type="button"
                                    data-testid="evidence-remove"
                                    on:click=move |_| {
                                        let remove = remove.clone();
                                        picker.attached.update(move |items| {
                                            items.retain(|(existing, _)| existing != &remove);
                                        });
                                    }
                                >
                                    "Remove"
                                </button>
                                <span class="muted">{format!(" {text}")}</span>
                            </li>
                        }.into_any()
                    }).collect_view()
                }}
            </ul>
            <div class="field" data-testid="evidence-waiver-panel">
                <label class="filter">
                    <input
                        type="checkbox"
                        aria-label="Waive the evidence requirement"
                        data-testid="evidence-waiver"
                        prop:checked=move || picker.waiver.get()
                        on:change=move |event| picker.waiver.set(event_target_checked(&event))
                    />
                    <span>"Waive the evidence requirement (audited, explicit reason required)"</span>
                </label>
                {move || picker.waiver.get().then(|| view! {
                    <>
                        <label class="field">
                            <span>"Waiver reason (required)"</span>
                            <textarea
                                class="inp"
                                aria-label="Waiver reason"
                                data-testid="evidence-waiver-reason"
                                rows="2"
                                placeholder="Why does this destructive gate carry no typed evidence?"
                                prop:value=move || picker.waiver_reason.get()
                                on:input=move |event| picker.waiver_reason.set(event_target_value(&event))
                            ></textarea>
                        </label>
                        <p class="muted">
                            "A non-empty reason is stored on the approval as meta.evidence_waiver for the audit. A blank reason is not a waiver."
                        </p>
                        {move || picker.waiver_reason.get().trim().is_empty().then(|| view! {
                            <p class="problem" role="alert" data-testid="evidence-waiver-missing">
                                "A waiver reason is required; a blank reason is not accepted."
                            </p>
                        })}
                    </>
                })}
            </div>
        </div>
    }
}

/// The destructive-confirmation dialog: the reusable picker in the console's modal sheet.
///
/// The parent mounts it only while a destructive control is armed and unmounts it on confirm or
/// cancel; `on_confirm` receives the typed [`GateEvidence`] and passes it to
/// `approvals::run_destructive`.
#[component]
pub fn EvidenceDialog(
    title: String,
    action: String,
    on_confirm: Callback<GateEvidence>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let picker = EvidencePicker::new();
    let dialog_title = title.clone();
    let action_line = action.clone();
    let confirm_label = format!("Confirm {action}");
    view! {
        <div
            class="palette-backdrop"
            data-testid="evidence-dialog-backdrop"
            on:click=move |event| {
                event.stop_propagation();
                on_cancel.run(());
            }
        >
            <div
                class="palette sheet-modal"
                role="dialog"
                aria-modal="true"
                aria-label=dialog_title
                data-testid="evidence-dialog"
                on:click=move |event| event.stop_propagation()
            >
                <h3>{title}</h3>
                <p class="muted">
                    {format!(
                        "{action_line} is destructive and gated. Attach typed evidence the gate protects, or record an explicit audited waiver reason."
                    )}
                </p>
                <EvidencePanel ctx=ctx picker=picker/>
                <div class="formrow" style="margin-top:12px">
                    <button
                        class="btn"
                        type="button"
                        data-testid="evidence-cancel"
                        on:click=move |_| on_cancel.run(())
                    >
                        "Cancel"
                    </button>
                    <button
                        class="btn primary"
                        type="button"
                        data-testid="evidence-confirm"
                        on:click=move |_| on_confirm.run(picker.gate_evidence())
                    >
                        {confirm_label}
                    </button>
                </div>
            </div>
        </div>
    }
}

/// One item of a gate's evidence, as the person who approves reads it.
///
/// A scenario's item says how the evidence was obtained, so a statement never reads like a run. A CI
/// result also names whose CI it was, the commit and its time, and what nobody checked.
pub fn approver_text(item: &Value) -> String {
    let text = |value: &Value, field: &str| {
        value
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| "unknown".to_owned())
    };
    let Some(scenario) = item.get("scenario").and_then(Value::as_str) else {
        let named = |field: &str, missing: &str| {
            item.get(field)
                .and_then(Value::as_str)
                .unwrap_or(missing)
                .to_owned()
        };
        return format!("{} {}", named("kind", "evidence"), named("id", "—"));
    };
    let basis = item
        .get("basis")
        .and_then(Value::as_str)
        .unwrap_or("not recorded whether it was run");
    let mut out = format!("{scenario}: {basis}");
    let results = item.get("ci_results").and_then(Value::as_array);
    for result in results.into_iter().flatten() {
        out.push_str(&format!(
            " ({test} in {repository}, commit {commit}, {started}; review {review}, signed by {signed})",
            test = text(result, "test"),
            repository = text(result, "github_repository"),
            commit = text(result, "commit"),
            started = text(result, "ci_run_started_at"),
            review = text(result, "review"),
            signed = text(result, "reviewed_by_unchecked"),
        ));
        if let Some(failure) = result.get("failed_on_newer_commit") {
            out.push_str(&format!(
                " — THE SAME TEST FAILED on the newer commit {}",
                text(failure, "commit")
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::approver_text;
    use serde_json::json;

    #[test]
    fn the_approver_reads_how_the_evidence_was_obtained() {
        let stated =
            json!({"scenario": "one", "step_id": "s", "basis": "stated by an agent, not run"});
        assert_eq!(approver_text(&stated), "one: stated by an agent, not run");
        // A gate that was opened before the basis was stored.
        let old = json!({"scenario": "one", "step_id": "s"});
        assert_eq!(approver_text(&old), "one: not recorded whether it was run");
        let typed = json!({"kind": "governed_asset", "id": "an-asset"});
        assert_eq!(approver_text(&typed), "governed_asset an-asset");

        let mut ci = json!({
            "scenario": "one", "step_id": "s", "basis": "run by CI on the default branch",
            "ci_results": [{
                "test": "a.rs::b", "github_repository": "acme/widgets", "commit": "c0ffee",
                "ci_run_started_at": "2026-12-31T10:00:00Z", "review": "not checked",
                "reviewed_by_unchecked": "somebody",
            }],
        });
        let text = approver_text(&ci);
        for shown in [
            "acme/widgets",
            "c0ffee",
            "not checked",
            "somebody",
            "a.rs::b",
        ] {
            assert!(text.contains(shown), "{text}");
        }
        assert!(!text.contains("FAILED"), "{text}");
        ci["ci_results"][0]["failed_on_newer_commit"] = json!({"commit": "badc0de"});
        let text = approver_text(&ci);
        assert!(
            text.contains("FAILED on the newer commit badc0de"),
            "{text}"
        );
    }
}
