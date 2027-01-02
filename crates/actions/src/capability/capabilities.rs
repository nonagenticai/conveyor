#![forbid(unsafe_code)]
//! `capabilities.list` · `.get` · `.bind_knowledge` · `.design` · `.publish`.
//!
//! Reads never widen what a caller may see: every query is tenant-scoped by the store and RLS is
//! forced on all five capability tables, so another tenant's row is a `404`, not a hidden hit.
//!
//! `design` and `publish` carry §10.4's names (#2331): the design writes the same draft
//! `procedures.ingest_sop` writes, and the publish is the §5.6 release — a derived capability's
//! source must be approved and the release carries an approved human approval naming the row,
//! naming the version it covers (the `processes.publish` gate). `create` and `update` refuse
//! `active`; besides this publication only `authoring.publish` sets it, for a new capability it
//! writes from an authored asset, on that asset's own approval by a person. No waiver replaces
//! the approval here: `approval_policies.set` accepts none, and a stored one is not honoured.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store as store;

use crate::board::events::{KNOWLEDGE_BOUND, RawEvent, append_raw_event};
use crate::capability::{
    BindKnowledgeIn, CapabilityCatalogueOut, CapabilityCreateIn, CapabilityDesignIn,
    CapabilityDetailOut, CapabilityGetIn, CapabilityListIn, CapabilityOut, CapabilityPublishIn,
    CapabilityRetireIn, CapabilityUpdateIn, CatalogueProjectOut, KnowledgeOut, capability_out,
    decode_key_cursor, domain_out, invalid, key_cursor, knowledge_out, parse_min_score,
    parse_status, store_error,
};
use crate::control::{etag_of, require_precondition_with};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::Page;

/// The event a successful publish appends.
const CAPABILITY_PUBLISHED: &str = "capability.published";
/// The event a successful create appends.
const CAPABILITY_CREATED: &str = "capability.created";
/// The event a successful update appends.
const CAPABILITY_UPDATED: &str = "capability.updated";
/// The event a successful retire appends.
const CAPABILITY_RETIRED: &str = "capability.retired";

/// Refuse an `action_patterns` list the matcher could not read (#2377): every entry is `*` or a
/// dotted lowercase pattern, and a duplicate is a caller mistake, not a silent dedupe. An empty
/// list is legal — a capability may cover nothing yet.
fn validate_action_patterns(patterns: &[String]) -> Result<(), ActionError> {
    let mut seen = std::collections::HashSet::new();
    for pattern in patterns {
        if !matches_action_pattern(pattern) {
            return Err(invalid(
                "action_patterns",
                "invalid_pattern",
                format!(
                    "{pattern:?} is not an action pattern: use `*`, or lowercase segments \
                     separated by dots with an optional trailing `.*`"
                ),
            ));
        }
        if !seen.insert(pattern.as_str()) {
            return Err(invalid(
                "action_patterns",
                "duplicate_pattern",
                format!("{pattern:?} appears more than once in action_patterns"),
            ));
        }
    }
    Ok(())
}

/// `^[a-z][a-z0-9_]*(\.[a-z0-9_]+)*(\.\*)?$`, or exactly `*`.
fn matches_action_pattern(pattern: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    let base = match pattern.strip_suffix(".*") {
        Some(base) if !base.is_empty() => base,
        Some(_) => return false,
        None => pattern,
    };
    let mut segments = base.split('.');
    let Some(first) = segments.next() else {
        return false;
    };
    let mut first_chars = first.chars();
    if !matches!(first_chars.next(), Some(c) if c.is_ascii_lowercase()) {
        return false;
    }
    if !first_chars.all(is_pattern_char) {
        return false;
    }
    segments.all(|segment| !segment.is_empty() && segment.chars().all(is_pattern_char))
}

/// A character an action pattern segment may contain after the leading letter.
fn is_pattern_char(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
}

/// Refuse a KPI record or a heat-map input that `capabilities.portfolio` could not evaluate.
fn validate_meta(meta: Option<&Value>) -> Result<(), ActionError> {
    meta.map_or(Ok(()), conveyor_domain::capability::assessment::validate)
        .map_err(|detail| invalid("meta", "invalid_assessment", detail))
}

