//! conveyor#4717, first slice — who may decide a development project's gates.
//!
//! A person decides the review, the merge and the deploy gate. The tenant can give the review and
//! the merge gate to an agent role; the agent then is not the one that asked for the gate or did
//! the work, and the record shows that all checks passed on the commit the gate judges, when it
//! decides and when its decision is used. The tenant's earned auto-merge policy stays its own
//! choice. A gate that an agent role cannot get is `agent_autonomy.rs`'s subject.

use crate::support;

use axum::http::StatusCode;
use conveyor_actions::{ActionError, Authority, invoke, registry};
use conveyor_store as store;
use conveyor_store::approval_policy::{ApprovalRequirement, SelfApproval};
use conveyor_store::github_channel::{
    GithubCheckRunFact, GithubMergeFact, GithubPullRequestFact, GithubSnapshot,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::agent_autonomy::{
    CHANGES_TO_THE_SETTING, agent_account, auto_policy, change_the_setting, gate_status,
    restore_the_setting, role_chosen, run_agent, run_executed_by, run_started_by, still_pending,
};
use crate::agent_autonomy_starters::{run_of, started_by_the_default_routes, starter_of};
use crate::development_pr_actions::{
    Fixture, REPO_SLUG, SERIAL, head_sha, ready_to_merge, request,
};
use crate::person_decides::{agent_operated_approver, decision_rows};

const REVIEW: &str = "development_projects.review";
const MERGE: &str = "development_projects.merge_gate";
const DEPLOY: &str = "development_projects.deploy_gate";
const REVIEW_ACTION: &str = "development_projects.review_gate";

/// A development project with a green CI run recorded, whose repository requires one check.
struct Work {
    fx: Fixture,
    repository: Uuid,
    dev: String,
    head: String,
}

impl Work {
    async fn new(tag: &str) -> Work {
        let fx = Fixture::new().await;
        support::set_env("CONVEYOR_GITHUB_API_BASE", &fx.stub.base);
        crate::delivery_executor::register_repository(&fx.pg, &fx.seeded).await;
        let repository = sqlx::query_scalar("SELECT id FROM repository WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the registered repository");
        let (dev, head) = ready_to_merge(&fx, tag).await;
        Work {
            fx,
            repository,
            dev,
            head,
        }
    }

    /// Put these facts on the record, as a sync with GitHub does.
    async fn sync(&self, pull_head: &str, check_runs: Vec<GithubCheckRunFact>) {
        self.sync_with(pull_head, check_runs, Vec::new()).await;
    }

    /// The judged commit was merged as `merge_sha`, and its check concluded this way.
    async fn github_merged(&self, merge_sha: &str, conclusion: &str) {
        let run = check(501, "checks", &self.head, "completed", Some(conclusion));
        let merge = GithubMergeFact {
            pull_number: 77,
            merge_sha: merge_sha.to_owned(),
            head_sha: self.head.clone(),
            base_ref: "project/t0".to_owned(),
            merged_at: chrono::Utc::now(),
        };
        self.sync_with(&self.head, vec![run], vec![merge]).await;
    }

    async fn sync_with(
        &self,
        pull_head: &str,
        check_runs: Vec<GithubCheckRunFact>,
        merges: Vec<GithubMergeFact>,
    ) {
        let snapshot = GithubSnapshot {
            pull_requests: vec![GithubPullRequestFact {
                github_id: 7700,
                number: 77,
                title: "The work".to_owned(),
                body: String::new(),
                state: "open".to_owned(),
                head_ref: "wp/t0-1d8b9fcb-demo".to_owned(),
                head_sha: pull_head.to_owned(),
                base_ref: "project/t0".to_owned(),
                merged: false,
                merged_at: None,
                merge_commit_sha: None,
                html_url: format!("https://github.com/{REPO_SLUG}/pull/77"),
            }],
            check_runs,
            merges,
            ..Default::default()
        };
        let mut tx = store::begin_scoped(&self.fx.pg.owner, self.fx.tenant)
            .await
            .expect("scope the facts");
        store::github_channel::sync_facts_tx(&mut tx, self.fx.tenant, self.repository, &snapshot)
            .await
            .expect("store the facts");
        tx.commit().await.expect("commit the facts");
    }

    /// The pull request's head is the judged commit and its one required check passed.
    async fn checks_passed(&self) {
        self.sync(&self.head, vec![passed(501, "checks", &self.head)])
            .await;
        self.github_lists("success");
    }

    /// What GitHub answers when it is asked for the checks of the commit.
    fn github_lists(&self, conclusion: &str) {
        self.fx.stub.check_runs(vec![json!({
            "id": 501, "name": "checks", "status": "completed", "conclusion": conclusion,
            "head_sha": self.head, "pull_requests": [{"number": 77}],
        })]);
    }

    /// A gate that the implementer asks for.
    async fn gate(&self, action: &str) -> Uuid {
        self.fx
            .gate(self.fx.implementer, action, &self.dev)
            .await
            .parse()
            .expect("the gate's id")
    }

    async fn person_approves(&self, approval: Uuid) {
        self.fx
            .decide(self.fx.reviewer, &approval.to_string())
            .await;
    }

    async fn agent_decides(
        &self,
        agent: Uuid,
        approval: Uuid,
        decision: &str,
    ) -> Result<(), ActionError> {
        self.decides(agent, "agent", approval, decision, None).await
    }

    async fn decides(
        &self,
        actor: Uuid,
        kind: &str,
        approval: Uuid,
        decision: &str,
        delegation: Option<&str>,
    ) -> Result<(), ActionError> {
        let mut input = json!({
            "approval_id": approval, "decision": decision, "note": "the evidence was read",
        });
        if let Some(delegation) = delegation {
            input["delegation_ref"] = json!(delegation);
        }
        let mut call = request(actor, "approvals.decide", input);
        if kind == "agent" {
            call.actor_kind = "agent".to_owned();
            call.authority = Authority::Internal;
        }
        invoke(&self.fx.pg.runtime, registry(), self.fx.tenant, call)
            .await
            .map(|_| ())
    }

    /// The merge is refused with this code.
    async fn merge_refused(&self, code: &str, what: &str) {
        let refused = self
            .fx
            .merge(self.fx.admin, &self.dev, json!({}))
            .await
            .expect_err(what);
        assert_eq!(refused.status, 409, "{what}: {}", refused.detail);
        assert_eq!(refused.code, code, "{what}: {}", refused.detail);
        assert!(self.fx.stub.seen().is_empty(), "{what}: nothing was merged");
    }

    /// The merge reaches the coding gateway once, and is done. The commit it was merged as.
    async fn merges(&self) -> String {
        let merge_sha = head_sha();
        self.fx.stub.reply(
            StatusCode::OK,
            json!({"merged": true, "sha": merge_sha, "message": "merged"}),
        );
        let (status, output) = self
            .fx
            .merge(self.fx.admin, &self.dev, json!({}))
            .await
            .unwrap_or_else(|error| panic!("the merge: {} — {}", error.code, error.detail));
        assert_eq!(status, 200, "{output}");
        assert_eq!(output["merged"], true, "{output}");
        let seen = self.fx.stub.seen();
        assert_eq!(seen.len(), 1, "one call reached the coding gateway");
        assert_eq!(seen[0].body["sha"], json!(self.head), "the judged commit");
        merge_sha
    }

    /// Record that the work was merged as this commit.
    async fn record_merge(&self, merge_sha: &str) -> Result<(), ActionError> {
        let input = json!({
            "development_project_id": self.dev, "step": "merge",
            "evidence": {"merge_sha": merge_sha},
        });
        let call = request(
            self.fx.implementer,
            "development_projects.record_step",
            input,
        );
        invoke(&self.fx.pg.runtime, registry(), self.fx.tenant, call)
            .await
            .map(|_| ())
    }

    /// Record the merge and the rollback plan, which the deploy gate waits for.
    async fn merged(&self, merge_sha: &str) {
        let implementer = self.fx.implementer;
        self.record_merge(merge_sha)
            .await
            .unwrap_or_else(|error| panic!("the merge: {} — {}", error.code, error.detail));
        self.fx
            .record(
                implementer,
                &self.dev,
                "rollback_plan",
                json!({
                    "prior_digest": format!("sha256:{}", "0".repeat(64)),
                    "method": "flux: pin the previous digest",
                    "tested": true,
                    "backward_compatible": true,
                    "evidence": ["the rollback was exercised on staging"],
                }),
            )
            .await;
    }

    /// The refusal of a deploy that names no digest: the gate is judged before the input.
    async fn deploy(&self) -> ActionError {
        let input = json!({
            "development_project_id": self.dev, "namespace": "conveyor",
            "deployment": "conveyor", "digest": "", "migration_generation": 1,
        });
        invoke(
            &self.fx.pg.runtime,
            registry(),
            self.fx.tenant,
            request(self.fx.admin, "development_projects.deploy", input),
        )
        .await
        .expect_err("a deploy without a digest")
    }

    /// Record the deploy and the live check of what it serves.
    async fn deployed(&self) {
        let digest = format!("sha256:{}", "1".repeat(64));
        for (step, evidence) in [
            (
                "deploy",
                json!({"digest": digest, "revision": "later-1", "migration_generation": 1}),
            ),
            (
                "live_verify",
                json!({
                    "health_status": 200,
                    "serving_digest": digest,
                    "check_url": "https://conveyor.invalid/health",
                    "acceptance_command": "curl -fsS \"$CONVEYOR_BASE_URL/health\"",
                    "acceptance_exit": 0,
                }),
            ),
        ] {
            self.fx
                .record(self.fx.implementer, &self.dev, step, evidence)
                .await;
        }
    }

    /// Where a close stops. This call has no GitHub token, so it never gets to the end.
    async fn close(&self) -> ActionError {
        let input = json!({"development_project_id": self.dev});
        invoke(
            &self.fx.pg.runtime,
            registry(),
            self.fx.tenant,
            request(self.fx.admin, "development_projects.close", input),
        )
        .await
        .expect_err("a close without a GitHub token")
    }

    /// The project, its recorded steps, and these approvals with their decisions, as stored.
    async fn stored(&self, approvals: &[Uuid]) -> Value {
        sqlx::query_scalar(
            "SELECT jsonb_build_object(
                 'project', (SELECT to_jsonb(p) FROM development_project p WHERE p.id = $1::uuid),
                 'steps', (SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM development_step s
                            WHERE s.development_project_id = $1::uuid),
                 'approvals', (SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id) FROM approval a
                                WHERE a.id = ANY($2)),
                 'decisions', (SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM approval_decision d
                                WHERE d.approval_id = ANY($2)))",
        )
        .bind(&self.dev)
        .bind(approvals)
        .fetch_one(&self.fx.pg.super_pool)
        .await
        .expect("read what is stored")
    }

    /// Store an approval that somebody gave under a delegation, and nobody else.
    async fn approved_under_a_delegation(&self, approval: Uuid) {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, note, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', 'delegated', 'rule', $4)",
        )
        .bind(self.fx.seeded.tenant_id)
        .bind(approval)
        .bind(self.fx.reviewer)
        .bind(json!({"channel": "web", "delegation_ref": Uuid::now_v7()}))
        .execute(&self.fx.pg.super_pool)
        .await
        .expect("store the decision");
        sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
            .bind(approval)
            .execute(&self.fx.pg.super_pool)
            .await
            .expect("store the status");
    }
}

