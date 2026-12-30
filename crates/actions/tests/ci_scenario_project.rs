//! conveyor#4596 — the same proof for a work package that is merged into its project branch.
//!
//! No merge queue tests such a merge, so its proof is the pull request's own test run on exactly
//! the merged files. Every refusal again changes one thing of a result that does prove the
//! scenario, which `Merged::new` checks first.

use std::collections::BTreeMap;

use super::*;

const HEAD: &str = "1111111111111111111111111111111111111111";
const TIP: &str = "2222222222222222222222222222222222222222";
/// The newest commit of `main` that the project branch holds.
const HELD: &str = "3333333333333333333333333333333333333333";
const MAIN_NOW: &str = "4444444444444444444444444444444444444444";
const TREE: &str = "5555555555555555555555555555555555555555";
const OTHER_TREE: &str = "6666666666666666666666666666666666666666";
const NEWER_RUN: u64 = 850;
const PULL: i64 = 77;
const NOT_THERE: &str = "ci_evidence_commit_not_on_default_branch";
const PULL_REFUSED: &str = "ci_evidence_pull_request_refused";
const CI_CHANGED: &str = "ci_evidence_ci_changed";

/// What GitHub answers about a merge into a project branch.
#[derive(Clone)]
pub(super) struct Merge {
    branch: String,
    /// How the project branch compares with the commit.
    compare: &'static str,
    pulls: Vec<Value>,
    merged_tree: &'static str,
    head_tree: &'static str,
    /// The files with their content hash, on the commit and on the two commits of `main`.
    files: BTreeMap<&'static str, BTreeMap<String, String>>,
    /// Newer runs of the test workflow, with their jobs.
    newer: Vec<(Value, Vec<Value>)>,
    /// The name of the files that the test run tested.
    tested: Value,
}

impl Merge {
    fn put(&mut self, commit: &'static str, path: &str, hash: &str) {
        let files = self.files.get_mut(commit).expect("a known commit");
        files.insert(path.to_owned(), hash.to_owned());
    }

