# B05 — Divergent authoring

Unit: #1711. Programme rollup: #1709. Baseline: `main@d8bb574bb927b90678a7858af2de4b84db610d0c`,
measured 2026-12-06. Depends on B04 and B09.

## Context

B05 owns BLOG-SPEC §2 (the five series and their word targets), §3 (the seven-beat argument shape,
the boundary rule, and the claim/falsifier pair), §14 (anti-patterns that the authoring stage must
make structurally impossible) and §15 step 3 (draft against the dossier). Its job is the step
between a commissioned outline and a single reviewable draft: one to five framings write only the
argumentative core, a fresh judge ranks them, and one synthesiser turns the winning parts into the
one article. Research, evidence acquisition and publication belong to B03, B06 and B07.

## Current state

Today the authoring step is a single writer working from prose rules, not from a workflow.

- `nonagentic_homepage/.claude/skills/blog-authoring/SKILL.md`, "Working from the dossier": one
  agent reads `docs/blog/research/<slug>.toml` and drafts the piece. There is one draft, one
  framing, and no comparison.
- `docs/BLOG-SPEC.md` §15 step 3: "Draft against the dossier ... an agent asked to do both returns
  confident, uncheckable prose." Research and writing are separated; divergent authoring is not
  part of the spec yet.
- `docs/BLOG-SPEC.md` §3 states the boundary rule and the claim/falsifier pair; §14 lists "an
  analogy with no falsifier" as an anti-pattern. Both are instructions to a writer.
- `nonagentic_homepage/.claude/skills/blog-authoring/SKILL.md`, "Before you claim it is done":
  `scripts/blog_check.py` validates citations against the dossier, and the skill states that the
  checker "does not judge tone, honesty or whether the argument holds". No machine check today
  inspects the `transfer` boundary or the `frontier` falsifier.
- In this repo the primitives exist and are unused for authoring: `agent.run`
  (`crates/actions/src/workflow/agent.rs`), a count-only `Loop` (`crates/workflow/src/engine.rs`),
  prompt budgets that refuse rather than truncate (`crates/actions/src/prompt/mod.rs`), and
  procedure nodes that start a child workflow (`crates/actions/src/process/call.rs`,
  `process.call`). There is no `blog.divergent_authoring` workflow, no framing/judge/synthesiser
  agent, and no per-beat dossier slice tool. `blog.dossier_slice` is absent and is owned by B04.

## Target design

One process per commissioned article, keyed `blog.article_authoring`, whose procedure-node chain is
the published workflow `blog.divergent_authoring`. The workflow is **serial in v1**: no parallel
node exists, and the design does not pretend otherwise.

"Divergent" here means one to five different argument framings over different dossier slices. It does not
mean sampling the same prompt several times, and the design does not claim an n-best facility the
engine does not have.

### The framings

One to five framings (`FRAMING_CAP = 5`), resolved by `blog.framings_plan` into ordered seeds and
bound item-by-item into the `cores` loop (`loops.cores.item.slot`, `framing_id` and
`argument_from`); a commission requesting more than the cap gets a terminal `NEEDS-SPLIT` instead
of a dropped framing.

| Slot | Framing id | What the writer argues from | The core it must produce |
|---|---|---|---|
| A | `constraint-first` | The governing constraint: the process holds the controls, the resource bound, the licence boundary | claim, transfer, mechanism, frontier |
| B | `practitioner-lesson` | A dated defect or measurement, generalised to a class of error and the rule that prevents the class | claim, transfer, mechanism, frontier |
| C | `measured-mechanism` | A mechanism in code plus the measurement that shows it working | claim, transfer, mechanism, frontier |
| D | `contrarian-case` | The strongest objection to the prevailing claim, and precisely what survives it | claim, transfer, mechanism, frontier |
| E | `decision-trajectory` | The sequence of choices an operator faces and why each follows the one before | claim, transfer, mechanism, frontier |

Each slot holds one `agent.run` for one `blog-argument-writer` and writes one
`blog.argument_core` document. A slot writes **only** beats 1, 3, 4 and 6. It does not write
`classical` (2), `evidence` (5), `action` (7), the questions block, or front matter. Five cores
are not five drafts; they are the contested middle of one article.

