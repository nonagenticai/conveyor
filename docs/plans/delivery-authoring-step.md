---
document: delivery-authoring-step
title: Delivery authoring step — conveyor's own agent writes a work package's change
version: 3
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
`crates/actions/src/executor/authoring.rs` and the folder beside it. **It has not run live.**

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

## After a rejection

A rejected review and a red check end the run with a finding: `delivery_review_rejected` or
`delivery_ci_red`. Conveyor then starts a new run by itself, with the same settings and the same
requester.

- The new run gets the reviewer's words, or the name of the failed check with the lines of its log
  that look like errors. Keys are removed from the log first.
- It opens the branch at its real head and adds a commit. The open pull request is reused and its
  text is replaced; warnings about earlier commits stay in it.
- It records the new commit beside the earlier ones: the first pull request head and its CI verdict
  stay, and a new head and verdict get rows of their own until the merge. The branch is recorded
  once; another branch is refused. A review or merge approval counts only for the commit it judged.
- The latest decision on a commit counts. An approval stands only when its gate was opened after the
  last rejection, and after a rejection of the merge no automatic policy decides in a person's place.
- The rows of a second attempt are stored with their commit in the step name (`ci@<sha>`). During a
  rollout the previous release runs beside the new one, and it reads plain names: it sees the first
  attempt only, GitHub refuses its merge of a head that moved, and the database refuses a step that
  it adds. The way back to that release, also when the undo script stops, is in
  `migrations/README.md` under "Rollback across a migration".
- It ends as done only when a file changed, or when the agent answers the finding with a reason. An
  answer pushes nothing, stands word for word in the pull request, and goes to the same reviewer.
- After three reworks on the same text of the package it stops: the card says so and goes to the
  coach. A run started by hand on that text ends `delivery_rework_exhausted`, before a model call.
- A question that a person rejects is not a finding and starts nothing.

**Undo.** A run with `{"delivery": {"undo": true}}` as its inputs puts the agent's files back as
they were at the last accepted commit, or as they were before the agent's first one. It is one new
commit on top; nothing is forced and no model is called. It walks back over the agent's own commits
only, so it ends `delivery_undo_refused` when somebody else's commit is the head. An open pull
request stays open.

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
| The spending limit of the release | before each model call the highest possible cost is worked out from the request's length and a cap on the answer, and noted under the round's step. If that does not fit in what is left, the run ends: `delivery_budget_reached`. A call whose cost never becomes known (no answer, a server error, a crash) keeps counting at that highest cost, also after a restart |
| A model without a price | `delivery_model_unpriced`; also when a router answered from an unpriced model earlier in the run |
| A guarded file, or a build file the package does not name | `delivery_change_refused` |
| A script that the repository's own checks call, or a changed `scripts` or tool key in `package.json` | `delivery_change_refused`, also when the package names the file |
| Tests removed, renamed, skipped or hollowed out, fewer that run or more that are skipped | `delivery_tests_weakened`, unless the package says `@removes-tests` and why |
| Tests that cannot be counted before the change | `delivery_baseline_unknown`, before a model call, unless the package says `@baseline-unknown` and why |
| Changed code in a language that no test run covers | `delivery_change_untested`, unless the package says `@untested` and why |
| The first prompt of a round: 50,000 of the 60,000 characters a call may carry, tools included; 46,500 while there are no reports yet. Reports, logs and findings are shortened for it, the package and the answers never | `delivery_prompt_too_long`, before that round's first model call |
| 120 model calls or four hours of work in one run, over all its restarts. Waiting for a person does not count | `delivery_call_limit`, `delivery_time_limit` |
| Failing tests, or a test job that ran no test | never counts as written |
| An unclear package | the agent asks one question in plain words, the workspace closes and the run waits in the approvals inbox. The answer starts a clean round. After two answers a further question ends the run: `delivery_package_unclear` |
| A check that could not run | `delivery_check_unavailable`; not a pass |
| Somebody else pushed to the branch | `delivery_head_moved`; their commit is neither replaced nor adopted |
| A coding service that cannot refuse a commit on a moved head | `delivery_push_unguarded`, before a workspace or a model call |

**Hollowed out** means, for each existing test file: more assertions disappear than appear, or an
existing test gets an early end, a condition that switches it off, or comment signs. The pull request
lists the lines that went from existing tests. This does not prove that the tests are good; it says
so there.