/// Append the one capability event a mutation emits.
async fn emit_capability_event(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &str,
    record: &store::capability::CapabilityRecord,
) -> Result<(), ActionError> {
    let out = capability_out(record);
    append_raw_event(
        &mut *tx,
        ctx,
        &RawEvent {
            topic: format!("capability:{}", record.id),
            board_id: None,
            aggregate_type: "capability",
            aggregate_id: record.id,
            event_type,
            payload: serde_json::json!({
                "capability_id": record.id,
                "code": record.code,
                "status": record.status,
            }),
            data: serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
            prev_data: serde_json::Value::Null,
        },
    )
    .await
}

/// The gate name the publication approval carries — the action's own name, the same convention
/// `processes.publish` uses for its derived-artefact gate.
pub(crate) const CAPABILITY_PUBLISH_GATE: &str = "capabilities.publish";
/// The member of a publication approval's `meta` that holds the capability version it covers.
/// `approvals.request` writes it from the stored row; no caller names it.
pub(crate) const APPROVED_VERSION: &str = "target_version";

/// One page of capabilities, ordered by code.
#[crate::action(
    name = "capabilities.list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityListIn,
) -> Result<Page<CapabilityOut>, ActionError> {
    let status = input.status.as_deref().map(parse_status).transpose()?;
    let cursor = decode_key_cursor(input.page.cursor.as_deref(), "capabilities")?;
    let limit = store::actions::clamp_limit(input.page.limit);
    // One extra row decides whether a next page exists; it is not returned and the store does not
    // clamp on its own (a hidden clamp is a silent truncation).
    let mut rows = store::capability::list_capabilities_tx(
        &mut *tx,
        ctx.tenant,
        status.map(|status| status.as_str()),
        cursor.as_deref(),
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, "capabilities.list", "capability"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(|row| key_cursor(&row.code))
    } else {
        None
    };
    Ok(Page {
        items: rows.iter().map(capability_out).collect(),
        next_cursor,
    })
}

/// One capability with its knowledge bindings, by id or by code.
#[crate::action(
    name = "capabilities.get",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityGetIn,
) -> Result<CapabilityDetailOut, ActionError> {
    let action = "capabilities.get";
    let record = match (input.capability_id, input.code.as_deref()) {
        (Some(id), None) => store::capability::get_capability_tx(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| store_error(error, action, "capability"))?
            .ok_or_else(|| ActionError::resource_not_found("capability"))?,
        (None, Some(code)) => {
            store::capability::get_capability_by_code_tx(&mut *tx, ctx.tenant, code.trim())
                .await
                .map_err(|error| store_error(error, action, "capability"))?
                .ok_or_else(|| ActionError::resource_not_found("capability"))?
        }
        (Some(_), Some(_)) => {
            return Err(invalid(
                "code",
                "invalid_value",
                "name either capability_id or code, not both",
            ));
        }
        (None, None) => {
            return Err(invalid(
                "capability_id",
                "required",
                "name a capability_id or a code",
            ));
        }
    };
    let domain = match record.domain_id {
        Some(domain_id) => {
            store::capability_domain::get_capability_domain_tx(&mut *tx, ctx.tenant, domain_id)
                .await
                .map_err(|error| store_error(error, action, "capability domain"))?
                .map(|row| domain_out(&row))
        }
        None => None,
    };
    let catalogue = store::capability_portfolio::catalogue_links_tx(&mut *tx, ctx.tenant, &record)
        .await
        .map_err(|error| store_error(error, action, "capability"))?
        .map(|links| CapabilityCatalogueOut {
            catalogue_id: links.catalogue_id,
            owner_role: links.owner_role,
            value_stream_stages: links.value_stream_stages,
            goals: links.goals,
            principles: links.principles,
            projects: links
                .projects
                .into_iter()
                .map(|project| CatalogueProjectOut {
                    id: project.id,
                    key: project.key,
                    name: project.name,
                    status: project.status,
                })
                .collect(),
            consumer: links.consumer,
        });
    let readiness =
        super::readiness::capability_readiness_tx(&mut *tx, ctx.tenant, record.id, &[]).await?;
    let knowledge = store::capability::packs_for_capability_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| store_error(error, action, "capability"))?;
    Ok(CapabilityDetailOut {
        capability: capability_out(&record),
        domain,
        catalogue,
        knowledge: knowledge.iter().map(knowledge_out).collect(),
        ready: readiness.is_ready(),
        blocking: super::readiness::readiness_fields(&readiness),
        readiness: super::readiness::readiness_out(&readiness),
    })
}

