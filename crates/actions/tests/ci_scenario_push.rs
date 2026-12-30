//! conveyor#4596 — a push that brings several commits.
//!
//! The producer makes a record for each commit, in a job of its own, while GitHub names the run
//! after the newest commit only. These tests hold for the default branch and for a project branch.

use super::project::Merged;
use super::*;

/// The newest commit of a push that also brought [`COMMIT`].
pub(super) const LATER: &str = "7777777777777777777777777777777777777777";
pub(super) const OTHER_RUN: u64 = 950;
const MISSING: &str = "ci_evidence_run_missing";
const RUN_REFUSED: &str = "ci_evidence_run_refused";
const NO_JOB: &str = "ci_evidence_job_not_successful";

impl Ci {
    /// The same record, from a push that brought [`LATER`] after [`COMMIT`].
    fn with_a_later_commit(&mut self) {
        self.pushed = LATER;
        self.runs[0]["head_sha"] = json!(LATER);
        self.artifacts[0]["workflow_run"]["head_sha"] = json!(LATER);
        let name = text(&self.jobs[0], "name").replace(COMMIT, LATER);
        self.jobs.push(job(&name));
    }

    /// A newer file under the same name, from another run.
    fn another_file(&mut self, workflow: &str, event: &str, branch: &str) {
        self.other_runs = vec![run(OTHER_RUN, workflow, event, branch)];
        // GitHub names that run after a commit of its own.
        self.other_runs[0]["head_sha"] = json!(OTHER_COMMIT);
        let mut file = self.artifacts[0].clone();
        file["id"] = json!(ARTIFACT + 1);
        file["workflow_run"] =
            json!({"id": OTHER_RUN, "head_sha": OTHER_COMMIT, "head_branch": branch});
        self.artifacts.push(file);
    }

    /// Only that other file, and no record of the branch's own producer.
    fn only_another_file(&mut self, workflow: &str, event: &str, branch: &str) {
        self.another_file(workflow, event, branch);
        self.artifacts.remove(0);
        self.runs.clear();
    }
}

async fn recorded(world: &World, what: &str, change: impl FnOnce(&mut Ci)) -> (Uuid, Value) {
    world.change(change);
    world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("{what}: {} — {}", error.code, error.detail))
}

