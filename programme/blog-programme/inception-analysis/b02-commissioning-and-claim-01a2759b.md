---
document_id: "01a2759b-2ce6-72d7-94ce-b7dc07a135f8"
version: 1
title: "B02 — Commissioning and claim"
project: "BLOG-PROGRAMME"
unit: "B02"
category: "inception-analysis"
published_at: "2026-12-14T17:46:38.682690+00:00"
---

# B02 — Commissioning and claim

## Context

Owns BLOG-SPEC §14's duplicate-subject rule and §15 step 1 (commission one unclaimed
`docs/blog/BACKLOG.md` row and prove it unclaimed). This area turns a repeated shell ritual — an
agent grepping branches, PRs, commits and paths — into two idempotent conveyor actions,
`blog.commission_check` and `blog.start`, so a claim is a recorded transition on a card, not an
assertion in a chat reply.

## Current state

Today the work is the `blog-commissioner` agent
(`nonagentic_homepage/.claude/agents/blog-commissioner.md`). It reads `docs/blog/BACKLOG.md` and
`docs/blog/research-questions.md`, picks one row (evidence dependency satisfied first, then oldest
`development`, then oldest row of any series), and runs four checks by hand:

```
git ls-remote --heads origin | grep -i <slug>
gh pr list -R nonagenticai/nonagentic_homepage --state all --search "<slug>"
git log origin/main --oneline --grep=<slug>
ls blog/ docs/blog/research/ | grep <slug>
```

It returns a ≤200-word prose brief with `row`, `slug`, `series`, `claim`, `rqs`, `sources`,
`artefacts`, `dependency`, `why-now`, or `BLOCKED`/`NEEDS-SPLIT`. Nothing is persisted, nothing is
re-run on the same row by a second session, and no conveyor state changes. The path check is
relative to the homepage checkout, not to conveyor; the agent runs with Bash and can read without
leaving evidence.

What conveyor has: actions are declared with `#[crate::action(...)]` and collected by inventory
(`crates/actions/src/registry.rs:201`), which validates the name, MCP collisions and the action
manifest (`registry.rs:170`). `ActionSpec` (name, version, kind, schemas, scopes, `idempotent`,
`timeout_ms`, effect, tenancy) is at `crates/actions/src/spec.rs:912`; the name grammar is
`<plural resource>.<verb>` with exactly one dot (`spec.rs:913`). `projects.get` exists and takes an
id (`IdIn`) — `crates/actions/src/board/projects.rs:451` — returning the project with its boards via
`list_boards_tx`. There is no `projects.list`: the registry exposes `development_projects.list`
(`crates/actions/src/development.rs:1989`) and `portfolio.in_flight`
(`crates/actions/src/spine/mod.rs:3061`), neither of which resolves an arbitrary project by key.
The engine carries a typed refusal for the procedure nesting limit
(`crates/workflow/src/engine.rs:386`, `REFUSED_PREFIX` at `:743`). Migration
`migrations/0097_work_package_card.sql` adds `run_job_card_required` (`kind = 'job'` requires
`card_id`) and `wbs_node_work_package_card_required` (`kind = 'work_package'` requires `card_id`).

## Target design

Per article, one `development_project`-shaped blog project (B01 owns the template) with a board
whose lanes include `READY`, `DOING` and `NEEDS-SPLIT`. The backlog row and slug are the natural
key.

- **`blog.commission_check`** — input `{backlog_row, slug, source_ref}`; output
  `{verdict: unclaimed|claimed|duplicate_subject|unknown, signals: {branches, prs, commits, paths},
  assignment_count}`. It parses `BACKLOG.md` at the pinned ref and refuses when the same subject is
  assigned to more than one row (spec §14); it then runs the four claim signals against the homepage
  repo. Any signal that cannot be read makes the verdict `unknown`, never `unclaimed`. Effect
  `read`, `idempotent = true`.