/// Pin a strata pack to a capability. The binding is an upsert on `(capability, pack, version)`;
/// `knowledge.bound` is appended in the same transaction, so a subscriber never sees a binding the
/// transaction rolled back.
#[crate::action(
    name = "capabilities.bind_knowledge",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_bind_knowledge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindKnowledgeIn,
) -> Result<HandlerOutput<KnowledgeOut>, ActionError> {
    let action = "capabilities.bind_knowledge";
    let min_score = match input.min_score {
        Some(raw) => Some(parse_min_score(raw)?),
        None => None,
    };
    let record = store::capability::bind_knowledge_tx(
        &mut *tx,
        ctx.tenant,
        input.capability_id,
        input.pack_key.trim(),
        input.pack_version,
        min_score,
        input.required,
    )
    .await
    .map_err(|error| store_error(error, action, "capability"))?;

    let out = knowledge_out(&record);
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("capability:{}", record.capability_id),
            board_id: None,
            aggregate_type: "capability",
            aggregate_id: record.capability_id,
            event_type: KNOWLEDGE_BOUND,
            payload: serde_json::json!({
                "capability_id": record.capability_id,
                "pack_key": record.pack_key,
                "pack_version": record.pack_version,
                "required": record.required,
                "min_score": out.min_score,
            }),
            data: serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
            prev_data: serde_json::Value::Null,
        },
    )
    .await?;

    Ok(HandlerOutput::ok(out))
}

// ── the §10.4 named capability verbs (#2331) ────────────────────────────────────────────────

/// `capabilities.design` — draft one capability through the one create path
/// (`store::capability::create_capability_tx`, the same function `procedures.ingest_sop` uses
/// for the capability it derives). A duplicate code is the store's typed `409`.
#[crate::action(
    name = "capabilities.design",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_design(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityDesignIn,
) -> Result<HandlerOutput<CapabilityOut>, ActionError> {
    let action = "capabilities.design";
    validate_meta(input.meta.as_ref())?;
    let record = store::capability::create_capability_tx(
        &mut *tx,
        ctx.tenant,
        &store::capability::NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            code: input.code.trim().to_owned(),
            label: input.label.trim().to_owned(),
            description: input.description.unwrap_or_default(),
            status: "draft".to_owned(),
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
            action_patterns: Vec::new(),
        },
    )
    .await
    .map_err(|error| store_error(error, action, "capability"))?;
    Ok(HandlerOutput::created(capability_out(&record)).with_etag(etag_of(record.version)))
}

/// T16's rule, for a capability derived from an archived source: the source must be a person's
/// approved artefact before the derived capability can publish. Checked before the approval gate
/// and regardless of the tenant's policy: the publication approval never stands in for the review
/// of an untrusted document.
async fn require_capability_source_reviewed_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    capability: &store::capability::CapabilityRecord,
) -> Result<(), ActionError> {
    let Some(source_id) = capability
        .meta
        .get("source_asset_id")
        .and_then(serde_json::Value::as_str)
    else {
        return Ok(());
    };
    let source = Uuid::parse_str(source_id).map_err(|_| {
        ActionError::new(
            422,
            "source.missing",
            format!("the capability names source {source_id:?}, which is not an asset id"),
        )
    })?;
    let asset = store::governance::get_asset_tx(&mut *tx, tenant, source)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the derived capability's source");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "source.missing",
                format!("the capability was derived from source {source}, which no longer exists"),
            )
        })?;
    if asset.status != conveyor_domain::AssetStatus::Approved {
        return Err(ActionError::new(
            422,
            "source.unapproved",
            format!(
                "the source {source} is {:?}; a human must review it before the derived capability can publish",
                asset.status
            ),
        ));
    }
    Ok(())
}

