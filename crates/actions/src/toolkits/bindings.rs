#![forbid(unsafe_code)]
//! `tool_bindings.create|update|retire` — the grant becomes operable (SPEC_V2 §11.4, §11.8;
//! issue #557).
//!
//! A binding is tenant-scoped and names exactly one target: a durable job binding, a single run,
//! or an agent (whose every run the grant follows). It
//! pins one published toolkit version and narrows that toolkit's effect with a ceiling. The
//! ceiling can only narrow: `create` refuses a ceiling above the strongest effect the toolkit
//! publishes, and `update` refuses a ceiling above the current one. The broker checks the same
//! rank again at the call, so the action is not the only guard.
//!
//! A `credential_alias` is a promise that the toolkit's calls use exactly that sealed secret. A
//! toolkit whose tools run inside this service cannot keep it, so naming an alias there is refused
//! here (`422`, field `credential_alias`); the engine refuses the call again for a row that
//! already carries one.
//!
//! `update` and `retire` require `If-Match` (or `_version`). A stale precondition is `412` with
//! the current representation, the repository-wide CONTRACT §3 rule — not the `409` the issue's
//! first draft named.

use conveyor_store as store;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::bound_credential;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{Effect, FieldError};
use crate::views::{Page, PageIn};

/// `tool_bindings.create`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct BindingCreateIn {
    /// The durable job binding this grant belongs to. Exactly one of this, `run_id` and
    /// `capability_agent_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
    /// The one-off run this grant belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The agent whose every run this grant follows (a project-kind run names no job binding).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// The published toolkit version to pin. Exactly one of this and `toolkit_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit_id: Option<Uuid>,
    /// The toolkit's callable prefix; the latest published version is pinned unless
    /// `toolkit_version` names one. Exactly one of this and `toolkit_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit_key: Option<String>,
    /// The semantic version to pin with `toolkit_key`; absent = the latest published version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit_version: Option<i64>,
    /// The effect ceiling (default `read`); it may not exceed the toolkit's strongest tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_ceiling: Option<String>,
    /// The sealed credential alias the broker resolves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_alias: Option<String>,
    /// The per-minute rate limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_min: Option<i32>,
    /// The Kubernetes namespace this grant binds its cluster-destination tools to (T7, #958).
    /// Required to call a tool the `ops` toolkit publishes: the broker takes the namespace from
    /// here, not from the call, and refuses a call that names another one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
}

/// `tool_bindings.update`'s input. Absent fields keep their stored value; an empty credential
/// alias clears it.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct BindingUpdateIn {
    /// The binding to update.
    pub id: Uuid,
    /// The new ceiling; it may only narrow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_ceiling: Option<String>,
    /// The new credential alias; the empty string clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_alias: Option<String>,
    /// Clear the credential alias (the lane's explicit form; mutually exclusive with a
    /// non-empty `credential_alias`).
    #[serde(default)]
    pub clear_credential_alias: bool,
    /// The new per-minute rate limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_min: Option<i32>,
    /// Whether the grant is live.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

/// `tool_bindings.retire`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct BindingRetireIn {
    /// The binding to retire.
    pub id: Uuid,
}

/// One binding, as the actions return it.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct BindingOut {
    /// The row.
    pub id: Uuid,
    /// The durable job binding, when this is a job grant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
    /// The one-off run, when this is a run grant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The agent, when this grant follows every run the agent executes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// The pinned toolkit version.
    pub toolkit_id: Uuid,
    /// The toolkit's callable prefix.
    pub toolkit_key: String,
    /// The toolkit's semantic version.
    pub toolkit_version: i64,
    /// The effect ceiling.
    pub effect_ceiling: String,
    /// The sealed credential alias.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_alias: Option<String>,
    /// The per-minute rate limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_min: Option<i32>,
    /// Whether the grant is live.
    pub enabled: bool,
    /// The If-Match version.
    pub version: i64,
}

fn invalid(field: &str, code: &str, detail: String) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail,
    }])
}

