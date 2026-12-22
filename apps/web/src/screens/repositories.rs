//! Repositories — connect and manage the tenant's repositories, link one to a project and read
//! its state back from the server (SPEC_V2 §10.5; T18 #3179).
//!
//! The writes are the existing `repositories.create`, `repositories.link`, `repositories.update`,
//! `repositories.unlink` and `repositories.delete` actions; the reads are `repositories.list`,
//! `secrets.list` (to resolve a credential alias to its secret row) and the literal
//! `GET /api/projects` reads. The repository's state is read back, never inferred, and a refusal
//! returned by an action is shown verbatim.

use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel};
use crate::models::ProjectOut;
use crate::screens::v2_data::{int, read_rows, text};
use crate::sheet::{ActionSheet, RecordBinding};
use crate::state::AppCtx;

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

/// A repository reference typed as `owner/name` becomes its clone URL; a full URL is kept.
fn repository_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("git@")
    {
        trimmed.to_owned()
    } else {
        format!(
            "https://github.com/{}.git",
            trimmed.trim_matches('/').trim_end_matches(".git")
        )
    }
}

#[derive(Clone)]
struct RepoSheet {
    action: String,
    binding: Option<RecordBinding>,
}

fn bound_sheet(action: &str, id: &str, version: Option<i64>) -> RepoSheet {
    RepoSheet {
        action: action.to_owned(),
        binding: Some(RecordBinding {
            fields: vec![("id".to_owned(), id.to_owned())],
            version: Signal::derive(move || version),
        }),
    }
}

fn link_sheet(action: &str, project_id: &str, repository_id: &str) -> RepoSheet {
    RepoSheet {
        action: action.to_owned(),
        binding: Some(RecordBinding {
            fields: vec![
                ("project_id".to_owned(), project_id.to_owned()),
                ("repository_id".to_owned(), repository_id.to_owned()),
            ],
            version: Signal::derive(|| None),
        }),
    }
}

