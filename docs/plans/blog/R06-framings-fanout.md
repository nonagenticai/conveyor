# R06 — Framings fan out to five

Unit: #1979 (phase 3). Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured
2026-12-09. Depends on B05 (hard) and B08 (hard).

## Context

R06 owns the divergence step of BLOG-SPEC §3 and §15 step 3 as amended by phase 3: a commission may
ask for up to five argument framings instead of the fixed three, one loop writes and collects N
argument cores, and a deterministic composer feeds them to the judge under the prompt budget. It
replaces B05's three fixed slots without changing what a core is (beats 1, 3, 4 and 6 only) or who
judges it (a fresh run seeing cores and rubric, never writer transcripts). Research, review and
typing the evidence belong to R07, R08 and R09.

## Current state

- `crates/workflow/src/blog.rs:33` declares `FRAMING_CAP = 3`; the module comment at `:7-10`
  states the cap lifts only with B08's item binding.
- `crates/workflow/src/blog.rs:77-93` `FRAMINGS` is a three-entry fixed array
  (`constraint-first`, `practitioner-lesson`, `measured-mechanism`).
- `crates/workflow/src/blog.rs:700-770` declares three fixed writer nodes `core.a`, `core.b`,
  `core.c`; the judge node's input is assembled inline from exactly those three.
- `blog.framings_plan` returns a terminal `NEEDS-SPLIT` above the cap (B05 § Framing count); it
  never returns a partial plan or drops a requested framing.
- `blog.check_merge_plan` validates the judge's A/B/C merge plan; its slot vocabulary is the three
  fixed ids, so a plan naming any other slot is not representable.
- No `blog.cores_compose` action exists. Nothing bounds the size of the judge prompt as the number
  of cores grows; today three cores are concatenated directly into the judge node input.
- The enabler is on the lane: `crates/workflow/src/engine.rs:72` carries
  `NodeOutcome::LoopItems(Vec<Value>)`; `crates/workflow/src/scheduler.rs:319-327` records
  `{"items": n, "foreach": [...]}`; `crates/workflow/src/engine.rs:722-752` binds
  `loops.<id>.item` and collects `loops.<id>.outputs` (`engine.rs:665-685`;
  `crates/workflow/tests/foreach_binding.rs:124-133` asserts the item binding). B05's fixed
  nodes predate this and have not been lifted.
- The prompt budget refuses rather than truncates: `crates/actions/src/prompt/mod.rs`
  (`prompt_over_budget`).

## Target design

- `FRAMING_CAP = 5`. `blog.framings_plan` returns 1..=5 seeds; each seed is
  `{slot, framing_id, argument_from}`. The three measured ids stay. Two added ids are proposed —
  `contrarian-case` (argue from the strongest objection and what survives it) and
  `decision-trajectory` (argue from the sequence of choices an operator faces) — with the ids
  settled at delivery; the count and the deterministic derivation are fixed here.
- Above five the plan returns `NEEDS-SPLIT {requested, cap: 5}` and starts no writer.
- The workflow replaces `core.a`/`core.b`/`core.c` with one loop node `cores`:
  `items = {{steps.1.output.plan.seeds}}`, `max_iterations = 5`. The body is one writer agent
  node `core` whose input binds `{{loops.cores.item}}`; the collected array is
  `loops.cores.outputs`. The loop is serial (B08): five framings are five sequential runs.
- New builtin action `blog.cores_compose`: input `{cores, rubric}`; output one judge prompt in
  iteration order; refuses `prompt_over_budget` when the composed prompt exceeds the budget and
  starts no judge. The judge node's input is the composer output; it still sees core documents
  only, never a writer transcript.
- **A completed node is addressable by id.** `steps.<n>` is a recorded-position index, and each
  loop iteration records fresh positions and resets the body's attempts, so after an N-item loop
  every downstream position depends on N (`crates/domain/src/template.rs:14`, `:250-275`;
  `crates/actions/src/workflow/node.rs:912`). The workflow therefore gains the `nodes.<id>.output`
  root: a completed node's recorded output, keyed by the node id in the document. The chain after
  the loop names nodes, never positions: composer input `{{loops.cores.outputs}}` → judge input
  `{{nodes.cores_compose.output.prompt}}` → merge guard `{{nodes.judge.output.output}}` →
  synthesiser `{{nodes.judge.output.output}}` / `{{nodes.cores_compose.output.prompt}}` → shape
  guard `{{nodes.synthesise.output.output}}`. A reference to an id that has not run is a typed
  refusal, never an empty value. The synthesiser reads the composed prompt as a string because the
  resolver refuses an array embedded in text.
