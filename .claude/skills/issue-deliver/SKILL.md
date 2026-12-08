---
name: issue-deliver
description: Deliver exactly one claimed GitHub issue as one PR — local gate first, evidence in the PR, no draft, no CI probing, one merge, handoff on stop. Use after claiming an issue, when continuing its branch, or when asked to finish/merge a PR.
---

# issue-deliver

The authority is `docs/plans/03-DELIVERY.md`. One issue = one branch = exactly one PR. Load
`bdd-delivery` before the PR: the body carries the story and Gherkin, and the scenario evidence
table has one row per `@verify` at the PR head; the DoD is not done until every row has evidence.

## Steps

1. **Read the issue** — acceptance commands, scope, blockers, and the latest `<!-- handoff -->`
   comment. If the issue is `status:blocked`, stop and name the blocker — and confirm it is an
   owned, dated register row (or a coach card), with the PMO opening one when it is absent; a
   blocker with no owner and no `review_at` is not managed.
2. **Work only in the issue's worktree** (`.worktrees/issue-N`). Never commit in the shared root
   checkout. Commits are free; branch pushes run no CI (the workflow triggers on `pull_request`
   and `push: main` only). Use `~/.claude/scripts/commit-with-retry.sh "msg"`; never
   `--no-verify` or `SKIP=`.
3. **Run the declared gate at the exact head**:
   - Rust: `cargo fmt --all -- --check` and `cargo metadata --locked --format-version 1`; the
     compile verdict is the repo's GitHub preflight (`gh workflow run preflight.yml --ref
     <branch>`), and the PR's CI is the final gate.
   - Any code diff: `bash scripts/ci/gate-affected.sh` — the diff-scoped shard. It runs clippy
     `--all-targets` on the affected crates, the affected crates' **tests** through
     `cargo-guard.py`, a changed constant's old value across the tests that still expect it, the
     migration version collision against `origin/main`, the **migration-ledger name check**, and
     the stale-rlib retry. It also **refuses a branch that does not include `origin/main`** (CI
     checks the merge ref) and runs the **design-pack data checks** from
     `scripts/ci/design-pack.sh` — the same list CI's design-pack job runs. **The PR opens only
     when this exits 0.** `gate.sh` remains the full gate. The browser surfaces are
     `bash scripts/ci/design-pack.sh --surfaces`; they need the pinned playwright installed in
     the checkout (`npm install --prefix "$PWD" --no-save --no-package-lock playwright@1.62.1`),
     and CI always runs them.
   - Docs/skills: `git diff --check` + every relative Markdown link resolves; run
     `python3 scripts/check-skills.py --check` when a skill changed.
   Paste command, result and SHA. **No PR until green.**
4. **One issue is one branch and exactly one PR.** A live `issue/<n>-*` branch or an open PR from
   one is the work in flight; a claimed issue with neither is a reservation. The claim is gated by
   the WIP cap — four active lanes at claim time, checked by
   `python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check <n>`. An over-cap claim
   proceeds only with an audited `--override-reason "<why>"` recorded in the claim comment;
   existing claims are honoured, and new claims wait until the count is below four. The owner
   withdrew the earlier four-lane limit on 2026-11-29 and asked for a WIP cap on 2026-12-07.
   Never open a second PR for the same issue, and never a draft PR to probe CI.
5. **Open exactly one non-draft PR**:
   ```bash
   gh pr create --base main --head issue/N-<slug> \
     --title "#N <issue title>" --body-file -
   ```
   Body: `Closes #N`, What, Why/source, the issue's story and Gherkin, the six INVEST rows, the
   per-scenario DoD with one evidence row per `@verify` id, acceptance evidence (command → result
   → sha), Resume, Risks — the shape in `.github/pull_request_template.md`. The required `checks`
   context runs `scripts/ci/pr_contract.py` over the body and the linked issue; a missing scenario
   or an unfilled evidence cell fails the PR, so copy the artefacts from the issue verbatim. Before
   `gh pr create`, run the same check on the body file:
   `python3 scripts/ci/pr_contract.py --pr-body <body-file> --issue-body <issue-body-file> --issue-number N --issue-created YYYY-MM-DD`;
   exit 0 is the gate. It reads the PR's natural heading suffixes and DoR table. Never a draft,
   never a second PR, never a push "to see CI".
6. **CI**: one run should follow (the budget is two: the PR run and the merge run). A docs-only PR
   is the ~1-minute path — checks and build skipped; its **merge run is still a full suite until
   #32**. Red → **run that exact failing test locally through `cargo-guard.py` first**, fix, then
   push the same branch (a second run is legitimate). Never push a fix for a red test you have not
   run. Red twice → `status:blocked`, a plain `Blocker: #N` line in the issue body, **and an
   owned, dated register row or coach card** (the PMO opens it) — then the handoff; stop pushing. Before blaming the PR, check
   `main`: if main is red on the same job, this issue is the messenger — record it, do not "fix"
   someone else's red.
