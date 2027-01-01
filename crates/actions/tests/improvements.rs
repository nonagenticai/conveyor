//! C1-D1 — the standing process-performance baseline (`improvement_baseline` and
//! `improvements.baseline_upsert|get|list`; decision 0042, Option A).
//!
//! @verify=C1B.1 baseline upsert appends immutable versions per tenant/subject and get reads the
//!                latest or a named version by id or subject.
//! @verify=C1B.2 baseline list filters by subject/instrument and pages newest first.
//! @verify=C1B.3 a baseline with an invalid shape, an unbacked instrument, a mismatched split
//!                digest, a missing metric_threshold version or non-object pinned refs is
//!                refused and writes no row; a benchmark suite instrument is accepted.
//! @verify=C1B.4 baselines are tenant isolated: another tenant cannot pin a foreign instrument
//!                or read a foreign baseline.
//! @verify=C1B.5 the three improvement actions register with the existing kata read/write
//!                scopes, read/write effects and no private path.

use conveyor_actions::{Effect, registry};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn configure_threshold(running: &support::Running, token: &str, level: &str) -> i64 {
    let (status, body) = running
        .invoke(
            "metrics.threshold_update",
            token,
            json!({
                "level": level,
                "metrics": {"runs.total": 0.0},
                "note": "C1-D1 baseline threshold",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "metrics.threshold_update: {body}");
    output(&body)["version"]
        .as_i64()
        .expect("the threshold version")
}

fn eval_baseline_input(
    version_id: Uuid,
    digest: &str,
    threshold_version: i64,
    measurement: f64,
) -> Value {
    json!({
        "subject_kind": "procedure",
        "subject_ref": "process:retry-rule",
        "instrument_kind": "eval",
        "instrument_version_id": version_id,
        "baseline_measurement": measurement,
        "noise_band": 0.25,
        "split_digest": digest,
        "pinned_refs": {"procedure": {"key": "retry-rule", "version": 1}},
        "threshold_level": "C0",
        "threshold_version": threshold_version,
        "reasoning": "standing process-performance baseline before any change",
        "source_evidence": {
            "instrument_version_id": version_id.to_string(),
            "baseline_run": "baseline",
        },
    })
}

fn contract_baseline_input(tool_id: Uuid, version: Option<&str>, threshold_version: i64) -> Value {
    let mut input = json!({
        "subject_kind": "tool",
        "subject_ref": "tool:coding.jobs.create",
        "instrument_kind": "contract",
        "instrument_id": tool_id,
        "baseline_measurement": 1.0,
        "noise_band": 0.0,
        "split_digest": "d".repeat(64),
        "pinned_refs": {"tool": {"key": "coding.jobs.create", "version": 1}},
        "threshold_level": "C0",
        "threshold_version": threshold_version,
        "reasoning": "standing contract-test baseline for the jobs tool",
        "source_evidence": {"tool_id": tool_id.to_string()},
    });
    if let Some(version) = version {
        input["instrument_version"] = json!(version);
    }
    input
}

#[allow(clippy::too_many_arguments)]
async fn seed_contract_tool(
    pg: &support::Pg,
    seeded: &support::Seeded,
    toolkit_key: &str,
    toolkit_status: &str,
    tool_key: &str,
    tool_status: &str,
    output_schema: Option<&Value>,
) -> Uuid {
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, $2, 1, 'contract toolkit', 'coding', 'none', 'platform', $3)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(toolkit_key)
    .bind(toolkit_status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert contract toolkit");
    sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, output_schema, effect,
                           timeout_secs, handler_action, status)
         VALUES ($1, $2, $3, '{\"type\":\"object\"}'::jsonb, $4, 'read', 30,
                 'tools.dispatch', $5)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(toolkit_id)
    .bind(tool_key)
    .bind(output_schema)
    .bind(tool_status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert contract tool")
}

fn error_field(body: &Value) -> &str {
    body["errors"][0]["field"]
        .as_str()
        .unwrap_or_else(|| panic!("no field error in {body}"))
}

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no field error in {body}"))
}

async fn baseline_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM improvement_baseline WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count improvement_baseline rows")
}

