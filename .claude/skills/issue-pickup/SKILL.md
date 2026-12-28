---
name: issue-pickup
description: Find truly unclaimed work, claim one GitHub issue, or resume a previous session's issue/PR without duplicating it. Use when starting work, receiving a TODO or handoff, before creating any branch, or when asked "what should I work on".
---

# issue-pickup

The authority is `docs/plans/03-DELIVERY.md`. The pushed branch is the lock; the label and
comment are the readable signal. **This repo's GitHub App token cannot assign issues**, so never
use `--add-assignee`. Load `bdd-delivery` before judging an issue ready: the story, Gherkin,
INVEST DoR and per-scenario DoD it defines are the contract this pickup gate enforces.

**Project PR lineage — owner direction 2026-12-28 (supersedes ADR 0043's work-package PR rule).**
New work is a **project = one PR**: the claim is the project's anchor issue (`work-package` label
+ `wp:<uuid>`), and the project's one PR carries its work packages as commits (or nested `task`
issues) — a work package is no longer its own PR. A `task` issue (`task` + `wp:<uuid>`) is never
claimed for its own branch or PR — it lands as a commit or nested sub-issue under the anchor.
Lanes in flight before 2026-12-27T00:00:00Z keep the legacy one-issue protocol below
(grandfathered; never re-branch or re-PR). The `wp/**` hooks and `preflight.yml` trigger are
wired by the gate-wiring lane (#3834); until then an anchor lane uses the transitional
`issue/<anchor>-<slug>` branch. See `docs/decisions/0043-work-package-pr-lineage.md`.

**Work-package PR lineage — owner direction 2026-12-27 (ADR 0043; superseded by the 2026-12-28
project PR rule above).** A work package is the anchor issue (`work-package` label +
`wp:<uuid>`), branch `wp/<project-key>-<wp8>-<slug>` (`wp8` = first 8 hex of the WBS work-package
UUID), many commits (tasks), and one PR closing the anchor and every task. Before creating a
`wp/` branch run
`python3 scripts/ci/work_package_claim.py --repo nonagenticai/conveyor --ref <branch>` (exit 0
ready): `block-unready-claim.py` runs that verdict on the branch creation and
`block-over-cap-lane.py` counts the branch as a lane. The `wp/**` hooks accept `wp/` branches and
PRs; the `wp/**` `preflight.yml` trigger lands with the CI-budget lane (#3832/#3837). See
`docs/decisions/0043-work-package-pr-lineage.md`.

## No argument — print the board

```bash
gh issue list --state open --label status:ready --json number,title,labels
gh issue list --state open --label status:claimed --json number,title,labels
gh issue list --state open --label work-package --json number,title,labels   # work-package anchors
gh pr list --state open --json number,headRefName,title
```

Do not list `status:blocked` or `status:not-ready` as claimable, and never claim a `task` issue
(`task` + `wp:<uuid>`) on its own — it belongs to its anchor's work package and never owns a
branch or PR. Default priority is issue-number order; a dependency
blocker overrides it. If the ready queue is empty, say so and stop — do not invent work.

For the full truth table (ready-with-branch, claimed-without-branch, PR-without-`Closes`,
open-issue-with-merged-PR, branch map), run the `/issue-sweep` skill. It is report-only; a label
the sweep flags is the owning session's to fix.

Before claiming, read the local shared worktrees too — GitHub cannot see unpushed lane work:
```bash
python3 scripts/ci/lane_truth.py --repo . --gh --check
```
It reports `status:ready` issues that already have local commits/claims, `claimed` issues with no
local branch, duplicate local work for one issue, and packages duplicating committed work. Join
the named worktree or resume the issue; never start a parallel branch for work it already finds.

## With issue N — four checks

```bash
gh issue view N --json state,labels,comments,closedByPullRequestsReferences
gh pr list --state all --search "#N"
git ls-remote --heads origin "issue/N-*"
git log origin/main --grep "#N" --oneline
```

For a work-package anchor (2026-12-27; label `work-package` + `wp:<uuid>`) also check the
project PR (one PR per project, owner direction 2026-12-28) and its branch, and treat any hit as
the same work package:

```bash
git ls-remote --heads origin "wp/*-<wp8>-*"
gh pr list --state all --search "wp:<uuid>"
```

All four empty → claim. Any non-empty → **resume**, never create a parallel branch. The issue's
`state` must be `OPEN`: a closed issue is finished — do not claim it; find the next unit.

The body's `## Claim` block is the fifth check: a body that names a branch and a HEAD is claimed,
even when the branch list looks empty (an adopted `lane/*`/`slice/*` branch never matches
`issue/N-*`).

### Definition-of-ready gate — before any claim

An issue that fails its DoR is not claimable; a claim on an unready brief is how a session re-derives
the plan inside a branch. Read the body and check:

```bash
gh issue view N --json body --jq .body > /tmp/issue-N.md
grep -E '^## (User story|References|Baseline|Current state|Parts and acceptance criteria|Dependencies|Definition of ready|Definition of done)' /tmp/issue-N.md
grep -c 'Scenario:' /tmp/issue-N.md        # at least one per `### P` part
grep -c '@verify=' /tmp/issue-N.md         # one per scenario; the id has no spaces
grep -c 'Verify:' /tmp/issue-N.md          # one per scenario: the exact command
grep -E '^`?Blocker: #[0-9]+' /tmp/issue-N.md  # present iff the label is status:blocked
python3 scripts/ci/board.py --repo <owner/name> --dor N  # Programme + INVEST/DoD; exit 1 names the gaps
```

- a blocker line must start the line (the template's placeholder is not a blocker); its number must
  be an issue, not a PR;
- exactly one `## User story`, all three clauses (`As a …`, `I want …`, `so that …`) non-blank; a
  unit is one story, never one per part;
- every `### P` part has ≥1 Gherkin `Scenario:` (`Given`/`When`/`Then`) with a `@verify=<id>` tag
  and a `Verify:` line; a scenario missing either is a draft, not acceptance;
- the six INVEST rows are present and each names **this issue's evidence**, never the template's
  generic phrase: Independent (no `blocked-by`, lands without another unit's files), Negotiable
  (outcome fixed, implementation settled at delivery), Valuable (the `so that` names a benefit or
  a named gap), Estimable (baseline and every file named), Small (one issue, one PR), Testable
  (every scenario carries `@verify`);
- the DoD table has one row per scenario key (its `@verify` id); a per-part table or a prose
  checklist is not the DoD;
- a `wp:<node-uuid>` label, if the issue delivers a work package, resolves to an open
  `work_package` node in the issue's project (the pack's `wpLabelProblems`); report, never guess;
- a unit created on/after 2026-12-22 is bound to the hierarchy (`03-DELIVERY.md` § Hierarchy
  binding): exactly one project-key label, Programme Tranche equal to the project's tranche,
  `wp:<uuid>` labels for the project's WBS work packages when it has them, milestone `T<n>` —
  `scripts/ci/issue_integrity.py --issue N --event edited` reports the gaps;
- the gate is `--dor N`: it exits 1 for a `unit` issue created on/after 2026-11-18 whose
  `## Programme` section is missing or has an empty field, and for one created on/after 2026-11-28
  whose DoR omits an INVEST criterion or restates the template, whose `## User story` is missing
  or not in `As a …, I want …, so that …` form, whose part has no `Scenario:`/`@verify`, or whose
  DoD has no row for a scenario id; #930 is exempt until it closes, and an earlier issue is
  exempt (forward-only);
- a `status:blocked` issue whose every `Blocker:` names a **closed** issue is a stale block, not a
  claimable one: run `python3 scripts/ci/board.py --repo <owner/name>` (apply mode) to release it,
  re-read the label, then claim. Never claim while the label is `status:blocked`;
- every path in References resolves (`git cat-file -e <ref>:<path>`); every `#N` resolves
  (`gh issue view N --json number,state`);
- the Dependencies table agrees with the label: `status:blocked` iff an open `blocked-by`; an
  `acceptance-blocked-by` alone is claimable (the live scenario waits; construction does not);
- any failure — a missing story, a part with no Gherkin scenario or `@verify`, a generic INVEST
  row, a DoD with no row for a scenario — → post the exact gaps as a comment and do not create a
  branch. Fix the body yourself if you are its author.

The first push's `preflight.yml` run is the compile loop, not a PR verdict — do not wait on it
before continuing the work.

### Claim

Work-package anchor (ADR 0043, new work): the branch is `wp/<project-key>-<wp8>-<slug>`, the
claim is pushed to the anchor issue, and the claim check is the work-package instrument:

```bash
python3 scripts/ci/work_package_claim.py --repo nonagenticai/conveyor \
  --ref wp/<project-key>-<wp8>-<slug> --json   # exit 0 ready; 1 names the gaps
git fetch origin
git worktree add -b wp/<project-key>-<wp8>-<slug> .worktrees/wp-<wp8> origin/main
git commit --allow-empty --signoff -m "claim: conveyor#<anchor> wp:<wp8> (nonce $(uuidgen))"
git push -u origin wp/<project-key>-<wp8>-<slug>
git ls-remote --heads origin refs/heads/wp/<project-key>-<wp8>-<slug>   # MUST equal HEAD
gh issue comment <anchor> --body 'Claimed. Branch `wp/<project-key>-<wp8>-<slug>` at `<sha>`.'
```

Legacy in-flight unit (grandfathered):

```bash
python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check N  # exit 0 admits; exit 1 refuses at the cap OR on the DoR gaps
git fetch origin
git worktree add -b issue/N-<slug> .worktrees/issue-N origin/main
git commit --allow-empty --signoff -m "claim: conveyor#N <slug> (nonce $(uuidgen))"
git push -u origin issue/N-<slug>
git ls-remote --heads origin refs/heads/issue/N-<slug>   # MUST equal git rev-parse HEAD
gh issue edit N --add-label status:claimed --remove-label status:ready
gh issue comment N --body 'Claimed. Branch `issue/N-<slug>` at `<sha>`.'
```

- **New work (owner direction 2026-12-28):** one project = one PR. Until the hooks are re-wired
  for the project PR, an anchor lane creates the transitional `issue/<anchor>-<slug>` branch with
  `wp:<uuid>` on the anchor (or the `wp/<project-key>-<wp8>-<slug>` branch); tasks are commits on
  that branch or nested sub-issues. The branch is the claim; the anchor's `## Claim` block names
  it.
- **New work (owner direction 2026-12-27, ADR 0043; superseded as its own PR by the 2026-12-28
  direction):** the work package is one branch
  `wp/<project-key>-<wp8>-<slug>` and one PR. The hooks accept `wp/` branches and PRs (the
  `wp/**` `preflight.yml` trigger lands with the CI-budget lane #3832/#3837 — until then push the
  branch and `gh workflow run preflight.yml --ref <branch>` for the compile loop); tasks are
  commits on that branch or nested sub-issues. The branch is the claim; the anchor's `## Claim`
  block names it.
- `--signoff` is not optional: `ci-public.yml` runs DCO 1.1 over every non-merge commit in the PR
  (`git rev-list --no-merges`) as step `id: dco` inside the `policy` job; it reaches the required
  `checks` context through `policy`, not as a standalone required context. An unsigned marker reds
  `policy` and therefore `checks`, failing the whole PR before a reviewer sees it — measured on
  conveyor#2022, whose claim commit was the only one missing the trailer.
- The claim-branch push (`issue/N-<slug>`) also triggers `preflight.yml` automatically (its `push`
  covers `issue/**`): that is the free compile/lint loop, not a required status and not the PR
  suite (`ci-public.yml` runs on `pull_request`, `merge_group` and `push: main`).
- The readiness verdict is read first: `--claim-check` refuses an unready unit with its gaps
  before it looks at the cap, and `.claude/hooks/block-unready-claim.py` denies the branch
  creation itself. Repair with `python3 scripts/ci/ready_repair.py --repo <owner/name> --issue N`
  (it prints the derived fixes and the human items); a deliberate exception is
  `DOR_OVERRIDE="reason"` and is logged.
- The nonce is load-bearing: identical marker commits can share a SHA and make the loser's push
  look successful.
- Write the `## Claim` block into the body in the same operation — branch, HEAD, session, updated,
  `Adopted-from: —` — and update its HEAD on every push. The block is the claim another session can
  read without cloning.
- If the remote SHA is not yours, you lost: fetch the branch and join. Never force-push.
- Refuse to create a branch in the shared root checkout. Work only in `.worktrees/issue-N`.
- **The WIP cap is checked at claim time.** A live `issue/<n>-*` branch or an open PR from one is
  the work in flight; a claimed issue with neither is a reservation. At the cap — the number
  `scripts/ci/wip.py` (`LANE_CAP`) and `block-over-cap-lane.py` enforce, never a literal number
  here — a new claim is refused. Run
  `python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check <n>` before creating the
  branch — exit 0 admits, exit 1 names the cap, the count and the lanes. Existing claims are
  honoured and a new claim waits until the count is below the cap. An over-cap claim proceeds only
  with an audited reason, `--override-reason "<why this lane is admitted>"`, recorded verbatim as
  `override: <reason>` in the claim comment. No push and no comment for 12 h → the board names the
  issue for `status:blocked` + a handoff; 24 h → a reaper candidate; 48 h → adoptable (see
  Adoption). The push is what claims the work.

### Resume a previous session's work

1. Read the issue body, then the latest `<!-- handoff -->` comment.
2. `gh issue view N --json closedByPullRequestsReferences` → the PR; read its body and
   `gh pr checks <pr>`.
3. `git fetch origin && git log --oneline origin/issue/N-* ^origin/main` (a work package anchor:
   `origin/wp/*-<wp8>-*`); work in a worktree.
4. Push to the **same** branch. Never create a second branch or PR for the same issue or work
   package (`duplicate_work_package_pr` / `task_pr_forbidden`).

When the claim is yours, the delivery half is `issue-deliver` — load it for the branch, PR and
merge mechanics; this card ends at the claim. The commit and push contract — the three sanctioned
push events, `scripts/ci/push-check.sh` before every delivery push, and the failure table — is
`conveyor-git`.

### Adoption — an in-flight branch or an abandoned claim

- **An issue that predates its branch** (`lane/*`, `slice/*`): record that branch in the `## Claim`
  block and work there. At ship time push its HEAD to a new `issue/N-<slug>` ref and open the PR
  from that: `block-duplicate-pr.py` refuses a PR from `slice/*`.
- **A work-package lane**: adopt the same project PR branch (`wp/...` or the transitional
  `issue/<anchor>-<slug>`); a task never gets its own branch.
- **A claimed issue with 48 h of silence** (no push to its branch and no comment on the issue): the
  claim is abandoned. Re-run the four checks, work on the **same** branch — never a parallel one,
  never a force-push — post a takeover comment naming the branch and HEAD, and set `Adopted-from`
  in the Claim block. No permission from the original session is needed; if it returns, it joins
  the branch.

## Never

- Create a branch before the issue exists.
- Claim a `status:blocked` or `status:not-ready` issue, or any issue that fails its Definition of
  ready. `status:not-ready` is written by the `issue-dor` workflow when the body does not meet the
  content contract; the comment on the issue names the gaps, and the label comes off by itself
  once the body is complete.
- Rename or force-push a live branch.
- End without a handoff comment if you stop before merge, and load `conveyor-lane-handoff` for the five-line form.