fn check(
    id: i64,
    name: &str,
    sha: &str,
    status: &str,
    conclusion: Option<&str>,
) -> GithubCheckRunFact {
    GithubCheckRunFact {
        github_id: id,
        head_sha: sha.to_owned(),
        name: name.to_owned(),
        status: status.to_owned(),
        conclusion: conclusion.map(str::to_owned),
        pull_number: Some(77),
    }
}

fn passed(id: i64, name: &str, sha: &str) -> GithubCheckRunFact {
    check(id, name, sha, "completed", Some("success"))
}

/// A tenant that chose nothing: a person decides each of the three gates. An agent does not, and
/// neither does a decision under a delegation, whoever sends it.
/// @verify=AUTONOMY.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_decides_a_development_gate_by_default() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("default").await;
    let fx = &work.fx;
    // The delegation is published in a project, and a project starts with a card of the catalogue.
    store::seed::catalogue(&fx.pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&fx.pg).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let (agent, _) = agent_account(&fx.pg, &fx.seeded, "role-agent").await;
    for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE), (DEPLOY, DEPLOY)] {
        if gate == DEPLOY {
            work.merged(&work.head).await;
        }
        let approval = work.gate(action).await;
        for (actor, kind, delegated) in [
            (agent, "agent", false),
            (agent, "agent", true),
            (fx.reviewer, "user", true),
        ] {
            let what = format!("{gate} by a {kind}, delegated: {delegated}");
            let refused = work
                .decides(
                    actor,
                    kind,
                    approval,
                    "approve",
                    delegated.then_some(delegation.as_str()),
                )
                .await
                .expect_err(&what);
            assert_eq!(refused.status, 403, "{what}: {}", refused.detail);
            assert_eq!(refused.code, "human_only_gate", "{what}");
            still_pending(&fx.pg, approval, &what).await;
        }
        work.person_approves(approval).await;
        let rows = decision_rows(&fx.pg, approval).await;
        assert_eq!(rows[0]["decided_by_kind"], "human", "{gate}: {rows:?}");
    }
    let refused = work.deploy().await;
    assert_eq!(
        refused.status, 422,
        "the gate is approved: {}",
        refused.detail
    );
}

