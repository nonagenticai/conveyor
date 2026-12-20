//! #2423 P3 — `proofs.catalogue`: recorded rows from three sources, never a computed verdict.
//!
//! @verify=CATA-CATALOGUE — the catalogue returns the tenant's certificates newest-first and
//! bounded, with their link grade and link, plus the extractions and gaps from the installed
//! index; a row the engine did not record is never synthesised, and a missing index is a named
//! gap rather than an error that hides the absence.
//!
//! This file is its own test binary because it sets `CONVEYOR_WEB_ROOT` (`set_var` is
//! process-global; edition 2024 makes it `unsafe`, and the safety condition is that no other
//! test in this process reads it concurrently — there is exactly one test here).
//!
//! `cargo test -p conveyor-actions --test proofs_catalogue`.

#[path = "support/mod.rs"]
mod support;

use std::path::Path;

use conveyor_actions::invoke;
use serde_json::{Value, json};
use uuid::Uuid;

fn digest(seed: char) -> String {
    seed.to_string().repeat(64)
}

/// One certificate for `tenant`, written as the superuser, returning its id.
async fn seed_proof(
    pool: &sqlx::PgPool,
    tenant: Uuid,
    subject: Uuid,
    seed: char,
    grade: &str,
    created_at: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO proof (tenant_id, subject_type, subject_id, spec_name, spec_sha256,
                            facts_canonical, facts_sha256, lean_source, theorem, trust, verdict,
                            computation_time_ms, idempotency_key, certificate_sha256,
                            link_grade, link, created_at)
         VALUES ($1, 'card', $2, 'docs/SPEC_V2.md', $3,
                 '{\"cards\":[]}', $3, 'theorem delivery : True := by trivial', 'delivery',
                 'kernel', 'proven', 12.5, $4, $5, $6, $7, $8::timestamptz)
         RETURNING id",
    )
    .bind(tenant)
    .bind(subject)
    .bind(digest('f'))
    .bind(format!("invocation-{seed}"))
    .bind(digest(seed))
    .bind(grade)
    .bind(json!({"kind": "lake_build", "ref": format!("sha256:{seed}")}))
    .bind(created_at)
    .fetch_one(pool)
    .await
    .expect("seed proof")
}

/// Write the installed extraction index under a temp web root.
fn write_extraction_index(root: &Path, extractions: Value, gaps: Value) {
    let data = root.join("design/data");
    std::fs::create_dir_all(&data).expect("the design/data directory");
    std::fs::write(
        data.join("extraction.json"),
        serde_json::to_string_pretty(&json!({
            "schema": "conveyor-extraction/v1",
            "ci": {"repository": null, "run_id": null, "sha": null},
            "manifests": ["proof/generated/manifest.json"],
            "extractions": extractions,
            "gaps": gaps,
        }))
        .expect("the index json"),
    )
    .expect("write the extraction index");
}