The writer, judge and synthesiser prompts (`crates/workflow/src/blog.rs, WRITER_SYSTEM,
JUDGE_SYSTEM, SYNTHESISER_SYSTEM` and the seeded `blog.divergent_authoring` nodes) require one
JSON-only object with no prose or code fences: the writer returns `ArgumentCore` (`slot`, `framing`,
`sections`, `boundary`, `falsifier`); the judge returns `Judgement` (`ranking`, `scores`,
`disqualifications`, `merge_plan` with all seven beats, `reconciliation_notes`); the synthesiser
returns `ArticleDraft` (`sections` in beat order and `questions`). The drift test keeps the seeded
prompts equal to the Rust builders. The writer echoes the exact plan seed identifiers (`slot` is
the single capital letter and `framing` is the hyphenated framing id); `blog.cores_compose` and
`blog.check_merge_plan` also repair each collected core's identity from the planned seed of its
writer invocation when a local model echoes the article slug as `slot` or the slot letter as
`framing`, refusing a seed count mismatch (`core_plan_mismatch`) or a core naming another planned
seed (`core_identity_conflict`) without weakening the boundary/falsifier validation.

The authoring prompts also carry the publication-integrity contract (B-023 validator audit):
a dossier slice's `[[artefact]]` note records `capture_status` and `capture_date` extracted
deterministically from the stored capture body (`Status: design, 2026-12-02`), and the artefact
`date` is only the observation date. Design, planned, proposed, draft or unbuilt material must be
attributed to the design or proposal and never stated as built, working, live, implemented,
deployed or "works as designed". The prompts forbid process commentary (truncation, extraction,
word count, internal spec identifiers or paths, dossier/checker/agent/beat/skill, what was
read/fetched) and require the manifest `evidence` level to be coherent with the brief `rqs`
stances (`hypothesis` with `supports`/`refutes` is refused at review). The writer and synthesiser
prompts require natural design attribution (`a design document dated 2026-12-02 proposes …`,
`is designed as …`) and forbid capture-status/metadata vocabulary in prose (`capture status`,
`captured as of`, `capture_status`, `capture_date`, `capture metadata`); the claim map fails that
vocabulary deterministically as `process_leak`. The seeded catalogue mirrors the Rust prompts.

### Node chain

All nodes are procedure nodes around a single `agent.run` or a single deterministic tool, matching
the call boundary in `crates/actions/src/process/call.rs` (`process.call` starts the child run with
`parent_run_id` and `step_id`).

1. `framings` — tool `blog.framings_plan`. Reads the commission (series, audience, word target),
   the approved outline, and the dossier's beat map. Emits the one to five ordered framing seeds and, per
   core beat, the dossier slice id the writer is allowed to see. Refuses when a core beat has no
   slice row.
2. `cores` — a loop capped at five over the plan's framing seeds; its body `core` wraps one
   `agent.run` (`blog-argument-writer`) bound to its own seed item, and writes one
   `blog.argument_core` per framing.
3. `judge` — one `agent.run` (`blog-argument-judge`), a **fresh** run: its input is the collected
   core documents plus the rubric, and no writer conversation, reasoning or transcript. Emits
   `blog.judgement` — a ranking of the collected slots, one score per rubric axis, disqualifications, and a merge
   plan that assigns every beat 1–7 to a slot or to the dossier slice that supplies it.
4. `merge.guard` — tool `blog.check_merge_plan`. Deterministic. Rejects a plan that leaves a beat
   unassigned, selects a core with no named boundary in beat 3, or selects a core whose beat 6
   states no falsifier for beat 1.
5. `synthesise` — one `agent.run` (`blog-synthesiser`). Writes the single
   `blog.article_draft`: beats 1/3/4/6 from the merge plan's slots, beat 2 from the classical
   slice, beat 5 from the evidence slice, beat 7 from the audience/action row, then the closing
   `questions` block. When an optional slice (classical, evidence or action) is absent, the
   prompt still requires that beat in the fixed seven-beat order, derived from the merge plan and
   winning core without inventing a claim marker or citation. The writer and synthesiser carry
   the live v17 grounding and citation rules: every sentence that makes a factual claim about
   conveyor must be supported by a claim in the slices (prefer omitting a detail to overclaiming);
   every source id in the manifest contract `sources` must appear at least once as a proper
   citation marker (`{{cite:<source-id>, § <heading>}}` or `{{cite:<source-id>, <capture URL>}}`
   for a secondary source, `ch. N, pp. X–Y` for a primary source; never `ch. N` for a secondary
   source); a file-path locator is converted to its `§ <heading>` form and a citation is never
   dropped; **every** external/classical assertion sentence carries its own citation marker (one
   citation at the start of a paragraph does not cover later sentences), and design-only or
   requirement-only artefacts are stated with design/requirement attribution rather than
   unattributed present-tense mechanism prose; a `{{claim:…}}` marker is not a citation and does
   not satisfy the rule; an `origins` article meets the commission word target inside the
   1400–2200-word band; and prose carries no raw HTML or `<`/`>` characters (the mandatory
   `PROSE FORMAT RULE` on both prompts).
