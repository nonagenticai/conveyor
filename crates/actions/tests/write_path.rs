//! #508 — the write path refuses its bypasses.
//!
//! Five invariants, each through the served action surface against real Postgres:
//!
//! * a project that belongs to a programme is born `draft`, and status moves only through the
//!   transition actions;
//! * programme-owned `meta` keys cannot be written by a general edit;
//! * a contract records its requester and cannot be approved by that actor;
//! * a tranche authorisation is linked to an existing `continue` review, never manufactured;
//! * a board decision is a row with its subject, and the board's active state derives from it;
//! * a chartered project can be baselined without a PM job binding.
//!
//! `rbuild -- test -p conveyor-actions --test write_path` (preflight gives the verdict on this
//! estate; no local gate compiles).

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .or_else(|| body["type"].as_str())
        .unwrap_or_else(|| panic!("no error code in {body}"))
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(
    running: &support::Running,
    title: &str,
    programme: Option<&str>,
) -> String {
    let mut input = json!({"title": title, "project_type_code": "delivery"});
    if let Some(programme) = programme {
        input["programme_id"] = json!(programme);
    }
    let (status, body) = running
        .invoke("projects.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn project_status(running: &support::Running, project: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    text(&output(&body)["project"], "status")
}

async fn create_tranche(running: &support::Running, programme: &str, number: i64) -> String {
    let (status, body) = running
        .invoke(
            "tranches.create",
            TOKEN,
            json!({"programme_id": programme, "number": number}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn review_tranche(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    tranche: &str,
    decision: &str,
    delegation: &str,
) -> (u16, Value) {
    let mut evidence =
        support::tranche_review_evidence(pg, seeded, Uuid::parse_str(tranche).expect("tranche id"))
            .await;
    // v1-tr2-2: the review names the snapshot it judged.
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let programme: Uuid = sqlx::query_scalar(
        "SELECT programme_id FROM programme_tranche WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tranche's programme");
    let document = support::tranche_review_document(running, TOKEN, &programme.to_string()).await;
    let input = json!({
        "id": tranche,
        "decision": decision,
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence
    });
    let gate = support::review_gate(running, TOKEN, &input).await;
    running
        .invoke_approved("tranches.review", TOKEN, input, None, gate)
        .await
}

async fn latest_review(running: &support::Running, programme: &str) -> String {
    let (status, body) = running
        .invoke(
            "tranches.review_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("review items");
    text(&items[0], "id")
}

async fn tranche_state(running: &support::Running, programme: &str, number: i64) -> Value {
    let (status, body) = running
        .invoke(
            "tranches.list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)["items"]
        .as_array()
        .expect("tranche items")
        .iter()
        .find(|row| row["number"] == json!(number))
        .unwrap_or_else(|| panic!("tranche {number} in {body}"))
        .clone()
}

async fn request_contract(running: &support::Running, project: &str) -> Value {
    let (status, body) = running
        .invoke(
            "architecture.contracts_request",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "delivery_contract",
                "phase_code": "f",
                "title": "Delivery contract",
                "purpose": "govern the delivery",
                "scope": "the phase's acceptance",
                "review_date": "2027-01-15",
                "body": {
                    "acceptance_criteria": ["the gate text, executable"],
                    "enacting_actions": ["architecture.contracts_approve"],
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body).clone()
}

async fn create_board(pg: &support::Pg, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO governance_body
             (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
              members)
         VALUES ($1, 'architecture_board', 'board', 'Conveyor Architecture Board',
                 'Approve the delivery contracts', 'P0 programme board',
                 '{\"approval\": \"contracts\"}'::jsonb,
                 '[{\"role\": \"chief architect\"}]'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the board")
}

async fn set_meta(pg: &support::Pg, tenant: Uuid, project: &str, key: &str, value: Value) {
    sqlx::query("UPDATE project SET meta = meta || jsonb_build_object($3, $4) WHERE tenant_id = $1 AND id = $2")
        .bind(tenant)
        .bind(Uuid::parse_str(project).expect("project id"))
        .bind(key)
        .bind(value)
        .execute(&pg.super_pool)
        .await
        .expect("set project meta");
}

async fn set_status(pg: &support::Pg, tenant: Uuid, project: &str, status: &str) {
    sqlx::query("UPDATE project SET status = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant)
        .bind(Uuid::parse_str(project).expect("project id"))
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("set project status");
}

// ── A. project status and programme-owned metadata ────────────────────────────────────────

#[tokio::test]
async fn project_born_draft_in_a_programme() {
    let (_pg, running, _seeded) = fixture().await;
    let programme = create_programme(&running, "Draft programme").await;
    let project = create_project(&running, "Programme child", Some(&programme)).await;
    assert_eq!(project_status(&running, &project).await, "draft");

    let standalone = create_project(&running, "Standalone", None).await;
    assert_eq!(project_status(&running, &standalone).await, "active");
}

#[tokio::test]
async fn update_refuses_status() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Status edit", None).await;
    let (status, body) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "status": "closed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "status_not_editable", "{body}");
}

#[tokio::test]
async fn update_refuses_programme_meta() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Meta edit", None).await;
    let (status, body) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "meta": {"closure_outputs": []}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "meta_key_protected", "{body}");
}

#[tokio::test]
async fn activate_requires_authorised_tranche() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Tranche-gated programme").await;
    let project = create_project(&running, "Gated project", Some(&programme)).await;
    set_meta(&pg, seeded.tenant_id, &project, "tranche", json!(1)).await;

    // No tranche row at all: a programme project fails closed, never starts ungoverned.
    let (status, body) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "tranche_not_authorised", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("declares no tranche"),
        "{body}"
    );

    create_tranche(&running, &programme, 1).await;
    let programme_id = Uuid::parse_str(&programme).expect("programme uuid");
    // #4677: planned/authorised/in_review/closed are work-authorised; paused, stopped and
    // retired refuse activation and work.
    for state in ["paused", "stopped", "retired"] {
        sqlx::query(
            "UPDATE programme_tranche SET state = $3
              WHERE tenant_id = $1 AND programme_id = $2 AND number = 1",
        )
        .bind(seeded.tenant_id)
        .bind(programme_id)
        .bind(state)
        .execute(&pg.super_pool)
        .await
        .expect("set tranche state");
        let (status, body) = running
            .invoke(
                "projects.activate",
                TOKEN,
                json!({"id": project}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{state}: {body}");
        assert_eq!(
            error_code(&body),
            "tranche_not_authorised",
            "{state}: {body}"
        );
        assert_eq!(project_status(&running, &project).await, "draft");
    }

    sqlx::query(
        "UPDATE programme_tranche SET state = 'planned'
          WHERE tenant_id = $1 AND programme_id = $2 AND number = 1",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .execute(&pg.super_pool)
    .await
    .expect("plan tranche 1");
    let (status, body) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// The shared automatic-start brake is the one seam decision; every automatic caller in the
/// source tree routes through `start_project_tx`/`handoff_project_start` in Handoff mode, and
/// the seam alone reads `automatic_project_start_gate_tx`. A new caller in another file (or a
/// new direct start call in projects.rs without a mode) fails this enumeration.
#[tokio::test]
async fn every_automatic_start_caller_routes_through_the_shared_brake() {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read source dir") {
            let entry = entry.expect("dir entry");
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|name| name.to_str()) == Some("target") {
                    continue;
                }
                collect(&path, out);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for sub in ["crates", "apps"] {
        collect(&root.join(sub), &mut files);
    }
    let mut caller_files = BTreeSet::new();
    for path in files {
        let relative = path.strip_prefix(&root).expect("relative source path");
        // Test sources call the seam as fixtures; enumerate production callers only.
        if relative
            .components()
            .any(|component| component.as_os_str().to_str() == Some("tests"))
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read source file");
        for line in text.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with("use ") {
                continue;
            }
            if line.contains("handoff_project_start(")
                || line.contains("start_project_for_handoff_tx(")
                || line.contains("start_project_tx(")
            {
                // Skip the function definitions themselves; every call site is a caller.
                if trimmed.contains("fn ") || trimmed.contains("pub(crate) async fn") {
                    continue;
                }
                caller_files.insert(relative.to_string_lossy().replace('\\', "/"));
            }
        }
        if relative.ends_with("board/projects.rs") {
            assert!(
                text.contains("automatic_project_start_gate_tx"),
                "the one start seam must read the shared automatic-start brake"
            );
        }
    }
    // `handoff_delivery` is intentionally not in this project-start caller list: it never
    // starts a project. It refuses the project start card (StartCard) and only admits a
    // delivery run for a moved card, so it cannot bypass the project-start brake.
    let expected: BTreeSet<String> = [
        "apps/server/src/cadence.rs",
        "apps/server/src/tranche_driver.rs",
        "crates/actions/src/board/projects.rs",
        "crates/actions/src/board/pull.rs",
        "crates/actions/src/spine/mod.rs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(
        caller_files, expected,
        "every project-start caller must be a known seam caller; add new callers through \
         start_project_tx/StartProjectMode (Handoff obeys the shared brake)"
    );
}

#[tokio::test]
async fn pause_and_archive_are_gated() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Pausable", None).await;
    let (status, body) = running
        .invoke(
            "projects.pause",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "paused");

    set_status(&pg, seeded.tenant_id, &project, "closed").await;
    let (status, body) = running
        .invoke(
            "projects.archive",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "archived");
}

#[tokio::test]
async fn programme_meta_is_the_programme_write_path() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Classed", None).await;
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["project"]["version"]
        .as_i64()
        .expect("version");
    let etag = format!("\"{version}\"");

    // The console's path: the owner sets the class-derived keys through the programme action.
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({
                "id": project,
                "meta": {
                    "expected_outputs": ["evidence"],
                    "closure_outputs": ["closure-review"],
                    "output_class": "P0",
                    "tranche": 3,
                    "plan": "docs/plans/x.md"
                }
            }),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["meta"]["output_class"], "P0");
    assert_eq!(output(&body)["project"]["meta"]["tranche"], 3);

    // A key the programme does not own is refused: that is `projects.update`'s business.
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"description": "not programme-owned"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "meta_key_not_programme", "{body}");
}

// #2191: the programme write path is also the placement path. A project with a tranche but no
// programme id (the live M2 defect) is placed through the programme's own `portfolio:write`
// authority; the portfolio follows the programme. The general edit still cannot move it.
// @verify=DELIVPLACE.1 the action sets the programme and its portfolio, and refuses an empty or
// unknown-programme request.
#[tokio::test]
async fn programme_meta_places_a_project() {
    let (_pg, running, _seeded) = fixture().await;
    // The programme sits in a portfolio DISTINCT from the tenant default, where a standalone
    // project is created: the placement's portfolio assertion is only meaningful if the two
    // differ before the call.
    let (status, portfolio_body) = running
        .invoke(
            "portfolios.create",
            TOKEN,
            json!({"key": "placement", "name": "Placement portfolio"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{portfolio_body}");
    let placement_portfolio = text(output(&portfolio_body), "id");
    let (status, programme_body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": "Placement programme", "portfolio_id": placement_portfolio}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{programme_body}");
    let programme = text(output(&programme_body), "id");
    let project = create_project(&running, "Unplaced", None).await;
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["project"]["version"]
        .as_i64()
        .expect("version");
    let etag = format!("\"{version}\"");
    let pre_portfolio = text(&output(&body)["project"], "portfolio_id");
    assert_ne!(
        pre_portfolio, placement_portfolio,
        "the standalone project must start in the default portfolio, not the programme's"
    );
    let (status, programme_body) = running
        .invoke(
            "programmes.get",
            TOKEN,
            json!({"id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{programme_body}");
    let portfolio = text(output(&programme_body), "portfolio_id");
    assert_eq!(portfolio, placement_portfolio, "{programme_body}");

    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "programme_id": programme}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["programme_id"], json!(programme));
    assert_eq!(
        text(&output(&body)["project"], "portfolio_id"),
        portfolio,
        "{body}"
    );

    // A call that names neither meta nor a programme is refused, not treated as a no-op.
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "required", "{body}");

    // A programme outside the tenant is not a placement target. The action resolves the
    // programme before the row's version guard, so this call carries the current etag to let
    // the tenant-scoped lookup be what answers the 404.
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let placed_version = output(&body)["project"]["version"]
        .as_i64()
        .expect("version");
    let placed_etag = format!("\"{placed_version}\"");
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "programme_id": Uuid::new_v4()}),
            Some(&placed_etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
}

// @verify=DELIVPLACE.2 a stale If-Match writes nothing: the programme exists and the row's
// version guard refuses the update.
#[tokio::test]
async fn programme_meta_stale_if_match() {
    let (_pg, running, _seeded) = fixture().await;
    let programme = create_programme(&running, "Stale placement").await;
    let project = create_project(&running, "Unmoved", None).await;
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "programme_id": programme}),
            Some("\"999\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{body}");
    assert_eq!(error_code(&body), "precondition-failed", "{body}");
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["programme_id"], Value::Null);
    assert_eq!(output(&body)["project"]["version"], json!(1));
}