fn out(row: &store::tool::BindingRow) -> BindingOut {
    BindingOut {
        id: row.id,
        job_binding_id: row.job_binding_id,
        run_id: row.run_id,
        capability_agent_id: row.capability_agent_id,
        toolkit_id: row.toolkit_id,
        toolkit_key: row.toolkit_key.clone(),
        toolkit_version: row.toolkit_version,
        effect_ceiling: row.effect_ceiling.clone(),
        credential_alias: row.credential_alias.clone(),
        rate_limit_per_min: row.rate_limit_per_min,
        enabled: row.enabled,
        version: row.version,
    }
}

/// The current representation a stale `If-Match` returns (CONTRACT §3).
fn current(row: &store::tool::BindingRow) -> Value {
    json!({
        "id": row.id,
        "job_binding_id": row.job_binding_id,
        "run_id": row.run_id,
        "capability_agent_id": row.capability_agent_id,
        "toolkit_id": row.toolkit_id,
        "effect_ceiling": row.effect_ceiling,
        "credential_alias": row.credential_alias,
        "rate_limit_per_min": row.rate_limit_per_min,
        "enabled": row.enabled,
        "version": row.version,
    })
}

/// Refuse an alias that a tool of the toolkit would ignore.
///
/// A tool whose action this binary does not know is left to the call, which refuses it.
fn require_alias_is_carried(
    toolkit_key: &str,
    tools: &[store::tool::ToolRow],
    alias: &str,
) -> Result<(), ActionError> {
    let ignoring = tools.iter().find(|tool| {
        crate::registry()
            .get(&tool.handler_action)
            .is_some_and(|spec| !bound_credential::carries_alias(&spec.handler))
    });
    match ignoring {
        Some(tool) => Err(invalid(
            "credential_alias",
            bound_credential::NOT_CARRIED,
            format!(
                "the {toolkit_key} toolkit cannot use the credential {alias:?}: {}. Bind it \
                 without credential_alias",
                bound_credential::not_carried_reason(&tool.handler_action)
            ),
        )),
        None => Ok(()),
    }
}

/// The expected row version, or the `412` the contract requires.
fn expected_version(ctx: &HandlerCtx, current: Value) -> Result<i64, ActionError> {
    crate::board::require_precondition_with(ctx, ctx.action, current)?;
    ctx.version.ok_or_else(ActionError::internal)
}

