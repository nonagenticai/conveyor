//! CONTENT WP3 (conveyor#2942) — the sandboxed `content.build_verify` runner action, its bounded
//! report and changed build outputs.
//!
//! `@verify=contentwp3.4` `sandbox_profile_only`: `content.build_verify` runs only a
//! repository-admin configured profile with `read_only_fetch`, no write token, no egress,
//! `non_root` and cpu/memory/wall/output caps; arbitrary commands from the content spec are
//! refused (`arbitrary_command_refused`), an unknown runner kind fails permanently by name
//! (`unknown_runner_kind`), and a Rust repository uses the non-compiling hooks + GitHub-hosted
//! `preflight.yml` verdict and never local compiling Cargo.
//! `@verify=contentwp3.5` `report_and_changed_outputs`: a completed run records `report.json`
//! with status, commands (argv, exit_code, ms, tail), changed_files (path, sha256, document_id)
//! and artifact references; changed build outputs are returned for the delivery lane without
//! editing build scripts or hosting configuration; a non-zero verify exit fails delivery and is
//! recorded as a failed `build_verified` status.
//!
//! Run with `conveyor-actions --test content_build_verify`.

use crate::support;

use conveyor_actions::content::build_verify::{
    BuildArtifactRef, BuildChangedFileIn, BuildCommandRun, BuildVerifyRun, KIND,
    build_output_files_tx, complete_build_verify_tx, delivery_build_gate,
};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn field_error(body: &Value, field: &str, code: &str) -> bool {
    body["errors"]
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .any(|entry| entry["field"] == json!(field) && entry["code"] == json!(code))
        })
        .unwrap_or(false)
}

async fn latest_job_payload(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    kind: &str,
) -> Value {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped job read");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: conveyor_domain::TenantId, kind: &str) -> i64 {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped job count");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = $1")
        .bind(kind)
        .fetch_one(&mut *tx)
        .await
        .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

async fn create_repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped repository");
    let repository = store::repository::create_repository_tx(
        &mut *tx,
        seeded.tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/acme/site".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: None,
        },
    )
    .await
    .expect("repository row");
    tx.commit().await.expect("commit repository");
    repository.id
}

async fn configure_profiles(
    pg: &support::Pg,
    seeded: &support::Seeded,
    repository_id: Uuid,
    profiles: Value,
) {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tenant settings");
    let tenant = store::actions::tenant_get(&mut *tx, seeded.tenant)
        .await
        .expect("tenant read")
        .expect("tenant row");
    let mut settings = tenant.settings.clone();
    if !settings.is_object() {
        settings = json!({});
    }
    let object = settings.as_object_mut().expect("tenant settings object");
    let mut root = object
        .get("content_build_profiles")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    root.insert(repository_id.to_string(), profiles);
    object.insert("content_build_profiles".to_owned(), Value::Object(root));
    store::actions::tenant_update_settings(&mut *tx, seeded.tenant, &settings, None)
        .await
        .expect("update tenant settings")
        .expect("tenant settings updated");
    tx.commit().await.expect("commit tenant settings");
}

fn profiles() -> Value {
    json!({
        "website": {
            "kind": "website_manifest",
            "commands": [
                {"name": "build", "argv": ["make", "build"], "timeout_ms": 120000},
                {"name": "verify", "argv": ["make", "verify"], "timeout_ms": 120000}
            ],
            "allowed_outputs": ["dist/", "build/"],
            "caps": {
                "cpu_millis": 1500,
                "memory_bytes": 1073741824,
                "wall_secs": 300,
                "max_output_bytes": 67108864
            }
        },
        "mystery": {
            "kind": "mystery_runner",
            "commands": [
                {"name": "verify", "argv": ["true"], "timeout_ms": 120000}
            ]
        },
        "rust": {
            "kind": "rust",
            "commands": [
                {"name": "fmt", "argv": ["cargo", "fmt", "--all", "--", "--check"], "timeout_ms": 120000},
                {"name": "metadata", "argv": ["cargo", "metadata", "--locked", "--format-version", "1"], "timeout_ms": 120000},
                {"name": "verify", "argv": ["cargo", "fmt", "--all", "--", "--check"], "timeout_ms": 120000}
            ]
        },
        "rust-bad": {
            "kind": "rust",
            "commands": [
                {"name": "verify", "argv": ["cargo", "test", "--workspace"], "timeout_ms": 120000}
            ]
        },
        "small": {
            "kind": "website_manifest",
            "commands": [
                {"name": "build", "argv": ["true"], "timeout_ms": 120000},
                {"name": "verify", "argv": ["true"], "timeout_ms": 120000}
            ],
            "caps": {
                "cpu_millis": 100,
                "memory_bytes": 67108864,
                "wall_secs": 10,
                "max_output_bytes": 1024
            }
        }
    })
}

