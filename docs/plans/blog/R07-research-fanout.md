# R07 — Research fans out per claim

Unit: #1979 (phase 3). Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured
2026-12-09. Depends on B03 (hard) and B08 (hard).

## Context

R07 owns the research half of BLOG-SPEC §15 step 2 and the §4/§5 evidence discipline as a fan-out:
a deterministic plan partitions the brief into at most eight research items, one researcher agent
runs per item with its own question and only its own candidate sources, and the collected outputs
merge into one dossier reference. It replaces the single researcher that today reads the whole
brief in one context. The seven active `research.*` operations (the retired `research.book_query` is not exposed) are B03's contract; R07 binds their
schemas to the researcher and does not implement them.

## Current state

- There is no `blog.research` workflow key. `crates/workflow/src/blog.rs:31` declares only
  `blog.divergent_authoring`; `crates/workflow/src/blog_review.rs:36` declares `blog.review`.
- `crates/actions/src/blog_start.rs:62` declares `CLAIM_BATCH_CAP = 3`, enforced at `:460-478`;
  above it `blog.start` refuses. A commission can therefore request at most three claim batches.
- `seed/processes/workflows/catalogue.yaml:79` seeds only `blog.divergent_authoring`. There is no
  research row and no review row.
- No `blog.research_plan` action exists; nothing partitions a brief into research items, and
  nothing bounds how many questions one researcher run would carry.
- The eight B03 `research.*` operations (seven active plus the retired book query) are B03's target contract
  (`crates/actions/src/integrations/research_evidence.rs`, to create). At this baseline no
  `research.*` action is registered; the Python CLI in the homepage repository
  (`scripts/research.py:179` web, `:216` media, `:262` book, `:309` papers) is the only
  implementation, and it is run by hand over the whole brief.
- `blog.dossier_merge` exists at `crates/actions/src/blog/mod.rs:309-380` and stores a
  content-addressed document only; stable ids follow from the reference, not from a row key.
- B08's loop carries a count, not an item: `crates/workflow/src/engine.rs:71`
  `NodeOutcome::LoopItems(u32)`; `crates/workflow/src/scheduler.rs:306-320` resolves items to a
  count. `loops.<id>.item` does not exist yet.

## Target design

- New builtin action `blog.research_plan`: input `{brief, questions, sources, artefacts,
  max_items}`; output `{items, count}`. Each item is `{id, question, source_ids, artefact_ids,
  sources, artefacts}`: `source_ids` carries only brief `sources` ids (a repository path, URL or
  artefact (including a GitHub blob/raw/tree/edit URL or repository path) is never a candidate
  source id), `artefact_ids` carries only brief `artefacts`, and the
  scalar fields render the two lists for the prompt. `compose_research_with_plan` maps only a
  candidate source id or the loop item id to the item's single brief source id; an artefact or
  repository-path source_id refuses `invalid_research_item`. The partition uses a stable sort by
  question order then id, and returns at most eight items; identical input called twice returns
  byte-identical items with no clock or map-order input. A brief that cannot be grouped into eight items without dropping a
  question returns `NEEDS-SPLIT {questions}` naming the unplaced ones.
- New workflow `blog.research`: action node `research_plan` → loop `items` (`items =
  {{steps.research_plan.output.items}}`, `max_iterations = 8`) → body node `researcher`, one
  `blog-researcher` agent bound to `{{loops.items.item}}` → `Done` → `research_compose` action →
  one `blog.dossier_merge` over `{{nodes.research_compose.output.research}}`. The composer exists
  because the loop collects the agent's raw `{"output": "<JSON text>"}` rows; it parses and
  flattens them into the `[ResearchRef]` the merge action's schema accepts, refusing a malformed
  item with its iteration index. The merge runs once, after the loop.
- The researcher's tool array names the seven active B03 actions: `research.repo_snapshot`,
  `research.repo_read`, `research.media_search`, `research.media_transcript`,
  `research.papers_search`, `research.web_capture`, `research.artifact_lookup`. The retired
  `research.book_query` (owner ruling 2026-12-07) is absent; the prompt directs book claims to
  captured secondary sources via `research.web_capture`. The implemented schemas are permissive `{"type":"object"}` stubs,
  because the workflow crate cannot depend on `conveyor-actions`; the name gate is proven, the
  argument guidance is not. A shared schema source is an open question below. The agent's tool
  array is the surface; R07.4 pins which gate refuses an action outside it, and the Open
  questions section names the capability record as the
  undecided half. A typed `unavailable` from a B03 action is recorded as an open question, never
  replaced with a substitute source.