/// A stored approval that only a delegation carries does not count at any of the three gates: the
/// next step waits, and a new gate can be asked for and approved by a person.
/// @verify=AUTONOMY.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_under_a_delegation_alone_does_not_carry_a_development_gate() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("delegated").await;
    for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE), (DEPLOY, DEPLOY)] {
        if gate == DEPLOY {
            work.merged(&work.head).await;
        }
        let approval = work.gate(action).await;
        work.approved_under_a_delegation(approval).await;
        match gate {
            REVIEW => work.merge_refused("review_gate_pending", gate).await,
            MERGE => work.merge_refused("merge_gate_pending", gate).await,
            _ => {
                let refused = work.deploy().await;
                assert_eq!(refused.code, "deploy_gate_pending", "{}", refused.detail);
            }
        }
        let again = work.gate(action).await;
        assert_ne!(again, approval, "{gate}: a new gate");
        assert_eq!(gate_status(&work.fx.pg, again).await, "pending", "{gate}");
        work.person_approves(again).await;
    }
    let refused = work.deploy().await;
    assert_eq!(
        refused.status, 422,
        "the gate is approved: {}",
        refused.detail
    );
}

/// With the setting an independent agent approves the review and the merge, recorded as an agent
/// with its role. Whoever asked for the gate, implements the project, recorded its branch, started
/// a run on it or executed one does not decide.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_independent_agent_role_approves_the_review_and_the_merge() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("independent").await;
    work.checks_passed().await;
    let fx = &work.fx;
    let pool = &fx.pg.super_pool;
    let dev: Uuid = work.dev.parse().expect("the development project's id");
    let (requester, _) = agent_account(&fx.pg, &fx.seeded, "requester-agent").await;
    let (implementer, _) = agent_account(&fx.pg, &fx.seeded, "implementer-agent").await;
    let (recorder, _) = agent_account(&fx.pg, &fx.seeded, "recorder-agent").await;
    let (starter, _) = agent_account(&fx.pg, &fx.seeded, "starter-agent").await;
    let (judge, _) = agent_account(&fx.pg, &fx.seeded, "judge-agent").await;

    sqlx::query(
        "UPDATE development_step SET recorded_by = $2
          WHERE development_project_id = $1 AND step = 'branch'",
    )
    .bind(dev)
    .bind(recorder)
    .execute(pool)
    .await
    .expect("the agent recorded the branch");
    let project: Uuid =
        sqlx::query_scalar("SELECT project_id FROM development_project WHERE id = $1")
            .bind(dev)
            .fetch_one(pool)
            .await
            .expect("the project");
    run_started_by(&fx.pg, &fx.seeded, project, starter).await;
    let builder = run_agent(&fx.pg, &fx.seeded, "autonomy.builder").await;
    run_executed_by(&fx.pg, &fx.seeded, project, &builder).await;

    for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE)] {
        role_chosen(&fx.pg, &fx.seeded, gate, "quality").await;
        let approval = work.gate(action).await;
        sqlx::query("UPDATE approval SET requested_by = $2 WHERE id = $1")
            .bind(approval)
            .bind(requester)
            .execute(pool)
            .await
            .expect("the agent asked for the gate");
        sqlx::query("UPDATE development_project SET implementer_id = $2 WHERE id = $1")
            .bind(dev)
            .bind(implementer)
            .execute(pool)
            .await
            .expect("the agent implements the project");
        for (who, agent, status) in [
            ("the requester", requester, 409),
            ("the implementer", implementer, 403),
            ("who recorded the branch", recorder, 403),
            ("who started a run", starter, 403),
            ("the agent a run executes as", builder.account, 403),
        ] {
            let what = format!("{gate}: {who}");
            let refused = work
                .agent_decides(agent, approval, "approve")
                .await
                .expect_err(&what);
            assert_eq!(refused.status, status, "{what}: {}", refused.detail);
            still_pending(&fx.pg, approval, &what).await;
        }
        work.agent_decides(judge, approval, "approve")
            .await
            .unwrap_or_else(|error| panic!("{gate}: {} — {}", error.code, error.detail));
        let rows = decision_rows(&fx.pg, approval).await;
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0]["approver_id"], judge.to_string(), "{gate}");
        assert_eq!(rows[0]["decided_by_kind"], "agent", "{gate}: {rows:?}");
        assert_eq!(rows[0]["via"]["agent_role"], "quality", "{gate}: {rows:?}");
        assert_eq!(rows[0]["via"]["agent_setting"]["gate"], gate, "{rows:?}");
    }
    work.merges().await;
}

