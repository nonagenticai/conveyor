#![forbid(unsafe_code)]
//! The four read-only architecture tools — `models.traceability`, `.gaps`, `.impact`,
//! `.completeness` (S08 Part B §5.9).
//!
//! All four are computations over `trace_link` and the model graph: no writes, no tables of
//! their own, and no new event types. They read the same [`ModelSnapshot`] every other model
//! path reads, so a tool can never disagree with a publish about what the model contains.
//!
//! Determinism is part of the contract: every list below is sorted (by id, or by distance then
//! id), so two calls against an unchanged graph return the same document in the same order.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use conveyor_domain::model::{ModelSnapshot, SnapshotElement};
use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::models::read_model;
use super::{
    BindingCompletenessOut, BindingCountsOut, BindingDuplicateOut, BindingElementCountsOut,
    BindingGapOut, CompletenessIn, CompletenessOut, ElementTraceOut, GapOut, GapsIn, GapsOut,
    ImpactIn, ImpactOut, ImpactedOut, TraceabilityIn, TraceabilityOut, model_error, store_error,
};

/// Element kinds that are expected to name the governed asset they represent.
const GOVERNED_KINDS: [&str; 3] = ["requirement", "principle", "stakeholder"];

/// The 24 active capability keys (C-01..C-24; C-11 opened with M3 on 2026-12-27).
const ACTIVE_CAPABILITY_KEYS: [&str; 24] = [
    "c-01", "c-02", "c-03", "c-04", "c-05", "c-06", "c-07", "c-08", "c-09", "c-10", "c-11", "c-12",
    "c-13", "c-14", "c-15", "c-16", "c-17", "c-18", "c-19", "c-20", "c-21", "c-22", "c-23", "c-24",
];
/// The 3 value-stream keys (stages are `value_stream` elements with `meta.type="stage"`).
const VALUE_STREAM_KEYS: [&str; 3] = ["vs-01", "vs-02", "vs-03"];
/// The 14 stage keys.
const STAGE_KEYS: [&str; 14] = [
    "st-01", "st-02", "st-03", "st-04", "st-05", "st-06", "st-07", "st-08", "st-09", "st-10",
    "st-11", "st-12", "st-13", "st-14",
];
/// The 7 course-of-action keys.
const COURSE_OF_ACTION_KEYS: [&str; 7] = [
    "coa-01", "coa-02", "coa-03", "coa-04", "coa-05", "coa-06", "coa-07",
];
/// The 33 PF-1 v5 principle keys (AP-01..AP-33).
const PRINCIPLE_KEYS: [&str; 33] = [
    "ap-01", "ap-02", "ap-03", "ap-04", "ap-05", "ap-06", "ap-07", "ap-08", "ap-09", "ap-10",
    "ap-11", "ap-12", "ap-13", "ap-14", "ap-15", "ap-16", "ap-17", "ap-18", "ap-19", "ap-20",
    "ap-21", "ap-22", "ap-23", "ap-24", "ap-25", "ap-26", "ap-27", "ap-28", "ap-29", "ap-30",
    "ap-31", "ap-32", "ap-33",
];

