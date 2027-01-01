# B06 — Review and fact/statement validation

## Context

B06 owns `BLOG-SPEC.md` §13 (the per-article review checklist) and §14 (anti-patterns): the rung
on which a drafted article is checked, judged, corrected and re-checked before publication. The
spec is the authority; the checker is its port. This plan fixes the decision-rung split of the
checklist as amended 2026-12-06, names the deterministic Rust actions, the L2 editorial judgement
and the row-5 claim/artefact verifier, and bounds the correction loop.

B06 covers the **16-row** checklist: rows 1–16. Rows 17–19 are the figure rows of §11 and belong
to B09. Row 15 (the manifest names its dossier, required unconditionally with no publication-date
gate) is deterministic, but its rule lives in the research ledger owned by B03/B04; B06 executes
it, it does not re-judge it.

## Current state

- `scripts/blog_check.py:check_article` (site repo, `nonagenticai/nonagentic_homepage`) is today's
  deterministic checker. It validates the manifest keys and ranges, the taxonomy/role/RQ vocabulary,
  source ids and the declared-versus-cited sets, slug/i18n collisions, the seven beats and their
  order, the closing `questions` block, word bands and the OG card. `check_register` (line 421)
  rejects a moved RQ status with no article. That pre-parity authority gated the dossier row on
  `RESEARCH_SINCE = date(2026, 12, 7)` (line 54); the ported authority requires `research:` for
  every article with no publication-date gate (only the reviewed `research-exempt` constant
  exempts).
- The Python deliberately does **not** judge tone or whether the argument holds (module docstring,
  lines 16–18). Those rows are the spec's review checklist, applied by a fresh agent (§15 step 6,
  `blog-editor`). Today that is a prose instruction, not an executable gate.
- Row 5 ("every conveyor claim has a dated artefact") has no mechanical implementation: the
  Python checks citations but not conveyor sentences against a dossier.
- No Rust blog crate or blog actions exist in conveyor today. The target actions below are new.
- Conveyor's procedure domain already defines the judge: `Inspection::Checker` with the closed rule
  set `CheckerRule::{Always, NonEmpty}` (`crates/domain/src/procedure.rs`). The workflow engine
  plans at most one `Step` at a time and records each executed node in a `run_step` row
  (`crates/workflow/src/engine.rs`, `Step`, `RecordedStep`). Actions are declared as `ActionSpec`
  and registered through `registry()` / `assert_registry_consistent()`
  (`crates/actions/src/registry.rs`).

## Target design

One review workflow per article, after the drafting stage of B05. The rungs are ordered so a
mechanical defect never reaches an agent and an editorial verdict never moves run state.

### 3.1 Rung split of the 16 rows

| §13 row | Check | Rung | Mechanism |
|---|---|---|---|
| 1 | Seven beats present, in order, fixed ids | L0 | `blog.check` |
| 2 | `claim:` verbatim in the lede | L0 | `blog.check` |
| 3 | `transfer` names what does not transfer | L0 + L2 | L0: section present and non-empty; L2: boundary named |
| 4 | Citations resolve to chapter/page and a `sources.toml` id | L0 | `blog.check` |
| 5 | Every conveyor claim has a dated artefact | L0 + verifier | `blog.claim_map` join; unresolved to fresh verifier |
| 6 | `evidence:` matches what the piece shows | L0 + L2 | L0: value in taxonomy; L2: level matches |
| 7 | RQ stance recorded; register updated if status moved | L0 | `blog.check` (`check_register`) |
| 8 | `share-text` stands alone | L0 | `blog.check` (length, hashtags, context-free phrase rules) |
| 9 | `blog_check.py --check` exits 0 | L0 | `blog.check` |
| 10 | `make verify` green, `dist/` committed | L0 | `blog.index_check` |
| 11 | OG card committed | L0 | `blog.check` / `blog.index_check` |
| 12 | First 40 words answer the title | L0 + L2 | L0: extract the first 40 visible words; L2: they answer the title |
| 13 | Every page in `dist/sitemap.xml` | L0 | `blog.index_check` |
| 14 | Article count below the 1000-page cap | L0 | `blog.index_check` |
| 15 | Dossier named; every citation covered by a claim | L0 | `blog.check` calls the B03/B04 dossier ledger |
| 16 | Article appears in `dist/blog/feed.xml` with canonical URL | L0 | `blog.index_check` |

