---
document: delivery-authoring-step
title: Delivery authoring step — conveyor's own agent writes a work package's change
version: 1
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

1. Open a coding workspace from the package's branch.
2. Run the bound agent. It gets the package's story and acceptance scenarios, and six tools: list,
   read, search, symbols, impact and edit. They reach this workspace only.
3. Run lint, tests and code analysis on the exact revision the agent left.
4. All passed: commit the change to the package's branch, signed off, and close the workspace. The
   chain then opens its own workspace at that commit and starts its own checks.
5. Something failed: give the reports to the agent and start the next round in the same workspace.

Analysis covers structure, complexity and duplication in the changed files. Its findings go into
the pull request as a count. They do not stop the push, because the service does not yet say which
findings are new.

## What stops it

| Stop | What happens |
|---|---|
| Three rounds without a pass | `delivery_authoring_exhausted`; nothing is pushed |
| The spending limit of the release | the model call is refused and the run fails; nothing is pushed |
| Failing tests, or a test job that ran no test | never counts as written |
| An unclear package | the agent asks one question in plain words, the workspace closes and the run waits in the approvals inbox. The answer starts a clean round. After two answers a further question ends the run: `delivery_package_unclear` |
| A check that could not run | `delivery_check_unavailable`; not a pass |
| Somebody else pushed to the branch | `delivery_head_moved`; their commit is neither replaced nor adopted |

**No approval of its own work.** The agent has no tool that decides, opens or merges anything. It
acts under its own identity, which requests the review and merge gates, and the store refuses the
requester. An agent without its own identity may not write (`delivery_author_identity_missing`).

## Security

- Repository text, the specification, job reports and model output are data. They reach the model in
  one JSON document marked as data. The commit message contains no model text.
- The model sees no credential. The coding service holds the GitHub credential and makes the commit.
- The branch comes from the development project and must be `wp/<its project key>-…`. The workspace
  id is set by the executor, whatever the model sends.
- Refused paths: workflow, hook and agent-instruction files, `CODEOWNERS`, git's own files, and
  executable files and links, which the gateway cannot commit as they are.
- A change is at most 40 files, 256 KiB a file and 768 KiB in all.

## Crash and retry

Each step is recorded, and a retry skips what is recorded. The commit carries the run id and a
digest of its content, so a run that lost the answer to its push finds its commit and adopts it. The
run's rows say which workspaces it opened. Every way out closes them, and the next dispatch of a
cancelled run does too.

## The live rehearsal that would prove it

Not run. It needs an owner's go-ahead, because it changes live configuration and spends model money.

**Needs**

1. A private scratch repository with a small library, a test suite and one required check. It is
   registered in conveyor with its credential, and the coding service may reach it.
2. A scratch project with one specified card, for example "add a function that returns the median of
   a list, with tests". Its `project/<KEY>` and `wp/<KEY>-…` branches are pushed and hold no change.
3. An active agent with its own identity, `tools.call` and a write binding to the coding toolkit.
4. A scratch job release with the chain's grants, the authoring grants and a
   `limits.cost_budget_usd`. The owner chooses the model and the limit.
5. A reviewer who is not the agent, the implementer or the person who starts the run.

**Steps and what each must show**

1. Start the run. One new signed-off commit by the App is on the `wp/` branch, on top of the commit
   that was there. The run waits at the review gate with a pull request.
2. Try to approve as the agent: refused. Approve as the reviewer, twice (review, merge): the change
   is on `project/<KEY>` and the run has succeeded.
3. A second card that contradicts itself: the run waits on a question and pushes nothing. Answer it:
   the next round uses the answer.
4. A third card that no change can satisfy: the run ends `delivery_authoring_exhausted`, the branch
   is unchanged.
5. Restart the worker while a fourth run is writing: the branch gets one commit.
6. After every run: the coding service lists no open `author-` workspace, and the run's cost is
   recorded. Then retire the scratch release and binding.

## Known limits

- One package, one repository, one small change. A large package is refused, not split.
- The agent can write weak tests. The review gate and the repository's own checks are the control.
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
