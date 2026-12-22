#![forbid(unsafe_code)]
//! C-U5 — `benefits.trace`: the motivation-to-benefit trace read (conveyor#3160).
//!
//! One read returns, for a benefit profile:
//!
//! - the **path** from each linked `outcome` model element (`trace_link` `model_element →
//!   benefit_profile` kind `realises`) through the model graph — the goals the outcome
//!   realises, the drivers and principles that influence those goals, the value streams that
//!   realise the outcome, the capabilities serving those value streams or realising a course
//!   of action on the path, the campaigns whose `campaign → model_element` `realises` edge
//!   points at a course-of-action element, and the strategy sets those campaigns are
//!   anchored to (Q1, owner 2026-12-22: every linked path in deterministic order);
//! - the **resolved text references** of the benefit's `benefit_link` rows — `capability_ref`
//!   to `capability.code`, `strategic_objective` / `operational_outcome` to a model element
//!   `meta.key` / `meta.id` / `name` — or, when a reference matches nothing or more than one
//!   row, the reference in `unlinked[]` (never guessed, never rewritten);
//! - the **derived lead counts** (captured, qualified, handed over) of each campaign on the
//!   path, computed by query from the lead rows through the same `campaign.get` join; the read
//!   stores nothing.
//!
//! The read is tenant-scoped: a benefit profile that does not exist in the caller's tenant is
//! `404 not_found`. Every list is sorted by the element key (`meta.key`, then name, then id)
//! so two reads of an unchanged graph return the same document in the same order.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::model::{ModelSnapshot, SnapshotElement};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::store_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::model::model_error;
use crate::spec::HandlerOutput;

/// `benefits.trace` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTraceIn {
    /// The benefit profile whose motivation-to-benefit path is read.
    pub benefit_profile_id: Uuid,
}

/// One node on a `benefits.trace` path: an id, a kind, its key when it has one, and a name.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct BenefitTraceNodeOut {
    /// The row or model element id.
    pub id: String,
    /// The node kind: a model element kind (`outcome`, `goal`, `driver`, `principle`,
    /// `capability`, `value_stream`, `course_of_action`), `capability` for a capability row,
    /// or `strategy_set`.
    pub kind: String,
    /// The model element `meta.key` (or `meta.id`), the capability code, or `null` when the
    /// node has neither.
    pub key: Option<String>,
    /// The display name (element name, capability label, strategy set title).
    pub name: String,
}

/// The derived lead counts of one campaign on the path. Nothing is stored: every count is
/// computed by query from the `lead` rows (`captured`), the latest `lead_qualification` row
/// per card (`qualified`) and `lead_handover` (`handed_over`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct BenefitTraceLeadCountsOut {
    /// All leads of the campaign.
    pub captured: i64,
    /// Leads whose latest qualification band is `qualified`.
    pub qualified: i64,
    /// Leads with a handover record.
    pub handed_over: i64,
}

/// One campaign realising a course of action on the path, with its strategy set and derived
/// lead counts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTraceCampaignOut {
    /// The campaign id.
    pub id: String,
    /// Always `campaign`.
    pub kind: String,
    /// The campaign name.
    pub name: String,
    /// The strategy set the campaign is anchored to, when it has one.
    pub strategy_set: Option<BenefitTraceNodeOut>,
    /// The derived lead counts.
    pub lead_counts: BenefitTraceLeadCountsOut,
}

/// One linked-outcome path: the outcome and every node reachable from it in the model graph,
/// with the campaigns realising a course of action on the path and their strategy sets.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTracePathOut {
    /// The `outcome` element traced to the benefit profile.
    pub outcome: BenefitTraceNodeOut,
    /// The goals the outcome realises (`outcome -[realization]-> goal`).
    pub goals: Vec<BenefitTraceNodeOut>,
    /// The drivers that influence a goal on the path (`driver -[influence]-> goal`).
    pub drivers: Vec<BenefitTraceNodeOut>,
    /// The principles that influence a goal on the path (`principle -[influence]-> goal`).
    pub principles: Vec<BenefitTraceNodeOut>,
    /// The capabilities serving a value stream or realising a course of action on the path.
    pub capabilities: Vec<BenefitTraceNodeOut>,
    /// The value streams that realise the outcome (`value_stream -[realization]-> outcome`).
    pub value_streams: Vec<BenefitTraceNodeOut>,
    /// The campaigns realising a course of action on the path.
    pub campaigns: Vec<BenefitTraceCampaignOut>,
    /// The strategy sets the path's campaigns are anchored to.
    pub strategy_sets: Vec<BenefitTraceNodeOut>,
}

