//! Data governance — the metadata catalogue, governance coverage, lineage explorer and master
//! data (SPEC_V2 §0.3, §10.5; C2-D5, #2796).
//!
//! Every row comes from a served `data.*` registry action through the one action client
//! (`data.catalog_list|get`, `data.glossary_list`, `data.lineage_query`, `data.master_list`,
//! `data.crosswalk_get` and the served governance list reads guarded by `has_action`). The
//! destination adds no private endpoint and renders no fixture: an absent action names itself,
//! a failed read is the error panel, and a refusal is the server's sentence, verbatim.
//!
//! The C2 dependency units (#2781 catalogue, #2782 governance, #2783 lineage, #2784 master) are
//! served by the registry; while an action is absent from this role's manifest the view says so
//! rather than drawing a placeholder row.

use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, Tile, fmt_int};
use crate::screens::v2_data::{rows, text};
use crate::state::AppCtx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Catalogue,
    Governance,
    Lineage,
    MasterData,
}

const TABS: [(Tab, &str); 4] = [
    (Tab::Catalogue, "Catalogue"),
    (Tab::Governance, "Governance"),
    (Tab::Lineage, "Lineage"),
    (Tab::MasterData, "Master data"),
];

const LINEAGE_SUBJECT_TYPES: [&str; 7] = [
    "document",
    "output_page",
    "record_page",
    "card",
    "run",
    "strata_pack",
    "gaps",
];

const LINEAGE_DIRECTIONS: [&str; 3] = ["both", "ancestors", "descendants"];

const GOVERNANCE_SECTIONS: [(&str, &str, &str, &str); 5] = [
    (
        "Ownership",
        "data.ownership_list",
        "data-governance-ownership",
        "data.ownership_list is not in this role's manifest; the ownership rows appear when the governance unit (#2782) lands.",
    ),
    (
        "Classification",
        "data.classification_list",
        "data-governance-classification",
        "data.classification_list is not in this role's manifest; the classification rows appear when the governance unit (#2782) lands.",
    ),
    (
        "Retention",
        "data.retention_list",
        "data-governance-retention",
        "data.retention_list is not in this role's manifest; the retention rows appear when the governance unit (#2782) lands.",
    ),
    (
        "Quality rules & measures",
        "data.quality_rule_list",
        "data-governance-quality-rules",
        "data.quality_rule_list is not in this role's manifest; the quality rules and read-time measures (data.quality_rule_measure) appear when the governance unit (#2782) lands.",
    ),
    (
        "Incidents",
        "data.incident_list",
        "data-governance-incidents",
        "data.incident_list is not in this role's manifest; the data incidents appear when the governance unit (#2782) lands.",
    ),
];

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

fn select_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}

/// The engine's typed refusal, with the status it answered and its own sentence unchanged.
fn refusal_text(error: &ApiError) -> String {
    match error {
        ApiError::Unauthenticated => "401: not signed in".to_owned(),
        ApiError::Forbidden(detail) => format!("403: {detail}"),
        ApiError::NotFound(detail) => format!("404: {detail}"),
        ApiError::Conflict(detail) => format!("409: {detail}"),
        ApiError::Precondition { detail, .. } => format!("412: {detail}"),
        ApiError::Invalid { detail, errors } if !errors.is_empty() => {
            let fields: Vec<String> = errors
                .iter()
                .map(|error| format!("{}: {} [{}]", error.field, error.detail, error.code))
                .collect();
            format!("422: {detail} · {}", fields.join(" · "))
        }
        ApiError::Invalid { detail, .. } => format!("422: {detail}"),
        ApiError::Server {
            status,
            detail,
            request_id,
        } => match request_id {
            Some(id) => format!("{status}: {detail} · request {id}"),
            None => format!("{status}: {detail}"),
        },
        ApiError::Schema { .. } => error.to_string(),
        ApiError::Network(detail) => detail.clone(),
    }
}

/// The rows of a named list field, falling back to the shared `{items}`/bare-array readers.
fn named_rows(value: &Value, key: &str) -> Vec<Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| rows(value))
}

/// A list action's rows: `{items: [...]}` or a bare array, with a named-key fallback for the
/// planned governance reads whose response shape is settled by their own unit.
fn list_rows(value: &Value) -> Vec<Value> {
    let direct = rows(value);
    if !direct.is_empty() {
        return direct;
    }
    if let Some(object) = value.as_object() {
        for (key, field) in object {
            if key == "schema_version" || key == "next_cursor" {
                continue;
            }
            if let Some(array) = field.as_array() {
                return array.clone();
            }
        }
    }
    Vec::new()
}

fn string_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn catalog_tables(value: &Value) -> Vec<Value> {
    named_rows(value, "tables")
}

fn is_present(row: &Value, key: &str) -> bool {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .is_some_and(|value| !value.is_empty() && value != "—")
}

