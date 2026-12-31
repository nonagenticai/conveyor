//! `conveyor snapshot`: deterministic bytes and the public-redaction contract.
//!
//! The same database and the same `--generated-at` must produce byte-identical files; a secret
//! value/key id and an email pasted into a card description must not reach the public files.
//!
//! `cargo test -p conveyor-server --test snapshot_deterministic`.

use crate::common;

use std::path::Path;

use conveyor_server::snapshot::{SnapshotArgs, run_with_pool};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn files_in(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .expect("read the snapshot directory")
        .map(|entry| {
            let entry = entry.expect("directory entry");
            let name = entry.file_name().to_string_lossy().into_owned();
            (
                name,
                std::fs::read(entry.path()).expect("read a snapshot file"),
            )
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}

#[tokio::test]
async fn snapshot_is_byte_identical_and_redacts_secrets_and_pii() {
    let db = common::TestDb::fresh().await;

    let tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('snap', 'Snapshot tenant') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (email, display_name) VALUES ('alice@example.com', 'Alice') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("user");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant)
        .bind(user)
        .execute(&db.super_pool)
        .await
        .expect("membership");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'conveyor buildout') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id) VALUES ($1, 'SNAP', 'Snapshot project', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("project");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'development_chore', 'Chore') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("card type");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position) VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Ready', 0, 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("list");

    // A credential-shaped string and an email pasted into a public field: neither may be
    // published. `ghp_` followed by 30 characters matches the token pattern. The card body is
    // not selected at all; the title is, so the redaction pass must catch it there.
    let token = format!("ghp_{}", "A".repeat(30));
    let title = format!("contact alice@example.com · token {token}");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description, position, assignee_id)
         VALUES ($1, $2, $3, $4, $5, 'private body that is never selected', 0, $6) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(&title)
    .bind(user)
    .fetch_one(&db.super_pool)
    .await
    .expect("card");
    // The delivery view (#528): a work package with one child, a run, and a call on a model with
    // no commercial price. The child's `parent_card_id` must survive, the activity window must be
    // published, and the unpriced call must be counted — never rendered as free.
    sqlx::query(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description, position, parent_card_id)
         VALUES ($1, $2, $3, $4, 'Snapshot child card', '', 1, $5)",
    )
    .bind(tenant)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(card)
    .execute(&db.super_pool)
    .await
    .expect("child card");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(card)
    .fetch_one(&db.super_pool)
    .await
    .expect("run");
    sqlx::query(
        "INSERT INTO inference_call
            (tenant_id, caller_kind, run_id, model, prompt_tokens, completion_tokens, total_tokens)
         VALUES ($1, 'agent_run', $2, 'unpriced-model-x', 10, 5, 15)",
    )
    .bind(tenant)
    .bind(run)
    .execute(&db.super_pool)
    .await
    .expect("inference call");

    // The secret table stores ciphertext; the snapshot may publish the NAME and must publish
    // neither the ciphertext nor the key id.
    sqlx::query(
        "INSERT INTO secret (tenant_id, name, ciphertext, key_id, scope)
         VALUES ($1, 'deploy-token', $2, 'key-id-marker', 'tenant')",
    )
    .bind(tenant)
    .bind(vec![0u8, 1, 2])
    .execute(&db.super_pool)
    .await
    .expect("secret");

    // The definition-set metadata (#333): the public page shows a published document's category,
    // unit and published state; a draft's existence must stay invisible.
    sqlx::query(
        "INSERT INTO document (tenant_id, project_id, kind, title, body, publishable, published_at, category, unit, status)
         VALUES ($1, $2, 'document', 'Snapshot definition artefact', 'a published body', true,
                 now(), 'vision', 'P0', 'active')",
    )
    .bind(tenant)
    .bind(project)
    .execute(&db.super_pool)
    .await
    .expect("published document");
    sqlx::query(
        "INSERT INTO document (tenant_id, project_id, kind, title, body, publishable, category, unit)
         VALUES ($1, $2, 'document', 'Snapshot private draft', 'a draft body', false,
                 'vision', 'P0')",
    )
    .bind(tenant)
    .bind(project)
    .execute(&db.super_pool)
    .await
    .expect("draft document");

    // The MSP records (#305): the public window serves them, and the same redaction must apply.
    let msp_text = format!("snapshot benefit · alice@example.com · token {token}");
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, category, status)
         VALUES ($1, $2, 'BEN-SNAP', $3, 'efficiency', 'draft') RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .bind(&msp_text)
    .fetch_one(&db.super_pool)
    .await
    .expect("benefit");
    sqlx::query(
        "INSERT INTO benefit_link
            (tenant_id, programme_id, output_ref, capability_ref, operational_outcome,
             benefit_id, strategic_objective, kind)
         VALUES ($1, $2, 'T1 plan spine', 'WBS', 'the plan is managed', $3,
                 'faster delivery', 'benefit')",
    )
    .bind(tenant)
    .bind(programme)
    .bind(benefit)
    .execute(&db.super_pool)
    .await
    .expect("benefit link");
    sqlx::query(
        "INSERT INTO stakeholder_profile (tenant_id, programme_id, name, concerns)
         VALUES ($1, $2, 'Sponsoring group', 'delivery confidence')",
    )
    .bind(tenant)
    .bind(programme)
    .execute(&db.super_pool)
    .await
    .expect("stakeholder profile");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'planned') RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("tranche");
    sqlx::query(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'continue', '{\"baselines\": [\"B0\"]}'::jsonb, $3)",
    )
    .bind(tenant)
    .bind(tranche)
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("tranche review");
    sqlx::query(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period)
         VALUES ($1, $2, 'pi', 'PI-2027.1')",
    )
    .bind(tenant)
    .bind(programme)
    .execute(&db.super_pool)
    .await
    .expect("cadence");
    sqlx::query(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'deliverable', 'Snapshot deliverable')",
    )
    .bind(tenant)
    .bind(project)
    .execute(&db.super_pool)
    .await
    .expect("wbs node");
    sqlx::query(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'risk', 'Snapshot risk')",
    )
    .bind(tenant)
    .bind(project)
    .execute(&db.super_pool)
    .await
    .expect("register item");
    let other: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'SNAP2', 'Snapshot project two', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("second project");
    sqlx::query(
        "INSERT INTO project_dependency (tenant_id, programme_id, from_project, to_project, kind)
         VALUES ($1, $2, $3, $4, 'blocks')",
    )
    .bind(tenant)
    .bind(programme)
    .bind(project)
    .bind(other)
    .execute(&db.super_pool)
    .await
    .expect("dependency");

    let dir = std::env::temp_dir().join(format!("conveyor-snapshot-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("snapshot dir");
    let issues_path = dir.join("issues.json");
    std::fs::write(
        &issues_path,
        serde_json::to_string(&json!({
            "schema": "issue-registry/v1",
            "provenance": {"tenant": "snap", "source": "github:nonagenticai/conveyor"},
            "issues": [{
                "number": 900,
                "title": "Feedback on the organisation page",
                "state": "OPEN",
                "labels": [{"name": "feedback"}],
                "url": "https://example.test/issues/900"
            }]
        }))
        .expect("issues json"),
    )
    .expect("write issues");

    let args = SnapshotArgs {
        tenant: "snap".to_owned(),
        out: dir.clone(),
        outputs_dir: None,
        generated_at: Some("2026-11-12T00:00:00Z".to_owned()),
        issues: issues_path,
        conformance: None,
        feedback_url: "https://example.test/feedback".to_owned(),
        database_url: None,
        git_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        manifest_only: false,
        build_time: None,
    };
    let first = run_with_pool(&db.runtime, args.clone())
        .await
        .expect("first snapshot");
    let first_files = files_in(&dir);
    let second = run_with_pool(&db.runtime, args)
        .await
        .expect("second snapshot");
    let second_files = files_in(&dir);

    assert_eq!(
        first.manifest_sha256, second.manifest_sha256,
        "a fixed --generated-at must produce an identical manifest"
    );
    assert_eq!(
        first_files, second_files,
        "every file must be byte-identical"
    );

    let work = std::fs::read_to_string(dir.join("work.json")).expect("work.json");
    assert!(!work.contains("alice@example.com"), "emails are masked");
    assert!(work.contains("***@redacted"), "the email is visibly masked");
    assert!(!work.contains(&token), "a token-shaped string is redacted");
    assert!(
        work.contains("[redacted-token]"),
        "the token is visibly redacted"
    );
    assert!(
        !work.contains("private body that is never selected"),
        "card bodies are not selected at all"
    );
    assert!(work.contains("Alice"), "the display name stays public");

    // The delivery view's rows (#528). The activity window, the work-package parent link and the
    // per-project/per-card spend are new public keys; they must survive redaction and stay stable.
    let work_json: Value = serde_json::from_str(&work).expect("work json");
    let activity = work_json["project_activity"]
        .as_array()
        .expect("project_activity is an array");
    assert!(
        activity
            .iter()
            .any(|row| row["project_id"] == json!(project.to_string())),
        "the project's activity window is published: {activity:?}"
    );
    assert!(
        work_json["cards"]
            .as_array()
            .expect("cards")
            .iter()
            .any(|row| row["parent_card_id"] == json!(card.to_string())),
        "a child card names its work package"
    );
    let measure: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("measure.json")).expect("measure.json"),
    )
    .expect("measure json");
    let by_project = measure["inference"]["by_project"]
        .as_array()
        .expect("by_project is an array");
    let spend = by_project
        .iter()
        .find(|row| row["project_id"] == json!(project.to_string()))
        .expect("the project's spend is published");
    assert_eq!(spend["calls"], 1);
    assert_eq!(
        spend["unpriced_calls"], 1,
        "a model with no price is counted, never rendered as free"
    );
    assert_eq!(spend["priced_calls"], 0);
    let by_card = measure["inference"]["by_card"]
        .as_array()
        .expect("by_card is an array");
    assert!(
        by_card
            .iter()
            .any(|row| row["card_id"] == json!(card.to_string())),
        "the card's spend is published: {by_card:?}"
    );

    let msp = std::fs::read_to_string(dir.join("msp.json")).expect("msp.json");
    assert!(msp.contains("BEN-SNAP"), "the benefit profile is public");
    assert!(
        msp.contains("Sponsoring group"),
        "the stakeholder profile is public"
    );
    assert!(msp.contains("PI-2027.1"), "the cadence row is public");
    assert!(
        msp.contains("Snapshot deliverable"),
        "the WBS node is public"
    );
    assert!(msp.contains("Snapshot risk"), "the register item is public");
    assert!(msp.contains("blocks"), "the typed dependency is public");
    assert!(!msp.contains("alice@example.com"), "MSP emails are masked");
    assert!(
        msp.contains("***@redacted"),
        "the MSP email is visibly masked"
    );
    assert!(
        !msp.contains(&token),
        "an MSP token-shaped string is redacted"
    );
    let snapshot_js = std::fs::read_to_string(dir.join("snapshot.js")).expect("snapshot.js");
    assert!(
        snapshot_js.contains("\"msp\""),
        "the wrapper carries the msp section"
    );
    assert!(
        !snapshot_js.contains(&token),
        "the wrapper redacts the MSP token"
    );

    let artefacts = std::fs::read_to_string(dir.join("artefacts.json")).expect("artefacts.json");
    assert!(
        artefacts.contains("Snapshot definition artefact"),
        "the published document is public"
    );
    assert!(
        artefacts.contains("\"category\": \"vision\""),
        "the public document carries its category: {artefacts}"
    );
    assert!(
        artefacts.contains("\"unit\": \"P0\""),
        "the public document carries its unit"
    );
    assert!(
        artefacts.contains("\"publishable\": true"),
        "the public page can tell a published row"
    );
    assert!(
        !artefacts.contains("Snapshot private draft"),
        "a draft never reaches the public artefacts"
    );

    let secrets = std::fs::read_to_string(dir.join("secrets.json")).expect("secrets.json");
    assert!(
        !secrets.contains("deploy-token"),
        "secret names are not public"
    );
    assert!(
        !secrets.contains("key-id-marker"),
        "the key id is not public"
    );
    assert!(!secrets.contains("AAEC"), "the ciphertext is not public");
    assert!(secrets.contains("\"count\": 1"), "the count is public");

    let feedback: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("feedback.json")).expect("feedback.json"),
    )
    .expect("feedback json");
    assert_eq!(feedback["issues"][0]["number"], 900);
    assert_eq!(
        feedback["issues"].as_array().expect("feedback array").len(),
        1
    );

    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("manifest.json")).expect("manifest.json"),
    )
    .expect("manifest json");
    assert_eq!(manifest["schema"], "design-snapshot/v1");
    assert_eq!(manifest["tenant"], "snap");
    assert_eq!(manifest["feedback_url"], "https://example.test/feedback");
    let files = manifest["files"].as_array().expect("file list");
    assert!(files.iter().any(|file| file["path"] == "programme.json"));
    assert!(files.iter().any(|file| file["path"] == "snapshot.js"));
    for file in files {
        let name = file["path"].as_str().expect("file name");
        let bytes = std::fs::read(dir.join(name)).expect("read the listed file");
        assert_eq!(
            file["sha256"].as_str().expect("file hash"),
            sha256_hex(&bytes),
            "{name} must match its manifest hash"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

/// #528 P4/R2: the rework register rides `--conformance`. With the flag the pack writes
/// `rework.json`, carries a top-level `snapshot.js.rework`, and names the file in the manifest;
/// without it the payload is exactly what it was before the section existed.
#[tokio::test]
async fn the_rework_register_rides_the_conformance_flag() {
    let db = common::TestDb::fresh().await;
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ('rework', 'Rework tenant')")
        .execute(&db.super_pool)
        .await
        .expect("tenant");

    let dir = std::env::temp_dir().join(format!("conveyor-rework-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("snapshot dir");
    let issues_path = dir.join("issues.json");
    std::fs::write(
        &issues_path,
        r#"{"provenance":{"tenant":"rework","source":"github:nonagenticai/conveyor"},"issues": []}"#,
    )
    .expect("write issues");

    // The register carries an email and a token-shaped string: the same safety net every other
    // public section passes must mask them here too.
    let token = format!("ghp_{}", "B".repeat(30));
    let register_path = dir.join("conformance.json");
    std::fs::write(
        &register_path,
        serde_json::to_string(&json!({
            "schema": "conveyor-rework/v1",
            "generated_at": "2026-11-20T00:00:00Z",
            "programmes": [{
                "key": "conveyor",
                "verdict": "rework",
                "reason": format!("contact alice@example.com · token {token}"),
            }],
        }))
        .expect("register json"),
    )
    .expect("write the register");

    let base = SnapshotArgs {
        tenant: "rework".to_owned(),
        out: dir.clone(),
        outputs_dir: None,
        generated_at: Some("2026-11-12T00:00:00Z".to_owned()),
        issues: issues_path,
        conformance: None,
        feedback_url: "https://example.test/feedback".to_owned(),
        database_url: None,
        git_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        manifest_only: false,
        build_time: None,
    };

    // (c) Without the flag nothing changes: no file, no key, no manifest entry.
    run_with_pool(&db.runtime, base.clone())
        .await
        .expect("snapshot without the register");
    assert!(
        !dir.join("rework.json").exists(),
        "a snapshot without --conformance writes no rework.json"
    );
    let plain_js = std::fs::read_to_string(dir.join("snapshot.js")).expect("snapshot.js");
    // Structural, not a substring: the test tenant's own slug is "rework".
    let plain_document: Value = serde_json::from_str(
        plain_js
            .strip_prefix("window.CONVEYOR_SNAPSHOT = ")
            .and_then(|rest| rest.strip_suffix(";\n"))
            .expect("the wrapper's shape"),
    )
    .expect("snapshot json");
    assert!(
        plain_document.get("rework").is_none(),
        "a snapshot without --conformance carries no rework key"
    );
    let plain_manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("manifest.json")).expect("manifest.json"),
    )
    .expect("manifest json");
    assert!(
        !plain_manifest["files"]
            .as_array()
            .expect("file list")
            .iter()
            .any(|file| file["path"] == "rework.json"),
        "the manifest names no rework.json"
    );

    // (a) With the flag, a pinned --generated-at is still byte-identical.
    let with_register = SnapshotArgs {
        conformance: Some(register_path),
        ..base
    };
    let first = run_with_pool(&db.runtime, with_register.clone())
        .await
        .expect("first snapshot with the register");
    let first_files = files_in(&dir);
    let second = run_with_pool(&db.runtime, with_register.clone())
        .await
        .expect("second snapshot with the register");
    let second_files = files_in(&dir);
    assert_eq!(
        first.manifest_sha256, second.manifest_sha256,
        "a fixed --generated-at must produce an identical manifest"
    );
    assert_eq!(
        first_files, second_files,
        "every file must be byte-identical"
    );

    // (b) rework.json, snapshot.js.rework and a manifest entry with the file's sha256.
    let rework_bytes = std::fs::read(dir.join("rework.json")).expect("rework.json");
    let rework: Value = serde_json::from_slice(&rework_bytes).expect("rework json");
    assert_eq!(
        rework["schema"], "conveyor-rework/v1",
        "the register keeps its own schema"
    );
    assert_eq!(rework["programmes"][0]["key"], "conveyor");
    let js = std::fs::read_to_string(dir.join("snapshot.js")).expect("snapshot.js");
    let document = js
        .strip_prefix("window.CONVEYOR_SNAPSHOT = ")
        .and_then(|rest| rest.strip_suffix(";\n"))
        .expect("the wrapper's shape");
    let document: Value = serde_json::from_str(document).expect("snapshot json");
    assert_eq!(
        document["rework"], rework,
        "the wrapper carries the same register rows as the file"
    );
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("manifest.json")).expect("manifest.json"),
    )
    .expect("manifest json");
    let listed = manifest["files"]
        .as_array()
        .expect("file list")
        .iter()
        .find(|file| file["path"] == "rework.json")
        .expect("the manifest names rework.json");
    assert_eq!(
        listed["sha256"].as_str().expect("file hash"),
        sha256_hex(&rework_bytes),
        "the manifest hash covers the written bytes"
    );
    assert_eq!(listed["bytes"], json!(rework_bytes.len()));

    // (d) No secret or email regression: the register passes the same redaction pass.
    assert!(
        !js.contains("alice@example.com"),
        "the register's email is masked"
    );
    assert!(!js.contains(&token), "the register's token is redacted");
    assert!(
        document["rework"]["programmes"][0]["reason"]
            .as_str()
            .is_some_and(
                |reason| reason.contains("***@redacted") && reason.contains("[redacted-token]")
            ),
        "the register's free text is visibly masked: {}",
        document["rework"]["programmes"][0]["reason"]
    );

    // A register that is not `conveyor-rework/v1` is refused, naming the expected schema.
    let bad_path = dir.join("bad-conformance.json");
    std::fs::write(&bad_path, r#"{"schema": "something-else/v1"}"#).expect("bad register");
    let error = run_with_pool(
        &db.runtime,
        SnapshotArgs {
            conformance: Some(bad_path),
            ..with_register
        },
    )
    .await
    .expect_err("a wrong schema must be refused");
    assert!(
        error.to_string().contains("conveyor-rework/v1"),
        "the refusal names the expected schema: {error}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// T0 P5.1: the seeded organisation spine is published, with the design site's keys.
#[tokio::test]
async fn organisation_is_populated_for_a_seeded_tenant() {
    let db = common::TestDb::fresh().await;
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ('nonagentic', 'Nonagentic')")
        .execute(&db.super_pool)
        .await
        .expect("tenant");
    let counts =
        conveyor_store::seed_organisation::seed_organisation(&db.super_pool, Some("nonagentic"))
            .await
            .expect("seed the organisation");
    assert_eq!(counts.len(), 1);
    assert_eq!(
        counts[0].1.releases_published, 36,
        "the twenty-one base described jobs, the fifteen business research jobs and the five \
         architecture jobs"
    );

    let dir = std::env::temp_dir().join(format!("conveyor-organisation-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("snapshot dir");
    let issues_path = dir.join("issues.json");
    std::fs::write(
        &issues_path,
        r#"{"provenance":{"tenant":"nonagentic","source":"github:nonagenticai/conveyor"},"issues": []}"#,
    )
    .expect("write issues");
    let args = SnapshotArgs {
        tenant: "nonagentic".to_owned(),
        out: dir.clone(),
        outputs_dir: None,
        generated_at: Some("2026-11-13T00:00:00Z".to_owned()),
        issues: issues_path,
        conformance: None,
        feedback_url: "https://example.test/feedback".to_owned(),
        database_url: None,
        git_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        manifest_only: false,
        build_time: None,
    };
    conveyor_server::snapshot::run_with_pool(&db.runtime, args)
        .await
        .expect("snapshot");

    let raw = std::fs::read_to_string(dir.join("organisation.json")).expect("organisation.json");
    let organisation: Value = serde_json::from_str(&raw).expect("organisation json");
    assert_eq!(organisation["schema"], "design-snapshot/v1");
    assert_eq!(
        organisation["industries"].as_array().map(Vec::len),
        Some(1),
        "the software industry"
    );
    assert_eq!(
        organisation["departments"].as_array().map(Vec::len),
        Some(9),
        "the nine departments: the five software departments plus the business research \
         and research_engineering placements"
    );
    assert_eq!(
        organisation["jobs"].as_array().map(Vec::len),
        Some(57),
        "thirty-six described jobs, the §4.6 drafts and the nine SAFe roles"
    );
    assert_eq!(
        organisation["releases"].as_array().map(Vec::len),
        Some(36),
        "one compiled release per described job"
    );
    let backend = organisation["jobs"]
        .as_array()
        .expect("jobs")
        .iter()
        .find(|job| job["key"] == "backend_engineer")
        .expect("the backend row");
    assert!(
        backend["charter"]
            .as_str()
            .is_some_and(|charter| charter.contains("Implement bounded backend changes")),
        "the release anatomy is flattened onto the job row: {backend}"
    );
    assert_eq!(backend["department_names"][0], "delivery");
    assert_eq!(backend["status"], "active");
    assert!(
        !raw.contains("alice@") && !raw.contains("@example."),
        "no email address reaches the public payload"
    );
    assert!(
        !raw.contains("ghp_"),
        "no credential-shaped value reaches the public payload"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// The live window and the CLI write the same bytes from the same rows.
///
/// This is the parity gate that lets the API serve `snapshot.js`/`outputs.js`/pages from
/// Postgres instead of the generated files: one library, one renderer, two consumers.
#[tokio::test]
async fn the_live_view_and_the_cli_write_the_same_bytes() {
    let db = common::TestDb::fresh().await;

    let tenant_uuid: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('snap-live', 'Live snapshot') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let tenant = conveyor_domain::TenantId::from_uuid(tenant_uuid).expect("tenant id");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'live programme') RETURNING id",
    )
    .bind(tenant_uuid)
    .fetch_one(&db.super_pool)
    .await
    .expect("programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'LIVE', 'Live project', $2) RETURNING id",
    )
    .bind(tenant_uuid)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("project");

    let body = "# Live output\n\nOne row, two consumers.\n";
    let document_id = Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped write");
    conveyor_store::document::create_document_tx(
        &mut tx,
        tenant,
        &conveyor_store::document::NewDocument {
            id: document_id,
            project_id: Some(project),
            kind: "document".to_owned(),
            title: "Live output".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(sha256_hex(body.as_bytes())),
            card_id: None,
            parent_document_id: None,
            body: Some(body.to_owned()),
            external_ref: None,
            meta: json!({"category": "evidence"}),
            publishable: true,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: None,
            updated_by: None,
        },
    )
    .await
    .expect("compose the live output");
    // `publishable` alone is not publication: the snapshot and the outputs index read `published_at`.
    sqlx::query("UPDATE document SET published_at = now() WHERE id = $1")
        .bind(document_id)
        .execute(&mut *tx)
        .await
        .expect("publish the live output");
    tx.commit().await.expect("commit");

    let dir = std::env::temp_dir().join(format!("conveyor-live-parity-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("snapshot dir");
    let issues_path = dir.join("issues.json");
    let issues_json = r#"{"provenance":{"tenant":"snap-live","source":"github:nonagenticai/conveyor"},"issues": []}"#;
    std::fs::write(&issues_path, issues_json).expect("write issues");
    let issues: Value = serde_json::from_str(issues_json).expect("issues json");
    // The rework register rides both producers: the wrapper's `rework` section is part of the
    // byte-for-byte parity the live route and the CLI must keep.
    let rework = json!({
        "schema": "conveyor-rework/v1",
        "programmes": [{"key": "conveyor", "verdict": "rework"}],
    });
    let rework_path = dir.join("conformance.json");
    std::fs::write(
        &rework_path,
        serde_json::to_string(&rework).expect("register json"),
    )
    .expect("write the register");
    let feedback = "https://example.test/feedback";
    let git_sha = "0123456789abcdef0123456789abcdef01234567";
    let build_time = "2026-11-27T12:00:00Z";

    let view = conveyor_pack::live::site_view(
        &db.runtime,
        conveyor_pack::live::SiteArgs {
            tenant,
            tenant_slug: "snap-live",
            issues,
            rework: Some(rework),
            feedback_url: feedback,
            git_sha,
            build_time,
        },
    )
    .await
    .expect("the live view");

    let live_page = conveyor_pack::live::output_page_html(
        &db.runtime,
        tenant,
        document_id,
        git_sha,
        Some(&view.generated_at),
    )
    .await
    .expect("the live page read")
    .expect("the live page");

    conveyor_server::snapshot::run_with_pool(
        &db.runtime,
        SnapshotArgs {
            tenant: "snap-live".to_owned(),
            out: dir.clone(),
            outputs_dir: Some(dir.join("docs")),
            // v1-pack-2: no clock override. The CLI derives `generated_at` from the snapshot data,
            // the same function `site_view` uses, so both write the same bytes.
            generated_at: None,
            issues: issues_path,
            conformance: Some(rework_path),
            feedback_url: feedback.to_owned(),
            database_url: None,
            git_sha: Some(git_sha.to_owned()),
            manifest_only: false,
            build_time: Some(build_time.to_owned()),
        },
    )
    .await
    .expect("the CLI snapshot");

    assert_eq!(
        std::fs::read(dir.join("programme.json")).expect("programme.json"),
        view.programme_json.as_bytes(),
        "the live download is the CLI's programme.json"
    );
    assert_eq!(
        std::fs::read(dir.join("snapshot.js")).expect("snapshot.js"),
        view.snapshot_js.as_bytes(),
        "the CLI and the live route write one snapshot"
    );
    assert!(
        view.snapshot_js
            .contains("\"deployed_at\":\"2026-11-27T12:00:00Z\""),
        "the snapshot header carries the deployed build time"
    );
    assert_eq!(
        std::fs::read(dir.join("docs/outputs.js")).expect("outputs.js"),
        view.outputs_js.as_bytes(),
        "the CLI and the live route write one output index"
    );
    assert_eq!(
        std::fs::read(dir.join(format!("docs/output-{document_id}.html"))).expect("output page"),
        live_page.as_bytes(),
        "the CLI and the live route render one page"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// @verify=PUBPROJ.4 — the rendered bundle, not only the query: no file the producer writes
/// carries the text of a withheld card, of an approval, board decision, lesson, plan node or
/// published output about it, or the name of an assignee who is not a member. A programme card's title is still there. Names are invented.
#[tokio::test]
async fn the_rendered_bundle_carries_no_withheld_text() {
    let db = common::TestDb::fresh().await;
    let tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('pubproj', 'Public projection') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let outsider: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (email, display_name)
         VALUES ('perrin@example.com', 'Perrin Oakhollow') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("the assignee, who has no membership");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Pubproj programme') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("programme");
    let mut lanes = Vec::new();
    // The standalone project is a CRM project, so it is a customer's. The programme project holds
    // leads, so only its plan is described.
    for (key, parent, kind) in [
        ("BOUND", Some(programme), "delivery"),
        ("SOLO", None, "crm"),
    ] {
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id, status, project_type_code)
             VALUES ($1, $2, $2, $3, 'active', $4) RETURNING id",
        )
        .bind(tenant)
        .bind(key)
        .bind(parent)
        .bind(kind)
        .fetch_one(&db.super_pool)
        .await
        .expect("project");
        let board: Uuid = sqlx::query_scalar(
            "INSERT INTO board (tenant_id, project_id, name, position)
             VALUES ($1, $2, 'Board', 0) RETURNING id",
        )
        .bind(tenant)
        .bind(project)
        .fetch_one(&db.super_pool)
        .await
        .expect("board");
        let list: Uuid = sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'Ready', 0, 'active') RETURNING id",
        )
        .bind(tenant)
        .bind(board)
        .fetch_one(&db.super_pool)
        .await
        .expect("list");
        lanes.push((project, board, list));
    }
    let (bound, solo) = (lanes[0], lanes[1]);
    // The lead is second, so the coach card that names it can be inserted from the same table.
    let mut inserted: Vec<Uuid> = Vec::new();
    for ((_, board, list), code, name) in [
        (bound, "development_chore", "Programme chore title"),
        (bound, "crm_lead", "Quillon Vastergard"),
        (bound, "coach", "Coach: Quillon Vastergard"),
        (bound, "crm_contact", "Quillon Vastergard"),
        (bound, "crm_company", "Vastergard Holdings"),
        (bound, "a_type_added_next_year", "Quillon Vastergard"),
        (solo, "development_chore", "Visit Quillon Vastergard"),
        (solo, "incident", "Outage at Vastergard Holdings"),
    ] {
        let card_type: Uuid = sqlx::query_scalar(
            "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, $2)
             ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
        )
        .bind(tenant)
        .bind(code)
        .fetch_one(&db.super_pool)
        .await
        .expect("card type");
        let meta = match inserted.get(1) {
            Some(lead) if code == "coach" => json!({ "interrupted_card_id": lead }),
            _ => json!({}),
        };
        let card: Uuid = sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description,
                               position, assignee_id, meta)
             VALUES ($1, $2, $3, $4, $5, 'Quillon Vastergard wrote this', 0, $6, $7)
             RETURNING id",
        )
        .bind(tenant)
        .bind(board)
        .bind(list)
        .bind(card_type)
        .bind(name)
        .bind(outsider)
        .bind(meta)
        .fetch_one(&db.super_pool)
        .await
        .expect("card");
        inserted.push(card);
    }
    let lead = inserted[1];
    // One approval hangs from the card; the other names it in `meta` only, as an archive does.
    sqlx::query(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, meta)
         VALUES ($1, $2, 'human_approval', 'gate', $3)",
    )
    .bind(tenant)
    .bind(lead)
    .bind(json!({ "reason": "reply to Quillon Vastergard" }))
    .execute(&db.super_pool)
    .await
    .expect("approval on the lead");
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, meta)
         VALUES ($1, $2, 'cards.archive', 'gate', $3)",
    )
    .bind(tenant)
    .bind(bound.0)
    .bind(json!({
        "description": "Archive Quillon Vastergard",
        "proposed_input": { "id": lead },
    }))
    .execute(&db.super_pool)
    .await
    .expect("archive approval");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, statement, meta)
         VALUES ($1, $2, 'The run for Quillon Vastergard failed', $3)",
    )
    .bind(tenant)
    .bind(programme)
    .bind(json!({ "card_id": lead, "error_message": "no reply from Quillon Vastergard" }))
    .execute(&db.super_pool)
    .await
    .expect("lesson about the lead");
    sqlx::query(
        "INSERT INTO comment (tenant_id, card_id, author_id, body)
         VALUES ($1, $2, $3, 'Quillon Vastergard called')",
    )
    .bind(tenant)
    .bind(lead)
    .bind(outsider)
    .execute(&db.super_pool)
    .await
    .expect("comment on the lead");

    // A board decision about the lead, with what the approver typed, and one about a planned card.
    // The approver has an account but no membership: nothing in the engine prevents that.
    let mut boards = Vec::new();
    for (card, reason) in [
        (Some(lead), "for Quillon Vastergard"),
        (Some(inserted[0]), "Adopt the plan"),
    ] {
        let approval: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, project_id, gate, kind, status, meta)
             VALUES ($1, $2, 'design_board', 'gate', 'approved', $3) RETURNING id",
        )
        .bind(tenant)
        .bind(bound.0)
        .bind(json!({ "reason": reason, "card_id": card }))
        .fetch_one(&db.super_pool)
        .await
        .expect("board approval");
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note)
             VALUES ($1, $2, $3, 'approve', 'Quillon Vastergard agreed by telephone')",
        )
        .bind(tenant)
        .bind(approval)
        .bind(outsider)
        .execute(&db.super_pool)
        .await
        .expect("board decision");
        boards.push(approval);
    }
    sqlx::query(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, body, card_id)
         VALUES ($1, $2, 'work_package', 'Serve Quillon Vastergard', 'Vastergard', $3)",
    )
    .bind(tenant)
    .bind(bound.0)
    .bind(lead)
    .execute(&db.super_pool)
    .await
    .expect("plan node of the lead");
    sqlx::query(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', 'Programme package', $3)",
    )
    .bind(tenant)
    .bind(bound.0)
    .bind(inserted[0])
    .execute(&db.super_pool)
    .await
    .expect("plan node of the chore");
    let mut outputs = Vec::new();
    for (project, card, title) in [
        (bound.0, Some(lead), "Offer for Quillon Vastergard"),
        (solo.0, None, "Report for Vastergard Holdings"),
        (bound.0, None, "Programme output"),
    ] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, project_id, card_id, kind, title, body, publishable,
                                   published_at, category, unit, status, created_by)
             VALUES ($1, $2, $3, 'document', $4, $4, true, now(), 'vision', 'P0', 'active', $5)
             RETURNING id",
        )
        .bind(tenant)
        .bind(project)
        .bind(card)
        .bind(title)
        .bind(outsider)
        .fetch_one(&db.super_pool)
        .await
        .expect("published output");
        outputs.push(id);
    }

    let dir = std::env::temp_dir().join(format!("conveyor-pubproj-{}", Uuid::now_v7()));
    let pages = std::env::temp_dir().join(format!("conveyor-pubproj-pages-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("snapshot dir");
    let issues_path = dir.join("issues.json");
    std::fs::write(
        &issues_path,
        serde_json::to_string(&json!({
            "schema": "issue-registry/v1",
            "provenance": {"tenant": "pubproj", "source": "github:nonagenticai/conveyor"},
            "issues": []
        }))
        .expect("issues json"),
    )
    .expect("write issues");
    run_with_pool(
        &db.runtime,
        SnapshotArgs {
            tenant: "pubproj".to_owned(),
            out: dir.clone(),
            outputs_dir: Some(pages.clone()),
            generated_at: Some("2026-11-12T00:00:00Z".to_owned()),
            issues: issues_path,
            conformance: None,
            feedback_url: "https://example.test/feedback".to_owned(),
            database_url: None,
            git_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            manifest_only: false,
            build_time: None,
        },
    )
    .await
    .expect("snapshot");

    let mut files = files_in(&dir);
    files.extend(files_in(&pages));
    assert!(
        files.iter().any(|(name, _)| name == "work.json"),
        "the bundle was written"
    );
    for (name, bytes) in &files {
        let text = String::from_utf8_lossy(bytes);
        for private in ["Vastergard", "Oakhollow", "perrin@example.com"] {
            assert!(!text.contains(private), "{name} carries {private}");
        }
    }
    let page = |id: Uuid| pages.join(format!("output-{id}.html")).exists();
    assert!(
        !page(outputs[0]),
        "an output of a withheld card has no page"
    );
    assert!(
        !page(outputs[1]),
        "an output of a customer project has no page"
    );
    assert!(page(outputs[2]), "a programme output keeps its page");
    let architecture: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("architecture.json")).expect("architecture.json"),
    )
    .expect("architecture.json parses");
    let decided = |id: Uuid| {
        architecture["board_decisions"]
            .as_array()
            .expect("board decisions")
            .iter()
            .find(|row| row["id"] == json!(id))
            .expect("the board decision is still counted")
            .clone()
    };
    assert_eq!(decided(boards[0])["meta"], json!({}));
    assert_eq!(decided(boards[1])["meta"]["reason"], "Adopt the plan");
    assert!(decided(boards[1])["decisions"][0].get("note").is_none());
    assert_eq!(
        decided(boards[1])["decisions"][0]["approver_name"],
        "non-member"
    );
    let work = std::fs::read_to_string(dir.join("work.json")).expect("work.json");
    assert!(
        work.contains("Programme chore title"),
        "a programme card keeps its title"
    );
    // The stored-pack check recognises a filtered file by this stamp (PUBPROJ.6).
    for name in ["work.json", "programme.json", "msp.json", "ops.json"] {
        let text = std::fs::read_to_string(dir.join(name)).expect("a row file");
        let value: Value = serde_json::from_str(&text).expect("row file json");
        assert_eq!(value["public_projection"], "public-projection/v1", "{name}");
    }
    // The check that stands before every publish holds the same rule: it accepts what was written
    // here, and refuses it with one name put back.
    let checked = || {
        std::process::Command::new("python3")
            .arg("-I")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../scripts/ci/check-public-pack.py"
            ))
            .arg("--data")
            .arg(&dir)
            .output()
            .expect("run the stored-pack check")
    };
    let accepted = checked();
    let said = String::from_utf8_lossy(&accepted.stderr);
    assert_eq!(accepted.status.code(), Some(0), "{said}");
    let path = dir.join("programme.json");
    let mut programme: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("programme.json"))
            .expect("programme.json parses");
    assert_eq!(programme["withheld_projects"], json!([solo.0]));
    programme["projects"]
        .as_array_mut()
        .expect("projects")
        .push(json!({ "id": solo.0, "name": "Vastergard Holdings" }));
    std::fs::write(&path, programme.to_string()).expect("put the name back");
    assert_eq!(checked().status.code(), Some(1));
    std::fs::remove_dir_all(&dir).expect("remove the snapshot dir");
}