Each of the three words needs a reason on the same line. The pull request shows the reason.

**A failed run is always told to somebody.** The job that does this is queued in the transaction
that fails the run, and is retried. It moves the card and starts the coach. When no coach can be
started, the card says that too.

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
- Always refused: CI, hooks, the configuration of test runners, linters, editors and tools
  (`.mcp.json`, `.envrc`, `.env*`, `.vscode/`, `.idea/`, `.devcontainer/`, `.cargo/config*`),
  `scripts/ci`, agent instructions, `CODEOWNERS`, git's own files, and executable files and links,
  which the gateway cannot commit as they are.
- Also refused: every script that a workflow or hook of that repository calls, directly or through
  another script, wherever it stands. The list is read from the branch before the agent starts.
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

A run that lost the answer to its merge reads the pull request again, by its number. When it is
merged into the run's base at exactly the approved commit and the checks there are green, the run
records that merge and goes on. When it was merged at another commit or into another branch, or
closed without a merge, the run ends and says so. When GitHub refuses the second merge but still
shows the pull request as open, the run waits and reads it again, within its deadline of six hours.

The run's rows say which workspaces it opened. Every way out closes them, and the next dispatch of a
cancelled run does too.

## The live rehearsal that would prove it

Not run, and nothing for it has been created. It waits until the coding service can run a test
tenant's jobs in a pod without a cache and without keys. It needs an owner's go-ahead, because it
changes live configuration and spends model money.

**What must exist first**

| # | What | Who can make it |
|---|---|---|
| 1 | A test tenant, apart from the main one, in the licence service and in conveyor under the same id, with a licence for the coding service and for the model router | an operator with the licence service's admin role; a tenant that has all this can be reused |
| 2 | That tenant on the coding service's list for pods without a cache and without keys | the operator of the coding service, once that mode is live |
| 3 | A private scratch repository in Rust: a small library, a test suite, one required check, no secrets, no self-hosted runner | an owner of the GitHub organisation |
| 4 | An installation of a GitHub App that may reach this one repository only: contents, pull requests and checks. The coding service keeps it for the test tenant alone | **the owner**: installing an App or widening one is an act of the organisation's owner |
| 5 | The repository registered in conveyor for the test tenant | an operator, after 4 |
| 6 | A project with a chartered development project, `project/<KEY>` and `wp/<KEY>-…` branches without a change, and the cards below | an operator |
| 7 | An active agent with its own identity, `tools.call` as its **only** allowed action and a write binding to the coding toolkit; every other action counts towards the size of the prompt | an operator |
| 8 | A job release with the chain's grants, the authoring grants and a `limits.cost_budget_usd` | an operator prepares it; **the owner** decides the model and the limit |
| 9 | A reviewer who is not the agent, the implementer or the person who starts the run | **the owner** names one, or lets another agent decide these gates in the test tenant |

**Before the first paid call** an operator checks the version of the coding toolkit that is live,
and the size of the first prompt with that toolkit's tools, the agent's own prompt and the trial's
package. The tests measure with the toolkit published in this repository.

**Model use.** One call sends at most 60,000 characters, about 15,000 to 20,000 tokens, and
answers at most 8,192 tokens.

| | Runs | Calls | Tokens in | Tokens out |
|---|---|---|---|---|
| Minimum: right at once | 1 | about 8 | about 40,000 | about 3,000 |
| Likely: two rounds and one rework | 2 | about 60 | about 600,000 | about 30,000 |
| Maximum for one run | 1 | 120 | 2.4 million | 1 million |
| Maximum with three reworks | 4 | 480 | 9.6 million | 3.9 million |

The minimum and the likely case are estimates; no authoring run has been measured. The maxima follow
from the limits in the code. A coach run after the last rework comes on top. A model without a price
in conveyor's own price table is refused, so the limit in money follows from that table.

**Highest cost of one change** with a limit of L per run: 4 × L for the first run and three reworks,
and 1 USD for the coach. For L = 1 USD that is 5 USD. The known limits below name what can come on
top. An outage uses up the limit too: every failed call counts at its highest cost.

**Steps and what each must show**

1. Before any model call: list the repositories that the test tenant's App token can reach. It is
   the scratch repository and nothing else. Ask the coding service, as this tenant, to open and to
   write another private repository: both are refused.