/// One `benefit_link` text reference resolved at read time to its row or element.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTraceRefOut {
    /// The `benefit_link` row the reference belongs to.
    pub benefit_link_id: String,
    /// The column the reference came from: `capability_ref`, `strategic_objective` or
    /// `operational_outcome`.
    pub column: String,
    /// The stored text, unchanged.
    pub reference: String,
    /// The resolved capability row or model element.
    pub resolved: BenefitTraceNodeOut,
}

/// One `benefit_link` text reference that resolved to nothing or to more than one row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTraceUnlinkedOut {
    /// The `benefit_link` row the reference belongs to.
    pub benefit_link_id: String,
    /// The column the reference came from.
    pub column: String,
    /// The stored text, unchanged.
    pub reference: String,
}

/// The `benefits.trace` read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTraceOut {
    /// The benefit profile read.
    pub benefit_profile_id: String,
    /// The benefit's programme anchor.
    pub programme_id: String,
    /// `linked` when at least one outcome element traces to the benefit profile, `unlinked`
    /// otherwise.
    pub status: String,
    /// The first linked outcome in deterministic order, or `null` when `status` is
    /// `unlinked`.
    pub outcome: Option<BenefitTraceNodeOut>,
    /// Every linked-outcome path, in deterministic order; empty when `unlinked`.
    pub paths: Vec<BenefitTracePathOut>,
    /// The `benefit_link` text references that resolved at read time.
    pub resolved: Vec<BenefitTraceRefOut>,
    /// The `benefit_link` text references that resolved to nothing or to more than one row.
    pub unlinked: Vec<BenefitTraceUnlinkedOut>,
}

fn element_key(meta: &Value) -> Option<String> {
    meta.get("key")
        .and_then(Value::as_str)
        .or_else(|| meta.get("id").and_then(Value::as_str))
        .map(str::to_owned)
}

fn element_node(element: &SnapshotElement) -> BenefitTraceNodeOut {
    BenefitTraceNodeOut {
        id: element.id.to_string(),
        kind: element.kind.clone(),
        key: element_key(&element.meta),
        name: element.name.clone(),
    }
}

fn sort_order(a: &BenefitTraceNodeOut, b: &BenefitTraceNodeOut) -> std::cmp::Ordering {
    a.key
        .as_deref()
        .unwrap_or_default()
        .cmp(b.key.as_deref().unwrap_or_default())
        .then_with(|| a.name.cmp(&b.name))
        .then_with(|| a.id.cmp(&b.id))
}

/// A deduplicating element collector that returns its elements in deterministic order.
#[derive(Default)]
struct Gathered {
    map: BTreeMap<Uuid, SnapshotElement>,
}

impl Gathered {
    fn add(&mut self, element: &SnapshotElement) {
        self.map
            .entry(element.id)
            .or_insert_with(|| element.clone());
    }

    fn ids(&self) -> BTreeSet<Uuid> {
        self.map.keys().copied().collect()
    }

    fn into_sorted(self) -> Vec<SnapshotElement> {
        let mut items: Vec<SnapshotElement> = self.map.into_values().collect();
        items.sort_by(|a, b| {
            element_key(&a.meta)
                .cmp(&element_key(&b.meta))
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.id.cmp(&b.id))
        });
        items
    }
}

/// The nodes one outcome reaches through the model graph (before campaigns and strategy
/// sets, which are typed rows joined through `trace_link` and the campaign columns).
struct OutcomeGraph {
    outcome: SnapshotElement,
    goals: Vec<SnapshotElement>,
    drivers: Vec<SnapshotElement>,
    principles: Vec<SnapshotElement>,
    value_streams: Vec<SnapshotElement>,
    capabilities: Vec<SnapshotElement>,
    course_actions: Vec<SnapshotElement>,
}