/// The canonical key an element carries in `meta.key` (lower-case, trimmed).
fn canonical_key(element: &SnapshotElement) -> String {
    element
        .meta
        .get("key")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

/// A stage is a `value_stream` element carrying `meta.type="stage"` (conveyor#3151).
fn is_stage(element: &SnapshotElement) -> bool {
    element.kind == "value_stream"
        && element.meta.get("type").and_then(serde_json::Value::as_str) == Some("stage")
}

/// The C-U6 binding report for a model language it does not govern: a UML or BPMN graph has no
/// ArchiMate programme-binding kinds, so every required key would read as "missing". The shape
/// stays valid and empty — zero counts, zero expected keys, no unbound rows or duplicates — and
/// both `complete` flags are `false`: binding completeness is not claimed outside ArchiMate,
/// and `element_counts.complete` must not claim it either.
fn not_applicable_bindings() -> BindingCompletenessOut {
    BindingCompletenessOut {
        complete: false,
        counts: BindingCountsOut {
            capabilities_active: 0,
            capabilities_bound: 0,
            value_streams_active: 0,
            value_streams_bound: 0,
            campaigns_total: 0,
            campaigns_bound: 0,
            benefits_total: 0,
            benefits_bound: 0,
            strategy_sets_total: 0,
            strategy_sets_bound: 0,
        },
        element_counts: BindingElementCountsOut {
            capability: 0,
            value_stream: 0,
            stage: 0,
            course_of_action: 0,
            principle: 0,
            capability_expected: 0,
            value_stream_expected: 0,
            stage_expected: 0,
            course_of_action_expected: 0,
            principle_expected: 0,
            missing_keys: Vec::new(),
            complete: false,
        },
        unbound: Vec::new(),
        duplicates: Vec::new(),
    }
}

/// C-U6 (conveyor#3164): the binding-completeness report — active capabilities, value
/// streams, the programme's campaigns, benefits and strategy sets against this model, plus
/// element counts and duplicate canonical keys. Nothing is invented; a missing binding is
/// listed in `unbound[]` and a duplicate is named in `duplicates[]`.
///
/// Only an ArchiMate model is governed by this report; see [`not_applicable_bindings`].
async fn binding_report(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    snapshot: &ModelSnapshot,
) -> Result<BindingCompletenessOut, ActionError> {
    let action = ctx.action;
    let mut unbound: Vec<BindingGapOut> = Vec::new();
    let mut duplicates: Vec<BindingDuplicateOut> = Vec::new();

    let mut key_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_key: BTreeMap<String, &SnapshotElement> = BTreeMap::new();
    for element in &snapshot.elements {
        let key = canonical_key(element);
        if !key.is_empty() {
            *key_counts.entry(key.clone()).or_insert(0) += 1;
            by_key.entry(key).or_insert(element);
        }
    }
    for (key, count) in &key_counts {
        if *count > 1 {
            duplicates.push(BindingDuplicateOut {
                kind: "model_element.meta.key".to_owned(),
                key: key.clone(),
                detail: format!(
                    "duplicate canonical key {key:?}: {count} elements carry meta.key {key:?} in this model"
                ),
            });
        }
    }

    let capability_count = snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "capability")
        .count() as i64;
    let value_stream_count = snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "value_stream" && !is_stage(element))
        .count() as i64;
    let stage_count = snapshot
        .elements
        .iter()
        .filter(|element| is_stage(element))
        .count() as i64;
    let course_of_action_count = snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "course_of_action")
        .count() as i64;
    let principle_count = snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "principle")
        .count() as i64;

    let mut missing_keys: Vec<String> = Vec::new();
    for key in ACTIVE_CAPABILITY_KEYS {
        if !by_key
            .get(key)
            .is_some_and(|element| element.kind == "capability")
        {
            missing_keys.push(key.to_owned());
        }
    }
    for key in VALUE_STREAM_KEYS {
        if !by_key
            .get(key)
            .is_some_and(|element| element.kind == "value_stream" && !is_stage(element))
        {
            missing_keys.push(key.to_owned());
        }
    }
    for key in STAGE_KEYS {
        if !by_key.get(key).is_some_and(|element| is_stage(element)) {
            missing_keys.push(key.to_owned());
        }
    }
    for key in COURSE_OF_ACTION_KEYS {
        if !by_key
            .get(key)
            .is_some_and(|element| element.kind == "course_of_action")
        {
            missing_keys.push(key.to_owned());
        }
    }
    for key in PRINCIPLE_KEYS {
        if !by_key
            .get(key)
            .is_some_and(|element| element.kind == "principle")
        {
            missing_keys.push(key.to_owned());
        }
    }
    let element_complete = capability_count == ACTIVE_CAPABILITY_KEYS.len() as i64
        && value_stream_count == VALUE_STREAM_KEYS.len() as i64
        && stage_count == STAGE_KEYS.len() as i64
        && course_of_action_count == COURSE_OF_ACTION_KEYS.len() as i64
        && principle_count == PRINCIPLE_KEYS.len() as i64
        && missing_keys.is_empty();

    let element_ids: Vec<Uuid> = snapshot.elements.iter().map(|element| element.id).collect();
    let links =
        store::model_binding::links_for_model_elements_tx(&mut *tx, ctx.tenant, &element_ids)
            .await
            .map_err(|error| store_error(error, action))?;

    let mut counts = BindingCountsOut {
        capabilities_active: 0,
        capabilities_bound: 0,
        value_streams_active: 0,
        value_streams_bound: 0,
        campaigns_total: 0,
        campaigns_bound: 0,
        benefits_total: 0,
        benefits_bound: 0,
        strategy_sets_total: 0,
        strategy_sets_bound: 0,
    };

    // ── the model's programme anchor: the C-U4 column first, legacy meta fallback ─────────
    let column_anchor =
        store::model_binding::model_programme_tx(&mut *tx, ctx.tenant, snapshot.model.id)
            .await
            .map_err(|error| store_error(error, action))?;
    let meta_anchor = snapshot
        .model
        .meta
        .get("programme_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok());
    let mut programme_id: Option<Uuid> = None;
    let mut programme_portfolio: Option<Uuid> = None;
    match column_anchor.or(meta_anchor) {
        Some(candidate) => {
            let exists =
                store::model_binding::programme_exists_tx(&mut *tx, ctx.tenant, candidate)
                    .await
                    .map_err(|error| store_error(error, action))?;
            if exists {
                programme_id = Some(candidate);
                programme_portfolio = store::model_binding::programme_portfolio_tx(
                    &mut *tx,
                    ctx.tenant,
                    candidate,
                )
                .await
                .map_err(|error| store_error(error, action))?;
            } else {
                unbound.push(BindingGapOut {
                    kind: "programme_anchor".to_owned(),
                    key: candidate.to_string(),
                    label: String::new(),
                    detail: format!(
                        "the model's programme anchor {candidate} does not exist in this tenant"
                    ),
                });
            }
        }
        None => unbound.push(BindingGapOut {
            kind: "programme_anchor".to_owned(),
            key: "model.programme_id".to_owned(),
            label: String::new(),
            detail: "the model carries no programme anchor (model.programme_id / meta.programme_id); campaign, benefit and strategy-set bindings cannot be checked".to_owned(),
        }),
    }

    // ── active capabilities: one active `traces` link per capability row↔element ──────────
    let capabilities = store::model_binding::active_capabilities_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    counts.capabilities_active = capabilities.len() as i64;
    let capability_codes: BTreeSet<String> = capabilities
        .iter()
        .map(|row| row.key.trim().to_ascii_uppercase())
        .collect();
    for key in ACTIVE_CAPABILITY_KEYS {
        let code = key.to_ascii_uppercase();
        if !capability_codes.contains(&code) {
            unbound.push(BindingGapOut {
                kind: "capability".to_owned(),
                key: code.clone(),
                label: String::new(),
                detail: format!("active capability row {code} is missing from the catalogue"),
            });
        }
    }
    for row in &capabilities {
        let key = row.key.trim().to_ascii_lowercase();
        let Some(element) = by_key
            .get(&key)
            .filter(|element| element.kind == "capability")
        else {
            unbound.push(BindingGapOut {
                kind: "capability".to_owned(),
                key: row.key.clone(),
                label: row.label.clone(),
                detail: format!("no capability model element with meta.key {key:?}"),
            });
            continue;
        };
        let matched = links
            .iter()
            .filter(|link| {
                link.kind == "traces"
                    && ((link.from_type == "capability"
                        && link.from_id == row.id
                        && link.to_type == "model_element"
                        && link.to_id == element.id)
                        || (link.from_type == "model_element"
                            && link.from_id == element.id
                            && link.to_type == "capability"
                            && link.to_id == row.id))
            })
            .count();
        match matched {
            0 => unbound.push(BindingGapOut {
                kind: "capability".to_owned(),
                key: row.key.clone(),
                label: row.label.clone(),
                detail: format!(
                    "capability {} has no active traces link to element {key}",
                    row.key
                ),
            }),
            1 => counts.capabilities_bound += 1,
            n => duplicates.push(BindingDuplicateOut {
                kind: "trace_link.traces".to_owned(),
                key: row.key.clone(),
                detail: format!(
                    "{n} active traces links for capability {} and element {key}",
                    row.key
                ),
            }),
        }
    }

    // ── active value streams: one active `traces` link per row↔element ───────────────────
    let streams =
        store::model_binding::active_value_streams_tx(&mut *tx, ctx.tenant, programme_portfolio)
            .await
            .map_err(|error| store_error(error, action))?;
    counts.value_streams_active = streams.len() as i64;
    let stream_keys: BTreeSet<String> = streams
        .iter()
        .map(|row| row.key.trim().to_ascii_lowercase())
        .collect();
    for key in VALUE_STREAM_KEYS {
        if !stream_keys.contains(key) {
            unbound.push(BindingGapOut {
                kind: "value_stream".to_owned(),
                key: key.to_ascii_uppercase(),
                label: String::new(),
                detail: format!(
                    "active value_stream row {} is missing from the catalogue",
                    key.to_ascii_uppercase()
                ),
            });
        }
    }
    for row in &streams {
        let key = row.key.trim().to_ascii_lowercase();
        let Some(element) = by_key
            .get(&key)
            .filter(|element| element.kind == "value_stream" && !is_stage(element))
        else {
            unbound.push(BindingGapOut {
                kind: "value_stream".to_owned(),
                key: row.key.clone(),
                label: row.label.clone(),
                detail: format!("no value_stream model element with meta.key {key:?}"),
            });
            continue;
        };
        let matched = links
            .iter()
            .filter(|link| {
                link.kind == "traces"
                    && ((link.from_type == "value_stream"
                        && link.from_id == row.id
                        && link.to_type == "model_element"
                        && link.to_id == element.id)
                        || (link.from_type == "model_element"
                            && link.from_id == element.id
                            && link.to_type == "value_stream"
                            && link.to_id == row.id))
            })
            .count();
        match matched {
            0 => unbound.push(BindingGapOut {
                kind: "value_stream".to_owned(),
                key: row.key.clone(),
                label: row.label.clone(),
                detail: format!(
                    "value stream {} has no active traces link to element {key}",
                    row.key
                ),
            }),
            1 => counts.value_streams_bound += 1,
            n => duplicates.push(BindingDuplicateOut {
                kind: "trace_link.traces".to_owned(),
                key: row.key.clone(),
                detail: format!(
                    "{n} active traces links for value stream {} and element {key}",
                    row.key
                ),
            }),
        }
    }

    // ── programme anchors: campaigns, benefits, strategy sets ────────────────────────────
    if let Some(programme_id) = programme_id {
        let campaigns =
            store::model_binding::programme_campaigns_tx(&mut *tx, ctx.tenant, programme_id)
                .await
                .map_err(|error| store_error(error, action))?;
        counts.campaigns_total = campaigns.len() as i64;
        for row in &campaigns {
            let matched = links
                .iter()
                .filter(|link| {
                    link.kind == "realises"
                        && link.from_type == "campaign"
                        && link.from_id == row.id
                        && link.to_type == "model_element"
                        && snapshot
                            .element(link.to_id)
                            .is_some_and(|element| element.kind == "course_of_action")
                })
                .count();
            match matched {
                0 => unbound.push(BindingGapOut {
                    kind: "campaign".to_owned(),
                    key: row.key.clone(),
                    label: row.label.clone(),
                    detail: "campaign has no realises link to a course_of_action element"
                        .to_owned(),
                }),
                1 => counts.campaigns_bound += 1,
                n => duplicates.push(BindingDuplicateOut {
                    kind: "trace_link.realises".to_owned(),
                    key: row.key.clone(),
                    detail: format!(
                        "{n} realises links from campaign {} to course_of_action elements",
                        row.key
                    ),
                }),
            }
        }

        let benefits =
            store::model_binding::programme_benefits_tx(&mut *tx, ctx.tenant, programme_id)
                .await
                .map_err(|error| store_error(error, action))?;
        counts.benefits_total = benefits.len() as i64;
        for row in &benefits {
            let matched = links
                .iter()
                .filter(|link| {
                    link.kind == "realises"
                        && link.from_type == "model_element"
                        && link.to_type == "benefit_profile"
                        && link.to_id == row.id
                        && snapshot
                            .element(link.from_id)
                            .is_some_and(|element| element.kind == "outcome")
                })
                .count();
            match matched {
                0 => unbound.push(BindingGapOut {
                    kind: "benefit".to_owned(),
                    key: row.key.clone(),
                    label: row.label.clone(),
                    detail: "benefit profile has no realises link from an outcome element"
                        .to_owned(),
                }),
                1 => counts.benefits_bound += 1,
                n => duplicates.push(BindingDuplicateOut {
                    kind: "trace_link.realises".to_owned(),
                    key: row.key.clone(),
                    detail: format!(
                        "{n} realises links from outcome elements to benefit profile {}",
                        row.key
                    ),
                }),
            }
        }

        let sets =
            store::model_binding::programme_strategy_sets_tx(&mut *tx, ctx.tenant, programme_id)
                .await
                .map_err(|error| store_error(error, action))?;
        counts.strategy_sets_total = sets.len() as i64;
        for row in &sets {
            let matched = links
                .iter()
                .filter(|link| {
                    link.kind == "derives"
                        && link.from_type == "strategy_set"
                        && link.from_id == row.id
                        && link.to_type == "model_element"
                        && snapshot
                            .element(link.to_id)
                            .is_some_and(|element| element.kind == "goal")
                })
                .count();
            match matched {
                0 => unbound.push(BindingGapOut {
                    kind: "strategy_set".to_owned(),
                    key: row.key.clone(),
                    label: row.label.clone(),
                    detail: "strategy set has no derives link to a goal element".to_owned(),
                }),
                1 => counts.strategy_sets_bound += 1,
                n => duplicates.push(BindingDuplicateOut {
                    kind: "trace_link.derives".to_owned(),
                    key: row.key.clone(),
                    detail: format!(
                        "{n} derives links from strategy set {} to goal elements",
                        row.key
                    ),
                }),
            }
        }
    }

    unbound.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.key.cmp(&right.key))
            .then_with(|| left.detail.cmp(&right.detail))
    });
    duplicates.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.key.cmp(&right.key))
            .then_with(|| left.detail.cmp(&right.detail))
    });
    let complete = element_complete && unbound.is_empty() && duplicates.is_empty();

    Ok(BindingCompletenessOut {
        complete,
        counts,
        element_counts: BindingElementCountsOut {
            capability: capability_count,
            value_stream: value_stream_count,
            stage: stage_count,
            course_of_action: course_of_action_count,
            principle: principle_count,
            capability_expected: ACTIVE_CAPABILITY_KEYS.len() as i64,
            value_stream_expected: VALUE_STREAM_KEYS.len() as i64,
            stage_expected: STAGE_KEYS.len() as i64,
            course_of_action_expected: COURSE_OF_ACTION_KEYS.len() as i64,
            principle_expected: PRINCIPLE_KEYS.len() as i64,
            missing_keys,
            complete: element_complete,
        },
        unbound,
        duplicates,
    })
}

