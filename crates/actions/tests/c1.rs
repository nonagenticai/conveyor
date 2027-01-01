//! C1 — measurement and improvement: the first governed unit of the CMMI-5 loop.
//!
//! The loop is composed over the existing instruments — eval, benchmark, kata, metrics and the
//! decision ladder — with no second metrics store, no second decision store and no new table:
//!
//! - `C1-BASELINE`: an opened configuration change names its instrument, the locked held-out
//!   split digest and the noise band; the metrics read behind it names the `metric_threshold`
//!   version it used.
//! - `C1-REFUSAL`: a change with no instrument is refused at open and at adoption; a versioned
//!   change pins its before/after versions and instrument, a non-comparable pair is refused
//!   `409 not_comparable`, and a measured regression records its revert.
//! - `C1-CAUSE`: a measured deviation opens a causal analysis whose `kata.problem` record names
//!   the cause, the instrument and the observed signal; the candidate change is proposed only
//!   after the falsifiable hypothesis.
//! - `C1-ADOPT`: adoption is a different human's decision behind the `kata.adopt` gate; it
//!   refuses self-approval and a missing before/after pair, and writes one `decision` row
//!   carrying the before/after evidence and the keep/revert rule.
//!
//! `cargo test -p conveyor-actions --test c1`.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The body's output section (actions answer `{output: …}`).
fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// Open one kata on the eval instrument with the C1 baseline fields.
async fn open_change(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    instrument_version: Uuid,
    signature: &str,
    target_ref: &str,
    threshold: f64,
) -> String {
    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": signature,
                "title": "C1 change",
                "target_surface": "procedure",
                "target_ref": target_ref,
                "target_tenant_id": anchor.target_tenant_id,
                "instrument_version_id": instrument_version,
                "threshold": threshold,
                "noise_band": 0.25,
                "threshold_version": 1,
                "base_ref": {"kind": "procedure", "ref": target_ref, "version": 1},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "kata.open {signature}: {body}");
    output(&body)["id"]
        .as_str()
        .expect("the kata id")
        .to_owned()
}

/// Measure a kata on the instrument's held-out runs.
async fn measure(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
    instrument: &support::kata::Instrument,
) -> (u16, Value) {
    running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "candidate_run_id": instrument.candidate_run_id,
                "baseline_run_id": instrument.baseline_run_id,
            }),
            None,
            None,
            None,
        )
        .await
}

/// Request the `kata.adopt` gate for one kata through the ordinary approval surface.
async fn request_adoption_gate(running: &support::Running, login: &str, kata_id: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            login,
            json!({
                "gate": "kata.adopt",
                "kind": "action",
                "action": "kata.adopt",
                "input": {"kata_id": kata_id},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "open the adoption gate: {body}");
    Uuid::parse_str(output(&body)["id"].as_str().expect("the adoption gate id"))
        .expect("the adoption gate id is a uuid")
}

/// Decide an approval gate through the ordinary approval surface.
async fn decide_gate(running: &support::Running, token: &str, gate: Uuid) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            token,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "decide the gate: {body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");
}

/// The procedure key's versions and statuses, read inside the tenant's scope.
async fn procedure_statuses(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
) -> Vec<(String, i64)> {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the procedure read");
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT status, version FROM procedure
          WHERE tenant_id = $1 AND key = $2 ORDER BY version",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_all(&mut *tx)
    .await
    .expect("the procedure versions");
    tx.commit().await.expect("commit the procedure read");
    rows
}

