//! M6 — Growth capability: measured-case gates, disposition register, and decision records.
//!
//! @verify=M6-CASE A reopen requires a measured case attached
//! @verify=M6-REFUSAL An unmeasured reopen is refused and recorded
//! @verify=M6-DISPOSITION Every surface has a disposition (reuse, rewrite, or drop)
//! @verify=M6-DECISION A reopen is a decision with case, cost, and scope
//! @verify=M6-CASE-RECORDED The refusal for an unmeasured reopen is recorded
//! @verify=M6-DISPOSITION-REGISTER Every Twenty and growth surface has a disposition
//! @verify=M6-DECISION-COST A reopen decision names the case, the cost and the scope
//!
//! `cargo test -p conveyor-actions --test m6`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use std::collections::BTreeSet;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// The stable code of a refusal: the first field error's `code`, else the problem `type`.
///
/// A schema/handler refusal (`422 action-invalid-input`) carries `errors[]`; a typed conflict
/// (`409`) carries only `type`. Both are RFC 9457 problems, so this reads the one that is set.
fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .or_else(|| body["type"].as_str())
        .unwrap_or_else(|| panic!("no error code in {body}"))
}

/// A CLOSED project carrying `meta`, inserted directly so the lifecycle state under test is
/// exact: `projects.reopen` is the subject, and closing through the actions would couple these
/// tests to the closure-gate rules. This is the same prepared row
/// `crates/actions/tests/rework_path.rs` uses for the reopen contract.
async fn closed_project(pg: &support::Pg, tenant_id: Uuid, meta: Value) -> String {
    let key = format!("M6-{}", Uuid::now_v7().simple());
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, meta)
         VALUES ($1, $2, 'M6 growth project', 'closed', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(&key)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the closed M6 project");
    id.to_string()
}

/// M6-CASE: A reopen requires a measured case attached.
///
/// The case a reopen must carry is the governance record on `ProjectReopenIn` — a non-empty
/// `reason`, `decision_ref`, `cost` and `scope` (`crates/actions/src/board/views.rs`).
/// `projects.reopen` refuses a blank reason or decision reference with a typed `422`
/// (`crates/actions/src/board/projects.rs::projects_reopen`) and its transaction rolls back, so
/// the project stays `closed` (proved by the `projects.get` read at the end). The *measured
/// evidence* the case cites lives in the decision document itself; this action records the
/// reference to it, not the measurement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_case_required() {
    let (pg, running, seeded) = fixture().await;
    let project = closed_project(&pg, seeded.tenant_id, json!({"viability": "rework"})).await;

    // A blank reason is no case at all.
    let (status, blank_reason) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "   ",
                "decision_ref": "DR-M6-1",
                "cost": "measured cost for the M6 case",
                "scope": "the M6 autonomy-governance gap",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{blank_reason}");
    assert_eq!(error_code(&blank_reason), "required", "{blank_reason}");
    assert_eq!(
        blank_reason["errors"][0]["field"].as_str(),
        Some("reason"),
        "the refusal names the missing case field: {blank_reason}"
    );

    // A blank decision reference is no authorising decision.
    let (status, blank_decision) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "the measured gap is confirmed",
                "decision_ref": "   ",
                "cost": "measured cost for the M6 case",
                "scope": "the M6 autonomy-governance gap",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{blank_decision}");
    assert_eq!(error_code(&blank_decision), "required", "{blank_decision}");
    assert_eq!(
        blank_decision["errors"][0]["field"].as_str(),
        Some("decision_ref"),
        "the refusal names the missing decision field: {blank_decision}"
    );

    // Neither refused call reopened the project: a reopen without its case writes nothing.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["status"].as_str(),
        Some("closed"),
        "a reopen without its case leaves the project closed: {view}"
    );
}

