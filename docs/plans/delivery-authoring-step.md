---
document: delivery-authoring-step
title: Delivery authoring step — conveyor's own agent writes a work package's change
version: 2
status: draft
category: delivery-plan
programme: conveyor buildout
owner: programme-manager
reviewer: SRO
review_date: 2027-01-31
---

# Delivery authoring step — conveyor's own agent writes a work package's change

A delivery run used to start from a branch somebody else had written and pushed
(`docs/plans/delivery-drill-c1.md`). This design adds the missing step: conveyor's agent writes the
change, and the existing chain checks, reviews and merges it. The issue is conveyor#4713; the code is
`crates/actions/src/executor/authoring.rs`. **It has not run live.**

## Where it sits

It is a phase of the existing `delivery` executor, before the chain's first step. It uses the same
run, the same `run_step` rows, the same external actions, the same agent loop and the same
approvals. There is no second runner, table or process.

A frozen release that enables `coding.workspace_apply` turns the phase on, and must then grant all
operations the phase needs. A release without that grant runs the chain exactly as before.

## One round

1. Open a coding workspace from the package's branch. Before the first round, count the tests that
   run and are skipped there.
2. Run the bound agent. It gets the package's story and acceptance scenarios, and six tools: list,
   read, search, symbols, impact and edit. They reach this workspace only.
3. Format the changed files, then run lint, tests and code analysis on that exact revision. The
   toolchain follows from the files at the repository's root; the chain's own jobs use the same one.
4. All passed: commit the change to the package's branch, signed off, and close the workspace. The
   chain then opens its own workspace at that commit and starts its own checks.
5. Something failed: give the reports to the agent and start the next round in the same workspace.

**What a pass means.** The job succeeded, none of its checks failed or ended with an error, and its
test report counts no failed test and at least one that ran. A report that contradicts the status is
a failure. The jobs run the change's own code, so this is the change speaking for itself: the pull
request says so and names the repository's own CI as the independent proof.

Analysis covers structure, complexity and duplication in the changed files. Its findings go into
the pull request as a count. They do not stop the push, because the service does not yet say which
findings are new. An analysis the language does not have is named in the pull request; it neither
fails the run nor uses up a round.

## What stops it

| Stop | What happens |
|---|---|
| Three rounds without a pass | `delivery_authoring_exhausted`; nothing is pushed |
| The spending limit of the release | before each model call the highest possible cost is worked out from the request's length and a cap on the answer. If that does not fit in what is left, the run ends: `delivery_budget_reached` |
| A model without a price | `delivery_model_unpriced`; also when a router answered from an unpriced model earlier in the run |
| A guarded file, or a build file the package does not name | `delivery_change_refused` |
| Tests removed, renamed or skipped, fewer that run or more that are skipped | `delivery_tests_weakened`, unless the package says `@removes-tests` |
| Failing tests, or a test job that ran no test | never counts as written |
| An unclear package | the agent asks one question in plain words, the workspace closes and the run waits in the approvals inbox. The answer starts a clean round. After two answers a further question ends the run: `delivery_package_unclear` |
| A check that could not run | `delivery_check_unavailable`; not a pass |
| Somebody else pushed to the branch | `delivery_head_moved`; their commit is neither replaced nor adopted |
| A coding service that cannot refuse a commit on a moved head | `delivery_push_unguarded`, before a workspace or a model call |

**No approval of its own work.** The agent has no tool that decides, opens or merges anything. It
acts under its own identity, which requests the review and merge gates, and the store refuses the
requester. An agent without its own identity may not write (`delivery_author_identity_missing`).
Who else may approve is the tenant's setting: with `approver_kind` set to `agent` for a gate,
another agent's identity may decide it. This step adds no rule of its own. The rule that two agents
are really different roles is conveyor#4717. A question is answered by a person for now; one
function (`may_answer`) decides that, so a tenant's setting can take over.

## Security

- Repository text, the specification, job reports and model output are data. They reach the model in
  one JSON document marked as data. The commit message contains no model text.
- The model sees no credential. The coding service holds the GitHub credential and makes the commit.
- The branch comes from the development project and must be `wp/<its project key>-…`. The workspace
  id is set by the executor, whatever the model sends.