// @verify=DELIVPLACE.3 live: M2 was placed through projects.programme_meta with a branch binary;
// the served programme.json carries version 4 and the Delivery portfolio shows tranche 14 total 2.
// The offline suite cannot reach the network; the live Verify is the action invoke + the served
// msp.json read.

async fn project_etag(running: &support::Running, project: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["project"]["version"]
        .as_i64()
        .expect("project version");
    format!("\"{version}\"")
}

async fn project_tranche_column(pg: &support::Pg, tenant: Uuid, project: &str) -> Option<Uuid> {
    sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
        .bind(tenant)
        .bind(Uuid::parse_str(project).expect("project id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("read project tranche_id")
}

/// The project's active and closed `project_tranche_membership` tranche ids.
async fn tranche_memberships(
    pg: &support::Pg,
    tenant: Uuid,
    project: &str,
) -> (Vec<Uuid>, Vec<Uuid>) {
    let id = Uuid::parse_str(project).expect("project id");
    let active: Vec<Uuid> = sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(tenant)
    .bind(id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read active tranche memberships");
    let closed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NOT NULL",
    )
    .bind(tenant)
    .bind(id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read closed tranche memberships");
    (active, closed)
}

async fn programme_meta_tranche(
    running: &support::Running,
    project: &str,
    tranche: Value,
) -> (u16, Value) {
    let etag = project_etag(running, project).await;
    running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"tranche": tranche}}),
            Some(&etag),
            None,
            None,
        )
        .await
}