/// @verify=C1B.1
#[tokio::test]
async fn improvement_baseline_versions_append_and_get_reads_them() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let instrument = support::kata::instrument(&pg, &seeded, &[1.0], &[0.0], &[0.5], &[1.0]).await;
    let running = support::Running::start(&pg).await;
    let threshold_version = configure_threshold(&running, TOKEN, "C0").await;
    let digest = instrument.split_sha256.clone();

    let first_input = eval_baseline_input(instrument.version_id, &digest, threshold_version, 0.42);
    let (status, created) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            first_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "baseline_upsert v1: {created}");
    let first = output(&created);
    let first_id = first["id"].as_str().expect("baseline id").to_owned();
    assert_eq!(first["subject_kind"], "procedure", "{created}");
    assert_eq!(first["subject_ref"], "process:retry-rule", "{created}");
    assert_eq!(first["version"], 1, "{created}");
    assert_eq!(first["instrument_kind"], "eval", "{created}");
    assert_eq!(
        first["instrument_version_id"],
        instrument.version_id.to_string(),
        "{created}"
    );
    assert_eq!(first["baseline_measurement"], 0.42, "{created}");
    assert_eq!(first["noise_band"], 0.25, "{created}");
    assert_eq!(first["split_digest"], digest.as_str(), "{created}");
    assert_eq!(
        first["pinned_refs"], first_input["pinned_refs"],
        "the pinned refs round-trip: {created}"
    );
    assert_eq!(first["threshold_level"], "C0", "{created}");
    assert_eq!(first["threshold_version"], threshold_version, "{created}");
    assert_eq!(
        first["reasoning"], "standing process-performance baseline before any change",
        "{created}"
    );
    assert_eq!(
        first["source_evidence"], first_input["source_evidence"],
        "{created}"
    );

    // Recording the subject again appends version 2; version 1 is immutable.
    let second_input = eval_baseline_input(instrument.version_id, &digest, threshold_version, 0.55);
    let (status, second_created) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            second_input,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "baseline_upsert v2: {second_created}");
    let second = output(&second_created);
    assert_eq!(second["version"], 2, "{second_created}");
    assert_ne!(
        second["id"].as_str().expect("second id"),
        first_id,
        "a new version is a new immutable row"
    );
    assert_eq!(second["baseline_measurement"], 0.55, "{second_created}");

    // Latest by subject is version 2.
    let (status, latest) = running
        .invoke(
            "improvements.baseline_get",
            TOKEN,
            json!({"subject_kind": "procedure", "subject_ref": "process:retry-rule"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_get latest: {latest}");
    assert_eq!(output(&latest)["version"], 2, "{latest}");
    assert_eq!(output(&latest)["baseline_measurement"], 0.55, "{latest}");

    // Version 1 still reads back unchanged by id and by subject + version.
    let (status, v1) = running
        .invoke(
            "improvements.baseline_get",
            TOKEN,
            json!({"id": first_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_get by id: {v1}");
    assert_eq!(output(&v1)["version"], 1, "{v1}");
    assert_eq!(output(&v1)["baseline_measurement"], 0.42, "{v1}");

    let (status, named) = running
        .invoke(
            "improvements.baseline_get",
            TOKEN,
            json!({
                "subject_kind": "procedure",
                "subject_ref": "process:retry-rule",
                "version": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_get named version: {named}");
    assert_eq!(output(&named)["id"], first_id.as_str(), "{named}");

    // An unknown subject is 404.
    let (status, missing) = running
        .invoke(
            "improvements.baseline_get",
            TOKEN,
            json!({"subject_kind": "tool", "subject_ref": "tool:absent"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "baseline_get missing: {missing}");
    assert_eq!(missing["type"], "not_found", "{missing}");

    // Every recorded version is still present.
    assert_eq!(baseline_count(&pg, seeded.tenant_id).await, 2);

    running.shutdown().await;
}

/// @verify=C1B.2
#[tokio::test]
async fn improvement_baseline_list_filters_and_pages() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let instrument = support::kata::instrument(&pg, &seeded, &[1.0], &[0.0], &[0.5], &[1.0]).await;
    let running = support::Running::start(&pg).await;
    let threshold_version = configure_threshold(&running, TOKEN, "C0").await;
    let digest = instrument.split_sha256.clone();

    // Two versions of one procedure subject, one prompt baseline, and one benchmark baseline.
    for measurement in [0.40, 0.45] {
        let (status, body) = running
            .invoke(
                "improvements.baseline_upsert",
                TOKEN,
                eval_baseline_input(
                    instrument.version_id,
                    &digest,
                    threshold_version,
                    measurement,
                ),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "procedure baseline: {body}");
    }
    let (status, prompt_body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            json!({
                "subject_kind": "prompt",
                "subject_ref": "prompt:retrieval",
                "instrument_kind": "eval",
                "instrument_version_id": instrument.version_id,
                "baseline_measurement": 0.62,
                "noise_band": 0.05,
                "split_digest": digest,
                "pinned_refs": {"prompt": {"key": "retrieval", "version": 3}},
                "threshold_level": "C0",
                "threshold_version": threshold_version,
                "reasoning": "prompt baseline on the locked eval",
                "source_evidence": {"eval_version_id": instrument.version_id.to_string()},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "prompt baseline: {prompt_body}");

    let seed = "b".repeat(64);
    let suite_id: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version)
         VALUES ($1, 'c1-d1-suite', 'dataset', 'rev-1', $2, $3, '1.0', '1.0')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&seed)
    .bind("c".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert benchmark suite");
    let (status, benchmark_body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            json!({
                "subject_kind": "role",
                "subject_ref": "role:quality-manager",
                "instrument_kind": "benchmark",
                "instrument_id": suite_id,
                "instrument_version": "rev-1",
                "baseline_measurement": 0.71,
                "noise_band": 0.03,
                "split_digest": seed,
                "pinned_refs": {"role": {"key": "quality-manager", "version": 1}},
                "threshold_level": "C0",
                "threshold_version": threshold_version,
                "reasoning": "role baseline on the benchmark suite",
                "source_evidence": {"suite_id": suite_id.to_string(), "seed_sha256": seed},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "benchmark baseline: {benchmark_body}");
    let bench_out = output(&benchmark_body);
    assert_eq!(
        bench_out["instrument_kind"], "benchmark",
        "{benchmark_body}"
    );
    assert_eq!(
        bench_out["instrument_id"],
        suite_id.to_string(),
        "{benchmark_body}"
    );
    assert_eq!(bench_out["instrument_version"], "rev-1", "{benchmark_body}");
    assert!(
        bench_out["instrument_version_id"].is_null(),
        "{benchmark_body}"
    );

    // Filter by subject_kind: two procedure versions, one prompt.
    let (status, procedures) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"subject_kind": "procedure"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_list procedure: {procedures}");
    let items = output(&procedures)["items"]
        .as_array()
        .expect("items array");
    assert_eq!(items.len(), 2, "{procedures}");
    assert!(
        items.iter().all(|item| item["subject_kind"] == "procedure"),
        "{procedures}"
    );

    let (status, prompts) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"subject_kind": "prompt"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_list prompt: {prompts}");
    assert_eq!(
        output(&prompts)["items"].as_array().expect("items").len(),
        1,
        "{prompts}"
    );

    // Filter by instrument_kind.
    let (status, evals) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"instrument_kind": "eval"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_list eval: {evals}");
    assert_eq!(
        output(&evals)["items"].as_array().expect("items").len(),
        3,
        "{evals}"
    );

    // An unknown filter value is refused.
    let (status, bad_filter) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"subject_kind": "knowledge"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "baseline_list bad filter: {bad_filter}");
    assert_eq!(error_field(&bad_filter), "subject_kind");
    assert_eq!(error_code(&bad_filter), "invalid_value");

    // Pagination covers every row once.
    let (status, page1) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"limit": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_list page 1: {page1}");
    let first_items = output(&page1)["items"].as_array().expect("items array");
    assert_eq!(first_items.len(), 2, "{page1}");
    let cursor = output(&page1)["next_cursor"]
        .as_str()
        .expect("the next page cursor")
        .to_owned();
    let (status, page2) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"limit": 2, "cursor": cursor}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "baseline_list page 2: {page2}");
    let second_items = output(&page2)["items"].as_array().expect("items array");
    assert_eq!(second_items.len(), 2, "{page2}");
    assert!(output(&page2).get("next_cursor").is_none(), "{page2}");
    let mut ids: Vec<&str> = first_items
        .iter()
        .chain(second_items.iter())
        .map(|item| item["id"].as_str().expect("item id"))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 4, "four rows across two pages with no duplicate");

    // A junk cursor is refused.
    let (status, bad_cursor) = running
        .invoke(
            "improvements.baseline_list",
            TOKEN,
            json!({"cursor": "not-a-cursor"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "baseline_list bad cursor: {bad_cursor}");
    assert_eq!(error_field(&bad_cursor), "cursor");

    running.shutdown().await;
}

/// @verify=C1B.3
#[tokio::test]
async fn improvement_baseline_refuses_invalid_and_unbacked_inputs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let instrument = support::kata::instrument(&pg, &seeded, &[1.0], &[0.0], &[0.5], &[1.0]).await;
    let running = support::Running::start(&pg).await;
    let threshold_version = configure_threshold(&running, TOKEN, "C0").await;
    let digest = instrument.split_sha256.clone();
    let valid = eval_baseline_input(instrument.version_id, &digest, threshold_version, 0.5);

    let mut invalid_kind = valid.clone();
    invalid_kind["subject_kind"] = json!("knowledge");
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            invalid_kind,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "invalid subject_kind: {body}");
    assert_eq!(error_field(&body), "subject_kind");

    let mut missing_instrument = valid.clone();
    missing_instrument
        .as_object_mut()
        .expect("object")
        .remove("instrument_version_id");
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            missing_instrument,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing instrument_version_id: {body}");
    assert_eq!(error_field(&body), "instrument_version_id");
    assert_eq!(error_code(&body), "required");

    let mut unknown_instrument = valid.clone();
    unknown_instrument["instrument_version_id"] = json!(Uuid::now_v7());
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            unknown_instrument,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unknown eval instrument: {body}");
    assert_eq!(error_field(&body), "instrument_version_id");
    assert_eq!(error_code(&body), "not_found");

    let mut split_mismatch = valid.clone();
    split_mismatch["split_digest"] = json!("b".repeat(64));
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            split_mismatch,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "split digest mismatch: {body}");
    assert_eq!(error_field(&body), "split_digest");

    let mut missing_threshold = valid.clone();
    missing_threshold["threshold_version"] = json!(99);
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            missing_threshold,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing metric_threshold version: {body}");
    assert_eq!(error_field(&body), "threshold_version");
    assert_eq!(error_code(&body), "not_found");

    let mut negative_band = valid.clone();
    negative_band["noise_band"] = json!(-0.1);
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            negative_band,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "negative noise band: {body}");
    assert_eq!(error_field(&body), "noise_band");

    let mut blank_reasoning = valid.clone();
    blank_reasoning["reasoning"] = json!("   ");
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            blank_reasoning,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "blank reasoning: {body}");
    assert_eq!(error_field(&body), "reasoning");

    let mut array_refs = valid.clone();
    array_refs["pinned_refs"] = json!([]);
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            array_refs,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "non-object pinned_refs: {body}");
    assert_eq!(error_field(&body), "pinned_refs");

    let mut benchmark_missing_version = valid.clone();
    benchmark_missing_version["subject_kind"] = json!("tool");
    benchmark_missing_version["subject_ref"] = json!("tool:jobs_create");
    benchmark_missing_version["instrument_kind"] = json!("benchmark");
    benchmark_missing_version["instrument_id"] = json!(Uuid::now_v7());
    benchmark_missing_version
        .as_object_mut()
        .expect("object")
        .remove("instrument_version_id");
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            benchmark_missing_version,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "benchmark without instrument_version: {body}");
    assert_eq!(error_field(&body), "instrument_version");

    assert_eq!(
        baseline_count(&pg, seeded.tenant_id).await,
        0,
        "every refusal leaves zero baseline rows"
    );

    running.shutdown().await;
}

/// @verify=C1B.3
#[tokio::test]
async fn improvement_baseline_contract_instrument_requires_published_tool_and_version() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let threshold_version = configure_threshold(&running, TOKEN, "C0").await;
    let schema = json!({"type": "object", "required": ["jobs"]});

    let published_tool = seed_contract_tool(
        &pg,
        &seeded,
        "coding_create",
        "published",
        "jobs.create",
        "published",
        Some(&schema),
    )
    .await;
    let contractless_tool = seed_contract_tool(
        &pg,
        &seeded,
        "coding_read",
        "published",
        "jobs.read",
        "published",
        None,
    )
    .await;
    let draft_tool = seed_contract_tool(
        &pg,
        &seeded,
        "coding_update",
        "published",
        "jobs.update",
        "draft",
        Some(&schema),
    )
    .await;
    let draft_toolkit_tool = seed_contract_tool(
        &pg,
        &seeded,
        "drafting",
        "draft",
        "jobs.create",
        "published",
        Some(&schema),
    )
    .await;

    // A published tool with a recorded output contract is accepted with its contract version.
    let (status, created) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(published_tool, Some("2026.12.1"), threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "contract baseline: {created}");
    let out = output(&created);
    assert_eq!(out["instrument_kind"], "contract", "{created}");
    assert_eq!(
        out["instrument_id"],
        published_tool.to_string(),
        "{created}"
    );
    assert_eq!(out["instrument_version"], "2026.12.1", "{created}");
    assert!(out["instrument_version_id"].is_null(), "{created}");

    // Omitting the contract version is refused for a contract instrument.
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(published_tool, None, threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "contract without instrument_version: {body}");
    assert_eq!(error_field(&body), "instrument_version");
    assert_eq!(error_code(&body), "required");

    // A blank contract version is refused too.
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(published_tool, Some("   "), threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "contract with blank instrument_version: {body}"
    );
    assert_eq!(error_field(&body), "instrument_version");

    // An unknown tool id is refused.
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(Uuid::now_v7(), Some("2026.12.1"), threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unknown contract tool: {body}");
    assert_eq!(error_field(&body), "instrument_id");
    assert_eq!(error_code(&body), "not_found");

    // A draft tool is not a published contract instrument.
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(draft_tool, Some("2026.12.1"), threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "draft contract tool: {body}");
    assert_eq!(error_field(&body), "instrument_id");
    assert_eq!(error_code(&body), "not_found");

    // A published tool whose toolkit is still draft is not published either.
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(draft_toolkit_tool, Some("2026.12.1"), threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "draft toolkit contract tool: {body}");
    assert_eq!(error_field(&body), "instrument_id");
    assert_eq!(error_code(&body), "not_found");

    // A published tool with no output contract has nothing to measure: 409 contract_missing.
    let (status, body) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            contract_baseline_input(contractless_tool, Some("2026.12.1"), threshold_version),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "contract tool without output_schema: {body}");
    assert_eq!(body["type"], "contract_missing", "{body}");

    assert_eq!(
        baseline_count(&pg, seeded.tenant_id).await,
        1,
        "only the accepted contract baseline wrote a row"
    );

    running.shutdown().await;
}

/// @verify=C1B.4
#[tokio::test]
async fn improvement_baseline_is_tenant_isolated() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let instrument = support::kata::instrument(&pg, &alice, &[1.0], &[0.0], &[0.5], &[1.0]).await;
    let running = support::Running::start(&pg).await;
    let threshold_version = configure_threshold(&running, TOKEN, "C0").await;
    let digest = instrument.split_sha256.clone();

    let (status, created) = running
        .invoke(
            "improvements.baseline_upsert",
            TOKEN,
            eval_baseline_input(instrument.version_id, &digest, threshold_version, 0.5),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "alice baseline: {created}");
    let baseline_id = output(&created)["id"]
        .as_str()
        .expect("baseline id")
        .to_owned();

    // Bob's tenant cannot pin Alice's eval version.
    let (status, refused) = running
        .invoke(
            "improvements.baseline_upsert",
            "dev:bob",
            eval_baseline_input(instrument.version_id, &digest, threshold_version, 0.5),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "foreign instrument refused: {refused}");
    assert_eq!(error_field(&refused), "instrument_version_id");
    assert_eq!(error_code(&refused), "not_found");

    // Bob cannot read Alice's baseline by id or list it.
    let (status, read) = running
        .invoke(
            "improvements.baseline_get",
            "dev:bob",
            json!({"id": baseline_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "foreign baseline read: {read}");

    let (status, listed) = running
        .invoke(
            "improvements.baseline_list",
            "dev:bob",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bob list: {listed}");
    assert_eq!(
        output(&listed)["items"].as_array().expect("items").len(),
        0,
        "the other tenant's list is empty: {listed}"
    );

    running.shutdown().await;
}

/// @verify=C1B.5
#[test]
fn improvement_actions_declare_existing_kata_scopes() {
    let upsert = registry()
        .get("improvements.baseline_upsert")
        .expect("improvements.baseline_upsert is registered");
    assert_eq!(upsert.scope_names(), vec!["kata:write"]);
    assert_eq!(upsert.effect, Effect::Write);
    assert!(!upsert.idempotent);

    for name in ["improvements.baseline_get", "improvements.baseline_list"] {
        let read = registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is registered"));
        assert_eq!(read.scope_names(), vec!["kata:read"], "{name}");
        assert_eq!(read.effect, Effect::Read, "{name}");
        assert!(read.idempotent, "{name}");
    }
}