6. `shape.guard` — tool `blog.check_shape`. Asserts the seven `<section id>`s in fixed order:
   `claim`, `classical`, `transfer`, `mechanism`, `evidence`, `frontier`, `action`; then a
   `questions` section of 3–5 Q&A pairs, each answer ≤60 words; and that `claim` is verbatim the
   manifest `claim:`. A malformed draft is refused `shape_invalid` before anything renders.
7. `render` — action `blog.render`, after `shape.guard`. Renders the validated draft into the
   stored article document and is the workflow's LAST node, handing the parent its `RenderOut`
   (`html`, `sha256`, `document_id`).

### The rules made structural

- **Boundary.** Beat 3 must contain a clause naming what does **not** transfer. `blog.check_merge_plan`
  reads the selected core and rejects `boundary_missing` before the synthesiser runs. The boundary
  is not left to the synthesiser's judgement in prose.
- **Claim/falsifier pair.** Beat 1 and beat 6 are one unit. A claim whose `frontier` names no
  observation that would prove it wrong is rejected `falsifier_missing`. A claim with no falsifier
  is not publishable, not merely weak.
- **Disqualification is finite.** If no core qualifies, the run ends `no_qualifying_core` and the
  card returns to B02. The workflow never synthesises from a disqualified core, and never falls
  back to a single unframed writer.
- **Context is sliced.** A writer's prompt is the outline plus one `blog.dossier_slice` per beat it
  writes. It never receives the whole dossier. The judge gets the cores, not the dossier. The
  synthesiser gets the merge plan, the winning core and the three remaining slices when the
  dossier supplies them; an absent optional slice still requires its beat from the merge plan and
  winning core. Slice granularity is B04's contract.
- **Over budget refuses.** `crates/actions/src/prompt/mod.rs` (`PromptError::BudgetExceeded`,
  `prompt_over_budget`) refuses, never truncates. A slice that does not fit fails the run; the
  remedy is a narrower slice in B04, not a larger budget or a shortened prompt.

### Framing count

The v1 ceiling is five framings (`FRAMING_CAP = 5`). `blog.framings_plan` returns a terminal
`NEEDS-SPLIT` result (requested count, cap 5) when a commission asks for more, and no agent starts.
`NEEDS-SPLIT` is a result, not an error: the card goes back to commissioning so the subject is
split across articles or the extra framing is dropped explicitly. The `cores` loop binds each
framing seed item from R06's item-binding `foreach`.

## Critical assessment

- **Serial is expensive and unavoidable here.** Up to five writers, one judge and one synthesiser
  are up to seven agent runs in sequence. There is no parallel node kind in the engine, so v1 pays the sum of
  the runtimes. For a single article that is acceptable; at programme cadence it is the throughput
  ceiling, and it is B08's problem, not a knob B05 can turn.
- **The loop binds each framing item.** The engine's item-binding loop hands iteration k its
  `loops.cores.item` framing seed (`slot`, `framing_id`, `argument_from`), so the writer body runs
  once per resolved framing instead of repeating one slot; the loop is capped at five.
- **No context chunking exists.** The only context control is the per-beat slice. If B04 ships a
  coarse dossier, the writer either gets more than its beat or overruns the prompt budget and is
  refused. Both outcomes are visible; neither is silently patched by truncation. That is the right
  failure, but it makes B05's quality a function of B04's slice design.
- **Agent caps bound the argument.** `agent.run` takes its bounds from the release anatomy and lets
  a node lower, never raise them (`cap_exceeds_bound`, `crates/actions/src/workflow/agent.rs`); the
  estate profiles are 8 turns / 20 tool calls / 300 s and 20 turns / 50 tool calls / 600 s (the
  scheduler node cap). v1 runs writers on the narrow profile and the judge and synthesiser on the
  wide one. A writer therefore
  cannot go looking for an artefact its slice omitted; the `mechanism` beat is bounded by evidence
  it was given. Thin slice means an open question in `frontier` or a refusal, never invention.