/// The publication approval covers the capability as it is now: it names the current version and
/// was requested after the row's last change (an edit, or a retirement and return to draft). An
/// approval as old as that change does not show which text was read, so it does not count either.
async fn require_current_approval_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    approval_id: Uuid,
    capability: &store::capability::CapabilityRecord,
) -> Result<(), ActionError> {
    let approval = store::approval::get_approval_tx(&mut *tx, tenant, approval_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read when the publication approval was requested");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let approved_version = approval.meta.get(APPROVED_VERSION).and_then(Value::as_i64);
    if approved_version != Some(capability.version) || approval.created_at <= capability.updated_at
    {
        return Err(ActionError::new(
            403,
            "approval_outdated",
            format!(
                "approval {approval_id} does not cover version {} of the capability; request a \
                 new one for the current version",
                capability.version
            ),
        ));
    }
    Ok(())
}

/// `capabilities.publish` — freeze one draft to `active`: §5.6's release.
///
/// Publication is a person's act: the action requires an approved human approval whose gate is
/// `capabilities.publish` and whose target is this capability (the `processes.publish` pattern),
/// naming the capability's current version, and a capability derived from an archived
/// source additionally requires that source to be approved. A stale version writes nothing, and
/// a repeated publish returns the same active row.
#[crate::action(
    name = "capabilities.publish",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityPublishIn,
) -> Result<HandlerOutput<CapabilityOut>, ActionError> {
    let action = "capabilities.publish";
    let current = store::capability::get_capability_tx(&mut *tx, ctx.tenant, input.capability_id)
        .await
        .map_err(|error| store_error(error, action, "capability"))?
        .ok_or_else(|| ActionError::resource_not_found("capability"))?;
    if current.status == "active" {
        return Ok(HandlerOutput::ok(capability_out(&current)).with_etag(etag_of(current.version)));
    }
    if current.status != "draft" {
        return Err(ActionError::new(
            409,
            "capability.not_draft",
            format!("the capability is {}, not a draft", current.status),
        ));
    }

    require_capability_source_reviewed_tx(&mut *tx, ctx.tenant, &current).await?;
    let approval = crate::control::approvals::require_human_gate_tx(
        &mut *tx,
        &ctx,
        CAPABILITY_PUBLISH_GATE,
        current.id,
    )
    .await?;
    let Some(approval) = approval else {
        return Err(ActionError::new(
            403,
            "approval_required",
            format!(
                "{action} needs a person's approval for {} named in `approval_id`; no policy \
                 replaces it",
                current.id
            ),
        ));
    };
    require_current_approval_tx(&mut *tx, ctx.tenant, approval, &current).await?;

    let expected = require_precondition_with(
        &ctx,
        action,
        serde_json::json!({ "version": current.version }),
    )?;
    // The approval was checked against `current`, so exactly that version is published.
    if i64::try_from(expected.get()).ok() != Some(current.version) {
        return Err(store_error(
            store::capability::CapabilityStoreError::VersionMismatch {
                current: current.version,
            },
            action,
            "capability",
        ));
    }
    let record =
        store::capability::publish_capability_tx(&mut *tx, ctx.tenant, current.id, current.version)
            .await
            .map_err(|error| store_error(error, action, "capability"))?;

    let out = capability_out(&record);
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("capability:{}", record.id),
            board_id: None,
            aggregate_type: "capability",
            aggregate_id: record.id,
            event_type: CAPABILITY_PUBLISHED,
            payload: serde_json::json!({
                "capability_id": record.id,
                "code": record.code,
                "status": record.status,
            }),
            data: serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
            prev_data: serde_json::Value::Null,
        },
    )
    .await?;

    Ok(HandlerOutput::ok(out).with_etag(etag_of(record.version)))
}

/// Create one durable capability definition (#2377, D12 ruling 2). It starts as a draft;
/// `active` is refused, `capabilities.publish` sets it.
#[crate::action(
    name = "capabilities.create",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityCreateIn,
) -> Result<HandlerOutput<CapabilityOut>, ActionError> {
    let action = "capabilities.create";
    let code = input.code.trim();
    if code.is_empty() {
        return Err(invalid("code", "required", "must not be empty"));
    }
    let label = input.label.trim();
    if label.is_empty() {
        return Err(invalid("label", "required", "must not be empty"));
    }
    let status = match input.status.as_deref() {
        Some(status) => parse_status(status)?.as_str().to_owned(),
        None => "draft".to_owned(),
    };
    let action_patterns = input.action_patterns.unwrap_or_default();
    validate_action_patterns(&action_patterns)?;
    validate_meta(input.meta.as_ref())?;
    let record = store::capability::create_capability_tx(
        &mut *tx,
        ctx.tenant,
        &store::capability::NewCapability {
            portfolio_id: input.portfolio_id,
            parent_id: input.parent_id,
            domain_id: input.domain_id,
            code: code.to_owned(),
            label: label.to_owned(),
            description: input.description.unwrap_or_default(),
            status,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
            action_patterns,
        },
    )
    .await
    .map_err(|error| store_error(error, action, "capability"))?;
    emit_capability_event(&mut *tx, &ctx, CAPABILITY_CREATED, &record).await?;
    Ok(HandlerOutput::created(capability_out(&record)).with_etag(etag_of(record.version)))
}