- `blog.check_merge_plan` takes its slot vocabulary from the collected core slot ids. A plan naming
  an unknown slot is refused `slot_unknown`; a selected core with no boundary or no falsifier is
  still disqualified `boundary_missing` / `falsifier_missing`, with the slot named.
- A one-framing commission runs a one-item loop; the plan records `divergence_slots: 1`. There is
  no separate single-framing path, so the same guards run.
- The seeded `blog.divergent_authoring` row (`seed/processes/workflows/catalogue.yaml:79`) is
  re-seeded with the new graph, and the workflow drift test compares the seed to
  `blog::definition()` in the same change.

## Critical assessment

- **Foreach is serial.** B08's binding carries values through a loop but does not parallelise it
  (`crates/workflow/src/engine.rs:256-294` still emits one step per advance). Five framings buy
  divergence and context isolation, not wall-clock. The plan must not claim a speedup.
- **The composer is the only honest budget gate.** If the judge input were concatenated ad hoc, the
  overrun would surface at the model provider or not at all. Refusing at compose time is the one
  place the N-core prompt size is known before a run starts.
- **Five cores can simply not fit.** A five-framing commission may end in `prompt_over_budget`.
  That is accepted: the remedy is narrower cores on B05's slice contract, not truncation and not
  dropping a core before ranking. Dropping a core would silently reintroduce the three-slot cap.
- **The two new framings are a design act.** `blog.framings_plan` must derive them
  deterministically from the commission and beat map; if it merely paraphrases the existing three,
  "five framings" is five copies of the same argument. The framing ids and their `argument_from`
  contract are what the test inspects.
- **The merge guard is only as good as its slot vocabulary.** A lazy change that still validates
  A/B/C would pass a plan that never ranked slot E. Slot ids must be checked against the collected
  outputs, not against a constant list.
- **Seed drift is live hazard, not a future one.** The code graph changes under a key that already
  exists; an unmodified catalogue row runs the old three-node graph while the code claims five.
- **`NEEDS-SPLIT` stays a result, not an error.** Above five the card returns to commissioning; the
  workflow does not start a partial batch and call it divergence.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `blog.framings_plan` | builtin action (change) | commission + beat map → 1..=5 seeds, or `NEEDS-SPLIT {requested, cap: 5}` |
| `blog.cores_compose` | builtin action (to create) | collected cores + rubric → one judge prompt; `prompt_over_budget` refusal |
| `blog.check_merge_plan` | builtin action (change) | merge plan + collected cores → pass; `slot_unknown`, `boundary_missing`, `falsifier_missing` |
| `blog.divergent_authoring` | workflow (change) | loop `framings` (body `core`) replaces `core.a/b/c`; judge consumes the composer output |
| `nodes.<id>.output` | platform change (to create) | `TemplateCtx.nodes` + `Engine::completed_outputs()`; a completed node's output by id, typed refusal for an id that has not run |
| `catalogue.yaml` | seed (change) | re-seeded `blog.divergent_authoring` row; drift test compares it to `blog::definition()` |
| `crates/workflow/tests/blog_fanout.rs` | test (to create) | the six acceptance scenarios |

B08's foreach binding is referenced, not restated: the loop, `loops.<id>.item` and
`loops.<id>.outputs` are B08's contract. No parallel node is added. The `nodes.<id>` root is this
plan's own small platform change: `TemplateCtx` gains the map, `bound_ctx` fills it from the
engine's recorded outputs, and the resolver refuses an id that has not run — without it the
post-loop chain cannot name the composer or the judge at all.

## Acceptance criteria

