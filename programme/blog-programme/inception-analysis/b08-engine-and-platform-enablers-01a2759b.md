---
document_id: "01a2759b-50c0-7617-b0bd-9a8ed950aec9"
version: 1
title: "B08 — Engine and platform enablers"
project: "BLOG-PROGRAMME"
unit: "B08"
category: "inception-analysis"
published_at: "2026-12-14T17:46:44.951366+00:00"
---

# B08 — Engine and platform enablers

## Context

B08 owns no BLOG-SPEC section. It exists so §15's nine-step workflow — commission, research,
draft, check, illustrate, review, publish, share, retrieval — can be expressed as conveyor
workflow runs without each upstream plan (B01, B03, B05, B06, B07, B09) inventing its own
engine side-channel. The area is the platform seam: the loop executor, one media content type,
one synchronous job read, two GitHub reads, agent provenance on a step row, and one inspection
judge kind. Every item here is a precondition, not a feature of the blog.

Baseline: `main@d8bb574bb927b90678a7858af2de4b84db610d0c`, measured 2026-12-06.

## Current state

### 1. Loops carry a count, never an item

- `crates/workflow/src/engine.rs:71` — `NodeOutcome::LoopItems(u32)`. The only loop outcome the
  engine accepts is an integer.
- `crates/workflow/src/engine.rs:158-163` — `LoopState { items: Option<u32>, started: u32 }`.
- `crates/workflow/src/engine.rs:319-341` — `succeeded` requires `LoopItems(count)`, refuses
  `items > max_iterations` (`LoopOverIteration`), and stores the count.
- `crates/workflow/src/engine.rs:491-542` — `advance_loops` starts iteration 1, starts iteration
  `started + 1` only when `body_settled`, and `reset_body` clears every body node's status,
  attempts and outcome. Iterations are serial by construction.
- `crates/workflow/src/engine.rs:594-637` — `ready_nodes` returns document-ordered ready nodes but
  `advance` takes `.into_iter().next()`, emitting at most one `Step`
  (`crates/workflow/src/engine.rs:256-294`). Workflows are strictly serial.
- `crates/workflow/src/definition.rs:56` — the node kind is `Loop`; `:213-218` — `items:
  Option<Value>` (a template) and `max_iterations`; `:77` — `EdgeWhen::Each | Done`.
- `crates/workflow/src/scheduler.rs:306-320` — `nodes::loop_items(node, ctx)` resolves the
  template to a count and records the row output `{"items": count}`.
- `crates/workflow/src/engine.rs:705-736` — `RecordedStep` has `position, node_id, attempt,
  status, input, output, duration_ms, error`; there is no iteration field.
- `crates/workflow/src/engine.rs:751-820` — `resume` replays rows; a row the engine would not
  plan next is `TraceDiverge`, and `outcome_for` (`:824-836`) reads only `output.items`.
- `crates/workflow/src/recorded_flow.rs:354-418` — the recorded flow walks n8n-style
  `data/main` arrays and extracts a first item; it has no loop iteration or `loops.<id>`
  namespace.
- Measured: `rg -n '"loops"|loops\.|foreach' crates` returns no engine or scheduler binding.
  `loops.<id>.item` and `loops.<id>.outputs` do not exist.

### 2. `text/html` is not an allowed document type

- `crates/actions/src/documents/mod.rs:53-68` — `ALLOWED_CONTENT_TYPES: [&str; 12]`; the entries
  are pdf, json, mpeg, wav, jpeg, png, svg+xml, csv, markdown, plain, mp4 and xlsx. `text/html`
  is absent.
- The module doc at `crates/actions/src/documents/mod.rs:44-52` states that every allowed type
  has a magic-byte check in `actions::bytes_match_type`, and that the allowlist and the
  verification are one decision and must change together.

### 3. There is no `jobs.get`

- `crates/actions/src/handlers.rs:674` registers `jobs.list`; `:727` registers `jobs.retry`.
  No `jobs.get` registration was found by `rg` over `crates/actions/src`.
- `crates/actions/src/media.rs:49` — `RENDER_HTML: &str = "media.render_html"` is a
  job-producing action; the caller has no single-job read to poll.

### 4. The GitHub transport has create/list, not get-PR or check-runs

