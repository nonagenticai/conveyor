//! Tools — the toolkit catalogue, the grants, the call ledger, probes, BYO import, authoring,
//! storage and credential profiles (SPEC_V2 §10.5.2; T18-4, #565; #2733).
//!
//! The screen carries the studio's eight tabs — Toolkits, Bindings & grants, Calls ledger,
//! Probes, BYO import, Tool authoring, Storage and Credential profiles — with `tab=` as the URL
//! facet; an unknown tab opens Toolkits. Reads are T13's `tools.list|get`, `toolkits.list`,
//! `tool_bindings.list`, `tool_calls.list` and `secrets.list`; writes are `tools.probe`,
//! `tools.retire`, `tool_bindings.create|update|retire`, `toolkits.publish|import_openapi|
//! register_mcp` and `tool_authoring.*` (including `draft`). A binding can only narrow its
//! toolkit's effect — a ceiling above it is the server's `403 tool_effect_forbidden`, shown with
//! its code; a failed probe disables the bindings that would serve new runs, and the screen
//! renders that state rather than guessing it. `tools.retire` and `tool_authoring.draft` are
//! offered only when the manifest grants them.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, Client, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, fmt_int, short_id};
use crate::screens::v2_data::{int, read_all_rows, rows, text};
use crate::state::AppCtx;

/// The studio's eight tools tabs, in the order the design shows (`docs/design/v2.js` toolkits).
const TOOLS_TABS: [(&str, &str); 8] = [
    ("toolkits", "Toolkits"),
    ("bindings", "Bindings & grants"),
    ("ledger", "Calls ledger"),
    ("probes", "Probes"),
    ("byo", "BYO import"),
    ("authoring", "Tool authoring"),
    ("storage", "Storage"),
    ("credentials", "Credential profiles"),
];

fn tools_tab(value: &str) -> String {
    if TOOLS_TABS.iter().any(|(key, _)| *key == value) {
        value.to_owned()
    } else {
        "toolkits".to_owned()
    }
}

#[derive(Clone, Debug, Default)]
struct Data {
    tools: Vec<Value>,
    toolkits: Vec<Value>,
    bindings: Vec<Value>,
    calls: Vec<Value>,
    secrets: Vec<Value>,
}

/// Walk every page of one tools-family list action. `tools.list`, `toolkits.list`,
/// `tool_bindings.list` and `tool_calls.list` take the shared page envelope as a nested
/// `page` object (unlike the flattened envelope the other screens use), so the cursor travels
/// as `{"page": {"cursor": …}}`; the shared `read_all_rows` only sets a top-level cursor.
/// A repeated cursor stops the walk instead of looping on a broken page envelope.
async fn read_all_nested_rows(
    client: &Client,
    name: &str,
    mut input: Value,
) -> Result<Vec<Value>, ApiError> {
    const MAX_PAGES: usize = 50;
    if !input.get("page").is_some_and(Value::is_object) {
        input["page"] = json!({});
    }
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..MAX_PAGES {
        match cursor.as_deref() {
            Some(next) if !next.is_empty() => {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                if let Some(page) = input.get_mut("page").and_then(Value::as_object_mut) {
                    page.insert("cursor".to_owned(), Value::String(next.to_owned()));
                }
            }
            _ => {
                if let Some(page) = input.get_mut("page").and_then(Value::as_object_mut) {
                    page.remove("cursor");
                }
            }
        }
        let invocation = client
            .invoke(name, input.clone(), InvokeOptions::default())
            .await?;
        let next = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if next
            .as_deref()
            .is_some_and(|next| !next.is_empty() && seen.contains(next))
        {
            break;
        }
        all.extend(rows(&invocation.output));
        cursor = next;
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}

async fn load(ctx: AppCtx) -> Result<Data, ApiError> {
    let client = ctx.client();
    let mut data = Data::default();
    let page = json!({ "page": { "limit": 200 } });
    if ctx.has_action("tools.list") {
        data.tools = read_all_nested_rows(&client, "tools.list", page.clone()).await?;
    }
    if ctx.has_action("toolkits.list") {
        data.toolkits = read_all_nested_rows(&client, "toolkits.list", page.clone()).await?;
    }
    if ctx.has_action("tool_bindings.list") {
        data.bindings = read_all_nested_rows(&client, "tool_bindings.list", page.clone()).await?;
    }
    if ctx.has_action("tool_calls.list") {
        data.calls = read_all_nested_rows(&client, "tool_calls.list", page.clone()).await?;
    }
    if ctx.has_action("secrets.list") {
        data.secrets = read_all_rows(&client, "secrets.list", json!({})).await?;
    }
    Ok(data)
}

#[derive(Clone, Copy)]
struct Form {
    // probe
    probe_key: RwSignal<String>,
    // bindings
    binding_id: RwSignal<String>,
    job_binding_id: RwSignal<String>,
    run_id: RwSignal<String>,
    toolkit_id: RwSignal<String>,
    ceiling: RwSignal<String>,
    credential: RwSignal<String>,
    rate_limit: RwSignal<String>,
    binding_version: RwSignal<String>,
    enabled: RwSignal<bool>,
    // call one tool through the broker
    call_tool: RwSignal<String>,
    call_run: RwSignal<String>,
    call_input: RwSignal<String>,
    call_result: RwSignal<Option<Value>>,
    call_refusal: RwSignal<Option<String>>,
    // contract lookup
    contract_toolkit: RwSignal<String>,
    contract_tool: RwSignal<String>,
    contract_version: RwSignal<String>,
    // ledger filters
    ledger_run: RwSignal<String>,
    ledger_tool: RwSignal<String>,
    ledger_status: RwSignal<String>,
    // bring your own
    key: RwSignal<String>,
    title: RwSignal<String>,
    service: RwSignal<String>,
    base_url: RwSignal<String>,
    document: RwSignal<String>,
    mcp_url: RwSignal<String>,
    draft_id: RwSignal<String>,
    promote_toolkit: RwSignal<String>,
    decision: RwSignal<String>,
    note: RwSignal<String>,
    // retirement (tools.retire)
    retire_key: RwSignal<String>,
    retire_version: RwSignal<String>,
    retire_window: RwSignal<String>,
    retire_decision: RwSignal<String>,
    // draft (tool_authoring.draft)
    draft_operations: RwSignal<String>,
}

impl Form {
    fn new() -> Self {
        Self {
            probe_key: RwSignal::new(String::new()),
            binding_id: RwSignal::new(String::new()),
            job_binding_id: RwSignal::new(String::new()),
            run_id: RwSignal::new(String::new()),
            toolkit_id: RwSignal::new(String::new()),
            ceiling: RwSignal::new("read".to_owned()),
            credential: RwSignal::new(String::new()),
            rate_limit: RwSignal::new(String::new()),
            binding_version: RwSignal::new(String::new()),
            enabled: RwSignal::new(true),
            call_tool: RwSignal::new(String::new()),
            call_run: RwSignal::new(String::new()),
            call_input: RwSignal::new("{}".to_owned()),
            call_result: RwSignal::new(None),
            call_refusal: RwSignal::new(None),
            contract_toolkit: RwSignal::new(String::new()),
            contract_tool: RwSignal::new(String::new()),
            contract_version: RwSignal::new(String::new()),
            ledger_run: RwSignal::new(String::new()),
            ledger_tool: RwSignal::new(String::new()),
            ledger_status: RwSignal::new(String::new()),
            key: RwSignal::new(String::new()),
            title: RwSignal::new(String::new()),
            service: RwSignal::new(String::new()),
            base_url: RwSignal::new(String::new()),
            document: RwSignal::new("{\n  \"openapi\": \"3.1.0\"\n}".to_owned()),
            mcp_url: RwSignal::new(String::new()),
            draft_id: RwSignal::new(String::new()),
            promote_toolkit: RwSignal::new(String::new()),
            decision: RwSignal::new("approve".to_owned()),
            note: RwSignal::new(String::new()),
            retire_key: RwSignal::new(String::new()),
            retire_version: RwSignal::new(String::new()),
            retire_window: RwSignal::new(String::new()),
            retire_decision: RwSignal::new(String::new()),
            draft_operations: RwSignal::new("[]".to_owned()),
        }
    }
}

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

fn area_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|area| area.value())
        .unwrap_or_default()
}