async fn snapshot_of(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    model_id: uuid::Uuid,
) -> Result<ModelSnapshot, ActionError> {
    read_model(&mut *tx, ctx, model_id).await?;
    store::model::load_snapshot_tx(&mut *tx, ctx.tenant, model_id)
        .await
        .map_err(|error| model_error(error, ctx.action))
}

/// How many trace links each element has — the coverage report.
#[crate::action(
    name = "models.traceability",
    version = 1,
    kind = "internal",
    scopes = ["model:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn models_traceability(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TraceabilityIn,
) -> Result<HandlerOutput<TraceabilityOut>, ActionError> {
    let snapshot = snapshot_of(&mut *tx, &ctx, input.model_id).await?;
    // The ArchiMate programme-binding report does not apply to UML or BPMN models; running it
    // there would report every programme key as missing against a graph that cannot hold them.
    let bindings = if snapshot.model.language == "archimate" {
        binding_report(&mut *tx, &ctx, &snapshot).await?
    } else {
        not_applicable_bindings()
    };
    let ids: Vec<uuid::Uuid> = snapshot.elements.iter().map(|element| element.id).collect();
    let counts = store::model::trace_counts_tx(&mut *tx, ctx.tenant, &ids)
        .await
        .map_err(|error| model_error(error, ctx.action))?
        .into_iter()
        .map(|(id, outgoing, incoming)| (id, (outgoing, incoming)))
        .collect::<BTreeMap<_, _>>();

    let mut untraced = 0i64;
    let elements = snapshot
        .elements
        .iter()
        .map(|element| {
            let (outgoing, incoming) = counts.get(&element.id).copied().unwrap_or((0, 0));
            if outgoing == 0 && incoming == 0 {
                untraced += 1;
            }
            ElementTraceOut {
                element_id: element.id.to_string(),
                kind: element.kind.clone(),
                name: element.name.clone(),
                governed_asset_id: element
                    .meta
                    .get("governed_asset_id")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
                outgoing,
                incoming,
            }
        })
        .collect();

    Ok(HandlerOutput::ok(TraceabilityOut {
        model_id: input.model_id.to_string(),
        elements,
        untraced,
        bindings,
    }))
}