#[crate::action(
    name = "tool_bindings.create",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_bindings_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingCreateIn,
) -> Result<BindingOut, ActionError> {
    let targets = [
        input.job_binding_id.is_some(),
        input.run_id.is_some(),
        input.capability_agent_id.is_some(),
    ]
    .into_iter()
    .filter(|named| *named)
    .count();
    if targets != 1 {
        return Err(invalid(
            "job_binding_id",
            "one_target",
            "name exactly one of job_binding_id, run_id or capability_agent_id".to_owned(),
        ));
    }
    if let Some(agent_id) = input.capability_agent_id {
        // The binding is durable: a misspelt or foreign agent must be a 404, not a 500 from the
        // foreign key at INSERT.
        store::capability::get_agent_tx(&mut *tx, ctx.tenant, agent_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "tool_bindings.create: read the capability agent");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("capability agent"))?;
    }
    if let Some(rate) = input.rate_limit_per_min
        && rate <= 0
    {
        return Err(invalid(
            "rate_limit_per_min",
            "range",
            "the rate limit must be positive".to_owned(),
        ));
    }
    if input.toolkit_id.is_some() && input.toolkit_version.is_some() {
        return Err(invalid(
            "toolkit_version",
            "toolkit_id",
            "toolkit_version pins a toolkit_key; drop it when toolkit_id names the version"
                .to_owned(),
        ));
    }
    let toolkit = match (input.toolkit_id, input.toolkit_key.as_deref()) {
        (Some(id), None) => store::tool::toolkit_by_id(&mut *tx, ctx.tenant, id).await,
        (None, Some(key)) => match input.toolkit_version {
            Some(version) => {
                store::tool::toolkit_by_key_version(&mut *tx, ctx.tenant, key, version).await
            }
            None => store::tool::latest_toolkit(&mut *tx, ctx.tenant, key).await,
        },
        (Some(_), Some(_)) | (None, None) => {
            return Err(invalid(
                "toolkit",
                "one_toolkit",
                "name exactly one of toolkit_id or toolkit_key".to_owned(),
            ));
        }
    }
    .map_err(|error| {
        tracing::error!(%error, "tool_bindings.create: read the toolkit");
        ActionError::internal()
    })?
    .ok_or_else(|| ActionError::resource_not_found("toolkit"))?;
    if toolkit.status != "published" {
        // A toolkit that exists but is not published is a conflict, not a miss: the caller
        // named a real key and the reason it cannot bind is its lifecycle state.
        return Err(ActionError::new(
            409,
            "toolkit_not_published",
            "the toolkit is not published".to_owned(),
        ));
    }
    let tools = store::tool::tools_of(&mut *tx, ctx.tenant, toolkit.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tool_bindings.create: read the toolkit's tools");
            ActionError::internal()
        })?;
    // The empty string names no credential, as it does in `update`.
    let credential_alias = input
        .credential_alias
        .as_deref()
        .filter(|alias| !alias.is_empty());
    if let Some(alias) = credential_alias {
        require_alias_is_carried(&toolkit.key, &tools, alias)?;
    }
    let strongest = tools
        .iter()
        .filter_map(|tool| Effect::parse(&tool.effect))
        .map(Effect::rank)
        .max()
        .unwrap_or(Effect::Read.rank());
    let ceiling_text = input.effect_ceiling.as_deref().unwrap_or("read");
    let ceiling = Effect::parse(ceiling_text).ok_or_else(|| {
        invalid(
            "effect_ceiling",
            "effect",
            format!("{ceiling_text:?} is not read|write|spend|destructive"),
        )
    })?;
    if ceiling.rank() > strongest {
        // #557 P2.1 names the widened-grant refusal with the effect code the T18 Tools contract
        // and SPEC_V2 §11.4 use at the call: `403 tool_effect_forbidden`. The issue's first
        // draft said 422; the correction is recorded on #557.
        return Err(ActionError::new(
            403,
            "tool_effect_forbidden",
            format!(
                "{ceiling_text:?} is above the toolkit's strongest effect; the binding narrows only"
            ),
        ));
    }
    // T7 (#958): a cluster-destination grant names one Kubernetes namespace. It carries the same
    // DNS-label shape every ops action validates its own input in, because it becomes the path
    // segment the broker substitutes for the caller's namespace.
    let namespace = match input.namespace.as_deref() {
        Some(namespace) => Some(crate::ops::name_of("namespace", namespace)?),
        None => None,
    };
    let row = store::tool::insert_binding(
        &mut *tx,
        ctx.tenant,
        &store::tool::NewBinding {
            job_binding_id: input.job_binding_id,
            run_id: input.run_id,
            capability_agent_id: input.capability_agent_id,
            toolkit_id: toolkit.id,
            effect_ceiling: ceiling.as_str(),
            credential_alias,
            rate_limit_per_min: input.rate_limit_per_min,
            namespace: namespace.as_deref(),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "tool_bindings.create: insert the binding");
        ActionError::internal()
    })?;
    Ok(out(&row))
}