- `crates/actions/src/integrations/github.rs:478` — `open_pull`; `:513` — `list_pulls`. Other
  methods are identity, branch head, tree/blob/commit/ref writes (`:282-458`).
- No method fetches one PR by number. `rg -n 'check-run|check_runs|checkRuns' crates` returns
  nothing: check-runs are not read anywhere.

### 5. Agent steps do not record their model or prompt hash

- `crates/store/src/workflow/run.rs:288` — `RunStepRow`; the workflow store schema has no
  `prompt_sha256` or `model_ref` field.
- `crates/actions/src/workflow/agent.rs:385` resolves `effective_model_ref` from an anatomy or
  the capability record; `:688` computes `prompt_sha256`; `:957` attaches it to `UsageContext`
  (the `inference_call` ledger) and `:1074` returns it on `AgentRunOut`.
- `crates/domain/src/capability.rs:193-198` — a capability carries `model_ref` and documents a
  `prompt_sha256`, but `capability_agent` has no version/revision family to pin.
- Consequence: a `run_step` for an agent node says which node ran, not which model at which
  prompt. The `inference_call` row has the facts; the step row cannot be read to reconstruct it.

### 6. Inspection is `laya | eval | checker(always|non_empty)`

- `crates/domain/src/procedure.rs:40-80` — `InspectionKind::{Laya, Eval, Checker}` and
  `CheckerRule::{Always, NonEmpty}`, "deliberately a closed set: a checker that can run
  arbitrary code is a second engine."
- `crates/actions/src/process/judge.rs:300` — `judge_of` maps an `Inspection` to a judge.
- No inspection kind names a registry action, so a `blog.check` judge cannot be attached to an
  SOP today.

### 7. BPMN

- Issue #1692 (BPMN as a first-class model language) is in flight. No BPMN type, import or
  procedure-draft behaviour in this plan depends on it.

## Target design

### 1. Extend `loop` with `foreach` semantics (no second node kind)

The existing `loop` node is already the graph's foreach: `items`, `max_iterations`,
`EdgeWhen::Each/Done`, body-node discovery (`definition.rs:1139-1170`) and cycle rules. A new
node kind would duplicate all of that. The change is to carry values, not just a count:

- `definition.rs` — no schema break. `items` stays a template; it must resolve to an array of
  at most `max_iterations` elements.
- `engine.rs` — `LoopState` becomes `{ items: Option<Vec<Value>>, started: u32 }`; `NodeOutcome`
  gains `LoopItems(Vec<Value>)` (or an adjacent `ForeachItems(Vec<Value>)` variant). The count
  is `items.len()`; `LoopOverIteration` compares against `max_iterations`.
- `engine.rs` — `Step` gains `iteration: Option<u32>` (and `NodeRequest` mirrors it). `advance`
  sets it for a body node from `LoopState.started`. `resume` compares it alongside `node_id` and
  `attempt` while replaying body rows; the loop row still carries the array so a fresh engine
  can rebind every iteration.
- `engine.rs` — collected outputs are derived, not a new source of truth: at `body_settled`,
  append the body's terminal output to `loop_outputs: BTreeMap<String, Vec<Value>>`; a resumed
  run rebuilds the map from the body `run_step` rows it replays. This preserves the invariant
  in `engine.rs:746-750` that the trace is the only state.
- `scheduler.rs` — `nodes::loop_items` gains an array resolver. When driving body nodes it
  resolves `loops.<id>.item` to `items[started - 1]` and `loops.<id>.outputs` to the collected
  array. The loop's own row output gains a `foreach` key alongside the existing `items` count,
  so `outcome_for` and an older replay reader still see `{"items": n}`.
- Every body `run_step.input` records `{"iteration": k, "item": <value>}`. That is audit data;
  replay ignores `input` (`engine.rs:715-716`) and uses the loop row's array.
- `recorded_flow.rs` — emit `loops.<id>.item` and `loops.<id>.outputs` as first-class references
  instead of only flattening the n8n `data/main` shape.
- Serial execution is unchanged: `advance` still emits one step, and `advance_loops` still waits
  for `body_settled` before starting `started + 1`.

### 2. Add `text/html`