#[component]
pub fn RepositoriesScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0u32);
    let notice = RwSignal::new(Option::<String>::None);
    let notice_error = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let sheet = RwSignal::new(Option::<RepoSheet>::None);

    let url = RwSignal::new(String::new());
    let installation = RwSignal::new(String::new());
    let alias = RwSignal::new(String::new());
    let branch = RwSignal::new("main".to_owned());
    let project_id = RwSignal::new(String::new());

    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let repositories = if ctx.has_action("repositories.list") {
                read_rows(&client, "repositories.list", json!({})).await?
            } else {
                Vec::new()
            };
            let projects = client
                .get("/api/projects?limit=200")
                .await
                .ok()
                .and_then(|value| serde_json::from_value::<Page<ProjectOut>>(value).ok())
                .map(|page| page.items)
                .unwrap_or_default();
            Ok::<(Vec<Value>, Vec<ProjectOut>), ApiError>((repositories, projects))
        }
    });

    // The selected project's linked repositories, read from the project's own view.
    let linked = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let project = project_id.get();
        let client = ctx.client();
        async move {
            if project.is_empty() {
                return Ok::<Vec<Value>, ApiError>(Vec::new());
            }
            let value = client
                .get(&format!("/api/projects/{project}"))
                .await
                .map_err(|error| {
                    ApiError::Network(format!("the project's repositories: {error}"))
                })?;
            Ok(value
                .get("repositories")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default())
        }
    });

    Effect::new(move |_| {
        if let Some(Ok((_, projects))) = data.get()
            && project_id.get_untracked().is_empty()
            && let Some(first) = projects.first()
        {
            project_id.set(first.id.clone());
        }
    });

    let retry = Callback::new(move |_| {
        refresh.update(|count| *count += 1);
        data.refetch();
    });
    let refresh_sheet = Callback::new(move |_| refresh.update(|count| *count += 1));

    let on_connect = move |event: web_sys::SubmitEvent| {
        event.prevent_default();
        let raw_url = url.get_untracked().trim().to_owned();
        let install_value = installation.get_untracked().trim().to_owned();
        let alias_value = alias.get_untracked().trim().to_owned();
        let branch_value = branch.get_untracked().trim().to_owned();
        let project_value = project_id.get_untracked().trim().to_owned();
        if raw_url.is_empty() {
            notice_error.set(true);
            notice.set(Some(
                "A repository URL or owner/name is required.".to_owned(),
            ));
            return;
        }
        if project_value.is_empty() {
            notice_error.set(true);
            notice.set(Some(
                "Choose a project to link the repository to.".to_owned(),
            ));
            return;
        }
        let target_url = repository_url(&raw_url);
        let project_label = data
            .get()
            .and_then(|result| result.ok())
            .and_then(|(_, projects)| {
                projects
                    .into_iter()
                    .find(|project| project.id == project_value)
                    .map(|project| project.key)
            })
            .unwrap_or_default();
        let default_branch = if branch_value.is_empty() {
            "main".to_owned()
        } else {
            branch_value
        };
        busy.set(true);
        notice.set(None);
        leptos::task::spawn_local(async move {
            // Resolve the credential alias to the tenant's secret row. A missing alias stays
            // empty so `repositories.create` itself refuses the call (and nothing is created);
            // an unknown alias is sent as typed, so the action refuses rather than linking an
            // uncredentialed repository.
            let credential: Value = if alias_value.is_empty() {
                Value::String(String::new())
            } else if ctx.has_action("secrets.list") {
                match ctx
                    .invoke("secrets.list", json!({}), InvokeOptions::default())
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        items
                            .iter()
                            .find(|row| {
                                row.get("name").and_then(Value::as_str)
                                    == Some(alias_value.as_str())
                            })
                            .and_then(|row| row.get("id").cloned())
                            .unwrap_or_else(|| Value::String(alias_value.clone()))
                    }
                    Err(error) => {
                        notice_error.set(true);
                        notice.set(Some(format!("secrets.list refused: {error}")));
                        busy.set(false);
                        return;
                    }
                }
            } else {
                Value::String(alias_value.clone())
            };

            let mut input = json!({
                "url": target_url.clone(),
                "default_branch": default_branch,
                "credential_secret_id": credential,
            });
            if !install_value.is_empty() {
                input["installation_ref"] = Value::String(install_value);
            }
            match ctx
                .invoke("repositories.create", input, InvokeOptions::default())
                .await
            {
                Err(error) => {
                    notice_error.set(true);
                    notice.set(Some(format!("repositories.create refused: {error}")));
                    refresh.update(|count| *count += 1);
                    busy.set(false);
                    return;
                }
                Ok(invocation) => {
                    let repository_id = invocation
                        .output
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    if repository_id.is_empty() {
                        notice_error.set(true);
                        notice.set(Some(
                            "repositories.create returned no repository id.".to_owned(),
                        ));
                        busy.set(false);
                        return;
                    }
                    match ctx
                        .invoke(
                            "repositories.link",
                            json!({
                                "project_id": project_value.clone(),
                                "repository_id": repository_id,
                                "role": "primary",
                            }),
                            InvokeOptions::default(),
                        )
                        .await
                    {
                        Ok(_) => {
                            notice_error.set(false);
                            let project_text = if project_label.is_empty() {
                                project_value
                            } else {
                                project_label
                            };
                            notice.set(Some(format!(
                                "Connected {target_url} and linked it to project {project_text}."
                            )));
                            url.set(String::new());
                            installation.set(String::new());
                            alias.set(String::new());
                            refresh.update(|count| *count += 1);
                        }
                        Err(error) => {
                            notice_error.set(true);
                            notice.set(Some(format!("repositories.link refused: {error}")));
                            refresh.update(|count| *count += 1);
                        }
                    }
                }
            }
            busy.set(false);
        });
    };

    view! {
        <section class="screen" aria-labelledby="repositories-title">
            <header class="screen-head">
                <div>
                    <h1 id="repositories-title">"Repositories"</h1>
                    <p class="muted">
                        "Connect a repository with its installation reference and credential alias, link it to a project, and read its state back from the server."
                    </p>
                </div>
                <button class="btn" on:click=move |_| refresh.update(|count| *count += 1)>"Refresh"</button>
            </header>
            {move || notice.get().map(|message| {
                if notice_error.get() {
                    view! { <p class="notice" role="alert" data-testid="repositories-notice">{message}</p> }.into_any()
                } else {
                    view! { <p class="notice" role="status" data-testid="repositories-notice">{message}</p> }.into_any()
                }
            })}
            {move || if !ctx.has_action("repositories.list") {
                view! {
                    <p class="muted" role="note" data-testid="repositories-unavailable">
                        "repositories.list is not in this role's manifest, so the repository registry is unavailable."
                    </p>
                }.into_any()
            } else {
                match data.get() {
                    None => view! { <p class="muted">"Reading the repositories…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <ErrorPanel error=error on_retry=retry/>
                    }.into_any(),
                    Some(Ok((repositories, projects))) => {
                        let linked_rows = linked.get().and_then(|result| result.ok()).unwrap_or_default();
                        let linked_ids: Vec<String> = linked_rows
                            .iter()
                            .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                            .collect();
                        let selected_project = project_id.get();
                        let can_update = ctx.has_action("repositories.update");
                        let can_delete = ctx.has_action("repositories.delete");
                        let can_unlink = ctx.has_action("repositories.unlink");
                        let can_create = ctx.has_action("repositories.create");
                        let can_link = ctx.has_action("repositories.link");
                        let rows_view = if repositories.is_empty() {
                            view! {
                                <Empty message="No repository is connected in this tenant yet.".to_owned()/>
                            }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="repositories-table">
                                    <thead>
                                        <tr>
                                            <th>"Repository"</th>
                                            <th>"Provider"</th>
                                            <th>"Branch"</th>
                                            <th>"Installation"</th>
                                            <th>"Probe state"</th>
                                            <th>"Link"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {repositories.into_iter().map(|repository| {
                                            let id = text(&repository, "id");
                                            let repo_url = text(&repository, "url");
                                            let provider = text(&repository, "provider");
                                            let default_branch = text(&repository, "default_branch");
                                            let installation_ref = text(&repository, "installation_ref");
                                            let version = int(&repository, "version");
                                            let credential = repository
                                                .get("credential_secret_id")
                                                .and_then(Value::as_str)
                                                .is_some();
                                            let probe = format!(
                                                "{} · branch {} · credential {} · v{}",
                                                provider,
                                                default_branch,
                                                if credential { "configured" } else { "missing" },
                                                version,
                                            );
                                            let linked_here = linked_ids.contains(&id);
                                            let link_text = if linked_here {
                                                "linked · primary"
                                            } else {
                                                "not linked to this project"
                                            };
                                            let id_update = id.clone();
                                            let id_delete = id.clone();
                                            let id_unlink = id.clone();
                                            let id_attr = id.clone();
                                            let repo_url_attr = repo_url.clone();
                                            let project_for_unlink = selected_project.clone();
                                            view! {
                                                <tr data-testid="repository-row" data-repository=id_attr data-url=repo_url_attr>
                                                    <td class="mono">{repo_url}</td>
                                                    <td>{provider}</td>
                                                    <td>{default_branch}</td>
                                                    <td class="mono">{installation_ref}</td>
                                                    <td data-testid="repository-probe-state">{probe}</td>
                                                    <td data-testid="repository-link-state">{link_text}</td>
                                                    <td>
                                                        <div class="row">
                                                            {can_update.then(move || view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="repository-update"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "repositories.update",
                                                                        &id_update,
                                                                        Some(version),
                                                                    )))
                                                                >
                                                                    "Update"
                                                                </button>
                                                            })}
                                                            {(can_unlink && linked_here && !project_for_unlink.is_empty()).then(move || view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="repository-unlink"
                                                                    on:click=move |_| sheet.set(Some(link_sheet(
                                                                        "repositories.unlink",
                                                                        &project_for_unlink,
                                                                        &id_unlink,
                                                                    )))
                                                                >
                                                                    "Unlink"
                                                                </button>
                                                            })}
                                                            {can_delete.then(move || view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="repository-delete"
                                                                    on:click=move |_| sheet.set(Some(bound_sheet(
                                                                        "repositories.delete",
                                                                        &id_delete,
                                                                        Some(version),
                                                                    )))
                                                                >
                                                                    "Delete"
                                                                </button>
                                                            })}
                                                        </div>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        };
                        view! {
                            {rows_view}
                            {(can_create && can_link).then(move || view! {
                                <form class="panel" data-testid="repository-connect-form" on:submit=on_connect>
                                    <h2>"Connect a repository"</h2>
                                    <div class="formrow">
                                        <label class="field">
                                            <span>"Repository (owner/name or clone URL)"</span>
                                            <input
                                                type="text"
                                                data-testid="repository-url"
                                                placeholder="nonagenticai/conveyor"
                                                prop:value=move || url.get()
                                                on:input=move |event| url.set(input_value(&event))
                                            />
                                        </label>
                                        <label class="field">
                                            <span>"Installation reference"</span>
                                            <input
                                                type="text"
                                                data-testid="repository-installation"
                                                placeholder="the provider installation handle"
                                                prop:value=move || installation.get()
                                                on:input=move |event| installation.set(input_value(&event))
                                            />
                                        </label>
                                    </div>
                                    <div class="formrow">
                                        <label class="field">
                                            <span>"Credential alias (tenant secret name)"</span>
                                            <input
                                                type="text"
                                                data-testid="repository-credential-alias"
                                                placeholder="github-app"
                                                prop:value=move || alias.get()
                                                on:input=move |event| alias.set(input_value(&event))
                                            />
                                        </label>
                                        <label class="field">
                                            <span>"Default branch"</span>
                                            <input
                                                type="text"
                                                data-testid="repository-branch"
                                                prop:value=move || branch.get()
                                                on:input=move |event| branch.set(input_value(&event))
                                            />
                                        </label>
                                        <label class="field">
                                            <span>"Link to project"</span>
                                            <select
                                                data-testid="repository-project"
                                                prop:value=move || project_id.get()
                                                on:change=move |event| project_id.set(event_target_value(&event))
                                            >
                                                <option value="">"Choose a project"</option>
                                                {projects.into_iter().map(|project| view! {
                                                    <option value=project.id.clone()>{format!("{} · {}", project.key, project.name)}</option>
                                                }).collect_view()}
                                            </select>
                                        </label>
                                    </div>
                                    <button
                                        class="btn primary"
                                        type="submit"
                                        data-testid="repository-connect"
                                        disabled=move || busy.get()
                                    >
                                        {move || if busy.get() { "Connecting…" } else { "Connect repository" }}
                                    </button>
                                    <p class="muted">
                                        "A connect without a credential alias is refused by the action and creates no repository or link."
                                    </p>
                                </form>
                            })}
                        }.into_any()
                    }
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
                                on_refresh=Some(refresh_sheet)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}