- `CLAIM_BATCH_CAP = 8` at `crates/actions/src/blog_start.rs:63` with the check at `:460-478`
  matching. Nine returns `NEEDS-SPLIT {requested, cap: 8}` and starts no run.
- Seed `blog.research` as a published row in `seed/processes/workflows/catalogue.yaml` beside
  `:79`, with a drift test comparing the seeded graph to the workflow builder.
- The merge runs once, after the loop: N partial merges would produce N dossiers and no later step
  could reconcile them. The content-addressed reference makes the merge idempotent — R07.3's
  "same dossier id" holds without typed rows; R09 later makes the row and document write atomic.

## Critical assessment

- **Determinism is contractual.** R11 replays a run byte-identically. Any `HashMap` iteration
  order, timestamp or random id in the partition or item ordering breaks that replay. The
  partition must be a stable sort over an ordered structure, and the test compares two calls.
- **An agent's tool list is not a gate.** Declaring the seven active schemas on the agent describes intent;
  the refusing gate is the registry permission filter before dispatch. The test must assert which
  gate refused `action-not-found`, not merely that an unlisted call failed somewhere.
- **"At most eight" includes one.** A one-item plan is legal and must run as a one-item loop, not
  fall through a special path that skips a guard.
- **Merging inside the loop is the tempting error.** It produces one dossier per researcher, each
  with a different id, and the workflow then has no single reference to hand to the authoring
  stage. The loop collects; the merge happens once.
- **Serial cost is real.** Eight researchers are eight sequential agent runs on a serial engine
  (B08). The gain is context isolation — one question, one source set — not throughput; the plan
  does not claim parallel research.
- **The cap raise is a ceiling, not a quality policy.** `claim_batches = 8` permits a larger
  commission; it does not license eight thin researchers. Above eight the answer is a typed split,
  never truncation and never silent grouping at `blog.start`.
- **The dossier seam is document-only today.** `blog/mod.rs:309-380` stores a document; R07 must
  not claim typed rows or cross-article queries. R09 owns the rows.