    fn remove(&mut self, commits: &[&'static str], path: &str) {
        for commit in commits {
            let files = self.files.get_mut(commit).expect("a known commit");
            files.remove(path).expect("the file is there");
        }
    }

    pub(super) fn answer(&self, ci: &Ci, rest: &str, query: &str) -> Option<Value> {
        Some(if rest == format!("/git/ref/heads/{}", self.branch) {
            json!({"object": {"sha": TIP}})
        } else if rest == format!("/compare/{COMMIT}...{TIP}") {
            json!({"status": self.compare, "ahead_by": 3})
        } else if rest == format!("/compare/main...{COMMIT}") {
            json!({
                "status": "diverged", "ahead_by": 1, "behind_by": 46,
                "base_commit": {"sha": MAIN_NOW}, "merge_base_commit": {"sha": HELD},
            })
        } else if rest == format!("/commits/{COMMIT}/pulls") {
            json!(self.pulls)
        } else if rest == format!("/git/commits/{COMMIT}") {
            json!({"tree": {"sha": self.merged_tree}})
        } else if rest == format!("/git/commits/{HEAD}") {
            json!({"tree": {"sha": self.head_tree}})
        } else if rest == "/actions/workflows/ci-public.yml/runs" {
            assert!(query.contains(HEAD), "{query}");
            let mut runs: Vec<&Value> = ci.test_runs.iter().collect();
            runs.extend(self.newer.iter().map(|(run, _)| run));
            json!({"total_count": runs.len(), "workflow_runs": runs})
        } else if rest == format!("/actions/runs/{NEWER_RUN}/attempts/1/jobs") {
            let jobs = &self.newer.first()?.1;
            json!({"total_count": jobs.len(), "jobs": jobs})
        } else if rest == format!("/actions/runs/{TEST_RUN}/artifacts") {
            json!({"total_count": 1, "artifacts": [self.tested]})
        } else {
            let folder = rest.strip_prefix("/contents/")?;
            let commit = query
                .split('&')
                .find_map(|part| part.strip_prefix("ref="))?;
            // Not equal anywhere, and rightly not compared.
            let mut entries = vec![json!({"name": "a-folder", "type": "dir", "sha": commit})];
            if folder == ".github/workflows" {
                entries.push(json!({"name": "another.yml", "type": "file", "sha": commit}));
            }
            for (path, hash) in self.files.get(commit)? {
                if let Some((of, name)) = path.rsplit_once('/')
                    && of == folder
                {
                    entries.push(json!({"name": name, "type": "file", "sha": hash}));
                }
            }
            json!(entries)
        })
    }
}

impl Ci {
    /// A pull request of the work package, tested, and then merged into the project branch.
    fn on_project(package: Uuid, key: &str) -> Self {
        let mut ci = Self::sound(package);
        let branch = format!("project/{key}");
        let package = package.to_string();
        let own = format!("wp/{key}-{}-the-work", &package[..8]);
        ci.compare = "diverged";
        ci.runs = vec![run(PRODUCER_RUN, PROJECT_PRODUCER, "push", &branch)];
        ci.producer = PROJECT_PRODUCER;
        ci.jobs = vec![job(&format!("Scenario attestation (project) {COMMIT}"))];
        ci.artifacts[0]["workflow_run"]["head_branch"] = json!(branch);
        ci.record["producer"]["workflow"] = json!(PROJECT_PRODUCER);
        let mut tests = run(TEST_RUN, TESTS, "pull_request", &own);
        tests["head_sha"] = json!(HEAD);
        ci.test_runs = vec![tests];
        ci.record["project"] = json!({"branch": branch, "compared_with": HELD});
        let files: BTreeMap<String, String> = [
            ".config/nextest.toml",
            ".github/workflows/ci-public.yml",
            ".github/workflows/scenario-attest-main.yml",
            ".github/workflows/scenario-attest-project.yml",
            ".github/workflows/web.yml",
            "acceptance/programme/T0.toml",
            "scripts/ci/rollup_scenarios.py",
            "scripts/ci/scenario-evidence-review.json",
            "scripts/ci/scenario_attest_main.py",
            "scripts/ci/tested_tree.sh",
        ]
        .into_iter()
        .map(|path| (path.to_owned(), "a1".to_owned()))
        .collect();
        let repo = json!({"id": REPO_ID});
        ci.project = Some(Merge {
            branch: branch.clone(),
            compare: "ahead",
            pulls: vec![json!({
                "number": PULL, "merged_at": at(2), "merge_commit_sha": COMMIT,
                "body": format!("| Work package | `wp:{package}` |"),
                "base": {"ref": branch, "sha": TIP, "repo": repo},
                "head": {"ref": own, "sha": HEAD, "repo": repo},
            })],
            merged_tree: TREE,
            head_tree: TREE,
            files: [COMMIT, HELD, MAIN_NOW]
                .into_iter()
                .map(|commit| (commit, files.clone()))
                .collect(),
            newer: Vec::new(),
            tested: json!({
                "id": 601, "name": format!("tested-tree-{TREE}"), "created_at": at(2),
                "workflow_run": {"id": TEST_RUN, "head_sha": HEAD},
            }),
        });
        ci
    }

    fn merge(&mut self) -> &mut Merge {
        self.project.as_mut().expect("the project route")
    }

    fn pull(&mut self) -> &mut Value {
        &mut self.merge().pulls[0]
    }

    /// Another run of the test workflow on the same commit, started an hour later.
    fn newer(&mut self, conclusion: &str, jobs: &[(&str, &str)]) {
        let mut newer = self.test_runs[0].clone();
        newer["id"] = json!(NEWER_RUN);
        newer["run_started_at"] = at(2);
        newer["conclusion"] = json!(conclusion);
        let jobs = jobs
            .iter()
            .map(|(name, conclusion)| {
                let mut job = job(name);
                job["conclusion"] = json!(conclusion);
                job
            })
            .collect();
        self.merge().newer = vec![(newer, jobs)];
    }
}

/// A run after an edit of the pull request's text. It skips every test.
const EDITED: [(&str, &str); 4] = [
    ("classify", "success"),
    ("pr-contract", "success"),
    ("checks", "success"),
    ("checks-shard (1)", "skipped"),
];

/// A world, and the key of its project. The unchanged merge proves the scenario.
pub(super) struct Merged {
    pub(super) world: World,
    pub(super) key: String,
}

impl Merged {
    pub(super) async fn new() -> Self {
        let world = World::new().await;
        let key = sqlx::query_scalar("SELECT key FROM project WHERE id = $1")
            .bind(world.project)
            .fetch_one(&world.pg.super_pool)
            .await
            .expect("the project's key");
        let merged = Self { world, key };
        merged.accepts("the unchanged merge", |_| {}).await;
        merged
    }