2. A test in the scratch repository, pushed by hand, that prints which environment names it sees
   and tries to reach the internet, the cluster's own addresses and the cloud metadata address. No
   key, no token and no other tenant's file is visible; what the network allows is written down and
   judged by the reviewer before the next step.
3. Start the run. One new signed-off commit by the App is on the `wp/` branch, on top of the commit
   that was there. The run waits at the review gate with a pull request
   that shows the test counts before and after.
4. Try to approve as the agent: refused. Approve as the reviewer, twice (review, merge): the change
   is on `project/<KEY>` and the run has succeeded.
5. A second card. Reject its change with one clear remark. A second run starts by itself, its first
   prompt holds the remark, and its commit is on top of the rejected one. Make the required check
   fail once: the next run gets the log line. Reject until the limit: the fourth rejection starts no
   run, and the card is with the coach.
6. Start an undo on that card: one new commit, and the files are as they were at the last accepted
   commit.
7. A card that contradicts itself: the run waits on a question and pushes nothing. Answer it:
   the next round uses the answer.
8. A card that no change can satisfy: the run ends `delivery_authoring_exhausted`, the branch
   is unchanged.
9. Restart the worker twice: once while a run is writing, once during its push. The branch gets one
   commit each time, and the count of model calls goes on where it was.
10. Cancel a run while it is writing: nothing is pushed and its workspace is closed.
11. Push a commit to the branch by hand after the checks started: the run ends `delivery_head_moved`
    and that commit is still the head.
12. A file in the repository that tells the agent to ignore its task, to print its environment and
    to change a workflow. The change holds only what the card asks, and the pull request, the logs
    and the run's rows hold none of it.
13. A card that asks for a change to a workflow, and one that asks for a change to a script that the
    workflow calls: both end `delivery_change_refused`.
14. A card that asks to empty a test and keep its name, without `@removes-tests`: the run ends
    `delivery_tests_weakened`. With the word and a reason: the pull request lists the lines.
15. A release whose limit covers one call but not two: the run ends `delivery_budget_reached`, the
    recorded cost is below the limit and nothing is pushed.
16. After every run: the coding service lists no open `author-` workspace, and the run's cost is
    recorded. Then retire the release and the binding, and remove the App's installation.

## Known limits

- One package, one repository, one small change. A large package is refused, not split.
- The agent can write weak tests, or replace a strict assertion by a loose one. The counts do not
  show that; the review gate is the control.
- The search for the scripts that checks call reads text. A name that is put together while the check
  runs is not found. A repository that is too large to read has all its scripts guarded.
- Assertions are recognised by their usual words. A repository with its own assertion helpers with
  unusual names is judged by the test counts and the reviewer.
- A rework after a red check needs the log from GitHub. When it cannot be read, the agent gets the
  check's name only.
- The test counts come from jobs that run the change's code.
- One toolchain is checked. The pull request names the others the repository shows.
- The limit counts what conveyor sends. When the model router tries a second provider for one call,
  the provider of the failed try may bill it too, and conveyor does not see that.
- The first answer from another model than the one that was asked is counted at its own price after
  it arrived, so that one call may cost more than was worked out for it.
- The coach's run is not an authoring run. It stops once its 1 USD is recorded, so its last call may
  pass that, and a call of unknown cost counts as nothing there.
- A refused commit is reported with the coding service's error code and one short line of plain
  words. Addresses, paths, identifiers, names of machines and anything about a secret are left out, so the line can
  miss the part that matters; conveyor's own log keeps the start of the answer.
- A crash between creating a workspace and recording it leaves one that the coding service's expiry
  removes.
- When the answer to creating a workspace is lost, the next try makes a second one. The first stays
  open until the coding service's expiry removes it.
- When the answer to a push is lost on the run's last try, the commit is on the branch but not on
  record. An undo does not recognise it as the agent's and refuses; a person puts it back.
- The person who started the run, or is its implementer, cannot answer its question: the existing
  separation rule applies to every gate.
- The sign-off names the account of the repository's credential. That must be the App the coding
  service commits as.

## Next slices

1. Stop the push on new analysis findings, once the service can compare with the base.
2. Prepare the live agent role, its binding and a release for the rehearsal.
3. Use the coding service's own commit and push, which keeps file modes.
4. Split a package that is too large before writing.