#[tokio::test]
async fn create_with_tranche_opens_one_active_membership() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Tranched creation").await;
    let tranche = create_tranche(&running, &programme, 1).await;
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": "Tranched project",
                "project_type_code": "delivery",
                "programme_id": programme,
                "tranche_id": tranche,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project = text(output(&body), "id");
    let tranche_uuid = Uuid::parse_str(&tranche).expect("tranche id");
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &project).await;
    assert_eq!(active, vec![tranche_uuid], "one active membership");
    assert!(closed.is_empty(), "a fresh project has no closed history");
    assert_eq!(
        project_tranche_column(&pg, seeded.tenant_id, &project).await,
        Some(tranche_uuid),
        "the tranche column names the same tranche"
    );
}

#[tokio::test]
async fn clone_with_tranche_opens_active_membership() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Clone tranche programme").await;
    let tranche = create_tranche(&running, &programme, 1).await;
    let source = create_project(&running, "Source tranched", Some(&programme)).await;
    let (status, body) = programme_meta_tranche(&running, &source, json!(1)).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "projects.clone",
            TOKEN,
            json!({"id": source, "name": "Cloned tranched"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let cloned = text(output(&body), "id");
    let tranche_uuid = Uuid::parse_str(&tranche).expect("tranche id");
    assert_eq!(
        project_tranche_column(&pg, seeded.tenant_id, &cloned).await,
        Some(tranche_uuid),
        "the clone copies the tranche column"
    );
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &cloned).await;
    assert_eq!(
        active,
        vec![tranche_uuid],
        "the clone opens its own membership"
    );
    assert!(closed.is_empty(), "the clone starts with no history");
    let (source_active, _) = tranche_memberships(&pg, seeded.tenant_id, &source).await;
    assert_eq!(
        source_active,
        vec![tranche_uuid],
        "the source membership is untouched"
    );
}