/// M6-REFUSAL: An unmeasured reopen is refused and recorded.
///
/// A closed project whose `meta.viability` is not exactly `rework` carries no measured reopen
/// verdict. `projects.reopen` refuses it `409 rework_verdict_missing`, naming the disposition it
/// actually carries (`crates/actions/src/board/projects.rs:849-865`), and writes nothing to the
/// row. The refusal is itself recorded: the invocation boundary appends a `refused` audit event
/// on the handler-error path (`crates/actions/src/invoke.rs:3867-3875`), readable through
/// `audit.list` (`crates/actions/src/handlers.rs:634-644`). That is the durable "recorded"
/// record this scenario claims.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_refusal_recorded() {
    let (pg, running, seeded) = fixture().await;
    let project = closed_project(&pg, seeded.tenant_id, json!({"viability": "retire"})).await;

    let (status, refused) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "the measured gap is confirmed",
                "decision_ref": "DR-M6-2",
                "cost": "measured cost for the M6 case",
                "scope": "the M6 autonomy-governance gap",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        error_code(&refused),
        "rework_verdict_missing",
        "the refusal carries its typed code: {refused}"
    );
    assert!(
        refused.to_string().contains("retire"),
        "the refusal names the disposition the project carries: {refused}"
    );

    // The project keeps its measured disposition and gains no reopen record: the refusal wrote
    // nothing.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let meta = &output(&view)["project"]["meta"];
    assert_eq!(
        meta["viability"].as_str(),
        Some("retire"),
        "the disposition is unchanged by the refused reopen: {view}"
    );
    assert!(
        meta.get("reopen_reason").is_none()
            && meta.get("reopen_decision_ref").is_none()
            && meta.get("reopen_cost").is_none()
            && meta.get("reopen_scope").is_none(),
        "a refused reopen records no reopen: {view}"
    );

    // The refusal is durable and readable as an audit event.
    let (status, audit) = running
        .invoke("audit.list", TOKEN, json!({"limit": 50}), None, None, None)
        .await;
    assert_eq!(status, 200, "{audit}");
    let row = output(&audit)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|row| {
            row["action"].as_str() == Some("projects.reopen")
                && row["status"].as_str() == Some("refused")
        })
        .unwrap_or_else(|| panic!("no recorded refusal in {audit}"));
    assert_eq!(
        row["details"]["outcome"].as_str(),
        Some("refused"),
        "the audit row records the refused outcome: {audit}"
    );
}

/// M6-DISPOSITION: Every surface has a disposition (reuse, rewrite, or drop).
///
/// This test proves the register mechanics that carry a disposition: the project's `viability`
/// verdict lives in a closed register with exactly one writer. `projects.programme_meta` writes
/// the programme-owned key and answers the merged value
/// (`crates/actions/src/board/projects.rs::projects_programme_meta`); `projects.get` reads it
/// back; the general edit `projects.update` refuses the key (`422 meta_key_protected`); and the
/// programme writer refuses any key it does not own (`422 meta_key_not_programme`). The
/// Twenty/growth per-surface register itself is the document artefact
/// (`docs/plans/merqi/M6/disposition-register.md`), proved by
/// `m6_disposition_register_complete` below.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_disposition_register() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("M6 disposition {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = text(output(&created), "id");
    let version = output(&created)["version"]
        .as_i64()
        .expect("the created project's version");

    // The disposition is published through the programme's own writer.
    let (status, published) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"viability": "rework"}}),
            Some(&version.to_string()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(
        output(&published)["project"]["meta"]["viability"].as_str(),
        Some("rework"),
        "the programme writer answers the published disposition: {published}"
    );

    // ... and it is read back through the ordinary read.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["meta"]["viability"].as_str(),
        Some("rework"),
        "the disposition is recorded on the project: {view}"
    );

    // No general edit may write the programme-owned disposition.
    let (status, protected) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "meta": {"viability": "retire"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{protected}");
    assert_eq!(error_code(&protected), "meta_key_protected", "{protected}");
    assert_eq!(
        protected["errors"][0]["field"].as_str(),
        Some("meta"),
        "the refusal names the meta field: {protected}"
    );

    // The programme writer refuses a key it does not own: the register is a closed set.
    let (status, not_programme) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"drop": true}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{not_programme}");
    assert_eq!(
        error_code(&not_programme),
        "meta_key_not_programme",
        "an unowned disposition key is refused: {not_programme}"
    );
}

/// M6-DECISION: A reopen is a decision with case, cost, and scope.
///
/// The reopen moves a closed project back to `active` and records the decision on the row:
/// `meta.reopen_reason` (the case), `meta.reopen_decision_ref` (the authorising decision),
/// `meta.reopen_cost` (the measured cost), `meta.reopen_scope` (the scope) and
/// `meta.reopened_at` (when it was taken), scoped to the project row it moved
/// (`crates/actions/src/board/projects.rs::projects_reopen` and
/// `crates/store/src/project.rs::reopen_project_tx`). The decision itself is durable: a second
/// read through `projects.get` returns the same record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_decision_record() {
    let (pg, running, seeded) = fixture().await;
    let project = closed_project(&pg, seeded.tenant_id, json!({"viability": "rework"})).await;

    let (status, reopened) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "the autonomy-governance gap is confirmed by measurement",
                "decision_ref": "DR-M6-1",
                "cost": "$4800 measured",
                "scope": "the M6 autonomy-governance gap",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{reopened}");
    let view = output(&reopened);
    assert_eq!(
        view["project"]["id"].as_str(),
        Some(project.as_str()),
        "the decision is scoped to the reopened project: {reopened}"
    );
    assert_eq!(
        view["project"]["status"].as_str(),
        Some("active"),
        "the reopen moves the project out of closed: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_reason"].as_str(),
        Some("the autonomy-governance gap is confirmed by measurement"),
        "the case is recorded: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_decision_ref"].as_str(),
        Some("DR-M6-1"),
        "the authorising decision is recorded: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_cost"].as_str(),
        Some("$4800 measured"),
        "the measured cost is recorded: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_scope"].as_str(),
        Some("the M6 autonomy-governance gap"),
        "the scope is recorded: {reopened}"
    );
    assert!(
        view["project"]["meta"]["reopened_at"].is_string(),
        "the decision carries its timestamp: {reopened}"
    );

    // The decision is durable, not just the response body.
    let (status, read) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(
        output(&read)["project"]["meta"]["reopen_decision_ref"].as_str(),
        Some("DR-M6-1"),
        "the decision record survives a second read: {read}"
    );
    assert_eq!(
        output(&read)["project"]["meta"]["reopen_cost"].as_str(),
        Some("$4800 measured"),
        "the measured cost survives a second read: {read}"
    );
    assert_eq!(
        output(&read)["project"]["meta"]["reopen_scope"].as_str(),
        Some("the M6 autonomy-governance gap"),
        "the scope survives a second read: {read}"
    );
}