- **`blog.start`** — input `{backlog_row, slug, series, project_key?}`.
  It ensures the project exists (creating `blog-<slug>` when absent), ensures a card in `READY`,
  attaches the brief as a card document (`blog.brief`, the commissioner's nine fields), moves the
  card `READY → DOING`, and creates the article workflow run. Output
  `{project_id, card_id, run_id, lanes}`. Effect `write`, `idempotent = true`, keyed on
  `(tenant, backlog_row, slug)`.
- **Brief** — the agent's return becomes a stored document on the card; its fields are
  `row`, `slug`, `series`, `claim`, `rqs`, `sources`, `artefacts`, `dependency`, `why_now`, plus a
  machine-readable `claim_batches` count. The workflow's first node reads the document id; it never
  re-derives the brief from a chat message.
- **`NEEDS-SPLIT`** — when the row's shape is not the fixed seven-beat article workflow, or
  `claim_batches > 3`, no run is created; the card moves to `NEEDS-SPLIT` with the reason.
- **Ordering** — project → card → run. Migration 0097 makes a cardless job run or work-package node
  unrepresentable, so the card cannot be bookkeeping deferred to later.

## Critical assessment

- **No project lookup by key.** Only `projects.get` by id exists. Resolving `blog-<slug>` therefore
  needs a new tenant-scoped read — proposed `projects.find` by key — or a private resolver inside
  `blog.start`. Enumerating projects to filter a slug is the rejected shape: it is the missing
  `projects.list`, and a list-then-filter is a race between two starts.
- **The claim signals cross a repository boundary.** conveyor actions are DB handlers
  (`tx: &mut PgConnection`; `crates/actions/src/board/projects.rs:451`). Branch, PR, commit and
  path evidence live in `nonagenticai/nonagentic_homepage`. No GitHub read action was found in the
  registry slice inspected. Either B08 supplies a GitHub read client used by
  `blog.commission_check`, or the four signals run as a workflow tool whose result the action
  records. Until that lands, `commission_check` can only prove the DB-side part; it must not report
  `unclaimed` from a partial read.
- **Fail-closed, not fail-open.** A GitHub API error, rate limit, or unparsable BACKLOG is
  `unknown` and blocks start. Today's agent has the same ambiguity but states it in prose; the action
  must encode it.
- **Nesting.** The agent loop does not nest (`MAX_DEPTH = 0`), and `engine.rs:386` is the typed
  refusal for the procedure nesting limit. `blog.start` therefore cannot invoke the article workflow
  as a nested procedure: it records the card and run row as the top-level transition, and the engine
  advances from there. A design that has the commissioning agent "call" the article workflow is
  rejected by the engine.
- **Idempotency is not free.** `ActionSpec` carries `idempotent: bool`; the keyed-replay store
  behind it was not inspected in this slice. `blog.start` must also be idempotent at the row level:
  a second call returns the existing project/card/run, and a card already in `DOING` or a later lane
  is returned, not reopened.
- **Duplicate subjects live in prose.** §14 is an anti-pattern sentence, not a schema. The BACKLOG
  parser must enforce "assigned exactly once" before any claim signal, or two sessions will still
  pass the four checks on two rows that are the same subject.
- **The brief's storage is assumed.** The card/document store and its typed-document support were not
  verified; B08 owns that mechanism. The requirement is only that the brief is durable and
  addressable by the workflow, not that it is a particular table.
- **Rejected:** replacing the agent with Bash inside a workflow (uncontrolled, no evidence); a
  `blog.*` action that mutates GitHub (claim is read-only by design; the first write is the article
  branch, owned downstream); auto-splitting a row from the brief (a split is an owner/backlog
  decision, recorded as `NEEDS-SPLIT`).

## Tools and engine changes

| Change | Kind | Inputs | Outputs | Owner |
|---|---|---|---|---|
| `blog.commission_check` | internal action, read | `backlog_row`, `slug`, `source_ref` | verdict, four signals, `assignment_count` | B02 |
| `blog.start` | internal action, write | `backlog_row`, `slug`, `series`, `project_key?` | `project_id`, `card_id`, `run_id`, `lanes` | B02 |
| `projects.find` (by key) | internal action, read | `key` | project + boards, or 404 | B02 + B08 |
| GitHub/path read client for the four signals | platform enabler | repo, ref, query | typed evidence or `unknown` | B08 |
| Card document attachment (`blog.brief`) | platform enabler | card id, document | document id | B08 |
| Board template lanes `READY`/`DOING`/`NEEDS-SPLIT` | process template | — | lane ids resolvable by `projects.get` | B01 |

Both actions use the existing `#[crate::action]` inventory, so HTTP, OpenAPI and the MCP manifest
follow from registration; the name grammar (`spec.rs:913`) admits `blog.commission_check` and
`blog.start`. Lane ids are resolved from the project's boards returned by `projects.get`, never
hard-coded UUIDs; a missing lane is a 422, not a silent fallback.

## Reuse sources

- `crates/actions/src/registry.rs:201` — collects `#[crate::action(...)]` declarations;
  `registry.rs:170` validates the action manifest. Both actions register here.
- `crates/actions/src/spec.rs:912` — `ActionSpec` (name, version, kind, schemas, scopes,
  `idempotent`, `timeout_ms`, effect, tenancy); `spec.rs:913` is the `<plural resource>.<verb>` name
  grammar.
- `crates/actions/src/board/projects.rs:451` — `projects.get` (`IdIn`), returning the project with
  its boards via `list_boards_tx`; the lane-id source for both actions.
- `crates/actions/src/development.rs:1989` — `development_projects.list`; and
  `crates/actions/src/spine/mod.rs:3061` — `portfolio.in_flight`. Neither resolves a project by key.
- `crates/workflow/src/engine.rs:386` — the typed refusal for the procedure nesting limit
  (`REFUSED_PREFIX` at `:743`), against the agent loop's `MAX_DEPTH = 0`.
- `migrations/0097_work_package_card.sql` — `run_job_card_required` and
  `wbs_node_work_package_card_required`, which make a cardless job run unrepresentable.
- `nonagentic_homepage/.claude/agents/blog-commissioner.md` — the existing agent, its four shell
  checks and its nine-field brief, which the actions replace.
- `docs/blog/BACKLOG.md` / `docs/blog/research-questions.md` — the registers `commission_check`
  parses at the pinned ref.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Action registration and HTTP/OpenAPI/MCP surface | Reuse `registry.rs:201` and `ActionSpec` (`spec.rs:912`) | the surface follows from registration and the name grammar admits both names |
| Project read | New `projects.find` by key (B02 + B08); reuse `projects.get` only by id | no key lookup exists; list-then-filter is the missing `projects.list` and a race between two starts |
| Claim signals | New B08 GitHub/path read client consumed by `blog.commission_check` | conveyor actions are DB handlers and no GitHub read action was found |
| Card-before-run ordering | Reuse `migrations/0097_work_package_card.sql` | it makes a cardless job run or work-package node unrepresentable |
| Brief storage | B08's card-document mechanism, not built here | the requirement is durable, workflow-addressable storage, not a particular table |
| Nested article workflow | Deliberately not built | the engine refuses procedure nesting (`engine.rs:386`, `MAX_DEPTH = 0`) |
| GitHub write and auto-split | Deliberately not built | the claim is read-only; a split is an owner/backlog decision recorded as `NEEDS-SPLIT` |

## Risks

- **No project lookup by key.** `blog.start` cannot resolve `blog-<slug>` without enumerating
  projects, which races a second session. Mitigation: the new `projects.find` (B02 + B08);
  list-then-filter is rejected, and public action versus private resolver is open question 1.
- **Claim signals cross a repository boundary.** The actions are DB handlers while branches, PRs,
  commits and paths live in the homepage repo, so a partial read could report `unclaimed`.
  Mitigation: fail closed — any unreadable signal makes the verdict `unknown` and blocks start.
- **Duplicate subjects live in prose.** §14 is an anti-pattern sentence, not a schema, so two
  sessions could pass the four checks on two rows for one subject. Mitigation: the BACKLOG parser
  refuses unless the subject is assigned exactly once, before any claim signal runs.
- **Idempotency mechanism uninspected.** `ActionSpec.idempotent` is a bool whose keyed-replay store
  was not inspected, so a replay could double-create. Mitigation: row-level idempotency keyed on
  `(tenant, backlog_row, slug)`, returning a card already in `DOING` or later instead of reopening
  it (open question 3).
- **Brief storage assumed.** Typed-document support in the card/document store was not verified, so
  the workflow's first node might have no document id. Mitigation: state the requirement as
  durable, addressable storage owned by B08 (open question 5).
- **Nesting refusal.** The commissioning agent cannot "call" the article workflow, so a design that
  nests it is refused at runtime. Mitigation: `blog.start` records the card and run row as the
  top-level transition and the engine advances from there.

## Acceptance criteria

```gherkin
Feature: Commissioning and claim

  @verify=B02.1
  Scenario: An unclaimed row commissions cleanly
    Given BACKLOG at the pinned ref assigns the subject only to row B-042
    And no branch, PR in any state, commit or article/research path matches its slug
    When blog.commission_check runs for B-042
    Then the verdict is unclaimed and all four signals are recorded
    And blog.start resolves the project by key through the tenant-scoped by-key read
    And it creates the project, a card in READY, moves the card to DOING, and starts the workflow
    And returns the project, card and run ids

  @verify=B02.2
  Scenario: A subject assigned twice is refused before any claim signal
    Given BACKLOG assigns the same subject to rows B-042 and B-057
    When blog.commission_check runs for either row
    Then the verdict is duplicate_subject with assignment_count 2
    And blog.start returns 422 and creates no project, card or run

  @verify=B02.3
  Scenario: Any one existing artefact blocks the row
    Given a branch, PR, commit or path matches the row's slug
    When blog.commission_check runs
    Then the verdict is claimed and the signal that matched is named
    And blog.start is refused and no card is created

  @verify=B02.4
  Scenario: Starting twice starts once
    Given blog.start succeeded for B-042 and its slug
    When the same call is replayed with the same backlog row and slug
    Then the same project, card and run ids are returned
    And no second project, card or run exists, and the card stays in DOING

  @verify=B02.5
  Scenario: The brief is stored on the card
    Given blog.start succeeded for B-042
    Then a blog.brief document on the card carries row, slug, series, claim, rqs, sources, artefacts, dependency, why_now and claim_batches
    And the started workflow's first node addresses that document id

  @verify=B02.6
  Scenario: A row outside the fixed shape is split, not started
    Given the row needs a workflow other than the fixed seven-beat shape, or claim_batches is greater than 3
    When blog.start evaluates it
    Then no run is created
    And the card moves to NEEDS-SPLIT with the reason
    And the call returns 422 needs_split
```

Verify B02.1: `bash scripts/ci/gate-affected.sh` green, including `blog_commission::unclaimed_row_starts` (asserts `verdict=unclaimed`, four signals, and one project/card/run row).
Verify B02.2: `bash scripts/ci/gate-affected.sh` green, including `blog_commission::duplicate_subject_refused` (asserts `assignment_count=2`, 422, zero rows created).
Verify B02.3: `bash scripts/ci/gate-affected.sh` green, including `blog_start::claimed_signal_blocks` (each signal tested in isolation; start refused, card count unchanged).
Verify B02.4: `bash scripts/ci/gate-affected.sh` green, including `blog_start::replay_returns_same_ids` (two calls, one project, one card, one run, card lane `DOING`).
Verify B02.5: `bash scripts/ci/gate-affected.sh` green, including `blog_start::brief_document_attached` (all nine fields plus `claim_batches`; workflow first node holds the document id).
Verify B02.6: `bash scripts/ci/gate-affected.sh` green, including `blog_start::needs_split_without_run` (lane `NEEDS-SPLIT`, run count unchanged, 422).

## Dependencies

- **B01** (programme and delivery model) — project-per-article, board template and the article
  workflow shape this area starts. *Hard dependency.*
- **B04** (dossier data model) — the brief/dossier fields and their storage. *Hard dependency for the
  brief document.*
- **B08** (engine and platform enablers) — `projects.find` by key, the GitHub/path read client, the
  card document mechanism, and the idempotency-keyed replay. *Hard dependency for anything but the
  DB-side checks.*
- **B03, B05** consume the started run and its brief; they never claim rows themselves.
- Unit **#1711**, rollup **#1709**.

## Out of scope

- Authoring or reprioritising `BACKLOG.md` (homepage repo; B01 reads it at a pinned ref).
- Research, drafting, review, publication and retrieval (B03, B05, B06, B07).
- Any GitHub write; the first branch is downstream.
- Deciding a split's sub-rows — `NEEDS-SPLIT` records the decision, it does not perform it.
- Programme metrics and the claim-rate report (B10).

## Open questions

1. Is by-key project resolution a public `projects.find` action (reusable, OpenAPI-visible) or a
   private resolver inside `blog.start`? The former adds surface; the latter hides the only key
   lookup from every other caller.
2. Which layer owns the GitHub/path reads — an action with network I/O, or a workflow tool whose
   typed result `blog.commission_check` records? No GitHub read action was verified in this slice.
3. What is the keyed-replay mechanism behind `ActionSpec.idempotent` (uninspected), and is
   `(tenant, backlog_row, slug)` expressible there or does `blog.start` need its own lock?
4. What is the pinned homepage ref, and who advances it — a conveyor repo variable, or B01's synced
   snapshot? A stale ref makes every path check report `unknown`.
5. Does the card/document store support typed documents (`blog.brief`), or does the brief need a
   first-class row in a table B04 defines?
