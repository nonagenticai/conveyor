//! Audit — one row per action invocation, read through the existing reads (#2377 U2).
//!
//! `audit.list` returns the tenant's audit events (one per action invocation, carrying the actor,
//! the action, the outcome and when it ran). The screen resolves the capability covering the
//! action against `capabilities.list` with the same longest-pattern rule the server uses, reads
//! that capability's effective mode through `authority.autonomy`, takes the action's declared
//! effect from the served manifest (`actions.list`), and shows any cost recorded on the audit
//! row. A cost the row does not carry is shown as `—`, never invented; the tenant's ledger spend
//! is the Spend screen's `billing.rollup` figure.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, age, fmt_int, short_id};
use crate::screens::v2_data::{read_all_rows, rows, text};
use crate::state::AppCtx;

/// The page size of one `audit.list` request. Further pages follow the action's `next_cursor`
/// from an explicit "Load more" click; the screen never walks the whole append-only audit log.
const AUDIT_PAGE: u32 = 100;

#[derive(Clone, Debug)]
struct AuditRow {
    actor: String,
    action: String,
    capability: String,
    mode: String,
    decision: String,
    effect: String,
    cost: String,
    when: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Default)]
struct AuditData {
    rows: Vec<AuditRow>,
    audit_read: bool,
    spend_total: Option<String>,
    spend_error: Option<String>,
    refused: usize,
    /// `next_cursor` from page one, followed only by an explicit "Load more" click.
    next_cursor: Option<String>,
    /// The capability definitions kept so a later page resolves the same capability and mode.
    capabilities: Vec<Value>,
    /// The action effects from the served manifest (or the `actions.list` fallback).
    effects: HashMap<String, String>,
    /// Effective mode per capability id, reused across pages.
    mode_cache: HashMap<String, String>,
}

fn as_timestamp(value: &Value, key: &str) -> Option<DateTime<Utc>> {
    value
        .get(key)
        .cloned()
        .and_then(|raw| serde_json::from_value::<DateTime<Utc>>(raw).ok())
}

fn pattern_literal_len(pattern: &str) -> usize {
    if pattern == "*" {
        0
    } else if let Some(prefix) = pattern.strip_suffix(".*") {
        prefix.len()
    } else {
        pattern.len()
    }
}

fn pattern_matches(pattern: &str, action: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix(".*") {
        return action.len() > prefix.len() + 1
            && action.starts_with(prefix)
            && action.as_bytes().get(prefix.len()) == Some(&b'.');
    }
    if pattern.contains('*') {
        return false;
    }
    pattern == action
}

fn best_pattern<'a>(patterns: &'a [String], action: &str) -> Option<&'a str> {
    let mut best: Option<(&'a str, usize, bool)> = None;
    for pattern in patterns {
        if !pattern_matches(pattern, action) {
            continue;
        }
        let literal_len = pattern_literal_len(pattern);
        let exact = !pattern.contains('*');
        let replace = match best {
            None => true,
            Some((_, best_len, best_exact)) => {
                literal_len > best_len || (literal_len == best_len && exact && !best_exact)
            }
        };
        if replace {
            best = Some((pattern.as_str(), literal_len, exact));
        }
    }
    best.map(|(pattern, _, _)| pattern)
}

/// The longest-pattern capability the server's resolver would pick: active capabilities in code
/// order, equal-length ties keeping the lower code.
fn resolve_capability<'a>(capabilities: &'a [Value], action: &str) -> Option<&'a Value> {
    let mut best: Option<(&'a Value, usize)> = None;
    for capability in capabilities {
        if let Some(status) = capability.get("status").and_then(Value::as_str)
            && status != "active"
        {
            continue;
        }
        let patterns: Vec<String> = capability
            .get("action_patterns")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        if let Some(pattern) = best_pattern(&patterns, action) {
            let literal_len = pattern_literal_len(pattern);
            let replace = match best {
                None => true,
                Some((_, best_len)) => literal_len > best_len,
            };
            if replace {
                best = Some((capability, literal_len));
            }
        }
    }
    best.map(|(capability, _)| capability)
}

fn row_cost(row: &Value) -> String {
    let value = row
        .pointer("/details/cost_usd")
        .or_else(|| row.pointer("/details/cost"));
    match value {
        Some(Value::Number(number)) => number
            .as_f64()
            .map(|cost| format!("${cost:.6}"))
            .unwrap_or_else(|| "—".to_owned()),
        Some(Value::String(raw)) => raw
            .parse::<f64>()
            .map(|cost| format!("${cost:.6}"))
            .unwrap_or_else(|_| raw.clone()),
        _ => "—".to_owned(),
    }
}

