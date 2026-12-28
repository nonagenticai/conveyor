---
document: delivery-drill-c1
title: C1 live delivery drill — the delivery executor on the deployed conveyor
version: 1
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
postcondition of each, the failure path proved by the failing-test work package, and the
clean-up.

Nothing here writes SQL: every step is an action through the operator transport
(`conveyor admin action invoke` in the worker pod) or, for the two human gates, the HTTP
`approvals.decide` route with a human user token (the admin CLI records `actor_kind=service`,
which the decision writer refuses `403 human_only_gate`; see the `conveyor-gate-approval` skill).

## 0. Preconditions (do not start until each holds)

1. **Deployment.** The image running on the cluster carries the merged C1 lane (#4338):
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
     `pull_request` / `ci` / `merge` evidence against those synced facts.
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
   `nonagenticai/conveyor`) with the scratch branches `project/DELIVERY-DRILL-PASS` /
   `project/DELIVERY-DRILL-FAIL` (bases) and their lanes,
   and the repository's **existing** registered row and gate set: do not create a second
   registration for the same URL (`repositories.create` answers `409 UrlTaken`), and do not call
   `dev.gate_set_set` on it (a repository that already has development projects delivering
   through it refuses a service principal `403 gate_set_immutable`; read `dev.gate_set_get`
   instead and satisfy its required checks at the PR head).
6. **Three code facts the drill must respect** (all read from the tree at `origin/main` and the
   C1 branch):
   - **A chartered development project has no board.** `development_projects.charter` calls
     `insert_project_tx` + `development::insert_tx` and never `insert_board_from_template`; no
     action creates a board for an existing project, and `projects.create` refuses an existing key
     (`development_projects.charter` on a key that exists without a charter answers `409
     project_exists_without_charter`). The delivery executor reads the card's board project
     (`run.project_id = board.project_id`) and looks up `development_project` by that id, so the
     work-package card must sit on a board **of the chartered project**. `prepare`/`gates` refuse
     with the read-back `boards: []` rather than half-running. Minimal fix: charter calls
     `insert_board_from_template(&mut *tx, &ctx, project.id, None)` after `insert_project_tx`
     (the same call `projects.create` makes at `crates/actions/src/board/projects.rs:417`), or a
     `boards.ensure` action.
   - **One chartered development project carries ONE work package.** `development_project` is
     one row per project (`development_project_one_per_project UNIQUE (tenant_id, project_id)`,
     `migrations/0068_development_project.sql:81`), and `development_step` is one immutable row
     per `(development_project_id, step)` (`development_step_one_per_step`,
     `0068_development_project.sql:109`). `development_projects.record_step` refuses a duplicate
     step `409 step_already_recorded` (`crates/store/src/development.rs:327-331`), which the
     executor turns into a failed run `delivery_action_refused` at position 7 (`branch`); and a
     second run on the same project hits `delivery_gate_conflict` at position 10 because
     `find_gate` finds the first run's gate for the project. **So the drill uses TWO scratch
     projects** — `DELIVERY-DRILL-PASS` and `DELIVERY-DRILL-FAIL` — each chartered, each with its
     own board, card, lane and base branch, both on the same registered repository and binding.
     (The failing-test work package is a second work package on the *drill*, not on one
     development project.)
   - **The `delivery` card type is not seeded** in the production catalogue (`seed/catalogue.json`
     has no `delivery` card type). `is_work_package_card_tx` accepts a card of the `delivery`
     card type **or** a card linked to a `wbs_node` of kind `work_package`
     (`crates/store/src/work_package_spec.rs:373-394`). The drill therefore uses a seeded card
     type (`DRILL_CARD_TYPE`, default `development_feature_new`) and links each card to a
     `work_package` WBS node with `wbs.create {kind: "work_package", card_id}`; the card is
     created in the intake lane and never moved, so the C2 `cards.move` seam starts no process.
   - **The chain never pushes code.** `github.pulls_create` names `head = development.lane`, and
     the workspace is seeded from `project/<KEY>`. The operator pushes the lane branch before the
     run (step 4): a green commit for WP-pass; a commit that adds a failing test for WP-fail.

## 1. The scratch projects

Two scratch projects, one per work package, identical except for the key and the lane content.