/// @verify=PUBPROJ.15 — the check the record worker and the design publish job run before anything
/// leaves the pod refuses a pack it cannot read, and a root without the check is an error too.
#[test]
fn an_unchecked_pack_stops_the_pass() {
    use conveyor_server::record_worker::check_public_pack;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = std::env::temp_dir().join(format!("pubproj-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&data).expect("the data directory");
    let refused = check_public_pack(&root, &data).expect_err("an empty pack");
    assert!(refused.contains("public-pack"), "{refused}");
    assert!(check_public_pack(&data, &data).is_err());
    std::fs::remove_dir(&data).expect("remove the data directory");
    // The record worker and the console publisher must pass through the check, not merely ship
    // it: deleting either call turns this test red.
    let active = |path: &str| -> String {
        let text = std::fs::read_to_string(root.join(path)).expect(path);
        text.lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let in_order = |name: &str, source: &str, steps: &[&str]| {
        let mut after = 0;
        for step in steps {
            let found = source[after..]
                .find(*step)
                .unwrap_or_else(|| panic!("{name}: `{step}` is not reached in order"));
            after += found + step.len();
        }
    };
    in_order(
        "record_worker::generate",
        &active("apps/server/src/record_worker.rs"),
        &[
            "fn generate(",
            "snapshot(root, database_url, slug, &work.path)?;",
            "check_public_pack(root, &work.path.join(\"data\"))?;",
            "publish_record(root, &work.path, &docs_dir, &pages_dir)?;",
        ],
    );
    in_order(
        "publish::run",
        &active("apps/server/src/publish.rs"),
        &[
            "pub async fn run(",
            "snapshot::run_with_pool(",
            "crate::record_worker::check_public_pack(&root, &temp.0.join(\"data\"))",
            "let files = collect_pack(&temp.0)",
            "let outcome = publish(",
        ],
    );
}