fn mode_tone(mode: &str) -> &'static str {
    match mode {
        "automatic" => "ok",
        "approval" => "wait",
        "assist" => "run",
        "prohibited" => "bad",
        _ => "muted",
    }
}

/// Map raw `audit.list` rows into the screen's rows: attribute each action to the capability the
/// server's longest-pattern resolver would pick, read that capability's tenant-effective mode
/// (cached per capability), and take the action's declared effect from the served manifest.
async fn map_rows(
    ctx: AppCtx,
    audit_rows: Vec<Value>,
    capabilities: &[Value],
    effects: &HashMap<String, String>,
    mode_cache: &mut HashMap<String, String>,
) -> (Vec<AuditRow>, usize) {
    let client = ctx.client();
    let mut mapped = Vec::with_capacity(audit_rows.len());
    let mut refused = 0usize;
    for row in audit_rows {
        let action = text(&row, "action");
        let (capability_label, capability_id) = match resolve_capability(capabilities, &action) {
            Some(capability) => (
                format!(
                    "{} ({})",
                    text(capability, "label"),
                    text(capability, "code")
                ),
                capability
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            ),
            None => ("ungoverned".to_owned(), None),
        };
        let mode = match capability_id.as_deref() {
            Some(id) if ctx.has_action("authority.autonomy") => {
                if let Some(cached) = mode_cache.get(id) {
                    cached.clone()
                } else {
                    let mode = match client
                        .invoke(
                            "authority.autonomy",
                            json!({ "capability_id": id }),
                            InvokeOptions::default(),
                        )
                        .await
                    {
                        Ok(invocation) => invocation
                            .output
                            .get("mode")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                            .to_owned(),
                        Err(_) => "unavailable".to_owned(),
                    };
                    mode_cache.insert(id.to_owned(), mode.clone());
                    mode
                }
            }
            _ => "—".to_owned(),
        };
        let decision = text(&row, "status");
        if decision == "refused" {
            refused += 1;
        }
        let actor = format!(
            "{} {}",
            text(&row, "actor_kind"),
            short_id(row.get("actor_id").and_then(Value::as_str))
        );
        let effect = effects
            .get(&action)
            .cloned()
            .unwrap_or_else(|| "—".to_owned());
        let cost = row_cost(&row);
        let when = as_timestamp(&row, "created_at");
        mapped.push(AuditRow {
            actor,
            action,
            capability: capability_label,
            mode,
            decision,
            effect,
            cost,
            when,
        });
    }
    (mapped, refused)
}

async fn load(ctx: AppCtx) -> Result<AuditData, ApiError> {
    let client = ctx.client();
    let mut data = AuditData::default();

    // The manifest already carries every action's effect; fall back to actions.list only when
    // the manifest is not loaded yet.
    let mut effects: HashMap<String, String> = HashMap::new();
    if let Some(manifest) = ctx.manifest.get_untracked() {
        for action in manifest.actions {
            effects.insert(action.name, action.effect);
        }
    } else if ctx.has_action("actions.list")
        && let Ok(invocation) = client
            .invoke("actions.list", json!({}), InvokeOptions::default())
            .await
        && let Some(items) = invocation.output.get("actions").and_then(Value::as_array)
    {
        for entry in items {
            if let (Some(name), Some(effect)) = (
                entry.get("name").and_then(Value::as_str),
                entry.get("effect").and_then(Value::as_str),
            ) {
                effects.insert(name.to_owned(), effect.to_owned());
            }
        }
    }

    let mut capabilities = Vec::new();
    if ctx.has_action("capabilities.list") {
        capabilities = read_all_rows(&client, "capabilities.list", json!({ "limit": 200 })).await?;
    }

    let mut next_cursor = None;
    let mut audit_rows = Vec::new();
    if ctx.has_action("audit.list") {
        // Page one only: a "Load more" click follows `next_cursor` for the next page, so the
        // screen never walks the whole append-only audit log on load.
        let invocation = client
            .invoke(
                "audit.list",
                json!({ "limit": AUDIT_PAGE }),
                InvokeOptions::default(),
            )
            .await?;
        next_cursor = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .filter(|cursor| !cursor.is_empty())
            .map(str::to_owned);
        audit_rows = rows(&invocation.output);
        data.audit_read = true;
    }

    let mut mode_cache: HashMap<String, String> = HashMap::new();
    let (mapped, refused) =
        map_rows(ctx, audit_rows, &capabilities, &effects, &mut mode_cache).await;
    data.rows = mapped;
    data.refused = refused;
    data.next_cursor = next_cursor;
    data.capabilities = capabilities;
    data.effects = effects;
    data.mode_cache = mode_cache;

    if ctx.has_action("billing.summary") {
        match client
            .invoke("billing.summary", json!({}), InvokeOptions::default())
            .await
        {
            Ok(invocation) => {
                if let Some(total) = invocation.output.get("total_usd").and_then(Value::as_f64) {
                    data.spend_total = Some(format!("${total:.6}"));
                }
            }
            Err(error) => data.spend_error = Some(error.to_string()),
        }
    }
    Ok(data)
}

