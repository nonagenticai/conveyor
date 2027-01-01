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

/// Walk a kata through observe → analyse → hypothesise → propose.
async fn walk_to_proposed(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
    instrument_version: Uuid,
    candidate_ref: &str,
) {
    for (action, input) in [
        (
            "kata.observe",
            json!({"kata_id": kata_id, "observation": "the held-out metric moved"}),
        ),
        (
            "kata.analyse",
            json!({"kata_id": kata_id, "problem_statement": "the candidate regressed or improved"}),
        ),
        (
            "kata.hypothesise",
            json!({
                "kata_id": kata_id,
                "prediction": "the candidate moves the held-out mean",
                "instrument_version_id": instrument_version,
            }),
        ),
        (
            "kata.propose",
            json!({"kata_id": kata_id, "candidate_ref": candidate_ref}),
        ),
    ] {
        let (status, body) = running
            .invoke(action, anchor.token, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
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
    walk_to_proposed(
        &running,
        &anchor,
        &kata_id,
        instrument.version_id,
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
    walk_to_proposed(
        &running,
        &anchor,
        &regated_kata,
        regressive.version_id,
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
            json!({
                "kata_id": kata_id,
                "prediction": prediction,
                "instrument_version_id": instrument.version_id,
            }),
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
    walk_to_proposed(
        &running,
        &anchor,
        &kata_id,
        instrument.version_id,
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
    let (status, body) = running
        .invoke(
            "eval_cases.update",
            token,
            json!({
                "id": case_id,
                "input": input,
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
    // The fixture inserts its runs directly; `eval_runs.start` records this digest.
    sqlx::query("UPDATE eval_run SET instrument_digest = $2 WHERE version_id = $1")
        .bind(instrument.version_id)
        .bind(&frozen)
        .execute(&pg.super_pool)
        .await
        .expect("pin the runs");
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
    walk_to_proposed(
        &running,
        &anchor,
        &kata_id,
        instrument.version_id,
        "process:frozen:v2",
    )
    .await;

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
    walk_to_proposed(
        &running,
        &anchor,
        &kata_id,
        instrument.version_id,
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
        walk_to_proposed(
            &running,
            &anchor,
            &kata_id,
            instrument.version_id,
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
    sqlx::query(
        "INSERT INTO eval_case_result (tenant_id, eval_run_id, case_id, rep, status, grade, model)
         SELECT r.tenant_id, r.id, c.id, 0, 'ok', jsonb_build_object('pass', $2::float8), 'fixture'
           FROM eval_run r JOIN eval_case c ON c.version_id = r.version_id
          WHERE r.id = $1",
    )
    .bind(run_id)
    .bind(score)
    .execute(&pg.super_pool)
    .await
    .expect("grade the run");
    sqlx::query("UPDATE eval_run SET status = 'complete' WHERE id = $1")
        .bind(run_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the run");
    run_id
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

/// The refusal names both ways on: unused variant labels, and a new eval version.
fn names_the_way_out(body: &Value) {
    assert_eq!(body["type"], "instrument_changed", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    for way in ["variant labels no run has used", "a new eval version"] {
        assert!(detail.contains(way), "the refusal names {way:?}: {body}");
    }
}

/// After an edited case the old labels lead back to the old runs, so "run again" alone is no way
/// out. The refusal names the one that works, and it does: new labels on the edited version.
// @verify=T11-RQ09.4
#[tokio::test]
async fn an_edited_instrument_is_measured_by_runs_under_new_labels() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = signed_instrument(&running, &anchor).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "baseline", 0.4).await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let measured_digest = digest_now(&pg, &anchor, version_id).await;
    let kata_id = open_change(
        &running,
        &anchor,
        version_id,
        "rq09-labels",
        "process:labels",
        0.1,
    )
    .await;
    walk_to_proposed(&running, &anchor, &kata_id, version_id, "process:labels:v2").await;

    let case_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE version_id = $1 AND split = 'test' ORDER BY ordinal LIMIT 1",
    )
    .bind(version_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a held-out case");
    edit_case(&running, anchor.token, case_id, "a harder question").await;
    let (status, refused) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);

    // The edit voided both sign-offs, and a used label answers with its old run.
    let (status, unsigned) = start_run(&running, &anchor, &eval_id, "v2").await;
    assert_eq!(status, 409, "{unsigned}");
    assert_eq!(unsigned["type"], "eval_not_ready", "{unsigned}");
    sign_off(&running, &anchor, &eval_id).await;
    let (status, resumed) = start_run(&running, &anchor, &eval_id, "v1").await;
    assert_eq!(status, 201, "{resumed}");
    let run = &output(&resumed)["run"];
    assert_eq!(run["id"], candidate.to_string(), "{resumed}");
    assert_eq!(run["instrument_digest"], measured_digest, "{resumed}");

    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.4).await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v3", 0.9).await;
    let (status, measured) = measure_runs(&running, &anchor, &kata_id, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(
        output(&measured)["measurement"]["verdict"],
        "improved",
        "{measured}"
    );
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
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v1", 0.9).await;
    let mut katas = Vec::new();
    for signature in ["rq09-added", "rq09-deleted"] {
        let target = format!("process:{signature}");
        let kata_id = open_change(&running, &anchor, version_id, signature, &target, 0.1).await;
        walk_to_proposed(
            &running,
            &anchor,
            &kata_id,
            version_id,
            &format!("{target}:v2"),
        )
        .await;
        katas.push(kata_id);
    }

    let added = add_case(&running, &anchor, version_id, "one more question").await;
    let (status, refused) = measure_runs(&running, &anchor, &katas[0], candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);
    sign_off(&running, &anchor, &eval_id).await;
    let (status, unsplit) = start_run(&running, &anchor, &eval_id, "v2").await;
    assert_eq!(status, 409, "no new run on this version: {unsplit}");
    assert_eq!(unsplit["type"], "eval_not_ready", "{unsplit}");
    delete_case(&running, &anchor, version_id, &added).await;
    let (status, measured) = measure_runs(&running, &anchor, &katas[0], candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");

    let held_out: Uuid = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE version_id = $1 AND split = 'test' ORDER BY ordinal LIMIT 1",
    )
    .bind(version_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a held-out case");
    delete_case(&running, &anchor, version_id, &held_out.to_string()).await;
    let (status, refused) = measure_runs(&running, &anchor, &katas[1], candidate, baseline).await;
    assert_eq!(status, 409, "{refused}");
    names_the_way_out(&refused);
    sign_off(&running, &anchor, &eval_id).await;
    let (status, stale) = start_run(&running, &anchor, &eval_id, "v2").await;
    assert_eq!(status, 409, "no new run on this version: {stale}");
    assert_eq!(stale["type"], "eval_not_ready", "{stale}");

    let (status, closed) = running
        .invoke(
            "kata.close",
            anchor.token,
            json!({
                "kata_id": katas[1],
                "outcome": "inconclusive",
                "reason": "the instrument lost a case",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    let version_id = next_version(&running, &anchor, &eval_id).await;
    sign_off(&running, &anchor, &eval_id).await;
    draw_split(&running, &anchor, &eval_id).await;
    let baseline = finished_run(&pg, &running, &anchor, &eval_id, "v2", 0.4).await;
    let candidate = finished_run(&pg, &running, &anchor, &eval_id, "v3", 0.9).await;
    let reopened = open_change(
        &running,
        &anchor,
        version_id,
        "rq09-deleted",
        "process:rq09-deleted",
        0.1,
    )
    .await;
    walk_to_proposed(
        &running,
        &anchor,
        &reopened,
        version_id,
        "process:rq09-deleted:v2",
    )
    .await;
    let (status, measured) = measure_runs(&running, &anchor, &reopened, candidate, baseline).await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(
        output(&measured)["measurement"]["verdict"],
        "improved",
        "{measured}"
    );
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
        walk_to_proposed(
            &running,
            &anchor,
            &kata_id,
            instrument.version_id,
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
/// least zero, or none at all.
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
        (Value::Null, true),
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
        walk_to_proposed(
            &running,
            &anchor,
            &kata_id,
            instrument.version_id,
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