fn cell_text(value: &Value) -> String {
    match value {
        Value::Null => "—".to_owned(),
        Value::String(text) => text.clone(),
        Value::Bool(flag) => {
            if *flag {
                "yes".to_owned()
            } else {
                "no".to_owned()
            }
        }
        Value::Number(number) => number.to_string(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn column_keys(rows: &[Value]) -> Vec<String> {
    let mut keys = Vec::new();
    for row in rows.iter().take(20) {
        if let Some(object) = row.as_object() {
            for key in object.keys() {
                if !keys.contains(key) {
                    keys.push(key.clone());
                }
            }
        }
    }
    keys
}

fn generic_table(rows: Vec<Value>, testid: String) -> AnyView {
    let columns = column_keys(&rows);
    view! {
        <div class="tablewrap">
            <table class="table" data-testid=testid>
                <thead>
                    <tr>{columns.iter().map(|column| view! { <th>{column.clone()}</th> }).collect_view()}</tr>
                </thead>
                <tbody>
                    {rows.iter().map(|row| {
                        let cells = columns.iter().map(|column| {
                            let value = row.get(column).cloned().unwrap_or(Value::Null);
                            view! { <td>{cell_text(&value)}</td> }
                        }).collect_view();
                        view! { <tr>{cells}</tr> }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

fn node_label(node: &Value) -> String {
    let node_type = text(node, "node_type");
    let id = text(node, "id");
    match node.get("label").and_then(Value::as_str) {
        Some(label) if !label.is_empty() => format!("{label} ({node_type}:{id})"),
        _ => format!("{node_type}:{id}"),
    }
}

fn evidence_label(evidence: &Value) -> String {
    let location = format!(
        "{}.{} = {}",
        text(evidence, "table"),
        text(evidence, "column"),
        text(evidence, "value")
    );
    match evidence.get("sha256").and_then(Value::as_str) {
        Some(sha) if !sha.is_empty() => format!("{location} · sha256 {sha}"),
        _ => location,
    }
}

fn edge_table(edges: &[Value], testid: &'static str, empty_message: &'static str) -> AnyView {
    if edges.is_empty() {
        return view! { <Empty message=empty_message.to_owned()/> }.into_any();
    }
    view! {
        <div class="tablewrap">
            <table class="table" data-testid=testid>
                <thead>
                    <tr><th>"From"</th><th>"To"</th><th>"Relation"</th><th>"Evidence"</th></tr>
                </thead>
                <tbody>
                    {edges.iter().map(|edge| {
                        let from = edge.get("from").cloned().unwrap_or(Value::Null);
                        let to = edge.get("to").cloned().unwrap_or(Value::Null);
                        let evidence = edge.get("evidence").cloned().unwrap_or(Value::Null);
                        view! {
                            <tr>
                                <td class="mono">{node_label(&from)}</td>
                                <td class="mono">{node_label(&to)}</td>
                                <td>{text(edge, "relation")}</td>
                                <td class="mono">{evidence_label(&evidence)}</td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

fn gaps_table(gaps: &[Value]) -> AnyView {
    if gaps.is_empty() {
        return view! { <Empty message="No named gap returned for this subject.".to_owned()/> }
            .into_any();
    }
    view! {
        <div class="tablewrap">
            <table class="table" data-testid="data-lineage-gaps">
                <thead>
                    <tr><th>"Code"</th><th>"Subject"</th><th>"Relation"</th><th>"Detail"</th><th>"Owner"</th><th>"Status"</th><th>"Evidence"</th></tr>
                </thead>
                <tbody>
                    {gaps.iter().map(|gap| view! {
                        <tr>
                            <td class="mono">{text(gap, "code")}</td>
                            <td class="mono">{format!("{}:{}", text(gap, "subject_type"), text(gap, "subject_id"))}</td>
                            <td>{text(gap, "relation")}</td>
                            <td>{text(gap, "detail")}</td>
                            <td>{text(gap, "owner")}</td>
                            <td><StatusPill status=text(gap, "status")/></td>
                            <td class="muted">{text(gap, "evidence")}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

#[component]
pub fn DataGovernanceScreen() -> impl IntoView {
    let tab = RwSignal::new(Tab::Catalogue);

    view! {
        <section class="screen" data-testid="data-governance" aria-labelledby="data-governance-title">
            <header class="screen-head">
                <div>
                    <h1 id="data-governance-title">"Data governance"</h1>
                    <p class="muted">
                        "The metadata catalogue, governance coverage, lineage explorer and master data, read through the served data.* actions."
                    </p>
                </div>
            </header>
            <nav class="tabs" role="tablist" aria-label="Data governance views">
                {TABS.into_iter().map(|(entry, label)| {
                    view! {
                        <button
                            type="button"
                            class="tab"
                            role="tab"
                            class:selected=move || tab.get() == entry
                            aria-selected=move || (tab.get() == entry).to_string()
                            on:click=move |_| tab.set(entry)
                        >
                            {label}
                        </button>
                    }
                }).collect_view()}
            </nav>
            {move || match tab.get() {
                Tab::Catalogue => view! { <CatalogueView/> }.into_any(),
                Tab::Governance => view! { <GovernanceView/> }.into_any(),
                Tab::Lineage => view! { <LineageView/> }.into_any(),
                Tab::MasterData => view! { <MasterDataView/> }.into_any(),
            }}
            {artefacts_panel()}
        </section>
    }
}

fn artefacts_panel() -> AnyView {
    view! {
        <section class="panel" style="margin-top:12px" data-testid="data-artefacts">
            <div class="ph"><span>"Programme artefacts"</span><span class="muted">"the data architecture and delivery record this destination renders from"</span></div>
            <ul>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/data-entities.json">
                        "ArchiMate data entity catalogue — docs/design/architecture/data-entities.json"
                    </a>
                </li>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/data-architecture.md">
                        "UML derived logical data model — docs/design/architecture/data-architecture.md §1.1"
                    </a>
                </li>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/diagrams/bpmn-delivery.mmd">
                        "BPMN delivery process — docs/design/architecture/diagrams/bpmn-delivery.mmd"
                    </a>
                </li>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/issues/2781">
                        "BDD scenarios — #2781 metadata catalogue (scripts/ci/tests/data_metadata_management.sh)"
                    </a>
                </li>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/issues/2782">
                        "BDD scenarios — #2782 data governance (scripts/ci/tests/data_governance.sh)"
                    </a>
                </li>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/issues/2783">
                        "BDD scenarios — #2783 data lineage (scripts/ci/tests/data_lineage.sh)"
                    </a>
                </li>
                <li>
                    <a href="https://github.com/nonagenticai/conveyor/issues/2784">
                        "BDD scenarios — #2784 master data (scripts/ci/tests/master_data.sh)"
                    </a>
                </li>
            </ul>
        </section>
    }
    .into_any()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Facets {
    lifecycle_classes: Vec<String>,
    classifications: Vec<String>,
    retention_classes: Vec<String>,
}

fn facets_from(output: &Value) -> Facets {
    Facets {
        lifecycle_classes: string_list(output, "lifecycle_classes"),
        classifications: string_list(output, "classifications"),
        retention_classes: string_list(output, "retention_classes"),
    }
}

#[component]
fn CatalogueView() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let context_draft = RwSignal::new(String::new());
    let lifecycle_draft = RwSignal::new(String::new());
    let classification_draft = RwSignal::new(String::new());
    let retention_draft = RwSignal::new(String::new());
    let context_applied = RwSignal::new(String::new());
    let lifecycle_applied = RwSignal::new(String::new());
    let classification_applied = RwSignal::new(String::new());
    let retention_applied = RwSignal::new(String::new());
    let glossary_draft = RwSignal::new(String::new());
    let glossary_applied = RwSignal::new(String::new());
    let selected_table = RwSignal::new(Option::<String>::None);
    let facets = RwSignal::new(Facets::default());

    let catalogue = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let context = context_applied.get();
        let lifecycle = lifecycle_applied.get();
        let classification = classification_applied.get();
        let retention = retention_applied.get();
        let available = ctx.has_action("data.catalog_list");
        let client = ctx.client();
        async move {
            if !available {
                return Ok::<Option<Value>, ApiError>(None);
            }
            let mut input = serde_json::Map::new();
            if !context.trim().is_empty() {
                input.insert("context".to_owned(), json!(context.trim()));
            }
            if !lifecycle.trim().is_empty() {
                input.insert("lifecycle_class".to_owned(), json!(lifecycle.trim()));
            }
            if !classification.trim().is_empty() {
                input.insert("classification".to_owned(), json!(classification.trim()));
            }
            if !retention.trim().is_empty() {
                input.insert("retention_class".to_owned(), json!(retention.trim()));
            }
            let invocation = client
                .invoke(
                    "data.catalog_list",
                    Value::Object(input),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });

    Effect::new(move |_| {
        if let Some(Ok(Some(output))) = catalogue.get() {
            facets.set(facets_from(&output));
        }
    });

    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let table = selected_table.get();
        let available = ctx.has_action("data.catalog_get");
        let client = ctx.client();
        async move {
            let Some(table) = table else {
                return Ok::<Option<Value>, ApiError>(None);
            };
            if !available {
                return Ok(None);
            }
            let invocation = client
                .invoke(
                    "data.catalog_get",
                    json!({ "table": table }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let glossary = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let query = glossary_applied.get();
        let available = ctx.has_action("data.glossary_list");
        let client = ctx.client();
        async move {
            if !available {
                return Ok::<Option<Value>, ApiError>(None);
            }
            let input = if query.trim().is_empty() {
                json!({})
            } else {
                json!({ "query": query.trim() })
            };
            let invocation = client
                .invoke("data.glossary_list", input, InvokeOptions::default())
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));
    let apply_filters = move |_| {
        context_applied.set(context_draft.get().trim().to_owned());
        lifecycle_applied.set(lifecycle_draft.get());
        classification_applied.set(classification_draft.get());
        retention_applied.set(retention_draft.get());
    };
    let clear_filters = move |_| {
        context_draft.set(String::new());
        lifecycle_draft.set(String::new());
        classification_draft.set(String::new());
        retention_draft.set(String::new());
        context_applied.set(String::new());
        lifecycle_applied.set(String::new());
        classification_applied.set(String::new());
        retention_applied.set(String::new());
    };
    let search_glossary = move |_| {
        glossary_applied.set(glossary_draft.get().trim().to_owned());
    };

    view! {
        <div data-testid="data-catalogue">
            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"Metadata catalogue"</span><span class="muted">"data.catalog_list · data.catalog_get"</span></div>
                <div class="filterbar">
                    <label class="field"><span>"Context"</span>
                        <input class="inp" aria-label="Catalogue context" prop:value=move || context_draft.get()
                            on:input=move |event| context_draft.set(input_value(&event))/></label>
                    <label class="field"><span>"Lifecycle class"</span>
                        <select aria-label="Catalogue lifecycle class" prop:value=move || lifecycle_draft.get()
                            on:change=move |event| lifecycle_draft.set(select_value(&event))>
                            <option value="">"any"</option>
                            {move || facets.get().lifecycle_classes.into_iter().map(|value| {
                                let option_value = value.clone();
                                view! { <option value=option_value>{value}</option> }
                            }).collect_view()}
                        </select></label>
                    <label class="field"><span>"Classification"</span>
                        <select aria-label="Catalogue classification" prop:value=move || classification_draft.get()
                            on:change=move |event| classification_draft.set(select_value(&event))>
                            <option value="">"any"</option>
                            {move || facets.get().classifications.into_iter().map(|value| {
                                let option_value = value.clone();
                                view! { <option value=option_value>{value}</option> }
                            }).collect_view()}
                        </select></label>
                    <label class="field"><span>"Retention class"</span>
                        <select aria-label="Catalogue retention class" prop:value=move || retention_draft.get()
                            on:change=move |event| retention_draft.set(select_value(&event))>
                            <option value="">"any"</option>
                            {move || facets.get().retention_classes.into_iter().map(|value| {
                                let option_value = value.clone();
                                view! { <option value=option_value>{value}</option> }
                            }).collect_view()}
                        </select></label>
                    <button class="btn small" on:click=apply_filters>"Apply filters"</button>
                    <button class="btn small" on:click=clear_filters>"Clear filters"</button>
                </div>
                {move || match catalogue.get() {
                    None => view! { <p class="muted">"Reading the catalogue…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(None)) => view! {
                        <Planned
                            title="Data catalogue is planned".to_owned()
                            detail="data.catalog_list is not in this role's manifest; the catalogue read arrives with C2 (#2781).".to_owned()
                        />
                    }.into_any(),
                    Some(Ok(Some(output))) => {
                        let tables = catalog_tables(&output);
                        if tables.is_empty() {
                            view! { <Empty message="No catalogued table matches these filters.".to_owned()/> }.into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table" data-testid="data-catalogue-tables">
                                        <thead>
                                            <tr><th>"Table"</th><th>"Context"</th><th>"Lifecycle"</th><th>"Owner"</th><th>"Classification"</th><th>"Retention"</th><th class="n">"Columns"</th><th></th></tr>
                                        </thead>
                                        <tbody>
                                            {tables.into_iter().map(|row| {
                                                let table = text(&row, "table");
                                                let pick = table.clone();
                                                view! {
                                                    <tr>
                                                        <td class="mono">{table.clone()}</td>
                                                        <td>{text(&row, "context")}</td>
                                                        <td>{text(&row, "lifecycle_class")}</td>
                                                        <td>{text(&row, "owner")}</td>
                                                        <td>{text(&row, "classification")}</td>
                                                        <td>{text(&row, "retention_class")}</td>
                                                        <td class="n">{fmt_int(row.get("column_count").and_then(Value::as_i64).unwrap_or(0))}</td>
                                                        <td>
                                                            <button class="btn small" data-table=table.clone() aria-label=format!("Columns for {table}") on:click=move |_| {
                                                                selected_table.set(Some(pick.clone()));
                                                            }>"Columns"</button>
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }
                    }
                }}
            </section>

            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"Table columns"</span><span class="muted">"data.catalog_get"</span></div>
                {move || match detail.get() {
                    None => view! { <p class="muted">"Reading the table…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(None)) => view! { <Empty message="Choose a table to read its columns, definitions and glossary terms.".to_owned()/> }.into_any(),
                    Some(Ok(Some(entry))) => {
                        let columns = entry.get("columns").and_then(Value::as_array).cloned().unwrap_or_default();
                        view! {
                            <div data-testid="data-catalogue-detail">
                                <dl class="kv">
                                    <dt>"Table"</dt><dd class="mono">{text(&entry, "table")}</dd>
                                    <dt>"Context"</dt><dd>{text(&entry, "context")}</dd>
                                    <dt>"Lifecycle"</dt><dd>{text(&entry, "lifecycle_class")}</dd>
                                    <dt>"Definition"</dt><dd>{text(&entry, "definition")}</dd>
                                    <dt>"Glossary"</dt><dd>{text(&entry, "glossary_term")}</dd>
                                    <dt>"Owner"</dt><dd>{text(&entry, "owner")}</dd>
                                    <dt>"Classification"</dt><dd>{text(&entry, "classification")}</dd>
                                    <dt>"Retention"</dt><dd>{text(&entry, "retention_class")}</dd>
                                    <dt>"Tenancy"</dt><dd>{text(&entry, "tenancy")}</dd>
                                    <dt>"Created in"</dt><dd class="mono">{text(&entry, "created_in")}</dd>
                                    <dt>"Notes"</dt><dd>{text(&entry, "notes")}</dd>
                                    <dt>"Relationships"</dt><dd>{fmt_int(entry.get("relationships").and_then(Value::as_array).map_or(0, Vec::len) as i64)}</dd>
                                    <dt>"Lifecycle exceptions"</dt><dd>{fmt_int(entry.get("lifecycle_exceptions").and_then(Value::as_array).map_or(0, Vec::len) as i64)}</dd>
                                </dl>
                                {if columns.is_empty() {
                                    view! { <Empty message="This catalogue table names no column.".to_owned()/> }.into_any()
                                } else {
                                    view! {
                                        <div class="tablewrap">
                                            <table class="table" data-testid="data-catalogue-columns">
                                                <thead>
                                                    <tr><th>"Column"</th><th>"Type"</th><th>"Nullable"</th><th>"Default"</th><th>"Constraints"</th><th>"Definition"</th><th>"Glossary"</th><th>"Owner"</th><th>"Classification"</th><th>"Retention"</th></tr>
                                                </thead>
                                                <tbody>
                                                    {columns.iter().map(|column| {
                                                        let constraints = column
                                                            .get("constraints")
                                                            .and_then(Value::as_array)
                                                            .map(|items| {
                                                                items.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
                                                            })
                                                            .filter(|value| !value.is_empty())
                                                            .unwrap_or_else(|| "—".to_owned());
                                                        let nullable = match column.get("nullable").and_then(Value::as_bool) {
                                                            Some(true) => "yes".to_owned(),
                                                            Some(false) => "no".to_owned(),
                                                            None => text(column, "nullable"),
                                                        };
                                                        view! {
                                                            <tr>
                                                                <td class="mono">{text(column, "name")}</td>
                                                                <td class="mono">{text(column, "type")}</td>
                                                                <td>{nullable}</td>
                                                                <td class="mono">{text(column, "default")}</td>
                                                                <td>{constraints}</td>
                                                                <td>{text(column, "definition")}</td>
                                                                <td>{text(column, "glossary_term")}</td>
                                                                <td>{text(column, "owner")}</td>
                                                                <td>{text(column, "classification")}</td>
                                                                <td>{text(column, "retention_class")}</td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }
                }}
            </section>

            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"Glossary"</span><span class="muted">"data.glossary_list"</span></div>
                <div class="filterbar">
                    <label class="field"><span>"Term or definition"</span>
                        <input class="inp" aria-label="Glossary query" prop:value=move || glossary_draft.get()
                            on:input=move |event| glossary_draft.set(input_value(&event))/></label>
                    <button class="btn small" on:click=search_glossary>"Search glossary"</button>
                </div>
                {move || match glossary.get() {
                    None => view! { <p class="muted">"Reading the glossary…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(None)) => view! {
                        <Planned
                            title="Glossary is planned".to_owned()
                            detail="data.glossary_list is not in this role's manifest; the glossary read arrives with C2 (#2781).".to_owned()
                        />
                    }.into_any(),
                    Some(Ok(Some(output))) => {
                        let terms = named_rows(&output, "terms");
                        if terms.is_empty() {
                            view! { <Empty message="No glossary term matches this query.".to_owned()/> }.into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table" data-testid="data-glossary">
                                        <thead><tr><th>"Term"</th><th>"Definition"</th><th>"Owner"</th><th>"Steward"</th></tr></thead>
                                        <tbody>
                                            {terms.iter().map(|term| view! {
                                                <tr>
                                                    <td class="mono">{text(term, "term")}</td>
                                                    <td>{text(term, "definition")}</td>
                                                    <td>{text(term, "owner")}</td>
                                                    <td>{text(term, "steward")}</td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }
                    }
                }}
            </section>
        </div>
    }
}

#[derive(Clone)]
struct SectionData {
    title: &'static str,
    action: &'static str,
    testid: &'static str,
    detail: &'static str,
    rows: Option<Vec<Value>>,
}

/// The read-time measures (`data.quality_rule_measure`) of the listed quality rules.
#[derive(Clone)]
enum QualityMeasures {
    /// `data.quality_rule_measure` is not in this role's manifest yet.
    Planned,
    /// No listed quality rule to measure (the list read is absent or empty).
    NoRules,
    /// The measures returned for the listed rules, concatenated in rule order.
    Measured(Vec<Value>),
}

#[derive(Clone)]
struct GovernanceData {
    catalogue: Option<Vec<Value>>,
    sections: Vec<SectionData>,
    quality_measures: QualityMeasures,
}

/// The rows a measure answer carries: `{measures: [...]}` (the minimal contract), the shared
/// `{items}`/bare-array envelopes, or one measure object returned for a single `{"rule_id"}` read.
fn measure_rows(value: &Value) -> Vec<Value> {
    if let Some(measures) = value.get("measures").and_then(Value::as_array) {
        return measures.clone();
    }
    let rows = list_rows(value);
    if !rows.is_empty() {
        return rows;
    }
    if value.get("rule_id").is_some() || value.get("key").is_some() {
        return vec![value.clone()];
    }
    Vec::new()
}

async fn load_governance(ctx: AppCtx) -> Result<GovernanceData, ApiError> {
    let client = ctx.client();
    let catalogue = if ctx.has_action("data.catalog_list") {
        let invocation = client
            .invoke("data.catalog_list", json!({}), InvokeOptions::default())
            .await?;
        Some(catalog_tables(&invocation.output))
    } else {
        None
    };
    let mut sections = Vec::new();
    for (title, action, testid, detail) in GOVERNANCE_SECTIONS {
        let rows = if ctx.has_action(action) {
            let invocation = client
                .invoke(action, json!({}), InvokeOptions::default())
                .await?;
            Some(list_rows(&invocation.output))
        } else {
            None
        };
        sections.push(SectionData {
            title,
            action,
            testid,
            detail,
            rows,
        });
    }
    // Quality measures are computed read-time (`data.quality_rule_measure`), one call per
    // listed rule naming its id. The contract shape is minimal while #2782 settles:
    // `data.quality_rule_list` returns `{rules: [...]}` and the measure read takes
    // `{"rule_id": id}` and answers `{measures: [...]}` (or one measure object).
    let quality_measures = if !ctx.has_action("data.quality_rule_measure") {
        QualityMeasures::Planned
    } else {
        let rules = sections
            .iter()
            .find(|section| section.action == "data.quality_rule_list")
            .and_then(|section| section.rows.as_ref());
        match rules {
            Some(rules) if !rules.is_empty() => {
                let mut measures = Vec::new();
                for rule in rules {
                    let Some(rule_id) = rule.get("id") else {
                        continue;
                    };
                    let invocation = client
                        .invoke(
                            "data.quality_rule_measure",
                            json!({ "rule_id": rule_id }),
                            InvokeOptions::default(),
                        )
                        .await?;
                    measures.extend(measure_rows(&invocation.output));
                }
                QualityMeasures::Measured(measures)
            }
            _ => QualityMeasures::NoRules,
        }
    };
    Ok(GovernanceData {
        catalogue,
        sections,
        quality_measures,
    })
}

fn quality_measures_panel(state: QualityMeasures) -> AnyView {
    let body = match state {
        QualityMeasures::Planned => view! {
            <Planned
                title="Quality measures are planned".to_owned()
                detail="data.quality_rule_measure is not in this role's manifest; the read-time measures appear when the governance unit (#2782) lands.".to_owned()
            />
        }
        .into_any(),
        QualityMeasures::NoRules => view! {
            <Empty message="No listed quality rule to measure yet.".to_owned()/>
        }
        .into_any(),
        QualityMeasures::Measured(measures) if measures.is_empty() => view! {
            <Empty message="No quality measure returned for the listed rules.".to_owned()/>
        }
        .into_any(),
        QualityMeasures::Measured(measures) => {
            generic_table(measures, "data-governance-quality-measures-table".to_owned())
        }
    };
    view! {
        <section class="panel" style="margin-top:12px" data-testid="data-governance-quality-measures">
            <div class="ph"><span>"Quality measures"</span><span class="muted">"data.quality_rule_measure"</span></div>
            {body}
        </section>
    }
    .into_any()
}

#[component]
fn GovernanceView() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_governance(ctx).await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <div data-testid="data-governance-view">
            {move || match data.get() {
                None => view! { <p class="muted">"Reading the governance rows…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => {
                    let GovernanceData { catalogue, sections, quality_measures } = data;
                    view! {
                        <section class="panel" style="margin-top:12px">
                            <div class="ph"><span>"Governance coverage"</span><span class="muted">"computed from data.catalog_list"</span></div>
                            {match catalogue {
                                None => view! {
                                    <Planned
                                        title="Governance coverage is planned".to_owned()
                                        detail="data.catalog_list is not in this role's manifest; the coverage summary appears with the catalogue read (#2781).".to_owned()
                                    />
                                }.into_any(),
                                Some(tables) if tables.is_empty() => view! {
                                    <div data-testid="data-governance-coverage">
                                        <Empty message="No catalogued table to measure governance coverage over.".to_owned()/>
                                    </div>
                                }.into_any(),
                                Some(tables) => {
                                    let total = tables.len();
                                    let owned = tables.iter().filter(|row| is_present(row, "owner")).count();
                                    let classified = tables.iter().filter(|row| is_present(row, "classification")).count();
                                    let retained = tables.iter().filter(|row| is_present(row, "retention_class")).count();
                                    view! {
                                        <div data-testid="data-governance-coverage">
                                            <div class="grid-3">
                                                <Tile label="Owned".to_owned() value=format!("{}/{}", fmt_int(owned as i64), fmt_int(total as i64)) detail="tables with a recorded owner".to_owned()/>
                                                <Tile label="Classified".to_owned() value=format!("{}/{}", fmt_int(classified as i64), fmt_int(total as i64)) detail="tables with a recorded classification".to_owned()/>
                                                <Tile label="Retention".to_owned() value=format!("{}/{}", fmt_int(retained as i64), fmt_int(total as i64)) detail="tables with a recorded retention class".to_owned()/>
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                            }}
                        </section>
                        {sections.into_iter().map(|section| {
                            let SectionData { title, action, testid, detail, rows } = section;
                            view! {
                                <section class="panel" style="margin-top:12px" data-testid=testid>
                                    <div class="ph"><span>{title}</span><span class="muted">{action}</span></div>
                                    {match rows {
                                        None => view! {
                                            <Planned title=format!("{title} is planned") detail=detail.to_owned()/>
                                        }.into_any(),
                                        Some(rows) if rows.is_empty() => view! {
                                            <Empty message=format!("No {} row in this tenant yet.", title.to_lowercase())/>
                                        }.into_any(),
                                        Some(rows) => generic_table(rows, format!("{testid}-table")),
                                    }}
                                </section>
                            }
                        }).collect_view()}
                        {quality_measures_panel(quality_measures)}
                    }.into_any()
                }
            }}
        </div>
    }
}

#[component]
fn LineageView() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let subject_type = RwSignal::new("document".to_owned());
    let subject_id = RwSignal::new(String::new());
    let direction = RwSignal::new("both".to_owned());
    let version = RwSignal::new(String::new());
    let max_depth = RwSignal::new(String::new());
    let result = RwSignal::new(Option::<Value>::None);
    let refusal = RwSignal::new(Option::<String>::None);

    let submit = move |_| {
        let subject_type = subject_type.get();
        let subject_id = subject_id.get().trim().to_owned();
        let direction = direction.get();
        let version_text = version.get().trim().to_owned();
        let depth_text = max_depth.get().trim().to_owned();
        refusal.set(None);
        result.set(None);
        let mut input = json!({ "subject_type": subject_type, "direction": direction });
        if !subject_id.is_empty() {
            input["subject_id"] = json!(subject_id);
        }
        if !version_text.is_empty() {
            match version_text.parse::<i64>() {
                Ok(value) => input["version"] = json!(value),
                Err(_) => {
                    refusal.set(Some("The version must be a number.".to_owned()));
                    return;
                }
            }
        }
        if !depth_text.is_empty() {
            match depth_text.parse::<u32>() {
                Ok(value) if (1..=6).contains(&value) => input["max_depth"] = json!(value),
                Ok(_) => {
                    refusal.set(Some("The max depth must be between 1 and 6.".to_owned()));
                    return;
                }
                Err(_) => {
                    refusal.set(Some("The max depth must be a number.".to_owned()));
                    return;
                }
            }
        }
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            match client.invoke_refusal("data.lineage_query", input).await {
                Ok(invocation) => result.set(Some(invocation.output)),
                Err(error) => refusal.set(Some(format!(
                    "data.lineage_query refused: {}",
                    refusal_text(&error)
                ))),
            }
        });
    };

    view! {
        <div data-testid="data-lineage">
            {if !ctx.has_action("data.lineage_query") {
                view! {
                    <Planned
                        title="Data lineage is planned".to_owned()
                        detail="data.lineage_query is not in this role's manifest; the lineage query arrives with C2 (#2783).".to_owned()
                    />
                }.into_any()
            } else {
                view! {
                    <section class="panel" style="margin-top:12px">
                        <div class="ph"><span>"Lineage query"</span><span class="muted">"data.lineage_query"</span></div>
                        <div class="filterbar">
                            <label class="field"><span>"Subject type"</span>
                                <select aria-label="Lineage subject type" prop:value=move || subject_type.get()
                                    on:change=move |event| subject_type.set(select_value(&event))>
                                    {LINEAGE_SUBJECT_TYPES.iter().map(|value| view! {
                                        <option value=*value>{*value}</option>
                                    }).collect_view()}
                                </select></label>
                            <label class="field"><span>"Subject id"</span>
                                <input class="inp mono" aria-label="Lineage subject id" placeholder="uuid, path or pack key (empty for gaps)"
                                    prop:value=move || subject_id.get()
                                    on:input=move |event| subject_id.set(input_value(&event))/></label>
                            <label class="field"><span>"Direction"</span>
                                <select aria-label="Lineage direction" prop:value=move || direction.get()
                                    on:change=move |event| direction.set(select_value(&event))>
                                    {LINEAGE_DIRECTIONS.iter().map(|value| view! {
                                        <option value=*value>{*value}</option>
                                    }).collect_view()}
                                </select></label>
                            <label class="field"><span>"Version (optional)"</span>
                                <input class="inp" aria-label="Lineage version" prop:value=move || version.get()
                                    on:input=move |event| version.set(input_value(&event))/></label>
                            <label class="field"><span>"Max depth (1–6, optional)"</span>
                                <input class="inp" aria-label="Lineage max depth" prop:value=move || max_depth.get()
                                    on:input=move |event| max_depth.set(input_value(&event))/></label>
                            <button class="btn primary" on:click=submit>"Run lineage query"</button>
                        </div>
                        {move || refusal.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="data-lineage-refusal">{message}</p>
                        })}
                        {move || match result.get() {
                            None => view! {
                                <p class="muted" data-testid="data-lineage-idle">"Choose a subject and run the lineage query."</p>
                            }.into_any(),
                            Some(output) => {
                                let subject = output.get("subject").cloned().unwrap_or(Value::Null);
                                let proven = output.get("proven").and_then(Value::as_bool).unwrap_or(false);
                                let ancestors = output.get("ancestors").and_then(Value::as_array).cloned().unwrap_or_default();
                                let descendants = output.get("descendants").and_then(Value::as_array).cloned().unwrap_or_default();
                                let gaps = output.get("gaps").and_then(Value::as_array).cloned().unwrap_or_default();
                                view! {
                                    <div data-testid="data-lineage-result">
                                        <div class="grid-2" style="margin-top:12px">
                                            <div class="panel" data-testid="data-lineage-subject">
                                                <div class="ph"><span>"Subject node"</span><span class=if proven { "pill ok" } else { "pill bad" } data-testid="data-lineage-proven">{if proven { "proven" } else { "unproven" }}</span></div>
                                                <dl class="kv">
                                                    <dt>"Node"</dt><dd class="mono">{node_label(&subject)}</dd>
                                                    <dt>"Type"</dt><dd>{text(&subject, "node_type")}</dd>
                                                    <dt>"Id"</dt><dd class="mono">{text(&subject, "id")}</dd>
                                                    <dt>"Table"</dt><dd class="mono">{text(&subject, "table")}</dd>
                                                    <dt>"Label"</dt><dd>{text(&subject, "label")}</dd>
                                                    <dt>"Path"</dt><dd class="mono">{text(&subject, "path")}</dd>
                                                    <dt>"Version"</dt><dd class="mono">{text(&subject, "version")}</dd>
                                                    <dt>"Sha256"</dt><dd class="mono">{text(&subject, "sha256")}</dd>
                                                    <dt>"Source sha"</dt><dd class="mono">{text(&subject, "source_sha")}</dd>
                                                </dl>
                                            </div>
                                            <div class="panel">
                                                <div class="ph"><span>"Named gaps"</span><span class="muted">{format!("{} gap(s)", gaps.len())}</span></div>
                                                {gaps_table(&gaps)}
                                            </div>
                                        </div>
                                        <h3 style="margin-top:12px">"Ancestors"</h3>
                                        {edge_table(&ancestors, "data-lineage-ancestors", "No ancestry edge returned for this subject.")}
                                        <h3 style="margin-top:12px">"Descendants"</h3>
                                        {edge_table(&descendants, "data-lineage-descendants", "No descendant edge returned for this subject.")}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </section>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn MasterDataView() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let entity_draft = RwSignal::new(String::new());
    let record_draft = RwSignal::new(String::new());
    let system_draft = RwSignal::new(String::new());
    let entity_applied = RwSignal::new(String::new());
    let record_applied = RwSignal::new(String::new());
    let system_applied = RwSignal::new(String::new());

    let master = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let available = ctx.has_action("data.master_list");
        let client = ctx.client();
        async move {
            if !available {
                return Ok::<Option<Value>, ApiError>(None);
            }
            let invocation = client
                .invoke("data.master_list", json!({}), InvokeOptions::default())
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let crosswalk = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let entity = entity_applied.get();
        let record = record_applied.get();
        let system = system_applied.get();
        let available = ctx.has_action("data.crosswalk_get");
        let client = ctx.client();
        async move {
            if !available {
                return Ok::<Option<Value>, ApiError>(None);
            }
            let mut input = serde_json::Map::new();
            if !entity.trim().is_empty() {
                input.insert("entity".to_owned(), json!(entity.trim()));
            }
            if !record.trim().is_empty() {
                input.insert("record_id".to_owned(), json!(record.trim()));
            }
            if !system.trim().is_empty() {
                input.insert("system".to_owned(), json!(system.trim()));
            }
            let invocation = client
                .invoke(
                    "data.crosswalk_get",
                    Value::Object(input),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));
    let apply_filters = move |_| {
        entity_applied.set(entity_draft.get().trim().to_owned());
        record_applied.set(record_draft.get().trim().to_owned());
        system_applied.set(system_draft.get().trim().to_owned());
    };
    let clear_filters = move |_| {
        entity_draft.set(String::new());
        record_draft.set(String::new());
        system_draft.set(String::new());
        entity_applied.set(String::new());
        record_applied.set(String::new());
        system_applied.set(String::new());
    };

    view! {
        <div data-testid="data-master-data">
            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"Master entities"</span><span class="muted">"data.master_list"</span></div>
                {move || match master.get() {
                    None => view! { <p class="muted">"Reading the master entity register…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(None)) => view! {
                        <Planned
                            title="Master data is not in this role's manifest".to_owned()
                            detail="data.master_list is not in this role's manifest; the master entity register is served (#2784) but this role is not granted the action.".to_owned()
                        />
                    }.into_any(),
                    Some(Ok(Some(output))) => {
                        let entities = named_rows(&output, "entities");
                        let matrix = named_rows(&output, "source_of_truth");
                        view! {
                            {if entities.is_empty() {
                                view! { <Empty message="No master entity is registered.".to_owned()/> }.into_any()
                            } else {
                                view! {
                                    <div class="tablewrap">
                                        <table class="table" data-testid="data-master-entities">
                                            <thead><tr><th>"Entity"</th><th>"Family"</th><th>"Record table"</th><th>"Canonical key"</th><th>"Natural key"</th><th>"System of record"</th><th>"Owner"</th><th>"Description"</th></tr></thead>
                                            <tbody>
                                                {entities.iter().map(|row| view! {
                                                    <tr>
                                                        <td class="mono">{text(row, "entity")}</td>
                                                        <td>{text(row, "family")}</td>
                                                        <td class="mono">{text(row, "record_table")}</td>
                                                        <td class="mono">{text(row, "canonical_key")}</td>
                                                        <td class="mono">{text(row, "natural_key")}</td>
                                                        <td>{text(row, "system_of_record")}</td>
                                                        <td>{text(row, "owner")}</td>
                                                        <td class="muted">{text(row, "description")}</td>
                                                    </tr>
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                }.into_any()
                            }}
                            <h3>"Source of truth"</h3>
                            {if matrix.is_empty() {
                                view! { <Empty message="No source-of-truth row is registered.".to_owned()/> }.into_any()
                            } else {
                                view! {
                                    <div class="tablewrap">
                                        <table class="table" data-testid="data-master-sot">
                                            <thead><tr><th>"Concern"</th><th>"Entity"</th><th>"System of record"</th><th>"Consumer"</th></tr></thead>
                                            <tbody>
                                                {matrix.iter().map(|row| view! {
                                                    <tr>
                                                        <td>{text(row, "concern")}</td>
                                                        <td class="mono">{text(row, "entity")}</td>
                                                        <td>{text(row, "system_of_record")}</td>
                                                        <td>{text(row, "consumer")}</td>
                                                    </tr>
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
            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"Identity crosswalk"</span><span class="muted">"data.crosswalk_get"</span></div>
                <div class="filterbar">
                    <label class="field"><span>"Entity"</span>
                        <input class="inp" aria-label="Crosswalk entity" prop:value=move || entity_draft.get()
                            on:input=move |event| entity_draft.set(input_value(&event))/></label>
                    <label class="field"><span>"Record id"</span>
                        <input class="inp mono" aria-label="Crosswalk record id" prop:value=move || record_draft.get()
                            on:input=move |event| record_draft.set(input_value(&event))/></label>
                    <label class="field"><span>"System"</span>
                        <input class="inp" aria-label="Crosswalk system" prop:value=move || system_draft.get()
                            on:input=move |event| system_draft.set(input_value(&event))/></label>
                    <button class="btn small" on:click=apply_filters>"Apply filters"</button>
                    <button class="btn small" on:click=clear_filters>"Clear filters"</button>
                </div>
                {move || match crosswalk.get() {
                    None => view! { <p class="muted">"Reading the identity crosswalk…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(None)) => view! {
                        <Planned
                            title="Crosswalk is not in this role's manifest".to_owned()
                            detail="data.crosswalk_get is not in this role's manifest; the identity crosswalk is served (#2784) but this role is not granted the action.".to_owned()
                        />
                    }.into_any(),
                    Some(Ok(Some(output))) => {
                        let entries = named_rows(&output, "entries");
                        if entries.is_empty() {
                            view! { <Empty message="No crosswalk entry matches these filters.".to_owned()/> }.into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table" data-testid="data-master-crosswalk">
                                        <thead><tr><th>"Entity"</th><th>"Record"</th><th>"System"</th><th>"External id"</th><th>"Source"</th><th>"Match rule"</th><th>"Approval"</th><th>"Approved by"</th><th>"Approved at"</th><th>"Merged into"</th></tr></thead>
                                        <tbody>
                                            {entries.iter().map(|row| view! {
                                                <tr>
                                                    <td class="mono">{text(row, "entity")}</td>
                                                    <td class="mono">{text(row, "record_id")}</td>
                                                    <td>{text(row, "system")}</td>
                                                    <td class="mono">{text(row, "external_id")}</td>
                                                    <td>{text(row, "source")}</td>
                                                    <td>{text(row, "match_rule")}</td>
                                                    <td><StatusPill status=text(row, "approval_state")/></td>
                                                    <td>{text(row, "approved_by")}</td>
                                                    <td class="mono">{text(row, "approved_at")}</td>
                                                    <td class="mono">{text(row, "merged_into")}</td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }
                    }
                }}
            </section>
        </div>
    }
}