#[component]
pub fn AuditScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());
    // Page one is the resource; every "Load more" page lands in `more` and follows the
    // `next_cursor` of the page before it. A refetch of page one invalidates the appended pages,
    // because the cursor they continued from is gone.
    let more = RwSignal::new(Vec::<AuditRow>::new());
    let cursor = RwSignal::new(None::<String>);
    // Cursors already followed; a repeated cursor stops the walk instead of looping.
    let seen = RwSignal::new(HashSet::<String>::new());
    let load_error = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    // Invalidates an in-flight "Load more" when page one is re-read.
    let generation = RwSignal::new(0u64);
    Effect::new(move |_| {
        match data.get() {
            Some(Ok(payload)) => {
                more.set(Vec::new());
                cursor.set(payload.next_cursor.clone());
                seen.set(HashSet::new());
                load_error.set(None);
                loading.set(false);
                generation.update(|value| *value += 1);
            }
            Some(Err(_)) => {
                // A failed page-one refetch still invalidates any in-flight Load more.
                more.set(Vec::new());
                cursor.set(None);
                seen.set(HashSet::new());
                load_error.set(None);
                loading.set(false);
                generation.update(|value| *value += 1);
            }
            None => {}
        }
    });

    view! {
        <section class="screen" aria-labelledby="audit-title">
            <header class="screen-head">
                <div>
                    <h1 id="audit-title">"Audit"</h1>
                    <p class="muted">
                        "One row per action invocation: actor, capability, effective mode, decision, effect and cost."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading the audit trail…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! {
                    <AuditBody
                        data=data
                        more=more
                        cursor=cursor
                        seen=seen
                        loading=loading
                        load_error=load_error
                        generation=generation
                    />
                }.into_any(),
            }}
        </section>
    }
}