#[crate::action(
    name = "tool_bindings.update",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_bindings_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingUpdateIn,
) -> Result<BindingOut, ActionError> {
    let row = store::tool::binding_by_id(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tool_bindings.update: read the binding");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("tool binding"))?;
    let expected = expected_version(&ctx, current(&row))?;

    let current_ceiling = Effect::parse(&row.effect_ceiling).unwrap_or(Effect::Read);
    let ceiling = match input.effect_ceiling.as_deref() {
        Some(text) => {
            let parsed = Effect::parse(text).ok_or_else(|| {
                invalid(
                    "effect_ceiling",
                    "effect",
                    format!("{text:?} is not read|write|spend|destructive"),
                )
            })?;
            if parsed.rank() > current_ceiling.rank() {
                return Err(ActionError::new(
                    403,
                    "tool_effect_forbidden",
                    format!(
                        "{text:?} is above the current ceiling {:?}; the binding may only narrow",
                        row.effect_ceiling
                    ),
                ));
            }
            parsed
        }
        None => current_ceiling,
    };
    if let Some(rate) = input.rate_limit_per_min
        && rate <= 0
    {
        return Err(invalid(
            "rate_limit_per_min",
            "range",
            "the rate limit must be positive".to_owned(),
        ));
    }
    if input.clear_credential_alias
        && input
            .credential_alias
            .as_deref()
            .is_some_and(|value| !value.is_empty())
    {
        return Err(invalid(
            "credential_alias",
            "one_alias",
            "clear_credential_alias and a non-empty credential_alias are mutually exclusive"
                .to_owned(),
        ));
    }
    let credential = if input.clear_credential_alias {
        None
    } else {
        match input.credential_alias.as_deref() {
            Some("") => None,
            Some(value) => Some(value.to_owned()),
            None => row.credential_alias.clone(),
        }
    };
    // Only a newly named alias is judged: a row that already carries an unusable one can still be
    // disabled or narrowed, and its calls are refused by the engine.
    if let Some(alias) = credential.as_deref()
        && credential != row.credential_alias
    {
        let tools = store::tool::tools_of(&mut *tx, ctx.tenant, row.toolkit_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "tool_bindings.update: read the toolkit's tools");
                ActionError::internal()
            })?;
        require_alias_is_carried(&row.toolkit_key, &tools, alias)?;
    }
    let updated = store::tool::update_binding(
        &mut *tx,
        ctx.tenant,
        row.id,
        expected,
        &store::tool::BindingUpdate {
            effect_ceiling: ceiling.as_str(),
            credential_alias: credential.as_deref(),
            rate_limit_per_min: input.rate_limit_per_min.or(row.rate_limit_per_min),
            enabled: input.enabled.unwrap_or(row.enabled),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "tool_bindings.update: update the binding");
        ActionError::internal()
    })?;
    match updated {
        Some(row) => Ok(out(&row)),
        None => {
            let latest = store::tool::binding_by_id(&mut *tx, ctx.tenant, input.id)
                .await
                .ok()
                .flatten();
            Err(ActionError::precondition_with(
                latest.as_ref().map(current).unwrap_or(Value::Null),
                "the binding changed; re-read it".to_owned(),
            ))
        }
    }
}

#[crate::action(
    name = "tool_bindings.retire",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_bindings_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingRetireIn,
) -> Result<BindingOut, ActionError> {
    let row = store::tool::binding_by_id(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tool_bindings.retire: read the binding");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("tool binding"))?;
    let expected = expected_version(&ctx, current(&row))?;
    let actor = ctx.actor_id.to_string();
    let retired = store::tool::retire_binding(&mut *tx, ctx.tenant, row.id, expected, &actor)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tool_bindings.retire: retire the binding");
            ActionError::internal()
        })?;
    match retired {
        Some(row) => Ok(out(&row)),
        None => {
            let latest = store::tool::binding_by_id(&mut *tx, ctx.tenant, input.id)
                .await
                .ok()
                .flatten();
            Err(ActionError::precondition_with(
                latest.as_ref().map(current).unwrap_or(Value::Null),
                "the binding changed; re-read it".to_owned(),
            ))
        }
    }
}

/// `tool_bindings.list`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct BindingListIn {
    /// Only this durable job binding's grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
    /// Only this run's grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// Only this agent's grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// Only live (`true`) or disabled (`false`) grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The shared pagination envelope: keyset pages of grants newest first.
    #[serde(default)]
    pub page: PageIn,
}

/// One keyset page of grants in the tenant, filtered by the target the caller names.
#[crate::action(
    name = "tool_bindings.list",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tool_bindings_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingListIn,
) -> Result<Page<BindingOut>, ActionError> {
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued".to_owned(),
            )
        })?),
    };
    let mut rows = store::tool::bindings_list(
        &mut *tx,
        ctx.tenant,
        input.job_binding_id,
        input.run_id,
        input.capability_agent_id,
        input.enabled,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "tool_bindings.list: read the grants");
        ActionError::internal()
    })?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.iter().map(out).collect(),
        next_cursor,
    })
}