async fn invoke(running: &support::Running, repository_id: Uuid, profile: &str) -> (u16, Value) {
    running
        .invoke(
            "content.build_verify",
            TOKEN,
            json!({"repository_id": repository_id, "ref": "main", "profile": profile}),
            None,
            None,
            None,
        )
        .await
}

fn verify_only_run(
    exit_code: i32,
    changed: Vec<BuildChangedFileIn>,
    artifacts: Vec<BuildArtifactRef>,
) -> BuildVerifyRun {
    BuildVerifyRun {
        commands: vec![BuildCommandRun {
            name: "verify".to_owned(),
            argv: vec!["make".to_owned(), "verify".to_owned()],
            exit_code,
            ms: 25,
            tail: if exit_code == 0 {
                "all checks passed".to_owned()
            } else {
                "verify failed".to_owned()
            },
        }],
        changed_files: changed,
        artifacts,
    }
}

fn changed_output(path: &str, content: &str) -> BuildChangedFileIn {
    BuildChangedFileIn {
        path: path.to_owned(),
        sha256: None,
        content: Some(content.to_owned()),
        content_base64: None,
        document_id: None,
        media_type: Some("text/html".to_owned()),
    }
}

// @verify=contentwp3.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sandbox_profile_only() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let repository_id = create_repository(&pg, &seeded).await;
    configure_profiles(&pg, &seeded, repository_id, profiles()).await;

    assert_eq!(KIND, "content.build_verify");
    let registry = conveyor_actions::registry::registry();
    let spec = registry
        .get("content.build_verify")
        .expect("content.build_verify is registered");
    assert_eq!(spec.effect.as_str(), "write");
    assert_eq!(spec.scope_names(), vec!["capabilities:write"]);

    // A repository-admin configured profile runs in the bounded sandbox.
    let (status, body) = invoke(&running, repository_id, "website").await;
    assert_eq!(status, 200, "content.build_verify website: {body}");
    let out = output(&body);
    assert_eq!(out["kind"], json!("content.build_verify"));
    assert_eq!(out["runner_kind"], json!("website_manifest"));
    assert_eq!(out["compile_verdict"], json!("profile_commands"));
    assert_eq!(out["local_compiling_cargo"], json!(false));
    assert_eq!(out["sandbox"]["read_only_fetch"], json!(true));
    assert_eq!(out["sandbox"]["write_token"], json!(false));
    assert_eq!(out["sandbox"]["egress"], json!(false));
    assert_eq!(out["sandbox"]["non_root"], json!(true));
    assert_eq!(out["sandbox"]["network"], json!("none"));
    assert_eq!(out["sandbox"]["limits"]["cpu_millis"], json!(1500));
    assert_eq!(out["sandbox"]["limits"]["memory_bytes"], json!(1073741824));
    assert_eq!(out["sandbox"]["limits"]["wall_secs"], json!(300));
    assert_eq!(
        out["sandbox"]["limits"]["max_output_bytes"],
        json!(67108864)
    );

    let payload = latest_job_payload(&pg, seeded.tenant, "content.build_verify").await;
    let params = &payload["params"];
    assert_eq!(params["repository"]["id"], json!(repository_id.to_string()));
    assert_eq!(params["ref"], json!("main"));
    assert_eq!(params["sandbox"]["read_only_fetch"], json!(true));
    assert_eq!(params["sandbox"]["write_token"], json!(false));
    assert_eq!(params["sandbox"]["egress"], json!(false));
    assert_eq!(params["sandbox"]["non_root"], json!(true));
    assert_eq!(params["sandbox"]["limits"]["cpu_millis"], json!(1500));
    assert_eq!(
        params["sandbox"]["limits"]["memory_bytes"],
        json!(1073741824)
    );
    assert_eq!(params["sandbox"]["limits"]["wall_secs"], json!(300));
    assert_eq!(
        params["sandbox"]["limits"]["max_output_bytes"],
        json!(67108864)
    );
    assert_eq!(params["allow_network"], json!(false));
    assert_eq!(params["arbitrary_commands"], json!(false));
    assert_eq!(
        params["profile"]["commands"].as_array().map(Vec::len),
        Some(2)
    );
    let limits = &payload["limits"];
    assert_eq!(limits["cpu_millis"], json!(1500));
    assert_eq!(limits["memory_bytes"], json!(1073741824));
    assert_eq!(limits["wall_secs"], json!(300));
    assert!(
        limits["max_output_bytes"]
            .as_i64()
            .is_some_and(|value| value >= 67108864),
        "{payload}"
    );
    let outputs = payload["outputs"].as_array().expect("declared outputs");
    assert!(
        outputs
            .iter()
            .any(|entry| entry["name"] == json!("report.json"))
    );
    assert!(
        outputs
            .iter()
            .any(|entry| entry["name"] == json!("build_outputs.zip"))
    );
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload.clone()).expect("the dispatcher reads this payload");
    assert_eq!(envelope.outputs.len(), 2);
    assert!(
        !payload.to_string().contains("credential_secret_id"),
        "the sandbox payload carries no write credential reference"
    );

    // Arbitrary commands supplied by the content spec are refused by name, before any job.
    for field in ["commands", "argv", "command", "script", "shell"] {
        let mut input = json!({
            "repository_id": repository_id,
            "ref": "main",
            "profile": "website"
        });
        input[field] = json!(["make", "evil"]);
        let (status, refused) = running
            .invoke("content.build_verify", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{field} refused: {refused}");
        assert_eq!(
            refused["type"],
            json!("arbitrary_command_refused"),
            "{refused}"
        );
        assert!(
            refused["detail"]
                .as_str()
                .unwrap_or_default()
                .contains("arbitrary commands"),
            "{refused}"
        );
    }
    let (status, refused) = running
        .invoke(
            "content.build_verify",
            TOKEN,
            json!({"repository_id": repository_id, "ref": "main", "profile": "website", "extra": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unknown field refused: {refused}");
    assert!(refused.to_string().contains("extra"), "{refused}");
    assert_eq!(
        job_count(&pg, seeded.tenant, "content.build_verify").await,
        1,
        "refused inputs enqueue nothing"
    );

    // An unconfigured profile is refused.
    let (status, refused) = invoke(&running, repository_id, "nope").await;
    assert_eq!(status, 422, "unknown profile refused: {refused}");
    assert_eq!(
        refused["type"],
        json!("profile_not_configured"),
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("nope"),
        "{refused}"
    );

    // An unknown runner kind fails permanently by name.
    let (status, refused) = invoke(&running, repository_id, "mystery").await;
    assert_eq!(status, 422, "unknown runner kind refused: {refused}");
    assert_eq!(refused["type"], json!("unknown_runner_kind"), "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("mystery_runner"), "{refused}");
    assert!(detail.contains("permanent"), "{refused}");
    assert_eq!(
        job_count(&pg, seeded.tenant, "content.build_verify").await,
        1,
        "an unknown runner kind enqueues nothing"
    );

    // A Rust profile uses the non-compiling hooks and the GitHub-hosted preflight verdict.
    let (status, rust_body) = invoke(&running, repository_id, "rust").await;
    assert_eq!(status, 200, "rust profile: {rust_body}");
    let rust_out = output(&rust_body);
    assert_eq!(rust_out["runner_kind"], json!("rust"));
    assert_eq!(
        rust_out["compile_verdict"],
        json!("github_hosted_preflight")
    );
    assert_eq!(rust_out["preflight_workflow"], json!("preflight.yml"));
    assert_eq!(rust_out["local_compiling_cargo"], json!(false));
    let payload = latest_job_payload(&pg, seeded.tenant, "content.build_verify").await;
    assert_eq!(
        payload["params"]["compile_verdict"],
        json!("github_hosted_preflight")
    );
    assert_eq!(
        payload["params"]["preflight_workflow"],
        json!("preflight.yml")
    );
    assert_eq!(payload["params"]["local_compiling_cargo"], json!(false));
    let commands = payload["params"]["profile"]["commands"]
        .as_array()
        .expect("configured commands");
    assert!(!commands.is_empty(), "{payload}");
    for command in commands {
        let argv: Vec<&str> = command["argv"]
            .as_array()
            .expect("argv")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let compiling = argv.first() == Some(&"cargo")
            && argv.iter().any(|argument| {
                matches!(
                    *argument,
                    "build" | "test" | "check" | "clippy" | "run" | "bench" | "doc"
                )
            });
        assert!(
            !compiling,
            "the Rust profile never runs local compiling Cargo: {command}"
        );
    }

    // Local compiling Cargo is refused by name.
    let (status, refused) = invoke(&running, repository_id, "rust-bad").await;
    assert_eq!(status, 422, "compiling cargo refused: {refused}");
    assert_eq!(
        refused["type"],
        json!("local_cargo_compile_refused"),
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("preflight.yml"),
        "{refused}"
    );
    assert_eq!(
        job_count(&pg, seeded.tenant, "content.build_verify").await,
        2,
        "only the website and rust profiles enqueued jobs"
    );

    // A malformed ref is refused by field.
    let (status, refused) = running
        .invoke(
            "content.build_verify",
            TOKEN,
            json!({"repository_id": repository_id, "ref": "bad ref", "profile": "website"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "bad ref refused: {refused}");
    assert!(field_error(&refused, "ref", "invalid_ref"), "{refused}");
    running.shutdown().await;
}

// @verify=contentwp3.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn report_and_changed_outputs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let repository_id = create_repository(&pg, &seeded).await;
    configure_profiles(&pg, &seeded, repository_id, profiles()).await;

    // The action enqueues the configured profile.
    let (status, enqueued) = invoke(&running, repository_id, "website").await;
    assert_eq!(status, 200, "content.build_verify: {enqueued}");

    // A successful run: report.json carries status, commands, changed_files and artifacts.
    let built_html = "<html><body>built</body></html>";
    let run = BuildVerifyRun {
        commands: vec![
            BuildCommandRun {
                name: "build".to_owned(),
                argv: vec!["make".to_owned(), "build".to_owned()],
                exit_code: 0,
                ms: 12,
                tail: "build ok".to_owned(),
            },
            BuildCommandRun {
                name: "verify".to_owned(),
                argv: vec!["make".to_owned(), "verify".to_owned()],
                exit_code: 0,
                ms: 34,
                tail: "all checks passed".to_owned(),
            },
        ],
        changed_files: vec![changed_output("dist/index.html", built_html)],
        artifacts: vec![BuildArtifactRef {
            name: "build_outputs.zip".to_owned(),
            sha256: "a".repeat(64),
            bytes: 512,
            content_type: Some("application/zip".to_owned()),
        }],
    };
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped completion");
    let report = complete_build_verify_tx(
        &mut *tx,
        seeded.tenant,
        Some(seeded.user_id),
        repository_id,
        "main",
        "website",
        &run,
    )
    .await
    .expect("complete successful build verify");
    tx.commit().await.expect("commit completion");

    assert_eq!(report.status, "build_verified");
    assert!(report.build_verified);
    assert!(report.delivery_eligible);
    assert!(report.created);
    assert_eq!(report.schema, "content.build_report/1");
    assert_eq!(report.commands.len(), 2);
    assert_eq!(report.commands[0].name, "build");
    assert_eq!(json!(report.commands[0].argv), json!(["make", "build"]));
    assert_eq!(report.commands[0].exit_code, 0);
    assert_eq!(report.commands[0].ms, 12);
    assert_eq!(report.commands[0].tail, "build ok");
    assert_eq!(json!(report.commands[1].argv), json!(["make", "verify"]));
    assert_eq!(report.commands[1].exit_code, 0);
    assert_eq!(report.commands[1].ms, 34);
    assert_eq!(report.commands[1].tail, "all checks passed");
    assert_eq!(report.changed_files.len(), 1);
    let changed = &report.changed_files[0];
    let expected_sha = conveyor_actions::spec::sha256_hex(built_html.as_bytes());
    assert_eq!(changed.path, "dist/index.html");
    assert_eq!(changed.sha256, expected_sha);
    assert_eq!(changed.bytes, built_html.len() as i64);
    assert!(Uuid::parse_str(&changed.document_id).is_ok());
    let report_artifact = report
        .artifacts
        .iter()
        .find(|artifact| artifact.name == "report.json")
        .expect("report.json artifact");
    assert_eq!(report_artifact.sha256, report.report_json_sha256);
    let archive_artifact = report
        .artifacts
        .iter()
        .find(|artifact| artifact.name == "build_outputs.zip")
        .expect("build_outputs.zip artifact");
    assert_eq!(archive_artifact.sha256, "a".repeat(64));
    assert_eq!(archive_artifact.bytes, 512);
    assert_eq!(report.compile_verdict, "profile_commands");
    assert_eq!(report.sandbox["read_only_fetch"], json!(true));
    assert_eq!(report.sandbox["write_token"], json!(false));
    delivery_build_gate(&report).expect("delivery accepts a build_verified report");

    // Changed build outputs are returned for the delivery lane without editing build scripts.
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped output files");
    let files = build_output_files_tx(&mut *tx, seeded.tenant, &report)
        .await
        .expect("changed build outputs");
    tx.commit().await.expect("commit output files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].repo_path, "dist/index.html");
    let file_value = serde_json::to_value(&files[0]).expect("file json");
    assert!(
        file_value["content_base64"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        "{file_value}"
    );

    // The changed output document carries the exact bytes and hash.
    let (status, output_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": changed.document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get build output: {output_doc}");
    let output_doc = output(&output_doc);
    assert_eq!(
        output_doc["meta"]["schema"],
        json!("content.build_output/1")
    );
    assert_eq!(
        output_doc["meta"]["build_output"]["path"],
        json!("dist/index.html")
    );
    assert_eq!(output_doc["content_hash"], json!(expected_sha));
    assert_eq!(output_doc["body"], json!(built_html));

    // The stored report document records the bounded report, status and commands.
    let (status, report_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": report.document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get build report: {report_doc}");
    let report_doc = output(&report_doc);
    assert_eq!(
        report_doc["meta"]["schema"],
        json!("content.build_report/1")
    );
    assert_eq!(report_doc["meta"]["status"], json!("build_verified"));
    assert_eq!(report_doc["meta"]["build_verified"], json!(true));
    let stored = &report_doc["meta"]["build_verify"];
    assert_eq!(stored["status"], json!("build_verified"));
    assert_eq!(stored["commands"][0]["argv"], json!(["make", "build"]));
    assert_eq!(stored["commands"][0]["exit_code"], json!(0));
    assert_eq!(stored["commands"][0]["ms"], json!(12));
    assert_eq!(stored["commands"][0]["tail"], json!("build ok"));
    assert_eq!(stored["changed_files"][0]["path"], json!("dist/index.html"));
    assert_eq!(stored["changed_files"][0]["sha256"], json!(expected_sha));
    assert_eq!(
        stored["changed_files"][0]["document_id"],
        json!(changed.document_id)
    );
    assert!(stored["artifacts"].as_array().is_some_and(|artifacts| {
        artifacts
            .iter()
            .any(|artifact| artifact["name"] == json!("build_outputs.zip"))
    }));
    assert!(
        report_doc["meta"]["artifacts"]
            .as_array()
            .is_some_and(|artifacts| {
                artifacts
                    .iter()
                    .any(|artifact| artifact["name"] == json!("report.json"))
            })
    );
    let body_report: Value =
        serde_json::from_str(report_doc["body"].as_str().expect("report.json body"))
            .expect("report.json parses");
    assert_eq!(body_report["status"], json!("build_verified"));
    assert_eq!(body_report["commands"][1]["exit_code"], json!(0));
    assert_eq!(
        body_report["commands"][1]["argv"],
        json!(["make", "verify"])
    );

    // A non-zero verify exit records a failed build_verified status that fails delivery.
    let failing_run = verify_only_run(2, vec![], vec![]);
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped failing completion");
    let failed = complete_build_verify_tx(
        &mut *tx,
        seeded.tenant,
        Some(seeded.user_id),
        repository_id,
        "main",
        "website",
        &failing_run,
    )
    .await
    .expect("complete failing build verify");
    tx.commit().await.expect("commit failing completion");
    assert_eq!(failed.status, "failed");
    assert!(!failed.build_verified);
    assert!(!failed.delivery_eligible);
    assert!(failed.created);
    assert_ne!(failed.document_id, report.document_id);
    assert_eq!(failed.commands[0].exit_code, 2);
    assert_eq!(failed.commands[0].tail, "verify failed");
    let error = delivery_build_gate(&failed).expect_err("a failed verify fails delivery");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "build_verify_failed");
    assert!(
        error.detail.contains("failed") && error.detail.contains("build_verified"),
        "{error}"
    );
    let (status, failed_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": failed.document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "documents.get failed build report: {failed_doc}"
    );
    let failed_doc = output(&failed_doc);
    assert_eq!(failed_doc["meta"]["status"], json!("failed"));
    assert_eq!(failed_doc["meta"]["build_verified"], json!(false));
    assert_eq!(
        failed_doc["meta"]["build_verify"]["status"],
        json!("failed")
    );

    // Protected paths are refused: build outputs never edit scripts or hosting configuration.
    for (path, expected_code) in [
        ("scripts/build.py", "protected_path"),
        (".github/workflows/ci.yml", "protected_path"),
        ("content/page.md", "output_path_not_allowed"),
    ] {
        let run = verify_only_run(0, vec![changed_output(path, "evil")], vec![]);
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped protected output");
        let error = complete_build_verify_tx(
            &mut *tx,
            seeded.tenant,
            Some(seeded.user_id),
            repository_id,
            "main",
            "website",
            &run,
        )
        .await
        .expect_err("protected output path refused");
        assert_eq!(error.status, 422, "{path}: {error}");
        assert_eq!(error.code, expected_code, "{path}: {error}");
        tx.rollback().await.expect("rollback protected output");
    }

    // The configured output byte cap refuses an oversized output.
    let oversized = BuildVerifyRun {
        commands: vec![BuildCommandRun {
            name: "verify".to_owned(),
            argv: vec!["true".to_owned()],
            exit_code: 0,
            ms: 1,
            tail: "ok".to_owned(),
        }],
        changed_files: vec![changed_output("dist/big.txt", &"x".repeat(2048))],
        artifacts: vec![],
    };
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped oversized output");
    let error = complete_build_verify_tx(
        &mut *tx,
        seeded.tenant,
        Some(seeded.user_id),
        repository_id,
        "main",
        "small",
        &oversized,
    )
    .await
    .expect_err("oversized output refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(error.code, "output_cap_exceeded", "{error}");
    tx.rollback().await.expect("rollback oversized output");

    // A reported command that is not a configured profile command is refused.
    let unexpected = BuildVerifyRun {
        commands: vec![BuildCommandRun {
            name: "verify".to_owned(),
            argv: vec!["make".to_owned(), "evil".to_owned()],
            exit_code: 0,
            ms: 1,
            tail: String::new(),
        }],
        changed_files: vec![],
        artifacts: vec![],
    };
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped unexpected command");
    let error = complete_build_verify_tx(
        &mut *tx,
        seeded.tenant,
        Some(seeded.user_id),
        repository_id,
        "main",
        "website",
        &unexpected,
    )
    .await
    .expect_err("unexpected command refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(error.code, "unexpected_command", "{error}");
    tx.rollback().await.expect("rollback unexpected command");
    running.shutdown().await;
}