#[component]
fn AuditBody(
    data: AuditData,
    more: RwSignal<Vec<AuditRow>>,
    cursor: RwSignal<Option<String>>,
    seen: RwSignal<HashSet<String>>,
    loading: RwSignal<bool>,
    load_error: RwSignal<Option<String>>,
    generation: RwSignal<u64>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let audit_read = data.audit_read;
    let base_rows = data.rows;
    let base_count = base_rows.len();
    let initially_empty = base_rows.is_empty();
    let base_refused = data.refused;
    let spend_total = data.spend_total;
    let spend_error = data.spend_error;
    // `Copy` handles so the load-more closure stays `Copy` and can be used inside the pager view.
    let capabilities = StoredValue::new(data.capabilities);
    let effects = StoredValue::new(data.effects);
    let mode_cache = RwSignal::new(data.mode_cache);

    // Follow `audit.list`'s own cursor for the next page and append it to the table. A repeated
    // click while a page is in flight is ignored.
    let load_more = move || {
        if loading.get_untracked() {
            return;
        }
        let Some(after) = cursor.get_untracked().filter(|cursor| !cursor.is_empty()) else {
            cursor.set(None);
            return;
        };
        if seen.with_untracked(|set| set.contains(&after)) {
            cursor.set(None);
            return;
        }
        let followed = after.clone();
        let started_at = generation.get_untracked();
        loading.set(true);
        load_error.set(None);
        let capabilities = capabilities.get_value();
        let effects = effects.get_value();
        let mut cached_modes = mode_cache.get_untracked();
        leptos::task::spawn_local(async move {
            let outcome = match ctx
                .invoke(
                    "audit.list",
                    json!({ "limit": AUDIT_PAGE, "cursor": after }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let next = invocation
                        .output
                        .get("next_cursor")
                        .and_then(Value::as_str)
                        .filter(|cursor| !cursor.is_empty())
                        .map(str::to_owned)
                        .filter(|next| next != &followed)
                        .filter(|next| !seen.with_untracked(|set| set.contains(next)));
                    let (mapped, _) = map_rows(
                        ctx,
                        rows(&invocation.output),
                        &capabilities,
                        &effects,
                        &mut cached_modes,
                    )
                    .await;
                    Ok((mapped, next, cached_modes))
                }
                Err(error) => Err(error.to_string()),
            };
            if generation.get_untracked() != started_at {
                return;
            }
            match outcome {
                Ok((mapped, next, cached_modes)) => {
                    // Record the followed cursor only after the page succeeded and the
                    // generation still matches, so a failed or superseded request can be retried
                    // instead of poisoning the fresh page-one `seen` set.
                    seen.update(|set| {
                        set.insert(followed);
                    });
                    more.update(|rows| rows.extend(mapped));
                    cursor.set(next);
                    mode_cache.set(cached_modes);
                }
                Err(message) => load_error.set(Some(message)),
            }
            loading.set(false);
        });
    };

    view! {
        {move || {
            let loaded = base_count + more.get().len();
            let refused = base_refused
                + more.get()
                    .iter()
                    .filter(|row| row.decision == "refused")
                    .count();
            view! {
                <div class="grid-3">
                    <Tile label="Invocations".to_owned() value=fmt_int(loaded as i64) detail="audit rows loaded".to_owned()/>
                    <Tile label="Refused".to_owned() value=fmt_int(refused as i64) detail="status refused".to_owned()/>
                    <Tile
                        label="Ledger spend".to_owned()
                        value=spend_total.clone().unwrap_or_else(|| "—".to_owned())
                        detail="billing.summary (30 d)".to_owned()
                    />
                </div>
            }
        }}
        {spend_error.map(|error| view! {
            <p class="muted">{format!("billing.summary unavailable: {error}")}</p>
        })}
        <section class="panel" data-testid="audit-invocations">
            <div class="ph">
                <span>"Action invocations"</span>
                <span class="muted">"audit.list (one record per invocation, 100 per page)"</span>
            </div>
            {if !audit_read {
                view! { <Empty message="audit.list is not in this role's manifest.".to_owned()/> }.into_any()
            } else if initially_empty {
                view! { <Empty message="No invocation has been recorded in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div style="overflow-x:auto">
                        <table class="table" data-testid="audit-table">
                            <thead>
                                <tr>
                                    <th>"When"</th>
                                    <th>"Actor"</th>
                                    <th>"Capability"</th>
                                    <th>"Mode"</th>
                                    <th>"Decision"</th>
                                    <th>"Effect"</th>
                                    <th>"Cost"</th>
                                    <th>"Action"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let mut all = base_rows.clone();
                                    all.extend(more.get());
                                    all.into_iter().map(|row| {
                                        let mode_class = format!("pill {}", mode_tone(&row.mode));
                                        view! {
                                            <tr>
                                                <td>{age(row.when)}</td>
                                                <td>{row.actor}</td>
                                                <td>{row.capability}</td>
                                                <td><span class=mode_class>{row.mode}</span></td>
                                                <td><StatusPill status=row.decision/></td>
                                                <td><StatusPill status=row.effect/></td>
                                                <td class="num mono">{row.cost}</td>
                                                <td class="mono">{row.action}</td>
                                            </tr>
                                        }
                                    }).collect_view()
                                }}
                            </tbody>
                        </table>
                    </div>
                    <div class="pager">
                        {move || {
                            let shown = base_count + more.get().len();
                            if cursor.get().is_some() {
                                view! {
                                    <span class="muted">{format!("{shown} invocation(s) shown; more on the server")}</span>
                                    <button class="btn small" disabled=move || loading.get() on:click=move |_| load_more()>
                                        "Load more"
                                    </button>
                                }.into_any()
                            } else {
                                view! {
                                    <span class="muted">{format!("{shown} invocation(s) shown; the audit log ends here")}</span>
                                }.into_any()
                            }
                        }}
                    </div>
                    {move || load_error.get().map(|message| view! {
                        <div class="callout bad"><p>{message}</p></div>
                    })}
                }.into_any()
            }}
            <p class="muted">
                "The mode is the capability's tenant-effective authority.autonomy read; the effect is the action's declared effect from the served manifest. A cost is shown when the audit row carries details.cost_usd; a row that carries none shows —. The tenant's money rollup is on the Spend screen."
            </p>
        </section>
    }
}