```gherkin
Feature: Divergence scales with the commission

  @verify=R06.1
  Scenario: Five framings fan out and collect
    Given a commission requesting five framings and a resolved beat map
    When blog.divergent_authoring runs
    Then the plan carries five framing seeds and the loop writes five distinct cores
    And the judge prompt carries all five collected cores

  @verify=R06.2
  Scenario: Above the cap is a typed split
    Given a commission requesting six framings and a cap of five
    When the framings plan runs
    Then it returns NEEDS-SPLIT with requested and cap and no writer starts

  @verify=R06.3
  Scenario: The judge prompt is bounded
    Given five collected cores whose composed prompt exceeds the character budget
    When blog.cores_compose runs
    Then it refuses with prompt_over_budget and no judge run starts

  @verify=R06.4
  Scenario: The merge guard sees N cores
    Given a merge plan naming a core with no boundary or no falsifier
    When blog.check_merge_plan runs
    Then it disqualifies that core and the synthesiser does not start

  @verify=R06.5
  Scenario: A one-framing commission is explicit
    Given requested_framings is one
    When the workflow runs
    Then one writer, one core, the judge and the synthesiser proceed and the plan records that divergence was one slot

  @verify=R06.6
  Scenario: A completed node is addressable by id
    Given a five-item loop followed by a composer, a judge and a merge guard
    When the judge's template names nodes.cores_compose.output and the guard names nodes.judge.output
    Then each resolves to the named node's recorded output
    And a reference to an id that has not run is refused with a typed error
```

Verify: R06.1 — `crates/workflow/tests/blog_fanout.rs::five_framings_fan_out_and_collect` (to create)
Verify: R06.2 — `crates/workflow/tests/blog_fanout.rs::above_cap_is_a_typed_split` (to create)
Verify: R06.3 — `crates/workflow/tests/blog_fanout.rs::judge_prompt_budget_refused` (to create)
Verify: R06.4 — `crates/workflow/tests/blog_fanout.rs::merge_guard_sees_n_cores` (to create)
Verify: R06.5 — `crates/workflow/tests/blog_fanout.rs::one_framing_is_explicit` (to create)
Verify: R06.6 — `crates/workflow/tests/blog_fanout.rs::completed_node_is_addressable_by_id` and `::post_loop_templates_resolve_with_the_builtin_resolver` (to create)

## Dependencies

| Edge | Type | What R06 needs |
|---|---|---|
| B05 | hard | the framing, writer, judge and merge-guard contract; only the slot count and node shape change |
| B08 | hard | foreach binding (`loops.<id>.item`, `loops.<id>.outputs`); without it the cap stays 3 |
| B09 | soft | the prompt budget the composer enforces |
| R07 | none | research precedes authoring but R06 consumes a resolved beat map either way |
| R08 | downstream | review consumes the synthesised draft; unchanged by the framing count |
| R09 | soft | the merge guard's findings feed the typed evidence ledger |
| R11 | downstream | the variable-N integration run exercises five framings |
| #1979 | unit | this plan is a slice of the phase-3 delivery unit |

## Out of scope

- Parallel execution of framings; B08's engine stays serial and this plan does not build one.
- More than five framings, and any framing selector beyond the requested count.
- Changing the writer's core beats, the judge rubric or the synthesiser's prompt.
- Research partitioning and evidence acquisition (R07).
- Per-sentence review and convergence (R08).
- Writing the judge prompt as a stored document rather than the node input (see open questions).

## Open questions

1. **The two added framing ids.** `contrarian-case` and `decision-trajectory` are proposals; the
   owner settles the ids and their `argument_from` contracts before the plan is estimated.
2. **The composer budget.** Is it the same character budget as the writer prompt, or a distinct
   judge-prompt budget? The refusal code is shared; the value is not.
3. **Prompt as document.** Should `blog.cores_compose` store the composed prompt as a `text/plain`
   document so the judge input has a hash in the trace, or return it inline into the node input?
4. **One-item loop.** Does B08's binding accept a one-element array and take `Done` after the
   single iteration? A one-framing commission depends on it; if not, R06 blocks on B08.
5. **Re-seed mechanics.** Does catalogue seeding rewrite the `blog.divergent_authoring` row in
   place or append a new published row, and which drift test asserts the seeded graph equals
   `blog::definition()`?
