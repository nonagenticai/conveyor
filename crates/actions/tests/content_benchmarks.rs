//! CONTENT WP1 P4 (conveyor#2941) — benchmark records and pinned leaderboard snapshots.
//!
//! `@verify=contentwp1.6` `benchmark_record_paired_and_comparability`: committed benchmark
//! records normalise paired counts through the existing domain McNemar and paired-delta code
//! (12W/2L/46T -> p = 0.0129), a misordered or inconsistent `W_L_T` array is refused, mixing
//! committed and branch-rerun labels in one group is refused, and self-graded, local-judge,
//! gold-scope and branch-rerun records are marked comparable=false with a reason and caveats.
//!
//! `@verify=contentwp1.7` `leaderboard_snapshot_official_rank_false`: a pinned leaderboard CSV
//! snapshot records revision, CSV sha256, hidden-row policy, total/visible counts, visible median
//! and rank context with `official_rank: false` and reference-only caveats; a repeat of the same
//! CSV bytes is idempotent; a disallowed source or redirect target is refused; no submission
//! automation exists.
//!
//! `cargo test -p conveyor-actions --test content_benchmarks`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn provenance() -> Value {
    json!({
        "repository": "example/benchmarks",
        "ref": "main",
        "commit": "0123456789abcdef0123456789abcdef01234567",
        "path": "results/bench.json",
        "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "retrieved_at": "2026-12-17T00:00:00Z",
    })
}