/// @verify=C1-BASELINE — an opened configuration change names its instrument, split digest and band.
#[tokio::test]
async fn c1_baseline_names_instrument_and_band() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[1.0, 1.0],
        &[0.0, 0.0],
        &[0.5, 0.5],
        &[1.0, 1.0],
    )
    .await;
    let running = support::Running::start(&pg).await;

    // The locked instrument's held-out split digest, read through the public eval surface.
    let (status, version) = running
        .invoke(
            "eval_versions.get",
            anchor.token,
            json!({"id": instrument.version_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{version}");
    let split_sha256 = output(&version)["split_sha256"]
        .as_str()
        .expect("the locked split digest")
        .to_owned();

    // The versioned metric_threshold the baseline reads.
    let (status, threshold) = running
        .invoke(
            "metrics.threshold_update",
            anchor.token,
            json!({
                "level": "C0",
                "metrics": {"runs.total": 0.0},
                "note": "C1 baseline threshold",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{threshold}");
    let threshold_version = output(&threshold)["version"]
        .as_i64()
        .expect("the threshold version");
    assert_eq!(threshold_version, 1);
    let (status, maturity) = running
        .invoke(
            "metrics.maturity",
            anchor.token,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{maturity}");
    assert_eq!(
        output(&maturity)["threshold_version"].as_i64(),
        Some(threshold_version),
        "the metrics read names the threshold version it used: {maturity}"
    );
    assert_eq!(output(&maturity)["level"], "C0", "{maturity}");

    let pin = json!({"kind": "procedure", "ref": "retry-rule", "version": 1});
    let (status, opened) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "c1-baseline",
                "title": "C1 baseline",
                "target_surface": "procedure",
                "target_ref": "process:baseline-fixture",
                "target_tenant_id": anchor.target_tenant_id,
                "instrument_version_id": instrument.version_id,
                "threshold": 0.1,
                "noise_band": 0.25,
                "threshold_version": threshold_version,
                "base_ref": pin,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{opened}");
    let kata = output(&opened);
    assert_eq!(
        kata["instrument_version_id"],
        instrument.version_id.to_string(),
        "{opened}"
    );
    assert_eq!(kata["split"], "test", "{opened}");
    assert_eq!(
        kata["split_sha256"],
        split_sha256.as_str(),
        "the held-out split digest is copied from the locked instrument: {opened}"
    );
    assert_eq!(kata["noise_band"], 0.25, "{opened}");
    assert_eq!(kata["threshold_version"], threshold_version, "{opened}");
    assert_eq!(
        kata["base_ref"], pin,
        "the pinned configuration refs round-trip: {opened}"
    );
    assert_eq!(kata["prediction_payload"]["noise_band"], 0.25, "{opened}");
    assert_eq!(
        kata["prediction_payload"]["threshold_version"], threshold_version,
        "{opened}"
    );

    // The same baseline reads back through `kata.get`.
    let kata_id = kata["id"].as_str().expect("the kata id").to_owned();
    let (status, read_back) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": kata_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read_back}");
    let out = output(&read_back);
    assert_eq!(
        out["instrument_version_id"],
        instrument.version_id.to_string()
    );
    assert_eq!(out["split"], "test");
    assert_eq!(out["split_sha256"], split_sha256.as_str());
    assert_eq!(out["noise_band"], 0.25);
    assert_eq!(out["threshold_version"], threshold_version);
    assert_eq!(out["base_ref"], pin);

    running.shutdown().await;
}

/// @verify=C1-REFUSAL — an unmeasured change is refused; a versioned change pins and reverts.
#[tokio::test]
async fn c1_versioned_change_is_held_out() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let _reviewer = support::kata::reviewer(&pg).await;
    let (baseline_proc, candidate_proc) =
        support::kata::published_pair(&pg, &anchor.seeded, "c1-versioned").await;
    // The candidate is 1.0 on the held-out side and 0.0 on train; the baseline is 0.5 on the
    // held-out side and 1.0 on train. Reading the whole instrument would give a negative
    // movement; the held-out baseline gives +0.5.
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[1.0, 1.0],
        &[0.0, 0.0],
        &[0.5, 0.5],
        &[1.0, 1.0],
    )
    .await;
    let running = support::Running::start(&pg).await;

    // A change with no instrument is refused at open.
    let (status, refused_open) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "c1-no-instrument",
                "title": "Unmeasured change",
                "target_surface": "procedure",
                "target_ref": "process:unmeasured",
                "target_tenant_id": anchor.target_tenant_id,
                "threshold": 0.1,
                "noise_band": 0.25,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused_open}");
    assert_eq!(
        refused_open["type"], "kata_not_measurable",
        "{refused_open}"
    );

    let kata_id = open_change(
        &running,
        &anchor,
        instrument.version_id,
        "c1-versioned",
        &baseline_proc.to_string(),
        0.1,
    )
    .await;
    support::kata::to_proposed(
        &running,
        &anchor,
        &kata_id,
        &instrument,
        &candidate_proc.to_string(),
    )
    .await;

    let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 200, "{measured}");
    let kata = output(&measured);
    assert_eq!(kata["status"], "measured", "{measured}");
    let measurement = &kata["measurement"];
    assert_eq!(measurement["split"], "test", "{measured}");
    assert_eq!(
        measurement["instrument_version_id"],
        instrument.version_id.to_string(),
        "{measured}"
    );
    assert_eq!(
        measurement["candidate_run_id"],
        instrument.candidate_run_id.to_string(),
        "{measured}"
    );
    assert_eq!(
        measurement["baseline_run_id"],
        instrument.baseline_run_id.to_string(),
        "{measured}"
    );
    assert_eq!(
        measurement["candidate_cases"], instrument.held_out_cases,
        "only the held-out cases contributed: {measured}"
    );
    assert_eq!(measurement["candidate_score"], 1.0, "{measured}");
    assert_eq!(measurement["baseline_score"], 0.5, "{measured}");
    assert_eq!(measurement["delta"], 0.5, "{measured}");
    assert_eq!(measurement["verdict"], "improved", "{measured}");
    assert_eq!(
        kata["baseline_version_id"],
        baseline_proc.to_string(),
        "the pre-change version is pinned: {measured}"
    );
    let gets = kata["gets"].as_array().expect("the Gets");
    let solution = gets
        .iter()
        .find(|get| get["get"] == "solution")
        .expect("the solution Get");
    assert_eq!(
        solution["content"]["candidate_ref"],
        candidate_proc.to_string(),
        "the candidate version is pinned: {measured}"
    );

    // A run from a different instrument is refused `409 not_comparable`, never averaged.
    let other = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.3, 0.3],
        &[0.0, 0.0],
        &[0.3, 0.3],
        &[0.0, 0.0],
    )
    .await;
    let (status, not_comparable) = running
        .invoke(
            "eval_climbs.compare",
            anchor.token,
            json!({
                "a_run_id": instrument.baseline_run_id,
                "b_run_id": other.baseline_run_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{not_comparable}");
    assert_eq!(not_comparable["type"], "not_comparable", "{not_comparable}");

    // A measured regression restores the pre-change version and records the revert.
    let (baseline_reg, candidate_reg) =
        support::kata::published_pair(&pg, &anchor.seeded, "c1-regression").await;
    let regressive = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.2, 0.2],
        &[0.0, 0.0],
        &[0.8, 0.8],
        &[0.8, 0.8],
    )
    .await;
    let regated_kata = open_change(
        &running,
        &anchor,
        regressive.version_id,
        "c1-regression",
        &baseline_reg.to_string(),
        0.1,
    )
    .await;
    support::kata::to_proposed(
        &running,
        &anchor,
        &regated_kata,
        &regressive,
        &candidate_reg.to_string(),
    )
    .await;
    let (status, reverted) = measure(&running, &anchor, &regated_kata, &regressive).await;
    assert_eq!(status, 200, "{reverted}");
    let out = output(&reverted);
    assert_eq!(out["status"], "reverted", "{reverted}");
    assert_eq!(out["measurement"]["verdict"], "regressed", "{reverted}");
    assert_eq!(out["revert"]["restored"], true, "{reverted}");
    assert_eq!(
        out["revert"]["baseline_version_id"],
        baseline_reg.to_string(),
        "{reverted}"
    );
    assert_eq!(
        out["revert"]["candidate_version_id"],
        candidate_reg.to_string(),
        "{reverted}"
    );
    let reason = out["revert"]["reason"].as_str().expect("the revert reason");
    assert!(
        reason.contains("threshold") && reason.contains("regressed"),
        "the revert names why: {reason}"
    );
    assert_eq!(
        procedure_statuses(&pg, &anchor.seeded, "c1-regression").await,
        vec![("published".to_owned(), 1), ("retired".to_owned(), 2)],
        "the target surface is back at its pre-change version"
    );

    // A change with no instrument pin is refused when it reaches adoption, even with an
    // approved gate and a measured row — the adoption gate checks the change's own pin.
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the unmeasured fixture");
    let unmeasured_id: Uuid = sqlx::query_scalar(
        "INSERT INTO kata
             (tenant_id, job_binding_id, release_hash, signature, title, target_surface,
              target_ref, status, created_by, threshold)
         VALUES ($1, $2, $3, $4, 'Unmeasured change', 'procedure', 'process:unmeasured',
                 'measured', $5, 0.1)
         RETURNING id",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(anchor.binding_id)
    .bind(&anchor.release_hash)
    .bind(format!("c1-no-instrument-{}", Uuid::now_v7()))
    .bind(anchor.seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the unmeasured kata");
    let measurement_result = json!({
        "verdict": "improved",
        "threshold": 0.1,
        "directed_delta": 0.5,
        "split": "test",
        "instrument_version_id": instrument.version_id.to_string(),
    });
    sqlx::query(
        "INSERT INTO kata_measurement
             (tenant_id, kata_id, instrument_version_id, metric_key, candidate_run_id,
              baseline_run_id, candidate_cases, baseline_cases, candidate_score, baseline_score,
              delta, result)
         VALUES ($1, $2, $3, 'pass', $4, $5, $6, $6, 1.0, 0.5, 0.5, $7)",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(unmeasured_id)
    .bind(instrument.version_id)
    .bind(instrument.candidate_run_id)
    .bind(instrument.baseline_run_id)
    .bind(instrument.held_out_cases as i32)
    .bind(&measurement_result)
    .execute(&mut *tx)
    .await
    .expect("insert the unmeasured change's measurement");
    tx.commit().await.expect("commit the unmeasured fixture");

    let unmeasured = unmeasured_id.to_string();
    let gate = request_adoption_gate(&running, anchor.token, &unmeasured).await;
    decide_gate(&running, support::kata::KATA_REVIEWER, gate).await;
    let (status, refused) = running
        .invoke_approved(
            "kata.adopt",
            support::kata::KATA_REVIEWER,
            json!({"kata_id": unmeasured, "note": "an unmeasured change adopts nothing"}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "instrument_missing", "{refused}");
    let (status, after) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": unmeasured_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{after}");
    assert_eq!(output(&after)["status"], "measured", "{after}");
    assert_eq!(output(&after)["adoption"], json!(null), "{after}");

    running.shutdown().await;
}

/// @verify=C1-CAUSE — a measured deviation opens a causal analysis naming cause and signal.
#[tokio::test]
async fn c1_deviation_opens_causal_analysis() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.2, 0.2],
        &[0.2, 0.2],
        &[0.9, 0.9],
        &[0.9, 0.9],
    )
    .await;
    support::kata::run_candidate(&pg.owner, &anchor.seeded, &instrument).await;
    let running = support::Running::start(&pg).await;

    // The measured deviation: the instrument comparison crosses the band (baseline 0.9,
    // candidate 0.2).
    let (status, compared) = running
        .invoke(
            "eval_climbs.compare",
            anchor.token,
            json!({
                "a_run_id": instrument.baseline_run_id,
                "b_run_id": instrument.candidate_run_id,
                "pass_threshold": 0.5,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{compared}");
    let comparison = output(&compared);
    assert_eq!(comparison["comparable"], true, "{compared}");
    let delta = comparison["delta"].as_f64().expect("the measured delta");
    assert!(
        (delta + 0.7).abs() < 1e-9,
        "the measured deviation is 0.2 - 0.9 = -0.7: {compared}"
    );

    let kata_id = open_change(
        &running,
        &anchor,
        instrument.version_id,
        "c1-cause",
        "process:cause-fixture",
        0.1,
    )
    .await;

    // The Gets keep their separation: analyse requires the observation first.
    let (status, out_of_order) = running
        .invoke(
            "kata.analyse",
            anchor.token,
            json!({"kata_id": kata_id, "problem_statement": "before seeing the work"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{out_of_order}");
    assert_eq!(out_of_order["type"], "get_out_of_order", "{out_of_order}");

    let (status, observed) = running
        .invoke(
            "kata.observe",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "observation": "the held-out pass rate fell after v2",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{observed}");
    assert_eq!(output(&observed)["status"], "observed", "{observed}");

    let cause = "the retry rule omits the idempotency key";
    let observed_signal = "held-out pass rate fell from 0.9 to 0.2";
    let deviation = json!({
        "metric": comparison["metric"],
        "delta": delta,
        "a_only": comparison["a_only"],
        "b_only": comparison["b_only"],
        "p_value": comparison["p_value"],
    });
    let (status, analysed) = running
        .invoke(
            "kata.analyse",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "problem_statement": "v2 regressed the held-out pass metric",
                "cause": cause,
                "deviation": deviation,
                "observed_signal": observed_signal,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{analysed}");
    let analysed_out = output(&analysed);
    assert_eq!(analysed_out["status"], "analysed", "{analysed}");
    let problem = &analysed_out["problem"];
    assert_eq!(problem["cause"], cause, "{analysed}");
    assert_eq!(problem["observed_signal"], observed_signal, "{analysed}");
    assert_eq!(problem["deviation"]["delta"], delta, "{analysed}");
    assert_eq!(
        problem["instrument"]["version_id"],
        instrument.version_id.to_string(),
        "the causal record names the pre-registered instrument: {analysed}"
    );
    let gets = analysed_out["gets"].as_array().expect("the Gets");
    let analyse_get = gets
        .iter()
        .find(|get| get["get"] == "analyse")
        .expect("the analyse Get");
    assert_eq!(
        analyse_get["content"]["cause"], cause,
        "the immutable analyse Get carries the same record: {analysed}"
    );
    assert_eq!(
        analyse_get["content"]["instrument"]["version_id"],
        instrument.version_id.to_string(),
        "{analysed}"
    );

    // The candidate cannot precede the hypothesis.
    let (status, before_hypothesis) = running
        .invoke(
            "kata.propose",
            anchor.token,
            json!({"kata_id": kata_id, "candidate_ref": "process:cause-fixture:v2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{before_hypothesis}");
    assert_eq!(
        before_hypothesis["type"], "get_out_of_order",
        "{before_hypothesis}"
    );

    let prediction = "restoring the idempotency key raises the held-out pass rate above 0.9";
    let (status, hypothesised) = running
        .invoke(
            "kata.hypothesise",
            anchor.token,
            support::kata::Instrument {
                candidate_variant: "v2".to_owned(),
                ..instrument.clone()
            }
            .hypothesis(&kata_id, prediction),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{hypothesised}");
    assert_eq!(
        output(&hypothesised)["status"],
        "hypothesised",
        "{hypothesised}"
    );
    assert_eq!(
        output(&hypothesised)["prediction"],
        prediction,
        "{hypothesised}"
    );
    assert_eq!(
        output(&hypothesised)["instrument_version_id"],
        instrument.version_id.to_string(),
        "{hypothesised}"
    );

    let candidate_ref = "process:cause-fixture:v2";
    let (status, proposed) = running
        .invoke(
            "kata.propose",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "candidate_ref": candidate_ref,
                "description": "restore the idempotency key to the retry rule",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{proposed}");
    let proposed_out = output(&proposed);
    assert_eq!(proposed_out["status"], "proposed", "{proposed}");
    let gets = proposed_out["gets"].as_array().expect("the Gets");
    let solution = gets
        .iter()
        .find(|get| get["get"] == "solution")
        .expect("the solution Get");
    assert_eq!(
        solution["content"]["candidate_ref"], candidate_ref,
        "the candidate change is named after the hypothesis: {proposed}"
    );
    let order: Vec<&str> = gets.iter().filter_map(|get| get["get"].as_str()).collect();
    assert_eq!(order, ["observe", "analyse", "hypothesis", "solution"]);

    running.shutdown().await;
}

/// @verify=C1-ADOPT — adoption is a different-human decision carrying before/after evidence.
#[tokio::test]
async fn c1_adoption_has_before_after_and_gate() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let reviewer = support::kata::reviewer(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.9, 0.9],
        &[0.0, 0.0],
        &[0.4, 0.4],
        &[0.9, 0.9],
    )
    .await;
    let running = support::Running::start(&pg).await;
    let kata_id = open_change(
        &running,
        &anchor,
        instrument.version_id,
        "c1-adoption",
        "process:adopt-fixture",
        0.1,
    )
    .await;
    support::kata::to_proposed(
        &running,
        &anchor,
        &kata_id,
        &instrument,
        "process:adopt-fixture:v2",
    )
    .await;
    let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(output(&measured)["status"], "measured", "{measured}");
    assert_eq!(
        output(&measured)["measurement"]["verdict"],
        "improved",
        "{measured}"
    );

    // Self-approval: the kata's own actor decides the gate; adoption is refused by name and
    // writes no decision row.
    let gate = request_adoption_gate(&running, support::kata::KATA_REVIEWER, &kata_id).await;
    decide_gate(&running, anchor.token, gate).await;
    let (status, self_approval) = running
        .invoke_approved(
            "kata.adopt",
            support::kata::KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "the kata approves itself"}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 403, "{self_approval}");
    assert_eq!(
        self_approval["type"], "kata_self_approval",
        "{self_approval}"
    );
    let (status, still_measured) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": kata_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{still_measured}");
    assert_eq!(output(&still_measured)["status"], "measured");
    assert_eq!(output(&still_measured)["adoption"], json!(null));
    let (status, no_decisions) = running
        .invoke(
            "ladder.list",
            anchor.token,
            json!({"kind": "kata.adoption"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{no_decisions}");
    assert!(
        output(&no_decisions)["items"]
            .as_array()
            .is_some_and(|items| items.is_empty()),
        "a refused self-approval writes no decision row: {no_decisions}"
    );

    // A different human decides the gate; the adoption succeeds and lands on one decision row
    // carrying the before/after evidence and the keep/revert rule.
    let gate = request_adoption_gate(&running, anchor.token, &kata_id).await;
    decide_gate(&running, support::kata::KATA_REVIEWER, gate).await;
    let (status, adopted) = running
        .invoke_approved(
            "kata.adopt",
            support::kata::KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "worth keeping"}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 201, "{adopted}");
    assert_eq!(output(&adopted)["status"], "adopted", "{adopted}");
    assert_eq!(
        output(&adopted)["adoption"]["adopted_by"],
        reviewer.user_id.to_string(),
        "the row records the person whose decision resolved the gate: {adopted}"
    );

    let (status, decisions) = running
        .invoke(
            "ladder.list",
            anchor.token,
            json!({"kind": "kata.adoption"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decisions}");
    let items = output(&decisions)["items"].as_array().expect("decisions");
    assert_eq!(
        items.len(),
        1,
        "one adoption writes one decision: {decisions}"
    );
    let decision = &items[0];
    assert_eq!(decision["kind"], "kata.adoption", "{decisions}");
    assert_eq!(decision["rung"], "human", "{decisions}");
    assert_eq!(decision["outcome"], "accepted", "{decisions}");
    assert_eq!(decision["actor_kind"], "user", "{decisions}");
    assert_eq!(
        decision["actor_id"],
        reviewer.user_id.to_string(),
        "{decisions}"
    );
    assert_eq!(decision["approval_id"], gate.to_string(), "{decisions}");
    assert_eq!(decision["answer"], "adopt", "{decisions}");
    let meta = &decision["meta"];
    assert_eq!(meta["kata_id"], kata_id, "{decisions}");
    assert_eq!(
        meta["instrument"]["version_id"],
        instrument.version_id.to_string(),
        "{decisions}"
    );
    assert_eq!(
        meta["before"]["run_id"],
        instrument.baseline_run_id.to_string(),
        "{decisions}"
    );
    assert_eq!(meta["before"]["score"], 0.4, "{decisions}");
    assert_eq!(
        meta["before"]["cases"], instrument.held_out_cases,
        "{decisions}"
    );
    assert_eq!(
        meta["after"]["run_id"],
        instrument.candidate_run_id.to_string(),
        "{decisions}"
    );
    assert_eq!(
        meta["after"]["version_ref"], "process:adopt-fixture:v2",
        "the decision names the candidate version it adopts: {decisions}"
    );
    assert_eq!(meta["after"]["score"], 0.9, "{decisions}");
    assert_eq!(
        meta["after"]["cases"], instrument.held_out_cases,
        "{decisions}"
    );
    assert_eq!(meta["delta"], 0.5, "{decisions}");
    assert_eq!(meta["verdict"], "improved", "{decisions}");
    let rule = &meta["keep_or_revert_rule"];
    assert_eq!(rule["threshold"], 0.1, "{decisions}");
    assert_eq!(rule["verdict"], "improved", "{decisions}");
    assert_eq!(rule["directed_delta"], 0.5, "{decisions}");
    let text = rule["rule"].as_str().expect("the keep/revert rule");
    assert!(
        text.contains("keep") && text.contains("revert"),
        "the decision carries the keep/revert rule: {text}"
    );

    // An adoption with no measurement (no before/after pair) is refused.
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the no-measurement fixture");
    let no_pair_id: Uuid = sqlx::query_scalar(
        "INSERT INTO kata
             (tenant_id, job_binding_id, release_hash, signature, title, target_surface,
              target_ref, status, instrument_version_id, threshold, created_by)
         VALUES ($1, $2, $3, $4, 'No before/after', 'procedure', 'process:no-pair',
                 'measured', $5, 0.1, $6)
         RETURNING id",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(anchor.binding_id)
    .bind(&anchor.release_hash)
    .bind(format!("c1-no-pair-{}", Uuid::now_v7()))
    .bind(instrument.version_id)
    .bind(anchor.seeded.user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the no-pair kata");
    tx.commit().await.expect("commit the no-pair fixture");
    let no_pair = no_pair_id.to_string();
    let gate = request_adoption_gate(&running, anchor.token, &no_pair).await;
    decide_gate(&running, support::kata::KATA_REVIEWER, gate).await;
    let (status, refused) = running
        .invoke_approved(
            "kata.adopt",
            support::kata::KATA_REVIEWER,
            json!({"kata_id": no_pair, "note": "no evidence"}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "before_after_missing", "{refused}");
    let (status, still_measured) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": no_pair}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{still_measured}");
    assert_eq!(
        output(&still_measured)["status"],
        "measured",
        "{still_measured}"
    );
    assert_eq!(
        output(&still_measured)["adoption"],
        json!(null),
        "{still_measured}"
    );

    // The schema itself forbids a stored measurement without both sides of the pair, so a
    // missing measurement is the one state an adoption can observe without before/after.
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the pair-less measurement fixture");
    let pairless = sqlx::query(
        "INSERT INTO kata_measurement
             (tenant_id, kata_id, instrument_version_id, metric_key, candidate_run_id,
              baseline_run_id, candidate_cases, baseline_cases, candidate_score, baseline_score,
              delta, result)
         VALUES ($1, $2, $3, 'pass', NULL, $4, $5, $5, 0.9, 0.4, 0.5, $6)",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(no_pair_id)
    .bind(instrument.version_id)
    .bind(instrument.baseline_run_id)
    .bind(instrument.held_out_cases as i32)
    .bind(json!({"verdict": "improved"}))
    .execute(&mut *tx)
    .await;
    let message = pairless
        .expect_err("the schema refuses a measurement without both runs")
        .to_string();
    assert!(
        message.contains("kata_measurement_instrument_shape"),
        "the shape constraint refuses the pair-less measurement: {message}"
    );

    running.shutdown().await;
}

/// The instrument digest as the version's rows stand now.
async fn digest_now(pg: &support::Pg, anchor: &support::kata::Anchor, version_id: Uuid) -> String {
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope");
    let digest = conveyor_store::eval::version_digest_tx(&mut tx, anchor.seeded.tenant, version_id)
        .await
        .expect("digest");
    tx.commit().await.expect("commit");
    digest
}

/// Replace the input of one held-out case through its action.
async fn edit_case(running: &support::Running, token: &str, case_id: Uuid, input: &str) {
    edit_case_and_answer(running, token, case_id, input, Value::Null).await;
}

/// Replace the input and the answer key of one case through its action.
async fn edit_case_and_answer(
    running: &support::Running,
    token: &str,
    case_id: Uuid,
    input: &str,
    expected: Value,
) {
    let (status, body) = running
        .invoke(
            "eval_cases.update",
            token,
            json!({
                "id": case_id,
                "input": input,
                "expected": expected,
                "tags": [],
                "attachments": [],
                "source": "handwritten",
                "gold_provenance": "human_written",
                "meta": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// Adopt a measured kata behind a gate another person approved.
async fn adopt_approved(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
) -> (u16, Value) {
    let gate = request_adoption_gate(running, anchor.token, kata_id).await;
    decide_gate(running, support::kata::KATA_REVIEWER, gate).await;
    running
        .invoke_approved(
            "kata.adopt",
            support::kata::KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "worth keeping"}),
            None,
            gate,
        )
        .await
}

/// The kata's status and adoption as `kata.get` serves them.
async fn adoption_state(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
) -> (Value, Value) {
    let (status, body) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": kata_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let kata = output(&body);
    (kata["status"].clone(), kata["adoption"].clone())
}

/// A run records the instrument it measured. Once a case is edited, its numbers are no longer
/// this instrument's, and the kata measures nothing until the instrument is the same again.
// @verify=T11-RQ09.1
#[tokio::test]
async fn an_instrument_edited_after_its_runs_measures_nothing() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let held_out = [0.9, 0.9];
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &held_out,
        &[0.0, 0.0],
        &[0.4, 0.4],
        &[0.0, 0.0],
    )
    .await;
    let frozen = digest_now(&pg, &anchor, instrument.version_id).await;
    let (case_id, original): (Uuid, String) = sqlx::query_as(
        "SELECT id, input FROM eval_case
          WHERE version_id = $1 AND split = 'test' ORDER BY ordinal LIMIT 1",
    )
    .bind(instrument.version_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a held-out case");

    let running = support::Running::start(&pg).await;
    let kata_id = open_change(
        &running,
        &anchor,
        instrument.version_id,
        "rq09-frozen",
        "process:frozen",
        0.1,
    )
    .await;
    support::kata::to_proposed(
        &running,
        &anchor,
        &kata_id,
        &instrument,
        "process:frozen:v2",
    )
    .await;
    // The fixture inserts its runs directly; `eval_runs.start` records this digest.
    sqlx::query("UPDATE eval_run SET instrument_digest = $2 WHERE version_id = $1")
        .bind(instrument.version_id)
        .bind(&frozen)
        .execute(&pg.super_pool)
        .await
        .expect("pin the runs");

    edit_case(&running, anchor.token, case_id, "an easier question").await;
    assert_ne!(
        digest_now(&pg, &anchor, instrument.version_id).await,
        frozen
    );
    let (status, refused) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "instrument_changed", "{refused}");
    assert_eq!(
        adoption_state(&running, &anchor, &kata_id).await.0,
        "proposed"
    );

    edit_case(&running, anchor.token, case_id, &original).await;
    assert_eq!(
        digest_now(&pg, &anchor, instrument.version_id).await,
        frozen
    );
    let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(output(&measured)["status"], "measured", "{measured}");
    running.shutdown().await;
}

/// A gain on the cases the change was tuned on is no gain: with the held-out cases unmoved the
/// result is flat, and even an approved gate adopts nothing.
// @verify=T11-RQ09.2
#[tokio::test]
async fn a_gain_outside_the_held_out_cases_is_not_adopted() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.5, 0.5],
        &[1.0, 1.0],
        &[0.5, 0.5],
        &[0.0, 0.0],
    )
    .await;
    let running = support::Running::start(&pg).await;
    let kata_id = open_change(
        &running,
        &anchor,
        instrument.version_id,
        "rq09-held-out",
        "process:held-out",
        0.1,
    )
    .await;
    support::kata::to_proposed(
        &running,
        &anchor,
        &kata_id,
        &instrument,
        "process:held-out:v2",
    )
    .await;
    let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 200, "{measured}");
    let measurement = &output(&measured)["measurement"];
    assert_eq!(measurement["split"], "test", "{measured}");
    assert_eq!(measurement["verdict"], "flat", "{measured}");
    assert_eq!(
        measurement["candidate_cases"], instrument.held_out_cases,
        "{measured}"
    );

    let (status, refused) = adopt_approved(&running, &anchor, &kata_id).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "kata_not_adoptable", "{refused}");
    assert_eq!(
        adoption_state(&running, &anchor, &kata_id).await,
        (json!("measured"), Value::Null)
    );
    running.shutdown().await;
}

/// The noise band a change recorded at open decides what counts as a gain: a movement inside it
/// is not adopted, one beyond it is.
// @verify=T11-RQ09.3
#[tokio::test]
async fn a_gain_inside_the_recorded_noise_band_is_not_adopted() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    // `open_change` records a band of 0.25.
    for (signature, candidate, adopted) in [("rq09-inside", 0.6, false), ("rq09-beyond", 0.9, true)]
    {
        let instrument = support::kata::instrument(
            &pg,
            &anchor.seeded,
            &[candidate, candidate],
            &[0.0, 0.0],
            &[0.4, 0.4],
            &[0.0, 0.0],
        )
        .await;
        let target = format!("process:{signature}");
        let kata_id = open_change(
            &running,
            &anchor,
            instrument.version_id,
            signature,
            &target,
            0.1,
        )
        .await;
        support::kata::to_proposed(
            &running,
            &anchor,
            &kata_id,
            &instrument,
            &format!("{target}:v2"),
        )
        .await;
        let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
        assert_eq!(status, 200, "{measured}");

        let (status, body) = adopt_approved(&running, &anchor, &kata_id).await;
        let (state, adoption) = adoption_state(&running, &anchor, &kata_id).await;
        if adopted {
            assert_eq!(status, 201, "{body}");
            assert_eq!(state, "adopted");
        } else {
            assert_eq!(status, 409, "{body}");
            assert_eq!(body["type"], "kata_within_noise_band", "{body}");
            assert_eq!((state, adoption), (json!("measured"), Value::Null));
        }
    }
    running.shutdown().await;
}

/// An eval of four cases, two of them held out, signed off and split through its own actions, in
/// the kata tenant. Returns the eval and its version.
async fn signed_instrument(
    running: &support::Running,
    anchor: &support::kata::Anchor,
) -> (String, Uuid) {
    let (status, body) = running
        .invoke(
            "evals.create",
            anchor.token,
            json!({
                "name": "rq09 instrument",
                "purpose": "does the candidate raise the held-out pass rate",
                "subject_kind": "completions",
                "entry_action": "completions.create",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let eval_id = output(&body)["id"].as_str().expect("eval id").to_owned();
    let version_id = next_version(running, anchor, &eval_id).await;
    for n in 0..4 {
        add_case(running, anchor, version_id, &format!("question {n}")).await;
    }
    let (status, body) = running
        .invoke(
            "eval_metrics.create",
            anchor.token,
            json!({
                "version_id": version_id,
                "key": "pass",
                "role": "quality",
                "kind": "binary",
                "label": "pass",
                "grader_kind": "programmatic",
                "grader": {"kind": "exact", "field": "label"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    sign_off(running, anchor, &eval_id).await;
    draw_split(running, anchor, &eval_id).await;
    (eval_id, version_id)
}

async fn next_version(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    eval_id: &str,
) -> Uuid {
    let (status, body) = running
        .invoke(
            "eval_versions.create",
            anchor.token,
            json!({"eval_id": eval_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    Uuid::parse_str(output(&body)["id"].as_str().expect("version id")).expect("version uuid")
}

async fn add_case(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    version_id: Uuid,
    input: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "eval_cases.create",
            anchor.token,
            json!({
                "version_id": version_id,
                "input": input,
                "expected": {"label": "yes"},
                "gold_provenance": "human_written",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body)["id"].as_str().expect("case id").to_owned()
}

/// Delete one case as the product asks for it: one person requests the approval and another
/// gives it.
async fn delete_case(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    version_id: Uuid,
    case_id: &str,
) {
    let input = json!({"version_id": version_id, "id": case_id});
    let (status, body) = running
        .invoke(
            "approvals.request",
            anchor.token,
            json!({
                "gate": "eval_cases.delete",
                "kind": "action",
                "action": "eval_cases.delete",
                "input": input,
                "evidence_waiver_reason": "the case itself is the evidence",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approval_id =
        Uuid::parse_str(output(&body)["id"].as_str().expect("approval id")).expect("approval uuid");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            support::kata::KATA_REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke_approved("eval_cases.delete", anchor.token, input, None, approval_id)
        .await;
    assert_eq!(status, 200, "{body}");
}

/// Both eval gates, requested by one person and approved by another.
async fn sign_off(running: &support::Running, anchor: &support::kata::Anchor, eval_id: &str) {
    for gate in ["eval_inputs", "eval_grading"] {
        let (status, body) = running
            .invoke(
                "eval_signoffs.request",
                support::kata::KATA_REVIEWER,
                json!({"eval_id": eval_id, "gate": gate, "ask": "review the instrument"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        let approval_id = output(&body)["id"].clone();
        let (status, body) = running
            .invoke(
                "eval_signoffs.decide",
                anchor.token,
                json!({"approval_id": approval_id, "decision": "approve"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }
}

async fn draw_split(running: &support::Running, anchor: &support::kata::Anchor, eval_id: &str) {
    let (status, body) = running
        .invoke(
            "evals.draw_split",
            anchor.token,
            json!({"eval_id": eval_id, "train_ratio": 0.5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start_run(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    eval_id: &str,
    variant: &str,
) -> (u16, Value) {
    running
        .invoke(
            "eval_runs.start",
            anchor.token,
            json!({"eval_id": eval_id, "variant": variant}),
            None,
            None,
            None,
        )
        .await
}

/// Start a run under `variant` and finish it with `score` on every case, as its jobs would.
async fn finished_run(
    pg: &support::Pg,
    running: &support::Running,
    anchor: &support::kata::Anchor,
    eval_id: &str,
    variant: &str,
    score: f64,
) -> Uuid {
    let (status, body) = start_run(running, anchor, eval_id, variant).await;
    assert_eq!(status, 201, "{variant}: {body}");
    let run = &output(&body)["run"];
    assert_eq!(run["status"], "queued", "{variant} is a new run: {body}");
    let run_id = Uuid::parse_str(run["id"].as_str().expect("run id")).expect("run uuid");
    finish_run(pg, run_id, score, None).await;
    run_id
}

/// The digest of the content a run's version has now, as a worker records it on a result.
async fn run_digest_now(pg: &support::Pg, run_id: Uuid) -> String {
    let (tenant_id, version_id): (Uuid, Uuid) =
        sqlx::query_as("SELECT tenant_id, version_id FROM eval_run WHERE id = $1")
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run's version");
    let mut conn = pg.super_pool.acquire().await.expect("connect");
    conveyor_store::eval::version_digest_tx(
        &mut conn,
        conveyor_domain::TenantId::from_uuid(tenant_id).expect("the tenant id"),
        version_id,
    )
    .await
    .expect("the version's digest")
}

/// Grade the repetitions a run has no result for, all but the case `without`, and complete the
/// run.
async fn finish_run(pg: &support::Pg, run_id: Uuid, score: f64, without: Option<Uuid>) {
    let digest = run_digest_now(pg, run_id).await;
    sqlx::query(
        "INSERT INTO eval_case_result
             (tenant_id, eval_run_id, case_id, rep, status, grade, model, instrument_digest)
         SELECT r.tenant_id, r.id, c.id, slot.rep, 'ok', jsonb_build_object('pass', $2::float8),
                'fixture', $4
           FROM eval_run r JOIN eval_case c ON c.version_id = r.version_id
          CROSS JOIN LATERAL generate_series(0, r.reps - 1) AS slot(rep)
          WHERE r.id = $1 AND c.id IS DISTINCT FROM $3
            AND NOT EXISTS (SELECT 1 FROM eval_case_result d
                             WHERE d.eval_run_id = r.id AND d.case_id = c.id
                               AND d.rep = slot.rep)",
    )
    .bind(run_id)
    .bind(score)
    .bind(without)
    .bind(&digest)
    .execute(&pg.super_pool)
    .await
    .expect("grade the run");
    sqlx::query("UPDATE eval_run SET status = 'complete' WHERE id = $1")
        .bind(run_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the run");
}

/// The gates an `eval_not_ready` refusal names, as its sentence lists them.
fn missing_gates(body: &Value) -> Vec<String> {
    assert_eq!(body["type"], "eval_not_ready", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    let (_, gates) = detail
        .rsplit_once(": ")
        .expect("the refusal lists its gates");
    gates.split(", ").map(str::to_owned).collect()
}

/// The cases of a version as `(id, input, split)`, in order.
async fn cases_in(pg: &support::Pg, version_id: Uuid) -> Vec<(Uuid, String, String)> {
    sqlx::query_as("SELECT id, input, split FROM eval_case WHERE version_id = $1 ORDER BY ordinal")
        .bind(version_id)
        .fetch_all(&pg.super_pool)
        .await
        .expect("the version's cases")
}

/// Open a kata on a version, pin its experiment and walk it to its proposed change.
async fn proposed_change(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    version_id: Uuid,
    signature: &str,
    baseline: Uuid,
    candidate_variant: &str,
) -> String {
    let target = format!("process:{signature}");
    let kata_id = open_change(running, anchor, version_id, signature, &target, 0.1).await;
    let hypothesis = json!({
        "kata_id": kata_id,
        "prediction": "the candidate raises the held-out mean",
        "baseline_run_id": baseline,
        "candidate_variant": candidate_variant,
    });
    let candidate = format!("{target}:v2");
    support::kata::record_gets(running, anchor, &kata_id, hypothesis, &candidate).await;
    kata_id
}

/// Close a kata and measure its change in a new one, on a new version of its eval.
async fn measured_on_a_new_version(
    pg: &support::Pg,
    running: &support::Running,
    anchor: &support::kata::Anchor,
    eval_id: &str,
    kata_id: &str,
    signature: &str,
) {
    let version_id = next_version(running, anchor, eval_id).await;
    sign_off(running, anchor, eval_id).await;
    draw_split(running, anchor, eval_id).await;
    let next = (version_id, signature);
    measured_in_a_new_kata(pg, running, anchor, eval_id, kata_id, next).await;
}

/// Close a kata and measure its change in a new one, with a new baseline and candidate on the
/// eval's current version.
async fn measured_in_a_new_kata(
    pg: &support::Pg,
    running: &support::Running,
    anchor: &support::kata::Anchor,
    eval_id: &str,
    kata_id: &str,
    (version_id, signature): (Uuid, &str),
) {
    let (status, closed) = running
        .invoke(
            "kata.close",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "outcome": "inconclusive",
                "reason": "its pinned runs cannot be measured",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    let baseline = finished_run(pg, running, anchor, eval_id, "v5", 0.4).await;
    let reopened = proposed_change(running, anchor, version_id, signature, baseline, "v6").await;
    let candidate = finished_run(pg, running, anchor, eval_id, "v6", 0.9).await;
    let (status, measured) = measure_runs(running, anchor, &reopened, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(
        output(&measured)["measurement"]["verdict"],
        "improved",
        "{measured}"
    );
}

async fn measure_runs(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
    candidate: Uuid,
    baseline: Uuid,
) -> (u16, Value) {
    running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "candidate_run_id": candidate,
                "baseline_run_id": baseline,
            }),
            None,
            None,
            None,
        )
        .await
}

/// The refusal names every way on that the two tests below walk.
fn names_the_way_out(body: &Value) {
    assert_eq!(body["type"], "instrument_changed", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    for way in [
        "Restore the edited content or delete the added case",
        "close this kata and open another",
        "approve both sign-offs again",
        "a variant label no run has used",
        "a used label resumes its old run",
        "open it on a new eval version",
    ] {
        assert!(detail.contains(way), "the refusal names {way:?}: {body}");
    }
}

/// After an edited case the old labels lead back to the old runs, and a kata measures only the
/// runs it pinned. The refusal names the two ways out, and they work: the old content back, or a
/// new kata with new sign-offs and a new baseline on the edited version.
// @verify=T11-RQ09.4
#[tokio::test]
async fn an_edited_instrument_is_measured_by_a_new_kata_with_a_new_baseline() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let measured_digest = digest_now(&pg, &anchor, version_id).await;
    let restored = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-restored",
        baseline,
        "v1",
    )
    .await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let kata_id =
        proposed_change(&running, &anchor, version_id, "rq09-labels", baseline, "v2").await;
    let second = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.9).await;

    let (case_id, question, _) = cases_in(&pg, version_id)
        .await
        .into_iter()
        .find(|(_, _, split)| split == "test")
        .expect("a held-out case");
    let answer = json!({"label": "yes"});
    let harder = "a harder question";
    edit_case_and_answer(&running, anchor.token, case_id, harder, answer.clone()).await;
    let (status, refused) = measure_runs(&running, &anchor, &restored, candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);

    // The first way: the content is put back, and the old runs count again.
    edit_case_and_answer(&running, anchor.token, case_id, &question, answer.clone()).await;
    let (status, measured) = measure_runs(&running, &anchor, &restored, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");

    // The second way. The edit voids both sign-offs, and a used label answers with its old run.
    edit_case_and_answer(&running, anchor.token, case_id, harder, answer).await;
    let (status, refused) = measure_runs(&running, &anchor, &kata_id, second, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);
    let (status, unsigned) = start_run(&running, &anchor, &eval_id, "v3").await;
    assert_eq!(status, 409, "{unsigned}");
    assert_eq!(missing_gates(&unsigned), ["eval_inputs", "eval_grading"]);
    sign_off(&running, &anchor, &eval_id).await;
    let (status, resumed) = start_run(&running, &anchor, &eval_id, "baseline").await;
    assert_eq!(status, 201, "{resumed}");
    let run = &output(&resumed)["run"];
    assert_eq!(run["id"], baseline.to_string(), "{resumed}");
    assert_eq!(run["instrument_digest"], measured_digest, "{resumed}");

    let next = (version_id, "rq09-labels");
    measured_in_a_new_kata(&pg, &running, &anchor, &eval_id, &kata_id, next).await;
    running.shutdown().await;
}

/// A case added to or deleted from a split version stops every new run on it. Deleting the added
/// case makes the old runs count again; after a deletion the change is measured by a new kata on
/// a new version.
// @verify=T11-RQ09.5
#[tokio::test]
async fn an_added_or_deleted_case_is_undone_or_needs_a_new_version() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let with_added =
        proposed_change(&running, &anchor, version_id, "rq09-added", baseline, "v1").await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let with_deleted = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-deleted",
        baseline,
        "v2",
    )
    .await;
    let second = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.9).await;

    let added = add_case(&running, &anchor, version_id, "one more question").await;
    let (status, refused) = measure_runs(&running, &anchor, &with_added, candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);
    sign_off(&running, &anchor, &eval_id).await;
    let (status, unsplit) = start_run(&running, &anchor, &eval_id, "v3").await;
    assert_eq!(status, 409, "no new run on this version: {unsplit}");
    assert_eq!(missing_gates(&unsplit), ["split_incomplete"]);
    delete_case(&running, &anchor, version_id, &added).await;
    let (status, measured) =
        measure_runs(&running, &anchor, &with_added, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");

    let (held_out, _, _) = cases_in(&pg, version_id)
        .await
        .into_iter()
        .find(|(_, _, split)| split == "test")
        .expect("a held-out case");
    delete_case(&running, &anchor, version_id, &held_out.to_string()).await;
    let (status, refused) = measure_runs(&running, &anchor, &with_deleted, second, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);
    sign_off(&running, &anchor, &eval_id).await;
    let (status, stale) = start_run(&running, &anchor, &eval_id, "v3").await;
    assert_eq!(status, 409, "no new run on this version: {stale}");
    assert_eq!(missing_gates(&stale), ["split_stale"]);
    measured_on_a_new_version(
        &pg,
        &running,
        &anchor,
        &eval_id,
        &with_deleted,
        "rq09-deleted",
    )
    .await;
    running.shutdown().await;
}

/// Deleting the cases from a held-out one to the last and creating them again gives the version
/// its old digest back, but not the scores of the deleted cases. The locked split refuses it.
// @verify=T11-RQ09.11
#[tokio::test]
async fn a_held_out_case_created_again_does_not_shrink_the_measurement() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let measured_digest = digest_now(&pg, &anchor, version_id).await;
    let kata_id =
        proposed_change(&running, &anchor, version_id, "rq09-again", baseline, "v1").await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;

    let cases = cases_in(&pg, version_id).await;
    let last_held_out = cases
        .iter()
        .rposition(|(_, _, split)| split == "test")
        .expect("a held-out case");
    for (case_id, _, _) in &cases[last_held_out..] {
        delete_case(&running, &anchor, version_id, &case_id.to_string()).await;
    }
    for (_, question, _) in &cases[last_held_out..] {
        add_case(&running, &anchor, version_id, question).await;
    }
    assert_eq!(digest_now(&pg, &anchor, version_id).await, measured_digest);

    let (status, refused) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "instrument_split_changed", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("Close this kata and open another on a new eval version"),
        "{refused}"
    );
    measured_on_a_new_version(&pg, &running, &anchor, &eval_id, &kata_id, "rq09-again").await;
    running.shutdown().await;
}

/// A run started on part of the cases is complete without a score for every held-out case. It is
/// not measured until its label was started again for the rest.
// @verify=T11-RQ09.12
#[tokio::test]
async fn a_run_without_every_held_out_score_is_not_measured() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let kata_id = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-partial",
        baseline,
        "v1",
    )
    .await;
    let cases = cases_in(&pg, version_id).await;
    let (left_out, _, _) = cases
        .iter()
        .find(|(_, _, split)| split == "test")
        .expect("a held-out case");
    let covered: Vec<Uuid> = cases
        .iter()
        .map(|(id, _, _)| *id)
        .filter(|id| id != left_out)
        .collect();
    let (status, started) = running
        .invoke(
            "eval_runs.start",
            anchor.token,
            json!({"eval_id": eval_id, "variant": "v1", "case_ids": covered}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    let run = &output(&started)["run"];
    let candidate = Uuid::parse_str(run["id"].as_str().expect("run id")).expect("run uuid");
    finish_run(&pg, candidate, 0.9, Some(*left_out)).await;
    // The same run as the baseline of another change, pinned while it was still running.
    set_run_status(&pg, candidate, "running").await;
    let onward = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-onward",
        candidate,
        "v2",
    )
    .await;
    set_run_status(&pg, candidate, "complete").await;
    let next = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.9).await;

    for (kata, a, b) in [(&kata_id, candidate, baseline), (&onward, next, candidate)] {
        let (status, refused) = measure_runs(&running, &anchor, kata, a, b).await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "held_out_score_missing", "{refused}");
        let detail = refused["detail"].as_str().unwrap_or_default();
        for part in [
            candidate.to_string().as_str(),
            "1 of its 2 planned held-out results",
            "without `case_ids`",
            "close this kata and open another",
        ] {
            assert!(
                detail.contains(part),
                "the refusal names {part:?}: {refused}"
            );
        }
    }

    let (status, resumed) = start_run(&running, &anchor, &eval_id, "v1").await;
    assert_eq!(status, 201, "{resumed}");
    assert_eq!(output(&resumed)["run"]["id"], candidate.to_string());
    assert_eq!(output(&resumed)["skipped_slots"], 3, "{resumed}");
    finish_run(&pg, candidate, 0.9, None).await;
    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(output(&measured)["measurement"]["candidate_cases"], 2);
    running.shutdown().await;
}

/// Every planned repetition of a held-out case needs its score, also when the label was started
/// again with fewer repetitions.
// @verify=T11-RQ09.21
#[tokio::test]
async fn a_run_without_every_planned_repetition_is_not_measured() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let kata_id = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-repetition",
        baseline,
        "v1",
    )
    .await;
    let candidate = start_twice_repeated(&running, &anchor, &eval_id).await;
    finish_run(&pg, candidate, 0.9, None).await;
    let held_out = held_out_case(&pg, version_id).await;
    sqlx::query("DELETE FROM eval_case_result WHERE eval_run_id = $1 AND case_id = $2 AND rep = 1")
        .bind(candidate)
        .bind(held_out)
        .execute(&pg.super_pool)
        .await
        .expect("the second repetition never landed");
    let refused_for_the_repetition = |status: u16, refused: &Value| {
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "held_out_score_missing", "{refused}");
        let detail = refused["detail"].as_str().unwrap_or_default();
        for part in ["1 of its 4 planned held-out results", "`reps` 2"] {
            assert!(
                detail.contains(part),
                "the refusal names {part:?}: {refused}"
            );
        }
        assert!(!detail.contains("eval_results.label"), "{refused}");
    };

    let (status, refused) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    refused_for_the_repetition(status, &refused);

    // Without `reps` the label is started again with one repetition, and nothing is left to run.
    let (status, narrowed) = start_run(&running, &anchor, &eval_id, "v1").await;
    assert_eq!(status, 201, "{narrowed}");
    finish_run(&pg, candidate, 0.9, None).await;
    let (status, refused) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    refused_for_the_repetition(status, &refused);

    assert_eq!(
        start_twice_repeated(&running, &anchor, &eval_id).await,
        candidate
    );
    finish_run(&pg, candidate, 0.9, None).await;
    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    running.shutdown().await;
}

/// A held-out result that has its score and waits for a person's label is not measured. The
/// refusal names the action that labels it, and the labelled run is measured.
// @verify=T11-RQ09.22
#[tokio::test]
async fn a_result_that_waits_for_its_label_is_named_with_the_way_out() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let kata_id =
        proposed_change(&running, &anchor, version_id, "rq09-label", baseline, "v1").await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let held_out = held_out_case(&pg, version_id).await;
    let waiting: Uuid = sqlx::query_scalar(
        "UPDATE eval_case_result SET status = 'pending_label'
          WHERE eval_run_id = $1 AND case_id = $2 RETURNING id",
    )
    .bind(candidate)
    .bind(held_out)
    .fetch_one(&pg.super_pool)
    .await
    .expect("park the result for a person");

    let (status, refused) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "held_out_score_missing", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("1 of its 2 planned held-out results"),
        "{refused}"
    );
    assert!(
        detail.contains("Label them with `eval_results.label`"),
        "{refused}"
    );
    assert!(
        !detail.contains("Start its label again"),
        "nothing is left to run: {refused}"
    );

    let (status, labelled) = running
        .invoke(
            "eval_results.label",
            anchor.token,
            json!({"result_id": waiting, "human_score": 1.0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{labelled}");
    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    running.shutdown().await;
}

/// Start the label `v1` on every case with two repetitions.
async fn start_twice_repeated(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    eval_id: &str,
) -> Uuid {
    let (status, started) = running
        .invoke(
            "eval_runs.start",
            anchor.token,
            json!({"eval_id": eval_id, "variant": "v1", "reps": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    let run = &output(&started)["run"];
    Uuid::parse_str(run["id"].as_str().expect("run id")).expect("run uuid")
}

async fn held_out_case(pg: &support::Pg, version_id: Uuid) -> Uuid {
    cases_in(pg, version_id)
        .await
        .into_iter()
        .find(|(_, _, split)| split == "test")
        .expect("a held-out case")
        .0
}

/// Starting a used label again reopens its finished run. Nothing polled that run while it was
/// finished, and the reaper must not take its old heartbeat for an abandoned run.
// @verify=T11-RQ09.13
#[tokio::test]
async fn a_finished_run_that_is_resumed_has_a_fresh_heartbeat() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, _) = signed_instrument(&running, &anchor).await;
    let finished = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    sqlx::query(
        "UPDATE eval_run SET last_polled_at = now() - interval '1 hour',
                             created_at = now() - interval '1 hour' WHERE id = $1",
    )
    .bind(finished)
    .execute(&pg.super_pool)
    .await
    .expect("finish the run an hour ago");

    let (status, resumed) = start_run(&running, &anchor, &eval_id, "v1").await;
    assert_eq!(status, 201, "{resumed}");
    assert_eq!(output(&resumed)["run"]["id"], finished.to_string());
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope");
    let cutoff = chrono::Utc::now() - chrono::Duration::minutes(5);
    let stale = conveyor_store::eval::stale_runs_tx(&mut tx, anchor.seeded.tenant, cutoff)
        .await
        .expect("the reaper's selection");
    assert!(stale.is_empty(), "the resumed run is not abandoned");
    running.shutdown().await;
}

/// For a metric where lower is better, a fall beyond the band is the gain that is adopted, and a
/// smaller fall is noise.
// @verify=T11-RQ09.7
#[tokio::test]
async fn the_noise_band_follows_the_metrics_direction() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    // `open_change` records a band of 0.25.
    for (signature, candidate, expected) in [
        ("rq09-lower-inside", 0.5, 409),
        ("rq09-lower-beyond", 0.2, 201),
    ] {
        let instrument = support::kata::instrument(
            &pg,
            &anchor.seeded,
            &[candidate, candidate],
            &[0.0, 0.0],
            &[0.7, 0.7],
            &[0.0, 0.0],
        )
        .await;
        sqlx::query("UPDATE eval_metric SET better = 'lower' WHERE version_id = $1")
            .bind(instrument.version_id)
            .execute(&pg.super_pool)
            .await
            .expect("a lower-is-better metric");
        record_instrument(&pg, instrument.baseline_run_id, None).await;
        let target = format!("process:{signature}");
        let kata_id = open_change(
            &running,
            &anchor,
            instrument.version_id,
            signature,
            &target,
            0.1,
        )
        .await;
        support::kata::to_proposed(
            &running,
            &anchor,
            &kata_id,
            &instrument,
            &format!("{target}:v2"),
        )
        .await;
        let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
        assert_eq!(status, 200, "{measured}");
        assert_eq!(
            output(&measured)["measurement"]["verdict"],
            "improved",
            "{measured}"
        );
        let (status, body) = adopt_approved(&running, &anchor, &kata_id).await;
        assert_eq!(status, expected, "{signature}: {body}");
        if expected == 409 {
            assert_eq!(body["type"], "kata_within_noise_band", "{body}");
        }
    }
    running.shutdown().await;
}

/// A band in the prediction payload meets the rule of the typed field: a finite number of at
/// least zero. A null band is a missing one (T11-RQ09.41).
// @verify=T11-RQ09.8
#[tokio::test]
async fn an_unusable_noise_band_in_the_prediction_is_refused_at_open() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    let running = support::Running::start(&pg).await;
    for (index, (band, usable)) in [
        (json!("0.1"), false),
        (json!(-0.1), false),
        (json!(true), false),
        (json!([0.1]), false),
        (json!(0), true),
        (json!(0.1), true),
    ]
    .into_iter()
    .enumerate()
    {
        let (status, body) = running
            .invoke(
                "kata.open",
                anchor.token,
                json!({
                    "job_binding_id": anchor.binding_id,
                    "signature": format!("rq09-band-{index}"),
                    "title": "A change with a band in its prediction",
                    "target_surface": "procedure",
                    "target_ref": "process:band",
                    "target_tenant_id": anchor.target_tenant_id,
                    "instrument_version_id": instrument.version_id,
                    "threshold": 0.1,
                    "prediction": {"noise_band": band},
                }),
                None,
                None,
                None,
            )
            .await;
        if usable {
            assert_eq!(status, 201, "{band}: {body}");
        } else {
            assert_eq!(status, 422, "{band}: {body}");
            assert_eq!(
                body["errors"][0]["field"], "prediction.noise_band",
                "{band}: {body}"
            );
        }
    }
    running.shutdown().await;
}

/// A kata opened before that check can hold a band no movement can be judged by. It is not
/// adopted, and the refusal says so instead of comparing with it.
// @verify=T11-RQ09.9
#[tokio::test]
async fn an_open_kata_with_an_unusable_noise_band_is_not_adopted() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    for (signature, band) in [("rq09-text", json!("0.1")), ("rq09-negative", json!(-0.1))] {
        let instrument =
            support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
        let target = format!("process:{signature}");
        let kata_id = open_change(
            &running,
            &anchor,
            instrument.version_id,
            signature,
            &target,
            0.1,
        )
        .await;
        sqlx::query("UPDATE kata SET prediction_payload = $2 WHERE id = $1")
            .bind(Uuid::parse_str(&kata_id).expect("kata uuid"))
            .bind(json!({"noise_band": band}))
            .execute(&pg.super_pool)
            .await
            .expect("the band as an earlier release stored it");
        support::kata::to_proposed(
            &running,
            &anchor,
            &kata_id,
            &instrument,
            &format!("{target}:v2"),
        )
        .await;
        let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
        assert_eq!(status, 200, "{measured}");
        let (status, refused) = adopt_approved(&running, &anchor, &kata_id).await;
        assert_eq!(status, 409, "{band}: {refused}");
        assert_eq!(refused["type"], "noise_band_unusable", "{band}: {refused}");
        assert_eq!(
            adoption_state(&running, &anchor, &kata_id).await,
            (json!("measured"), Value::Null)
        );
    }
    running.shutdown().await;
}

/// A kata opened before the band was mandatory has none. Its measured gain is not adopted, and the
/// way out that the refusal names works: close it and open another with a band.
// @verify=T11-RQ09.42
#[tokio::test]
async fn an_open_kata_without_a_noise_band_is_not_adopted() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    for (index, earlier) in [None, Some(json!({"statement": "the score rises"}))]
        .into_iter()
        .enumerate()
    {
        let instrument =
            support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
        let signature = format!("rq09-no-band-{index}");
        let target = format!("process:{signature}");
        let open = || {
            open_change(
                &running,
                &anchor,
                instrument.version_id,
                &signature,
                &target,
                0.1,
            )
        };
        let kata_id = open().await;
        sqlx::query("UPDATE kata SET prediction_payload = $2 WHERE id = $1")
            .bind(Uuid::parse_str(&kata_id).expect("kata uuid"))
            .bind(earlier)
            .execute(&pg.super_pool)
            .await
            .expect("the kata as an earlier release stored it");
        support::kata::to_proposed(
            &running,
            &anchor,
            &kata_id,
            &instrument,
            &format!("{target}:v2"),
        )
        .await;
        let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
        assert_eq!(status, 200, "{measured}");

        let (status, refused) = adopt_approved(&running, &anchor, &kata_id).await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "noise_band_missing", "{refused}");
        assert!(
            refused["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("close this kata and open another")),
            "{refused}"
        );
        assert_eq!(
            adoption_state(&running, &anchor, &kata_id).await,
            (json!("measured"), Value::Null)
        );

        let (status, closed) = running
            .invoke(
                "kata.close",
                anchor.token,
                json!({"kata_id": kata_id, "outcome": "inconclusive", "reason": "no noise band"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{closed}");
        assert_ne!(open().await, kata_id);
    }
    running.shutdown().await;
}

/// Open a kata on a version and record everything up to its hypothesis.
async fn analysed_change(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    version_id: Uuid,
    signature: &str,
) -> String {
    let target = format!("process:{signature}");
    let kata_id = open_change(running, anchor, version_id, signature, &target, 0.1).await;
    for (action, input) in [
        (
            "kata.observe",
            json!({"kata_id": kata_id, "observation": "the pass rate fell"}),
        ),
        (
            "kata.analyse",
            json!({"kata_id": kata_id, "problem_statement": "the rule is unclear"}),
        ),
    ] {
        let (status, body) = running
            .invoke(action, anchor.token, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
    kata_id
}

async fn hypothesise(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    input: Value,
) -> (u16, Value) {
    running
        .invoke("kata.hypothesise", anchor.token, input, None, None, None)
        .await
}

/// A kata is measured by the baseline run, the candidate label and the metric its hypothesis
/// pinned. Another finished run or another metric is refused, whatever it scored.
// @verify=T11-RQ09.25
#[tokio::test]
async fn a_kata_is_measured_only_by_the_experiment_its_hypothesis_pinned() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let kata_id = proposed_change(&running, &anchor, version_id, "rq09-pin", baseline, "v1").await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.5).await;
    let better = finished_run(&pg, &running, &anchor, &eval_id, "v2", 1.0).await;
    let worse = finished_run(&pg, &running, &anchor, &eval_id, "v3", 0.0).await;

    let pinned_metric = "pass";
    for (candidate, baseline, metric) in [
        (better, baseline, pinned_metric),
        (candidate, worse, pinned_metric),
        (candidate, baseline, "tone"),
    ] {
        let (status, refused) = running
            .invoke(
                "kata.measure",
                anchor.token,
                json!({
                    "kata_id": kata_id,
                    "candidate_run_id": candidate,
                    "baseline_run_id": baseline,
                    "metric_key": metric,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "experiment_mismatch", "{refused}");
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains("close this kata and open another"),
            "{refused}"
        );
    }

    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    let measurement = &output(&measured)["measurement"];
    assert_eq!(measurement["metric_key"], pinned_metric, "{measured}");
    assert_eq!(measurement["candidate_score"], 0.5, "{measured}");
    running.shutdown().await;
}

/// A hypothesis on an eval version names a usable baseline run and a candidate label that no run
/// has, under any spelling. Without one of them it is not recorded.
// @verify=T11-RQ09.26
#[tokio::test]
async fn a_hypothesis_needs_a_baseline_run_and_an_unused_candidate_label() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let voided = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.4).await;
    set_run_status(&pg, voided, "void").await;
    let elsewhere =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    let kata_id = analysed_change(&running, &anchor, version_id, "rq09-needs").await;

    for (baseline, label, status, reason) in [
        (json!(null), json!("v3"), 422, "baseline_run_id"),
        (json!(baseline), json!(null), 422, "candidate_variant"),
        (json!(baseline), json!("baseline"), 422, "candidate_variant"),
        (json!(baseline), json!("v1"), 409, "candidate_label_used"),
        (json!(baseline), json!("v01"), 409, "candidate_label_used"),
        (json!(voided), json!("v3"), 409, "run_not_complete"),
        (
            json!(elsewhere.baseline_run_id),
            json!("v3"),
            409,
            "instrument_mismatch",
        ),
    ] {
        let input = json!({
            "kata_id": kata_id,
            "prediction": "the candidate raises the held-out mean",
            "baseline_run_id": baseline,
            "candidate_variant": label,
        });
        let (refused, body) = hypothesise(&running, &anchor, input.clone()).await;
        assert_eq!(refused, status, "{input}: {body}");
        let named = if status == 422 {
            &body["errors"][0]["field"]
        } else {
            &body["type"]
        };
        assert_eq!(named, reason, "{input}: {body}");
    }

    let (status, body) = hypothesise(
        &running,
        &anchor,
        json!({
            "kata_id": kata_id,
            "prediction": "the candidate raises the held-out mean",
            "baseline_run_id": baseline,
            "candidate_variant": "v3",
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let gets = output(&body)["gets"].as_array().expect("the Gets").clone();
    let hypothesis = gets
        .iter()
        .find(|get| get["get"] == "hypothesis")
        .expect("the hypothesis Get");
    assert_eq!(
        hypothesis["content"]["experiment"],
        json!({
            "baseline_run_id": baseline,
            "candidate_variant": "v3",
            "metric_key": "pass",
        }),
        "the record shows what was pinned: {body}"
    );
    running.shutdown().await;
}

/// A metric only a person scores never gets a number from a run, so a hypothesis on it is refused
/// at once instead of at the measurement.
// @verify=T11-RQ09.27
#[tokio::test]
async fn a_hypothesis_on_a_metric_no_grader_scores_is_refused() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    sqlx::query(
        "INSERT INTO eval_metric
             (tenant_id, version_id, key, role, kind, better, label, grader_kind, ordinal)
         VALUES ($1, $2, 'tone', 'quality', 'binary', 'higher', 'tone', 'human', 1)",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(instrument.version_id)
    .execute(&pg.super_pool)
    .await
    .expect("a metric a person scores");
    record_instrument(&pg, instrument.baseline_run_id, None).await;
    let running = support::Running::start(&pg).await;
    let kata_id = analysed_change(&running, &anchor, instrument.version_id, "rq09-human").await;

    let mut input = instrument.hypothesis(&kata_id, "the tone improves");
    input["metric_key"] = json!("tone");
    let (status, refused) = hypothesise(&running, &anchor, input).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "metric_key", "{refused}");
    assert!(
        refused
            .to_string()
            .contains("no grader scores `tone`: a run leaves it to a person"),
        "{refused}"
    );

    let input = instrument.hypothesis(&kata_id, "the pass rate rises");
    let (status, body) = hypothesise(&running, &anchor, input).await;
    assert_eq!(status, 200, "{body}");
    running.shutdown().await;
}

/// A run that is being added while the hypothesis is recorded counts as a run that has the label.
// @verify=T11-RQ09.28
#[tokio::test]
async fn a_hypothesis_waits_for_a_run_that_is_being_added() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    let running = support::Running::start(&pg).await;
    let kata_id = analysed_change(&running, &anchor, instrument.version_id, "rq09-race").await;

    let mut adding = pg.super_pool.begin().await.expect("begin");
    sqlx::query(
        "INSERT INTO eval_run
             (tenant_id, eval_id, version_id, variant, reps, case_count, status)
         VALUES ($1, $2, $3, 'v1', 1, 2, 'queued')",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(instrument.eval_id)
    .bind(instrument.version_id)
    .execute(&mut *adding)
    .await
    .expect("a run that is being added");
    let commit_once_waited_for = async {
        for _ in 0..200 {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                                 WHERE datname = current_database() AND wait_event_type = 'Lock')",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("the waiting sessions");
            if waiting {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        adding.commit().await.expect("the run is added");
    };
    let input = instrument.hypothesis(&kata_id, "the candidate raises the held-out mean");
    let ((status, refused), ()) = tokio::join!(
        hypothesise(&running, &anchor, input),
        commit_once_waited_for
    );
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "candidate_label_used", "{refused}");
    running.shutdown().await;
}

/// A kata whose hypothesis was recorded by an earlier release pinned no experiment. It is not
/// measured, and the refusal says what to do.
// @verify=T11-RQ09.29
#[tokio::test]
async fn a_hypothesis_without_a_pinned_experiment_is_not_measured() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    let running = support::Running::start(&pg).await;
    let version_id = instrument.version_id;
    let target = "process:unpinned";
    let kata_id = open_change(&running, &anchor, version_id, "rq09-unpinned", target, 0.1).await;
    support::kata::to_proposed(
        &running,
        &anchor,
        &kata_id,
        &instrument,
        "process:unpinned:v2",
    )
    .await;
    sqlx::query(
        "UPDATE kata_get SET content = content - 'experiment'
          WHERE kata_id = $1 AND get_key = 'hypothesis'",
    )
    .bind(Uuid::parse_str(&kata_id).expect("kata uuid"))
    .execute(&pg.super_pool)
    .await
    .expect("the hypothesis as an earlier release stored it");

    let (status, refused) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "experiment_not_pinned", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("Close this kata and open another"),
        "{refused}"
    );
    running.shutdown().await;
}

/// A pinned run that was voided never completes, and no other run takes its place: the change is
/// measured by a new kata.
// @verify=T11-RQ09.30
#[tokio::test]
async fn a_kata_whose_pinned_run_was_voided_is_closed_and_opened_again() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let signature = "rq09-voided";
    let kata_id = proposed_change(&running, &anchor, version_id, signature, baseline, "v1").await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    set_run_status(&pg, candidate, "void").await;

    let (status, refused) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "run_not_complete", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("close this kata and open another"),
        "{refused}"
    );
    let next = (version_id, signature);
    measured_in_a_new_kata(&pg, &running, &anchor, &eval_id, &kata_id, next).await;
    running.shutdown().await;
}

async fn set_run_status(pg: &support::Pg, run_id: Uuid, status: &str) {
    sqlx::query("UPDATE eval_run SET status = $2 WHERE id = $1")
        .bind(run_id)
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("set the run's status");
}

fn experiment(kata_id: &str, baseline: Uuid, candidate_variant: &str) -> Value {
    json!({
        "kata_id": kata_id,
        "prediction": "the candidate raises the held-out mean",
        "baseline_run_id": baseline,
        "candidate_variant": candidate_variant,
    })
}

async fn close_unmeasured(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
    reason: &str,
) {
    let input = json!({"kata_id": kata_id, "outcome": "inconclusive", "reason": reason});
    let (status, closed) = running
        .invoke("kata.close", anchor.token, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{closed}");
}

/// Two katas on one eval cannot pin the same candidate label. Closing the first without a
/// measurement gives the label back, until a run has taken it.
// @verify=T11-RQ09.32
#[tokio::test]
async fn a_candidate_label_belongs_to_one_open_kata() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let first = proposed_change(&running, &anchor, version_id, "rq09-first", baseline, "v1").await;
    let second = analysed_change(&running, &anchor, version_id, "rq09-second").await;

    let (status, refused) =
        hypothesise(&running, &anchor, experiment(&second, baseline, "v1")).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "candidate_label_pinned", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    let holder = Uuid::parse_str(&first).expect("kata uuid").to_string();
    assert!(
        detail.contains(&holder) && detail.contains("close that kata first"),
        "{refused}"
    );

    close_unmeasured(&running, &anchor, &first, "another change goes first").await;
    let (status, body) = hypothesise(&running, &anchor, experiment(&second, baseline, "v1")).await;
    assert_eq!(status, 200, "a closed kata gives its label back: {body}");

    finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    close_unmeasured(&running, &anchor, &second, "the change was withdrawn").await;
    let third = analysed_change(&running, &anchor, version_id, "rq09-third").await;
    let (status, refused) =
        hypothesise(&running, &anchor, experiment(&third, baseline, "v1")).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "candidate_label_used", "{refused}");
    running.shutdown().await;
}

/// Two hypotheses that arrive at the same moment do not both get the label.
// @verify=T11-RQ09.33
#[tokio::test]
async fn two_hypotheses_at_the_same_moment_do_not_share_a_label() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    let running = support::Running::start(&pg).await;
    let one = analysed_change(&running, &anchor, instrument.version_id, "rq09-one").await;
    let two = analysed_change(&running, &anchor, instrument.version_id, "rq09-two").await;

    let mut holding = pg.super_pool.begin().await.expect("begin");
    sqlx::query("SELECT 1 FROM eval WHERE id = $1 FOR UPDATE")
        .bind(instrument.eval_id)
        .execute(&mut *holding)
        .await
        .expect("hold the eval");
    let release_once_both_wait = async {
        let mut waiting = 0;
        for _ in 0..200 {
            waiting = sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM pg_stat_activity
                  WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("the waiting sessions");
            if waiting >= 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        holding.commit().await.expect("release the eval");
        waiting
    };
    let ((status_one, body_one), (status_two, body_two), waiting) = tokio::join!(
        hypothesise(&running, &anchor, instrument.hypothesis(&one, "it rises")),
        hypothesise(&running, &anchor, instrument.hypothesis(&two, "it rises")),
        release_once_both_wait,
    );
    assert_eq!(waiting, 2, "both hypotheses were under way");
    let mut statuses = [status_one, status_two];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409], "{body_one} {body_two}");
    let refused = if status_one == 409 {
        body_one
    } else {
        body_two
    };
    assert_eq!(refused["type"], "candidate_label_pinned", "{refused}");
    running.shutdown().await;
}

/// A regrade of a trial run from an older version carries the kata's version and digest, but its
/// answers were seen before the hypothesis. It skips the pinned label, and it is not measured when
/// it has that label all the same. A climb round is not measured either.
// @verify=T11-RQ09.34
#[tokio::test]
async fn a_regrade_or_a_climb_round_is_no_candidate() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, _) = signed_instrument(&running, &anchor).await;
    let trial = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let version_id = next_version(&running, &anchor, &eval_id).await;
    sign_off(&running, &anchor, &eval_id).await;
    draw_split(&running, &anchor, &eval_id).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let kata_id = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-regrade",
        baseline,
        "v2",
    )
    .await;

    let (status, regraded) = running
        .invoke(
            "eval_runs.regrade",
            anchor.token,
            json!({"source_run_id": trial}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{regraded}");
    let run = &output(&regraded)["run"];
    assert_eq!(
        run["variant"], "v3",
        "the pinned label is skipped: {regraded}"
    );
    assert_eq!(run["version_id"], version_id.to_string(), "{regraded}");
    assert_eq!(
        run["instrument_digest"],
        digest_now(&pg, &anchor, version_id).await,
        "{regraded}"
    );
    let regrade = Uuid::parse_str(run["id"].as_str().expect("run id")).expect("run uuid");
    finish_run(&pg, regrade, 0.9, None).await;

    let marked = |variant: &'static str, round: i32, summary: Value| {
        sqlx::query("UPDATE eval_run SET variant = $2, round = $3, summary = $4 WHERE id = $1")
            .bind(regrade)
            .bind(variant)
            .bind(round)
            .bind(summary)
            .execute(&pg.super_pool)
    };
    let from_trial = json!({"regraded_from": trial});
    for (round, summary, reason) in [
        (
            0,
            from_trial.clone(),
            "re-graded the stored answers of an earlier run",
        ),
        (2, json!({}), "is round 2 of a climb"),
    ] {
        marked("v2", round, summary)
            .await
            .expect("the run as an earlier release labelled it");
        let (status, refused) = measure_runs(&running, &anchor, &kata_id, regrade, baseline).await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "candidate_not_its_own_run", "{refused}");
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(reason) && detail.contains("Close this kata and open another"),
            "{refused}"
        );
    }

    marked("v3", 0, from_trial).await.expect("its own label");
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.9).await;
    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    let tried = &output(&measured)["measurement"]["earlier_attempts"]["other_candidates"];
    let tried: Vec<(&Value, &Value)> = tried
        .as_array()
        .expect("the other runs")
        .iter()
        .map(|run| (&run["variant"], &run["regraded"]))
        .collect();
    assert_eq!(
        tried,
        [(&json!("v1"), &json!(false)), (&json!("v3"), &json!(true))],
        "{measured}"
    );
    running.shutdown().await;
}

/// A baseline that no measurement would accept is refused at the hypothesis, before the candidate
/// costs anything. A baseline that is still running is accepted.
// @verify=T11-RQ09.35
#[tokio::test]
async fn a_hypothesis_refuses_a_baseline_that_cannot_be_measured() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let (status, started) = start_run(&running, &anchor, &eval_id, "v1").await;
    assert_eq!(status, 201, "{started}");
    let partial = output(&started)["run"]["id"].as_str().expect("run id");
    let partial = Uuid::parse_str(partial).expect("run uuid");
    let held_out = held_out_case(&pg, version_id).await;
    finish_run(&pg, partial, 0.4, Some(held_out)).await;
    let kata_id = analysed_change(&running, &anchor, version_id, "rq09-baseline").await;

    let (status, refused) =
        hypothesise(&running, &anchor, experiment(&kata_id, partial, "v2")).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "held_out_score_missing", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    for part in [
        "kata.hypothesise:",
        "1 of its 2",
        "name another baseline run",
    ] {
        assert!(
            detail.contains(part),
            "the refusal names {part:?}: {refused}"
        );
    }

    let (_, question, _) = cases_in(&pg, version_id)
        .await
        .into_iter()
        .find(|(id, _, _)| *id == held_out)
        .expect("the held-out case");
    let answer = json!({"label": "yes"});
    let harder = "a harder question";
    edit_case_and_answer(&running, anchor.token, held_out, harder, answer.clone()).await;
    let (status, refused) =
        hypothesise(&running, &anchor, experiment(&kata_id, baseline, "v2")).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "instrument_changed", "{refused}");
    edit_case_and_answer(&running, anchor.token, held_out, &question, answer).await;

    set_run_status(&pg, partial, "running").await;
    let (status, body) = hypothesise(&running, &anchor, experiment(&kata_id, partial, "v2")).await;
    assert_eq!(status, 200, "a running baseline is accepted: {body}");
    running.shutdown().await;
}

/// Earlier attempts are not forbidden. The measurement lists them, the person who is asked to
/// approve the adoption reads them in the request, and the decision keeps them.
// @verify=T11-RQ09.36
#[tokio::test]
async fn earlier_attempts_are_shown_to_the_person_who_approves() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let first_baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.5).await;
    let signature = "rq09-tried";
    let given_up = proposed_change(
        &running,
        &anchor,
        version_id,
        signature,
        first_baseline,
        "v1",
    )
    .await;
    let trial = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.5).await;
    close_unmeasured(&running, &anchor, &given_up, "the trial did not rise").await;
    let elsewhere = analysed_change(&running, &anchor, version_id, "rq09-unrelated").await;
    close_unmeasured(&running, &anchor, &elsewhere, "another signature").await;

    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.4).await;
    let kata_id = proposed_change(&running, &anchor, version_id, signature, baseline, "v3").await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v3", 0.9).await;
    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    let given_up = Uuid::parse_str(&given_up).expect("kata uuid");
    let other_run = |run_id: Uuid, variant: &str| {
        json!([{
            "run_id": run_id,
            "version_id": version_id,
            "variant": variant,
            "status": "complete",
            "round": 0,
            "regraded": false,
        }])
    };
    let tried = json!({
        "unmeasured_katas": [{
            "kata_id": given_up,
            "instrument_version_id": version_id,
            "candidate_variant": "v1",
            "reason": "the trial did not rise",
        }],
        "other_baselines": other_run(first_baseline, "baseline"),
        "other_candidates": other_run(trial, "v1"),
    });
    assert_eq!(
        output(&measured)["measurement"]["earlier_attempts"],
        tried,
        "{measured}"
    );

    let (status, adopted) = adopt_approved(&running, &anchor, &kata_id).await;
    assert_eq!(status, 201, "{adopted}");
    let asked: String =
        sqlx::query_scalar("SELECT meta ->> 'description' FROM approval WHERE gate = 'kata.adopt'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("what the approver was asked");
    assert_eq!(
        asked,
        format!(
            "Also tried on this eval before the measurement: katas with this signature closed \
             without a measurement: {given_up}; other finished baseline runs: baseline; runs \
             under other labels: v1."
        )
    );
    let kept: Value = sqlx::query_scalar(
        "SELECT meta -> 'earlier_attempts' FROM decision WHERE kind = 'kata.adoption'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the adoption decision");
    assert_eq!(kept, tried);
    running.shutdown().await;
}

/// A hypothesis out of turn is refused for that reason, whatever else is wrong with it.
// @verify=T11-RQ09.37
#[tokio::test]
async fn a_hypothesis_out_of_turn_is_refused_for_the_order() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.9], &[0.0], &[0.4], &[0.0]).await;
    let running = support::Running::start(&pg).await;
    let version_id = instrument.version_id;
    let target = "process:early";
    let kata_id = open_change(&running, &anchor, version_id, "rq09-early", target, 0.1).await;

    let input = json!({"kata_id": kata_id, "prediction": "it rises"});
    let (status, refused) = hypothesise(&running, &anchor, input).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "get_out_of_order", "{refused}");
    running.shutdown().await;
}

/// A label is used once per eval, so a run on another version would take it from the kata that
/// waits for its candidate.
// @verify=T11-RQ09.38
#[tokio::test]
async fn a_run_on_another_version_does_not_take_a_pinned_label() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    proposed_change(&running, &anchor, version_id, "rq09-burn", baseline, "v1").await;
    next_version(&running, &anchor, &eval_id).await;
    sign_off(&running, &anchor, &eval_id).await;
    draw_split(&running, &anchor, &eval_id).await;

    let (status, refused) = start_run(&running, &anchor, &eval_id, "v1").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "label_pinned", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains(&version_id.to_string()), "{refused}");
    let (status, started) = start_run(&running, &anchor, &eval_id, "v2").await;
    assert_eq!(status, 201, "{started}");
    running.shutdown().await;
}

/// Record on a run's held-out results the content its version has now, or nothing at all.
async fn record_instrument(pg: &support::Pg, run_id: Uuid, erase: Option<&str>) {
    let digest = run_digest_now(pg, run_id).await;
    sqlx::query(
        "UPDATE eval_case_result r
            SET instrument_digest = CASE WHEN c.split IS NOT DISTINCT FROM $3 THEN NULL ELSE $2 END
           FROM eval_case c
          WHERE c.id = r.case_id AND r.eval_run_id = $1",
    )
    .bind(run_id)
    .bind(digest)
    .bind(erase)
    .execute(&pg.super_pool)
    .await
    .expect("record the instrument on the results");
}

/// Change one held-out question of a version, or put the first one back.
async fn set_held_out_question(pg: &support::Pg, version_id: Uuid, input: &str) -> String {
    sqlx::query_scalar(
        "WITH old AS (SELECT id, input FROM eval_case
                       WHERE version_id = $1 AND split = 'test' ORDER BY ordinal LIMIT 1)
         UPDATE eval_case c SET input = $2 FROM old WHERE c.id = old.id RETURNING old.input",
    )
    .bind(version_id)
    .bind(input)
    .fetch_one(&pg.super_pool)
    .await
    .expect("edit a held-out case")
}

/// A case that is edited while a run is going and put back before the measurement leaves the run's
/// own record unchanged. Its results show it: neither a candidate nor a baseline of such a run is
/// used.
// @verify=T11-RQ09.46
#[tokio::test]
async fn a_case_edited_and_restored_during_a_run_measures_nothing() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let kata_id = proposed_change(
        &running,
        &anchor,
        version_id,
        "rq09-restored",
        baseline,
        "v1",
    )
    .await;

    let mut edited_runs = Vec::new();
    for label in ["v1", "v2"] {
        let (status, body) = start_run(&running, &anchor, &eval_id, label).await;
        assert_eq!(status, 201, "{body}");
        let run = &output(&body)["run"];
        let run_id = Uuid::parse_str(run["id"].as_str().expect("run id")).expect("run uuid");
        let original = set_held_out_question(&pg, version_id, "an easier question").await;
        finish_run(&pg, run_id, 0.9, None).await;
        set_held_out_question(&pg, version_id, &original).await;
        assert_eq!(
            run["instrument_digest"],
            json!(digest_now(&pg, &anchor, version_id).await),
            "the run's own record shows nothing"
        );
        edited_runs.push(run_id);
    }

    let (status, refused) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "candidate_run_id": edited_runs[0],
                "baseline_run_id": baseline,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "result_instrument_changed", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("Close this kata and open another")),
        "{refused}"
    );
    assert_eq!(
        adoption_state(&running, &anchor, &kata_id).await.0,
        "proposed"
    );

    let other = analysed_change(&running, &anchor, version_id, "rq09-restored-baseline").await;
    let hypothesis = |baseline: Uuid| {
        json!({
            "kata_id": other,
            "prediction": "the candidate raises the held-out mean",
            "baseline_run_id": baseline,
            "candidate_variant": "v3",
        })
    };
    let (status, refused) = hypothesise(&running, &anchor, hypothesis(edited_runs[1])).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "result_instrument_changed", "{refused}");
    let (status, body) = hypothesise(&running, &anchor, hypothesis(baseline)).await;
    assert_eq!(status, 200, "{body}");
    running.shutdown().await;
}