7. **Definition-of-done gate — before merge.** Verify against the PR head sha:
   - every scenario key (its `@verify` id) in the issue maps to a row in the PR's evidence table
     with the command, its result and the sha; a scenario with no row, or a row with no
     command → result → sha, is an open DoD item;
   - the gate passed at that exact sha;
   - the six INVEST rows still hold at the PR head: no new `blocked-by`, the diff stays inside the
     unit's files (Independent), the story's `so that` is what the PR delivers (Valuable), and
     every scenario ran (Testable) — one issue, one PR (Small);
   - the tests named per scenario exist and ran; none skipped;
   - the issue's docs/migrations/lock DoD items are handled; a PR touching `migrations/**`
     regenerated `docs/design/architecture/data-entities.json` and the ERD (`python3
     scripts/check-data-architecture.py --write`), an architecture change links its ADM artefact,
     and the `delivery-governance` context is green — a schema change without the catalogue is not
     done;
   - a unit that delivers a WBS work package keeps its `wp:<node-uuid>` label through the merge;
     never replace it with a `meta.wbs_issues` map;
   - every CARRIED-BY-#9 part was re-checked on merged main (or is explicitly deferred to the
     post-train sweep, named in the PR);
   - a deployment-gated/live scenario or an end-to-end acceptance part carries an independent
     verdict (`quality-manager` → `validator-deep` or `aa-pr-auditor`), never the builder's own
     evidence; a governance-artefact part checks its owning role skill's refusal conditions;
   - the issue's Definition-of-done checklist is satisfied.
   A green CI check is not the DoD. If an item cannot be met, do not merge: post the handoff naming
   the gap.
8. **Merge and verify.** Prefer a merge commit. Verify the PR state is `MERGED` (not just
   "green"), then delete the branch with `git push origin --delete` or the API — never blind
   `gh pr merge --delete-branch`, which can close the PR when the base moved. The issue closes
   via `Closes #N`; if it did not, close it with the evidence.
9. **Stopping before merge?** Post the handoff comment now:
   ```markdown
   <!-- handoff -->
   **State:** HEAD <sha> · PR #<n|none> · CI <conclusion|not-run>
   **Done:** <what is on the branch, with evidence>
   **Next:** <exactly one step>
   **Blocked:** <none | issue # / decision / credential> · register <row id> owner <owner> review <review_at> | coach card <id>
   **Gate:** `<exact command>` → <exit/result at this sha>
   ```

## A stuck PR — one read-only command first

`python3 scripts/ci/pr_state.py <pr>` prints mergeability, auto-merge, the GraphQL merge-queue
entry, every `main`-ruleset required context with `ABSENT` marked, the ruleset's CodeQL check, and
divergence from `main`, and names the blockers (`--json` for machines, `--gate` for an exit code).
The enqueue refusal classes, `--auto` with no queue entry, pushing an enqueued branch
(dequeue → push → re-enqueue), `UNMERGEABLE` entries, generated-file conflict regeneration and the
body-edit stale-payload trap are in `.claude/skills/queue-operations/SKILL.md`.

## Blockers — enqueue and leave

Every blocker class becomes an owned, dated record: a register row (`kind='issue'`) when the
blocker is programme/portfolio-level, a coach card when it is flow protection. A blocking
dependency, a decision, a credential or a second red is never held only in a comment.

| Class | Record |
|---|---|
| red CI twice | coach card + a register row naming the failing context |
| a dependency on another unit | the dependency row, owned by that unit's role, with `review_at` |
| a decision or credential the session cannot supply | `status:needs-human` + a register row owned by the deciding role |
| an environment/infra wait | a coach card, linked from a register row when it has an owner |

Check **once** — a bounded check of at most 10 min (one `gh pr checks` or one queue read) — then
the handoff or the next unit. Never `gh run watch`, never a sleep loop, never a multi-hour poll:
an enqueued PR or a dated blocker needs no supervision. See `pmo-lead` for the register write
and `kanban-coach` for the card.

## Never

- Open a PR before the local gate is green.
- Push a fix for a red test without running that exact failing test locally first.
- Iterate in CI / push to probe.
- Open a second PR for the same issue.
- Claim "done" from a green check: verify the merge and the shipped state.
- Merge on a green check plus self-attestation when the part is live or a governance gate.
- Merge before the Definition-of-done gate passes.
- End on a verbal status.