#[tokio::test]
async fn programme_meta_tranche_creates_and_moves_membership() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Tranche move programme").await;
    let tranche_one = create_tranche(&running, &programme, 1).await;
    let tranche_two = create_tranche(&running, &programme, 2).await;
    let project = create_project(&running, "Moved project", Some(&programme)).await;
    let one = Uuid::parse_str(&tranche_one).expect("tranche one");
    let two = Uuid::parse_str(&tranche_two).expect("tranche two");

    let (status, body) = programme_meta_tranche(&running, &project, json!(1)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        project_tranche_column(&pg, seeded.tenant_id, &project).await,
        Some(one),
        "meta.tranche writes the column"
    );
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &project).await;
    assert_eq!(active, vec![one], "the first tranche membership is active");
    assert!(closed.is_empty(), "the first assignment has no history");

    let (status, body) = programme_meta_tranche(&running, &project, json!(2)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        project_tranche_column(&pg, seeded.tenant_id, &project).await,
        Some(two),
        "moving tranches writes the column"
    );
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &project).await;
    assert_eq!(active, vec![two], "the new tranche membership is active");
    assert_eq!(
        closed,
        vec![one],
        "the old membership is closed into history"
    );
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count tranche memberships");
    assert_eq!(total, 2, "move wrote one history row and one active row");
}

