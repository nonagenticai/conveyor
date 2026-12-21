//! The derived delivery progress (conveyor#1112; SPEC_V2 §10.5.9).
//!
//! One read model over the work the snapshot already carries: every level from the work package
//! to the portfolio derives its completion from the level beneath, and the snapshot publishes it
//! as `work.progress`, so the studio, the game and the app screens read the same counts.
//!
//! **Completion is counted, never authored.** A work package is a card of the `delivery` card
//! type or one a `wbs_node(kind='work_package')` links to. A leaf is done when its lane is done
//! and its §5.8 DoD is fully evidenced; a parent is done when all of its children are done. A
//! done lane whose child is unfinished is `inconsistent`, and a done lane whose DoD is not
//! evidenced is `unproven`; neither counts. A project counts its **root** work packages only, so
//! a parent and its children are never both counted; the tranche, programme and portfolio sum
//! the projects beneath them. Runs are execution evidence, never completion: a succeeded run
//! closes nothing.
//!
//! Empty is explicit: a level with no root card carries `state: "empty"` and `done: 0, total: 0`,
//! which a client renders as "no work packages", never as 0%.

use std::collections::{BTreeMap, HashMap, HashSet};

use conveyor_domain::TenantId;
use conveyor_domain::work_package_spec::{WorkPackageSpecIn, validate};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{approval, work_package_spec};

/// The approved gate that carries the work package's acceptance evidence (SPEC_V2 §5.8).
const CARD_DONE_GATE: &str = "card_done";

/// The counts a level publishes.
#[derive(Clone, Copy, Default)]
struct Counts {
    done: u64,
    total: u64,
    /// Work packages carrying a published, valid §5.8 spec.
    spec_authored: u64,
    /// Work packages at this level (the denominator for `spec_authored`).
    spec_total: u64,
    evidenced: u64,
    scenarios: u64,
    unproven: u64,
    inconsistent: u64,
    execution: [u64; 5],
}

impl Counts {
    fn add(&mut self, other: &Counts) {
        self.done += other.done;
        self.total += other.total;
        self.spec_authored += other.spec_authored;
        self.spec_total += other.spec_total;
        self.evidenced += other.evidenced;
        self.scenarios += other.scenarios;
        self.unproven += other.unproven;
        self.inconsistent += other.inconsistent;
        for (slot, value) in self.execution.iter_mut().zip(other.execution) {
            *slot += value;
        }
    }

    /// `empty` when there is no root card, `completed` when every root is done.
    fn state(&self) -> &'static str {
        if self.total == 0 {
            "empty"
        } else if self.done == self.total {
            "completed"
        } else {
            "in_progress"
        }
    }

    fn json(&self) -> Value {
        json!({
            "done": self.done,
            "total": self.total,
            "state": self.state(),
            "execution": {
                "queued": self.execution[0],
                "running": self.execution[1],
                "succeeded": self.execution[2],
                "failed": self.execution[3],
                "cancelled": self.execution[4],
            },
            "scenarios": {"evidenced": self.evidenced, "total": self.scenarios},
            "specs": {"authored": self.spec_authored, "total": self.spec_total},
            "unproven": self.unproven,
            "inconsistent": self.inconsistent,
        })
    }
}

/// One card's completion and evidence, as the traversal computes it.
#[derive(Clone, Copy, Default)]
struct CardState {
    done: bool,
    unproven: bool,
    inconsistent: bool,
    spec_authored: bool,
    scenarios_total: u64,
    scenarios_evidenced: u64,
    execution: [u64; 5],
}