/// Walk the legal Motivation/Strategy edges from one outcome element in its model snapshot.
///
/// - `outcome -[realization]-> goal`
/// - `driver -[influence]-> goal`, `principle -[influence]-> goal`
/// - `value_stream -[realization]-> outcome`
/// - `course_of_action -[realization]-> goal`, `course_of_action -[realization]-> outcome`
/// - `capability -[serving]-> value_stream`, `capability -[realization]-> course_of_action`
fn outcome_graph(outcome: &SnapshotElement, snapshot: &ModelSnapshot) -> OutcomeGraph {
    let by_id: BTreeMap<Uuid, &SnapshotElement> = snapshot
        .elements
        .iter()
        .map(|element| (element.id, element))
        .collect();
    let relationships = &snapshot.relationships;

    let mut goals = Gathered::default();
    for relationship in relationships {
        if relationship.kind == "realization"
            && relationship.source_id == outcome.id
            && let Some(target) = by_id.get(&relationship.target_id)
            && target.kind == "goal"
        {
            goals.add(target);
        }
    }
    let goal_ids = goals.ids();

    let mut drivers = Gathered::default();
    let mut principles = Gathered::default();
    for relationship in relationships {
        if relationship.kind != "influence" || !goal_ids.contains(&relationship.target_id) {
            continue;
        }
        if let Some(source) = by_id.get(&relationship.source_id) {
            match source.kind.as_str() {
                "driver" => drivers.add(source),
                "principle" => principles.add(source),
                _ => {}
            }
        }
    }

    let mut value_streams = Gathered::default();
    for relationship in relationships {
        if relationship.kind == "realization"
            && relationship.target_id == outcome.id
            && let Some(source) = by_id.get(&relationship.source_id)
            && source.kind == "value_stream"
        {
            value_streams.add(source);
        }
    }

    let mut course_actions = Gathered::default();
    for relationship in relationships {
        if relationship.kind != "realization" {
            continue;
        }
        let Some(source) = by_id.get(&relationship.source_id) else {
            continue;
        };
        if source.kind != "course_of_action" {
            continue;
        }
        let target_is_goal = goal_ids.contains(&relationship.target_id);
        if target_is_goal || relationship.target_id == outcome.id {
            course_actions.add(source);
        }
    }
    let value_stream_ids = value_streams.ids();
    let course_action_ids = course_actions.ids();

    let mut capabilities = Gathered::default();
    for relationship in relationships {
        let Some(source) = by_id.get(&relationship.source_id) else {
            continue;
        };
        if source.kind != "capability" {
            continue;
        }
        let serves_value_stream =
            relationship.kind == "serving" && value_stream_ids.contains(&relationship.target_id);
        let realises_course_of_action = relationship.kind == "realization"
            && course_action_ids.contains(&relationship.target_id);
        if serves_value_stream || realises_course_of_action {
            capabilities.add(source);
        }
    }

    OutcomeGraph {
        outcome: outcome.clone(),
        goals: goals.into_sorted(),
        drivers: drivers.into_sorted(),
        principles: principles.into_sorted(),
        value_streams: value_streams.into_sorted(),
        capabilities: capabilities.into_sorted(),
        course_actions: course_actions.into_sorted(),
    }
}