#[tokio::test]
async fn programme_meta_tranche_replay_adds_no_history_row() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Replay programme").await;
    let tranche = create_tranche(&running, &programme, 1).await;
    let project = create_project(&running, "Replayed project", Some(&programme)).await;
    let tranche_uuid = Uuid::parse_str(&tranche).expect("tranche id");

    let (status, body) = programme_meta_tranche(&running, &project, json!(1)).await;
    assert_eq!(status, 200, "{body}");
    let before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count memberships before replay");
    assert_eq!(before, 1);

    let (status, body) = programme_meta_tranche(&running, &project, json!(1)).await;
    assert_eq!(status, 200, "{body}");
    let after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count memberships after replay");
    assert_eq!(after, before, "replaying the same tranche adds no row");
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &project).await;
    assert_eq!(active, vec![tranche_uuid]);
    assert!(closed.is_empty(), "no history row is added on replay");
}

#[tokio::test]
async fn programme_meta_tranche_clear_closes_membership() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Clear programme").await;
    let tranche = create_tranche(&running, &programme, 1).await;
    let project = create_project(&running, "Cleared project", Some(&programme)).await;
    let tranche_uuid = Uuid::parse_str(&tranche).expect("tranche id");
    let (status, body) = programme_meta_tranche(&running, &project, json!(1)).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = programme_meta_tranche(&running, &project, Value::Null).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        project_tranche_column(&pg, seeded.tenant_id, &project).await,
        None,
        "clearing meta.tranche clears the column"
    );
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &project).await;
    assert!(active.is_empty(), "clearing closes the active membership");
    assert_eq!(
        closed,
        vec![tranche_uuid],
        "the closed row stays in history"
    );

    // Replaying the clear is a no-op: no error, no extra history row.
    let (status, body) = programme_meta_tranche(&running, &project, Value::Null).await;
    assert_eq!(status, 200, "{body}");
    let (active, closed) = tranche_memberships(&pg, seeded.tenant_id, &project).await;
    assert!(active.is_empty());
    assert_eq!(closed, vec![tranche_uuid], "the clear replay adds no row");
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count memberships after clear replay");
    assert_eq!(total, 1);
}