/// What the model is missing — isolation, undrawn elements, empty views, unlinked assets.
#[crate::action(
    name = "models.gaps",
    version = 1,
    kind = "internal",
    scopes = ["model:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn models_gaps(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GapsIn,
) -> Result<HandlerOutput<GapsOut>, ActionError> {
    let snapshot = snapshot_of(&mut *tx, &ctx, input.model_id).await?;
    let mut gaps = Vec::new();

    let mut related: BTreeSet<uuid::Uuid> = BTreeSet::new();
    for relationship in &snapshot.relationships {
        related.insert(relationship.source_id);
        related.insert(relationship.target_id);
    }
    let mut drawn: BTreeSet<uuid::Uuid> = BTreeSet::new();
    for view in &snapshot.views {
        for object in &view.objects {
            if let Some(element_id) = object.element_id {
                drawn.insert(element_id);
            }
        }
    }

    for element in &snapshot.elements {
        if !related.contains(&element.id) {
            gaps.push(GapOut {
                code: "isolated_element".to_owned(),
                element_id: Some(element.id.to_string()),
                message: format!("{} is not the end of any relationship", element.name),
            });
        }
        if !drawn.contains(&element.id) {
            gaps.push(GapOut {
                code: "undrawn_element".to_owned(),
                element_id: Some(element.id.to_string()),
                message: format!("{} is not drawn on any view", element.name),
            });
        }
        if GOVERNED_KINDS.contains(&element.kind.as_str())
            && element
                .meta
                .get("governed_asset_id")
                .and_then(serde_json::Value::as_str)
                .is_none()
        {
            gaps.push(GapOut {
                code: "unlinked_governed_kind".to_owned(),
                element_id: Some(element.id.to_string()),
                message: format!(
                    "{} is a {} and names no governed asset",
                    element.name, element.kind
                ),
            });
        }
    }
    for view in &snapshot.views {
        if view.objects.is_empty() {
            gaps.push(GapOut {
                code: "empty_view".to_owned(),
                element_id: None,
                message: format!("view {} has no objects", view.name),
            });
        }
    }
    gaps.sort_by(|a, b| {
        a.code
            .cmp(&b.code)
            .then_with(|| a.element_id.cmp(&b.element_id))
    });

    Ok(HandlerOutput::ok(GapsOut {
        model_id: input.model_id.to_string(),
        gaps,
    }))
}