/// Edit a capability; `If-Match` is required and a stale version writes nothing. An edit never
/// makes a capability `active`; `capabilities.publish` does. While it is active only its parent
/// and domain change in place; any other field needs `status: draft` and a new publication.
#[crate::action(
    name = "capabilities.update",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityUpdateIn,
) -> Result<HandlerOutput<CapabilityOut>, ActionError> {
    let action = "capabilities.update";
    let before = store::capability::get_capability_tx(&mut *tx, ctx.tenant, input.capability_id)
        .await
        .map_err(|error| store_error(error, action, "capability"))?
        .ok_or_else(|| ActionError::resource_not_found("capability"))?;
    let expected = require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(capability_out(&before)).unwrap_or(serde_json::Value::Null),
    )?;

    let label = match input.label {
        Some(label) => {
            let label = label.trim();
            if label.is_empty() {
                return Err(invalid("label", "required", "must not be empty"));
            }
            Some(label.to_owned())
        }
        None => None,
    };
    let status = match input.status.as_deref() {
        Some(status) => Some(parse_status(status)?.as_str().to_owned()),
        None => None,
    };
    if let Some(patterns) = input.action_patterns.as_deref() {
        validate_action_patterns(patterns)?;
    }
    validate_meta(input.meta.as_ref())?;
    let patch = store::capability::CapabilityPatch {
        label,
        description: input.description,
        parent_id: input.parent_id,
        domain_id: input.domain_id,
        status,
        meta: input.meta,
        action_patterns: input.action_patterns,
    };

    let after = match store::capability::update_capability_tx(
        &mut *tx,
        ctx.tenant,
        input.capability_id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
    )
    .await
    {
        Ok(record) => record,
        Err(store::capability::CapabilityStoreError::VersionMismatch { current }) => {
            // The row moved between our read and the store's lock. Nothing was written; re-read
            // so the `412` still carries the current representation (CONTRACT §3).
            return match store::capability::get_capability_tx(
                &mut *tx,
                ctx.tenant,
                input.capability_id,
            )
            .await
            .map_err(|error| store_error(error, action, "capability"))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    serde_json::to_value(capability_out(&latest))
                        .unwrap_or(serde_json::Value::Null),
                    format!(
                        "{action}: the capability is at version {current}, not the version the \
                         caller supplied"
                    ),
                )),
                None => Err(ActionError::resource_not_found("capability")),
            };
        }
        Err(error) => return Err(store_error(error, action, "capability")),
    };
    emit_capability_event(&mut *tx, &ctx, CAPABILITY_UPDATED, &after).await?;
    Ok(HandlerOutput::ok(capability_out(&after)).with_etag(etag_of(after.version)))
}

/// Retire a capability under `If-Match`. The row and its run history stay; a new run cannot name
/// a retired capability.
#[crate::action(
    name = "capabilities.retire",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityRetireIn,
) -> Result<HandlerOutput<CapabilityOut>, ActionError> {
    let action = "capabilities.retire";
    let before = store::capability::get_capability_tx(&mut *tx, ctx.tenant, input.capability_id)
        .await
        .map_err(|error| store_error(error, action, "capability"))?
        .ok_or_else(|| ActionError::resource_not_found("capability"))?;
    let expected = require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(capability_out(&before)).unwrap_or(serde_json::Value::Null),
    )?;
    let after = match store::capability::retire_capability_tx(
        &mut *tx,
        ctx.tenant,
        input.capability_id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    {
        Ok(record) => record,
        Err(store::capability::CapabilityStoreError::VersionMismatch { current }) => {
            return match store::capability::get_capability_tx(
                &mut *tx,
                ctx.tenant,
                input.capability_id,
            )
            .await
            .map_err(|error| store_error(error, action, "capability"))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    serde_json::to_value(capability_out(&latest))
                        .unwrap_or(serde_json::Value::Null),
                    format!(
                        "{action}: the capability is at version {current}, not the version the \
                         caller supplied"
                    ),
                )),
                None => Err(ActionError::resource_not_found("capability")),
            };
        }
        Err(error) => return Err(store_error(error, action, "capability")),
    };
    emit_capability_event(&mut *tx, &ctx, CAPABILITY_RETIRED, &after).await?;
    Ok(HandlerOutput::ok(capability_out(&after)).with_etag(etag_of(after.version)))
}