#[tokio::test]
async fn project_tranche_validation_refusals_are_preserved() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Validation programme").await;
    let other_programme = create_programme(&running, "Other programme").await;
    let other_tranche = create_tranche(&running, &other_programme, 1).await;

    // A tranche without a programme is refused at create, exactly as before.
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": "No programme tranche",
                "project_type_code": "delivery",
                "tranche_id": other_tranche,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "invalid_value", "{body}");

    // A tranche of another programme is refused and creates no project or membership.
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": "Foreign programme tranche",
                "project_type_code": "delivery",
                "programme_id": programme,
                "tranche_id": other_tranche,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "invalid_value", "{body}");
    let created: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1 AND name = $2")
            .bind(seeded.tenant_id)
            .bind("Foreign programme tranche")
            .fetch_one(&pg.super_pool)
            .await
            .expect("count refused projects");
    assert_eq!(created, 0, "a refused create writes no project");
    let memberships: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership WHERE tenant_id = $1 AND tranche_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&other_tranche).expect("tranche id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count tranche memberships");
    assert_eq!(memberships, 0, "a refused create writes no membership");

    // The programme-owned key guard on the edit path is unchanged.
    let project = create_project(&running, "Protected meta", None).await;
    let (status, body) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "meta": {"tranche": 1}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "meta_key_protected", "{body}");
}

// ── B. contract requester identity ───────────────────────────────────────────────────────