/// Everything a change to one element would reach, nearest first.
#[crate::action(
    name = "models.impact",
    version = 1,
    kind = "internal",
    scopes = ["model:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn models_impact(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ImpactIn,
) -> Result<HandlerOutput<ImpactOut>, ActionError> {
    let snapshot = snapshot_of(&mut *tx, &ctx, input.model_id).await?;
    if snapshot.element(input.element_id).is_none() {
        return Err(ActionError::resource_not_found(
            "such element in this model",
        ));
    }

    // Undirected adjacency: a change reaches anything related to it, whichever way the
    // relationship points.
    let mut neighbours: BTreeMap<uuid::Uuid, Vec<uuid::Uuid>> = BTreeMap::new();
    for relationship in &snapshot.relationships {
        neighbours
            .entry(relationship.source_id)
            .or_default()
            .push(relationship.target_id);
        neighbours
            .entry(relationship.target_id)
            .or_default()
            .push(relationship.source_id);
    }

    let mut distance: BTreeMap<uuid::Uuid, i64> = BTreeMap::new();
    distance.insert(input.element_id, 0);
    let mut queue = VecDeque::from([input.element_id]);
    while let Some(current) = queue.pop_front() {
        let next = distance[&current] + 1;
        for neighbour in neighbours.get(&current).into_iter().flatten() {
            if !distance.contains_key(neighbour) {
                distance.insert(*neighbour, next);
                queue.push_back(*neighbour);
            }
        }
    }
    distance.remove(&input.element_id);

    let mut impacted: Vec<ImpactedOut> = distance
        .into_iter()
        .filter_map(|(id, distance)| {
            snapshot.element(id).map(|element| ImpactedOut {
                element_id: id.to_string(),
                kind: element.kind.clone(),
                name: element.name.clone(),
                distance,
            })
        })
        .collect();
    impacted.sort_by(|a, b| {
        a.distance
            .cmp(&b.distance)
            .then_with(|| a.element_id.cmp(&b.element_id))
    });

    Ok(HandlerOutput::ok(ImpactOut {
        model_id: input.model_id.to_string(),
        element_id: input.element_id.to_string(),
        impacted,
    }))
}