fn normalise_reference(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Whether a model element matches a text reference by `meta.key`, `meta.id` or `name`
/// (trimmed, case-insensitive).
fn element_matches(row: &store::benefit_trace::ElementRefRow, needle: &str) -> bool {
    let meta_key = row
        .meta
        .get("key")
        .and_then(Value::as_str)
        .map(normalise_reference);
    let meta_id = row
        .meta
        .get("id")
        .and_then(Value::as_str)
        .map(normalise_reference);
    let name = normalise_reference(&row.name);
    meta_key.as_deref() == Some(needle) || meta_id.as_deref() == Some(needle) || name == needle
}

fn element_ref_node(row: &store::benefit_trace::ElementRefRow) -> BenefitTraceNodeOut {
    BenefitTraceNodeOut {
        id: row.id.to_string(),
        kind: row.kind.clone(),
        key: element_key(&row.meta),
        name: row.name.clone(),
    }
}

/// Resolve a `strategic_objective` / `operational_outcome` reference to exactly one model
/// element. The models of the linked outcome elements are tried first; when they hold no match
/// a unique tenant-wide match resolves, and zero or several matches are unresolved — never
/// guessed.
fn resolve_element_reference(
    rows: &[store::benefit_trace::ElementRefRow],
    scope: Option<&BTreeSet<Uuid>>,
    reference: &str,
) -> Option<BenefitTraceNodeOut> {
    let needle = normalise_reference(reference);
    if needle.is_empty() {
        return None;
    }
    let matching: Vec<&store::benefit_trace::ElementRefRow> = rows
        .iter()
        .filter(|row| element_matches(row, &needle))
        .collect();
    if let Some(scope) = scope {
        let scoped: Vec<&store::benefit_trace::ElementRefRow> = matching
            .iter()
            .copied()
            .filter(|row| scope.contains(&row.model_id))
            .collect();
        if scoped.len() == 1 {
            return Some(element_ref_node(scoped[0]));
        }
        if scoped.len() > 1 {
            return None;
        }
        // No match in the outcome's own model(s): a unique tenant-wide match may resolve.
    }
    if matching.len() != 1 {
        return None;
    }
    Some(element_ref_node(matching[0]))
}

/// Resolve a `capability_ref` to exactly one tenant `capability` row by `capability.code`.
fn resolve_capability_reference(
    rows: &[store::benefit_trace::CapabilityCodeRow],
) -> Option<BenefitTraceNodeOut> {
    if rows.len() != 1 {
        return None;
    }
    let row = &rows[0];
    Some(BenefitTraceNodeOut {
        id: row.id.to_string(),
        kind: "capability".to_owned(),
        key: Some(row.code.clone()),
        name: row.label.clone(),
    })
}

/// C-U5 — read the motivation-to-benefit path, the resolved `benefit_link` references and the
/// derived campaign lead counts for one benefit profile. Effect `read`: nothing is written.
#[crate::action(
    name = "benefits.trace",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_trace(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitTraceIn,
) -> Result<HandlerOutput<BenefitTraceOut>, ActionError> {
    let action = ctx.action;
    let anchor =
        store::benefit_trace::benefit_anchor_tx(&mut *tx, ctx.tenant, input.benefit_profile_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;

    let outcome_ids = store::benefit_trace::outcome_element_ids_tx(
        &mut *tx,
        ctx.tenant,
        input.benefit_profile_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;

    // Load each linked outcome element and its model snapshot (one snapshot per model).
    let mut snapshots: BTreeMap<Uuid, ModelSnapshot> = BTreeMap::new();
    let mut outcome_pairs: Vec<(Uuid, SnapshotElement)> = Vec::new();
    for id in outcome_ids {
        let element = store::model::get_element_tx(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| model_error(error, action))?;
        let Some(element) = element else {
            continue;
        };
        if element.kind != "outcome" {
            continue;
        }
        if let std::collections::btree_map::Entry::Vacant(entry) = snapshots.entry(element.model_id)
        {
            let snapshot = store::model::load_snapshot_tx(&mut *tx, ctx.tenant, element.model_id)
                .await
                .map_err(|error| model_error(error, action))?;
            entry.insert(snapshot);
        }
        if let Some(found) = snapshots
            .get(&element.model_id)
            .and_then(|snapshot| snapshot.elements.iter().find(|item| item.id == element.id))
        {
            outcome_pairs.push((element.model_id, found.clone()));
        }
    }
    outcome_pairs.sort_by(|(_, a), (_, b)| {
        element_key(&a.meta)
            .cmp(&element_key(&b.meta))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    outcome_pairs.dedup_by(|(_, a), (_, b)| a.id == b.id);

    let mut paths: Vec<BenefitTracePathOut> = Vec::new();
    for (model_id, outcome) in &outcome_pairs {
        let Some(snapshot) = snapshots.get(model_id) else {
            continue;
        };
        let graph = outcome_graph(outcome, snapshot);
        let course_action_ids: Vec<Uuid> = graph
            .course_actions
            .iter()
            .map(|element| element.id)
            .collect();
        let campaign_ids = store::benefit_trace::campaign_ids_realising_tx(
            &mut *tx,
            ctx.tenant,
            &course_action_ids,
        )
        .await
        .map_err(|error| store_error(error, action))?;

        let mut campaigns: Vec<BenefitTraceCampaignOut> = Vec::new();
        let mut strategy_sets: BTreeMap<Uuid, BenefitTraceNodeOut> = BTreeMap::new();
        for campaign_id in campaign_ids {
            let Some(row) =
                store::campaign::get_campaign_join_tx(&mut *tx, ctx.tenant, campaign_id)
                    .await
                    .map_err(|error| store_error(error, action))?
            else {
                continue;
            };
            let strategy_set = row.strategy_set_id.map(|set_id| {
                let node = BenefitTraceNodeOut {
                    id: set_id.to_string(),
                    kind: "strategy_set".to_owned(),
                    key: None,
                    name: row
                        .strategy_set_title
                        .clone()
                        .or_else(|| row.strategy_set_subject.clone())
                        .unwrap_or_default(),
                };
                strategy_sets.entry(set_id).or_insert_with(|| node.clone());
                node
            });
            campaigns.push(BenefitTraceCampaignOut {
                id: row.id.to_string(),
                kind: "campaign".to_owned(),
                name: row.name.clone(),
                strategy_set,
                lead_counts: BenefitTraceLeadCountsOut {
                    captured: row.captured_leads,
                    qualified: row.qualified_leads,
                    handed_over: row.handed_over_leads,
                },
            });
        }
        campaigns.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        let mut strategy_set_nodes: Vec<BenefitTraceNodeOut> =
            strategy_sets.into_values().collect();
        strategy_set_nodes.sort_by(sort_order);

        paths.push(BenefitTracePathOut {
            outcome: element_node(&graph.outcome),
            goals: graph.goals.iter().map(element_node).collect(),
            drivers: graph.drivers.iter().map(element_node).collect(),
            principles: graph.principles.iter().map(element_node).collect(),
            capabilities: graph.capabilities.iter().map(element_node).collect(),
            value_streams: graph.value_streams.iter().map(element_node).collect(),
            campaigns,
            strategy_sets: strategy_set_nodes,
        });
    }

    // Resolve the benefit_link text references at read time. The models of the linked outcomes
    // are tried first, then a unique tenant-wide match; a reference matching zero or several
    // rows is `unlinked`, never guessed.
    let links = store::benefit_trace::benefit_links_for_benefit_tx(
        &mut *tx,
        ctx.tenant,
        input.benefit_profile_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let outcome_models: BTreeSet<Uuid> = snapshots.keys().copied().collect();
    let scope: Option<&BTreeSet<Uuid>> = if outcome_models.is_empty() {
        None
    } else {
        Some(&outcome_models)
    };
    let element_rows = store::benefit_trace::model_elements_for_refs_tx(&mut *tx, ctx.tenant, None)
        .await
        .map_err(|error| store_error(error, action))?;

    let mut resolved: Vec<BenefitTraceRefOut> = Vec::new();
    let mut unlinked: Vec<BenefitTraceUnlinkedOut> = Vec::new();
    for link in &links {
        let link_id = link.id.to_string();
        let capability_rows = store::benefit_trace::capabilities_by_code_tx(
            &mut *tx,
            ctx.tenant,
            &link.capability_ref,
        )
        .await
        .map_err(|error| store_error(error, action))?;
        match resolve_capability_reference(&capability_rows) {
            Some(node) => resolved.push(BenefitTraceRefOut {
                benefit_link_id: link_id.clone(),
                column: "capability_ref".to_owned(),
                reference: link.capability_ref.clone(),
                resolved: node,
            }),
            None => unlinked.push(BenefitTraceUnlinkedOut {
                benefit_link_id: link_id.clone(),
                column: "capability_ref".to_owned(),
                reference: link.capability_ref.clone(),
            }),
        }
        for (column, reference) in [
            ("strategic_objective", &link.strategic_objective),
            ("operational_outcome", &link.operational_outcome),
        ] {
            match resolve_element_reference(&element_rows, scope, reference) {
                Some(node) => resolved.push(BenefitTraceRefOut {
                    benefit_link_id: link_id.clone(),
                    column: column.to_owned(),
                    reference: reference.clone(),
                    resolved: node,
                }),
                None => unlinked.push(BenefitTraceUnlinkedOut {
                    benefit_link_id: link_id.clone(),
                    column: column.to_owned(),
                    reference: reference.clone(),
                }),
            }
        }
    }

    let status = if paths.is_empty() {
        "unlinked".to_owned()
    } else {
        "linked".to_owned()
    };
    let outcome = paths.first().map(|path| path.outcome.clone());

    Ok(HandlerOutput::ok(BenefitTraceOut {
        benefit_profile_id: anchor.id.to_string(),
        programme_id: anchor.programme_id.to_string(),
        status,
        outcome,
        paths,
        resolved,
        unlinked,
    }))
}