fn select_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}

fn error_text(error: &ApiError) -> String {
    match error {
        ApiError::Invalid { detail, errors } if !errors.is_empty() => {
            let fields: Vec<String> = errors
                .iter()
                .map(|error| format!("{}: {} [{}]", error.field, error.detail, error.code))
                .collect();
            format!("{detail} · {}", fields.join(" · "))
        }
        other => other.to_string(),
    }
}

/// The engine's typed refusal, with the status it answered and its own sentence unchanged.
///
/// The call panel invokes through `Client::invoke_refusal`, which keeps the problem document's
/// `request_id` and field errors at every status, so a 4xx refusal shows its id exactly as a
/// 5xx does. The screen never paraphrases the sentence.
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
        ApiError::Network(detail) => detail.clone(),
    }
}

fn run(
    ctx: AppCtx,
    action: &'static str,
    input: Value,
    notice: RwSignal<Option<String>>,
    ok: impl FnOnce(Value) + 'static,
    done: &'static str,
) {
    leptos::task::spawn_local(async move {
        match ctx.invoke(action, input, InvokeOptions::default()).await {
            Ok(invocation) => {
                notice.set(Some(done.to_owned()));
                ok(invocation.output);
            }
            Err(error) => notice.set(Some(format!("{action} refused: {}", error_text(&error)))),
        }
    });
}

fn parse_object(field: &str, text: &str, notice: RwSignal<Option<String>>) -> Option<Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(value) if value.is_object() => Some(value),
        Ok(_) => {
            notice.set(Some(format!("{field} must be a JSON object")));
            None
        }
        Err(error) => {
            notice.set(Some(format!("{field} is not JSON: {error}")));
            None
        }
    }
}