- **The judge is not independent in the epistemic sense.** It is a fresh run with no writer
  transcript — that is what "fresh" means here — but it is the same model family on the same local
  runtime. A ranked verdict is a scoring artefact, not proof that the winner is good. The hard
  rubric axis for the boundary and the deterministic merge guard are the structural defences; they
  catch absence, not weakness.
- **Local-model-only is a real quality risk.** A 1400–2200-word `origins` argument that must map a
  classical account, name where the mapping breaks, and state its own falsifier is the hardest form
  in the corpus. The judge and guards reduce the worst outcomes; they do not establish parity with
  a stronger hosted model. The plan must not claim it does.
- **The rubric can reward fluency.** Five axes (falsifiable claim, named boundary, evidence
  coverage, audience fit, retrieval-friendly headings) are scored by a model. A confidently written
  but weakly evidenced core can outrank a plain, well-evidenced one. The merge guard constrains what
  can be selected; it cannot rank evidence quality. A human or stronger-model spot check before
  publication remains necessary and is an open question.

## Tools and engine changes

B05 owns these; nothing here is claimed to exist.

| Artefact | Kind | Input → output |
|---|---|---|
| `blog.framings_plan` | tool | commission + outline + dossier beat map → one to five framing seeds and a beat-to-slice map, or `NEEDS-SPLIT` |
| `blog.check_merge_plan` | tool | `blog.judgement` + selected cores → pass, or `boundary_missing` / `falsifier_missing` / `beat_unassigned` |
| `blog.check_shape` | tool | `blog.article_draft` → ordered section ids, questions count/length, claim equality |
| `blog.argument_core` | document | slot, framing id, and exactly `claim`, `transfer` (with boundary), `mechanism`, `frontier` |
| `blog.judgement` | document | ranking, five axis scores, disqualifications, seven-beat merge plan, reconciliation notes |
| `blog.article_draft` | document | the single draft, seven sections plus `questions` |
| `blog-argument-writer` | agent | outline + four slices → one `blog.argument_core` (narrow profile) |
| `blog-argument-judge` | agent | the collected cores + rubric → `blog.judgement` (wide profile, fresh run) |
| `blog-synthesiser` | agent | merge plan + winning core + slices 2/5/7 → `blog.article_draft` (wide profile) |
| `blog.divergent_authoring` | workflow | the serial chain above |

`blog.dossier_slice` is **not** B05's. B04 owns it; B05 consumes it and blocks if it is absent.
`foreach` and any parallel node are **not** B05's: reference B08. No engine change is requested by
this plan.

## Reuse sources

- `crates/actions/src/workflow/agent.rs:agent.run` — runs every writer, judge and synthesiser; it
  takes its bounds from the release anatomy and lets a node lower, never raise them
  (`cap_exceeds_bound`).
- `crates/workflow/src/engine.rs:NodeOutcome::LoopItems` / `LoopState.items` — the item-binding loop
  that hands each `cores` iteration its framing seed.
- `crates/actions/src/prompt/mod.rs:PromptError::BudgetExceeded` / `prompt_over_budget` — the
  per-beat slice budget that refuses rather than truncates.
- `crates/actions/src/process/call.rs:process.call` — starts each child run with `parent_run_id`
  and `step_id`; every workflow node is a procedure node around one agent run or tool.
- `nonagentic_homepage/.claude/skills/blog-authoring/SKILL.md` — the current single-writer,
  dossier-driven drafting instruction that this workflow replaces.
- `docs/BLOG-SPEC.md` §3 (the boundary rule and claim/falsifier pair) and §14 (the anti-patterns) —
  the prose rules that `blog.check_merge_plan` makes structural.
- `blog.dossier_slice` — B04's tool, consumed one slice per beat; B05 blocks rather than reading
  the dossier whole.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| One to five divergent framings | Build `blog.framings_plan` and the `cores` loop over its seeds | the loop binds each framing seed item into its own writer run |
