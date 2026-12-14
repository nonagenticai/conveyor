//! Outputs — the programme's deliverables in one register (SPEC_V2 §10.5.1/§10.5.2/§10.5.3).
//!
//! One destination over the reads the registry already exposes: documents, models (ArchiMate,
//! UML and BPMN), ADM artefacts and WBS work packages. The scope (programme → project → work
//! package), the type and the state are facets carried in the URL, so a register view is a link
//! an operator can paste into an issue. The Matrix tab groups the same rows by project and type;
//! the Coverage tab compares a project's own `meta.expected_outputs` with what exists. No source
//! is simulated: an action absent from the manifest is named, and a failed read renders its error
//! while the other sources still render.

use std::collections::HashSet;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use leptos_router::{NavigateOptions, hooks::use_navigate};
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill, age};
use crate::models::ProjectOut;
use crate::screens::models::Diagram;
use crate::screens::outputs_data::{
    Caps, CoverageState, IdName, OutputKind, OutputRow, Register, Scope, SourceState, TreeNode,
    TreeNodeKind, coverage, coverage_counts, expected_categories, load_register, matrix, tree,
};
use crate::screens::work_package::WorkPackagePanel;
use crate::sheet::{ActionSheet, RecordBinding};
use crate::state::AppCtx;

fn options() -> InvokeOptions {
    InvokeOptions::default()
}

fn string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn items(value: &Value) -> Vec<Value> {
    value
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| value.as_array().cloned())
        .unwrap_or_default()
}

fn id_or_none(id: &str) -> Option<IdName> {
    (!id.is_empty()).then(|| IdName {
        id: id.to_owned(),
        name: id.to_owned(),
    })
}

fn project_of<'a>(register: &'a Register, id: &str) -> Option<&'a ProjectOut> {
    register.projects.iter().find(|project| project.id == id)
}

fn project_label(register: &Register, id: &str) -> String {
    match project_of(register, id) {
        Some(project) if !project.key.is_empty() => format!("{} · {}", project.key, project.name),
        Some(project) => project.name.clone(),
        None => "—".to_owned(),
    }
}

fn scope_label(filters: &Filters, register: &Register) -> String {
    if let Some(row) = register.rows.iter().find(|row| {
        row.id == filters.doc.get_untracked() && !filters.doc.get_untracked().is_empty()
    }) {
        return format!("{} · {}", row.kind.short(), row.title);
    }
    if !filters.wp.get_untracked().is_empty() {
        return format!("Work package · {}", filters.wp.get_untracked());
    }
    if !filters.project.get_untracked().is_empty() {
        return format!(
            "Project · {}",
            project_label(register, &filters.project.get_untracked())
        );
    }
    if !filters.programme.get_untracked().is_empty() {
        return format!(
            "Programme · {}",
            register
                .programmes
                .iter()
                .find(|programme| programme.id == filters.programme.get_untracked())
                .map(|programme| programme.name.clone())
                .unwrap_or_default()
        );
    }
    "All programmes".to_owned()
}

// ── filters (URL state) ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct Filters {
    programme: RwSignal<String>,
    project: RwSignal<String>,
    wp: RwSignal<String>,
    kind: RwSignal<String>,
    state: RwSignal<String>,
    view: RwSignal<String>,
    doc: RwSignal<String>,
    search: RwSignal<String>,
    /// How the register sections its rows: `none | type | state | project | wp`.
    group: RwSignal<String>,
}

impl Filters {
    fn from_query() -> Self {
        let query = use_query_map();
        let initial = query.get_untracked();
        let value = |key: &str| initial.get(key).unwrap_or_default();
        Self {
            programme: RwSignal::new(value("programme")),
            project: RwSignal::new(value("project")),
            wp: RwSignal::new(value("wp")),
            kind: RwSignal::new({
                let kind = value("type");
                if OutputKind::from_key(&kind).is_some() {
                    kind
                } else {
                    String::new()
                }
            }),
            state: RwSignal::new(value("state")),
            view: RwSignal::new({
                let view = value("view");
                if view.is_empty() {
                    "register".to_owned()
                } else {
                    view
                }
            }),
            doc: RwSignal::new(value("doc")),
            search: RwSignal::new(String::new()),
            group: RwSignal::new({
                let group = value("group");
                if matches!(group.as_str(), "type" | "state" | "project" | "wp") {
                    group
                } else {
                    "none".to_owned()
                }
            }),
        }
    }

    /// The query string the URL mirrors, without the transient search text.
    fn query(&self) -> String {
        let mut pairs: Vec<String> = Vec::new();
        for (key, value) in [
            ("programme", self.programme.get_untracked()),
            ("project", self.project.get_untracked()),
            ("wp", self.wp.get_untracked()),
            ("type", self.kind.get_untracked()),
            ("state", self.state.get_untracked()),
            ("doc", self.doc.get_untracked()),
        ] {
            if !value.is_empty() {
                pairs.push(format!("{key}={value}"));
            }
        }
        let group = self.group.get_untracked();
        if group != "none" && !group.is_empty() {
            pairs.push(format!("group={group}"));
        }
        let view = self.view.get_untracked();
        if view != "register" && !view.is_empty() {
            pairs.push(format!("view={view}"));
        }
        if pairs.is_empty() {
            String::new()
        } else {
            format!("?{}", pairs.join("&"))
        }
    }
}

// ── the sheet host ─────────────────────────────────────────────────────────────────────────

/// A sheet opened from this destination: the action plus the values the record pre-binds.
#[derive(Clone, Debug)]
struct ActionOpen {
    action: String,
    binding: Option<RecordBinding>,
}

// ── the destination ────────────────────────────────────────────────────────────────────────