/// @verify=CIATT.5 — the engine's half: an earlier commit of a push is proven by its own record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_commit_of_a_push_is_proven_by_its_own_record() {
    let merged = Merged::new().await;
    let world = &merged.world;
    let (_, alone) = world.proves().await;
    assert_eq!(alone["ci_run_commit"], COMMIT);

    let (step, output) = recorded(world, "an earlier commit", Ci::with_a_later_commit).await;
    world.cite(step).await.expect("evidence");
    assert_eq!(output["commit"], COMMIT);
    assert_eq!(output["ci_run_commit"], LATER);
    assert_eq!(output["ci_run_id"], PRODUCER_RUN);

    let output = merged
        .accepts("a project branch", Ci::with_a_later_commit)
        .await;
    assert_eq!(output["commit"], COMMIT);
    assert_eq!(output["ci_run_commit"], LATER);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_with_a_records_name_from_elsewhere_never_counts() {
    let world = World::new().await;
    world.proves().await;
    for (what, workflow, event, branch) in [
        ("another workflow", TESTS, "push", "main"),
        ("a pull request", TESTS, "pull_request", "issue/1-x"),
        ("another branch", PRODUCER, "push", "issue/1-x"),
    ] {
        world
            .refuses(MISSING, what, |ci| {
                ci.only_another_file(workflow, event, branch);
            })
            .await;
        // Beside the real record it changes nothing.
        let (_, output) = recorded(&world, what, |ci| {
            ci.with_a_later_commit();
            ci.another_file(workflow, event, branch);
        })
        .await;
        assert_eq!(output["ci_run_id"], PRODUCER_RUN, "{what}");
    }
    for (what, field, value) in [
        ("another branch", "head_branch", json!("issue/1-x")),
        ("started by hand", "event", json!("workflow_dispatch")),
        ("a fork", "head_repository", json!({"id": 1})),
    ] {
        world
            .refuses(RUN_REFUSED, what, |ci| {
                ci.with_a_later_commit();
                ci.runs[0][field] = value;
            })
            .await;
    }
    world
        .refuses(RUN_REFUSED, "more files than one page holds", |ci| {
            ci.with_a_later_commit();
            ci.unlisted = 1;
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_outside_the_push_is_refused() {
    let merged = Merged::new().await;
    merged.world.proves().await;
    for compared in ["behind", "diverged"] {
        let outside = |ci: &mut Ci| {
            ci.with_a_later_commit();
            ci.brought = compared;
        };
        merged.world.refuses(RUN_REFUSED, compared, outside).await;
        merged.refuses(RUN_REFUSED, compared, outside).await;
    }
    // The run holds a file for this commit, and no job that made one.
    let no_job = |ci: &mut Ci| {
        ci.with_a_later_commit();
        ci.jobs.remove(0);
    };
    merged.world.refuses(NO_JOB, "no job", no_job).await;
    merged.refuses(NO_JOB, "no job", no_job).await;
}

/// Another commit's success in the same run says nothing about this one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_job_for_that_commit_is_refused() {
    let merged = Merged::new().await;
    merged.world.proves().await;
    for conclusion in ["failure", "skipped", "cancelled"] {
        let failed = |ci: &mut Ci| {
            ci.with_a_later_commit();
            ci.jobs[0]["conclusion"] = json!(conclusion);
        };
        merged.world.refuses(NO_JOB, conclusion, failed).await;
        merged.refuses(NO_JOB, conclusion, failed).await;
    }
    merged
        .world
        .refuses(
            "ci_evidence_record_mismatch",
            "the later commit's record under this commit's name",
            |ci| {
                ci.with_a_later_commit();
                ci.record["commit"] = json!(LATER);
            },
        )
        .await;
}

/// The producer's first version recorded the newest commit only, in a job without a commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_without_a_commit_counts_only_for_the_newest_commit_of_a_push() {
    let merged = Merged::new().await;
    let world = &merged.world;
    let old = |ci: &mut Ci| ci.jobs = vec![job("Scenario attestation (main)")];
    let (step, _) = recorded(world, "the newest commit", old).await;
    world.cite(step).await.expect("evidence");
    world
        .refuses(NO_JOB, "an earlier commit", |ci| {
            ci.with_a_later_commit();
            old(ci);
        })
        .await;
    // There never was such a version for project branches.
    for name in [
        "Scenario attestation (project)",
        "Scenario attestation (main)",
    ] {
        merged
            .refuses(NO_JOB, name, |ci| ci.jobs = vec![job(name)])
            .await;
    }
}

/// The two producers read different test runs, so neither record stands in for the other, also when
/// one commit is on both branches.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_records_of_the_two_producers_never_stand_in_for_each_other() {
    let merged = Merged::new().await;
    let world = &merged.world;
    world.proves().await;
    let branch = format!("project/{}", merged.key);
    let mismatch = "ci_evidence_record_mismatch";

    for ran_on in ["main", branch.as_str()] {
        world
            .refuses(MISSING, "only the project's record", |ci| {
                ci.only_another_file(PROJECT_PRODUCER, "push", ran_on);
            })
            .await;
        merged
            .refuses(MISSING, "only main's record", |ci| {
                ci.only_another_file(PRODUCER, "push", ran_on);
            })
            .await;
    }
    world
        .refuses(mismatch, "a record that names the other producer", |ci| {
            ci.record["producer"]["workflow"] = json!(PROJECT_PRODUCER);
        })
        .await;
    merged
        .refuses(mismatch, "a record that names the other producer", |ci| {
            ci.record["producer"]["workflow"] = json!(PRODUCER);
        })
        .await;
    world
        .refuses(NO_JOB, "the project's job", |ci| {
            ci.jobs = vec![job(&format!("Scenario attestation (project) {COMMIT}"))];
        })
        .await;
    merged
        .refuses(NO_JOB, "main's job", |ci| {
            ci.jobs = vec![job(&format!("Scenario attestation (main) {COMMIT}"))];
        })
        .await;

    // With both records, each branch takes its own.
    let (_, output) = recorded(world, "both records", |ci| {
        ci.with_a_later_commit();
        ci.another_file(PROJECT_PRODUCER, "push", &branch);
    })
    .await;
    assert_eq!(output["workflow"], PRODUCER);
    assert_eq!(output["ci_run_id"], PRODUCER_RUN);
    let output = merged
        .accepts("both records", |ci| {
            ci.with_a_later_commit();
            ci.another_file(PRODUCER, "push", "main");
        })
        .await;
    assert_eq!(output["workflow"], PROJECT_PRODUCER);
    assert_eq!(output["ci_run_id"], PRODUCER_RUN);

    // And the gate does not take a stored proof whose producer is the wrong one.
    let step = world
        .stored(|output| output["workflow"] = json!(PROJECT_PRODUCER))
        .await;
    world.not_evidence(step, "no complete CI result").await;
}