/// An agent approves only while the record shows that every check passed on exactly the commit the
/// gate judges. Rejecting needs no such proof.
/// @verify=AUTONOMY.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_approves_only_when_all_checks_passed_on_the_judged_commit() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("checks").await;
    let fx = &work.fx;
    let (agent, _) = agent_account(&fx.pg, &fx.seeded, "role-agent").await;
    role_chosen(&fx.pg, &fx.seeded, REVIEW, "quality").await;
    let approval = work.gate(REVIEW_ACTION).await;
    let (head, other) = (work.head.as_str(), head_sha());
    for (what, pull_head, runs) in [
        ("no check ran", head, vec![]),
        (
            "the check passed on another commit",
            head,
            vec![passed(601, "checks", &other)],
        ),
        (
            "the check is still running",
            head,
            vec![check(501, "checks", head, "in_progress", None)],
        ),
        (
            "the check failed",
            head,
            vec![check(501, "checks", head, "completed", Some("failure"))],
        ),
        (
            "a check that is not required is still running",
            head,
            vec![
                passed(501, "checks", head),
                check(502, "image", head, "in_progress", None),
            ],
        ),
        (
            "a check that is not required failed",
            head,
            vec![
                passed(501, "checks", head),
                check(502, "image", head, "completed", Some("failure")),
            ],
        ),
        (
            "the pull request has a new head",
            other.as_str(),
            vec![passed(502, "image", head)],
        ),
    ] {
        work.sync(pull_head, runs).await;
        let refused = work
            .agent_decides(agent, approval, "approve")
            .await
            .expect_err(what);
        assert_eq!(refused.status, 409, "{what}: {}", refused.detail);
        assert_eq!(refused.code, "development_checks_not_proven", "{what}");
        still_pending(&fx.pg, approval, what).await;
    }
    work.agent_decides(agent, approval, "reject")
        .await
        .expect("an agent rejects without that proof");
    assert_eq!(gate_status(&fx.pg, approval).await, "rejected");

    work.sync(head, vec![]).await;
    let approval = work.gate(REVIEW_ACTION).await;
    work.agent_decides(agent, approval, "approve")
        .await
        .expect("every check passed on the head");
    assert_eq!(gate_status(&fx.pg, approval).await, "approved");
}