/// A server from before the record writes results that do not say what produced them. On a
/// held-out case of either side they are refused, with the way out; on a case the change was tuned
/// on they do not matter.
// @verify=T11-RQ09.47
#[tokio::test]
async fn a_held_out_result_without_its_instrument_measures_nothing() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[0.9, 0.9],
        &[0.0, 0.0],
        &[0.4, 0.4],
        &[0.0, 0.0],
    )
    .await;
    let signature = "rq09-unrecorded";
    let kata_id = analysed_change(&running, &anchor, instrument.version_id, signature).await;
    let hypothesis = instrument.hypothesis(&kata_id, "the candidate raises the held-out mean");

    record_instrument(&pg, instrument.baseline_run_id, Some("test")).await;
    let (status, refused) = hypothesise(&running, &anchor, hypothesis.clone()).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "result_instrument_unrecorded", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("Name another baseline run")),
        "{refused}"
    );
    record_instrument(&pg, instrument.baseline_run_id, Some("train")).await;
    let (status, body) = hypothesise(&running, &anchor, hypothesis).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "kata.propose",
            anchor.token,
            json!({"kata_id": kata_id, "candidate_ref": "process:rq09-unrecorded:v2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    support::kata::run_candidate(&pg.owner, &anchor.seeded, &instrument).await;

    for run_id in [instrument.candidate_run_id, instrument.baseline_run_id] {
        record_instrument(&pg, run_id, Some("test")).await;
        let (status, refused) = measure(&running, &anchor, &kata_id, &instrument).await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "result_instrument_unrecorded", "{refused}");
        assert!(
            refused.to_string().contains(&run_id.to_string()),
            "the refusal names the run: {refused}"
        );
        record_instrument(&pg, run_id, Some("train")).await;
    }
    let (status, measured) = measure(&running, &anchor, &kata_id, &instrument).await;
    assert_eq!(status, 200, "{measured}");
    running.shutdown().await;
}