| Framings beyond five | Build a terminal `NEEDS-SPLIT` result | The implemented `requested_framings` range is 1..=5 (`FRAMING_CAP = 5`) |
| A fresh judge | Reuse `agent.run` as a new run | Its input is the collected cores plus the rubric, with no writer conversation or reasoning |
| Boundary and falsifier enforcement | Build `blog.check_merge_plan` | No machine check today inspects the `transfer` boundary or the `frontier` falsifier |
| Section order, questions block and claim equality | Build `blog.check_shape` | `scripts/blog_check.py` validates citations, not this draft shape |
| Procedure nodes around child runs | Reuse `process.call` | It already starts the child workflow with `parent_run_id` and `step_id` |
| Per-beat context | Reuse `blog.dossier_slice` (B04) | Slice granularity is B04's contract; B05 must not read the dossier whole |

## Risks

- **Serial authoring is expensive.** Five agent runs in sequence with no parallel node; for one
  article acceptable, at programme cadence the throughput ceiling. Mitigation: accepted for v1 and
  named as B08's problem, not a knob B05 can turn.
- **An item-less loop would fake divergence.** The `cores` loop binds each plan seed item
  (`loops.cores.item`), so every iteration names its own framing rather than repeating one slot.
- **A coarse B04 dossier slice.** The writer either receives more than its beat or overruns the
  prompt budget and is refused. Mitigation: both outcomes are visible, never silently patched by
  truncation; the remedy is a narrower slice in B04.
- **A repository-path claim is an artefact, not an external citation.** The writer and
  synthesiser prompts cite a claim whose locator names a conveyor repository path by its
  repository path or typed artefact ref in the mechanism/evidence beat, never as
  `{{cite:<source-id>, § ...}}`; an external citation uses only a section heading or capture URL
  of the captured external source, and the article gate refuses a repository-path section as a
  source section citation.
- **A thin slice bounds the argument.** The writer cannot fetch an omitted artefact, so the
  `mechanism` beat is limited to the evidence it was given. Mitigation: an open question in
  `frontier` or a refusal, never invention.
- **The judge is not epistemically independent.** It is a fresh run of the same model family on the
  same local runtime. Mitigation: the deterministic merge guard and the hard boundary axis catch
  absence, not weakness.
- **The rubric can reward fluency.** A confidently written but weakly evidenced core can outrank a
  plain, well-evidenced one. Mitigation: the merge guard constrains what can be selected; a human or
  stronger-model spot check before publication remains an open question.

## Acceptance criteria