/// Both gates are given to an agent role, and the record does not prove the checks: one failed, or
/// the repository has no required checks configured, in an empty list or without a gate set. An agent
/// approves neither gate then, and a person decides both.
/// @verify=AUTONOMY.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_proven_checks_a_person_decides_the_review_and_the_merge() {
    let _serial = SERIAL.lock().await;
    let unconfigured = "the repository has no required checks configured";
    for (case, conclusion, change, reason) in [
        ("a check failed", "failure", None, "failed: checks"),
        (
            "an empty list of required checks",
            "success",
            Some("UPDATE dev_gate_set SET required_checks = '[]'::jsonb WHERE tenant_id = $1"),
            unconfigured,
        ),
        (
            "no gate set",
            "success",
            Some("DELETE FROM dev_gate_set WHERE tenant_id = $1"),
            unconfigured,
        ),
    ] {
        let work = Work::new("not-proven").await;
        let fx = &work.fx;
        let (agent, _) = agent_account(&fx.pg, &fx.seeded, "role-agent").await;
        let run = check(501, "checks", &work.head, "completed", Some(conclusion));
        work.sync(&work.head, vec![run]).await;
        if let Some(change) = change {
            let changed = sqlx::query(change)
                .bind(fx.seeded.tenant_id)
                .execute(&fx.pg.super_pool)
                .await
                .expect("change the repository's gate set");
            assert_eq!(changed.rows_affected(), 1, "{case}");
        }
        for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE)] {
            let what = format!("{gate}, {case}");
            role_chosen(&fx.pg, &fx.seeded, gate, "quality").await;
            let approval = work.gate(action).await;
            let refused = work
                .agent_decides(agent, approval, "approve")
                .await
                .expect_err(&what);
            assert_eq!(refused.status, 409, "{what}: {}", refused.detail);
            assert_eq!(refused.code, "development_checks_not_proven", "{what}");
            assert!(
                refused.detail.contains(reason),
                "{what}: {}",
                refused.detail
            );
            still_pending(&fx.pg, approval, &what).await;

            work.person_approves(approval).await;
            assert_eq!(gate_status(&fx.pg, approval).await, "approved", "{what}");
            let rows = decision_rows(&fx.pg, approval).await;
            assert_eq!(rows.len(), 1, "{what}: {rows:?}");
            assert_eq!(rows[0]["decided_by_kind"], "human", "{what}: {rows:?}");
        }
    }
}