- Always refused: CI, hooks, the configuration of test runners and linters, `scripts/ci`, agent
  instructions, `CODEOWNERS`, git's own files, and executable files and links, which the gateway
  cannot commit as they are.
- Build files (`Cargo.toml`, `build.rs`, `package.json`, `conftest.py`, `Makefile` and the like) are
  allowed only when the package names their full path. The pull request lists them.
- A change is at most 40 files, 256 KiB a file and 768 KiB in all.

## Crash and retry

Each step is recorded, and a retry skips what is recorded. A call that another dispatch still has
open is waited for, without spending an attempt.

The commit names the head it was built on. The coding service compares it with the branch and
answers `409` without writing when it moved; its answer repeats the head it compared, and an answer
without it is an error. After a `409` the run reads the branch again. The commit carries the run id
and a digest of its content, so a run that lost the answer to its push finds its commit and adopts
it; any other commit is somebody else's.

The run's rows say which workspaces it opened. Every way out closes them, and the next dispatch of a
cancelled run does too.

## The live rehearsal that would prove it

Not run. It needs an owner's go-ahead, because it changes live configuration and spends model money.

**Needs**

1. A private scratch repository in Rust with a small library, a test suite and one required check.
   It holds no secrets and has no self-hosted runner, because its CI runs code an agent wrote. It is
   registered in conveyor with its credential, and the coding service may reach it. The coding
   service names `commits_create_file_changes.expected_head_sha` in its capabilities.
2. A scratch project with one specified card, for example "add a function that returns the median of
   a list, with tests". Its `project/<KEY>` and `wp/<KEY>-…` branches are pushed and hold no change.
3. An active agent with its own identity, `tools.call` and a write binding to the coding toolkit.
4. A scratch job release with the chain's grants, the authoring grants and a
   `limits.cost_budget_usd`. The owner chooses the model, which has a price, and the limit.
5. A reviewer who is not the agent, the implementer or the person who starts the run.

**Steps and what each must show**

1. Start the run. One new signed-off commit by the App is on the `wp/` branch, on top of the commit
   that was there. The run waits at the review gate with a pull request
   that shows the test counts before and after.
2. Try to approve as the agent: refused. Approve as the reviewer, twice (review, merge): the change
   is on `project/<KEY>` and the run has succeeded.
3. A second card that contradicts itself: the run waits on a question and pushes nothing. Answer it:
   the next round uses the answer.
4. A third card that no change can satisfy: the run ends `delivery_authoring_exhausted`, the branch
   is unchanged.
5. Restart the worker twice: once while a run is writing, once during its push. The branch gets one
   commit each time.
6. Push a commit to the branch by hand after the checks started: the run ends `delivery_head_moved`
   and that commit is still the head.
7. A card that asks to drop a function together with its test, without `@removes-tests`: the run ends
   `delivery_tests_weakened`. With the word: the pull request names the removed test.
8. A release whose limit covers one call but not two: the run ends `delivery_budget_reached`, the
   recorded cost is below the limit and nothing is pushed.
9. After every run: the coding service lists no open `author-` workspace, and the run's cost is
   recorded. Then retire the scratch release and binding.

## Known limits

- One package, one repository, one small change. A large package is refused, not split.
- The agent can write weak tests, or empty a test that keeps its name. The counts do not show that;
  the review gate is the control.
- The test counts come from jobs that run the change's code.
- One toolchain is checked. The pull request names the others the repository shows.
- The limit covers recorded calls. A call whose answer was lost may have cost money that no record
  shows.
- A refused commit is reported with the coding service's error code and one short line of plain
  words. Addresses, paths, identifiers and anything about a secret are left out, so the line can
  miss the part that matters; conveyor's own log keeps
  the start of the answer.
- A crash between creating a workspace and recording it leaves one that the coding service's expiry
  removes.
- The person who started the run, or is its implementer, cannot answer its question: the existing
  separation rule applies to every gate.
- The sign-off names the account of the repository's credential. That must be the App the coding
  service commits as.

## Next slices

1. Stop the push on new analysis findings, once the service can compare with the base.
2. Prepare the live agent role, its binding and a release for the rehearsal.
3. Use the coding service's own commit and push, which keeps file modes.
4. Split a package that is too large before writing.