- **B03 availability is a dependency, not an assumption.** If B03's `media_transcript` ships as a
  typed `unavailable`, the researcher records an open question; it must not fabricate a
  transcript or cite a summary (B03's rejected substitutes).

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `blog.research_plan` | builtin action (to create) | brief + questions + sources + artefacts → at most eight items, or `NEEDS-SPLIT` |
| `blog.research` | workflow (to create, seeded) | plan → loop of researchers → one merge; the parent process fetches the pinned vocabulary before this child and passes it into the outline prompt and `blog.beat_slices` |
| `blog-researcher` | agent (to create) | one item (question + its candidate ids) → evidence output; working profile (24 turns / 50 tool calls / 600 s); the v6 prompt forbids repeated calls and URL re-captures, bounds tool use at 10 calls, stops on unavailable and asks for immediate JSON with `open_questions`; `source_id` must be a candidate source id, never the `research-N` loop item id (refused at compose and `blog.dossier_merge`) |
| `blog-outline-planner` | agent (in `blog.research`) | merged dossier + brief + exact allowed vocabulary ids → outline + `beat_claims` + manifest; prompt names the allowed beat keys, requires the four core keys and shows the complete JSON example; the user message carries the exact allowed taxonomy topics/evidence/roles/audience from the fetched vocabulary; `blog.beat_slices` derives missing core beats from unused dossier claim ids when the outline prose is usable, refuses a blank outline `missing_core_beat`, and normalizes model-produced topics/evidence/roles deterministically against the pinned vocabulary (audience is brief-derived and validated at `blog.start`/`blog.contract_build`) |
| `CLAIM_BATCH_CAP` | constant change | `crates/actions/src/blog_start.rs:62` 3 → 8, with `:460-478` |
| `blog.research_compose` | builtin action (to create) | the loop's collected `{"output": "<JSON text>"}` rows → the flattened `[ResearchRef]` the merge consumes; `invalid_research_item` names the iteration; also renders `outline_vocabulary` scalar guidance from the fetched vocabulary |
| `blog.dossier_merge` | builtin action (reuse) | composed research refs → one content-addressed dossier reference |
| `tool_permitted` | platform change | the executor's resolved-surface predicate, extracted from `drive` and used for every model-named tool; R07.4 tests it against the researcher's real `tools` array |
| `ready_nodes` | platform change | a body→loop back-edge is not an entry condition, so a condition-entered loop (the R06 and R07 graphs) becomes ready; test `foreach_outputs.rs::a_condition_entered_loop_becomes_ready` |
| `catalogue.yaml` | seed (change) | a published `blog.research` row beside `:79`; drift test |
| `crates/actions/tests/blog_evidence.rs` | test (to create) | R07.1, R07.3, R07.4, R07.5 |
| `crates/workflow/tests/blog_fanout.rs` | test (to create) | R07.2 |

The seven active `research.*` action implementations (plus the retired fail-closed book query) are B03's and are referenced here, not restated.
B08's foreach binding is referenced, not restated. No parallel node is added.

## Acceptance criteria

```gherkin
Feature: Research fans out per claim

  @verify=R07.1
  Scenario: The plan partitions deterministically
    Given a brief with eight sources and three artefacts
    When blog.research_plan runs twice
    Then it returns the same at most eight items, each naming a question and candidate source ids

  @verify=R07.2
  Scenario: Each item binds its own researcher
    Given a research plan with four items
    When blog.research runs
    Then four researcher agent rows exist and each input carries its own item and no other item's sources

  @verify=R07.3
  Scenario: Collected evidence merges once
    Given the collected research outputs
    When blog.dossier_merge runs twice on the same reference
    Then stable ids are assigned and both calls return the same dossier id

  @verify=R07.4
  Scenario: The tool gate is pinned
    Given a researcher naming an action outside research.* or a capability without it
    When the agent calls the tool
    Then the call is refused with action-not-found and the refusing gate is asserted

  @verify=R07.5
  Scenario: Above the claim cap is a typed split
    Given claim_batches is nine and the cap is eight
    When blog.start runs
    Then it returns NEEDS-SPLIT and starts no run
```

Verify: R07.1 — `crates/actions/tests/blog_evidence.rs::research_plan_partitions_deterministically` (to create)
Verify: R07.2 — `crates/workflow/tests/blog_fanout.rs::each_item_binds_its_researcher` (to create)
Verify: R07.3 — `crates/actions/tests/blog_evidence.rs::collected_evidence_merges_once` (to create)
Verify: R07.4 — `crates/actions/tests/blog_evidence.rs::researcher_tool_gate_refuses` (to create)
Verify: R07.5 — `crates/actions/tests/blog_evidence.rs::claim_cap_split` (to create)

## Dependencies

| Edge | Type | What R07 needs |
|---|---|---|
| B03 | hard | the seven active `research.*` actions and their typed `unavailable` semantics |
| B08 | hard | foreach binding; the loop cannot give each researcher its item without it |
| B04 | soft | the dossier and per-claim addressing the merge writes into |
| B05 | downstream | authoring consumes the merged dossier; R07 runs before it |
| R09 | soft | typed rows and atomic row+document merge; R07's idempotence holds either way |
| R11 | downstream | the variable-N run exercises eight research items |
| #1979 | unit | this plan is a slice of the phase-3 delivery unit |

## Out of scope

- Implementing the active `research.*` actions (B03).
- Typed evidence tables, row/document parity and cross-article queries (R09).
- Parallel research; the engine is serial and this plan does not add concurrency.
- The literature provider itself; a missing provider stays a typed `unavailable`.
- Authoring, synthesis and the framing count (R06/B05).
- Review, convergence and certification (R08/B06).

## Open questions

1. **Partition granularity.** When two questions share every source, are they one item or two? The
   grouping rule must be fixed by the test, because it decides the item count and therefore the
   number of researcher runs.
2. **`claim_batches` versus research items.** Is `claim_batches` in `blog.start` the same count as
   the research plan's item count, or a separate commission field? The cap at `blog_start.rs:62`
   reads as the former; the mapping to `max_items` must be explicit.
3. **Which gate refuses an unlisted tool — resolved.** The executor's resolved-surface predicate
   (`crates/actions/src/workflow/agent.rs::tool_permitted`) is the one gate before dispatch; the
   registry is the second, after dispatch. R07.4 now tests the executor predicate against the
   researcher node's real `tools` array.
4. **Two caps or one.** Does the action enforce `max_items <= 8` on its own input, or only
   `blog.start` enforce the cap? Two authorities for one bound invite drift.
5. **Merge reference ordering.** Does the merge reference include the ordered item outputs, so a
   reordered plan changes the id, or a set, so it does not? Stable ids depend on the answer.
6. **Closed tool schemas.** The researcher's seven active tools carry permissive `{"type":"object"}`
   stubs today. The name gate refuses an unlisted action, but a malformed argument reaches the
   action's own closed schema instead of being refused at the agent boundary. A shared schema
   source both crates can depend on would close it; it is not in this lane.