/// An agent's approval carries the merge only while the tenant's setting gives the gate to its
/// role and the checks of the commit stand, on the record and on GitHub at that moment.
/// @verify=AUTONOMY.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_relies_on_an_agents_approval_while_the_setting_and_the_checks_stand() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("use").await;
    work.checks_passed().await;
    let fx = &work.fx;
    let (agent, _) = agent_account(&fx.pg, &fx.seeded, "role-agent").await;
    for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE)] {
        role_chosen(&fx.pg, &fx.seeded, gate, "quality").await;
        let approval = work.gate(action).await;
        work.agent_decides(agent, approval, "approve")
            .await
            .unwrap_or_else(|error| panic!("{gate}: {} — {}", error.code, error.detail));
    }

    for (gate, code) in [
        (REVIEW, "review_gate_pending"),
        (MERGE, "merge_gate_pending"),
    ] {
        for change in CHANGES_TO_THE_SETTING {
            change_the_setting(&fx.pg, &fx.seeded, gate, change).await;
            work.merge_refused(code, &format!("{gate}, {change}")).await;
        }
        restore_the_setting(&fx.pg, &fx.seeded, gate).await;
    }

    let failed = check(501, "checks", &work.head, "completed", Some("failure"));
    work.sync(&work.head, vec![failed]).await;
    work.merge_refused("review_gate_pending", "a check failed since")
        .await;
    work.sync(&head_sha(), vec![passed(501, "checks", &work.head)])
        .await;
    work.merge_refused("review_gate_pending", "the head moved since")
        .await;

    work.checks_passed().await;
    work.github_lists("failure");
    work.merge_refused("development_checks_not_proven", "GitHub has a failed check")
        .await;

    work.github_lists("success");
    work.merges().await;
}