/// Build `work.progress` from the snapshot's already-filtered rows.
///
/// The rows are the same JSON the snapshot publishes; this function adds nothing to them and
/// reads no tenant row the snapshot excluded. It queries only the §5.8 spec and the approved
/// `card_done` gate for the work-package cards.
// The projection takes the snapshot's nine row sets as named slices; grouping them would only
// re-spell the JSON section names at the call site.
#[allow(clippy::too_many_arguments)]
pub async fn work_progress(
    conn: &mut PgConnection,
    tenant: TenantId,
    programmes: &Value,
    projects: &Value,
    boards: &Value,
    lists: &Value,
    cards: &Value,
    card_types: &Value,
    runs: &Value,
    tranches: &Value,
    wbs_nodes: &Value,
) -> Result<Value, sqlx::Error> {
    let board_project: HashMap<Uuid, Uuid> = array(boards)
        .iter()
        .filter_map(|row| Some((uuid_field(row, "id")?, uuid_field(row, "project_id")?)))
        .collect();
    let list_kind: HashMap<Uuid, String> = array(lists)
        .iter()
        .filter_map(|row| {
            Some((
                uuid_field(row, "id")?,
                row.get("kind")?.as_str()?.to_owned(),
            ))
        })
        .collect();
    let type_code: HashMap<Uuid, String> = array(card_types)
        .iter()
        .filter_map(|row| {
            Some((
                uuid_field(row, "id")?,
                row.get("code")?.as_str()?.to_owned(),
            ))
        })
        .collect();
    let wbs_work_packages: HashSet<Uuid> = array(wbs_nodes)
        .iter()
        .filter(|row| row.get("kind").and_then(Value::as_str) == Some("work_package"))
        .filter_map(|row| uuid_field(row, "card_id"))
        .collect();
    let card_by_id: HashMap<Uuid, &Value> = array(cards)
        .iter()
        .filter_map(|row| Some((uuid_field(row, "id")?, row)))
        .collect();
    let card_ids: HashSet<Uuid> = card_by_id.keys().copied().collect();
    let card_project: HashMap<Uuid, Uuid> = card_by_id
        .iter()
        .filter_map(|(id, row)| Some((*id, *board_project.get(&uuid_field(row, "board_id")?)?)))
        .collect();
    let mut children: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (id, row) in &card_by_id {
        if let Some(parent) = parent_of(row) {
            children.entry(parent).or_default().push(*id);
        }
    }
    let mut execution_by_card: HashMap<Uuid, [u64; 5]> = HashMap::new();
    for run in array(runs) {
        let Some(card_id) = uuid_field(run, "card_id") else {
            continue;
        };
        let slot = execution_by_card.entry(card_id).or_default();
        match run.get("status").and_then(Value::as_str) {
            Some("queued") => slot[0] += 1,
            Some("running") => slot[1] += 1,
            Some("succeeded") => slot[2] += 1,
            Some("failed") => slot[3] += 1,
            Some("cancelled") => slot[4] += 1,
            _ => {}
        }
    }
    let is_work_package = |id: Uuid| -> bool {
        let delivery = card_by_id
            .get(&id)
            .and_then(|card| uuid_field(card, "card_type_id"))
            .and_then(|card_type| type_code.get(&card_type))
            .is_some_and(|code| code == "delivery");
        delivery || wbs_work_packages.contains(&id)
    };

    // Post-order over the card forest: the leaves read the §5.8 evidence, the parents read their
    // children. A card whose parent is outside the filtered card set is a root.
    let mut states: HashMap<Uuid, CardState> = HashMap::new();
    let mut stack: Vec<(Uuid, bool)> = Vec::new();
    for id in &card_ids {
        let root = parent_of(card_by_id[id])
            .map(|parent| !card_ids.contains(&parent))
            .unwrap_or(true);
        if root {
            stack.push((*id, false));
        }
    }
    while let Some((id, visited)) = stack.pop() {
        if states.contains_key(&id) {
            continue;
        }
        if !visited {
            stack.push((id, true));
            for child in children.get(&id).into_iter().flatten() {
                if !states.contains_key(child) {
                    stack.push((*child, false));
                }
            }
            continue;
        }
        let card = card_by_id[&id];
        let lane = lane_done(card, &list_kind);
        let execution = execution_by_card.get(&id).copied().unwrap_or_default();
        let child_ids = children.get(&id).cloned().unwrap_or_default();
        let work_package = is_work_package(id);
        let (spec_authored, scenarios_total, scenarios_evidenced) = if work_package {
            card_spec(conn, tenant, id).await?
        } else {
            (false, 0, 0)
        };
        let state = if child_ids.is_empty() {
            let proven =
                work_package && scenarios_total > 0 && scenarios_evidenced == scenarios_total;
            CardState {
                done: if work_package { lane && proven } else { lane },
                unproven: work_package && lane && !proven,
                inconsistent: false,
                spec_authored,
                scenarios_total,
                scenarios_evidenced,
                execution,
            }
        } else {
            let all = child_ids
                .iter()
                .all(|child| states.get(child).map(|state| state.done).unwrap_or(false));
            CardState {
                done: all,
                unproven: false,
                inconsistent: lane && !all,
                spec_authored,
                scenarios_total,
                scenarios_evidenced,
                execution,
            }
        };
        states.insert(id, state);
    }

    let work_package_ids: Vec<Uuid> = card_ids
        .iter()
        .copied()
        .filter(|id| is_work_package(*id))
        .collect();

    let mut project_counts: HashMap<Uuid, Counts> = HashMap::new();
    let mut project_json: BTreeMap<String, Value> = BTreeMap::new();
    for project in array(projects) {
        let Some(project_id) = uuid_field(project, "id") else {
            continue;
        };
        let members: Vec<Uuid> = work_package_ids
            .iter()
            .copied()
            .filter(|id| card_project.get(id) == Some(&project_id))
            .collect();
        let roots: Vec<Uuid> = members
            .iter()
            .copied()
            .filter(|id| {
                parent_of(card_by_id[id])
                    .map(|parent| !is_work_package(parent))
                    .unwrap_or(true)
            })
            .collect();
        let mut counts = Counts {
            total: roots.len() as u64,
            done: roots
                .iter()
                .filter(|id| states.get(id).is_some_and(|state| state.done))
                .count() as u64,
            ..Counts::default()
        };
        for id in &members {
            let state = states.get(id).copied().unwrap_or_default();
            counts.spec_total += 1;
            counts.spec_authored += u64::from(state.spec_authored);
            counts.scenarios += state.scenarios_total;
            counts.evidenced += state.scenarios_evidenced;
            counts.unproven += u64::from(state.unproven);
            counts.inconsistent += u64::from(state.inconsistent);
            for (slot, value) in counts.execution.iter_mut().zip(state.execution) {
                *slot += value;
            }
        }
        project_counts.insert(project_id, counts);
        project_json.insert(project_id.to_string(), counts.json());
    }

    let mut programme_counts: HashMap<Uuid, Counts> = HashMap::new();
    let mut programme_json: BTreeMap<String, Value> = BTreeMap::new();
    for programme in array(programmes) {
        let Some(programme_id) = uuid_field(programme, "id") else {
            continue;
        };
        let mut counts = Counts::default();
        for project in array(projects) {
            if uuid_field(project, "programme_id") == Some(programme_id)
                && let Some(member) =
                    uuid_field(project, "id").and_then(|id| project_counts.get(&id))
            {
                counts.add(member);
            }
        }
        programme_counts.insert(programme_id, counts);
        programme_json.insert(programme_id.to_string(), counts.json());
    }

    let mut tranche_counts: HashMap<Uuid, Counts> = HashMap::new();
    let mut tranche_json: BTreeMap<String, Value> = BTreeMap::new();
    for tranche in array(tranches) {
        let (Some(tranche_id), Some(programme_id)) = (
            uuid_field(tranche, "id"),
            uuid_field(tranche, "programme_id"),
        ) else {
            continue;
        };
        let number = tranche.get("number").and_then(Value::as_u64);
        let mut counts = Counts::default();
        for project in array(projects) {
            if uuid_field(project, "programme_id") == Some(programme_id)
                && tranche_number(project) == number
                && let Some(member) =
                    uuid_field(project, "id").and_then(|id| project_counts.get(&id))
            {
                counts.add(member);
            }
        }
        tranche_counts.insert(tranche_id, counts);
        tranche_json.insert(tranche_id.to_string(), counts.json());
    }

    // Portfolio = the counted programmes + the counted standalone projects. Draft and archived
    // rows are not work in flight and are not counted; they stay visible in the project map.
    let mut portfolio = Counts::default();
    for programme in array(programmes) {
        if !matches!(status(programme), "draft" | "archived")
            && let Some(counts) =
                uuid_field(programme, "id").and_then(|id| programme_counts.get(&id))
        {
            portfolio.add(counts);
        }
    }
    for project in array(projects) {
        if uuid_field(project, "programme_id").is_none()
            && matches!(status(project), "active" | "paused" | "closed")
            && let Some(counts) = uuid_field(project, "id").and_then(|id| project_counts.get(&id))
        {
            portfolio.add(counts);
        }
    }

    let mut card_json: BTreeMap<String, Value> = BTreeMap::new();
    for id in &work_package_ids {
        let state = states.get(id).copied().unwrap_or_default();
        let counts = Counts {
            done: u64::from(state.done),
            total: 1,
            spec_authored: u64::from(state.spec_authored),
            spec_total: 1,
            evidenced: state.scenarios_evidenced,
            scenarios: state.scenarios_total,
            unproven: u64::from(state.unproven),
            inconsistent: u64::from(state.inconsistent),
            execution: state.execution,
        };
        card_json.insert(id.to_string(), counts.json());
    }

    Ok(json!({
        "portfolio": portfolio.json(),
        "programme": programme_json,
        "tranche": tranche_json,
        "project": project_json,
        "card": card_json,
    }))
}