- `crates/actions/src/documents/mod.rs:53` — add `"text/html"` (a 13th entry, array length 13).
- `actions::bytes_match_type` — HTML has no binary magic bytes, so the verification for this
  entry is a text check: the first block must be valid UTF-8 with no NUL. A binary upload
  declaring `text/html` is refused. The allowlist and the check change in the same commit, as the
  module doc requires.
- Serving policy is B09's; B08 provides only storage and retrieval of the declared type.

### 3. Add `jobs.get`

- Register `jobs.get` beside `jobs.list`/`jobs.retry` in `crates/actions/src/handlers.rs`. Input
  `{ "id": <uuid> }`; output is one job row — kind, status, and the recorded outputs/error.
  Tenant-scoped exactly like `jobs.list`; an id outside the tenant is a 404, not a 403 that
  confirms existence.
- This is what lets a workflow await `media.render_html`: submit, then poll `jobs.get` to a
  terminal state, then read the output document key.

### 4. GitHub reads for B07

- `crates/actions/src/integrations/github.rs` — add `get_pull(repo, number)` (`GET
  /repos/{o}/{r}/pulls/{n}`) returning the PR state, head SHA and merge/mergeable flags, and
  `check_runs(repo, commit)` (`GET /repos/{o}/{r}/commits/{sha}/check-runs`) returning the
  per-check name, status and conclusion.
- Both reuse the existing `request`/`send`/`check` auth and error mapping; no new credential.
  B07 consumes them to prove a publish PR is open and green before it reports a publication.

### 5. Record `prompt_sha256` and `model_ref` on the step

- Additive nullable columns on `run_step` (`crates/store/src/workflow/run.rs:288`) and on the
  run's recorded flow: `prompt_sha256 text`, `model_ref text`.
- `crates/actions/src/workflow/agent.rs` writes the resolved `model_ref` (`:385`) and the
  computed `prompt_sha256` (`:688`) when the node is an agent step; non-agent steps leave both
  null. The values are the same ones already sent to `UsageContext` (`:957`), so the ledger and
  the step row agree.
- Rationale: `capability_agent` has no version family (`crates/domain/src/capability.rs:193-198`).
  The pair is the pin. An audit can answer "which model at which prompt produced this output"
  from the run alone.

### 6. Action-backed inspection

- `crates/domain/src/procedure.rs` — add `Inspection::Action { action: String,
  max_rejects: Option<u32> }` (the action name is validated as a registry name at publish, not
  at run time) rather than widening `CheckerRule`. `CheckerRule` stays the closed deterministic
  set; an action judge is a different kind, not a new rule.
- `crates/actions/src/process/judge.rs` — `judge_of` returns an action judge that invokes the
  named registry action with the step output and reads `{ "accepted": bool, "detail": ... }`.
  The invocation is tenant-scoped and bounded like any other action call.
- `blog.check` is the name B06 registers; at this baseline no registry action carries it, and
  the inspection vocabulary is only `laya|eval|checker` with `always|non_empty`. B08 provides
  the seam; B06 provides the action.

### 7. BPMN

- No design work. #1692 may later give the procedure draft a BPMN model; this plan's loop
  semantics, inspection kind and step columns are model-language neutral and do not import it.

## Critical assessment

Ranked by risk, highest first. "Unblocks" names the consumer.

1. **`foreach` (highest).** It changes the engine's state shape, `Step`/`NodeRequest`, replay
   equality, the loop row's output and the recorded flow at once. The failure mode is a resumed
   run that plans a different iteration and trips `TraceDiverge`, or a body node that reads the
   previous iteration's item because `reset_body` did not clear the binding. Mitigation: the
   loop row persists the array, body `input` records the iteration, and `resume` compares
   `iteration`. Unblocks: B01's per-article workflow, B05's per-item authoring, B06's per-article
   review, §15 steps 2-6. Do not add a second node kind.
2. **`text/html` (high).** It admits an active document to the object store. The 10 MiB cap and
   a text check are not an XSS policy; if the byte route ever serves this type inline, the
   serving boundary must carry a sandbox/CSP decision (B09). Unblocks: B09's rendered article and
   figure sources.
3. **Action-backed inspection (high for behaviour, medium for security).** An SOP would name an
   arbitrary registry action as its judge — close to the "second engine" the current comment
   excludes. It is justified only because the action registry is already tenant-scoped and
   bounded; publish-time name validation and a refusal for an unknown action are mandatory.
   Unblocks: B06's `blog.check` and the §15 step-4 gate that replaces `scripts/blog_check.py`.