#[tokio::test]
async fn contract_records_requester() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Requester", None).await;
    let contract = request_contract(&running, &project).await;
    assert_eq!(
        contract["requested_by"],
        seeded.user_id.to_string(),
        "{contract}"
    );
    assert_eq!(contract["requester_unknown"], false, "{contract}");

    let (status, body) = running
        .invoke(
            "architecture.contracts_get",
            TOKEN,
            json!({"id": contract["id"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["requested_by"], seeded.user_id.to_string());
    let _ = pg;
}

#[tokio::test]
async fn contract_cannot_self_approve() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Self approval", None).await;
    let contract = request_contract(&running, &project).await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let version = contract["version"].as_i64().expect("version").to_string();
    let (status, body) = running
        .invoke(
            "architecture.contracts_approve",
            TOKEN,
            json!({"id": contract["id"], "delegation_ref": delegation}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "requester_is_approver", "{body}");
}

#[tokio::test]
async fn legacy_contract_requester_flagged() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Legacy contract", None).await;
    let contract = request_contract(&running, &project).await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let id = Uuid::parse_str(&text(&contract, "id")).expect("contract id");
    sqlx::query(
        "UPDATE architecture_contract SET requested_by = NULL WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(id)
    .execute(&pg.super_pool)
    .await
    .expect("clear the requester");

    let version = contract["version"].as_i64().expect("version").to_string();
    // The missing requester cannot be excluded, so no approval without a board decision.
    let (status, body) = running
        .invoke(
            "architecture.contracts_approve",
            REVIEWER,
            json!({"id": contract["id"], "delegation_ref": delegation}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "board_approval_required", "{body}");

    // The board decision is the independent authority; the row still reads its flag. The board
    // must be active before it can decide the contract.
    let board = create_board(&pg, seeded.tenant_id).await;
    sqlx::query("UPDATE governance_body SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(board)
        .execute(&pg.super_pool)
        .await
        .expect("activate the board");
    // Evidence-only delegation is refused: the decision would cite an authority it never
    // recorded as input (#1385). The delegation must ride the action input.
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "approved",
                "evidence": {"legacy": "no recorded requester", "delegation_ref": delegation},
                "subject_kind": "contract",
                "subject_id": contract["id"]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "delegation_ref_not_input", "{body}");

    // The legacy contract still accepts: the same decision, with the delegation as the input.
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "approved",
                "delegation_ref": delegation,
                "evidence": {"legacy": "no recorded requester"},
                "subject_kind": "contract",
                "subject_id": contract["id"]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval_id = text(output(&body), "approval_id");

    let (status, body) = running
        .invoke(
            "architecture.contracts_approve",
            REVIEWER,
            json!({
                "id": contract["id"],
                "approval_id": approval_id,
                "delegation_ref": delegation
            }),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["requester_unknown"], true, "{body}");
    assert_eq!(output(&body)["approval_id"], approval_id, "{body}");
}

// ── C. tranche authorisation repair ──────────────────────────────────────────────────────

#[tokio::test]
async fn tranche_authorise_links_review() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Repair programme").await;
    let t0 = create_tranche(&running, &programme, 0).await;
    let t1 = create_tranche(&running, &programme, 1).await;
    // The real review authorises tranche 1 in the same write. The repair path exists for the
    // historical review whose authorisation never landed, so the fixture withdraws it after the
    // fact: the review row stays, the next tranche reads planned, and the repair re-links it.
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (status, _body) =
        review_tranche(&pg, &running, &seeded, &t0, "continue", &delegation).await;
    assert_eq!(status, 200);
    let review = latest_review(&running, &programme).await;
    sqlx::query(
        "UPDATE programme_tranche
            SET state = 'planned', authorised_at = NULL, authorisation_review_id = NULL
          WHERE id = $1::uuid",
    )
    .bind(&t1)
    .execute(&pg.super_pool)
    .await
    .expect("withdraw the authorisation");
    assert_eq!(
        tranche_state(&running, &programme, 1).await["state"],
        "planned"
    );

    let (status, body) = running
        .invoke(
            "tranches.authorise",
            TOKEN,
            json!({"review_id": review}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "authorised");
    assert_eq!(output(&body)["authorisation_review_id"], review);
    let t1 = tranche_state(&running, &programme, 1).await;
    assert_eq!(t1["state"], "authorised");
    assert_eq!(t1["authorisation_review_id"], review);
}

#[tokio::test]
async fn tranche_authorise_refuses_non_continue_and_unknown() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Refusal programme").await;
    let t0 = create_tranche(&running, &programme, 0).await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (status, _body) = review_tranche(&pg, &running, &seeded, &t0, "pause", &delegation).await;
    assert_eq!(status, 200);
    let review = latest_review(&running, &programme).await;
    create_tranche(&running, &programme, 1).await;

    let (status, body) = running
        .invoke(
            "tranches.authorise",
            TOKEN,
            json!({"review_id": review}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "tranche_review_not_continue", "{body}");
    assert_eq!(
        tranche_state(&running, &programme, 1).await["state"],
        "planned"
    );

    let (status, body) = running
        .invoke(
            "tranches.authorise",
            TOKEN,
            json!({"review_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
}

#[tokio::test]
async fn tranche_authorise_is_idempotent() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Idempotent programme").await;
    let t0 = create_tranche(&running, &programme, 0).await;
    let _t1 = create_tranche(&running, &programme, 1).await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (status, _body) =
        review_tranche(&pg, &running, &seeded, &t0, "continue", &delegation).await;
    assert_eq!(status, 200);
    let review = latest_review(&running, &programme).await;

    let (status, first) = running
        .invoke(
            "tranches.authorise",
            TOKEN,
            json!({"review_id": review}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{first}");
    let (status, second) = running
        .invoke(
            "tranches.authorise",
            TOKEN,
            json!({"review_id": review}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{second}");
    assert_eq!(
        output(&first)["version"],
        output(&second)["version"],
        "{second}"
    );
    assert_eq!(
        output(&second)["authorisation_review_id"],
        review,
        "{second}"
    );
}

// ── D. board decision record ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn board_decision_is_a_row_and_activates_the_board() {
    let (pg, running, seeded) = fixture().await;
    let board = create_board(&pg, seeded.tenant_id).await;
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "approved",
                "evidence": {"decision": "convene the board"},
                "subject_kind": "board"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval_id = text(output(&body), "approval_id");
    assert!(!approval_id.is_empty());

    // The decision is a durable row: the actor, the outcome, the subject and a timestamp.
    let (decided_by, decision, subject, stamped): (Option<Uuid>, String, Option<String>, bool) =
        sqlx::query_as(
            "SELECT requested_by, status, meta->>'subject_kind', created_at IS NOT NULL
               FROM approval WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&approval_id).expect("approval id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the decision row");
    assert_eq!(decided_by, Some(seeded.user_id));
    assert_eq!(decision, "approved");
    assert_eq!(subject.as_deref(), Some("board"));
    assert!(stamped, "the decision carries its timestamp");

    let (status, body) = running
        .invoke(
            "architecture.board_get",
            TOKEN,
            json!({"id": board}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "active", "{body}");
}

#[tokio::test]
async fn rejected_board_decision_leaves_it_draft() {
    let (pg, running, seeded) = fixture().await;
    let board = create_board(&pg, seeded.tenant_id).await;
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "rejected",
                "evidence": {"decision": "not yet"},
                "subject_kind": "board"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "architecture.board_get",
            TOKEN,
            json!({"id": board}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "draft", "{body}");
}

#[tokio::test]
async fn contract_approval_links_the_board_decision() {
    let (pg, running, seeded) = fixture().await;
    let board = create_board(&pg, seeded.tenant_id).await;
    sqlx::query("UPDATE governance_body SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(board)
        .execute(&pg.super_pool)
        .await
        .expect("activate the board");
    let project = create_project(&running, "Board-approved contract", None).await;
    let contract = request_contract(&running, &project).await;
    let contract_id = text(&contract, "id");
    let delegation = support::delegation_ref(&running, TOKEN).await;

    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "approved",
                "delegation_ref": delegation,
                "evidence": {"contract": contract_id, "delegation_ref": delegation},
                "subject_kind": "contract",
                "subject_id": contract_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval_id = text(output(&body), "approval_id");

    let version = contract["version"].as_i64().expect("version").to_string();
    let (status, body) = running
        .invoke(
            "architecture.contracts_approve",
            REVIEWER,
            json!({
                "id": contract_id,
                "approval_id": approval_id,
                "delegation_ref": delegation
            }),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["approval_id"], approval_id, "{body}");
}

// ── E. standalone baseline ──────────────────────────────────────────────────────────────

#[tokio::test]
async fn baseline_without_pm_binding() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Baselined", None).await;
    let project_id = Uuid::parse_str(&project).expect("project id");
    sqlx::query(
        "INSERT INTO approval
            (tenant_id, project_id, gate, kind, status, required_decisions, requested_by)
         VALUES ($1, $2, 'charter', 'charter', 'approved', 1, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("an approved charter gate");

    let (status, body) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": project,
                "wbs": [
                    {"kind": "phase", "title": "Delivery"},
                    {"kind": "deliverable", "title": "The contract gate", "parent_index": 0}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let baseline_id = text(output(&body), "baseline_id");
    assert_eq!(
        output(&body)["wbs_ids"].as_array().map(Vec::len),
        Some(2),
        "{body}"
    );

    let baselines: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_baseline WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count baselines");
    assert_eq!(baselines, 1, "{baseline_id}");
    let nodes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count wbs nodes");
    assert_eq!(nodes, 2);
}

#[tokio::test]
async fn baseline_requires_charter() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Unchartered", None).await;
    let (status, body) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": project,
                "wbs": [{"kind": "phase", "title": "Delivery"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(error_code(&body), "charter_not_approved", "{body}");
}
