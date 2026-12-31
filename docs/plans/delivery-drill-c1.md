---
document: delivery-drill-c1
title: C1 live delivery drill — the delivery executor on the deployed conveyor
version: 2
status: staged
category: delivery-plan
programme: conveyor buildout
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# C1 live delivery drill — the delivery executor on the deployed conveyor

The first **live** run of the `delivery` run executor (`crates/actions/src/executor/delivery.rs`,
ADR 0043 / ADR 0044; status overview 2026-12-27 §2.1 **C1**) on the deployed conveyor. The script
`scripts/delivery-drill.sh` is the state machine; this runbook is the order of steps, the
postcondition of each, the failure paths proved by the two failing work packages, and the
clean-up.

**What the chain does and does not do with code.** The conveyor has **no path that writes or
develops the work-package change**: `commits_create_file_changes`, `coding_workspaces.apply` and
the `coding_jobs` `github_op` exist but are not connected to a delivery run. The operator
**prepares the lane branch and pushes it** before the run; the delivery executor then **checks,
reviews and merges a prepared change** — it seeds a workspace from the development project's lane
(`ctx.lane`), runs the coding service's `check` and `test` jobs over the change under test, opens
the pull request, judges GitHub's required checks at the PR head, takes the two human gates and
squash-merges. Who authors the change (the design and George's choice) is a separate open
question, not what this drill proves.

Nothing here writes SQL: every step is an action through the operator transport
(`conveyor admin action invoke` in the worker pod) or, for the two human gates, the HTTP
`approvals.decide` route with a human user token (the admin CLI records `actor_kind=service`,
which the decision writer refuses `403 human_only_gate`; see the `conveyor-gate-approval` skill).

## 0. Preconditions (do not start until each holds)

1. **Deployment.** The image running on the cluster carries the merged C1 lane (#4338) **and the
   Batch A delivery-executor fixes** (`e4cfc7bb83`):
   - the `delivery` executor registered in `ExecutorRuntime::builtin`
     (`crates/actions/src/executor/mod.rs`: `.register(Box::new(delivery::DeliveryExecutor))`),
     so a bound run with `executor_kind: delivery` dispatches it;
   - the C1/C3 seed grants: the seeded `backend_engineer` job declares
     `executor_kind: delivery` and grants the five canonical ops the chain requires —
     `coding.workspace_create` (write), `coding.jobs_create` (write), `coding.jobs_get` (read),
     `github.pulls_create` (write), `github.pulls_merge` (write) — plus the surrounding
     `github.*` / `verify.command` grants (`seed/organisation.json`);
   - the GitHub credential and CI-verdict fixes: `development_projects.sync_github` reads check
     runs at the pull request's head sha through the repository's sealed credential
     (`repository_read_client` → `GitHub::with_credential`; a sealed GitHub App credential is
     never sent as a bearer token), and `development_projects.record_step` verifies the
     `pull_request` / `ci` / `merge` evidence against those synced facts;
   - the Batch A fixes: `development_projects.charter` creates a board in the same transaction;
     the workspace is seeded from the development project's lane (`ctx.lane`), not the base
     branch, so the check and test jobs run over the change under test; the workspace's
     `base_commit` is recorded and the PR head must equal it (`delivery_head_moved`); a lane ref
     the coding service cannot resolve fails `delivery_lane_missing` at step 1; a broken change
     fails the test job `delivery_test_failed` at step 5 before any PR.
2. **The seeded release on the live estate carries that anatomy.** The seed loader never
   overwrites an already-described active job and never re-publishes a release that exists
   (`crates/store/src/seed_organisation.rs`: `seed_owned_draft`; `release_exists`). If
   `preflight` reports the live `backend_engineer` release still says `executor_kind:
   internal_agent` or lacks one of the five grants, the operator updates the job definition
   (`job_catalogue.update` with the seed's `definition`, no status change) and publishes a new
   release (`job_releases.publish {job_id}`), then binds that release. `preflight` prints exactly
   this remedy.
3. **External coding service and GitHub gateway.** The worker pod reaches the `coding` service
   (`CONVEYOR_EXTERNAL_CODING_URL`) and its `POST /api/github` gateway, which owns the GitHub App
   installation credential, the repository allowlist and the default-branch guard; and the worker
   reaches the GitHub API (`CONVEYOR_GITHUB_API_BASE`, or public GitHub) for
   `development_projects.sync_github`.
4. **Operator transport.** `CONVEYOR_SSH_KEY`, `CONVEYOR_HOST`, `CONVEYOR_NAMESPACE` (default
   `conveyor`) and `CONVEYOR_DEPLOY` (default `deploy/conveyor-worker` — `run.execute` is driven
   by the worker). The approver token `APPROVER_TOKEN` (a human user token for
   `conveyor-approver`, minted per the `conveyor-gate-approval` skill; the HTTP route records
   `actor_kind=user`).
5. **GitHub repository — OWNER QUESTION (George).** The drill writes branches, pull requests and
   a squash merge on a real GitHub repository through the coding gateway. **A NEW GitHub
   repository needs George's yes first** (the gateway's repository allowlist and App installation
   must cover it; the gateway refuses public repositories and the default branch). Until that
   answer is yes, the fallback is an **existing repository the gateway already serves** (e.g.
   `nonagenticai/conveyor`) with the scratch branches `project/delivery-drill-pass` /
   `project/delivery-drill-fail-test` / `project/delivery-drill-fail-ci` (bases) and their lanes,
   and the repository's **existing** registered row and gate set: do not create a second
   registration for the same URL (`repositories.create` answers `409 UrlTaken`), and do not call
   `dev.gate_set_set` on it (a repository that already has development projects delivering
   through it refuses a service principal `403 gate_set_immutable`; read `dev.gate_set_get`
   instead and satisfy its required checks at the PR head).

   **The scratch repository's CI workflow structure the failure paths need.** One required check
   named `DRILL_CHECK` (e.g. `checks`) in the repository's `dev.gate_set`, run by one workflow
   job named `checks` that has **two separate steps**:
   - a **test step** that runs the test suite (the same suite the coding service's `test` job
     runs), and
   - a **lint/marker step** that fails independently of the test suite (e.g. a lint rule, or a
     marker check on a tracked file).

   **The scratch repository is a Rust crate.** The delivery executor's `coding_jobs.create` sends
   no `profile`, so the coding service runs its default profile, `rust`: the check job runs
   `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --doc`
   and `cargo nextest` over the workspace. The repository's root therefore carries `Cargo.toml`
   and `Cargo.lock` with a **library target** (`src/lib.rs` — the doctest step refuses a
   binary-only package with `no library targets found`) and at least one `#[test]` (a test step
   that executes zero tests is `unavailable`, not a pass). The CI test step runs the same suite
   (`cargo test --locked`).

   That lets the two failure scenarios be independent: the WP-fail-test lane breaks the test step
   (the coding test job fails, no PR), while the WP-fail-ci lane keeps the tests green and breaks
   only the lint/marker step (the coding test job passes, the PR opens, GitHub's `checks` check
   at the PR head goes red).
6. **Code facts the drill must respect** (all read from the tree at `origin/main` and the C1
   branch):
   - **A chartered development project now has a board (fixed in Batch A).**
     `development_projects.charter` calls `insert_board_from_template` in the same transaction as
     `insert_project_tx` and the development row (`e4cfc7bb83`,
     `crates/actions/src/development.rs`), the same helper `projects.create` uses. The delivery
     executor reads the card's board project (`run.project_id = board.project_id`) and looks up
     `development_project` by that id, so the work-package card must sit on a board **of the
     chartered project** — and the charter now creates exactly that board. The drill uses new
     scratch projects, so each gets a board. If `gates` still reads back `boards: []`, the
     deployed image lacks the Batch A charter fix.
   - **One chartered development project carries ONE work package.** `development_project` is
     one row per project (`development_project_one_per_project UNIQUE (tenant_id, project_id)`,
     `migrations/0068_development_project.sql:81`), and it names one branch. A reworked commit on that
     branch adds its own pull request and CI rows (`development_step_one_per_commit`,
     `migrations/0346_development_step_per_commit.sql`), but `development_projects.record_step`
     refuses another branch `409 step_already_recorded` (`record_step_tx`), which the
     executor turns into a failed run `delivery_action_refused` at position 7 (`branch`); and a
     second run on the same project hits `delivery_gate_conflict` at position 10 because
     `find_gate` finds the first run's gate for the project. **So the drill uses THREE scratch
     projects** — `delivery-drill-pass`, `delivery-drill-fail-test` and `delivery-drill-fail-ci`
     — each chartered, each with its own board, card, lane and base branch, all on the same
     registered repository and binding. (Each failure work package is a second work package on
     the *drill*, not on one development project.)
   - **The `delivery` card type is not seeded** in the production catalogue (`seed/catalogue.json`
     has no `delivery` card type). `is_work_package_card_tx` accepts a card of the `delivery`
     card type **or** a card linked to a `wbs_node` of kind `work_package`
     (`crates/store/src/work_package_spec.rs:373-394`). The drill therefore uses a seeded card
     type (`DRILL_CARD_TYPE`, default `development_feature_new`) and links each card to a
     `work_package` WBS node with `wbs.create {kind: "work_package", card_id}`; the card is
     created in the intake lane and never moved, so the C2 `cards.move` seam starts no process.
   - **The chain never writes or pushes code.** `github.pulls_create` names
     `head = development.lane`, and the workspace is seeded from the lane (`from: {kind: git,
     repo, ref: ctx.lane}`), not the base branch. The operator prepares the lane branch and
     pushes it before the run (step 4): a green commit for WP-pass; a commit that adds a failing
     test for WP-fail-test; a commit that keeps the tests green and breaks the lint/marker step
     for WP-fail-ci.

## 1. The scratch projects

Three scratch projects, one per work package, identical except for the key, the lane content and
the scenario.

| Thing | WP-pass | WP-fail-test | WP-fail-ci |
|---|---|---|---|
| Project key | `delivery-drill-pass` (`DRILL_KEY_PASS`) | `delivery-drill-fail-test` (`DRILL_KEY_FAIL_TEST`) | `delivery-drill-fail-ci` (`DRILL_KEY_FAIL_CI`) — a project key is a `Code` (lowercase letters, digits, `_`, `-`); the base branch is `project/<key>` |
| Project type | `development` (the charter's `project_type_code`) | same | same |
| `repo_url` | `https://github.com/<owner>/<repo>` (`DRILL_REPO`) | same | same |
| Base branch | `project/delivery-drill-pass` | `project/delivery-drill-fail-test` | `project/delivery-drill-fail-ci` |
| Development project | chartered on the same key: `repo`, lane `wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery` (`DRILL_LANE_PASS`), `implementer_id` = a tenant member (`DRILL_IMPLEMENTER_ID`), `acceptance_command`, `gate_set: ["review","merge","deploy"]` | lane `wp/DELIVERY-DRILL-FAIL-TEST-1d8b9fcb-delivery` (`DRILL_LANE_FAIL_TEST`), same repo / implementer / gate set | lane `wp/DELIVERY-DRILL-FAIL-CI-1d8b9fcb-delivery` (`DRILL_LANE_FAIL_CI`), same repo / implementer / gate set |
| Card | a work-package card on that project's board: stored INVEST spec (all six criteria met), Gherkin scenario `@verify=C1-PASS`, `scenario_keys: ["the-delivery-chain-delivers-a-passing-work-package"]` (the scenario-name slug, read back from `cards.spec_get`) | stored INVEST spec, `@verify=C1-FAIL-TEST`, `scenario_keys: ["a-failing-test-on-the-lane-stops-the-pull-request"]` | stored INVEST spec, `@verify=C1-FAIL-CI`, `scenario_keys: ["a-red-required-check-at-the-pull-request-head-stops-the-merge"]` |
| Lane head | one green commit ahead of the base that keeps the required check green | one commit ahead of the base that adds a failing test (the coding `test` job fails; the required check would also go red, but no PR is opened) | one commit ahead of the base that keeps the tests green and breaks the lint/marker step of the required check `DRILL_CHECK` |
| Repository registration | **shared**: the registered repository for `DRILL_REPO` with `credential_secret_id` = a sealed GitHub credential (`secrets.create` name `github.delivery-drill`) and a non-empty `required_checks` in its `dev.gate_set` (`dev.gate_set_set`, behind its own approved change gate) | shared | shared |
| Job binding | **shared**: on the seeded `backend_engineer` release (`executor_kind: delivery`), `capability_agent_id` + `capability_id` of the `development` capability, active only after a human decides its `job_binding` activation gate | shared | shared |

The workspace of each run is seeded from its own development project's **lane** (`ctx.lane`), the
change under test; its PR head is the same lane commit (the workspace's recorded `base_commit`).

## 2. The chain the executor runs (for reading the postconditions)

Fourteen `run_step` rows at attempt 1, positions 1–14 (`delivery.rs` STEP_* constants):

| # | action | what it does |
|---|---|---|
| 1 | `coding_workspaces.create` | workspace `from: {kind: git, repo, ref: <development lane>}`; the output records `base_commit` (the lane commit the workspace was made from); a lane ref the coding service cannot resolve (its `workspace_git_not_found` 404) fails the run `delivery_lane_missing` at step 1 — no jobs, no PR |
| 2 | `coding_jobs.create` | the implement leg: `kind: "check"` over the workspace (no `implement` kind exists in the coding service) |
| 3 | `coding_jobs.get` | poll of the check job; still `queued/running/pending` → retryable failure (queue backoff, 5 attempts); a failed terminal status → `delivery_implement_failed` at step 3 |
| 4 | `coding_jobs.create` | the test leg: `kind: "test"` over the same workspace (the change under test) |
| 5 | `coding_jobs.get` | poll of the test job; **carries the run's `scenario_keys` plan**; a non-`succeeded` terminal status fails the run `delivery_test_failed` at step 5 — no PR is created |
| 6 | `github.pulls_create` | PR from the development lane to `project/<KEY>` (`op: pulls_create`); the head sha must equal step 1's `base_commit` (tested code = merged code), else the run fails `delivery_head_moved` after step 6 — no record, no gate, no merge |
| 7 | `development_projects.record_step` | `branch` |
| 8 | `development_projects.record_step` | `pull_request` (syncs GitHub facts first, verifies against the synced PR) |
| 9 | `development_projects.record_step` | `ci` — GitHub's check runs **at the PR head sha**: every check run passed and every `dev.gate_set` required check present; a red required check fails the run `delivery_ci_red` at step 9 (PR open, unmerged); `run_id` is the Actions workflow run of the first required check (`check-run:<id>` otherwise) |
| 10 | `development_projects.review` | the human review gate (`kind: "development"`, run-linked): parks the run `waiting_approval` |
| 11 | `development_projects.merge_gate` | the human merge gate: parks again |
| 12 | `github.pulls_merge` | `op: pulls_merge`, `merge_method: "squash"`, `sha: <head_sha>` (pinned to the reviewed head) |
| 13 | `development_projects.record_step` | `merge` (syncs GitHub facts, verifies the merge sha) |
| 14 | `delivery.receipt` | the receipt (`kind: "delivery_receipt/v1"`), then the run finishes `succeeded` |

Typed refusals before any external call (no step written, run `failed`): `delivery_card_missing`,
`work_package_spec_missing`, `delivery_project_missing`, `delivery_repo_missing`,
`delivery_repo_mismatch`, `development_project_missing`, `delivery_grant_missing`,
`delivery_repository_unregistered`, `delivery_repository_credential_missing`,
`delivery_required_checks_missing`, `delivery_gate_conflict`.

Two refusals are observed after their step starts and fail the run before any gate or merge:
`delivery_lane_missing` (the coding service answered 404 for the lane ref at step 1) and
`delivery_head_moved` (the PR head is not the workspace's `base_commit` after step 6). The
failure classes are `delivery_implement_failed` (step 3), `delivery_test_failed` (step 5),
`delivery_ci_red` (step 9), `delivery_ci_stale`, `delivery_ci_missing`, and `delivery_step_failed`.

## 3. Ordered steps and postconditions

Each step is one subcommand of `scripts/delivery-drill.sh`; ids are kept in the state file
(`/tmp/delivery-drill.state`, `STATE`) so the steps run in separate invocations around the human
decisions.

### 3.1 `preflight` — read-only readiness

Reads `actions.describe` for the chain's actions; `job_catalogue.list {code: backend_engineer}`,
`job_releases.list {job_id}` and the newest published release's `release_snapshot.anatomy`
(executor kind + the five grants); `repositories.list` / `dev.gate_set_get` for `DRILL_REPO`.

**Postcondition:** every printed line is `PASS`. Any `FAIL` names the remedy: a missing grant →
`job_catalogue.update` + `job_releases.publish`; a missing repository → `prepare`; a missing
required check → `dev.gate_set_set` behind its change gate. (A replay of
`development_projects.charter` with the same key and charter returns the existing row; a
mismatched charter answers `409 charter_mismatch`.)

### 3.2 `prepare` — secret, repository, gate-set change request

`secrets.create {name: "github.delivery-drill", value: <credential>, scope: "tenant"}`;
`repositories.create {provider: "github", url: "https://github.com/<DRILL_REPO>", default_branch:
"main", credential_secret_id}`; `approvals.request {gate: "dev.gate_set_set", kind: "development",
action: "dev.gate_set_set", input: {repository_id, protected_paths: [], required_checks:
[DRILL_CHECK], auto_merge: false}, description}` — the gate's target is computed from the input
(`gate_set/<repository_id>`).

**Postcondition:** state holds `SECRET_ID`, `REPO_ID`, `GATESET_APPROVAL_ID`; the pending
`dev.gate_set_set` gate id is printed; the credential is never printed.

### 3.3 `gates` — the human setup decisions, charter, cards, specs, binding

1. A human decides the gate-set change (`approvals.decide` over HTTP, `APPROVER_TOKEN`); the run
   invokes `dev.gate_set_set` **with `--approval-id`** and the same input, then reads
   `dev.gate_set_get`. **Postcondition:** `configured: true`, `required_checks` contains
   `DRILL_CHECK`. This runs **before** the charters: `dev.gate_set_set` refuses a service
   principal `403 gate_set_immutable` once any development project delivers through the repository
   (`implementers_for_repository_tx` non-empty and `actor_kind != "user"`).
2. For **each** of `delivery-drill-pass`, `delivery-drill-fail-test` and
   `delivery-drill-fail-ci`: `development_projects.charter {title, key, repo, lane,
   implementer_id, acceptance_command, gate_set: ["review","merge","deploy"]}`; `projects.get
   {id: project_id}` for the board; `boards.get {id: board_id}` for the intake lane.
   **Postcondition:** each project key matches, `project_type_code` is `development`, `repo_url`
   equals the repository URL, the development project's `repo`/`lane`/`implementer_id` match, and
   the project has a board (the charter creates it in the same transaction; a read-back of
   `boards: []` means the deployed image lacks the Batch A charter fix and stops here).
3. For each project: `cards.create {board_id, list_id: intake, name, card_type_code:
   DRILL_CARD_TYPE}`; `wbs.create {project_id, kind: "work_package", card_id, title}` (the card's
   link that makes `is_work_package_card_tx` true); `cards.spec_put {card_id, story_*, feature:
   <Gherkin with @verify=C1-PASS / C1-FAIL-TEST / C1-FAIL-CI>, dor: <six criteria met>}`;
   `cards.spec_get` to read the scenario keys. **Postcondition:** each card's stored spec is
   version 1, its scenarios include its `@verify` key, and its DoR is ready (the `runs.create`
   gate).
4. `job_catalogue.list {code: backend_engineer}` → job; `job_releases.list {job_id}` → the newest
   published release whose anatomy declares `executor_kind: delivery` and the five grants;
   `capabilities.list` / `capability_agents.list` → the `development` capability and its active
   agent; `job_bindings.create {job_id, release_id, executor_kind: "delivery", capability_id,
   capability_agent_id}` → a **draft** binding and its `job_binding` activation gate (found in
   `approvals.list {status: "pending"}` by the binding id in `description`); a human decides it
   (HTTP); `job_bindings.get`. **Postcondition:** binding `status: "active"`, `executor_kind:
   "delivery"`, `release_hash` = the release's hash.

### 3.4 `lanes` — the scratch repository's branches (operator git, not an action)

Prints the exact commands for the scratch repository. **The operator prepares and pushes every
lane before any run** — the conveyor has no path that writes the change:
- create `project/delivery-drill-pass`, `project/delivery-drill-fail-test` and
  `project/delivery-drill-fail-ci` from `main` if absent (each project's PR base);
- WP-pass: branch `wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery` from
  `project/delivery-drill-pass`, add one commit that keeps the tests and the required check
  green, push the lane;
- WP-fail-test: branch `wp/DELIVERY-DRILL-FAIL-TEST-1d8b9fcb-delivery` from
  `project/delivery-drill-fail-test`, push one commit that **adds a failing test** — the coding
  service's `test` job over the lane fails (`delivery_test_failed` at step 5, no PR);
- WP-fail-ci: branch `wp/DELIVERY-DRILL-FAIL-CI-1d8b9fcb-delivery` from
  `project/delivery-drill-fail-ci`, push one commit that **keeps the tests green** and breaks the
  lint/marker step of the required check `DRILL_CHECK` — the coding `test` job passes, the PR
  opens, and GitHub's required check at the PR head goes red (`delivery_ci_red` at step 9).

The scratch repository's CI workflow must have the structure of §0.5: a required check named
`DRILL_CHECK` whose job has a test step and a separate lint/marker step, so the WP-fail-ci lane
can break the check while the tests pass.

**Postcondition:** all three base branches and all three lane branches answer on GitHub; the
required check `DRILL_CHECK` runs on pull requests to each base branch; the WP-fail-test lane's
test suite fails and the WP-fail-ci lane's test suite passes while its lint/marker step fails.

### 3.5 `pass-start` → `wait` → `approve` → `wait` → `approve` → `wait` — WP-pass

- `pass-start`: `runs.create {card_id: CARD_PASS, job_binding_id: BINDING_ID, scenario_keys:
  ["<the-delivery-chain-delivers-a-passing-work-package>"]}`. **Postcondition:** run id saved,
  status `queued`, a `run.execute` job enqueued (the worker drives `execute_run`; the run is
  never started by hand).
- `wait`: bounded poll of `runs.get` until `waiting_approval` / `succeeded` / `failed` /
  `cancelled`. **Postcondition (first park):** status `waiting_approval`; 10 steps written —
  positions 1–9 `succeeded`, position 10 `development_projects.review` `running`; step 1's input
  `from.ref` is the development lane and its output's `base_commit` equals the PR head sha; step
  5's `scenario_keys` is the pass scenario key; step 9's output is `{run_id, sha: <head_sha>,
  verdict: "green"}`; `approvals` on the run shows the pending review gate (`kind:
  "development"`, `gate: "development_projects.review"`).
- `approve`: finds the pending development gate on the run (`approvals.list {run_id}`) and decides
  `approve` over HTTP with the approver token. **Postcondition:** gate `approved`; the run is
  settled `running` and `run.execute` re-enqueued (`control/approvals.rs`, `kind == "development"`).
- `wait` (second): **postcondition (second park):** 11 steps — position 10 `succeeded`, position
  11 `development_projects.merge_gate` `running`; the pending merge gate on the run; no
  `github.pulls_merge` call before its approval.
- `approve` + `wait` (third): **postcondition (terminal):** status `succeeded`; 14 steps, all
  `succeeded`, actions in the order of §2; step 12 `github.pulls_merge` output carries the merge
  sha; step 13 `development_projects.record_step` (`merge`); step 14 `delivery.receipt` output:
  `kind: "delivery_receipt/v1"`, `run_id`, `card_id`, `project_key: "delivery-drill-pass"`,
  `development_project_id`, `repo`, `base: "project/delivery-drill-pass"`, `lane`, `workspace_id` =
  step 1's id, `implement_job_id` = step 2's id, `test_job_id` = step 4's id,
  `pull_request: {number, url, head_sha}` = step 6's, `review_approval_id` = step 10's
  `approval_id`, `merge_approval_id` = step 11's `approval_id` (the two distinct),
  `merge_sha` = step 12's `sha`, `work_package_spec_version: 1`, `scenario_keys` = the pass
  scenario key.
  `development_projects.get` steps are `["branch","pull_request","ci","merge"]`; the `ci` evidence
  has `verdict: "green"`, `sha` = head sha and its `github_fact.kind: "check_runs"`; the `merge`
  evidence has `merge_sha` and `github_fact.kind: "merge"`; the development project is **not**
  closed (the chain never runs `development_projects.close`).

### 3.6 The two failure scenarios

The triage asked for both: **the test step catches the failing change before a PR, and
separately a red check on GitHub blocks the merge.**

#### 3.6.1 `fail-test-start` → `wait` — WP-fail-test (`delivery_test_failed` at step 5)

- `fail-test-start`: `runs.create {card_id: CARD_FAIL_TEST, job_binding_id: BINDING_ID,
  scenario_keys: ["<a-failing-test-on-the-lane-stops-the-pull-request>"]}`; `wait` until terminal.

**The path the code reaches.** The workspace is seeded from the development lane
(`delivery.rs` step 1: `from: {kind: git, repo, ref: ctx.lane}`), so the coding `check` and `test`
jobs run over the lane's change. The WP-fail-test lane adds a failing test, so the test job ends
non-`succeeded` at step 5 → `refuse_run(..., STEP_TEST_POLL = 5, "delivery_test_failed", "the
test job <id> ended <status>")`. The chain never reaches step 6: **no pull request is opened**
(zero `github.pulls_create` calls).

**Postcondition (terminal):** status `failed`, `error_class: "delivery_test_failed"`; **5** steps
at attempt 1, positions 1–5: 1–4 `succeeded`, position 5 `coding_jobs.get` `failed` with output
`{error_class: "delivery_test_failed", detail: "the test job <id> ended failed"}` and
`scenario_keys: ["a-failing-test-on-the-lane-stops-the-pull-request"]`; **no** `github.pulls_create`
step, no pull request number or url, no position 6, no `github.pulls_merge`, no `merge` record,
no `delivery.receipt`, no merge sha; `development_projects.get` has **no** steps (no `branch`, no
`pull_request`, no `ci`, no `merge`); `approvals.list {run_id}` has no development gate.

#### 3.6.2 `fail-ci-start` → `wait` — WP-fail-ci (`delivery_ci_red` at step 9)

- `fail-ci-start`: `runs.create {card_id: CARD_FAIL_CI, job_binding_id: BINDING_ID,
  scenario_keys: ["<a-red-required-check-at-the-pull-request-head-stops-the-merge>"]}`; `wait`
  until terminal.

**The path the code reaches.** The WP-fail-ci lane keeps the tests green, so the coding `test`
job succeeds at step 5 and the pull request opens at step 6. CI is judged at that head sha by
`green_check` over the synced GitHub check runs (`head_checks` → `synced_ci_verdict` /
`required_checks_verdict`): the required check `DRILL_CHECK` (e.g. `checks`) is red at the head
because its lint/marker step fails while its test step passes → `HeadChecks::Red` →
`refuse_run(..., STEP_CI_RECORD = 9, "delivery_ci_red", "the GitHub checks at <sha> failed:
<names>")`. (A required check that never runs at the head is retried once, then
`delivery_ci_missing`; a head that moved is `delivery_ci_stale`; a failing check on the default
branch is not the PR head and proves nothing.)

**Postcondition (terminal):** status `failed`, `error_class: "delivery_ci_red"`; **9** steps at
attempt 1, positions 1–9: 1–8 `succeeded`, position 9 `development_projects.record_step` `failed`
with output `{error_class: "delivery_ci_red", detail: "the GitHub checks at <head_sha> failed:
<name>"}`; step 1's `from.ref` is the lane and its `base_commit` equals the PR head sha; **no**
position 10 (no review gate opened), no `github.pulls_merge`, no `merge` record, no
`delivery.receipt`, no merge sha; `development_projects.get` steps are
`["branch","pull_request"]` only (no `ci`, no `merge`); the `pull_request` step evidence's
`github_fact` says `merged: false`; `approvals.list {run_id}` has no development gate. The pull
request is open and **not merged**.

### 3.7 `assert` — the read-backs

Reads `runs.get` for all three runs, `development_projects.get` for all three development
projects, and `approvals.list {run_id}` for both failure runs; runs the three judges (pass,
fail-test, fail-ci); prints one `PASS`/`FAIL` line per assertion; exit 0 only when every line is
`PASS`. The fail-test judge asserts `error_class == "delivery_test_failed"` at step 5 with no
pull request (a run that failed `delivery_lane_missing`, `delivery_head_moved` or
`delivery_ci_red` FAILs it); the fail-ci judge asserts `error_class == "delivery_ci_red"` at
step 9 with the PR open and unmerged (a run that failed `delivery_test_failed` FAILs it).

### 3.8 `cleanup` — retire, delete, mark, remove state

1. `job_bindings.retire {id: BINDING_ID, version}` → **postcondition:** `job_bindings.get` status
   `retired`.
2. `repositories.delete` and `secrets.delete` are **destructive** and each needs its own approved
   gate (`approvals.request {gate: "<action>", kind: "action", action: "<action>", input: {id}}`,
   a human decides, then the gated invoke with `--approval-id` and `_version`). **Postcondition:**
   `repositories.list` has no `DRILL_REPO` row; `secrets.list` has no `github.delivery-drill`.
   On the existing-repository fallback the repository row is shared and is **not** deleted; only
   the secret created by the drill is.
3. `projects.update {id: PROJECT_ID, _version, meta: {"test_row": true, "delivery_drill": "C1"}}`
   for all three scratch projects — the public snapshot excludes `meta.test_row: true` rows
   (`store::snapshot::test_row_reason`). **Postcondition:** `projects.get` shows `meta.test_row:
   true` for all three.
4. The scratch **projects, cards, runs and WBS nodes stay**: they are the immutable record. The
   branch's `projects.archive` refuses a started project (`409 project_started`: it has runs,
   cards beyond the start card and WBS nodes), and `projects.close` needs the closure gate,
   published closure outputs and an approved deploy gate the chain does not run. Do not force
   either.
5. Operator git: close the open WP-fail-ci pull request (`gh pr close`; WP-fail-test opened
   none) and delete the scratch branches (`project/delivery-drill-pass`,
   `project/delivery-drill-fail-test`, `project/delivery-drill-fail-ci` and the three lanes) on
   the scratch repository.
6. Remove the state file (`rm -f "$STATE"`).

## 4. What can go wrong and the exact refusal

| Symptom (run `error_class`) | Cause | Route |
|---|---|---|
| `delivery_lane_missing` (step 1) | the lane ref does not exist on GitHub when the workspace is created (the operator did not push the lane) | push the lane branch before the run; re-run on a fresh scratch project |
| `delivery_head_moved` (after step 6) | the PR head is not the workspace's `base_commit`: the lane moved after the workspace was made | do not move the lane during a run; re-run on a fresh scratch project |
| `delivery_test_failed` (step 5) | the coding `test` job over the lane's change ended non-`succeeded` (a broken change or failing test on the lane) | expected for WP-fail-test; for WP-pass fix the lane |
| `delivery_ci_red` (step 9) | a required check at the PR head is red (GitHub's check runs) | expected for WP-fail-ci; for WP-pass make the required check green at the head |
| `delivery_ci_stale` | the PR head moved while CI was being judged | re-run on a fresh scratch project |
| `delivery_ci_missing` | a required check never ran at the PR head (retried once) | make the required check run on PRs to the base branch |
| `delivery_implement_failed` (step 3) | the coding `check` job ended non-`succeeded` | fix the lane's change |
| `delivery_grant_missing` | the release anatomy lacks one of the five grants | `preflight` names the missing op; update the job definition and publish a release (§0.2) |
| `delivery_repository_unregistered` | `DRILL_REPO` has no `repository` row | `prepare` |
| `delivery_repository_credential_missing` | the repository row has no `credential_secret_id` | `prepare` / `repositories.update` |
| `delivery_required_checks_missing` | the repository's `dev.gate_set` has empty `required_checks` | `dev.gate_set_set` behind its change gate (only before a development project delivers through the repo) |
| `delivery_project_missing` / `development_project_missing` | the card's board project has no development charter | charter on the same key, on the same project |
| `delivery_gate_conflict` | a gate of the same name is already pending for the project and not opened by this run | resolve or void the old gate first |
| `403 gate_set_immutable` on `dev.gate_set_set` | a development project already delivers through the repository and the caller is a service principal | set the gate set before chartering (new repo) or use the repository's existing gate set |
| `403 human_only_gate` on `approvals.decide` | decided through the admin CLI (`actor_kind=service`) | decide over HTTP with the approver user token |
| `403 implementer_cannot_decide` | the decider is the chartered project's `implementer_id` | use a distinct approver member |
| `403 approval_wrong_target` on `dev.gate_set_set` | the approval's `input` and the invoke's input disagree on `repository_id` vs `repo` | pass the same input shape to both |

## 5. What this drill proves — and does not

- Proves: the deployed worker dispatches the `delivery` executor for a bound run; the workspace
  is seeded from the development project's lane and the check and test jobs run over the change
  under test; the conveyor **checks, reviews and merges a prepared change** — a prepared green
  lane goes workspace → check → test → PR → branch/pull_request/ci records (CI from GitHub's check
  runs at the PR head) → review gate (parked) → human decide → merge gate (parked) → human decide
  → squash merge pinned to the head → merge record → `delivery.receipt` → `succeeded`; a prepared
  change that breaks the coding test job fails `delivery_test_failed` at step 5 with no PR
  created; separately, a prepared change that passes the test job but whose required check at
  the PR head is red fails `delivery_ci_red` at step 9 with the PR open and unmerged; a lane that
  moved after the workspace was made fails `delivery_head_moved` after step 6; a lane that was
  never pushed fails `delivery_lane_missing` at step 1.
- Does not prove: **that the conveyor develops or authors the change** — the operator prepares
  and pushes the lane branch; no path in the app writes the work-package change yet
  (`commits_create_file_changes`, `coding_workspaces.apply` and the `coding_jobs` `github_op`
  exist but are not connected to a delivery run), and the design and George's choice of
  authorship are pending; `development_projects.close` (the chain does not run
  rollback/deploy/live-verify); auto-merge (the merge gate is human); the `delivery` card type
  (the drill uses a seeded type + WBS link).