4. **Provenance columns (medium).** Additive and nullable, so runtime risk is low; the risk is a
   row that looks authoritative after a bad backfill. Rule: in-flight runs stay null, only new
   agent steps carry values, and a null means "not recorded", never "no model". Unblocks: B05
   reproducibility and B06's review of an agent-produced draft.
5. **`jobs.get` (low).** A read with tenant scoping; the only surprise is a job id that belongs
   to another tenant, which must be a 404. Unblocks: B09/B01 awaiting `media.render_html`.
6. **GitHub get-PR and check-runs (low).** Two reads over existing auth; rate limits are the
   operational concern. Unblocks: B07's publish verification and §15 step 9.
7. **BPMN note (none).** No work, no dependency.

Deliberately **not** built:

- **Parallel fan-out.** The engine stays one-step-per-advance (`engine.rs:9-12`, `:256-294`). A
  foreach iteration is serial. Parallel body execution would break the trace model and the
  `body_settled` boundary.
- **Token counting as an engine feature.** Usage stays on `inference_call` / `UsageContext`
  (`agent.rs:957`). The engine does not meter and `run_step` does not gain token columns.
- **Agent revision families.** No `capability_agent` revision/version table. The pin is
  `prompt_sha256 + model_ref` on the step, not a new lineage.
- **A new renderer or document server.** `media.render_html` already exists
  (`crates/actions/src/media.rs:49`); B08 adds only the read that awaits it.
- **BPMN constructs.** No dependency on #1692.

## Tools and engine changes

| Change | Crate / file | Inputs → outputs |
|---|---|---|
| foreach binding + collected outputs | `crates/workflow/src/{engine,definition,scheduler,recorded_flow}.rs` | loop `items` array → `loops.<id>.item`, `loops.<id>.outputs`; row `{"items": n, "foreach": [...]}` |
| `text/html` | `crates/actions/src/documents/{mod,actions}.rs` | upload `content_type=text/html` → verified document row |
| `jobs.get` | `crates/actions/src/handlers.rs` | `{id}` → job state + outputs, tenant-scoped |
| GitHub reads | `crates/actions/src/integrations/github.rs` | `(repo, number)` / `(repo, sha)` → PR / check-run summaries |
| step provenance | `crates/store/src/workflow/run.rs`, `crates/actions/src/workflow/agent.rs` | agent step → `run_step.prompt_sha256`, `.model_ref` |
| action inspection | `crates/domain/src/procedure.rs`, `crates/actions/src/process/judge.rs` | `Inspection::Action{action}` → invoke registry action → `{accepted, detail}` |

## Acceptance criteria

```gherkin
Feature: Engine and platform enablers for the blog programme
```

```gherkin
  @verify=B08.1
  Scenario: A foreach loop binds the current item into its body
    Given a published loop node whose items template resolves to an array of three values
    When the engine advances iteration 2
    Then the emitted Step carries iteration 2 and the scheduler resolves loops.<id>.item to
      the second value for every body node's template
```
Verify: `rg -n 'loops\.|iteration' crates/workflow/src/scheduler.rs crates/workflow/src/engine.rs`; new test target `crates/workflow/tests/foreach_binding`.

```gherkin
  @verify=B08.2
  Scenario: A foreach loop collects body outputs in iteration order
    Given a two-node body whose terminal output is recorded per iteration
    When the loop takes its Done edge
    Then loops.<id>.outputs holds one entry per completed iteration in order, and the same array
      is visible in the recorded flow
```
Verify: `rg -n 'outputs|loop_outputs' crates/workflow/src/engine.rs crates/workflow/src/recorded_flow.rs`; new test target `crates/workflow/tests/foreach_outputs`.

```gherkin
  @verify=B08.3
  Scenario: foreach runs serially and replays from the run trace
    Given a run with a three-iteration loop and recorded run_step rows
    When a fresh engine resumes from those rows
    Then it replans the same iteration sequence without TraceDiverge, and no second body node
      runs while one is in flight
```
Verify: `rg -n 'advance_loops|reset_body|body_settled' crates/workflow/src/engine.rs`; new test target `crates/workflow/tests/foreach_replay`.