| Thing | WP-pass | WP-fail |
|---|---|---|
| Project key | `DELIVERY-DRILL-PASS` (`DRILL_KEY_PASS`) | `DELIVERY-DRILL-FAIL` (`DRILL_KEY_FAIL`) |
| Project type | `development` (the charter's `project_type_code`) | same |
| `repo_url` | `https://github.com/<owner>/<repo>` (`DRILL_REPO`) | same |
| Base branch | `project/DELIVERY-DRILL-PASS` | `project/DELIVERY-DRILL-FAIL` |
| Development project | chartered on the same key: `repo`, lane `wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery` (`DRILL_LANE_PASS`), `implementer_id` = a tenant member (`DRILL_IMPLEMENTER_ID`), `acceptance_command`, `gate_set: ["review","merge","deploy"]` | lane `wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery` (`DRILL_LANE_FAIL`), same repo / implementer / gate set |
| Card | a work-package card on that project's board: stored INVEST spec (all six criteria met), Gherkin scenario `@verify=C1-PASS`, `scenario_keys: ["the-delivery-chain-delivers-a-passing-work-package"]` (the scenario-name slug, read back from `cards.spec_get`) | stored INVEST spec, `@verify=C1-FAIL`, `scenario_keys: ["a-failing-test-on-the-lane-stops-the-merge"]` |
| Lane head | one green commit ahead of the base | one commit that adds a failing test ahead of the base |
| Repository registration | **shared**: the registered repository for `DRILL_REPO` with `credential_secret_id` = a sealed GitHub credential (`secrets.create` name `github.delivery-drill`) and a non-empty `required_checks` in its `dev.gate_set` (`dev.gate_set_set`, behind its own approved change gate) | shared |
| Job binding | **shared**: on the seeded `backend_engineer` release (`executor_kind: delivery`), `capability_agent_id` + `capability_id` of the `development` capability, active only after a human decides its `job_binding` activation gate | shared |

The workspace of each run is seeded from its own project's base branch (`project/<KEY>`), and its
PR head is its own lane.

## 2. The chain the executor runs (for reading the postconditions)

Fourteen `run_step` rows at attempt 1, positions 1–14 (`delivery.rs` STEP_* constants):

| # | action | what it does |
|---|---|---|
| 1 | `coding_workspaces.create` | workspace `from: {kind: git, repo, ref: project/<KEY>}` |
| 2 | `coding_jobs.create` | the implement leg: `kind: "check"` over the workspace (no `implement` kind exists in the coding service) |
| 3 | `coding_jobs.get` | poll of the check job; still `queued/running/pending` → retryable failure (queue backoff, 5 attempts) |
| 4 | `coding_jobs.create` | the test leg: `kind: "test"` over the same workspace |
| 5 | `coding_jobs.get` | poll of the test job; **carries the run's `scenario_keys` plan** |
| 6 | `github.pulls_create` | PR from the development lane to `project/<KEY>` (`op: pulls_create`) |
| 7 | `development_projects.record_step` | `branch` |
| 8 | `development_projects.record_step` | `pull_request` (syncs GitHub facts first, verifies against the synced PR) |
| 9 | `development_projects.record_step` | `ci` — GitHub's check runs **at the PR head sha**: every check run passed and every `dev.gate_set` required check present; `run_id` is the Actions workflow run of the first required check (`check-run:<id>` otherwise) |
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
2. For **each** of `DELIVERY-DRILL-PASS` and `DELIVERY-DRILL-FAIL`:
   `development_projects.charter {title, key, repo, lane, implementer_id, acceptance_command,
   gate_set: ["review","merge","deploy"]}`; `projects.get {id: project_id}` for the board;
   `boards.get {id: board_id}` for the intake lane. **Postcondition:** each project key matches,
   `project_type_code` is `development`, `repo_url` equals the repository URL, the development
   project's `repo`/`lane`/`implementer_id` match, and the project has a board (otherwise the
   board gap of §0.6 stops here with `boards: []`).