/// Parse the rows of one Markdown table, identified by its exact header line.
///
/// Cells are separated by `|`; the separator row and any blank outer cells are skipped. The
/// register tables keep one row per line and never embed a pipe inside a cell.
fn table_rows(doc: &str, header: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in doc.lines() {
        let line = line.trim();
        if line == header {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if !line.starts_with('|') {
            break;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().to_owned())
            .collect();
        if cells
            .iter()
            .all(|cell| cell.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        rows.push(cells);
    }
    rows
}

/// M6-CASE-RECORDED: The refusal for an unmeasured reopen is recorded.
///
/// A blank `reason` is still a string, so it passes the input schema and reaches the handler.
/// `projects.reopen` refuses it `422 required` naming `reason` and rolls its transaction back,
/// leaving the project `closed`. The invocation boundary records the refusal as a durable
/// `refused` audit row carrying the request id and the refused outcome, readable through
/// `audit.list`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_case_refusal_recorded() {
    let (pg, running, seeded) = fixture().await;
    let project = closed_project(&pg, seeded.tenant_id, json!({"viability": "rework"})).await;
    let request_id = format!("rid-m6-case-{}", Uuid::now_v7().simple());

    let (status, refused) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "   ",
                "decision_ref": "DR-M6-3",
                "cost": "measured cost for the M6 case",
                "scope": "the M6 autonomy-governance gap",
            }),
            None,
            None,
            Some(&request_id),
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"].as_str(),
        Some("reason"),
        "the refusal names the blank reason field: {refused}"
    );
    assert_eq!(error_code(&refused), "required", "{refused}");

    // The refusal rolls back, so a reopen without its case writes nothing.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["status"].as_str(),
        Some("closed"),
        "a refused reopen leaves the project closed: {view}"
    );

    // The refusal is durable and readable as an audit event.
    let (status, audit) = running
        .invoke("audit.list", TOKEN, json!({"limit": 50}), None, None, None)
        .await;
    assert_eq!(status, 200, "{audit}");
    let row = output(&audit)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|row| {
            row["action"].as_str() == Some("projects.reopen")
                && row["status"].as_str() == Some("refused")
                && row["request_id"].as_str() == Some(request_id.as_str())
        })
        .unwrap_or_else(|| panic!("no recorded refusal for request {request_id} in {audit}"));
    assert_eq!(
        row["details"]["outcome"].as_str(),
        Some("refused"),
        "the audit row records the refused outcome: {audit}"
    );
    assert!(
        row["details"]["duration_ms"].is_number(),
        "the audit row carries its outcome details: {audit}"
    );
}