#[component]
pub fn Tools() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let tab = RwSignal::new(tools_tab(&initial.get("tab").unwrap_or_default()));
    // The URL is the state in both directions: a deep link or the back button sets the tab, and
    // a tab click mirrors itself into `?tab=`.
    Effect::new(move |_| {
        let query_now = query.get();
        let requested = tools_tab(&query_now.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    Effect::new(move |_| {
        let tab_now = tab.get();
        let query_now = query.get_untracked();
        let current = tools_tab(&query_now.get("tab").unwrap_or_default());
        if current == tab_now {
            return;
        }
        let target = format!("/tools?tab={tab_now}");
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let notice = RwSignal::new(Option::<String>::None);
    let probe = RwSignal::new(Option::<Value>::None);
    let contract = RwSignal::new(Option::<Value>::None);
    let response = RwSignal::new(Option::<Value>::None);
    let ledger = RwSignal::new(Option::<Vec<Value>>::None);
    let form = Form::new();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let refresh = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="tools-title">
            {move || {
                if !ctx.has_action("tools.list") {
                    return view! {
                        <Planned
                            title="Tools is planned".to_owned()
                            detail="tools.list is not in this role's manifest; the screen appears when T13 lands.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="tools-title">"Tools"</h1>
                            <p class="muted">
                                "the governed tool estate: toolkits and probes, bindings and effect ceilings, the call ledger, BYO import, tool authoring, the MinIO storage adapter and credential profiles."
                            </p>
                        </div>
                        <div class="filterbar">
                            <button class="btn" on:click=move |_| refresh.run(())>"Refresh"</button>
                        </div>
                    </header>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="tools-notice">{message}</p>
                    })}
                    <nav class="tabs" role="tablist" aria-label="Tools tabs" data-testid="tools-tabs">
                        {TOOLS_TABS.into_iter().map(|(key, label)| view! {
                            <button
                                type="button"
                                class="tab"
                                role="tab"
                                class:selected=move || tab.get() == key
                                aria-selected=move || (tab.get() == key).to_string()
                                data-testid=format!("tools-tab-{key}")
                                on:click=move |_| tab.set(key.to_owned())
                            >
                                {label}
                            </button>
                        }).collect_view()}
                    </nav>
                    {move || match data.get() {
                        None => view! { <p class="muted">"Reading the tool surface…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=refresh/> }.into_any(),
                        Some(Ok(loaded)) => match tab.get().as_str() {
                            "bindings" => bindings_panel(loaded, form, ctx, notice, refresh),
                            "ledger" => ledger_panel(loaded, form, ctx, notice, ledger),
                            "probes" => probes_panel(loaded, form, ctx, notice, probe, refresh),
                            "byo" => byo_panel(form, ctx, notice, response),
                            "authoring" => authoring_panel(form, ctx, notice, response),
                            "storage" => storage_panel(),
                            "credentials" => credentials_panel(loaded, ctx),
                            _ => toolkits_panel(loaded, form, ctx, notice, refresh, contract, response),
                        },
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

fn catalogue_panel(
    data: Data,
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    contract: RwSignal<Option<Value>>,
) -> AnyView {
    let lookup = move |_event: web_sys::MouseEvent| {
        let toolkit = form.contract_toolkit.get().trim().to_owned();
        let tool = form.contract_tool.get().trim().to_owned();
        if toolkit.is_empty() || tool.is_empty() {
            notice.set(Some(
                "A contract lookup needs the toolkit and the tool key".to_owned(),
            ));
            return;
        }
        let mut payload = json!({ "toolkit": toolkit, "tool": tool });
        let version = form.contract_version.get().trim().to_owned();
        if !version.is_empty() {
            match version.parse::<i64>() {
                Ok(version) => payload["toolkit_version"] = json!(version),
                Err(_) => {
                    notice.set(Some("The toolkit version is not a number".to_owned()));
                    return;
                }
            }
        }
        run(
            ctx,
            "tools.get",
            payload,
            notice,
            move |output| contract.set(Some(output)),
            "Contract read.",
        );
    };

    // One call through the broker. The tool is `<toolkit>.<operation>` from the catalogue row
    // (never a hardcoded name); the run's binding is what authorises it. A JSON parse failure is
    // a local error and no invocation is made; a refusal is shown as the engine answered it.
    let call = move |_event: web_sys::MouseEvent| {
        let tool = form.call_tool.get().trim().to_owned();
        let run_id = form.call_run.get().trim().to_owned();
        if tool.is_empty() || run_id.is_empty() {
            notice.set(Some(
                "A call needs the tool name and the run it is made for".to_owned(),
            ));
            return;
        }
        let input = match serde_json::from_str::<Value>(&form.call_input.get()) {
            Ok(value) => value,
            Err(error) => {
                notice.set(Some(format!("The tool input is not JSON: {error}")));
                return;
            }
        };
        form.call_result.set(None);
        form.call_refusal.set(None);
        let payload = json!({ "run_id": run_id, "tool": tool, "input": input });
        leptos::task::spawn_local(async move {
            match ctx.client().invoke_refusal("tools.call", payload).await {
                Ok(invocation) => {
                    notice.set(Some(format!(
                        "tools.call answered · request {}",
                        invocation
                            .request_id
                            .clone()
                            .unwrap_or_else(|| "—".to_owned())
                    )));
                    form.call_result.set(Some(invocation.output));
                }
                Err(error) => {
                    form.call_refusal.set(Some(refusal_text(&error)));
                    notice.set(Some(
                        "tools.call refused; the engine's answer is below.".to_owned(),
                    ));
                }
            }
        });
    };

    // The call panel is a control on `tools.call`: absent from the manifest, it is not rendered.
    let call_panel = if ctx.has_action("tools.call") {
        view! {
            <section class="panel" style="margin-top:12px" data-testid="tools-call">
                <div class="ph"><span>"Call a tool"</span><span class="muted">"tools.call · the run's binding authorises the tool"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Tool (toolkit.operation)"</span>
                        <input class="inp" aria-label="Call tool" prop:value=move || form.call_tool.get()
                            on:input=move |event| form.call_tool.set(input_value(&event))/></label>
                    <label class="field"><span>"Run id"</span>
                        <input class="inp" aria-label="Call run" prop:value=move || form.call_run.get()
                            on:input=move |event| form.call_run.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Tool input (JSON)"</span>
                    <textarea class="inp" rows="5" aria-label="Call input" prop:value=move || form.call_input.get()
                        on:input=move |event| form.call_input.set(area_value(&event))></textarea></label>
                <button class="btn primary" on:click=call>"Call"</button>
                {move || form.call_refusal.get().map(|text| view! {
                    <p class="notice" role="alert" data-testid="tools-call-refusal">{text}</p>
                })}
                {move || form.call_result.get().map(|out| view! {
                    <pre class="log" data-testid="tools-call-output">{serde_json::to_string_pretty(&out).unwrap_or_default()}</pre>
                })}
                <p class="muted">
                    "The call resolves the run's grant, validates the input against the pinned tool's closed schema and writes one ledger row per call; a refusal is the broker's own, with its code."
                </p>
            </section>
        }
        .into_any()
    } else {
        ().into_any()
    };

    view! {
        <div style="margin-top:12px">
            {if data.tools.is_empty() {
                view! { <Empty message="No published tool in this tenant; toolkits.publish imports the embedded manifests and the BYO import tab registers a new source.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="tools-catalogue">
                            <thead><tr><th>"Toolkit"</th><th class="n">"Version"</th><th>"Tool"</th><th>"Effect"</th><th>"Idempotency"</th><th>"Status"</th><th>"Summary"</th><th></th></tr></thead>
                            <tbody>
                                {data.tools.iter().map(|row| {
                                    let toolkit = text(row, "toolkit");
                                    let tool = text(row, "tool");
                                    // The canonical name the broker resolves: `<toolkit>.<operation>`.
                                    let calls_name = format!("{toolkit}.{tool}");
                                    let prefill = calls_name.clone();
                                    view! {
                                        <tr>
                                            <td class="mono">{toolkit.clone()}</td>
                                            <td class="n">{int(row, "toolkit_version").to_string()}</td>
                                            <td class="mono">{tool}</td>
                                            <td><StatusPill status=text(row, "effect")/></td>
                                            <td>{text(row, "idempotency")}</td>
                                            <td><StatusPill status=text(row, "status")/></td>
                                            <td class="muted">{text(row, "summary")}</td>
                                            <td><button class="btn small" data-tool=calls_name.clone() aria-label=format!("Use {calls_name}") on:click=move |_| {
                                                form.call_tool.set(prefill.clone());
                                                form.call_result.set(None);
                                                form.call_refusal.set(None);
                                            }>"Use"</button></td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
            {call_panel}
            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"One tool's contract"</span><span class="muted">"the closed schemas the broker enforces"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Toolkit"</span>
                        <input class="inp" aria-label="Contract toolkit" prop:value=move || form.contract_toolkit.get()
                            on:input=move |event| form.contract_toolkit.set(input_value(&event))/></label>
                    <label class="field"><span>"Tool"</span>
                        <input class="inp" aria-label="Contract tool" prop:value=move || form.contract_tool.get()
                            on:input=move |event| form.contract_tool.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Version (optional; newest published when empty)"</span>
                    <input class="inp" aria-label="Contract version" prop:value=move || form.contract_version.get()
                        on:input=move |event| form.contract_version.set(input_value(&event))/></label>
                <button class="btn small" on:click=lookup>"Read the contract"</button>
                {move || contract.get().map(|tool| view! {
                    <div data-testid="tool-contract">
                        <dl class="kv">
                            <dt>"Tool"</dt><dd class="mono">{format!("{}@{} · {}", text(&tool, "toolkit"), int(&tool, "toolkit_version"), text(&tool, "tool"))}</dd>
                            <dt>"Effect"</dt><dd><StatusPill status=text(&tool, "effect")/></dd>
                            <dt>"Idempotency"</dt><dd>{text(&tool, "idempotency")}</dd>
                        </dl>
                        <div class="ph"><span>"Input schema"</span></div>
                        <pre class="log">{serde_json::to_string_pretty(tool.get("input_schema").unwrap_or(&Value::Null)).unwrap_or_default()}</pre>
                        <div class="ph"><span>"Output schema"</span></div>
                        <pre class="log">{serde_json::to_string_pretty(tool.get("output_schema").unwrap_or(&Value::Null)).unwrap_or_default()}</pre>
                    </div>
                })}
            </section>
        </div>
    }
    .into_any()
}

fn toolkits_panel(
    data: Data,
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
    contract: RwSignal<Option<Value>>,
    response: RwSignal<Option<Value>>,
) -> AnyView {
    let publish = move |_event: web_sys::MouseEvent| {
        run(
            ctx,
            "toolkits.publish",
            json!({}),
            notice,
            move |_| refresh.run(()),
            "The embedded manifests are published.",
        );
    };
    let retire = move |_event: web_sys::MouseEvent| {
        let toolkit_key = form.retire_key.get().trim().to_owned();
        let decision_ref = form.retire_decision.get().trim().to_owned();
        if toolkit_key.is_empty() || decision_ref.is_empty() {
            notice.set(Some(
                "Retiring needs the toolkit key and a published owner decision id".to_owned(),
            ));
            return;
        }
        let mut payload = json!({ "toolkit_key": toolkit_key, "decision_ref": decision_ref });
        let version = form.retire_version.get().trim().to_owned();
        if !version.is_empty() {
            match version.parse::<i64>() {
                Ok(version) => payload["toolkit_version"] = json!(version),
                Err(_) => {
                    notice.set(Some("The retire version is not a number".to_owned()));
                    return;
                }
            }
        }
        let window = form.retire_window.get().trim().to_owned();
        if !window.is_empty() {
            match window.parse::<i64>() {
                Ok(days) => payload["window_days"] = json!(days),
                Err(_) => {
                    notice.set(Some("The retire window is not a number".to_owned()));
                    return;
                }
            }
        }
        run(
            ctx,
            "tools.retire",
            payload,
            notice,
            move |output| {
                response.set(Some(output));
                refresh.run(());
            },
            "Toolkit retired.",
        );
    };

    let catalogue = catalogue_panel(data.clone(), form, ctx, notice, contract);
    let retire_control = if ctx.has_action("tools.retire") {
        view! {
            <section class="panel" data-testid="tools-retire" style="margin-top:12px">
                <div class="ph">
                    <span>"Retire a zero-use toolkit"</span>
                    <span class="muted">"tools.retire · a published owner decision authorises it"</span>
                </div>
                <div class="grid-2">
                    <label class="field"><span>"Toolkit key"</span>
                        <input class="inp" aria-label="Retire toolkit key" prop:value=move || form.retire_key.get()
                            on:input=move |event| form.retire_key.set(input_value(&event))/></label>
                    <label class="field"><span>"Toolkit version (optional; latest when empty)"</span>
                        <input class="inp" aria-label="Retire toolkit version" prop:value=move || form.retire_version.get()
                            on:input=move |event| form.retire_version.set(input_value(&event))/></label>
                </div>
                <div class="grid-2">
                    <label class="field"><span>"Window days (optional; 1..=365, default 30)"</span>
                        <input class="inp" aria-label="Retire window days" prop:value=move || form.retire_window.get()
                            on:input=move |event| form.retire_window.set(input_value(&event))/></label>
                    <label class="field"><span>"Owner decision id (published decision document, uuid)"</span>
                        <input class="inp" aria-label="Retire decision ref" prop:value=move || form.retire_decision.get()
                            on:input=move |event| form.retire_decision.set(input_value(&event))/></label>
                </div>
                <button class="btn small" on:click=retire>"Retire the toolkit"</button>
                {move || response.get().map(|out| view! {
                    <pre class="log" data-testid="tools-retire-output">{serde_json::to_string_pretty(&out).unwrap_or_default()}</pre>
                })}
                <p class="muted">
                    "Retirement is an owner act: the toolkit's tools must have zero calls in the window, and the decision_ref names a published decision document in this tenant. The version is immutable and never patched in place."
                </p>
            </section>
        }
        .into_any()
    } else {
        view! {
            <p class="muted" role="note" data-testid="tools-retire-gate">
                "tools.retire is not in this role's manifest; the retirement control is not offered."
            </p>
        }
        .into_any()
    };

    view! {
        <div style="margin-top:12px">
            {catalogue}
            <div class="filterbar" style="margin-top:12px">
                <button class="btn small" on:click=publish>"Publish the embedded manifests"</button>
            </div>
            <div class="tiles">
                <div class="tile"><div class="tk">"Toolkits"</div><div class="tv">{fmt_int(data.toolkits.len() as i64)}</div><div class="td">"versions returned"</div></div>
            </div>
            <div class="tablewrap">
                <table class="table">
                    <thead><tr><th>"Toolkit"</th><th class="n">"Version"</th><th>"Service"</th><th>"Title"</th><th>"Status"</th><th>"Auth"</th></tr></thead>
                    <tbody>
                        {data.toolkits.iter().map(|row| view! {
                            <tr>
                                <td class="mono">{text(row, "key")}</td>
                                <td class="n">{int(row, "toolkit_version").to_string()}</td>
                                <td class="mono">{text(row, "service")}</td>
                                <td>{text(row, "title")}</td>
                                <td><StatusPill status=text(row, "status")/></td>
                                <td>{text(row, "auth_adapter")}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
            {retire_control}
        </div>
    }
    .into_any()
}

fn probes_panel(
    data: Data,
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    probe: RwSignal<Option<Value>>,
    refresh: Callback<()>,
) -> AnyView {
    let probe_one = move |_event: web_sys::MouseEvent| {
        let key = form.probe_key.get().trim().to_owned();
        let payload = if key.is_empty() {
            json!({ "dry_run": false })
        } else {
            json!({ "toolkit": key, "dry_run": false })
        };
        run(
            ctx,
            "tools.probe",
            payload,
            notice,
            move |output| {
                probe.set(Some(output));
                // The probe can disable or restore bindings; the grants table must show it.
                refresh.run(());
            },
            "Probe finished.",
        );
    };
    // One probe per toolkit row: the panel above probes one/all by typed key; the row control
    // is the same `tools.probe` measured for the row's own key, with no web-side tool list.
    let probe_tool = Callback::new(move |key: String| {
        form.probe_key.set(key.clone());
        run(
            ctx,
            "tools.probe",
            json!({ "toolkit": key, "dry_run": false }),
            notice,
            move |output| {
                probe.set(Some(output));
                refresh.run(());
            },
            "Probe finished.",
        );
    });
    let disabled = data
        .bindings
        .iter()
        .filter(|row| row.get("enabled").and_then(Value::as_bool) == Some(false))
        .count();

    view! {
        <div style="margin-top:12px">
            <div class="filterbar">
                <label class="filter"><span>"Probe one toolkit (empty = every published toolkit)"</span>
                    <input class="inp" aria-label="Probe toolkit" prop:value=move || form.probe_key.get()
                        on:input=move |event| form.probe_key.set(input_value(&event))/></label>
                <button class="btn small" on:click=probe_one>"Probe"</button>
            </div>
            {move || probe.get().map(|out| {
                let toolkits = out.get("toolkits").and_then(Value::as_array).cloned().unwrap_or_default();
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="tools-probe">
                            <thead><tr><th>"Toolkit"</th><th class="n">"Version"</th><th>"Service"</th><th>"Probe"</th><th class="n">"HTTP"</th><th class="n">"Latency"</th><th class="n">"Disabled"</th><th class="n">"Restored"</th><th>"Detail"</th></tr></thead>
                            <tbody>
                                {toolkits.into_iter().map(|row| view! {
                                    <tr>
                                        <td class="mono">{text(&row, "key")}</td>
                                        <td class="n">{int(&row, "toolkit_version").to_string()}</td>
                                        <td class="mono">{text(&row, "service")}</td>
                                        <td><StatusPill status=text(&row, "probe")/></td>
                                        <td class="n">{int(&row, "http_status").to_string()}</td>
                                        <td class="n">{format!("{} ms", int(&row, "latency_ms"))}</td>
                                        <td class="n">{int(&row, "bindings_disabled").to_string()}</td>
                                        <td class="n">{int(&row, "bindings_restored").to_string()}</td>
                                        <td class="muted">{text(&row, "detail")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
            })}
            <p class="muted">
                "A failed probe disables the bindings that would serve NEW runs (`409 tool_not_ready` at the call); a run already past the broker's resolution finishes. A later green probe restores only the bindings a probe disabled."
            </p>
            <div class="tiles">
                <div class="tile"><div class="tk">"Toolkits"</div><div class="tv">{fmt_int(data.toolkits.len() as i64)}</div><div class="td">"versions returned"</div></div>
                <div class="tile"><div class="tk">"Disabled grants"</div><div class="tv">{fmt_int(disabled as i64)}</div><div class="td">"unbound for new runs"</div></div>
            </div>
            <div class="tablewrap">
                <table class="table">
                    <thead><tr><th>"Toolkit"</th><th class="n">"Version"</th><th>"Service"</th><th>"Title"</th><th>"Status"</th><th>"Auth"</th><th></th></tr></thead>
                    <tbody>
                        {data.toolkits.iter().map(|row| {
                            let key = text(row, "key");
                            let probe_key = key.clone();
                            view! {
                                <tr>
                                    <td class="mono">{key.clone()}</td>
                                    <td class="n">{int(row, "toolkit_version").to_string()}</td>
                                    <td class="mono">{text(row, "service")}</td>
                                    <td>{text(row, "title")}</td>
                                    <td><StatusPill status=text(row, "status")/></td>
                                    <td>{text(row, "auth_adapter")}</td>
                                    <td><button class="btn small" data-probe=key.clone() aria-label=format!("Probe {key}") on:click=move |_| probe_tool.run(probe_key.clone())>"Probe"</button></td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
            <p class="muted">
                "Every published tool has a tools.probe (read-only). A probe failure unbinds the tool from new runs; in-flight runs finish. A schema-drift signature opens a kata, not a silent retry. A tool with zero calls over one programme cycle is flagged and retired (P10) on the Toolkits tab."
            </p>
        </div>
    }
    .into_any()
}

fn bindings_panel(
    data: Data,
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
) -> AnyView {
    let create = move |_event: web_sys::MouseEvent| {
        let toolkit_id = form.toolkit_id.get().trim().to_owned();
        let job = form.job_binding_id.get().trim().to_owned();
        let run_id = form.run_id.get().trim().to_owned();
        if toolkit_id.is_empty()
            || (job.is_empty() && run_id.is_empty())
            || (!job.is_empty() && !run_id.is_empty())
        {
            notice.set(Some(
                "A grant needs one toolkit id and exactly one of a job binding or a run".to_owned(),
            ));
            return;
        }
        let mut payload = json!({
            "toolkit_id": toolkit_id,
            "effect_ceiling": form.ceiling.get(),
        });
        if !job.is_empty() {
            payload["job_binding_id"] = Value::String(job);
        }
        if !run_id.is_empty() {
            payload["run_id"] = Value::String(run_id);
        }
        let credential = form.credential.get().trim().to_owned();
        if !credential.is_empty() {
            payload["credential_alias"] = Value::String(credential);
        }
        let rate = form.rate_limit.get().trim().to_owned();
        if !rate.is_empty() {
            match rate.parse::<i32>() {
                Ok(rate) => payload["rate_limit_per_min"] = json!(rate),
                Err(_) => {
                    notice.set(Some("The rate limit is not a number".to_owned()));
                    return;
                }
            }
        }
        run(
            ctx,
            "tool_bindings.create",
            payload,
            notice,
            move |_| refresh.run(()),
            "Grant saved.",
        );
    };
    let update = move |_event: web_sys::MouseEvent| {
        let id = form.binding_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the grant to update".to_owned()));
            return;
        }
        let mut payload = json!({ "id": id, "effect_ceiling": form.ceiling.get(), "enabled": form.enabled.get() });
        let credential = form.credential.get().trim().to_owned();
        payload["credential_alias"] = Value::String(credential);
        let version = form.binding_version.get().trim().to_owned();
        let options = match version.parse::<i64>() {
            Ok(version) => InvokeOptions {
                if_match: Some(version),
                ..InvokeOptions::default()
            },
            Err(_) => InvokeOptions::default(),
        };
        leptos::task::spawn_local(async move {
            match ctx.invoke("tool_bindings.update", payload, options).await {
                Ok(_) => {
                    notice.set(Some("Grant updated; it can only narrow.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(format!(
                    "tool_bindings.update refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };
    let retire = move |_event: web_sys::MouseEvent| {
        let id = form.binding_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the grant to retire".to_owned()));
            return;
        }
        // Retire is versioned (CONTRACT §3): the If-Match is the version Select filled.
        let version = form.binding_version.get().trim().to_owned();
        let options = match version.parse::<i64>() {
            Ok(version) => InvokeOptions {
                if_match: Some(version),
                ..InvokeOptions::default()
            },
            Err(_) => {
                notice.set(Some(
                    "Retiring needs the grant's version — select its row first".to_owned(),
                ));
                return;
            }
        };
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("tool_bindings.retire", json!({ "id": id }), options)
                .await
            {
                Ok(_) => {
                    notice.set(Some("Grant retired.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(format!(
                    "tool_bindings.retire refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="tools-bindings">
                <div class="ph"><span>"Grants"</span><span class="muted">"a job or run, one toolkit, a ceiling"</span></div>
                {if data.bindings.is_empty() {
                    view! { <Empty message="No grant in this tenant; a binding names exactly one job binding or run and one published toolkit version.".to_owned()/> }.into_any()
                } else {
                    view! {
                        <div class="tablewrap">
                            <table class="table">
                                <thead><tr><th>"Grant"</th><th>"Job binding"</th><th>"Run"</th><th class="n">"Toolkit"</th><th>"Ceiling"</th><th>"Credential"</th><th>"Enabled"</th><th class="n">"Version"</th><th></th></tr></thead>
                                <tbody>
                                    {data.bindings.iter().map(|row| {
                                        let enabled = row.get("enabled").and_then(Value::as_bool).unwrap_or(false);
                                        let full_id = row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                                        // The full id addresses the row: `short_id` is the first eight
                                        // characters of a UUIDv7, which only change about every 65 s, so
                                        // two grants created in one window share the visible prefix.
                                        let row_id = full_id.clone();
                                        let row_version = row.get("version").and_then(Value::as_i64).unwrap_or(0);
                                        // Selecting the row loads its own values, so an update of one
                                        // field cannot silently narrow the ceiling or clear the
                                        // credential (an empty alias clears it by contract).
                                        let row_ceiling = row.get("effect_ceiling").and_then(Value::as_str).unwrap_or("read").to_owned();
                                        let row_credential = row.get("credential_alias").and_then(Value::as_str).unwrap_or("").to_owned();
                                        view! {
                                            <tr data-grant-id=row_id>
                                                <td class="mono">{short_id(row.get("id").and_then(Value::as_str))}</td>
                                                <td class="mono">{short_id(row.get("job_binding_id").and_then(Value::as_str))}</td>
                                                <td class="mono">{short_id(row.get("run_id").and_then(Value::as_str))}</td>
                                                <td class="n">{short_id(row.get("toolkit_id").and_then(Value::as_str))}</td>
                                                <td><StatusPill status=text(row, "effect_ceiling")/></td>
                                                <td class="mono">{text(row, "credential_alias")}</td>
                                                <td><StatusPill status=(if enabled { "active" } else { "disabled" }).to_owned()/></td>
                                                <td class="n">{int(row, "version").to_string()}</td>
                                                <td><button class="btn small" on:click=move |_| {
                                                    form.binding_id.set(full_id.clone());
                                                    form.binding_version.set(row_version.to_string());
                                                    form.ceiling.set(row_ceiling.clone());
                                                    form.credential.set(row_credential.clone());
                                                }>"Select"</button></td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
                <p class="muted">
                    "A grant disabled here (or by a failed probe) is unbound for new runs; an in-flight run already past the broker's resolution is not touched."
                </p>
            </section>
            <section class="panel">
                <div class="ph"><span>"Create a grant"</span><span class="muted">"the ceiling may only narrow the toolkit's effect"</span></div>
                <label class="field"><span>"Toolkit id"</span>
                    <input class="inp" aria-label="Toolkit id" prop:value=move || form.toolkit_id.get()
                        on:input=move |event| form.toolkit_id.set(input_value(&event))/></label>
                <div class="grid-2">
                    <label class="field"><span>"Job binding id"</span>
                        <input class="inp" aria-label="Job binding id" prop:value=move || form.job_binding_id.get()
                            on:input=move |event| form.job_binding_id.set(input_value(&event))/></label>
                    <label class="field"><span>"Or a run id"</span>
                        <input class="inp" aria-label="Run id" prop:value=move || form.run_id.get()
                            on:input=move |event| form.run_id.set(input_value(&event))/></label>
                </div>
                <div class="grid-2">
                    <label class="field"><span>"Effect ceiling"</span>
                        <select aria-label="Effect ceiling" prop:value=move || form.ceiling.get()
                            on:change=move |event| form.ceiling.set(select_value(&event))>
                            <option value="read">"read"</option>
                            <option value="write">"write"</option>
                            <option value="spend">"spend"</option>
                            <option value="destructive">"destructive"</option>
                        </select></label>
                    <label class="field"><span>"Credential alias"</span>
                        <input class="inp" aria-label="Credential alias" prop:value=move || form.credential.get()
                            on:input=move |event| form.credential.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Rate limit per minute"</span>
                    <input class="inp" aria-label="Rate limit" prop:value=move || form.rate_limit.get()
                        on:input=move |event| form.rate_limit.set(input_value(&event))/></label>
                <button class="btn primary" on:click=create>"Save the binding"</button>
                <p class="muted">
                    "A ceiling above the toolkit's strongest published effect is refused `403 tool_effect_forbidden`, with the code — the form shows it unchanged."
                </p>
                <div class="ph"><span>"Update or retire a grant"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Grant id"</span>
                        <input class="inp" aria-label="Grant id" prop:value=move || form.binding_id.get()
                            on:input=move |event| form.binding_id.set(input_value(&event))/></label>
                    <label class="field"><span>"If-Match version"</span>
                        <input class="inp" aria-label="Grant version" prop:value=move || form.binding_version.get()
                            on:input=move |event| form.binding_version.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Live?"</span>
                    <select aria-label="Grant enabled" prop:value=move || form.enabled.get().to_string()
                        on:change=move |event| form.enabled.set(select_value(&event) == "true")>
                        <option value="true">"live"</option>
                        <option value="false">"disabled"</option>
                    </select></label>
                <div class="filterbar">
                    <button class="btn small" on:click=update>"Update the grant"</button>
                    <button class="btn small" on:click=retire>"Retire the grant"</button>
                </div>
            </section>
        </div>
    }
    .into_any()
}

fn ledger_panel(
    data: Data,
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    ledger: RwSignal<Option<Vec<Value>>>,
) -> AnyView {
    let filter = move |_event: web_sys::MouseEvent| {
        // The action's filters are server-side; Apply re-reads the ledger through the action
        // rather than filtering the loaded page client-side.
        let run_id = form.ledger_run.get().trim().to_owned();
        let tool_id = form.ledger_tool.get().trim().to_owned();
        let status = form.ledger_status.get();
        let mut input = json!({ "page": { "limit": 200 } });
        if !run_id.is_empty() {
            input["run_id"] = Value::String(run_id);
        }
        if !tool_id.is_empty() {
            input["tool_id"] = Value::String(tool_id);
        }
        if !status.is_empty() {
            input["status"] = Value::String(status);
        }
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            match read_all_nested_rows(&client, "tool_calls.list", input).await {
                Ok(rows) => {
                    notice.set(Some(format!("{} call(s) match.", rows.len())));
                    ledger.set(Some(rows));
                }
                Err(error) => notice.set(Some(format!(
                    "tool_calls.list refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };
    let rows = move || ledger.get().unwrap_or_else(|| data.calls.clone());
    view! {
        <div style="margin-top:12px">
            <div class="filterbar">
                <label class="filter"><span>"Run id"</span>
                    <input class="inp" aria-label="Ledger run" prop:value=move || form.ledger_run.get()
                        on:input=move |event| form.ledger_run.set(input_value(&event))/></label>
                <label class="filter"><span>"Tool id"</span>
                    <input class="inp" aria-label="Ledger tool" prop:value=move || form.ledger_tool.get()
                        on:input=move |event| form.ledger_tool.set(input_value(&event))/></label>
                <label class="filter"><span>"Status"</span>
                    <select aria-label="Ledger status" on:change=move |event| form.ledger_status.set(select_value(&event))>
                        <option value="">"All"</option>
                        <option value="ok">"ok"</option>
                        <option value="precondition_failed">"precondition_failed"</option>
                        <option value="check_failed">"check_failed"</option>
                        <option value="pending">"pending"</option>
                        <option value="backend_error">"backend_error"</option>
                    </select></label>
                <button class="btn small" on:click=filter>"Apply"</button>
            </div>
            {move || if rows().is_empty() {
                view! { <Empty message="No tool call in this tenant's ledger; the broker writes one row per call after the destination answers.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="tools-ledger">
                            <thead><tr><th>"Call"</th><th>"Run"</th><th>"Tool"</th><th>"Toolkit"</th><th class="n">"Version"</th><th>"Status"</th><th class="n">"HTTP"</th><th class="n">"Latency"</th></tr></thead>
                            <tbody>
                                {rows().iter().map(|row| view! {
                                    <tr>
                                        <td class="mono">{short_id(row.get("id").and_then(Value::as_str))}</td>
                                        <td class="mono">{short_id(row.get("run_id").and_then(Value::as_str))}</td>
                                        <td class="mono">{text(row, "tool")}</td>
                                        <td class="mono">{text(row, "toolkit")}</td>
                                        <td class="n">{int(row, "toolkit_version").to_string()}</td>
                                        <td><StatusPill status=text(row, "status")/></td>
                                        <td class="n">{int(row, "http_status").to_string()}</td>
                                        <td class="n">{format!("{} ms", int(row, "latency_ms"))}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
            <p class="muted">
                "The ledger is the one row per call: the exact tool version, the run, the HTTP status and the latency. It is also the source of the metering tool roll-up and the zero-use retirement report."
            </p>
        </div>
    }
    .into_any()
}

fn byo_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    response: RwSignal<Option<Value>>,
) -> AnyView {
    let register = move |_event: web_sys::MouseEvent| {
        let key = form.key.get().trim().to_owned();
        let title = form.title.get().trim().to_owned();
        let url = form.mcp_url.get().trim().to_owned();
        if key.is_empty() || title.is_empty() || url.is_empty() {
            notice.set(Some(
                "A remote MCP registration needs its key, title and URL".to_owned(),
            ));
            return;
        }
        run(
            ctx,
            "toolkits.register_mcp",
            json!({ "key": key, "title": title, "url": url }),
            notice,
            move |out| response.set(Some(out)),
            "MCP source registered.",
        );
    };
    let import = move |_event: web_sys::MouseEvent| {
        let key = form.key.get().trim().to_owned();
        let title = form.title.get().trim().to_owned();
        let base_url = form.base_url.get().trim().to_owned();
        if key.is_empty() || title.is_empty() || base_url.is_empty() {
            notice.set(Some(
                "An OpenAPI import needs the key, title and base URL".to_owned(),
            ));
            return;
        }
        let Some(document) = parse_object("The OpenAPI document", &form.document.get(), notice)
        else {
            return;
        };
        let mut payload =
            json!({ "key": key, "title": title, "document": document, "base_url": base_url });
        let service = form.service.get().trim().to_owned();
        if !service.is_empty() {
            payload["service"] = Value::String(service);
        }
        run(
            ctx,
            "toolkits.import_openapi",
            payload,
            notice,
            move |out| response.set(Some(out)),
            "OpenAPI source imported.",
        );
    };
    let draft = move |_event: web_sys::MouseEvent| {
        let key = form.key.get().trim().to_owned();
        let title = form.title.get().trim().to_owned();
        let mcp_url = form.mcp_url.get().trim().to_owned();
        let base_url = form.base_url.get().trim().to_owned();
        let (kind, dest) = if !mcp_url.is_empty() {
            ("mcp", mcp_url)
        } else {
            ("openapi", base_url)
        };
        if key.is_empty() || title.is_empty() || dest.is_empty() {
            notice.set(Some(
                "A draft needs the key, title and a destination (base URL or MCP endpoint)"
                    .to_owned(),
            ));
            return;
        }
        let operations = match serde_json::from_str::<Value>(&form.draft_operations.get()) {
            Ok(Value::Array(items)) => items,
            Ok(_) => {
                notice.set(Some("The draft operations must be a JSON array".to_owned()));
                return;
            }
            Err(error) => {
                notice.set(Some(format!("The draft operations are not JSON: {error}")));
                return;
            }
        };
        let service = form.service.get().trim().to_owned();
        let dest_key = if service.is_empty() {
            key.clone()
        } else {
            service.clone()
        };
        let mut payload = json!({
            "key": key,
            "title": title,
            "source": { "kind": kind, "key": dest_key, "base_url": dest },
            "operations": Value::Array(operations),
        });
        if !service.is_empty() {
            payload["service"] = Value::String(service);
        }
        run(
            ctx,
            "tool_authoring.draft",
            payload,
            notice,
            move |out| response.set(Some(out)),
            "Draft written.",
        );
    };

    let draft_control = if ctx.has_action("tool_authoring.draft") {
        view! {
            <section class="panel" data-testid="tools-draft" style="margin-top:12px">
                <div class="ph">
                    <span>"Import as a draft toolkit"</span>
                    <span class="muted">"tool_authoring.draft · write a draft from explicit operations"</span>
                </div>
                <label class="field"><span>"Draft operations (JSON array of closed-schema operations)"</span>
                    <textarea class="inp" rows="5" aria-label="Draft operations" prop:value=move || form.draft_operations.get()
                        on:input=move |event| form.draft_operations.set(area_value(&event))></textarea></label>
                <button class="btn small" on:click=draft>"Import as a draft toolkit"</button>
                <p class="muted">
                    "A draft carries its source and operations; validation names every finding and publication still requests its gate. The conveyor never executes tenant code."
                </p>
            </section>
        }
        .into_any()
    } else {
        view! {
            <p class="muted" role="note" data-testid="tools-draft-gate">
                "tool_authoring.draft is not in this role's manifest; the draft control is not offered."
            </p>
        }
        .into_any()
    };

    view! {
        <div style="margin-top:12px" data-testid="tools-byo-import">
            <section class="panel" data-testid="tools-byo">
                <div class="ph"><span>"BYO import"</span><span class="muted">"T15 · a tenant may bring two kinds of tool and only two"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Key"</span>
                        <input class="inp" aria-label="BYO key" prop:value=move || form.key.get()
                            on:input=move |event| form.key.set(input_value(&event))/></label>
                    <label class="field"><span>"Title"</span>
                        <input class="inp" aria-label="BYO title" prop:value=move || form.title.get()
                            on:input=move |event| form.title.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Service alias"</span>
                    <input class="inp" aria-label="BYO service" prop:value=move || form.service.get()
                        on:input=move |event| form.service.set(input_value(&event))/></label>
            </section>
            <div class="grid-2">
                <section class="panel" data-testid="tools-byo-openapi">
                    <div class="ph"><span>"OpenAPI toolkit"</span><span class="muted">"Spec → toolkit"</span></div>
                    <dl class="kv">
                        <dt>"Document"</dt><dd>"OpenAPI 3.1"</dd>
                        <dt>"Effect class"</dt><dd>"default read; per operation"</dd>
                        <dt>"Destination"</dt><dd>"tenant-allowlisted base URL"</dd>
                        <dt>"Credential"</dt><dd>"sealed profile by alias"</dd>
                        <dt>"Publication"</dt><dd>"tenant-admin approval + contract test"</dd>
                    </dl>
                    <label class="field"><span>"Base URL (OpenAPI)"</span>
                        <input class="inp" aria-label="BYO base URL" prop:value=move || form.base_url.get()
                            on:input=move |event| form.base_url.set(input_value(&event))/></label>
                    <label class="field"><span>"OpenAPI document (JSON)"</span>
                        <textarea class="inp" rows="5" aria-label="OpenAPI document" prop:value=move || form.document.get()
                            on:input=move |event| form.document.set(area_value(&event))></textarea></label>
                    <button class="btn small" on:click=import>"Import the OpenAPI source"</button>
                </section>
                <section class="panel" data-testid="tools-byo-mcp">
                    <div class="ph"><span>"Remote MCP server"</span><span class="muted">"Service → toolkit"</span></div>
                    <dl class="kv">
                        <dt>"Endpoint"</dt><dd>"streamable-HTTP MCP"</dd>
                        <dt>"Discovery"</dt><dd>"binding-scoped"</dd>
                        <dt>"Exposure"</dt><dd>"only the bound subset"</dd>
                        <dt>"Credential"</dt><dd>"sealed profile by alias"</dd>
                        <dt>"Promotion"</dt><dd>"a kata/development project with platform review"</dd>
                    </dl>
                    <label class="field"><span>"MCP endpoint (streamable HTTP)"</span>
                        <input class="inp" aria-label="BYO MCP URL" prop:value=move || form.mcp_url.get()
                            on:input=move |event| form.mcp_url.set(input_value(&event))/></label>
                    <button class="btn small" on:click=register>"Register the MCP source"</button>
                </section>
            </div>
            <p class="muted">
                "A tenant may bring two kinds of tool and only two: an OpenAPI toolkit and a remote MCP server. Never uploaded code, arbitrary container images, caller-supplied URLs at call time, or a tenant credential in a prompt. The conveyor never executes tenant code."
            </p>
            <p class="muted">
                "A BYO destination is tenant-allowlisted at registration; a binding's effect ceiling narrows only. Promotion to the platform catalogue is never an admin toggle."
            </p>
            {draft_control}
            {move || response.get().map(|out| view! {
                <pre class="log" data-testid="tools-byo-response">{serde_json::to_string_pretty(&out).unwrap_or_default()}</pre>
            })}
        </div>
    }
    .into_any()
}

fn authoring_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    response: RwSignal<Option<Value>>,
) -> AnyView {
    let verb = move |action: &'static str| {
        move |_event: web_sys::MouseEvent| {
            let draft_id = form.draft_id.get().trim().to_owned();
            let payload = match action {
                // Promote names the PUBLISHED tenant toolkit, not the draft (PromoteIn).
                "tool_authoring.promote" => {
                    let toolkit = form.promote_toolkit.get().trim().to_owned();
                    if toolkit.is_empty() {
                        notice.set(Some(
                            "Promote names the published toolkit id, not the draft".to_owned(),
                        ));
                        return;
                    }
                    json!({ "toolkit_id": toolkit })
                }
                _ if draft_id.is_empty() => {
                    notice.set(Some("Name the draft".to_owned()));
                    return;
                }
                "tool_authoring.review" => {
                    json!({ "draft_id": draft_id, "decision": form.decision.get(), "note": form.note.get() })
                }
                "tool_authoring.test" => {
                    json!({ "draft_id": draft_id, "replay": { "operation": form.note.get() } })
                }
                _ => json!({ "draft_id": draft_id }),
            };
            run(
                ctx,
                action,
                payload,
                notice,
                move |out| response.set(Some(out)),
                "Authoring step ran.",
            );
        }
    };

    view! {
        <div style="margin-top:12px">
            <section class="panel" data-testid="tools-authoring">
                <div class="ph"><span>"Three governed generation paths"</span><span class="muted">"draft → validate → test → review → publish → promote"</span></div>
                <div class="tablewrap">
                    <table class="table">
                        <thead><tr><th>"Path"</th><th>"Input"</th></tr></thead>
                        <tbody>
                            <tr><td>"Spec → toolkit"</td><td>"OpenAPI document"</td></tr>
                            <tr><td>"Service → toolkit"</td><td>"scaffold + register"</td></tr>
                            <tr><td>"Missing op → tool request"</td><td>"card → implementation"</td></tr>
                        </tbody>
                    </table>
                </div>
                <div class="tablewrap">
                    <table class="table">
                        <thead><tr><th>"Stage"</th><th>"Control"</th></tr></thead>
                        <tbody>
                            <tr><td>"Draft"</td><td>"governed_asset(kind='tool_draft')"</td></tr>
                            <tr><td>"Validation"</td><td>"schema, effect, egress, credential scope"</td></tr>
                            <tr><td>"Security review"</td><td>"a destructive tool needs a named approver"</td></tr>
                            <tr><td>"Publication"</td><td>"tools.publish · immutable version"</td></tr>
                            <tr><td>"Binding"</td><td>"tool_bindings.create · ceiling narrows"</td></tr>
                        </tbody>
                    </table>
                </div>
                <p class="muted">
                    "A tool cannot be published with wildcard egress, a free-form input schema, or a write effect without an idempotency declaration. The publishing job cannot widen its own effect ceiling."
                </p>
                <p class="muted">
                    "Tool code lives in the conveyor monorepo (D58): a new tool is a crate or service inside the workspace. A legacy Python service stays external and bindable until it is rewritten in Rust."
                </p>
            </section>
            <section class="panel" style="margin-top:12px">
                <div class="ph"><span>"Authoring path"</span><span class="muted">"draft → validate → test → review → publish → promote"</span></div>
                <label class="field"><span>"Draft id (validate, test, review, publish)"</span>
                    <input class="inp" aria-label="Draft id" prop:value=move || form.draft_id.get()
                        on:input=move |event| form.draft_id.set(input_value(&event))/></label>
                <label class="field"><span>"Published toolkit id (promote)"</span>
                    <input class="inp" aria-label="Promote toolkit id" prop:value=move || form.promote_toolkit.get()
                        on:input=move |event| form.promote_toolkit.set(input_value(&event))/></label>
                <label class="field"><span>"Review decision"</span>
                    <select aria-label="Review decision" prop:value=move || form.decision.get()
                        on:change=move |event| form.decision.set(select_value(&event))>
                        <option value="approve">"approve"</option>
                        <option value="reject">"reject"</option>
                    </select></label>
                <label class="field"><span>"Review note / test operation"</span>
                    <input class="inp" aria-label="Authoring note" prop:value=move || form.note.get()
                        on:input=move |event| form.note.set(input_value(&event))/></label>
                <div class="filterbar">
                    <button class="btn small" on:click=verb("tool_authoring.validate")>"Validate"</button>
                    <button class="btn small" on:click=verb("tool_authoring.test")>"Test"</button>
                    <button class="btn small" on:click=verb("tool_authoring.review")>"Review"</button>
                    <button class="btn small" on:click=verb("tools.publish")>"Publish"</button>
                    <button class="btn small" on:click=verb("tool_authoring.promote")>"Promote"</button>
                </div>
                {move || response.get().map(|out| view! {
                    <pre class="log" data-testid="tools-response">{serde_json::to_string_pretty(&out).unwrap_or_default()}</pre>
                })}
                <p class="muted">
                    "The authoring verbs are T15's: a draft carries its operations and closed schemas, validation names every finding, and publication requests its gate rather than self-approving."
                </p>
            </section>
        </div>
    }
    .into_any()
}

fn storage_panel() -> AnyView {
    view! {
        <div style="margin-top:12px" data-testid="tools-storage">
            <section class="panel">
                <div class="ph"><span>"MinIO storage adapter"</span><span class="muted">"D57 · the job-facing object path"</span></div>
                <div class="tablewrap">
                    <table class="table">
                        <thead><tr><th>"Step"</th><th>"Mechanism"</th></tr></thead>
                        <tbody>
                            <tr><td>"Job"</td><td>"asks for bytes"</td></tr>
                            <tr><td>"Adapter"</td><td>"tenant prefix"</td></tr>
                            <tr><td>"MinIO"</td><td>"shared platform"</td></tr>
                            <tr><td>"Read-back"</td><td>"content hash + size"</td></tr>
                        </tbody>
                    </table>
                </div>
                <dl class="kv">
                    <dt>"Prefix"</dt><dd class="mono">"tenant/<tenant_id>/project/run"</dd>
                    <dt>"Encryption"</dt><dd>"server-side"</dd>
                    <dt>"Integrity"</dt><dd>"content hash per object"</dd>
                    <dt>"Cap"</dt><dd>"size cap enforced"</dd>
                    <dt>"Credentials"</dt><dd>"sealed broker profile · a job never sees an S3 key"</dd>
                    <dt>"Bucket admin"</dt><dd>"never a job action"</dd>
                </dl>
                <p class="muted">
                    "The conveyor does not depend on artifact_service or storage-api for its own bytes (D57). They keep serving their existing consumers; the conveyor keeps no compatibility shim by default."
                </p>
                <p class="muted">
                    "Artifacts written by a run are tenant-separated and hashed; the run inspector links the object, never an S3 credential. The job-facing object actions are storage.put and storage.get; the tenant comes from the session and the key starts tenant/<tenant>/."
                </p>
            </section>
        </div>
    }
    .into_any()
}

fn credentials_panel(data: Data, ctx: AppCtx) -> AnyView {
    let granted = ctx.has_action("secrets.list");
    view! {
        <div style="margin-top:12px" data-testid="tools-credentials">
            <section class="panel">
                <div class="ph">
                    <span>"Credential profiles"</span>
                    <span class="muted">"metadata only · no action reveals a value"</span>
                </div>
                {if !granted {
                    view! {
                        <p class="muted" role="note" data-testid="tools-credentials-gate">
                            "secrets.list is not in this role's manifest; credential profiles need it."
                        </p>
                    }.into_any()
                } else if data.secrets.is_empty() {
                    view! {
                        <Empty message="No credential profile in this tenant yet; secrets.create seals a value by name and only metadata is read back.".to_owned()/>
                    }.into_any()
                } else {
                    view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="tools-credentials-table">
                                <thead><tr><th>"Alias"</th><th>"Holder"</th><th>"Sealed secret"</th><th class="n">"Version"</th><th>"Updated"</th></tr></thead>
                                <tbody>
                                    {data.secrets.iter().map(|row| view! {
                                        <tr>
                                            <td class="mono">{text(row, "name")}</td>
                                            <td>{text(row, "scope")}</td>
                                            <td class="mono">{text(row, "key_id")}</td>
                                            <td class="n">{int(row, "version").to_string()}</td>
                                            <td class="muted">{text(row, "updated_at")}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
                <p class="muted">
                    "The broker resolves the credential by alias and injects it into the call. The prompt never carries it and the tool_call row never records it. Only metadata is read back; no action reveals a value."
                </p>
                <p class="muted">
                    "A missing credential is a refusal, never a silent fallback. Tenant BYO tokens live in the conveyor database; deployment configuration holds service base URLs, not secrets."
                </p>
                <p class="muted">
                    "V1's wired names are strata_ingest.token, strata_rag.token and laya.token; the planned services are listed with disabled controls until their consumers exist."
                </p>
            </section>
        </div>
    }
    .into_any()
}