async fn catalogue(pg: &support::Pg, seeded: &support::Seeded, limit: u16) -> Value {
    let outcome = invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        support::proof::request(
            "proofs.catalogue",
            seeded.user_id,
            json!({"limit": limit}),
            None,
        ),
    )
    .await
    .expect("proofs.catalogue");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    outcome
        .body
        .get("output")
        .cloned()
        .unwrap_or_else(|| panic!("no output: {}", outcome.body))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_catalogue_serves_only_records_rows() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // A bare second tenant: the cross-tenant assertion only needs a tenant row and a certificate.
    let b_tenant: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ('dev-b', 'B') RETURNING id")
            .fetch_one(&pg.super_pool)
            .await
            .expect("tenant b");

    let created = "2026-12-13T00:00:0";
    let a_assumed = seed_proof(
        &pg.super_pool,
        a.tenant_id,
        Uuid::now_v7(),
        'a',
        "assumed",
        &format!("{created}1Z"),
    )
    .await;
    let a_traced = seed_proof(
        &pg.super_pool,
        a.tenant_id,
        Uuid::now_v7(),
        'b',
        "traced",
        &format!("{created}2Z"),
    )
    .await;
    let a_extracted = seed_proof(
        &pg.super_pool,
        a.tenant_id,
        Uuid::now_v7(),
        'c',
        "extracted",
        &format!("{created}3Z"),
    )
    .await;
    let b_proof = seed_proof(
        &pg.super_pool,
        b_tenant,
        Uuid::now_v7(),
        'd',
        "assumed",
        "2026-12-13T00:00:09Z",
    )
    .await;

    let extractions = json!([{
        "verify": "PROOF-ORDER",
        "theorem": "proof_order",
        "statement": "forall s p, requires s = ok sl -> p in sl -> p < s",
        "link": {"backend": "extracted", "name": "Step.requires", "type": "Step -> Result"},
        "grade": "extracted",
        "evidence_command": "bash proof/scripts/check.sh",
        "lean_sha256": "a".repeat(64),
        "extracted_sha256": "b".repeat(64),
        "source": "proof/generated/manifest.json",
    }]);
    let gaps = json!([{
        "verify": "PROOF-LINK",
        "reason": "no [[step]] in the vocabulary matches the extracted definition",
        "source": "proof/generated/manifest.json",
    }]);

    let root = std::env::temp_dir().join(format!("conveyor-catalogue-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&root).expect("the temp web root");
    write_extraction_index(&root, extractions.clone(), gaps.clone());

    // SAFETY: this file is its own test binary and has exactly one test, so no other thread reads
    // the environment concurrently while it is set.
    unsafe { std::env::set_var("CONVEYOR_WEB_ROOT", &root) };

    // Bounded and newest-first, with each row's grade and link; B's certificate never appears.
    let bounded = catalogue(&pg, &a, 2).await;
    let certificates = bounded["certificates"].as_array().expect("certificates");
    assert_eq!(certificates.len(), 2, "the limit bounds the catalogue");
    assert_eq!(certificates[0]["link_grade"], "extracted", "newest first");
    assert_eq!(certificates[1]["link_grade"], "traced");
    let ids: Vec<String> = certificates
        .iter()
        .map(|row| row["id"].as_str().expect("an id").to_owned())
        .collect();
    assert!(ids.iter().any(|id| id == &a_extracted.to_string()));
    assert!(ids.iter().any(|id| id == &a_traced.to_string()));
    assert!(
        !ids.iter().any(|id| id == &a_assumed.to_string()),
        "older than the bound"
    );
    assert!(
        !ids.iter().any(|id| id == &b_proof.to_string()),
        "another tenant's row"
    );
    for row in certificates {
        assert!(row.get("link").is_some(), "a row carries its link: {row}");
        assert!(
            row["certificate_sha256"]
                .as_str()
                .is_some_and(|value| value.len() == 64),
            "a row carries its digest: {row}"
        );
    }

    // The extractions and gaps are the index's, verbatim and each labelled with its source.
    assert_eq!(bounded["extractions"], extractions);
    assert_eq!(bounded["gaps"], gaps);
    assert_eq!(
        bounded["extractions"][0]["source"], "proof/generated/manifest.json",
        "an extraction names the manifest it was derived from"
    );

    // No index: an empty extraction list and one named gap, never an error.
    std::fs::remove_file(root.join("design/data/extraction.json")).expect("remove the index");
    let missing = catalogue(&pg, &a, 10).await;
    assert_eq!(
        missing["extractions"],
        json!([]),
        "no synthesised extraction"
    );
    let missing_gaps = missing["gaps"].as_array().expect("gaps");
    assert_eq!(missing_gaps.len(), 1, "one named gap for the absence");
    assert_eq!(missing_gaps[0]["verify"], "EXTRACTION-INDEX");
    assert!(
        missing_gaps[0]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("absent")),
        "the gap names the absence: {missing_gaps:?}"
    );
    // The certificates are still read from the database, independent of the index.
    assert_eq!(
        missing["certificates"].as_array().map(Vec::len),
        Some(3),
        "limit 10 returns every certificate the tenant recorded"
    );

    unsafe { std::env::remove_var("CONVEYOR_WEB_ROOT") };
    let _ = std::fs::remove_dir_all(&root);
}