/// The merge is where an agent's approvals of the review and the merge are used. Recording it needs
/// both to stand; once it is recorded, the later steps rely on that merge, also when the setting has
/// changed or a check of the commit failed since.
/// @verify=AUTONOMY.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn later_steps_rely_on_the_merge_that_an_agents_approvals_carried() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("later").await;
    work.checks_passed().await;
    let fx = &work.fx;
    let (agent, _) = agent_account(&fx.pg, &fx.seeded, "role-agent").await;
    let mut approvals = Vec::new();
    for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE)] {
        role_chosen(&fx.pg, &fx.seeded, gate, "quality").await;
        let approval = work.gate(action).await;
        work.agent_decides(agent, approval, "approve")
            .await
            .unwrap_or_else(|error| panic!("{gate}: {} — {}", error.code, error.detail));
        approvals.push((action, approval));
    }
    let merge_sha = work.merges().await;
    work.github_merged(&merge_sha, "success").await;

    for (gate, code) in [
        (REVIEW, "review_gate_pending"),
        (MERGE, "merge_gate_pending"),
    ] {
        for change in CHANGES_TO_THE_SETTING {
            let what = format!("the merge is not recorded yet, {gate}, {change}");
            change_the_setting(&fx.pg, &fx.seeded, gate, change).await;
            let refused = work.record_merge(&merge_sha).await.expect_err(&what);
            assert_eq!(refused.status, 409, "{what}: {}", refused.detail);
            assert_eq!(refused.code, code, "{what}: {}", refused.detail);
        }
        restore_the_setting(&fx.pg, &fx.seeded, gate).await;
    }

    work.merged(&merge_sha).await;
    work.github_merged(&merge_sha, "failure").await;
    let deploy = work.gate(DEPLOY).await;
    for gate in [REVIEW, MERGE] {
        for change in CHANGES_TO_THE_SETTING {
            change_the_setting(&fx.pg, &fx.seeded, gate, change).await;
            assert_eq!(work.gate(DEPLOY).await, deploy, "{gate}, {change}");
        }
    }
    for (action, approval) in approvals {
        assert_eq!(
            work.gate(action).await,
            approval,
            "{action}: no new decision"
        );
    }

    work.person_approves(deploy).await;
    work.deployed().await;
    // The close gets past its gates: it stops only where it asks GitHub, for which this call has no
    // token.
    let stopped = work.close().await;
    assert_eq!(
        stopped.code, "receipt_sources_unconfigured",
        "{}",
        stopped.detail
    );
}

/// The review, the merge and the deploy rest on decisions through an agent-operated account that are
/// stored as a person's, and the merge, the deploy and the live check are recorded. The close is
/// refused on each gate in turn and nothing recorded changes. The three gates can be requested again,
/// each after the one before it, and with a person's approval of each the close gets past them.
/// @verify=PERSON.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivered_project_closes_on_a_persons_new_approvals() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("delivered").await;
    let fx = &work.fx;
    let (operated, _) = agent_operated_approver(&fx.pg, &fx.seeded).await;
    let gates = [
        (REVIEW, REVIEW_ACTION, "review_gate_pending"),
        (MERGE, MERGE, "merge_gate_pending"),
        (DEPLOY, DEPLOY, ""),
    ];
    let mut earlier = Vec::new();
    for (gate, action, _) in gates {
        if gate == DEPLOY {
            work.merged(&head_sha()).await;
        }
        let approval = work.gate(action).await;
        work.person_approves(approval).await;
        earlier.push(approval);
    }
    work.deployed().await;
    let stored = sqlx::query(
        "UPDATE approval_decision SET approver_id = $2
          WHERE approval_id = ANY($1) AND decided_by_kind = 'human'",
    )
    .bind(&earlier)
    .bind(operated)
    .execute(&fx.pg.super_pool)
    .await
    .expect("the account's decisions, stored as a person's");
    assert_eq!(stored.rows_affected(), 3);
    let before = work.stored(&earlier).await;

    for (index, (gate, action, pending)) in gates.into_iter().enumerate() {
        let refused = work.close().await;
        assert_eq!(refused.status, 409, "{gate}: {}", refused.detail);
        assert_eq!(refused.code, "gate_not_approved", "{gate}");
        assert!(
            refused.detail.contains(&format!("the {gate} gate")),
            "{gate}: {}",
            refused.detail
        );
        assert_eq!(work.stored(&earlier).await, before, "{gate}");

        let again = work.gate(action).await;
        assert_ne!(again, earlier[index], "{gate}: a new gate");
        still_pending(&fx.pg, again, gate).await;
        if let Some((_, next, _)) = gates.get(index + 1) {
            let input = json!({"development_project_id": work.dev});
            let early = invoke(
                &fx.pg.runtime,
                registry(),
                fx.tenant,
                request(fx.implementer, next, input),
            )
            .await
            .expect_err("the next gate waits for this one");
            assert_eq!(early.code, pending, "{next}: {}", early.detail);
        }
        work.person_approves(again).await;
        let rows = decision_rows(&fx.pg, again).await;
        assert_eq!(rows.len(), 1, "{gate}: {rows:?}");
        assert_eq!(rows[0]["approver_id"], fx.reviewer.to_string(), "{gate}");
        assert_eq!(rows[0]["decided_by_kind"], "human", "{gate}: {rows:?}");
    }

    let stopped = work.close().await;
    assert_eq!(
        stopped.code, "receipt_sources_unconfigured",
        "past its gates: {}",
        stopped.detail
    );
    assert_eq!(work.stored(&earlier).await, before, "nothing recorded");
}