```gherkin
  @verify=B08.4
  Scenario: text/html is an allowed, verified document type
    Given a UTF-8 HTML body under the 10 MiB cap
    When documents.create declares content_type text/html
    Then the row is stored and download returns the same bytes with text/html
    And a binary upload declaring text/html is refused
```
Verify: `rg -n 'text/html' crates/actions/src/documents/mod.rs crates/actions/src/documents/actions.rs`; new test target `crates/actions/tests/documents_html`.

```gherkin
  @verify=B08.5
  Scenario: jobs.get reads one tenant job
    Given a media.render_html job submitted by the tenant
    When jobs.get is called with its id until the job is terminal
    Then the response carries the job's status and recorded outputs
    And an id from another tenant is a 404
```
Verify: `rg -n '"jobs.get"' crates/actions/src/handlers.rs`; new test target `crates/actions/tests/jobs_get`.

```gherkin
  @verify=B08.6
  Scenario: The GitHub transport reads a PR and its check runs
    Given a repository and a pull-request number
    When get_pull is called
    Then it returns the PR state and head SHA, and check_runs(sha) returns each check's name,
      status and conclusion
```
Verify: `rg -n 'get_pull|check_runs' crates/actions/src/integrations/github.rs`; new test target `crates/actions/tests/github_reads`.

```gherkin
  @verify=B08.7
  Scenario: An agent step records its model and prompt hash
    Given a workflow node executed as an agent
    When the step's run_step row is written
    Then prompt_sha256 and model_ref are populated and match the values sent to the inference
      ledger
    And a non-agent step leaves both null
```
Verify: `rg -n 'prompt_sha256|model_ref' crates/store/src/workflow/run.rs crates/actions/src/workflow/agent.rs`; new test target `crates/workflow/tests/agent_provenance`.

```gherkin
  @verify=B08.8
  Scenario: An SOP may name a registry action as its inspection judge
    Given a published SOP whose inspection is an action judge naming a registered action
    When the step output is judged
    Then the action is invoked and its accepted verdict decides the step
    And an inspection naming an unregistered action is refused at publish
```
Verify: `rg -n 'Action|CheckerRule' crates/domain/src/procedure.rs crates/actions/src/process/judge.rs`; new test target `crates/actions/tests/inspection_action`.

## Reuse sources

- `crates/workflow/src/engine.rs:NodeOutcome::LoopItems` / `LoopState` / `advance_loops` /
  `reset_body` / `succeeded` — the loop machinery extended with values, not duplicated by a second
  node kind; iterations stay serial by construction.
- `crates/workflow/src/definition.rs:NodeKind::Loop` with `items` / `max_iterations` /
  `EdgeWhen::Each|Done` and body-node discovery — the existing graph foreach that keeps its schema.
- `crates/workflow/src/scheduler.rs:nodes::loop_items` — the template resolver that gains the
  `loops.<id>.item` and `loops.<id>.outputs` bindings.
- `crates/workflow/src/recorded_flow.rs` — the recorded-flow walker that emits the loop bindings as
  first-class references instead of only flattening `data/main`.
- `crates/actions/src/documents/mod.rs:ALLOWED_CONTENT_TYPES` and `actions::bytes_match_type` — one
  allowlist decision; the module doc requires both to change in the same commit.
- `crates/actions/src/handlers.rs:jobs.list` / `jobs.retry` — the registration and tenant-scoping
  pattern `jobs.get` copies; `crates/actions/src/media.rs:RENDER_HTML` is the job it must follow.
- `crates/actions/src/integrations/github.rs:open_pull` / `list_pulls` and the shared
  `request`/`send`/`check` auth and error mapping — reused by `get_pull` and `check_runs`; no new
  credential.
- `crates/actions/src/workflow/agent.rs:effective_model_ref` / `prompt_sha256` / `UsageContext` and
  `crates/actions/src/process/judge.rs:judge_of` — values and dispatch that already exist and are
  only persisted or given a new variant.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Carry values through a loop | Extend the existing `loop` node with `foreach` semantics | A second node kind would duplicate `items`, `max_iterations`, `Each/Done` and body discovery. |