#[component]
pub fn OutputsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let filters = Filters::from_query();
    let navigate = use_navigate();
    let go = Callback::new(move |_: ()| {
        let query = filters.query();
        navigate(
            &format!("/outputs{query}"),
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let refresh = RwSignal::new(0u32);
    let sheet = RwSignal::new(Option::<ActionOpen>::None);
    let open_sheet = Callback::new(move |open: ActionOpen| sheet.set(Some(open)));

    let register = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let programme = filters.programme.get();
        let project = filters.project.get();
        let wp = filters.wp.get();
        let client = ctx.client();
        let caps = Caps {
            programmes: ctx.has_action("programmes.list"),
            documents: ctx.has_action("documents.list"),
            models: ctx.has_action("models.list"),
            artifacts: ctx.has_action("architecture.artifacts_list"),
            profile: ctx.has_action("architecture.profile_get"),
            wbs: ctx.has_action("wbs.list"),
        };
        async move {
            let scope = Scope {
                programme: id_or_none(&programme),
                project: id_or_none(&project),
                work_package: id_or_none(&wp),
            };
            load_register(&client, &caps, &scope, true).await
        }
    });
    let retry = Callback::new(move |_| register.refetch());
    // Work packages read for an earlier scope stay in the hierarchy: selecting one project must
    // not blank its siblings' children. Keyed by project id; a refresh clears it, because a spec
    // edit makes the cached rows stale.
    let seen_wbs = StoredValue::new(std::collections::HashMap::<String, Vec<OutputRow>>::new());
    Effect::new(move |_| {
        if let Some(Ok(register)) = register.get() {
            seen_wbs.update_value(|cache| {
                for row in register
                    .all_rows
                    .iter()
                    .filter(|row| row.kind == OutputKind::Bdd)
                {
                    let Some(project) = row.project_id.clone() else {
                        continue;
                    };
                    let rows = cache.entry(project).or_default();
                    if !rows.iter().any(|seen| seen.id == row.id) {
                        rows.push(row.clone());
                    }
                }
            });
        }
    });
    let tree_rows = Signal::derive(move || {
        let mut rows: Vec<OutputRow> = match register.get() {
            Some(Ok(register)) => register.all_rows.clone(),
            _ => Vec::new(),
        };
        seen_wbs.with_value(|cache| {
            for seen in cache.values() {
                for row in seen {
                    if !rows
                        .iter()
                        .any(|held| held.kind == row.kind && held.id == row.id)
                    {
                        rows.push(row.clone());
                    }
                }
            }
        });
        rows
    });
    let refresh_all = Callback::new(move |_| {
        refresh.update(|value| *value += 1);
        seen_wbs.update_value(|cache| cache.clear());
        register.refetch();
    });

    view! {
        <div class="page" data-ds="studio" aria-labelledby="outputs-title" data-testid="outputs-root">
            <div class="page-head">
                <div>
                    <span class="eyebrow">{move || format!("Tenant workspace · {}", filters.view.get())}</span>
                    <h1 id="outputs-title">"Outputs"</h1>
                    <p class="muted">
                        "Every programme output in one register: documents, ArchiMate, UML, BPMN, ADM artefacts and work-package specs, by programme, project, work package, type and state."
                    </p>
                </div>
            </div>

            {move || match register.get() {
                None => view! {
                    <div class="panel" data-testid="outputs-loading">
                        <p class="muted">"Reading the output sources…"</p>
                    </div>
                }.into_any(),
                Some(Err(error)) => view! {
                    <div class="panel problem" role="alert">
                        <h2>"The register did not load"</h2>
                        <p>{error.to_string()}</p>
                        <button class="btn" on:click=move |_| retry.run(())>"Try again"</button>
                    </div>
                }.into_any(),
                Some(Ok(data)) => {
                    let data_for_scope = data.clone();
                    let data_for_tabs = data.clone();
                    let data_for_tree = data.clone();
                    view! {
                      <div class="workbench" data-testid="outputs-workbench">
                        <ScopeTree
                            data=Signal::derive(move || data_for_tree.clone())
                            rows=tree_rows
                            filters=filters
                            go=go
                        />
                        <div class="workbench-main">
                        <ScopeBar
                            data=Signal::derive(move || data_for_scope.clone())
                            filters=filters
                            go=go
                        />
                        <Metrics data=Signal::derive(move || data_for_tabs.clone()) filters=filters go=go/>
                        <nav class="tabs" aria-label="Output views">
                            {[
                                ("register", "Register"),
                                ("matrix", "Matrix"),
                                ("coverage", "Coverage"),
                                ("review", "Open items"),
                            ]
                                .into_iter()
                                .map(|(key, label)| {
                                    let active = move || filters.view.get() == key;
                                    view! {
                                        <button
                                            type="button"
                                            class="tab"
                                            class:selected=active
                                            data-testid=format!("outputs-tab-{key}")
                                            on:click=move |_| {
                                                filters.view.set(key.to_owned());
                                                go.run(());
                                            }
                                        >
                                            {label}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </nav>
                        <Sources data=Signal::derive(move || {
                            register
                                .get()
                                .and_then(|value| value.ok())
                                .map(|register| register.sources)
                                .unwrap_or_default()
                        })/>
                        {move || match filters.view.get().as_str() {
                            "matrix" => view! {
                                <MatrixTab
                                    data=Signal::derive(move || {
                                        register.get().and_then(|value| value.ok())
                                    })
                                    filters=filters
                                    go=go
                                />
                            }.into_any(),
                            "coverage" => view! {
                                <CoverageTab
                                    data=Signal::derive(move || {
                                        register.get().and_then(|value| value.ok())
                                    })
                                    filters=filters
                                    go=go
                                    open_sheet=open_sheet
                                />
                            }.into_any(),
                            "review" => view! {
                                <ReviewTab
                                    refresh=refresh
                                    open_sheet=open_sheet
                                    register_data=Signal::derive(move || {
                                        register.get().and_then(|value| value.ok())
                                    })
                                    filters=filters
                                    go=go
                                />
                            }.into_any(),
                            _ => view! {
                                <RegisterTab
                                    data=Signal::derive(move || {
                                        register.get().and_then(|value| value.ok())
                                    })
                                    filters=filters
                                    go=go
                                    open_sheet=open_sheet
                                />
                            }.into_any(),
                        }}
                        </div>
                      </div>
                    }.into_any()
                }
            }}

            {move || sheet.get().map(|open| {
                let action = open.action.clone();
                let binding = open.binding.clone();
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                            <ActionSheet
                                action=action
                                binding=binding
                                on_refresh=Some(refresh_all)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </div>
    }
}

// ── the scope hierarchy ───────────────────────────────────────────────────────────────────

/// The programme → project → work-package rail. Every count is a roll-up of the rows the
/// register already loaded (the work packages read earlier in this view included), so no click
/// issues a read; a project whose WBS this view has not read says so instead of drawing a zero.
#[component]
fn ScopeTree(
    data: Signal<Register>,
    rows: Signal<Vec<OutputRow>>,
    filters: Filters,
    go: Callback<()>,
) -> impl IntoView {
    let expanded = RwSignal::new(std::collections::HashSet::<String>::new());
    expanded.update(|open| {
        open.insert("tenant".to_owned());
    });
    // The selected path is always open, so a deep link shows where it stands.
    Effect::new(move |_| {
        let programme = filters.programme.get();
        let project = filters.project.get();
        let inherited = data
            .get()
            .projects
            .iter()
            .find(|candidate| candidate.id == project)
            .and_then(|candidate| candidate.programme_id.clone())
            .unwrap_or_default();
        expanded.update(|open| {
            open.insert("tenant".to_owned());
            if !programme.is_empty() {
                open.insert(format!("programme:{programme}"));
            }
            if !inherited.is_empty() {
                open.insert(format!("programme:{inherited}"));
            }
            if !project.is_empty() {
                open.insert(format!("project:{project}"));
            }
        });
    });
    let root = Signal::derive(move || tree(&data.get(), &rows.get()));
    let select_all = move |_| {
        filters.programme.set(String::new());
        filters.project.set(String::new());
        filters.wp.set(String::new());
        filters.doc.set(String::new());
        go.run(());
    };
    view! {
        <aside class="scope-tree" data-testid="outputs-tree" aria-label="Output scope">
            <div class="scope-tree-head">
                <h2>"Scope"</h2>
                <button
                    type="button"
                    class="btn small"
                    data-testid="outputs-tree-clear"
                    on:click=select_all
                >
                    "All"</button>
            </div>
            <div class="scope-tree-body">
                {move || render_tree_node(root.get(), expanded, filters, go, 0)}
            </div>
            {move || (!data.get().truncated.is_empty()).then(|| view! {
                <p class="tree-note" data-testid="outputs-tree-truncated">
                    "counts are loaded, not the tenant total — narrow the scope"
                </p>
            })}
        </aside>
    }
}

/// One hierarchy node and its children. Plain buttons in nested lists: every node is focusable,
/// the caret carries `aria-expanded`, and the label carries `aria-current` when it is the scope.
fn render_tree_node(
    node: TreeNode,
    expanded: RwSignal<std::collections::HashSet<String>>,
    filters: Filters,
    go: Callback<()>,
    depth: usize,
) -> AnyView {
    let node_key = node.key.clone();
    let kind = node.kind;
    let label = node.label.clone();
    let sub = node.sub.clone();
    let counts = node.counts;
    let wbs_loaded = node.wbs_loaded;
    let has_children = !node.children.is_empty();
    let programme_id = node.programme_id.clone().unwrap_or_default();
    let project_id = node.project_id.clone().unwrap_or_default();
    let wp_id = node.wp_id.clone().unwrap_or_default();

    let toggle_key = node.key.clone();
    let is_open = Signal::derive(move || expanded.get().contains(&toggle_key));
    let current = Signal::derive({
        let kind = node.kind;
        let programme_id = node.programme_id.clone().unwrap_or_default();
        let project_id = node.project_id.clone().unwrap_or_default();
        let wp_id = node.wp_id.clone().unwrap_or_default();
        move || match kind {
            TreeNodeKind::Tenant => {
                filters.programme.get().is_empty()
                    && filters.project.get().is_empty()
                    && filters.wp.get().is_empty()
            }
            TreeNodeKind::Programme => {
                filters.programme.get() == programme_id
                    && filters.project.get().is_empty()
                    && filters.wp.get().is_empty()
            }
            TreeNodeKind::Project => {
                filters.project.get() == project_id && filters.wp.get().is_empty()
            }
            TreeNodeKind::WorkPackage => !filters.wp.get().is_empty() && filters.wp.get() == wp_id,
            TreeNodeKind::Unassigned => false,
        }
    });

    let (select_programme, select_project, select_wp) = match kind {
        TreeNodeKind::Tenant | TreeNodeKind::Unassigned => {
            (String::new(), String::new(), String::new())
        }
        TreeNodeKind::Programme => (programme_id.clone(), String::new(), String::new()),
        TreeNodeKind::Project => (programme_id.clone(), project_id.clone(), String::new()),
        TreeNodeKind::WorkPackage => (programme_id.clone(), project_id.clone(), wp_id.clone()),
    };
    let select = move |_| {
        filters.programme.set(select_programme.clone());
        filters.project.set(select_project.clone());
        filters.wp.set(select_wp.clone());
        filters.doc.set(String::new());
        go.run(());
    };
    let toggle_key = node.key.clone();
    let toggle = move |_| {
        expanded.update(|open| {
            if !open.remove(&toggle_key) {
                open.insert(toggle_key.clone());
            }
        });
    };

    let aria_label = format!("Toggle {label}");
    let caret = has_children.then(|| {
        view! {
            <button
                type="button"
                class="tree-caret"
                data-testid="outputs-tree-toggle"
                aria-expanded=move || is_open.get().to_string()
                aria-label=aria_label
                on:click=toggle
            >
                {move || if is_open.get() { "▾" } else { "▸" }}
            </button>
        }
    });
    let spacer =
        (!has_children).then(|| view! { <span class="tree-spacer" aria-hidden="true"></span> });
    let missing = (counts.missing > 0).then(|| {
        view! {
            <span class="tree-missing" data-testid="outputs-tree-missing">
                {format!("{} missing", counts.missing)}
            </span>
        }
    });
    let unloaded = (kind == TreeNodeKind::Project && !wbs_loaded).then(|| {
        view! {
            <p class="tree-note" data-testid="outputs-tree-wbs-unloaded">
                "work packages not loaded"
            </p>
        }
    });
    let children = node
        .children
        .into_iter()
        .map(|child| render_tree_node(child, expanded, filters, go, depth + 1))
        .collect_view();

    view! {
        <ul class="tree-list" class:tree-root=move || depth == 0 role="list">
            <li class="tree-item" data-node=node_key data-kind=kind.key()>
                <div class="tree-row" class:current=move || current.get()>
                    {caret}
                    {spacer}
                    <button
                        type="button"
                        class="tree-label"
                        data-testid="outputs-tree-node"
                        aria-current=move || current.get().then_some("true")
                        on:click=select
                    >
                        <span class="tree-title">{label}</span>
                        <span class="tree-sub">{sub}</span>
                    </button>
                    <span class="tree-count" data-testid="outputs-tree-count" title="open / total">
                        {format!("{}/{}", counts.open, counts.total)}
                    </span>
                    {missing}
                </div>
                <div class="tree-children" class:hidden=move || !is_open.get()>
                    {children}
                </div>
                {unloaded}
            </li>
        </ul>
    }
    .into_any()
}

// ── the scope picker ───────────────────────────────────────────────────────────────────────

#[component]
fn ScopeBar(data: Signal<Register>, filters: Filters, go: Callback<()>) -> impl IntoView {
    let projects = Signal::derive(move || {
        let register = data.get();
        let programme = filters.programme.get();
        register
            .projects
            .iter()
            .filter(|project| {
                programme.is_empty() || project.programme_id.as_deref() == Some(programme.as_str())
            })
            .cloned()
            .collect::<Vec<ProjectOut>>()
    });
    let wps = Signal::derive(move || {
        let register = data.get();
        let project = filters.project.get();
        let mut seen: Vec<(String, String)> = Vec::new();
        for row in register
            .rows
            .iter()
            .filter(|row| row.kind == OutputKind::Bdd)
        {
            if !project.is_empty() && row.project_id.as_deref() != Some(project.as_str()) {
                continue;
            }
            let Some(card) = row.card_id.clone() else {
                continue;
            };
            if !seen.iter().any(|(id, _)| id == &card) {
                seen.push((card, row.title.clone()));
            }
        }
        seen
    });

    let on_programme = move |event| {
        let value = event_target_value(&event);
        filters.programme.set(value.clone());
        filters.project.set(String::new());
        filters.wp.set(String::new());
        filters.doc.set(String::new());
        go.run(());
    };
    let on_project = move |event| {
        let value = event_target_value(&event);
        let programme = data
            .get()
            .projects
            .iter()
            .find(|project| project.id == value)
            .and_then(|project| project.programme_id.clone())
            .unwrap_or_default();
        filters.project.set(value);
        if !programme.is_empty() {
            filters.programme.set(programme);
        }
        filters.wp.set(String::new());
        filters.doc.set(String::new());
        go.run(());
    };
    let on_wp = move |event| {
        let value = event_target_value(&event);
        if let Some(row) = data.get().rows.iter().find(|row| {
            row.kind == OutputKind::Bdd && row.card_id.as_deref() == Some(value.as_str())
        }) {
            if let Some(project) = row.project_id.clone() {
                filters.project.set(project);
            }
        }
        filters.wp.set(value);
        filters.doc.set(String::new());
        go.run(());
    };
    let clear = move |_| {
        filters.programme.set(String::new());
        filters.project.set(String::new());
        filters.wp.set(String::new());
        filters.doc.set(String::new());
        go.run(());
    };

    view! {
        <div class="filterbar" data-testid="outputs-scope">
            <label class="field">
                <span>"Programme"</span>
                <select
                    data-testid="outputs-scope-programme"
                    prop:value=move || filters.programme.get()
                    on:change=on_programme
                >
                    <option value="">"All programmes"</option>
                    {move || data.get().programmes.iter().map(|programme| view! {
                        <option value=programme.id.clone()>{programme.name.clone()}</option>
                    }).collect_view()}
                </select>
            </label>
            <label class="field">
                <span>"Project"</span>
                <select
                    data-testid="outputs-scope-project"
                    prop:value=move || filters.project.get()
                    on:change=on_project
                >
                    <option value="">"All projects"</option>
                    {move || projects.get().iter().map(|project| view! {
                        <option value=project.id.clone()>{format!("{} · {}", project.key, project.name)}</option>
                    }).collect_view()}
                </select>
            </label>
            <label class="field">
                <span>"Work package"</span>
                <select
                    data-testid="outputs-scope-wp"
                    prop:value=move || filters.wp.get()
                    on:change=on_wp
                >
                    <option value="">"All work packages"</option>
                    {move || wps.get().into_iter().map(|(card, title)| view! {
                        <option value=card.clone()>{title}</option>
                    }).collect_view()}
                </select>
            </label>
            <button class="btn small" data-testid="outputs-scope-clear" on:click=clear>
                "Clear"
            </button>
            <span class="mono muted">{move || scope_label(&filters, &data.get())}</span>
        </div>
    }
}

// ── metrics ───────────────────────────────────────────────────────────────────────────────

#[component]
fn Metrics(data: Signal<Register>, filters: Filters, go: Callback<()>) -> impl IntoView {
    let total = Signal::derive(move || data.get().rows.len());
    let open = Signal::derive(move || data.get().rows.iter().filter(|row| row.open).count());
    let published = Signal::derive(move || data.get().rows.iter().filter(|row| !row.open).count());
    let missing = Signal::derive(move || {
        let register = data.get();
        coverage_counts(&register.projects, &register.all_rows)
            .into_iter()
            .map(|(_, count)| count.missing)
            .sum::<usize>()
    });
    let to_register = Callback::new(move |_| {
        filters.view.set("register".to_owned());
        go.run(());
    });
    let to_open = Callback::new(move |_| {
        filters.view.set("register".to_owned());
        filters.state.set("open".to_owned());
        go.run(());
    });
    let to_published = Callback::new(move |_| {
        filters.view.set("register".to_owned());
        filters.state.set("published".to_owned());
        go.run(());
    });
    let to_coverage = Callback::new(move |_| {
        filters.view.set("coverage".to_owned());
        go.run(());
    });
    view! {
        <div class="metrics" data-testid="outputs-metrics">
            <button type="button" class="metric" data-testid="outputs-tile-total" on:click=move |_| to_register.run(())>
                <div class="label"><i class="dot"></i>"Outputs"</div>
                <div class="metric-number" data-testid="outputs-total">{move || total.get()}</div>
                <small>"Rows loaded from the four reads"</small>
            </button>
            <button type="button" class="metric" data-testid="outputs-tile-open" on:click=move |_| to_open.run(())>
                <div class="label"><i class="dot orange"></i>"Open"</div>
                <div class="metric-number" data-testid="outputs-open">{move || open.get()}</div>
                <small>"Drafts, unpublished models and open nodes"</small>
            </button>
            <button type="button" class="metric" data-testid="outputs-tile-published" on:click=move |_| to_published.run(())>
                <div class="label"><i class="dot green"></i>"Published"</div>
                <div class="metric-number" data-testid="outputs-published">{move || published.get()}</div>
                <small>"Public or approved"</small>
            </button>
            <button type="button" class="metric" data-testid="outputs-tile-missing" on:click=move |_| to_coverage.run(())>
                <div class="label"><i class="dot red"></i>"Missing"</div>
                <div class="metric-number" data-testid="outputs-missing">{move || missing.get()}</div>
                <small>"Expected categories with no output"</small>
            </button>
        </div>
        {move || (!data.get().truncated.is_empty()).then(|| view! {
            <p class="muted" data-testid="outputs-loaded">
                "Counts are loaded: a source hit its read cap. Narrow the scope to see every row."
            </p>
        })}
    }
}

// ── source honesty ────────────────────────────────────────────────────────────────────────

#[component]
fn Sources(data: Signal<Vec<crate::screens::outputs_data::SourceStatus>>) -> impl IntoView {
    view! {
        <div class="toolbar" data-testid="outputs-sources">
            {move || data.get().into_iter().map(|source| {
                let class = match source.state {
                    SourceState::Loaded => "badge green",
                    SourceState::Absent => "badge amber",
                    SourceState::Failed => "badge red",
                };
                view! {
                    <span class=class data-testid="outputs-source" data-action=source.action data-state=match source.state {
                        SourceState::Loaded => "loaded",
                        SourceState::Absent => "absent",
                        SourceState::Failed => "failed",
                    }>
                        {format!("{}: {}", source.label, source.detail)}
                    </span>
                }
            }).collect_view()}
        </div>
    }
}

// ── the register ──────────────────────────────────────────────────────────────────────────

fn filtered(rows: &[OutputRow], filters: &Filters) -> Vec<OutputRow> {
    let kind = filters.kind.get();
    let state = filters.state.get();
    let search = filters.search.get().to_lowercase();
    rows.iter()
        .filter(|row| kind.is_empty() || row.kind.key() == kind)
        .filter(|row| state.is_empty() || row.bucket() == state)
        .filter(|row| search.is_empty() || row.search.contains(&search))
        .cloned()
        .collect()
}

/// Section the visible rows by the chosen facet. `none` is one unnamed group, so the table keeps
/// its single body; every other group carries the label and count its header shows.
fn grouped_rows(
    rows: &[OutputRow],
    group: &str,
    register: &Register,
) -> Vec<(String, Vec<OutputRow>)> {
    if group.is_empty() || group == "none" {
        return vec![(String::new(), rows.to_vec())];
    }
    let mut groups: Vec<(String, Vec<OutputRow>)> = Vec::new();
    for row in rows {
        let label = match group {
            "type" => row.kind.short().to_owned(),
            "state" => row.bucket().to_owned(),
            "project" => row
                .project_id
                .as_deref()
                .map(|id| project_label(register, id))
                .unwrap_or_else(|| "No project".to_owned()),
            "wp" => match row.card_id.as_deref() {
                None | Some("") => "No work package".to_owned(),
                Some(card) => register
                    .all_rows
                    .iter()
                    .find(|candidate| {
                        candidate.kind == OutputKind::Bdd
                            && candidate.card_id.as_deref() == Some(card)
                    })
                    .map(|candidate| candidate.title.clone())
                    .unwrap_or_else(|| {
                        format!("Card {}", card.chars().take(8).collect::<String>())
                    }),
            },
            _ => String::new(),
        };
        match groups.iter_mut().find(|(seen, _)| seen == &label) {
            Some((_, seen)) => seen.push(row.clone()),
            None => groups.push((label, vec![row.clone()])),
        }
    }
    groups.sort_by(|left, right| left.0.cmp(&right.0));
    groups
}

/// One register row, shared by the plain and grouped bodies.
fn register_row(
    row: OutputRow,
    register: &Register,
    filters: Filters,
    go: Callback<()>,
) -> AnyView {
    let id = row.id.clone();
    let select = move |_| {
        filters.doc.set(id.clone());
        go.run(());
    };
    let select_row = select.clone();
    let badge = format!("badge {}", row.kind.tone());
    let project = row
        .project_id
        .as_deref()
        .map(|id| project_label(register, id))
        .unwrap_or_else(|| "—".to_owned());
    view! {
        <tr
            class:selected=move || filters.doc.get() == row.id
            data-testid="outputs-row"
            data-kind=row.kind.key()
            data-open=row.open.to_string()
            data-project=row.project_id.clone().unwrap_or_default()
            on:click=select_row
        >
            <td><strong>{row.title.clone()}</strong></td>
            <td><span class=badge>{row.kind.short()}</span></td>
            <td>{project}</td>
            <td><small class="muted">{row.detail.clone()}</small></td>
            <td><StatusPill status=row.state.clone()/></td>
            <td><small>{row.owner.clone().unwrap_or_else(|| "—".to_owned())}</small></td>
            <td><small>{age(row.updated_at.as_deref().and_then(|value| value.parse::<chrono::DateTime<chrono::Utc>>().ok()))}</small></td>
            <td>
                <button class="btn small" on:click=select>"Open"</button>
            </td>
        </tr>
    }
    .into_any()
}

#[component]
fn RegisterTab(
    data: Signal<Option<Register>>,
    filters: Filters,
    go: Callback<()>,
    open_sheet: Callback<ActionOpen>,
) -> impl IntoView {
    let rows = Signal::derive(move || {
        data.get()
            .map(|register| filtered(&register.rows, &filters))
            .unwrap_or_default()
    });
    let total = Signal::derive(move || data.get().map(|register| register.rows.len()).unwrap_or(0));
    let selected = Signal::derive(move || {
        let doc = filters.doc.get();
        data.get()
            .and_then(|register| register.rows.into_iter().find(|row| row.id == doc))
    });
    let truncated = Signal::derive(move || {
        data.get()
            .map(|register| register.truncated.clone())
            .unwrap_or_default()
    });

    let on_kind = move |event| {
        filters.kind.set(event_target_value(&event));
        go.run(());
    };
    let on_state = move |event| {
        filters.state.set(event_target_value(&event));
        go.run(());
    };
    let on_group = move |event| {
        filters.group.set(event_target_value(&event));
        go.run(());
    };

    view! {
        <div class="split" data-testid="outputs-register-panel">
            <section class="panel" data-testid="outputs-register">
                <div class="panel-head">
                    <h2>"Register"</h2>
                    <span class="badge" data-testid="outputs-count">
                        {move || format!("{} of {}", rows.get().len(), total.get())}
                    </span>
                </div>
                <div class="filterbar">
                    <label class="field">
                        <span>"Type"</span>
                        <select data-testid="outputs-type" prop:value=move || filters.kind.get() on:change=on_kind>
                            <option value="">"All types"</option>
                            {OutputKind::ALL.into_iter().map(|kind| view! {
                                <option value=kind.key()>{kind.short()}</option>
                            }).collect_view()}
                        </select>
                    </label>
                    <label class="field">
                        <span>"State"</span>
                        <select data-testid="outputs-state" prop:value=move || filters.state.get() on:change=on_state>
                            <option value="">"Any state"</option>
                            <option value="open">"Open"</option>
                            <option value="published">"Published"</option>
                        </select>
                    </label>
                    <label class="field">
                        <span>"Group by"</span>
                        <select data-testid="outputs-group" prop:value=move || filters.group.get() on:change=on_group>
                            <option value="none">"None"</option>
                            <option value="type">"Type"</option>
                            <option value="state">"State"</option>
                            <option value="project">"Project"</option>
                            <option value="wp">"Work package"</option>
                        </select>
                    </label>
                    <label class="field">
                        <span>"Search"</span>
                        <input
                            type="text"
                            data-testid="outputs-search"
                            on:input=move |event| filters.search.set(event_target_value(&event))
                        />
                    </label>
                    {move || (!truncated.get().is_empty()).then(|| view! {
                        <span class="badge amber" data-testid="outputs-truncated">
                            {format!("first page only: {}", truncated.get().join(", "))}
                        </span>
                    })}
                </div>
                <div class="panel-body">
                    {move || {
                        let rows = rows.get();
                        if rows.is_empty() {
                            return view! {
                                <Empty message="No output matches these filters.".to_owned()/>
                            }.into_any();
                        }
                        let register = data.get().unwrap_or_default();
                        let groups = grouped_rows(&rows, &filters.group.get(), &register);
                        view! {
                            <table class="table" data-testid="outputs-table">
                                <thead>
                                    <tr>
                                        <th>"Output"</th>
                                        <th>"Type"</th>
                                        <th>"Project"</th>
                                        <th>"Detail"</th>
                                        <th>"State"</th>
                                        <th>"Owner"</th>
                                        <th>"Updated"</th>
                                        <th>""</th>
                                    </tr>
                                </thead>
                                {groups
                                    .into_iter()
                                    .map(|(label, group_rows)| {
                                        let count = group_rows.len();
                                        let body = group_rows
                                            .into_iter()
                                            .map(|row| register_row(row, &register, filters, go))
                                            .collect_view();
                                        view! {
                                            <tbody data-group=label.clone()>
                                                {(!label.is_empty()).then(|| view! {
                                                    <tr class="group-row">
                                                        <th colspan="8">
                                                            <span>{label.clone()}</span>
                                                            <span class="badge" data-testid="outputs-group-count">{count}</span>
                                                        </th>
                                                    </tr>
                                                })}
                                                {body}
                                            </tbody>
                                        }
                                    })
                                    .collect_view()}
                            </table>
                        }.into_any()
                    }}
                </div>
            </section>
            {move || match selected.get() {
                Some(row) => view! { <Detail row=row open_sheet=open_sheet/> }.into_any(),
                None => view! {
                    <section class="panel" data-testid="outputs-detail-empty">
                        <div class="panel-head"><h2>"Detail"</h2></div>
                        <div class="panel-body">
                            <Empty message="Select an output to see its detail.".to_owned()/>
                        </div>
                    </section>
                }.into_any(),
            }}
        </div>
    }
}

// ── detail ────────────────────────────────────────────────────────────────────────────────

#[component]
fn Detail(row: OutputRow, open_sheet: Callback<ActionOpen>) -> impl IntoView {
    match row.kind {
        OutputKind::Document => {
            view! { <DocumentDetail row=row open_sheet=open_sheet/> }.into_any()
        }
        OutputKind::Archimate | OutputKind::Uml | OutputKind::Bpmn => {
            view! { <ModelDetail row=row/> }.into_any()
        }
        OutputKind::Adm => view! { <AdmDetail row=row/> }.into_any(),
        OutputKind::Bdd => {
            let card = row.card_id.clone().unwrap_or_default();
            let applicable = Signal::derive(move || !card.is_empty());
            view! {
                <div class="panel" data-testid="outputs-detail" data-kind="bdd">
                    <div class="panel-head"><h2>"Work package spec"</h2></div>
                    <div class="panel-body">
                        <WorkPackagePanel card_id=row.card_id.clone().unwrap_or_default() applicable=applicable initial=None/>
                    </div>
                </div>
            }.into_any()
        }
    }
}

#[component]
fn DocumentDetail(row: OutputRow, open_sheet: Callback<ActionOpen>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let bump = RwSignal::new(0u32);
    let id = row.id.clone();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = bump.get();
        let client = ctx.client();
        let id = id.clone();
        let preview_granted = ctx.has_action("documents.preview");
        async move {
            let document = client
                .invoke("documents.get", json!({ "id": id }), options())
                .await?
                .output;
            let preview = if preview_granted {
                match client
                    .invoke("documents.preview", json!({ "id": id }), options())
                    .await
                {
                    Ok(invocation) => Some(invocation.output),
                    Err(error) => Some(json!({ "error": error.to_string() })),
                }
            } else {
                None
            };
            Ok::<_, ApiError>((document, preview))
        }
    });
    let retry = Callback::new(move |_| {
        bump.update(|value| *value += 1);
        data.refetch();
    });
    let version = row.version.unwrap_or(0);
    let row_for_binding = row.clone();
    let update_row = row_for_binding.clone();
    let open_for_update = Callback::new(move |_| {
        open_sheet.run(ActionOpen {
            action: "documents.update".to_owned(),
            binding: Some(RecordBinding {
                fields: vec![("id".to_owned(), update_row.id.clone())],
                version: Signal::derive(move || Some(version)),
            }),
        });
    });
    let request_row = row_for_binding.clone();
    let open_for_request = Callback::new(move |_| {
        open_sheet.run(ActionOpen {
            action: "documents.request_publish".to_owned(),
            binding: Some(RecordBinding {
                fields: vec![("id".to_owned(), request_row.id.clone())],
                version: Signal::derive(move || Some(version)),
            }),
        });
    });

    view! {
        <section class="panel" data-testid="outputs-detail" data-kind="document">
            <div class="panel-head">
                <h2>"Document"</h2>
                <span class="badge">{row.kind.short()}</span>
            </div>
            <div class="panel-body">
                <p><strong>{row.title.clone()}</strong></p>
                <p class="muted">
                    {format!(
                        "{} · {} · v{}",
                        row.detail,
                        row.state,
                        row.version.unwrap_or(0)
                    )}
                </p>
                {move || match data.get() {
                    None => view! { <p class="muted">"Reading the document…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok((document, preview))) => {
                        let body = string(&document, "body");
                        let category = string(&document, "category");
                        let publishable = document.get("publishable").and_then(Value::as_bool).unwrap_or(false);
                        let requested = string(&document, "publish_requested_at");
                        view! {
                            <p class="muted">
                                {format!(
                                    "category {} · {} bytes · updated {}",
                                    if category.is_empty() { "—" } else { &category },
                                    document.get("size_bytes").and_then(Value::as_i64).unwrap_or(0),
                                    string(&document, "updated_at"),
                                )}
                            </p>
                            {(!body.is_empty()).then(|| view! {
                                <pre class="code" data-testid="outputs-document-body">{body}</pre>
                            })}
                            {move || preview.clone().map(|preview| {
                                if let Some(error) = preview.get("error").and_then(Value::as_str) {
                                    return view! {
                                        <p class="muted" data-testid="outputs-preview-refused">
                                            {format!("The preview is unavailable: {error}")}
                                        </p>
                                    }.into_any();
                                }
                                let html = string(&preview, "html");
                                let missing = preview.get("missing").and_then(Value::as_array).cloned().unwrap_or_default();
                                view! {
                                    <div data-testid="outputs-preview">
                                        <h3>"Preview"</h3>
                                        <pre class="code">{html}</pre>
                                        {(!missing.is_empty()).then(|| view! {
                                            <p class="muted">
                                                {format!(
                                                    "Missing headings: {}",
                                                    missing.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
                                                )}
                                            </p>
                                        })}
                                    </div>
                                }.into_any()
                            })}
                            <div class="toolbar">
                                {ctx.has_action("documents.update").then(|| view! {
                                    <button class="btn small" data-testid="outputs-document-update" on:click=move |_| open_for_update.run(())>"Update"</button>
                                })}
                                {ctx.has_action("documents.request_publish").then(|| {
                                    let allowed = !publishable && requested.is_empty();
                                    allowed.then(|| view! {
                                        <button class="btn small" data-testid="outputs-document-request" on:click=move |_| open_for_request.run(())>"Request publish"</button>
                                    })
                                })}
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </section>
    }
}

#[component]
fn ModelDetail(row: OutputRow) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let model_id = row.id.clone();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let model_id = model_id.clone();
        async move {
            let model = client
                .invoke("models.get", json!({ "id": model_id }), options())
                .await?
                .output;
            let views = if ctx.has_action("model_views.list") {
                client
                    .invoke(
                        "model_views.list",
                        json!({ "model_id": model_id }),
                        options(),
                    )
                    .await
                    .map(|invocation| items(&invocation.output))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            Ok::<_, ApiError>((model, views))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let selected_view = RwSignal::new(Option::<String>::None);
    Effect::new(move |_| {
        if let Some(Ok((_, views))) = data.get()
            && selected_view.get_untracked().is_none()
            && let Some(first) = views.first()
        {
            selected_view.set(Some(string(first, "id")));
        }
    });
    let link = format!("/design/models/{}", row.id);

    view! {
        <section class="panel" data-testid="outputs-detail" data-kind=row.kind.key()>
            <div class="panel-head">
                <h2>{row.kind.short()}</h2>
                <a class="e-project-link" href=link>"Open in Models ↗"</a>
            </div>
            <div class="panel-body">
                <p><strong>{row.title.clone()}</strong></p>
                <p class="muted">{format!("{} · {} · v{}", row.detail, row.state, row.version.unwrap_or(0))}</p>
                {move || match data.get() {
                    None => view! { <p class="muted">"Reading the model…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok((_, views))) => {
                        if views.is_empty() {
                            view! {
                                <Empty message="This model has no view, so there is no diagram to draw. Open it in Models to add one.".to_owned()/>
                            }.into_any()
                        } else {
                            view! {
                                <Diagram model_id=row.id.clone() selected=selected_view/>
                            }.into_any()
                        }
                    }
                }}
            </div>
        </section>
    }
}

#[component]
fn AdmDetail(row: OutputRow) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let id = row.id.clone();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let id = id.clone();
        async move {
            let artifact = client
                .invoke("architecture.artifacts_get", json!({ "id": id }), options())
                .await?
                .output;
            let entries = if ctx.has_action("architecture.artifacts_entries") {
                client
                    .invoke(
                        "architecture.artifacts_entries",
                        json!({ "id": id }),
                        options(),
                    )
                    .await
                    .map(|invocation| items(&invocation.output))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            Ok::<_, ApiError>((artifact, entries))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    view! {
        <section class="panel" data-testid="outputs-detail" data-kind="adm">
            <div class="panel-head"><h2>"ADM artefact"</h2></div>
            <div class="panel-body">
                <p><strong>{row.title.clone()}</strong></p>
                <p class="muted">{format!("{} · {}", row.detail, row.state)}</p>
                {move || match data.get() {
                    None => view! { <p class="muted">"Reading the artefact…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok((artifact, entries))) => view! {
                        <dl class="kv">
                            <dt>"Purpose"</dt><dd>{string(&artifact, "purpose")}</dd>
                            <dt>"Scope"</dt><dd>{string(&artifact, "scope")}</dd>
                            <dt>"Change initiative"</dt><dd>{string(&artifact, "change_initiative")}</dd>
                        </dl>
                        {if entries.is_empty() {
                            view! { <Empty message="This artefact stores no catalogue or matrix entries.".to_owned()/> }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="outputs-adm-entries">
                                    <thead><tr><th>"Axis A"</th><th>"Axis B"</th><th>"Value"</th></tr></thead>
                                    <tbody>
                                        {entries.into_iter().map(|entry| view! {
                                            <tr>
                                                <td>{string(&entry, "axis_a")}</td>
                                                <td>{string(&entry, "axis_b")}</td>
                                                <td>{string(&entry, "value")}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }}
                    }.into_any(),
                }}
            </div>
        </section>
    }
}

// ── matrix ────────────────────────────────────────────────────────────────────────────────

#[component]
fn MatrixTab(data: Signal<Option<Register>>, filters: Filters, go: Callback<()>) -> impl IntoView {
    let rows = Signal::derive(move || {
        data.get().map(|register| {
            let programme = filters.programme.get();
            let project = filters.project.get();
            let projects: Vec<ProjectOut> = register
                .projects
                .into_iter()
                .filter(|project_row| {
                    programme.is_empty()
                        || project_row.programme_id.as_deref() == Some(programme.as_str())
                })
                .filter(|project_row| project.is_empty() || project_row.id == project)
                .collect();
            let cells = matrix(&register.rows);
            (projects, cells)
        })
    });

    view! {
        <section class="panel" data-testid="outputs-matrix">
            <div class="panel-head">
                <h2>"Project × type"</h2>
                <span class="badge">{move || rows.get().map(|(projects, _)| projects.len()).unwrap_or(0)}</span>
            </div>
            <div class="panel-body">
                {move || match rows.get() {
                    None => view! { <p class="muted">"Reading the matrix…"</p> }.into_any(),
                    Some((projects, _)) if projects.is_empty() => view! {
                        <Empty message="No project is in this scope.".to_owned()/>
                    }.into_any(),
                    Some((projects, cells)) => view! {
                        <table class="table" data-testid="outputs-matrix-table">
                            <thead>
                                <tr>
                                    <th>"Project"</th>
                                    {OutputKind::ALL.into_iter().map(|kind| view! {
                                        <th>{kind.label()}</th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {projects.into_iter().map(|project| {
                                    let cells = cells.clone();
                                    let open_project = project.id.clone();
                                    view! {
                                        <tr>
                                            <td><strong>{format!("{} · {}", project.key, project.name)}</strong></td>
                                            {OutputKind::ALL.into_iter().map(|kind| {
                                                let cell = cells.get(&(project.id.clone(), kind)).copied().unwrap_or_default();
                                                let project_id = open_project.clone();
                                                let title = if cell.total == 0 {
                                                    "—".to_owned()
                                                } else {
                                                    format!("{} · {} open", cell.total, cell.open)
                                                };
                                                view! {
                                                    <td>
                                                        <button
                                                            class="btn small"
                                                            data-testid="outputs-matrix-cell"
                                                            data-project=project_id.clone()
                                                            data-kind=kind.key()
                                                            disabled=cell.total == 0
                                                            on:click=move |_| {
                                                                filters.project.set(project_id.clone());
                                                                filters.kind.set(kind.key().to_owned());
                                                                filters.view.set("register".to_owned());
                                                                filters.doc.set(String::new());
                                                                go.run(());
                                                            }
                                                        >
                                                            {title}
                                                        </button>
                                                    </td>
                                                }
                                            }).collect_view()}
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }}
            </div>
        </section>
    }
}

// ── coverage ──────────────────────────────────────────────────────────────────────────────

#[component]
fn CoverageTab(
    data: Signal<Option<Register>>,
    filters: Filters,
    go: Callback<()>,
    open_sheet: Callback<ActionOpen>,
) -> impl IntoView {
    let project = Signal::derive(move || {
        let id = filters.project.get();
        data.get().and_then(|register| {
            register
                .projects
                .into_iter()
                .find(|project| project.id == id)
        })
    });
    let rows = Signal::derive(move || {
        let Some(register) = data.get() else {
            return Vec::new();
        };
        match project.get() {
            Some(project) => coverage(&project, &register.rows),
            None => Vec::new(),
        }
    });
    let counts = Signal::derive(move || {
        data.get()
            .map(|register| {
                let programme = filters.programme.get();
                let projects: Vec<ProjectOut> = register
                    .projects
                    .into_iter()
                    .filter(|project| {
                        programme.is_empty()
                            || project.programme_id.as_deref() == Some(programme.as_str())
                    })
                    .collect();
                coverage_counts(&projects, &register.rows)
            })
            .unwrap_or_default()
    });

    view! {
        <section class="panel" data-testid="outputs-coverage">
            <div class="panel-head">
                <h2>"Expected outputs"</h2>
                <span class="badge">
                    {move || match project.get() {
                        Some(_) => "project".to_owned(),
                        None => "programme".to_owned(),
                    }}
                </span>
            </div>
            <div class="panel-body">
                {move || match project.get() {
                    Some(project) => {
                        let expected = expected_categories(&project);
                        if expected.is_empty() {
                            return view! {
                                <Empty message="This project records no expected-output set, so there is nothing to compare.".to_owned()/>
                            }.into_any();
                        }
                        let unit = project.key.clone();
                        let project_id = project.id.clone();
                        view! {
                            <table class="table" data-testid="outputs-coverage-table">
                                <thead><tr><th>"Category"</th><th>"State"</th><th>"Documents"</th><th>""</th></tr></thead>
                                <tbody>
                                    {rows.get().into_iter().map(|row| {
                                        let category = row.category.clone();
                                        let unit = unit.clone();
                                        let project_id = project_id.clone();
                                        let compose = move |_| {
                                            open_sheet.run(ActionOpen {
                                                action: "documents.compose".to_owned(),
                                                binding: Some(RecordBinding {
                                                    fields: vec![
                                                        ("category".to_owned(), category.clone()),
                                                        ("unit".to_owned(), unit.clone()),
                                                        ("project_id".to_owned(), project_id.clone()),
                                                    ],
                                                    version: Signal::derive(|| None),
                                                }),
                                            });
                                        };
                                        view! {
                                            <tr data-testid="outputs-coverage-row" data-category=row.category.clone() data-state=row.state.label()>
                                                <td><strong>{row.category.clone()}</strong></td>
                                                <td><span class=format!("badge {}", row.state.tone())>{row.state.label()}</span></td>
                                                <td>{if row.titles.is_empty() { "—".to_owned() } else { row.titles.join(" · ") }}</td>
                                                <td>
                                                    {(row.state == CoverageState::Missing).then(|| view! {
                                                        <button class="btn small" data-testid="outputs-compose" on:click=compose>
                                                            "Compose"
                                                        </button>
                                                    })}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                    None => {
                        let rows = counts.get();
                        if rows.is_empty() {
                            return view! {
                                <Empty message="No project in this scope records an expected-output set.".to_owned()/>
                            }.into_any();
                        }
                        view! {
                            <table class="table" data-testid="outputs-coverage-programmes">
                                <thead><tr><th>"Project"</th><th>"Expected"</th><th>"Present"</th><th>"Published"</th><th>"Missing"</th></tr></thead>
                                <tbody>
                                    {rows.into_iter().map(|(project_id, count)| {
                                        let label = data.get().map(|register| project_label(&register, &project_id)).unwrap_or_default();
                                        let open_project = project_id.clone();
                                        view! {
                                            <tr data-testid="outputs-coverage-project" data-project=project_id.clone()>
                                                <td>
                                                    <button class="btn small" on:click=move |_| {
                                                        filters.project.set(open_project.clone());
                                                        filters.view.set("coverage".to_owned());
                                                        go.run(());
                                                    }>{label}</button>
                                                </td>
                                                <td>{count.expected}</td>
                                                <td>{count.present}</td>
                                                <td>{count.published}</td>
                                                <td><span class={if count.missing > 0 { "badge red" } else { "badge green" }}>{count.missing}</span></td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                }}
            </div>
        </section>
    }
}

// ── review ────────────────────────────────────────────────────────────────────────────────

/// Where an open item stands against the selected scope: inside it, outside it, or tenant-wide
/// (a row that records no project belongs to every scope, and stays, labelled).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ScopeState {
    In,
    TenantWide,
    Out,
}

#[component]
fn ReviewTab(
    refresh: RwSignal<u32>,
    open_sheet: Callback<ActionOpen>,
    register_data: Signal<Option<Register>>,
    filters: Filters,
    go: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let documents = ctx.has_action("documents.list");
        let reviews = ctx.has_action("review.inbox");
        async move {
            let requests = if documents {
                client
                    .invoke(
                        "documents.list",
                        json!({ "publish_requested": true, "limit": 200 }),
                        options(),
                    )
                    .await
                    .map(|invocation| items(&invocation.output))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let review_items = if reviews {
                client
                    .invoke("review.inbox", json!({}), options())
                    .await
                    .map(|invocation| items(&invocation.output))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            Ok::<_, ApiError>((requests, review_items))
        }
    });
    let retry = Callback::new(move |_| data.refetch());

    // The Open-items view is scope-true: with a programme or project facet selected, a row whose
    // project is outside it is not "open here". A row naming no project stays and is labelled
    // tenant-wide — it genuinely belongs to every scope.
    let scope_ids = Signal::derive(move || {
        let register = register_data.get().unwrap_or_default();
        let project_filter = filters.project.get();
        let programme_filter = filters.programme.get();
        let wp_filter = filters.wp.get();
        // A scope is only judged when its projects are known: a failed register load leaves the
        // rows visible rather than hiding them behind an unverified scope.
        let scoped =
            (!project_filter.is_empty() || !programme_filter.is_empty() || !wp_filter.is_empty())
                && !register.projects.is_empty();
        let ids: HashSet<String> = register
            .projects
            .iter()
            .filter(|project| {
                (project_filter.is_empty() || project.id == project_filter)
                    && (programme_filter.is_empty()
                        || project.programme_id.as_deref() == Some(programme_filter.as_str()))
            })
            .map(|project| project.id.clone())
            .collect();
        (scoped, ids, wp_filter)
    });
    let scope_of = move |row: &Value| -> ScopeState {
        let (scoped, ids, wp) = scope_ids.get();
        if !scoped {
            return ScopeState::In;
        }
        if !wp.is_empty() {
            return match row.get("card_id").and_then(Value::as_str) {
                Some(card) if card == wp => ScopeState::In,
                _ => ScopeState::Out,
            };
        }
        match row.get("project_id").and_then(Value::as_str) {
            Some(project) if !project.is_empty() => {
                if ids.contains(project) {
                    ScopeState::In
                } else {
                    ScopeState::Out
                }
            }
            _ => ScopeState::TenantWide,
        }
    };
    let request_count = move || match data.get() {
        Some(Ok((requests, _))) => requests
            .into_iter()
            .filter(|row| scope_of(row) != ScopeState::Out)
            .count(),
        _ => 0,
    };

    let requests_panel = move || match data.get() {
        None => view! { <p class="muted">"Reading the publish requests…"</p> }.into_any(),
        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
        Some(Ok((requests, _))) => {
            let requests: Vec<Value> = requests
                .into_iter()
                .filter(|row| scope_of(row) != ScopeState::Out)
                .collect();
            if requests.is_empty() {
                return view! {
                    <Empty message="No draft is waiting for review in this scope.".to_owned()/>
                }
                .into_any();
            }
            let rows = requests
                .into_iter()
                .map(|request| {
                    let tenant_wide = scope_of(&request) == ScopeState::TenantWide;
                    let id = string(&request, "id");
                    let version = request.get("version").and_then(Value::as_i64).unwrap_or(0);
                    let title = string(&request, "title");
                    let author = string(&request, "updated_by_name");
                    let requested = string(&request, "publish_requested_at");
                    let publish_id = id.clone();
                    let publish = move |_| {
                        open_sheet.run(ActionOpen {
                            action: "documents.publish".to_owned(),
                            binding: Some(RecordBinding {
                                fields: vec![("id".to_owned(), publish_id.clone())],
                                version: Signal::derive(move || Some(version)),
                            }),
                        });
                    };
                    let return_id = id.clone();
                    let give_back = move |_| {
                        open_sheet.run(ActionOpen {
                            action: "documents.return".to_owned(),
                            binding: Some(RecordBinding {
                                fields: vec![("id".to_owned(), return_id.clone())],
                                version: Signal::derive(move || Some(version)),
                            }),
                        });
                    };
                    let can_publish = ctx.has_action("documents.publish");
                    let can_return = ctx.has_action("documents.return");
                    view! {
                        <tr data-testid="outputs-review-row" data-id=id.clone() data-scope=if tenant_wide { "tenant" } else { "scope" }>
                            <td>
                                <strong>{title}</strong>
                                {tenant_wide.then(|| view! {
                                    <small class="muted">" · tenant-wide"</small>
                                })}
                            </td>
                            <td>{if author.is_empty() { "—".to_owned() } else { author }}</td>
                            <td><small>{requested}</small></td>
                            <td>
                                <div class="toolbar">
                                    {if can_publish {
                                        Some(view! {
                                            <button class="btn small" data-testid="outputs-publish" on:click=publish>
                                                "Publish"
                                            </button>
                                        })
                                    } else {
                                        None
                                    }}
                                    {if can_return {
                                        Some(view! {
                                            <button class="btn small" data-testid="outputs-return" on:click=give_back>
                                                "Return"
                                            </button>
                                        })
                                    } else {
                                        None
                                    }}
                                </div>
                            </td>
                        </tr>
                    }
                })
                .collect_view();
            view! {
                <table class="table" data-testid="outputs-review-table">
                    <thead><tr><th>"Output"</th><th>"Author"</th><th>"Requested"</th><th>"Operate"</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            }.into_any()
        }
    };

    let inbox_panel = move || match data.get() {
        None => view! { <p class="muted">"Reading the review queue…"</p> }.into_any(),
        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
        Some(Ok((_, items))) if items.is_empty() => {
            view! { <Empty message="No run is waiting for review.".to_owned()/> }.into_any()
        }
        Some(Ok((_, items))) => {
            let rows = items
                .into_iter()
                .map(|item| {
                    let id = string(&item, "id");
                    let run = string(&item, "run_id");
                    let requested_by = string(&item, "requested_by");
                    let created = string(&item, "created_at");
                    let dismiss_id = id.clone();
                    let dismiss = move |_| {
                        open_sheet.run(ActionOpen {
                            action: "review.dismiss".to_owned(),
                            binding: Some(RecordBinding {
                                fields: vec![("item_id".to_owned(), dismiss_id.clone())],
                                version: Signal::derive(|| None),
                            }),
                        });
                    };
                    let can_dismiss = ctx.has_action("review.dismiss");
                    let href = format!("/runs/{run}");
                    view! {
                        <tr data-testid="outputs-inbox-row" data-id=id.clone()>
                            <td><a class="e-project-link" href=href>{run.clone()}</a></td>
                            <td><small>{requested_by}</small></td>
                            <td><small>{created}</small></td>
                            <td>
                                {if can_dismiss {
                                    Some(view! {
                                        <button class="btn small" data-testid="outputs-dismiss" on:click=dismiss>
                                            "Dismiss"
                                        </button>
                                    })
                                } else {
                                    None
                                }}
                            </td>
                        </tr>
                    }
                })
                .collect_view();
            view! {
                <table class="table" data-testid="outputs-inbox-table">
                    <thead><tr><th>"Run"</th><th>"Requested by"</th><th>"Queued"</th><th>"Operate"</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            }.into_any()
        }
    };

    // The other half of "what is open here": every unpublished output in the scope, and every
    // expected category its projects have not produced. Both derive from the same register load.
    let open_outputs = Signal::derive(move || {
        register_data
            .get()
            .map(|register| {
                register
                    .rows
                    .into_iter()
                    .filter(|row| row.open)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let missing_rows = Signal::derive(move || {
        let register = register_data.get().unwrap_or_default();
        let project_filter = filters.project.get();
        let programme_filter = filters.programme.get();
        let mut rows: Vec<(String, String)> = Vec::new();
        for project in register.projects.iter().filter(|project| {
            (project_filter.is_empty() || project.id == project_filter)
                && (programme_filter.is_empty()
                    || project.programme_id.as_deref() == Some(programme_filter.as_str()))
        }) {
            for row in coverage(project, &register.all_rows) {
                if row.state == CoverageState::Missing {
                    rows.push((project_label(&register, project.id.as_str()), row.category));
                }
            }
        }
        rows
    });
    let open_selected = Callback::new(move |id: String| {
        filters.doc.set(id);
        filters.view.set("register".to_owned());
        go.run(());
    });
    let to_coverage = Callback::new(move |_: ()| {
        filters.view.set("coverage".to_owned());
        go.run(());
    });

    view! {
        <div class="grid two">
            <section class="panel" data-testid="outputs-review">
                <div class="panel-head">
                    <h2>"Awaiting publication"</h2>
                    <span class="badge">{request_count}</span>
                </div>
                <div class="panel-body">{requests_panel}</div>
            </section>
            <section class="panel" data-testid="outputs-review-inbox">
                <div class="panel-head">
                    <h2>"Needs review"</h2>
                    <span class="badge">
                        {move || data.get().and_then(|value| value.ok()).map(|(_, rows)| rows.len()).unwrap_or(0)}
                    </span>
                </div>
                <div class="panel-body">
                    {move || scope_ids.get().0.then(|| view! {
                        <p class="muted" role="note">
                            "A run review does not record its project in this read, so these items stay tenant-wide."
                        </p>
                    })}
                    {inbox_panel}
                </div>
            </section>
        </div>
        <div class="grid two">
            <section class="panel" data-testid="outputs-open-outputs">
                <div class="panel-head">
                    <h2>"Open outputs"</h2>
                    <span class="badge">{move || open_outputs.get().len()}</span>
                </div>
                <div class="panel-body">
                    {move || {
                        let rows = open_outputs.get();
                        if rows.is_empty() {
                            return view! {
                                <Empty message="No output in this scope is open.".to_owned()/>
                            }.into_any();
                        }
                        let register = register_data.get().unwrap_or_default();
                        view! {
                            <table class="table" data-testid="outputs-open-table">
                                <thead>
                                    <tr>
                                        <th>"Output"</th>
                                        <th>"Type"</th>
                                        <th>"Project"</th>
                                        <th>"State"</th>
                                        <th>""</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let id = row.id.clone();
                                        let open = move |_| open_selected.run(id.clone());
                                        let project = row
                                            .project_id
                                            .as_deref()
                                            .map(|project| project_label(&register, project))
                                            .unwrap_or_else(|| "—".to_owned());
                                        view! {
                                            <tr data-testid="outputs-open-row" data-kind=row.kind.key()>
                                                <td><strong>{row.title.clone()}</strong></td>
                                                <td><span class="badge">{row.kind.short()}</span></td>
                                                <td><small>{project}</small></td>
                                                <td><StatusPill status=row.state.clone()/></td>
                                                <td>
                                                    <button class="btn small" data-testid="outputs-open-goto" on:click=open>
                                                        "Open"
                                                    </button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                </div>
            </section>
            <section class="panel" data-testid="outputs-missing-panel">
                <div class="panel-head">
                    <h2>"Missing expected outputs"</h2>
                    <span class="badge">{move || missing_rows.get().len()}</span>
                    <button class="btn small" on:click=move |_| to_coverage.run(())>"Coverage"</button>
                </div>
                <div class="panel-body">
                    {move || {
                        let rows = missing_rows.get();
                        if rows.is_empty() {
                            return view! {
                                <Empty message="No expected output is missing in this scope.".to_owned()/>
                            }.into_any();
                        }
                        view! {
                            <table class="table" data-testid="outputs-missing-table">
                                <thead>
                                    <tr>
                                        <th>"Project"</th>
                                        <th>"Expected category"</th>
                                        <th>"State"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|(project, category)| view! {
                                        <tr data-testid="outputs-missing-row">
                                            <td><small>{project}</small></td>
                                            <td>{category}</td>
                                            <td><span class="badge red">"missing"</span></td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                </div>
            </section>
        </div>
    }
}

// ── the project workspace's deliverables panel ─────────────────────────────────────────────

/// The register scoped to one project, for the project workspace. One data layer, one row
/// model; the destination at `/outputs` is the full-screen host of the same reads.
#[component]
pub fn ProjectDeliverables(project_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let kind = RwSignal::new(String::new());
    let state = RwSignal::new(String::new());
    let resource_id = project_id.clone();
    let project_id_for_rows = project_id.clone();
    let register = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let project_id = resource_id.clone();
        let caps = Caps {
            programmes: false,
            documents: ctx.has_action("documents.list"),
            models: ctx.has_action("models.list"),
            artifacts: ctx.has_action("architecture.artifacts_list"),
            profile: ctx.has_action("architecture.profile_get"),
            wbs: ctx.has_action("wbs.list"),
        };
        async move {
            let scope = Scope {
                programme: None,
                project: id_or_none(&project_id),
                work_package: None,
            };
            load_register(&client, &caps, &scope, true).await
        }
    });
    let retry = Callback::new(move |_| register.refetch());

    view! {
        <section class="panel" data-testid="project-deliverables">
            <div class="panel-head">
                <h2>"Deliverables"</h2>
                <a class="e-project-link" href=format!("/outputs?project={project_id}")>"Open in Outputs ↗"</a>
            </div>
            <div class="filterbar">
                <label class="field">
                    <span>"Type"</span>
                    <select prop:value=move || kind.get() on:change=move |event| kind.set(event_target_value(&event))>
                        <option value="">"All types"</option>
                        {OutputKind::ALL.into_iter().map(|kind| view! {
                            <option value=kind.key()>{kind.short()}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label class="field">
                    <span>"State"</span>
                    <select prop:value=move || state.get() on:change=move |event| state.set(event_target_value(&event))>
                        <option value="">"Any state"</option>
                        <option value="open">"Open"</option>
                        <option value="published">"Published"</option>
                    </select>
                </label>
            </div>
            <div class="panel-body">
                {move || match register.get() {
                    None => view! { <p class="muted">"Reading the project's outputs…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(data)) => {
                        let expected = expected_outputs_block(&project_id_for_rows, &data);
                        let rows: Vec<OutputRow> = data
                            .rows
                            .into_iter()
                            .filter(|row| kind.get().is_empty() || row.kind.key() == kind.get())
                            .filter(|row| state.get().is_empty() || row.bucket() == state.get())
                            .collect();
                        let table = if rows.is_empty() {
                            view! {
                                <Empty message="No output of this project matches the filters.".to_owned()/>
                            }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="project-deliverables-table">
                                    <thead>
                                        <tr><th>"Output"</th><th>"Type"</th><th>"Detail"</th><th>"State"</th><th>"Updated"</th></tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| view! {
                                            <tr data-kind=row.kind.key() data-open=row.open.to_string()>
                                                <td><strong>{row.title.clone()}</strong></td>
                                                <td><span class=format!("badge {}", row.kind.tone())>{row.kind.short()}</span></td>
                                                <td><small class="muted">{row.detail.clone()}</small></td>
                                                <td><StatusPill status=row.state.clone()/></td>
                                                <td><small>{row.updated_at.clone().unwrap_or_else(|| "—".to_owned())}</small></td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        };
                        view! {
                            <div>
                                {table}
                                {expected}
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </section>
    }
}

/// The project's expected outputs, compared with what exists: the Deliverables tab names each
/// expected category `published`/`present, private`/`missing`, or says the set is empty.
fn expected_outputs_block(project_id: &str, data: &Register) -> AnyView {
    let Some(project) = data
        .projects
        .iter()
        .find(|project| project.id == project_id)
    else {
        return view! { <div></div> }.into_any();
    };
    let categories = coverage(project, &data.rows);
    if categories.is_empty() {
        return view! {
            <div data-testid="project-expected-outputs">
                <h3>"Expected outputs"</h3>
                <p class="muted" data-testid="project-expected-none">
                    "This project records no expected output: meta.expected_outputs and closure_outputs are both empty."
                </p>
            </div>
        }
        .into_any();
    }
    let count = coverage_counts(std::slice::from_ref(project), &data.rows)
        .into_iter()
        .find(|(id, _)| id == &project.id)
        .map(|(_, count)| count);
    let rows = categories
        .iter()
        .map(|row| {
            let state = row.state.label();
            let tone = row.state.tone();
            let titles = if row.titles.is_empty() {
                "—".to_owned()
            } else {
                row.titles.join(", ")
            };
            view! {
                <tr data-testid="project-expected-row" data-category=row.category.clone() data-state=state>
                    <td><strong>{row.category.clone()}</strong></td>
                    <td><span class=format!("badge {tone}")>{state}</span></td>
                    <td><small class="muted">{titles}</small></td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div data-testid="project-expected-outputs">
            <h3>"Expected outputs"</h3>
            {count.map(|count| view! {
                <p class="muted" data-testid="project-expected-counts">
                    {format!(
                        "{} expected · {} present · {} published · {} missing",
                        count.expected, count.present, count.published, count.missing
                    )}
                </p>
            })}
            <table class="table" data-testid="project-expected-table">
                <thead>
                    <tr><th>"Expected category"</th><th>"State"</th><th>"Present as"</th></tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
    .into_any()
}

/// The register scoped to one programme, for the programme workspace. Same data layer, same row
/// model: the programme is a scope facet over the tenant's rows, never a second aggregate read.
#[component]
pub fn ProgrammeDeliverables(programme_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let kind = RwSignal::new(String::new());
    let state = RwSignal::new(String::new());
    let resource_id = programme_id.clone();
    let register = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let programme_id = resource_id.clone();
        let caps = Caps {
            programmes: true,
            documents: ctx.has_action("documents.list"),
            models: ctx.has_action("models.list"),
            artifacts: ctx.has_action("architecture.artifacts_list"),
            profile: ctx.has_action("architecture.profile_get"),
            wbs: ctx.has_action("wbs.list"),
        };
        async move {
            let scope = Scope {
                programme: (!programme_id.is_empty()).then(|| IdName {
                    id: programme_id.clone(),
                    name: String::new(),
                }),
                project: None,
                work_package: None,
            };
            load_register(&client, &caps, &scope, true).await
        }
    });
    let retry = Callback::new(move |_| register.refetch());
    let outputs_href = format!("/outputs?programme={programme_id}");

    view! {
        <section class="panel" data-testid="programme-deliverables">
            <div class="panel-head">
                <h2>"Deliverables"</h2>
                <a class="e-project-link" href=outputs_href>"Open in Outputs ↗"</a>
            </div>
            <div class="filterbar">
                <label class="field">
                    <span>"Type"</span>
                    <select prop:value=move || kind.get() on:change=move |event| kind.set(event_target_value(&event))>
                        <option value="">"All types"</option>
                        {OutputKind::ALL.into_iter().map(|kind| view! {
                            <option value=kind.key()>{kind.short()}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label class="field">
                    <span>"State"</span>
                    <select prop:value=move || state.get() on:change=move |event| state.set(event_target_value(&event))>
                        <option value="">"Any state"</option>
                        <option value="open">"Open"</option>
                        <option value="published">"Published"</option>
                    </select>
                </label>
            </div>
            <div class="panel-body">
                {move || match register.get() {
                    None => view! { <p class="muted">"Reading the programme's outputs…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(data)) => {
                        let rows: Vec<OutputRow> = data
                            .rows
                            .into_iter()
                            .filter(|row| kind.get().is_empty() || row.kind.key() == kind.get())
                            .filter(|row| state.get().is_empty() || row.bucket() == state.get())
                            .collect();
                        if rows.is_empty() {
                            return view! {
                                <Empty message="No output of this programme matches the filters.".to_owned()/>
                            }.into_any();
                        }
                        let projects = data.projects;
                        view! {
                            <table class="table" data-testid="programme-deliverables-table">
                                <thead>
                                    <tr><th>"Output"</th><th>"Type"</th><th>"Project"</th><th>"Detail"</th><th>"State"</th><th>"Updated"</th></tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let project = row
                                            .project_id
                                            .as_deref()
                                            .and_then(|id| projects.iter().find(|project| project.id == id))
                                            .map(|project| project.key.clone())
                                            .unwrap_or_else(|| "—".to_owned());
                                        view! {
                                            <tr data-kind=row.kind.key() data-open=row.open.to_string() data-testid="programme-deliverable-row">
                                                <td><strong>{row.title.clone()}</strong></td>
                                                <td><span class=format!("badge {}", row.kind.tone())>{row.kind.short()}</span></td>
                                                <td><small>{project}</small></td>
                                                <td><small class="muted">{row.detail.clone()}</small></td>
                                                <td><StatusPill status=row.state.clone()/></td>
                                                <td><small>{row.updated_at.clone().unwrap_or_else(|| "—".to_owned())}</small></td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                }}
            </div>
        </section>
    }
}