/// The tenant's earned auto-merge policy resolves the merge gate and carries the merge. Its
/// decision is known by the terms it records: the same row with a delegation is not one.
/// @verify=AUTONOMY.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_earned_auto_merge_policy_carries_the_merge() {
    let _serial = SERIAL.lock().await;
    let work = Work::new("auto").await;
    let fx = &work.fx;
    let review = work.gate(REVIEW_ACTION).await;
    work.person_approves(review).await;
    auto_policy(
        &fx.pg,
        &fx.seeded,
        MERGE,
        ApprovalRequirement::Required,
        SelfApproval::Forbidden,
    )
    .await;
    let approval = work.gate(MERGE).await;
    assert_eq!(gate_status(&fx.pg, approval).await, "approved");
    let rows = decision_rows(&fx.pg, approval).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["decided_by_kind"], "rule", "{rows:?}");

    let store_via = async |via: Value| {
        sqlx::query("UPDATE approval_decision SET via = $2 WHERE approval_id = $1")
            .bind(approval)
            .bind(via)
            .execute(&fx.pg.super_pool)
            .await
            .expect("store how the decision came in");
    };
    let mut delegated = rows[0]["via"].clone();
    delegated["delegation_ref"] = json!(Uuid::now_v7());
    store_via(delegated).await;
    work.merge_refused("merge_gate_pending", "a delegation")
        .await;

    store_via(rows[0]["via"].clone()).await;
    work.merges().await;
}

/// The work is a project that `who` started by `process_runs.start`, `projects.execute` or
/// `projects.create`. An agent that did decides neither its review nor its merge, and another agent
/// decides both; a person who did decides both.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_started_the_projects_work_decides_neither_review_nor_merge() {
    let _serial = SERIAL.lock().await;
    for (tag, by_an_agent) in [("started-agent", true), ("started-person", false)] {
        let work = Work::new(tag).await;
        work.checks_passed().await;
        let fx = &work.fx;
        store::seed::catalogue(&fx.pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&fx.pg).await;
        let (agent, _) = agent_account(&fx.pg, &fx.seeded, "starter-agent").await;
        let (judge, _) = agent_account(&fx.pg, &fx.seeded, "judge-agent").await;
        let (who, kind) = if by_an_agent {
            (agent, "agent")
        } else {
            (fx.reviewer, "user")
        };
        let started = started_by_the_default_routes(&fx.pg, &running, &fx.seeded, who, kind).await;
        for (route, project) in started {
            sqlx::query("UPDATE development_project SET project_id = $2 WHERE id = $1::uuid")
                .bind(&work.dev)
                .bind(project)
                .execute(&fx.pg.super_pool)
                .await
                .expect("the work belongs to the started project");
            for (gate, action) in [(REVIEW, REVIEW_ACTION), (MERGE, MERGE)] {
                role_chosen(&fx.pg, &fx.seeded, gate, "quality").await;
                let what = format!("{gate}, {route} by a {kind}");
                let approval = work.gate(action).await;
                if by_an_agent {
                    let refused = work
                        .agent_decides(who, approval, "approve")
                        .await
                        .expect_err(&what);
                    assert_eq!(refused.status, 403, "{what}: {}", refused.detail);
                    assert_eq!(refused.code, "implementer_cannot_decide", "{what}");
                    still_pending(&fx.pg, approval, &what).await;
                    work.agent_decides(judge, approval, "approve")
                        .await
                        .unwrap_or_else(|error| {
                            panic!("{what}: {} — {}", error.code, error.detail)
                        });
                } else {
                    work.person_approves(approval).await;
                }
                assert_eq!(gate_status(&fx.pg, approval).await, "approved", "{what}");
            }
            let run = run_of(&fx.pg, project).await;
            if by_an_agent {
                assert_eq!(starter_of(&fx.pg, run).await, Some(who), "{route}");
            }
        }
    }
}