3. For each project: `cards.create {board_id, list_id: intake, name, card_type_code:
   DRILL_CARD_TYPE}`; `wbs.create {project_id, kind: "work_package", card_id, title}` (the card's
   link that makes `is_work_package_card_tx` true); `cards.spec_put {card_id, story_*, feature:
   <Gherkin with @verify=C1-PASS / C1-FAIL>, dor: <six criteria met>}`; `cards.spec_get` to read
   the scenario keys. **Postcondition:** each card's stored spec is version 1, its scenarios
   include its `@verify` key, and its DoR is ready (the `runs.create` gate).
4. `job_catalogue.list {code: backend_engineer}` → job; `job_releases.list {job_id}` → the newest
   published release whose anatomy declares `executor_kind: delivery` and the five grants;
   `capabilities.list` / `capability_agents.list` → the `development` capability and its active
   agent; `job_bindings.create {job_id, release_id, executor_kind: "delivery", capability_id,
   capability_agent_id}` → a **draft** binding and its `job_binding` activation gate (found in
   `approvals.list {status: "pending"}` by the binding id in `description`); a human decides it
   (HTTP); `job_bindings.get`. **Postcondition:** binding `status: "active"`, `executor_kind:
   "delivery"`, `release_hash` = the release's hash.

### 3.4 `lanes` — the scratch repository's branches (operator git, not an action)