/// The card's §5.8 spec: whether it is authored and valid, and its (scenarios, evidenced).
///
/// A card with no spec has no evidence; a stored spec that no longer validates is treated the
/// same way (the standard's read model never invents a scenario).
async fn card_spec(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<(bool, u64, u64), sqlx::Error> {
    let Some(record) = work_package_spec::get_tx(conn, tenant, card_id)
        .await
        .map_err(|error| match error {
            work_package_spec::WorkPackageSpecStoreError::Database(error) => error,
            other => sqlx::Error::Protocol(format!("work_package_spec: {other}")),
        })?
    else {
        return Ok((false, 0, 0));
    };
    let input = WorkPackageSpecIn {
        story_persona: record.story_persona,
        story_action: record.story_action,
        story_benefit: record.story_benefit,
        feature: record.feature,
        dor: record.dor,
    };
    let scenarios = match validate(&input) {
        Ok(scenarios) => scenarios,
        Err(_) => return Ok((false, 0, 0)),
    };
    let meta = approval::approved_card_gate_meta_tx(conn, tenant, card_id, CARD_DONE_GATE).await?;
    let evidence: Vec<Value> = meta
        .as_ref()
        .and_then(|meta| meta.get("evidence"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let rows =
        work_package_spec::verified_dod_tx(conn, tenant, card_id, &scenarios, &evidence).await?;
    Ok((
        true,
        scenarios.len() as u64,
        rows.iter().filter(|row| row.verified).count() as u64,
    ))
}

fn array(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn uuid_field(row: &Value, key: &str) -> Option<Uuid> {
    row.get(key)
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text).ok())
}

/// The tenant's derived `work.progress` document, read live from the tenant's own rows.
///
/// The snapshot derives the same document (`snapshot.rs`) from the already-filtered public
/// rows; the signed-in app reads its tenant's rows through the owning read action
/// (`portfolio.in_flight`), so the counts it renders are the server's, never re-derived here.
/// Every level — portfolio, programme, tranche, project, card — is the shape [`work_progress`]
/// builds: integer `done`/`total`/`state`, `execution`, `scenarios`, `specs`, `unproven` and
/// `inconsistent`.
pub async fn work_progress_tenant_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Value, sqlx::Error> {
    let tenant_id = tenant.as_uuid();
    let programmes = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, status FROM programme WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let projects = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, status, meta FROM project WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let boards = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, project_id FROM board WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let lists = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, kind FROM list WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let cards = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, board_id, list_id, card_type_id, parent_card_id, archived_at
               FROM card WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let card_types = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, code FROM card_type WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let runs = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM (
             SELECT card_id, status FROM run WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let tranches = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM (
             SELECT id, programme_id, number FROM programme_tranche WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    let wbs_nodes = tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM (
             SELECT kind, card_id FROM wbs_node WHERE tenant_id = $1
         ) t",
        tenant_id,
    )
    .await?;
    work_progress(
        &mut *conn,
        tenant,
        &programmes,
        &projects,
        &boards,
        &lists,
        &cards,
        &card_types,
        &runs,
        &tranches,
        &wbs_nodes,
    )
    .await
}

/// Each project's observed activity window — the actuals a Gantt bar is drawn from: min/max over
/// its cards' create/list-change/archive events and its runs' create/start/finish events. A
/// project with no event is absent from the array (the row says "no dated activity", never a bar
/// invented from `project.created_at`). Same query as the snapshot's `project_activity`.
pub async fn project_activity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Value, sqlx::Error> {
    tenant_rows(
        &mut *conn,
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.project_id), '[]'::jsonb) FROM (
             SELECT project_id, min(ts) AS started_at, max(ts) AS last_activity_at
               FROM (
                    SELECT b.project_id, c.created_at AS ts
                      FROM board b JOIN card c ON c.board_id = b.id AND c.tenant_id = b.tenant_id
                     WHERE b.tenant_id = $1
                    UNION ALL
                    SELECT b.project_id, c.list_changed_at
                      FROM board b JOIN card c ON c.board_id = b.id AND c.tenant_id = b.tenant_id
                     WHERE b.tenant_id = $1
                    UNION ALL
                    SELECT b.project_id, c.archived_at
                      FROM board b JOIN card c ON c.board_id = b.id AND c.tenant_id = b.tenant_id
                     WHERE b.tenant_id = $1 AND c.archived_at IS NOT NULL
                    UNION ALL
                    SELECT r.project_id, r.created_at FROM run r WHERE r.tenant_id = $1
                    UNION ALL
                    SELECT r.project_id, r.started_at
                      FROM run r WHERE r.tenant_id = $1 AND r.started_at IS NOT NULL
                    UNION ALL
                    SELECT r.project_id, r.finished_at
                      FROM run r WHERE r.tenant_id = $1 AND r.finished_at IS NOT NULL
               ) events
              WHERE project_id IS NOT NULL
              GROUP BY project_id
         ) t",
        tenant.as_uuid(),
    )
    .await
}

async fn tenant_rows(
    conn: &mut PgConnection,
    sql: &'static str,
    tenant_id: Uuid,
) -> Result<Value, sqlx::Error> {
    sqlx::query_scalar::<_, Value>(sql)
        .bind(tenant_id)
        .fetch_one(&mut *conn)
        .await
}

fn status(row: &Value) -> &str {
    row.get("status").and_then(Value::as_str).unwrap_or("")
}

fn parent_of(card: &Value) -> Option<Uuid> {
    uuid_field(card, "parent_card_id")
}

fn tranche_number(project: &Value) -> Option<u64> {
    project
        .get("meta")
        .and_then(|meta| meta.get("tranche"))
        .and_then(|value| {
            value
                .as_u64()
                .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        })
}

fn lane_done(card: &Value, list_kind: &HashMap<Uuid, String>) -> bool {
    if card
        .get("archived_at")
        .is_some_and(|value| !value.is_null())
    {
        return true;
    }
    uuid_field(card, "list_id")
        .and_then(|id| list_kind.get(&id))
        .is_some_and(|kind| kind == "done" || kind == "archive")
}