/// @verify=contentwp1.6 — benchmark records normalise paired counts and comparability.
#[tokio::test]
async fn benchmark_record_paired_and_comparability() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let registry = conveyor_actions::registry();
    let spec = registry
        .get("content.benchmark_record")
        .expect("content.benchmark_record is registered");
    assert_eq!(spec.kind.as_str(), "internal");
    assert_eq!(spec.effect.as_str(), "read");
    assert!(spec.idempotent);
    assert_eq!(spec.scope_names(), vec!["documents:read"]);
    assert_eq!(spec.timeout_ms, 30000);
    assert_eq!(spec.tenancy.as_str(), "tenant");

    let provenance = provenance();
    let records = json!([
        {
            "id": "paired-main",
            "label": "arm-vs-baseline",
            "ref_kind": "committed",
            "provenance": provenance.clone(),
            "score": 0.82,
            "metrics": {"pass_rate": 0.82},
            "paired": {"w": 12, "l": 2, "t": 46, "n": 60},
            "w_l_t": [12, 2, 46],
            "results": {"cases": 60, "format": "committed-record"},
            "judge": {"kind": "independent", "model": "grader-v1"},
            "scope": {"kind": "full", "corpus": "bench-v1", "n": 60},
            "caveats": ["source-reported"]
        },
        {
            "id": "self-graded",
            "label": "self-group",
            "ref_kind": "committed",
            "provenance": provenance.clone(),
            "score": 0.70,
            "paired": {"w": 3, "l": 1, "t": 6},
            "w_l_t": [3, 1, 6],
            "judge": {"kind": "self_graded", "model": "same-model"},
            "scope": {"kind": "full", "corpus": "bench-v1"}
        },
        {
            "id": "local-judge",
            "label": "local-group",
            "ref_kind": "committed",
            "provenance": provenance.clone(),
            "score": 0.71,
            "paired": {"w": 3, "l": 1, "t": 6},
            "judge": {"kind": "local_judge", "model": "local-llm"},
            "scope": {"kind": "full", "corpus": "bench-v1"}
        },
        {
            "id": "gold-scope",
            "label": "gold-group",
            "ref_kind": "committed",
            "provenance": provenance.clone(),
            "score": 0.91,
            "paired": {"w": 4, "l": 0, "t": 6},
            "judge": {"kind": "independent"},
            "scope": {"kind": "gold_scope", "corpus": "bench-gold", "gold_scope": true}
        },
        {
            "id": "branch-rerun",
            "label": "branch-group",
            "ref_kind": "branch",
            "provenance": {
                "repository": "example/benchmarks",
                "ref": "feature/content-bench",
                "path": "results/branch.json"
            },
            "score": 0.75,
            "paired": {"w": 5, "l": 1, "t": 4},
            "w_l_t": [5, 1, 4],
            "judge": {"kind": "independent"},
            "scope": {"kind": "full", "corpus": "bench-v1"}
        }
    ]);

    let (status, body) = running
        .invoke(
            "content.benchmark_record",
            TOKEN,
            json!({"records": records}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let entries = output(&body)["entries"]
        .as_array()
        .expect("the normalised entries");
    assert_eq!(entries.len(), 5, "{body}");

    let main = &entries[0];
    assert_eq!(main["id"], json!("paired-main"));
    assert_eq!(main["ref_kind"], json!("committed"));
    assert_eq!(main["comparable"], json!(true));
    assert!(
        main["comparability_reason"].is_null(),
        "a comparable record carries no reason: {main}"
    );
    assert_eq!(main["paired"]["w"], json!(12));
    assert_eq!(main["paired"]["l"], json!(2));
    assert_eq!(main["paired"]["t"], json!(46));
    assert_eq!(main["paired"]["n"], json!(60));
    assert_eq!(main["paired"]["method"], json!("exact_two_sided_sign_test"));
    let p = main["paired"]["p"].as_f64().expect("the exact p-value");
    assert!((p - 0.0129).abs() < 0.0001, "expected p = 0.0129, got {p}");
    assert!(
        (p - 212.0 / 16384.0).abs() < 1e-9,
        "expected the exact two-sided sign-test p = 212/16384, got {p}"
    );
    let pass_rate = main["metrics"]["pass_rate"]
        .as_f64()
        .expect("the pass_rate metric");
    assert!((pass_rate - 0.82).abs() < 1e-9, "{main}");
    let score = main["metrics"]["score"].as_f64().expect("the score metric");
    assert!((score - 0.82).abs() < 1e-9, "{main}");
    assert_eq!(main["judge"]["kind"], json!("independent"));
    assert_eq!(main["scope"]["kind"], json!("full"));
    assert_eq!(main["results"]["cases"], json!(60));
    let z = main["paired_delta"]["z"].as_f64().expect("z");
    assert!((z - 1.96).abs() < 1e-9, "z = {z}");
    assert!(
        main["caveats"]
            .as_array()
            .expect("caveats")
            .iter()
            .any(|caveat| caveat.as_str() == Some("source-reported")),
        "{main}"
    );

    let expect_caveat = |entry: &Value, needle: &str| {
        let caveats = entry["caveats"].as_array().expect("caveats");
        assert!(
            caveats.iter().any(|caveat| caveat
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .contains(needle)),
            "expected a caveat containing {needle:?}: {entry}"
        );
    };

    let self_graded = &entries[1];
    assert_eq!(self_graded["comparable"], json!(false), "{self_graded}");
    assert!(
        self_graded["comparability_reason"]
            .as_str()
            .unwrap_or_default()
            .contains("self_graded"),
        "{self_graded}"
    );
    expect_caveat(self_graded, "self-graded");

    let local_judge = &entries[2];
    assert_eq!(local_judge["comparable"], json!(false), "{local_judge}");
    assert!(
        local_judge["comparability_reason"]
            .as_str()
            .unwrap_or_default()
            .contains("local_judge"),
        "{local_judge}"
    );
    expect_caveat(local_judge, "local-judge");

    let gold_scope = &entries[3];
    assert_eq!(gold_scope["comparable"], json!(false), "{gold_scope}");
    assert!(
        gold_scope["comparability_reason"]
            .as_str()
            .unwrap_or_default()
            .contains("gold_scope"),
        "{gold_scope}"
    );
    expect_caveat(gold_scope, "gold-scope");

    let branch = &entries[4];
    assert_eq!(branch["ref_kind"], json!("branch"));
    assert_eq!(branch["comparable"], json!(false), "{branch}");
    assert!(
        branch["comparability_reason"]
            .as_str()
            .unwrap_or_default()
            .contains("branch_rerun"),
        "{branch}"
    );
    expect_caveat(branch, "branch-rerun");

    // A W_L_T array whose order does not match the paired counts is refused (422).
    let misordered = json!({"records": [{
        "id": "misordered",
        "ref_kind": "committed",
        "provenance": provenance.clone(),
        "score": 0.8,
        "paired": {"w": 12, "l": 2, "t": 46},
        "w_l_t": [2, 12, 46]
    }]});
    let (status, refused) = running
        .invoke(
            "content.benchmark_record",
            TOKEN,
            misordered,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("records[0].w_l_t"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        json!("misordered_paired_array"),
        "{refused}"
    );

    // An array with the same shape but different values is refused too.
    let inconsistent = json!({"records": [{
        "id": "inconsistent",
        "ref_kind": "committed",
        "provenance": provenance.clone(),
        "score": 0.8,
        "paired": {"w": 12, "l": 2, "t": 46},
        "w_l_t": [12, 2, 45]
    }]});
    let (status, refused) = running
        .invoke(
            "content.benchmark_record",
            TOKEN,
            inconsistent,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        json!("inconsistent_paired_array"),
        "{refused}"
    );

    // Mixing committed and branch-rerun records under one label is refused.
    let mixed = json!({"records": [
        {
            "id": "mixed-committed",
            "label": "shared-label",
            "ref_kind": "committed",
            "provenance": provenance.clone(),
            "score": 0.8,
            "paired": {"w": 1, "l": 0, "t": 9}
        },
        {
            "id": "mixed-branch",
            "label": "shared-label",
            "ref_kind": "branch",
            "provenance": provenance.clone(),
            "score": 0.8,
            "paired": {"w": 1, "l": 0, "t": 9}
        }
    ]});
    let (status, refused) = running
        .invoke("content.benchmark_record", TOKEN, mixed, None, None, None)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("records[1].label"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        json!("mixed_ref_kind"),
        "{refused}"
    );

    running.shutdown().await;
}

/// @verify=contentwp1.7 — a pinned leaderboard snapshot records source facts and official_rank false.
#[tokio::test]
async fn leaderboard_snapshot_official_rank_false() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let registry = conveyor_actions::registry();
    let spec = registry
        .get("content.leaderboard_snapshot")
        .expect("content.leaderboard_snapshot is registered");
    assert_eq!(spec.kind.as_str(), "internal");
    assert_eq!(spec.effect.as_str(), "write");
    assert!(spec.idempotent);
    assert_eq!(spec.scope_names(), vec!["documents:write"]);
    assert_eq!(spec.timeout_ms, 30000);
    assert_eq!(spec.tenancy.as_str(), "tenant");

    // No submission automation exists in the content family.
    let content_actions: Vec<&str> = registry
        .names()
        .into_iter()
        .filter(|name| name.starts_with("content."))
        .collect();
    assert!(
        content_actions.contains(&"content.leaderboard_snapshot"),
        "{content_actions:?}"
    );
    assert!(
        !content_actions
            .iter()
            .any(|name| name.contains("submit") || name.contains("submission")),
        "no submission automation action exists: {content_actions:?}"
    );

    let csv = "rank,model,score,hidden\n1,alpha,0.90,false\n2,beta,0.80,false\n3,gamma,0.70,true\n4,delta,0.60,false\n";
    let csv_sha = hex(&Sha256::digest(csv.as_bytes()));
    let input = json!({
        "source_url": "https://leaderboard.example.org/table.csv",
        "revision": "rev-2026-12-17",
        "retrieved_at": "2026-12-17T01:02:03Z",
        "csv": csv,
        "hidden_policy": ["hidden_rows_excluded_from_visible_stats"],
        "source_allowlist": ["leaderboard.example.org"],
    });
    let (status, body) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let out = output(&body);
    let document_id = out["document_id"]
        .as_str()
        .expect("the ledger document id")
        .to_owned();
    assert_eq!(out["version"], json!(1), "{out}");
    assert_eq!(out["idempotent_replay"], json!(false), "{out}");
    let entry = &out["entry"];
    assert_eq!(
        entry["source_url"],
        json!("https://leaderboard.example.org/table.csv")
    );
    assert_eq!(entry["revision"], json!("rev-2026-12-17"));
    assert_eq!(entry["retrieved_at"], json!("2026-12-17T01:02:03Z"));
    assert_eq!(entry["csv_sha256"], json!(csv_sha));
    assert_eq!(
        entry["hidden_policy"][0],
        json!("hidden_rows_excluded_from_visible_stats")
    );
    assert_eq!(entry["total_count"], json!(4));
    assert_eq!(entry["visible_count"], json!(3));
    assert_eq!(entry["hidden_count"], json!(1));
    let median = entry["visible_median"]
        .as_f64()
        .expect("the visible median");
    assert!((median - 0.80).abs() < 1e-9, "median = {median}");
    assert_eq!(entry["rank_context"]["rank_column_present"], json!(true));
    assert_eq!(entry["rank_context"]["visible_rank_min"], json!(1));
    assert_eq!(entry["rank_context"]["visible_rank_max"], json!(4));
    let visible = entry["rank_context"]["visible"]
        .as_array()
        .expect("visible rows");
    assert_eq!(visible.len(), 3, "{entry}");
    assert_eq!(visible[0]["label"], json!("alpha"));
    assert_eq!(visible[2]["label"], json!("delta"));
    assert_eq!(visible[2]["rank"], json!(4));
    assert_eq!(entry["official_rank"], json!(false));
    assert_eq!(entry["submission_automation"], json!(false));
    assert_eq!(entry["reference_only"], json!(true));
    let caveats: Vec<String> = entry["caveats"]
        .as_array()
        .expect("caveats")
        .iter()
        .filter_map(|caveat| caveat.as_str().map(str::to_owned))
        .collect();
    assert!(
        caveats
            .iter()
            .any(|caveat| caveat.to_ascii_lowercase().contains("reference-only")),
        "{caveats:?}"
    );
    assert!(
        caveats.iter().any(|caveat| caveat
            .to_ascii_lowercase()
            .contains("official_rank is false")),
        "{caveats:?}"
    );
    assert!(
        caveats.iter().any(|caveat| caveat
            .to_ascii_lowercase()
            .contains("no submission automation")),
        "{caveats:?}"
    );

    // Stored as a content.evidence_ledger/1 document in meta.evidence_ledger.
    let (status, got) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {got}");
    let got_out = output(&got);
    assert_eq!(got_out["version"], json!(1), "{got_out}");
    let meta = &got_out["meta"];
    assert_eq!(meta["schema"], json!("content.evidence_ledger/1"), "{meta}");
    assert_eq!(
        meta["evidence_ledger"]["schema"],
        json!("content.evidence_ledger/1")
    );
    let stored_leaderboards = meta["evidence_ledger"]["leaderboards"]
        .as_array()
        .expect("the stored leaderboards");
    assert_eq!(stored_leaderboards.len(), 1, "{meta}");
    assert_eq!(stored_leaderboards[0]["csv_sha256"], json!(csv_sha));
    assert_eq!(stored_leaderboards[0]["official_rank"], json!(false));

    // Idempotent by CSV bytes hash: the same bytes return the same document and version.
    let (status, replay) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{replay}");
    let replay_out = output(&replay);
    assert_eq!(replay_out["document_id"], json!(document_id));
    assert_eq!(replay_out["version"], json!(1));
    assert_eq!(replay_out["idempotent_replay"], json!(true));

    // A second CSV supplied by document_id updates the existing ledger with a new revision.
    let csv2 =
        "rank,model,score,hidden\n1,alpha,0.95,false\n2,beta,0.85,false\n3,gamma,0.75,false\n";
    let csv2_sha = hex(&Sha256::digest(csv2.as_bytes()));
    let (status, csv_doc) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": "Leaderboard CSV rev 2", "body": csv2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{csv_doc}");
    let csv_doc_id = output(&csv_doc)["id"]
        .as_str()
        .expect("the CSV document id")
        .to_owned();
    let update_input = json!({
        "source_url": "https://leaderboard.example.org/table.csv",
        "revision": "rev-2026-12-18",
        "retrieved_at": "2026-12-18T01:02:03Z",
        "document_id": csv_doc_id,
        "hidden_policy": ["hidden_rows_excluded_from_visible_stats"],
        "source_allowlist": ["leaderboard.example.org"],
        "ledger_document_id": document_id,
    });
    let (status, updated) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            update_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    let updated_out = output(&updated);
    assert_eq!(updated_out["document_id"], json!(document_id));
    assert_eq!(updated_out["version"], json!(2), "{updated_out}");
    assert_eq!(updated_out["idempotent_replay"], json!(false));
    assert_eq!(updated_out["entry"]["revision"], json!("rev-2026-12-18"));
    assert_eq!(updated_out["entry"]["csv_sha256"], json!(csv2_sha));
    assert_eq!(updated_out["entry"]["total_count"], json!(3));
    assert_eq!(updated_out["entry"]["visible_count"], json!(3));
    assert_eq!(updated_out["entry"]["hidden_count"], json!(0));
    let median2 = updated_out["entry"]["visible_median"]
        .as_f64()
        .expect("the second visible median");
    assert!((median2 - 0.85).abs() < 1e-9, "median2 = {median2}");
    assert_eq!(updated_out["entry"]["official_rank"], json!(false));

    // The updated document merges both leaderboard entries and records a new revision.
    let (status, got) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{got}");
    let got_out = output(&got);
    assert_eq!(got_out["version"], json!(2), "{got_out}");
    let leaderboards = got_out["meta"]["evidence_ledger"]["leaderboards"]
        .as_array()
        .expect("the merged leaderboards");
    assert_eq!(leaderboards.len(), 2, "{got_out}");
    assert_eq!(leaderboards[0]["csv_sha256"], json!(csv_sha));
    assert_eq!(leaderboards[1]["csv_sha256"], json!(csv2_sha));
    assert_eq!(leaderboards[1]["official_rank"], json!(false));
    let (status, revisions) = running
        .invoke(
            "documents.revision_list",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.revision_list: {revisions}");
    let revisions = output(&revisions).as_array().expect("revision list");
    assert_eq!(revisions.len(), 2, "{revisions:?}");
    assert_eq!(revisions[0]["seq"], json!(2));
    assert_eq!(revisions[0]["label"], json!("leaderboard_snapshot"));
    assert_eq!(revisions[1]["seq"], json!(1));

    // Repeating the same CSV bytes via document_id is an idempotent replay.
    let (status, replay2) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            update_input,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{replay2}");
    let replay2_out = output(&replay2);
    assert_eq!(replay2_out["document_id"], json!(document_id));
    assert_eq!(replay2_out["version"], json!(2));
    assert_eq!(replay2_out["idempotent_replay"], json!(true));

    // A source outside the allowlist is refused.
    let outside = json!({
        "source_url": "https://evil.example.com/table.csv",
        "revision": "rev-1",
        "csv": csv,
        "hidden_policy": ["hidden_rows_excluded_from_visible_stats"],
        "source_allowlist": ["leaderboard.example.org"],
    });
    let (status, refused) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            outside,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("source_url"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        json!("source_not_allowlisted"),
        "{refused}"
    );

    // A redirect to a disallowed target is refused by the same guard.
    let redirect = json!({
        "source_url": "https://leaderboard.example.org/table.csv",
        "revision": "rev-1",
        "csv": csv,
        "hidden_policy": ["hidden_rows_excluded_from_visible_stats"],
        "source_allowlist": ["leaderboard.example.org"],
        "redirect_target": "https://evil.example.com/table.csv",
    });
    let (status, refused) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            redirect,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("redirect_target"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        json!("disallowed_redirect_target"),
        "{refused}"
    );

    // A loopback or private target is refused even without an allowlist (SSRF guard).
    let ssrf = json!({
        "source_url": "https://127.0.0.1/table.csv",
        "revision": "rev-1",
        "csv": csv,
        "hidden_policy": ["hidden_rows_excluded_from_visible_stats"],
    });
    let (status, refused) = running
        .invoke(
            "content.leaderboard_snapshot",
            TOKEN,
            ssrf,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        json!("source_url"),
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        json!("source_target_refused"),
        "{refused}"
    );

    running.shutdown().await;
}