Prints the exact commands for the scratch repository:
- create `project/DELIVERY-DRILL-PASS` and `project/DELIVERY-DRILL-FAIL` from `main` if absent
  (each project's workspace seed and PR base);
- WP-pass: branch `wp/DELIVERY-DRILL-PASS-1d8b9fcb-delivery` from
  `project/DELIVERY-DRILL-PASS`, add a commit that changes a file and keeps the required check
  green, push the lane;
- WP-fail: branch `wp/DELIVERY-DRILL-FAIL-1d8b9fcb-delivery` from `project/DELIVERY-DRILL-FAIL`,
  push one commit that adds a failing test (the required check goes red at that head).

**Postcondition:** both base branches and both lane branches answer on GitHub; the required check
runs on pull requests to each base branch.

### 3.5 `pass-start` → `wait` → `approve` → `wait` → `approve` → `wait` — WP-pass

- `pass-start`: `runs.create {card_id: CARD_PASS, job_binding_id: BINDING_ID, scenario_keys:
  ["<the-delivery-chain-delivers-a-passing-work-package>"]}`. **Postcondition:** run id saved,
  status `queued`, a `run.execute` job enqueued (the worker drives `execute_run`; the run is
  never started by hand).
- `wait`: bounded poll of `runs.get` until `waiting_approval` / `succeeded` / `failed` /
  `cancelled`. **Postcondition (first park):** status `waiting_approval`; 10 steps written —
  positions 1–9 `succeeded`, position 10 `development_projects.review` `running`; step 5's
  `scenario_keys` is the pass scenario key; step 9's output is `{run_id, sha: <head_sha>,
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
  `kind: "delivery_receipt/v1"`, `run_id`, `card_id`, `project_key: "DELIVERY-DRILL-PASS"`,
  `development_project_id`, `repo`, `base: "project/DELIVERY-DRILL-PASS"`, `lane`, `workspace_id` =
  step 1's id, `implement_job_id` = step 2's id, `test_job_id` = step 4's id,
  `pull_request: {number, url, head_sha}` = step 6's, `review_approval_id` = step 10's
  `approval_id`, `merge_approval_id` = step 11's `approval_id` (the two distinct),
  `merge_sha` = step 12's `sha`, `work_package_spec_version: 1`, `scenario_keys` = the pass
  scenario key.
  `development_projects.get` steps are `["branch","pull_request","ci","merge"]`; the `ci` evidence
  has `verdict: "green"`, `sha` = head sha and its `github_fact.kind: "check_runs"`; the `merge`
  evidence has `merge_sha` and `github_fact.kind: "merge"`; the development project is **not**
  closed (the chain never runs `development_projects.close`).

### 3.6 `fail-start` → `wait` — WP-fail (the failing-test work package)

- `fail-start`: `runs.create {card_id: CARD_FAIL, job_binding_id: BINDING_ID, scenario_keys:
  ["<a-failing-test-on-the-lane-stops-the-merge>"]}`; `wait` until terminal.

**The failure path the code reaches.** The workspace is seeded from `project/DELIVERY-DRILL-FAIL`
(`delivery.rs` step 1: `from: {kind: git, repo, ref: ctx.base}`, `base = project/<KEY>`), and the
coding `check` and `test` jobs run over that workspace (steps 2–5, `input.source = {kind:
workspace, id}`) — **not** over the lane branch. The pull request's head is the development lane
(step 6), and CI is judged at that head sha by `green_check` over the synced GitHub check runs
(`head_checks` → `synced_ci_verdict` / `required_checks_verdict`): a failing check run at the head
is `HeadChecks::Red` → `refuse_run(..., STEP_CI_RECORD = 9, "delivery_ci_red", "the GitHub checks
at <sha> failed: <names>")`.

So for a **lane branch carrying a failing test with a green base**, the run reaches **position 9**
and fails **`delivery_ci_red`**. `delivery_test_failed` is reached only at position 5
(`STEP_TEST_POLL`) when the coding service's `test` job ends non-`succeeded` — i.e. when the
workspace seeded from `project/<KEY>` itself fails (a red base, or a broken coding test runner);
it never fires from a failing test committed on the lane. (A required check that never runs at the
head is retried once, then `delivery_ci_missing`; a head that moved is `delivery_ci_stale`; a
failing check on the default branch is not the PR head and proves nothing.)

**Postcondition (terminal):** status `failed`, `error_class: "delivery_ci_red"`; **9** steps at
attempt 1, positions 1–9: 1–8 `succeeded`, position 9 `development_projects.record_step` `failed`
with output `{error_class: "delivery_ci_red", detail: "the GitHub checks at <head_sha> failed:
<name>"}`; **no** position 10 (no review gate opened), no `github.pulls_merge`, no `merge`
record, no `delivery.receipt`, no merge sha; `development_projects.get` steps are
`["branch","pull_request"]` only (no `ci`, no `merge`); the `pull_request` step evidence's
`github_fact` says `merged: false`; `approvals.list {run_id}` has no development gate. The pull
request is open and **not merged**.

### 3.7 `assert` — the read-backs

Reads `runs.get` for both runs, `development_projects.get` for both development projects, and
`approvals.list {run_id}` for both runs; runs the two judges (pass and fail); prints one
`PASS`/`FAIL` line per assertion; exit 0 only when every line is `PASS`. The judge for the fail
run also asserts `error_class == "delivery_ci_red"` (a run that failed `delivery_test_failed` is a
different, base-red scenario and FAILs this drill).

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
   for both scratch projects — the public snapshot excludes `meta.test_row: true` rows
   (`store::snapshot::test_row_reason`). **Postcondition:** `projects.get` shows `meta.test_row:
   true` for both.
4. The scratch **projects, cards, runs and WBS nodes stay**: they are the immutable record. The
   branch's `projects.archive` refuses a started project (`409 project_started`: it has runs,
   cards beyond the start card and WBS nodes), and `projects.close` needs the closure gate,
   published closure outputs and an approved deploy gate the chain does not run. Do not force
   either.
5. Operator git: close the open WP-fail pull request (`gh pr close`) and delete the scratch
   branches (`project/DELIVERY-DRILL-PASS`, `project/DELIVERY-DRILL-FAIL`, both lanes) on the
   scratch repository.
6. Remove the state file (`rm -f "$STATE"`).

## 4. What can go wrong and the exact refusal

| Symptom (run `error_class`) | Cause | Route |
|---|---|---|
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

- Proves: the deployed worker dispatches the `delivery` executor for a bound run; workspace →
  check → test → PR → branch/pull_request/ci records (CI from GitHub's check runs at the PR head)
  → review gate (parked) → human decide → merge gate (parked) → human decide → squash merge
  pinned to the head → merge record → `delivery.receipt` → `succeeded`; and that a red required
  check at the PR head fails the run `delivery_ci_red` at step 9 with the PR open and unmerged.
- Does not prove: in-repo implementation (the coding service's `check`/`test` jobs run over the
  workspace seeded from `project/<KEY>` and the chain never pushes to the lane);
  `development_projects.close` (the chain does not run rollback/deploy/live-verify); auto-merge
  (the merge gate is human); the `delivery` card type (the drill uses a seeded type + WBS link).