/// How complete the model is — counts plus the share of elements that are related and drawn.
#[crate::action(
    name = "models.completeness",
    version = 1,
    kind = "internal",
    scopes = ["model:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn models_completeness(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CompletenessIn,
) -> Result<HandlerOutput<CompletenessOut>, ActionError> {
    let snapshot = snapshot_of(&mut *tx, &ctx, input.model_id).await?;

    let mut related: BTreeSet<uuid::Uuid> = BTreeSet::new();
    for relationship in &snapshot.relationships {
        related.insert(relationship.source_id);
        related.insert(relationship.target_id);
    }
    let mut drawn: BTreeSet<uuid::Uuid> = BTreeSet::new();
    for view in &snapshot.views {
        for object in &view.objects {
            if let Some(element_id) = object.element_id {
                drawn.insert(element_id);
            }
        }
    }

    let elements = snapshot.elements.len() as i64;
    let isolated = snapshot
        .elements
        .iter()
        .filter(|element| !related.contains(&element.id))
        .count() as i64;
    let undrawn = snapshot
        .elements
        .iter()
        .filter(|element| !drawn.contains(&element.id))
        .count() as i64;
    let covered = snapshot
        .elements
        .iter()
        .filter(|element| related.contains(&element.id) && drawn.contains(&element.id))
        .count() as i64;
    let score = if elements == 0 {
        0.0
    } else {
        covered as f64 / elements as f64
    };

    Ok(HandlerOutput::ok(CompletenessOut {
        model_id: input.model_id.to_string(),
        elements,
        relationships: snapshot.relationships.len() as i64,
        isolated,
        undrawn,
        empty_views: snapshot
            .views
            .iter()
            .filter(|view| view.objects.is_empty())
            .count() as i64,
        score,
    }))
}
