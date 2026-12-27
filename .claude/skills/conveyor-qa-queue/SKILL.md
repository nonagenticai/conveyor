---
name: conveyor-qa-queue
description: Work the conveyor programme board's Status=QA list — list delivered work packages awaiting verification (gh project item-list 2), act as the fresh verifier (never the builder), run the acceptance evidence and the Definition-of-done gate, return PASS or FAIL with the exact command and output, and record acceptance only on evidence. Use when starting a QA verifier session or dispatching conveyor-qa-verifier.
---

# conveyor-qa-queue

The queue is the `Status=QA` list on the programme board (`conveyor programme`, org project #2):
work packages delivered and awaiting verification/acceptance. The authority is
[ADR 0043](../../../docs/decisions/0043-work-package-pr-lineage.md) (acceptance requires the
merged work-package PR, its merge SHA and a passing receipt for every `@verify` scenario at that
SHA), [docs/plans/03-DELIVERY.md](../../../docs/plans/03-DELIVERY.md) (the DoD gate and separation
of duties), [the project board layout](../../../docs/plans/project-board-layout.md) and
[docs/plans/work-package-pr-lineage.md](../../../docs/plans/work-package-pr-lineage.md).

The verifier card is `conveyor-qa-verifier`; dispatch it for one queue item:
`dispatch conveyor-qa-verifier`. The DoD gate vocabulary is `issue-verify`, the delivery-item
standard is `bdd-delivery`, independent acceptance is `quality-manager`, the delivery row is
`delivery-unit`, and a hook refusal is `conveyor-refusals`.

## 1. List the queue

```bash
gh project item-list 2 --owner nonagenticai --query "status:QA" --format json --limit 500
```

The full read with the item fields the verifier needs:

```bash
gh project item-list 2 --owner nonagenticai --format json --limit 500 \
  --jq '.items[] | select(.status == "QA") | {item: .id, number: .content.number, title: .content.title, type: .content.type, labels: .labels, project: .project, tranche: .tranche, wp: .["work package"], state: .state, url: .content.url}'
```

The conveyor MCP surface (`mcp__conveyor__*`) exposes no action for this GitHub Projects v2 board
#2 — its boards.get action is a conveyor card board, not the programme board; read the queue with
`gh project item-list`. Do not invent a board action.

An item is a **work-package anchor** only when it is an `Issue` (`content.type`), carries the
`work-package` label and a `wp:<uuid>` label, and its `work package` field is that uuid. A
non-work-package item (a `unit` issue, a draft) on the QA list is a board-hygiene gap (owner
decision #4171): report it and skip it — never verify or accept it.

An empty list is an answer: say so and stop. Never invent work.

## 2. Order rule

Tranche/project order from the programme record (the unique authorised active tranche when one is
in force, then project-level `needs`, then project key), then the delivery PR number ascending.
`scripts/ci/sequencing.py` loads the record (`python3 scripts/ci/sequencing.py docs/design/data`
prints `sequencing_state`). One card is one work package; if the top item cannot be verified
(missing PR, missing evidence), report it and take the next.

## 3. Fresh verifier — separation of duties

The role that builds a gate's subject never certifies it (CLAUDE.md § Separation of duties):

- The verifier is a **fresh** session/agent that did not build the work package. If the card
  names the builder's session, or the delivery PR author is the caller, refuse: return `BLOCKED`
  naming the separation-of-duties refusal.
- The builder's own attestation is not acceptance evidence. Accept only an executed result at the
  exact head (the commands in §4) or a produced record from an allow-listed job at that head.
- Never write `owner`, `approved_by`, `SRO` or an approval row on the owner's behalf. The verifier
  records the verdict and the acceptance receipt on evidence; the human signs acceptance.

## 4. Run the acceptance evidence

Resolve the delivery PR first: the item's `Delivery PR` / `PR link`, the anchor's `## Claim`
block, or `gh pr list --state all --search "wp:<uuid>"`.

```bash
gh pr view <pr> --repo nonagenticai/conveyor \
  --json number,state,headRefOid,body,author,mergedAt,mergeCommit,files,closingIssuesReferences
gh issue view <anchor> --repo nonagenticai/conveyor --json number,state,labels,body
```

Then run, from the checkout at the PR head, recording each command, its exit and the SHA:

| Evidence | Command | What it proves |
|---|---|---|
| PR contract | `python3 scripts/ci/pr_contract.py --pr-body <pr-body> --issue-body <issue-body> --issue-number <n> --issue-created <YYYY-MM-DD>` | the PR body carries the story, Gherkin `@verify`, INVEST DoR and the per-scenario DoD for a `unit` issue's contract; exit 0 is the gate. A work-package anchor's four artefacts live on the PR body and are checked there by `scripts/ci/work_package_lineage.py` (`bdd_gaps`, `lineage_verdict`) |
| Issue contract | `python3 scripts/ci/board.py --repo nonagenticai/conveyor --contract <issue>` | the issue's `## Programme` / contract rows (the parser is `scripts/ci/issue_contract.py`); a `work-package` anchor is not a `unit` issue, so this reports "not a unit issue" — its four artefacts live on the PR body |
| Diff-scoped gate | `bash scripts/ci/gate-affected.sh` | the exact-sha gate at the PR head (stamp written on exit 0) |
| Scenario attestation | `python3 scripts/ci/scenario_attest.py --issue-body <anchor-body> --pr-body <pr-body> --head-sha <sha> --run-exec` | every `@verify` id has an executed result at the head; an absent, skipped or failed node is refused `unit_scenario_unverified` |
| Project acceptance | `python3 scripts/verify-project.py --project <KEY>` | the project's executable acceptance manifest; exit 0 is a green manifest and writes the receipt |
| Tranche exit | `python3 scripts/check-tranche-exit.py --tranche <n> --snapshot <dir> --expect-sha <sha>` | when the work package closes a project/tranche: every member is green and fresh at the head |
| Acceptance record | `python3 scripts/ci/work_package_lineage.py --record <snapshot> --acceptance <acceptance.json> --prs <prs.json> --receipts <receipts.json>` | the `work_package_acceptance/v1` record has no gaps (merged PR, merge SHA, a passing receipt per scenario at that SHA) |

The **DoD table** is the gate: one row per scenario `@verify` id with command -> result -> sha at
the PR head. A scenario with no row, or a row with no command/result/sha, is an open item.

## 5. Verdict and record — only on evidence

- **PASS** only when every acceptance command exited 0 at the exact head, the PR is merged at the
  named merge SHA, and the DoD table has one evidenced row per `@verify` id. Report
  `VERDICT: PASS`, the PR, the head SHA, the merge SHA, and each command -> exit -> output excerpt.
- **FAIL** when any command exited non-zero, a DoD row is missing or unfilled, or the evidence is
  missing, self-produced or from another SHA. Report `VERDICT: FAIL` with the exact command, its
  exit and the first error block (<=20 lines). Record no acceptance.
- On PASS, record the verdict comment on the anchor and PR, then record the acceptance receipt
  through the governed record write (read it back; never invent a row):
  ```bash
  python3 scripts/programme-record.py --action wbs.update \
    --input '{"id":"<wp-uuid>","status":"accepted","evidence":{"pr_number":<n>,"merge_sha":"<sha>","scenarios":{}}}' \
    --evidence <acceptance-evidence.json>
  ```
  and move the board item `Status` from `QA` to `Done`:
  ```bash
  gh project item-edit 2 --owner nonagenticai \
    --url "https://github.com/nonagenticai/conveyor/issues/<anchor>" \
    --field "Status" --value "Done"
  ```
- On FAIL, post the gaps as a comment on the anchor/PR and leave the item in `QA`; the builder
  reworks on the same work-package branch/PR (never a second branch or PR).

## 6. Escalation and refusal routes

| Situation | Verdict / route |
|---|---|
| the verifier is the builder, or the PR author is the caller | `BLOCKED` — separation of duties; hand to a fresh verifier |
| delivery PR missing or not merged | `BLOCKED` naming the PR state; never record acceptance |
| a DoD row is missing, unfilled, or its `Verify:` differs from the declared command | `FAIL` naming the row (`unit_scenario_rewritten` / `unit_scenario_unverified`) |
| a scenario's result is absent, skipped or failed at the head | `FAIL` naming the scenario id and the command output |
| acceptance evidence is the builder's own attestation | refuse to certify: `BLOCKED`; re-run the executed evidence |
| project acceptance manifest red (`scripts/verify-project.py` non-zero) | `FAIL` naming the failing check id |
| tranche exit gate red/stale (`scripts/check-tranche-exit.py`) | `FAIL` naming the member and the snapshot head mismatch |
| a hook or classifier refuses a command | `conveyor-refusals` names the sanctioned route |
| evidence needs more than the card budget or more than one work package | `NEEDS-SPLIT` naming the sub-tasks |

## Verify

```bash
test -f .claude/skills/conveyor-qa-queue/SKILL.md
gh project item-list 2 --owner nonagenticai --query "status:QA" --format json --limit 500
bash scripts/ci/tests/ready_qa_agents.sh readyqa.2
```