| Collected loop outputs | Derive them from body rows at replay, not a new source of truth | Preserves the trace-only invariant in `engine.rs`; a resumed run rebuilds the map. |
| Iteration identity on a body step | Add `iteration` to `Step`/`NodeRequest` and compare it on resume | `RecordedStep` has no iteration field today, so replay cannot tell two iterations apart. |
| Admit article HTML | Add `text/html` to the existing allowlist with a UTF-8/no-NUL text check | HTML has no binary magic bytes; allowlist and verification are one decision. |
| Read one job | Add `jobs.get` beside `jobs.list` / `jobs.retry` | No generic conveyor-job read exists; `coding_jobs.get` is a different job family. |
| Read a PR and its checks | Add `get_pull` / `check_runs` methods reusing the transport's auth path | `list_pulls` returns only open PRs; no check-run read exists anywhere. |
| Pin an agent step | Persist `prompt_sha256` and `model_ref` as nullable columns on `run_step` | `capability_agent` has no version family, so the pair is the pin, not a new lineage. |
| Action-backed inspection | Add `Inspection::Action` and keep `CheckerRule` closed | Widening `CheckerRule` would be the "second engine" its comment excludes. |

## Risks

1. **`foreach` changes engine state, replay equality and the recorded flow at once.** The failure
   mode is a resumed run that plans a different iteration and trips `TraceDiverge`, or a body node
   reading the previous iteration's item because `reset_body` did not clear the binding. Mitigation:
   the loop row persists the array, body `input` records the iteration, and `resume` compares it.
2. **`text/html` admits an active document to the object store.** The 10 MiB cap and a text check
   are not an XSS policy; if the byte route ever serves this type inline, the serving boundary must
   carry a sandbox/CSP decision (B09).
3. **Action-backed inspection is close to the "second engine" the closed set excludes.** It is
   justified only because the action registry is already tenant-scoped and bounded; publish-time
   name validation and a refusal for an unknown action are mandatory.
4. **Provenance columns can look authoritative after a bad backfill.** Rule: in-flight runs stay
   null, only new agent steps carry values, and a null means "not recorded", never "no model".
5. **`jobs.get` must not confirm existence across tenants.** A job id outside the tenant is a 404,
   not a 403 that reveals the id exists; the read is tenant-scoped exactly like `jobs.list`.
6. **GitHub `get_pull` / `check_runs` are two more read calls.** Rate limits are the operational
   concern; both reuse the existing auth and error mapping, so there is no new credential risk.

## Dependencies

- **B01** — consumes foreach, `jobs.get` and the §15 workflow shape; B01 cannot model
  per-article steps without B08.1-3 and B08.5.
- **B05** — consumes foreach (one item per figure/source) and step provenance (B08.7).
- **B06** — consumes the action inspection (B08.8), provenance (B08.7) and `jobs.get` (B08.5).
- **B07** — consumes GitHub `get_pull`/`check_runs` (B08.6) and `jobs.get` (B08.5).
- **B09** — consumes `text/html` (B08.4).
- **Issue #1711** — inception unit.
- **#1692 (BPMN)** — no dependency; noted so a reader does not infer one.

## Out of scope

- Parallel fan-out or concurrent body iterations.
- Token/cost accounting on `run` or `run_step`; usage stays in the inference ledger.
- Agent revision families or a `capability_agent` version table.
- A new HTML renderer or a public document server; B09 owns serving policy.
- Any BPMN import, model or generator.
- Changing the loop nesting cap or `max_iterations` validation.

## Open questions

1. Collected outputs: derived from body rows at replay (proposed, keeps the trace-only
   invariant) or updated onto the loop row? The former needs a body-row read on resume.
2. Is `text/html` ever served inline by the object route, or only consumed offline to produce
   assets? This decides whether B09 must carry a sandbox/CSP condition with B08.4.
3. Does `blog.check` return synchronously as an action (the inspection kind's assumption) or is
   it a job that needs `jobs.get` to await? B06 must choose before B08.8 is wired.
4. Backfill policy for `prompt_sha256`/`model_ref` on runs in flight at migration time
   (proposed: leave null, never infer).
5. Iteration index on the body row: part of the existing `run_step.input` JSON (proposed) or a
   new column? The column is cleaner to query, the JSON needs no migration.