**L0 — deterministic, `crates/blog`.** `blog.check` is a port of `check_article`; the spec is the
authority and any disagreement is a checker defect, not a spec defect. It emits findings with
`slug`, `rule`, `level` and `message`, and never a tone or argument verdict.

**L2 — judgement, fresh `blog-editor` run.** Rows 3, 6 and 12 plus `status_fidelity` (row 5: no
design/planned/unbuilt material presented as built or working, and dates follow the source
capture metadata rather than the observation date) and `process_leak` (row 32: no process diary
or internal machinery vocabulary) are judged by an editor agent that was not the writer's run.
Each verdict is one of `PASS | FAIL | UNVERIFIABLE` and must carry the quoted evidence it judged
(the transfer sentence, the evidence-bearing sentence, the first 40 words, or the leaking /
misstated sentence); `review_target` collects every failing beat from all failed convergence
sentences, the editor failure and beat-mappable check errors (locating quotes in the authored beat
and falling back to the row's structural beat), grouped per beat with its minimal slice. A verdict
without a quote is refused. The editor, verifier and fixer
prompts (`crates/workflow/src/blog_review.rs, EDITOR_SYSTEM, VERIFIER_SYSTEM, FIXER_SYSTEM` and
the seeded `blog.review` nodes) require one JSON-only object with no prose or code fences:
`EditorVerdict` (`row`, `verdict`, `quote`, `reason`, and `failures`: every failing sentence, each
with its own `row`, `quote` and `reason`), the verifier verdict (`sentence`, `verdict`, `reason`, `artefact`) and `FixerRequest` (`failing_beat`, `replacement`,
`slice_claim_ids`). The editor user prompt carries the manifest `sources`, `evidence`, `rqs` and
`published` fields and the dossier capture metadata; the editor fails row `evidence` when
`evidence: hypothesis` coexists with an RQ `supports` or `refutes` stance.

Before review, the research hand-off (`blog.beat_slices`) and `blog.contract_build` derive the
highest justified evidence level from the dossier's dated artefact metadata: design/unbuilt
records, repository-path documents and short external definitions justify `hypothesis` only, a
dated deployment/pull-request/migration justifies `demonstrated`, and a dated metric justifies
`measured`. The manifest evidence is capped to that level and an RQ `supports`/`refutes` stance on
hypothesis evidence is recorded as `context`; #3275's publish rule still moves RQ status only on
`demonstrated` or `measured`. A repository-path artefact takes its `capture_status`/`capture_date`
from the repository document's own header/front matter/dated heading while its `date` stays the
observation date. The publish step takes its register edit and backlog row RQ stances from the
effective contract `rqs`, so a downgraded stance never conflicts with the article manifest.

The editor also enforces the live v11 manifest citation parity rule (the editor user prompt
names the declared ids as `Declared manifest \`sources:\` ids: {{run.inputs.contract.sources}}`):
every id listed in the manifest contract `sources` (the front-matter `sources:` line) must appear
at least once in the body as a proper citation marker, `{{cite:<source-id>, § <heading>}}` or
`{{cite:<source-id>, <capture URL>}}` for a secondary source (never `ch. N`) or
`{{cite:<source-id>, ch. N, pp. X–Y}}` for a primary source, rendering to
`<span class="cite">(<source-id>, <locator>)</span>`. The checker counts a citation only when the
span text starts with the exact source id, a comma, then a locator beginning `ch. N`, `§ N` or
`§ <heading>`, `pt. N`, `p. N`/`pp. N`, or `http(s)://`; a `{{claim:…}}` marker is not a citation.
The editor judges only citation presence: it does not fail an attribution mismatch or require
undeclared ids. An uncited declared source returns `fail` at row `evidence` (row 6), quoting the
exact sentence where the citation belongs and naming the missing source id in `reason`. The fixer
carries the matching live v11 `CITATION FIX RULE`: on a citation finding (`check_finding` message
`lists '<source-id>' in sources: but never cites it (a book list is not a citation)` or rule
`sources.declared_not_cited`, `sources.cited_not_declared`, `sources.citation_outside_span`) the
replacement must add a proper citation marker for that exact source id copied from the dossier
slice — never merely reword prose, never drop the source, never copy a file path into the marker.
A claim whose `sections` locator is a conveyor repository path (for example
`sections = "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"`) is a repository-artefact claim,
not an external source section: the fixer/editor never derive a `{{cite:<source-id>, § <heading>}}`
from it. When the dossier also records a captured external `url`, the fixer cites
`{{cite:<source-id>, <capture URL>}}` (for example the live `https://www.lean.org/...` capture);
otherwise it cites the repository document by its path or typed artefact ref with its
`{{claim:<stable-id>}}` marker. The ledger refuses both a repository-path section and a
repository-document URL as an external source citation, and `blog.review_target` carries this
deterministic locator guidance from the dossier; a declared source whose claims are only
repository paths and carry no captured external locator fails fast with
`dossier_source_misattributed` instead of looping the fixer. A `{{claim:…}}` marker is insufficient
for an external source citation.

**Row 5 — join, then verify.** `blog.claim_map` splits the body into sentences, classifies the
conveyor assertions, and joins each to dossier claims and their artefacts. A resolved sentence
names a claim id and a dated artefact. Each unresolved sentence is handed to a fresh
`blog-fact-verifier` run with the exact sentence and the candidate dossier rows (including each
candidate artefact's `note`, which may carry `capture_status` and `capture_date`). A sentence whose
only candidate is an **open** question is a failed assertion, not a pass. Deterministic guards
fail a sentence carrying process commentary (`process_leak`), presenting design/planned/unbuilt
material as built (`unbuilt_as_built`), or calling the observation date the document date
(`observation_date_as_document_date`); like a failed verifier verdict, the failure routes the
containing beat to the bounded fixer and is re-verified on the next attempt. One form of
built wording is neither failed nor resolved: the time condition of an instruction (`define a
measurement plan before the design is deployed`), recognised as a whole clause. It goes to the
verifier with the matched phrase, even when it carries a claim marker. Every other built phrase
near before/after/once/when/until/if still fails. When the failing
sentence's reason is `process_leak` and the dossier's own `[[open_question]]` carries process
commentary (truncation, `SPEC_V2.md`, word count, what was read), `blog.review_target` fails fast
with `dossier_process_leak` naming the leaking dossier row and label: the defect belongs to the
dossier/research step, not article prose. An editor row-`evidence` failure naming the frozen
manifest evidence/RQ fields (for example `evidence: demonstrated` with `RQ-8:supports` against a
design-only article) fails fast with `contract_evidence_incoherence` naming the frozen fields,
never the fixer; the generic evidence-row and citation-row failures still route to the fixer.

**Frozen manifest claim.** The `claim` beat carries the contract claim verbatim (`blog.render`
refuses `claim_absent_from_lede` otherwise), so `blog.review_target` never returns the frozen
`claim` beat to the fixer and `blog.review_fix` refuses a patch whose `failing_beat` is `claim`
(`frozen_claim_immutable`). When the frozen present-tense claim sentence itself is flagged
`unbuilt_as_built` against design-only artefacts (`capture_status=design`), review fails fast
with `contract_claim_incoherence` naming the frozen claim and the design capture status: the
defect is the brief claim versus the evidence status, not article prose the fixer can rewrite.
The deterministic and verifier guards recognise honest design attribution (`is designed as`,
`designed as`, `a design document dated 2026-12-02 proposes …`) while still failing unhedged
present-tense implementation claims (`works as designed`, `is live/implemented/deployed`);
capture-status vocabulary (`capture status`, `captured as of`, `capture_status`, `capture_date`,
`capture metadata`) fails `process_leak` deterministically and is forbidden in the writer and
synthesiser prompts.

**Correction.** Each round targets **every failing beat**: `blog.review_target` groups all failed
convergence sentences, the editor failure and beat-mappable deterministic check error findings by
beat with that beat's minimal slice, and the seeded `blog.review` graph runs one fixer call per
targeted beat through a bounded per-beat loop (`FIX_TARGET_CAP`). `blog.review_fix` applies the
batch, reports `changed_beats`, `unchanged_beats` and `requested_beats`, and refuses with
`review_fix_no_progress` when every requested replacement is unchanged (naming the unchanged beats)
instead of rendering the identical article and retrying the same target for three rounds; a batch
with at least one changed beat proceeds, so an unchanged beat never blocks the repaired beats.
`blog-fixer` receives only the failing beat, its failure list and `blog.dossier_slice` of the
claims that beat depends on; it may change that beat only and must repair every listed failing
sentence or check finding. It may delete a sentence the slice cannot support (in `classical` it
deletes or cites) while the article stays within its series minimum. That limit is per article
(`review_fix_word_shrink`), so `blog.review_target` measures the article exactly as the guard does and
gives each targeted beat its share of the words the round may remove. A slice derived because the
hand-off carried none also holds the claims the beat's own `{{claim:…}}` markers name.
`blog.claim_map` returns `verbatim_claims`, the marked, design-attributed sentences that reproduce
a dossier claim word for word; the editor prompt lists them so `status_fidelity` does not reject
the dossier's own wording, and that pass covers only a sentence identical to a listed one. The list never changes a verdict. After each fix, the seeded
`blog.review` graph renders the corrected sections (`blog.render`), runs the deterministic
`blog.check` on that rendered HTML with the vocabulary, and records the attempt through
`blog.review_recheck` with the typed check result: a clean check derives `Passed`; otherwise the
attempt is `StillFailing` with the editor's verdict and the first error message as its finding.
The re-check loop is bounded at **three attempts**: `Passed` routes through `certify_finalN`
(`blog.review_certify`, consuming `editorN` and `convergeN`) and only then to the terminal render
`render_finalN` of the passing attempt's corrected sections, so the fix-loop pass records the
passing review row `blog.publish` requires; `Recheck` routes to the next fix, and the third
failure's `Terminal` decision routes to a typed refusal naming the last verdict — no fourth
attempt is planned and no failed article is rendered as the hand-off. `blog.review_converge`
returns the exact sentence texts it cleared (carried from a prior attempt or passed by a verifier
now); each later `blog.review_plan`/`blog.review_converge` receives that `cleared` set, so an
unchanged unresolved sentence with a passing verdict is carried without a fresh verifier call while
a changed or previously failed sentence is planned and verified again. Every final rendered
sentence has therefore been verified at least once, with unchanged pass criteria.

### 3.2 State and separation of duties

- L0 returns findings; it does not edit.
- L2 returns a verdict with quoted evidence; it does not move run state and does not edit.
- The fixer edits only after a FAIL; it cannot clear its own verdict.
- Only workflow conditions transition the run. The editor/verifier never write the `run` or the
  `run_step` outcome.

## Critical assessment

- **A process step cannot name `blog.check` as its judge.** The procedure inspection is
  `Inspection::Checker` and its rule vocabulary is closed to `always | non_empty`
  (`crates/domain/src/procedure.rs`, `CheckerRule::{Always, NonEmpty}`). An inspection cannot be
  "run this action and branch on its findings". `blog.check` therefore runs as a workflow step,
  not a procedure inspection, and the workflow **condition** consumes its result
  (`crates/workflow/src/engine.rs`, `Step` / condition verdict). Any design that tries to express
  the blog checker as a procedure `inspection` is wrong and is rejected here.
- **There is no per-step artefact table.** The engine persists `run` plus `run_step`; the executed
  node's output is the row's `output` column (`crates/workflow/src/engine.rs`, `RecordedStep`).
  Claim maps, quoted verdicts, candidate rows and findings must ride in `run_step.output` (or be
  recomputed), not in a side table. A plan that assumes an artefact store does not exist.
- **L2 never moves state.** The editor and verifier return data. Only the engine's condition
  transitions the run; this is what makes a self-certifying writer impossible rather than merely
  discouraged.
- **The port is a defect surface, not a rewrite opportunity.** `check_article` is the behavioural
  baseline; the spec is the semantic authority. The differential test below is the guard: a
  divergence is triaged as a checker defect, the spec decides, and the Python expectation is
  corrected alongside it.
- **Row 15 is not a B06 judgement.** The dossier coverage rule is B03/B04's ledger; B06 calls it
  from `blog.check` and reports its findings. Duplicating the ledger here would create two
  authorities.
- **The site tree is a foreign input.** `blog.check` validates the homepage repo's `blog/`,
  `docs/blog/` and `assets/` tree, not conveyor's own tree. The action needs that tree at a pinned
  ref (B01); it must not assume the paths exist locally.

## Tools and engine changes

New crate `crates/blog` (package `conveyor-blog`), registered in `crates/actions/src/registry.rs`
as `ActionSpec`s. All are read-only; none writes the article.

| Action | Input | Output |
|---|---|---|
| `blog.manifest_parse` | article text | `fields`, body, parse findings |
| `blog.check` | article + taxonomy, sources, roles, RQs, OG dir, pinned site tree | findings `[{slug, rule, level, message}]`; exit-equivalent ok/deny |
| `blog.claim_map` | article body + dossier | `{sentences: [{text, claim_id?, artefact?, state: resolved|unresolved|failed}], candidates}` |
| `blog.dossier_slice` | dossier + affected claim ids | the minimal dossier subset for the fixer |
| `blog.index_check` | dist tree, sitemap, feed, tracked assets | findings for rows 10, 13, 14, 16 |

Agents (workflow nodes, not actions):
- `blog-editor` — L2 rows 3, 6, 12, `status_fidelity` and `process_leak`; fresh run,
  quoted-evidence verdict.
- `blog-fact-verifier` — row 5 unresolved sentences, with exact sentence and candidates.
- `blog-fixer` — failing sections only, from `blog.dossier_slice`.

No shared engine change is required for the actions themselves: `ActionSpec` / `ActionKind` and
`registry()` already carry them (`crates/actions/src/registry.rs`). If B08 needs to extend the
workflow `condition` to branch on a structured action result, that change belongs to B08 and is
referenced, not restated.

## Reuse sources

- `scripts/blog_check.py:check_article` — today's deterministic checker and the behavioural
  baseline that `blog.check` ports.
- `scripts/blog_check.py:check_register` (line 421) — rejects a moved RQ status with no article;
  row 7's existing rule.
- `scripts/blog_check.py:RESEARCH_SINCE` (line 54) — the pre-parity homepage's `date(2026, 12, 7)`
  date gate behind row 15; the ported authority requires the dossier unconditionally with no date
  gate (D2 in B09).
- `crates/domain/src/procedure.rs:CheckerRule::{Always, NonEmpty}` — the closed `Inspection::Checker`
  vocabulary; why the blog checker cannot be a procedure inspection.
- `crates/workflow/src/engine.rs:Step` / `RecordedStep` — one planned step at a time, each executed
  node recorded in a `run_step` row whose `output` carries findings and verdicts.
- `crates/actions/src/registry.rs:ActionSpec` / `registry()` / `assert_registry_consistent()` — how
  the new `crates/blog` actions are declared and registered.
- B04's claim and artefact schema — read by `blog.claim_map` and `blog.dossier_slice`; row 5 cannot
  join without it.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| L0 rows 1–16 | Build `blog.check` as a port of `scripts/blog_check.py:check_article` | The Python is the behavioural baseline; the spec is the semantic authority and a divergence is a checker defect |
| L2 rows 3, 6, 12 | Reuse `agent.run` as a fresh `blog-editor` | A verdict without quoted evidence is refused, and the editor never moves run state |
| Row 5 claim join and escalation | Build `blog.claim_map` plus a fresh `blog-fact-verifier` | No mechanical implementation exists today; a sentence answered from an open question is a failed assertion |
| Correction scope | Build `blog-fixer` on `blog.dossier_slice` | It receives only failing sections and may change only those; every other beat stays byte-identical |
| Per-step artefact storage | Reuse `run_step.output` (`RecordedStep`) | There is no per-step artefact table; claim maps and quoted verdicts ride there |
| Checker as procedure inspection | Reject; use a workflow step and condition | `CheckerRule` is closed to `always \\| non_empty`; it cannot branch on action findings |
| Differential baseline | Reuse the Python checker until the port is proven | Row 9 and the parity scenario compare the two finding sets |

## Risks

- **The port is a defect surface.** `blog.check` can diverge from `check_article` on any rule.
  Mitigation: the differential test triages each divergence as a checker defect, the spec decides,
  and the Python expectation is corrected alongside it.
- **There is no artefact store.** A design that assumes a side table for claim maps or quoted
  verdicts cannot run. Mitigation: outputs ride in `run_step.output` or are recomputed.
- **Self-certification temptation.** An editor or verifier that wrote state could clear its own
  verdict. Mitigation: L2 returns data only; only engine conditions transition the run.
- **Row 15 could acquire a second authority.** Duplicating the dossier ledger here would create
  one. Mitigation: `blog.check` calls the B03/B04 ledger and reports its findings, it does not
  re-judge them.
- **The site tree is a foreign input.** Its paths may not exist locally. Mitigation: read at the
  pinned ref settled by B01; never assume local paths.
- **`UNVERIFIABLE` is under-specified.** On rows 3, 6 or 12 the spec does not say whether it blocks
  publication or routes to a human gate. Mitigation: it is recorded and never converted to PASS;
  the question stays open.

## Acceptance criteria

The scenarios below prove the review rung split: mechanical rows fail deterministically, and only
the judgement rows reach a fresh editor.

```
Feature: Review and fact/statement validation for a blog article

  @verify=B06.1
  Scenario: The deterministic checker enforces the mechanical rows
    Given an article whose seven beats, ids and order match BLOG-SPEC section 3 and whose manifest satisfies section 6
    When blog.check runs over it
    Then it returns zero findings
    And a fixture with an out-of-order beat returns exactly one finding naming the beat

  @verify=B06.2
  Scenario: The boundary row fails on a quoted transfer sentence
    Given an article whose transfer section maps the framework but never states what does not transfer
    When a fresh blog-editor run applies row 3
    Then it returns FAIL with the quoted transfer sentence that only maps
    And a verdict without a quote is refused

  @verify=B06.3
  Scenario: The fixer touches only the failing section
    Given an L2 FAIL on the transfer section
    When blog-fixer runs with blog.dossier_slice of the affected claims
    Then the transfer section changes
    And every other beat is byte-identical

  @verify=B06.4
  Scenario: The re-check loop is bounded
    Given an article that still fails after a fix
    When the fixed article has been re-rendered and blog.check has run three times
    Then the three-attempt RecheckLoop returns Terminal naming the last verdict
    And the run stops at a typed refusal and no fourth attempt is planned
    And no failed article is rendered as the hand-off

  @verify=B06.5
  Scenario: The deterministic checker never judges tone
    Given an article with hyperbolic prose that satisfies every mechanical rule
    When blog.check runs
    Then it returns zero findings
    And it emits no tone or argument verdict

  @verify=B06.6
  Scenario: Row 5 joins claims to artefacts and escalates the unresolved
    Given an article body and its dossier
    When blog.claim_map extracts the conveyor sentences and joins them to claims
    Then each resolved sentence names a dossier claim and a dated artefact
    And each unresolved sentence goes to the fresh verifier with the exact sentence and candidate rows
    And a sentence answered from an open question is reported as a failed assertion

  @verify=B06.7
  Scenario: The Rust checker is differentially equal to blog_check.py
    Given the fixture corpus under docs/blog/fixtures/
    When blog.check and scripts/blog_check.py --check both run over it
    Then the finding set by slug, rule and message is equal
    And any disagreement is recorded as a checker defect against the Rust port

  @verify=B06.8
  Scenario: The writer's run cannot certify its own article
    Given the authoring run that produced the draft
    When the L2 judgement is requested within that run
    Then it is refused
    And a fresh blog-editor run returns PASS, FAIL or UNVERIFIABLE with quoted evidence
    And UNVERIFIABLE is recorded, never converted to PASS
```

Verify B06.1: crates/blog/tests/acceptance.rs::b06_1 (to create)
Verify B06.2: crates/blog/tests/acceptance.rs::b06_2 (to create)
Verify B06.3: crates/blog/tests/acceptance.rs::b06_3 (to create)
Verify B06.4: crates/blog/tests/acceptance.rs::b06_4 (to create)
Verify B06.5: crates/blog/tests/acceptance.rs::b06_5 (to create)
Verify B06.6: crates/blog/tests/acceptance.rs::b06_6 (to create)
Verify B06.7: crates/blog/tests/parity.rs::differential_blog_check_py (to create)
Verify B06.8: crates/blog/tests/acceptance.rs::b06_8 (to create)

## Dependencies

- **B04 — dossier data model (hard):** `blog.claim_map` and `blog.dossier_slice` read its claim and
  artefact schema; row 5 cannot join without it.
- **B09 — content contract (hard):** the taxonomy, beat ids, front-matter vocabulary and the
  figure rows 17–19; `blog.check` reads B09's vocabulary files.
- **B03 — research and evidence (hard for row 15):** the dossier ledger is the authority B06 calls.
- **B01 — programme and delivery model (hard):** the workflow that hosts the review stage, and the
  pinned read of the homepage tree.
- **B08 — engine enablers (soft):** only if a workflow `condition` must branch on a structured
  action result.
- **B07 — publish and retrieval (soft):** rows 13 and 16 read the same `dist/` tree; the live
  retrieval check is B07's.
- Unit: #1711.

## Out of scope

- Rows 17–19 and every figure/visual rule — B09, §11.
- Live retrieval verification and the `knowledge-refresh` run — B07, §8/§15.
- Tone, voice, style and anti-patterns beyond the deterministic phrase rules of rows 8 and 12; the
  L2 editor judges only rows 3, 6 and 12.
- Publishing, build and `dist/` generation beyond reading their outputs.
- Re-writing the Python checker; it is the differential baseline until the port is proven.

## Open questions

1. Does `blog.check` read the homepage tree at a pinned ref from conveyor, or receive an uploaded
   tree per run? B01 must settle it; the parity corpus location follows the answer.
2. Does the parity test compare warnings as well as errors, or only the error set?
3. Is `UNVERIFIABLE` on row 3, 6 or 12 a publication block or a human-gate route? The spec does
   not say.
4. Which model and tenant run `blog-editor` and `blog-fact-verifier`, and is independence from the
   writer guaranteed by run identity alone?
5. Does row 8's "read aloud" reduce to deterministic rules (length, hashtags, no "this article"),
   or is the remaining half a fourth L2 item? The spec lists it under §13 but does not assign a
   judge.