    async fn attest(&self, change: impl FnOnce(&mut Ci)) -> Result<(Uuid, Value), ActionError> {
        self.world.change(|ci| {
            *ci = Ci::on_project(self.world.package, &self.key);
            change(ci);
        });
        self.world.attest(&self.world.run, COMMIT).await
    }

    pub(super) async fn accepts(&self, what: &str, change: impl FnOnce(&mut Ci)) -> Value {
        let (step, output) = self
            .attest(change)
            .await
            .unwrap_or_else(|error| panic!("{what}: {} — {}", error.code, error.detail));
        self.world
            .cite(step)
            .await
            .unwrap_or_else(|error| panic!("{what}: not evidence: {}", error.detail));
        output
    }

    pub(super) async fn refuses(
        &self,
        code: &str,
        what: &str,
        change: impl FnOnce(&mut Ci),
    ) -> String {
        match self.attest(change).await {
            Ok((_, output)) => panic!("{what}: accepted as proof: {output}"),
            Err(error) => {
                assert_eq!(error.code, code, "{what}: {}", error.detail);
                assert_eq!(error.status, 422, "{what}: {}", error.detail);
                error.detail.to_string()
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_into_the_cards_own_project_branch_is_recorded() {
    let merged = Merged::new().await;
    let output = merged.accepts("the merge", |_| {}).await;
    assert_eq!(output["commit"], COMMIT);
    let package = merged.world.package.to_string();
    assert_eq!(
        output["project_merge"],
        json!({
            "branch": format!("project/{}", merged.key),
            "pull_request": PULL,
            "head_branch": format!("wp/{}-{}-the-work", merged.key, &package[..8]),
            "head": HEAD,
            "tree": TREE,
            "compared_with": HELD,
            "behind": 3,
            "default_branch_ahead": 46,
            "changed_on_default_branch": [],
        })
    );
    // On the default branch there is no such merge to state.
    let (_, output) = merged.world.proves().await;
    assert!(output.get("project_merge").is_none(), "{output}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_that_is_not_on_the_cards_own_project_branch_is_refused() {
    let merged = Merged::new().await;
    for status in ["behind", "diverged"] {
        merged
            .refuses(NOT_THERE, status, |ci| ci.merge().compare = status)
            .await;
    }
    let told = merged
        .refuses(NOT_THERE, "only another project's branch exists", |ci| {
            ci.merge().branch = "project/ANOTHER".to_owned();
        })
        .await;
    assert!(
        told.contains(&format!("project/{}", merged.key)),
        "the refusal names the branch: {told}"
    );
    // The producer ran for the same commit on another branch.
    for branch in ["project/ANOTHER", "wp/T0-01a2c138-x", "main"] {
        merged
            .refuses("ci_evidence_run_refused", branch, |ci| {
                ci.runs[0]["head_branch"] = json!(branch);
            })
            .await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_without_its_one_merged_pull_request_is_refused() {
    let merged = Merged::new().await;
    let missing = "ci_evidence_pull_request_missing";
    merged
        .refuses(missing, "a direct push", |ci| ci.merge().pulls.clear())
        .await;
    merged
        .refuses(missing, "an open pull request", |ci| {
            ci.pull()["merged_at"] = Value::Null;
        })
        .await;
    merged
        .refuses(missing, "a commit inside a pull request", |ci| {
            ci.pull()["merge_commit_sha"] = json!(OTHER_COMMIT);
        })
        .await;
    merged
        .refuses(missing, "two pull requests", |ci| {
            let again = ci.pull().clone();
            ci.merge().pulls.push(again);
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_request_of_something_else_is_refused() {
    let merged = Merged::new().await;
    let short = merged.world.package.to_string()[..8].to_owned();
    for (what, side, field, value) in [
        (
            "merged into another branch",
            "base",
            "ref",
            json!("project/ANOTHER"),
        ),
        ("its base was changed to main", "base", "ref", json!("main")),
        (
            "the same branch name in another repository",
            "base",
            "repo",
            json!({"id": 1}),
        ),
        ("a fork", "head", "repo", json!({"id": 1})),
        ("a deleted fork", "head", "repo", Value::Null),
        ("no work package branch", "head", "ref", json!("issue/1-x")),
        (
            "another project's work package branch",
            "head",
            "ref",
            json!(format!("wp/ANOTHER-{short}-x")),
        ),
    ] {
        merged
            .refuses(PULL_REFUSED, what, |ci| ci.pull()[side][field] = value)
            .await;
    }
}

/// Packages made within a minute share the eight characters that a branch name carries.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_package_with_the_same_first_eight_characters_is_another_package() {
    let merged = Merged::new().await;
    let own = merged.world.package.to_string();
    let last = if own.ends_with('0') { "1" } else { "0" };
    let sibling = format!("{}{last}", &own[..own.len() - 1]);
    assert_eq!(own[..8], sibling[..8]);
    let short = own[..8].to_owned();
    for (what, body) in [
        ("only the sibling", format!("wp:{sibling}")),
        ("both", format!("wp:{own} and wp:{sibling}")),
        ("only the short id", format!("wp:{short}")),
        ("nothing", String::new()),
    ] {
        let told = merged
            .refuses(PULL_REFUSED, what, |ci| ci.pull()["body"] = json!(body))
            .await;
        assert!(told.contains(&own), "{what}: names the full id: {told}");
    }
    merged
        .accepts("the own id beside an unrelated one", |ci| {
            ci.pull()["body"] = json!(format!("wp:{own}, after {}", Uuid::nil()));
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_of_other_files_than_the_tested_ones_is_refused() {
    let merged = Merged::new().await;
    let told = merged
        .refuses("ci_evidence_tree_differs", "the branch had moved", |ci| {
            ci.merge().head_tree = OTHER_TREE;
        })
        .await;
    assert!(
        told.contains("update the pull request's branch"),
        "it says what to do: {told}"
    );
    for (what, field, value) in [
        (
            "the run tested an older trial merge",
            "name",
            json!(format!("tested-tree-{OTHER_TREE}")),
        ),
        (
            "another run's artifact",
            "workflow_run",
            json!({"id": 1, "head_sha": HEAD}),
        ),
        (
            "another commit's artifact",
            "workflow_run",
            json!({"id": TEST_RUN, "head_sha": COMMIT}),
        ),
        ("an earlier attempt's artifact", "created_at", at(0)),
    ] {
        let told = merged
            .refuses("ci_evidence_tested_tree_differs", what, |ci| {
                ci.merge().tested[field] = value;
            })
            .await;
        assert!(
            told.contains("update the pull request's branch"),
            "{what}: {told}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_that_did_not_test_this_pull_request_is_refused() {
    let merged = Merged::new().await;
    for (what, field, value) in [
        ("another event", "event", json!("merge_group")),
        ("another commit", "head_sha", json!(COMMIT)),
        ("another branch", "head_branch", json!("wp/ANOTHER-1-x")),
        ("a fork", "head_repository", json!({"id": 1})),
    ] {
        merged
            .refuses("ci_evidence_run_refused", what, |ci| {
                ci.test_runs[0][field] = value;
            })
            .await;
    }
}

/// An edit of the pull request's text starts a run without tests. It changes nothing; every other
/// later run does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_the_newest_run_that_tested_the_commit_counts() {
    let merged = Merged::new().await;
    merged
        .accepts("a text edit after a green run", |ci| {
            ci.newer("success", &EDITED);
        })
        .await;
    merged
        .accepts("a text edit that its own check refused", |ci| {
            let mut jobs = EDITED;
            jobs[1].1 = "failure";
            jobs[2].1 = "failure";
            ci.newer("failure", &jobs);
        })
        .await;
    let failed = "ci_evidence_run_not_successful";
    merged
        .refuses(failed, "a text edit after a red run", |ci| {
            ci.test_runs[0]["conclusion"] = json!("failure");
            ci.newer("success", &EDITED);
        })
        .await;
    let tests = [("classify", "success"), ("checks-shard (1)", "failure")];
    merged
        .refuses(failed, "a later run with a red test", |ci| {
            ci.newer("failure", &tests);
        })
        .await;
    merged
        .refuses(failed, "a later run that has not finished", |ci| {
            ci.newer("", &[("classify", "success"), ("checks-shard (1)", "")]);
        })
        .await;
    merged
        .refuses(failed, "a later run that broke before its tests", |ci| {
            ci.newer("failure", &[("classify", "failure"), ("checks", "failure")]);
        })
        .await;
    merged
        .refuses(
            "ci_evidence_source_rerun",
            "a later green run that the record does not have",
            |ci| {
                ci.newer(
                    "success",
                    &[("classify", "success"), ("checks-shard (1)", "success")],
                );
            },
        )
        .await;
}

/// A project branch may not bring its own rules for what a proof is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_branch_with_its_own_ci_files_is_refused() {
    let merged = Merged::new().await;
    for path in [
        ".config/nextest.toml",
        ".github/workflows/ci-public.yml",
        ".github/workflows/scenario-attest-main.yml",
        ".github/workflows/scenario-attest-project.yml",
        ".github/workflows/web.yml",
        "scripts/ci/scenario_attest_main.py",
        "scripts/ci/json.py",
    ] {
        let told = merged
            .refuses(CI_CHANGED, path, |ci| ci.merge().put(COMMIT, path, "b2"))
            .await;
        assert!(told.contains(path), "it names the file: {told}");
    }
    merged
        .refuses(CI_CHANGED, "a removed script", |ci| {
            ci.merge().remove(&[COMMIT], "scripts/ci/tested_tree.sh");
        })
        .await;
    // These two may grow, and the unchanged producer checks how.
    merged
        .accepts("a new manifest row and review entry", |ci| {
            ci.merge()
                .put(COMMIT, "scripts/ci/scenario-evidence-review.json", "b2");
            ci.merge().put(COMMIT, "acceptance/programme/T0.toml", "b2");
        })
        .await;
    merged
        .refuses(
            "ci_evidence_record_mismatch",
            "the producer compared with another commit",
            |ci| ci.record["project"]["compared_with"] = json!(MAIN_NOW),
        )
        .await;
    merged
        .refuses(
            "ci_evidence_record_mismatch",
            "the producer compared with nothing",
            |ci| ci.record["project"] = Value::Null,
        )
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_branch_on_older_rules_must_take_main_first() {
    let merged = Merged::new().await;
    for path in [
        ".github/workflows/scenario-attest-project.yml",
        "scripts/ci/rollup_scenarios.py",
        "scripts/ci/tested_tree.sh",
    ] {
        let told = merged
            .refuses("ci_evidence_project_branch_too_old", path, |ci| {
                ci.merge().remove(&[HELD, COMMIT], path);
            })
            .await;
        assert!(
            told.contains("merge main into the project branch first") && told.contains(path),
            "{told}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_permission_for_pull_requests_is_named() {
    let merged = Merged::new().await;
    let told = merged
        .refuses(
            "ci_evidence_pull_requests_read_missing",
            "GitHub does not let conveyor see pull requests",
            |ci| {
                let lacks = r#"{"message":"Resource not accessible by integration"}"#;
                ci.denied = Some(("/pulls", 403, lacks));
            },
        )
        .await;
    assert!(told.contains("Pull requests: read"), "{told}");
}

/// Whoever approves sees where the tested files are, and what nobody judged for `main` yet.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_approver_sees_what_main_has_changed_and_what_it_lacks() {
    let merged = Merged::new().await;
    let changed = [
        "acceptance/programme/T0.toml",
        "scripts/ci/a_new_check.py",
        "scripts/ci/scenario-evidence-review.json",
    ];
    let added = json!(["the row V1 in acceptance/programme/T0.toml"]);
    let (step, output) = merged
        .attest(|ci| {
            for path in changed {
                ci.merge().put(MAIN_NOW, path, "c3");
            }
            ci.row()["not_on_main"] = added.clone();
        })
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    assert_eq!(
        output["project_merge"]["changed_on_default_branch"],
        json!(changed)
    );
    assert_eq!(output["scenarios"][0]["not_on_default_branch"], added);
    let gate = merged.world.cite(step).await.expect("evidence");
    let (evidence, _) = approval_meta(&merged.world.pg, &merged.world.seeded, &gate).await;
    let shown = &evidence.expect("the evidence")[0]["ci_results"][0];
    assert_eq!(shown["commit"], COMMIT);
    assert_eq!(shown["project_merge"], output["project_merge"]);
    assert_eq!(shown["not_on_default_branch"], added);
}

/// The whole way: spec, pull request into the project branch with its tests, squash merge, the
/// producer's record, the stored proof, the closed card and the accepted work package.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_is_accepted_on_its_merge_into_the_project_branch() {
    let Merged { world, key } = Merged::new().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    put_spec(
        pg,
        seeded,
        &world.card,
        &named(ONE_OF_TWO),
        Some(Precondition::Version(1)),
    )
    .await;
    world.change(|ci| *ci = Ci::on_project(world.package, &key));
    let run = new_run(&world).await;
    let (step, proof) = world
        .attest(&run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    finish_run(&world, &run).await;
    let gate = request_scenario_gate(pg, seeded, &world.card, json!([]))
        .await
        .expect("the stored CI result is the scenario's evidence");
    let gate = text(output(&gate.body), "id");
    let (evidence, _) = approval_meta(pg, seeded, &gate).await;
    assert_eq!(
        evidence.expect("the evidence")[0]["step_id"],
        json!(step),
        "the gate rests on this step"
    );
    approve(pg, seeded, &gate).await;
    move_to_done(pg, seeded, &world.card, world.version, &world.done)
        .await
        .expect("the proven work package closes");

    let merge = &proof["project_merge"];
    sqlx::query(
        "INSERT INTO github_pull_request_fact
            (tenant_id, repository_id, github_id, number, title, body, state, head_ref, head_sha,
             base_ref, merged, merged_at, merge_commit_sha, html_url)
         VALUES ($1, $2, 1, $3, 'The work package', $4, 'closed', $5, $6, $7, true, now(), $8,
                 'https://example.invalid/pr')",
    )
    .bind(seeded.tenant_id)
    .bind(uuid(&text(&proof, "repository_id")))
    .bind(PULL)
    .bind(format!(
        "| Work package | `wp:{}` |\n\n```gherkin\n@verify=V1\nScenario: the first part\n```\n",
        world.package
    ))
    .bind(text(merge, "head_branch"))
    .bind(HEAD)
    .bind(text(merge, "branch"))
    .bind(text(&proof, "commit"))
    .execute(&pg.super_pool)
    .await
    .expect("the merged pull request");
    let version: i64 = sqlx::query_scalar("SELECT version FROM wbs_node WHERE id = $1")
        .bind(world.package)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the work package's version");
    let accepted = call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "wbs.update",
            json!({"id": world.package, "status": "accepted", "evidence": {
                "schema": "work_package_acceptance/v1",
                "work_package_id": world.package,
                "status": "accepted",
                "evidence": {
                    "pr_number": PULL,
                    "merge_sha": proof["commit"],
                    "scenarios": {"V1": {"result": "pass", "sha": proof["commit"]}},
                },
            }}),
            Some(Precondition::Version(version)),
        ),
    )
    .await
    .expect("accept the work package");
    assert_eq!(
        output(&accepted.body)["status"],
        "accepted",
        "{}",
        accepted.body
    );
}