/// M6-DISPOSITION-REGISTER: Every Twenty and growth surface has a disposition.
///
/// The register (`docs/plans/merqi/M6/disposition-register.md`) carries the inventory table
/// (ID, surface, source) and one disposition table row (ID, surface, disposition, basis,
/// signature) per inventory surface. Every disposition is one of `reuse`, `rewrite` or `drop`;
/// the IDs match; every basis is non-empty; and every signature is `pending` because no session
/// signs the register.
#[test]
fn m6_disposition_register_complete() {
    const DOC: &str = include_str!("../../../docs/plans/merqi/M6/disposition-register.md");
    let inventory = table_rows(DOC, "| ID | Surface | Source |");
    let dispositions = table_rows(DOC, "| ID | Surface | Disposition | Basis | Signature |");
    assert!(
        !inventory.is_empty(),
        "the Twenty and growth inventory table is present and non-empty"
    );
    assert_eq!(
        inventory.len(),
        dispositions.len(),
        "every inventory surface has exactly one disposition row"
    );

    let mut seen = BTreeSet::new();
    for (inv, disp) in inventory.iter().zip(dispositions.iter()) {
        assert_eq!(
            inv.len(),
            3,
            "the inventory row names ID, surface and source: {inv:?}"
        );
        assert_eq!(
            disp.len(),
            5,
            "the disposition row names ID, surface, disposition, basis and signature: {disp:?}"
        );
        assert_eq!(inv[0], disp[0], "the IDs match: {inv:?} vs {disp:?}");
        assert_eq!(inv[1], disp[1], "the surfaces match: {inv:?} vs {disp:?}");
        assert!(
            seen.insert(inv[0].clone()),
            "the inventory ID {} is unique",
            inv[0]
        );
        assert!(!inv[1].is_empty(), "row {} names its surface", inv[0]);
        assert!(!inv[2].is_empty(), "row {} names its source", inv[0]);
        assert!(
            matches!(disp[2].as_str(), "reuse" | "rewrite" | "drop"),
            "row {} disposition {:?} is reuse, rewrite or drop",
            disp[0],
            disp[2]
        );
        assert!(
            !disp[3].is_empty(),
            "row {} carries a non-empty basis",
            disp[0]
        );
        assert_eq!(
            disp[4], "pending",
            "row {} signature is pending: no session signs the register",
            disp[0]
        );
    }
}

/// M6-DECISION-COST: A reopen decision names the case, the cost and the scope.
///
/// `projects.reopen` refuses a blank `cost` or `scope` with `422 required` naming the field,
/// and leaves the project `closed`. A reopen with both carries `meta.reopen_cost` and
/// `meta.reopen_scope` beside the existing `meta.reopen_reason`, `meta.reopen_decision_ref` and
/// `meta.reopened_at`; the decision is durable through `projects.get`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m6_decision_cost_recorded() {
    let (pg, running, seeded) = fixture().await;
    let project = closed_project(&pg, seeded.tenant_id, json!({"viability": "rework"})).await;

    // A blank measured cost is refused before any write.
    let (status, blank_cost) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "the autonomy-governance gap is confirmed by measurement",
                "decision_ref": "DR-M6-4",
                "cost": "   ",
                "scope": "the M6 autonomy-governance gap",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{blank_cost}");
    assert_eq!(error_code(&blank_cost), "required", "{blank_cost}");
    assert_eq!(
        blank_cost["errors"][0]["field"].as_str(),
        Some("cost"),
        "the refusal names the blank cost field: {blank_cost}"
    );

    // A blank scope is refused too.
    let (status, blank_scope) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": "the autonomy-governance gap is confirmed by measurement",
                "decision_ref": "DR-M6-4",
                "cost": "$4800 measured (M1 facts + M2 pricing)",
                "scope": "   ",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{blank_scope}");
    assert_eq!(error_code(&blank_scope), "required", "{blank_scope}");
    assert_eq!(
        blank_scope["errors"][0]["field"].as_str(),
        Some("scope"),
        "the refusal names the blank scope field: {blank_scope}"
    );

    // The refusals wrote nothing: the project stays closed.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["status"].as_str(),
        Some("closed"),
        "a reopen without its cost and scope leaves the project closed: {view}"
    );

    let cost = "$4800 measured (M1 facts + M2 pricing)";
    let scope = "the M6 autonomy-governance gap in the growth application";
    let reason = "the autonomy-governance gap is confirmed by measurement";
    let (status, reopened) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
                "reason": reason,
                "decision_ref": "DR-M6-4",
                "cost": cost,
                "scope": scope,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{reopened}");
    let view = output(&reopened);
    assert_eq!(
        view["project"]["meta"]["reopen_reason"].as_str(),
        Some(reason),
        "the case is recorded: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_decision_ref"].as_str(),
        Some("DR-M6-4"),
        "the authorising decision is recorded: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_cost"].as_str(),
        Some(cost),
        "the measured cost is recorded: {reopened}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_scope"].as_str(),
        Some(scope),
        "the scope is recorded: {reopened}"
    );
    assert!(
        view["project"]["meta"]["reopened_at"].is_string(),
        "the decision carries its timestamp: {reopened}"
    );

    // The decision is durable, not just the response body.
    let (status, read) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let meta = &output(&read)["project"]["meta"];
    assert_eq!(meta["reopen_reason"].as_str(), Some(reason), "{read}");
    assert_eq!(
        meta["reopen_decision_ref"].as_str(),
        Some("DR-M6-4"),
        "{read}"
    );
    assert_eq!(meta["reopen_cost"].as_str(), Some(cost), "{read}");
    assert_eq!(meta["reopen_scope"].as_str(), Some(scope), "{read}");
    assert!(meta["reopened_at"].is_string(), "{read}");
}