```gherkin
Feature: Divergent authoring produces one article from one to five framings

  @verify=B05.1
  Scenario: One to five framings write only the argumentative core
    Given a commissioned article with an approved outline and a dossier that exposes one slice per beat
    When the blog.divergent_authoring workflow runs
    Then each framing slot holds a blog.argument_core with sections claim, transfer, mechanism and frontier only
    And no slot contains the classical, evidence or action beats, or a questions block
    And every slot was written by exactly one agent.run
  Verify: fixture b05-core-only asserts each argument_core section-id list equals ["claim","transfer","mechanism","frontier"] and that no draft exists before the synthesiser node.

  @verify=B05.2
  Scenario: A sixth framing returns NEEDS-SPLIT instead of being dropped
    Given a commission that requests six framings
    When the framings node resolves the plan
    Then the run returns NEEDS-SPLIT with requested=6 and cap=5
    And no writer, judge or synthesiser run starts
    And the workflow declares a `cores` loop capped at five framing seeds
  Verify: tool-unit test b05_framings_cap asserts the result kind is NEEDS-SPLIT and that the run has zero child agent runs.

  @verify=B05.3
  Scenario: A fresh judge ranks the cores and returns a merge plan
    Given one to five argument_core documents written in separate runs
    When the judge node runs
    Then the judge input contains every core and the rubric, and no writer conversation or reasoning
    And the judge run id differs from every writer run id
    And the result ranks every slot with one score per rubric axis
    And the merge plan assigns every beat 1 through 7 to a slot or a dossier slice
  Verify: fixture b05-judge-fresh asserts the judge prompt carries no writer messages and the judgement has five axis scores and seven beat assignments.

  @verify=B05.4
  Scenario: The synthesiser writes one article in the fixed section order
    Given a judge verdict whose merge plan assigns every beat
    When the synthesiser node runs
    Then the article has sections claim, classical, transfer, mechanism, evidence, frontier and action in that order
    And it closes with a questions section of three to five Q&A pairs whose answers are each at most 60 words
    And the claim section is verbatim the manifest claim field
  Verify: blog.check_shape on fixture b05-shape reports the seven ids in order, questions in 3..=5, max answer length <= 60 words, and claim equality true.

  @verify=B05.5
  Scenario: A transfer beat without a boundary is rejected
    Given a core whose transfer beat maps the classical account onto conveyor and names no property that fails to transfer
    When the merge guard checks a plan that selects it
    Then the core is disqualified with reason boundary_missing
    And the synthesiser does not run on that plan
    And if no other core qualifies the run ends no_qualifying_core without an article
  Verify: fixture b05-no-boundary asserts check_merge_plan returns boundary_missing and that no article_draft is written.

  @verify=B05.6
  Scenario: A claim without a falsifier is not publishable
    Given a core whose claim is one sentence
    And whose frontier beat names no observation that would prove the claim wrong
    When the merge guard checks a plan that selects it
    Then the core is disqualified with reason falsifier_missing
    And no draft reaches the B06 review handoff
  Verify: fixture b05-no-falsifier asserts the guard result and an empty review handoff.

  @verify=B05.7
  Scenario: Writers see one slice per beat and an over-budget prompt is refused
    Given a dossier whose full contents exceed the writer prompt budget
    When a writer node renders its prompt
    Then the prompt contains the outline and one dossier slice for each of claim, transfer, mechanism and frontier
    And it contains no slice for classical, evidence or action and no reference to the whole dossier
    And if one slice alone overruns the budget the run fails with prompt_over_budget and produces no prose
  Verify: fixture b05-slice-context asserts four slice ids and no dossier-wide reference in the rendered prompt; the over-budget variant returns the typed refusal, not a shortened prompt.
```
Verify B05.1: crates/workflow/tests/blog_divergent.rs::framings_write_only_the_core (to create)
Verify B05.2: crates/workflow/tests/blog_divergent.rs::above_cap_framing_returns_needs_split (to create)
Verify B05.3: crates/workflow/tests/blog_divergent.rs::fresh_judge_ranks_cores (to create)
Verify B05.4: crates/workflow/tests/blog_divergent.rs::synthesiser_writes_fixed_section_order (to create)
Verify B05.5: crates/workflow/tests/blog_divergent.rs::transfer_boundary_missing_rejected (to create)
Verify B05.6: crates/workflow/tests/blog_divergent.rs::claim_falsifier_missing_rejected (to create)
Verify B05.7: crates/workflow/tests/blog_divergent.rs::writer_slice_context_and_budget_refusal (to create)

## Dependencies

| Edge | Type | What B05 needs |
|---|---|---|
| B04 | hard | `blog.dossier_slice` and dossier rows addressable per beat; B05 blocks rather than reading the dossier whole |
| B09 | hard | section ids, questions block, front-matter and rendering contract the draft must satisfy |
| B02 | hard | the commission: series, audience, word target, approved outline |
| B08 | soft, future | `foreach` / item binding removes the five-slot cap; no B05 node depends on it in v1 |
| B06 | downstream | consumes `blog.article_draft`, `blog.judgement` and the merge plan as review evidence |
| B07 | downstream | publishes the accepted draft and verifies retrieval |
| #1711 | unit | this plan is delivered as a slice of the inception unit |

## Out of scope

- Research and evidence acquisition (B03); a missing source is B03's open question.
- The §13 review checklist and fact validation (B06).
- Front-matter, taxonomy, labels, rendering and accessibility (B09).
- Publication, OG card and retrieval verification (B07).
- Parallel execution of the framings; no parallel node exists and B05 does not build one.
- More than five framings.
- Any claim of model-independent judging or of quality parity with a stronger hosted model.

## Open questions

1. **Short series.** `development` is 600–1000 words; several framings (up to the five-framing
   cap) plus a judge may cost more than the piece is worth. Does the commission carry a
   `framings` selector (1..=5; e.g. 3 for `origins`/`progress`/`research`, 1 for `development`),
   or does B05 always pay the commissioned framing cost?
2. **Judge independence.** With a local-model-only runtime, is a fresh same-family judge enough, or
   must B06's fresh editor be the only scoring authority before publication?
3. **Merge-plan granularity.** Is beat-level provenance ("beat 4 from slot A") sufficient for the
   B06 reviewer, or does the plan need paragraph-level provenance?
4. **Slice budget.** What character budget per slice can B04 guarantee, so `blog-argument-writer`
   can be sized against the narrow profile instead of discovering the refusal at run time?
5. **Exhausted framings.** If every core is disqualified, is one re-commission (B02) the end
   of the lane, or does the card allow a second round of framings on the same outline?
