# R08 — Review converges per sentence

Unit: #1979 (phase 3). Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured
2026-12-09. Depends on B06 (hard) and B08 (hard).

## Context

R08 owns BLOG-SPEC §13 row 5 and §15 step 6 as phase 3 refines them: one fresh verifier per
unresolved conveyor sentence, a deterministic convergence action that turns N verdicts into one
pass or fail, and a seeded `blog.review` workflow that can actually be started. It replaces the
single verifier node that today receives every unresolved sentence in one prompt, and it seeds the
workflow whose code has existed since B06. Persisting the review row and the typed ledger belong
to R09; the editor rows and the bounded fixer chain stay B06's.

## Current state

- `crates/workflow/src/blog_review.rs:69` declares `review_definition()`; a single `verifier` agent
  node at `:116-124` is handed `{{steps.2.output.sentences}}` — every unresolved sentence in one
  input and one run. One context judges all of them.
- `WORKFLOW_KEY = "blog.review"` exists in code at `crates/workflow/src/blog_review.rs:36`, but
  `seed/processes/workflows/catalogue.yaml:79` seeds only `blog.divergent_authoring`. There is no
  `blog.review` row, so the workflow is not startable from the catalogue despite the code.
- No `blog.review_converge` action exists. `certify` (`blog_review.rs:135-143`) takes the whole
  verifier output; `blog.review_certify` validates the quote and refuses self-certification, but
  nothing deterministically reduces N verdicts to one `pass | fail`.
- The re-check bound is `MAX_ATTEMPTS = 3` (`blog_review.rs:38`) with exactly three
  `fix`/`recheck` pairs (`:144+`); there is no fourth attempt and no loop for it.
- `blog.review_certify` writes no review row yet (issue P6); that is R09's, and R08 supplies the
  gate a row would record.
- B08's loop carries a count, not an item: `crates/workflow/src/engine.rs:71`
  `NodeOutcome::LoopItems(u32)`; `crates/workflow/src/scheduler.rs:306-320` resolves items to a
  count.

## Target design

- The single `verifier` node is replaced by a loop `verify`: `items =
  {{steps.claim_map.output.sentences}}` filtered to `unresolved`, `max_iterations` bound to the
  configured sentence ceiling (a concrete number settled at delivery; above it the run refuses
  rather than truncates). The body is one verifier agent node bound to `{{loops.verify.item}}` —
  one sentence and its candidate rows only; the collected array is `loops.verify.outputs`.
- New builtin action `blog.review_converge`: input `{verdicts}`; output `pass`, or
  `fail {sentences: [...]}` naming every failed sentence. One failed verdict fails the article. A
  sentence whose only candidate is an open question is failed, not unverifiable (B06 row 5).
  The action is deterministic: the same verdicts return the same result.
- `certify` consumes `blog.review_converge`'s output as its verdict. It never re-derives pass/fail
  from raw verifier text, so a draft with one failed sentence cannot be certified.
- `blog.review` is seeded as a published row in `seed/processes/workflows/catalogue.yaml` beside
  `:79`. Its drift test compares the seeded graph to `review_definition()`
  (`blog_review.rs:69`) in the same change.
- `MAX_ATTEMPTS = 3` and the three `fix`/`recheck` pairs are unchanged. The sentence loop is a
  different loop from the attempt bound; conflating them would change the re-check policy.
- Converge returns data only. It does not edit, does not transition the run, and does not clear a
  verdict; only the engine's condition moves state (B06 §3.2).

## Critical assessment

- **Isolation is the entire point.** One verifier sees one sentence and only its candidates. A
  shared prompt lets a confident verdict on sentence 1 anchor the judgement of sentence 6; the
  split removes that anchoring and the collected array keeps the audit trail.
- **Convergence must have one authority.** If `certify` re-judged the raw verdicts, converge and
  certify would be two authorities. Converge decides `pass | fail`; certify records and refuses.
- **An open-question candidate is a failed assertion.** B06 states it and the spec requires it. If
  converge mapped a verifier's `UNVERIFIABLE` to pass, a sentence answered only by an open
  question would certify. The test pins the failed verdict.
- **The empty set is the happy path.** An article with zero unresolved sentences is the common
  clean draft. The loop must take `Done` on an empty array and converge to pass; if B08's foreach
  cannot express a zero-iteration loop, review breaks exactly when it should succeed. This is a
  live dependency question, not an edge case.
- **Seeding a changed graph is the trap.** `blog.review` has existed in code since B06 with no
  catalogue row. Adding the row without re-seeding after the node change would publish a stale
  graph that still runs the single-verifier node. The drift test is the only thing that catches it.
- **Cost grows with unresolved sentences.** Six sentences are six sequential verifier runs on a
  serial engine; the review latency scales with the article's unresolved surface. Accepted for
  isolation; parallel verification is out of scope (B08).
- **The sentence ceiling is a real refusal, not a truncation.** Above the configured maximum the
  run ends typed; a truncated set would certify an article with unreviewed sentences.
- **R08 does not write the review row.** Certifying here is a gate, not persistence; R09 records
  the row. The plan must not claim the row exists.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `blog.review_converge` | builtin action (to create) | verdicts → `pass` or `fail {sentences}`; open-question candidate fails |
| `blog.review` | workflow graph (change) | verifier loop over unresolved sentences replaces the single `verifier` node; `certify` reads converge |
| `blog.review` | seed (change) | a published catalogue row beside `catalogue.yaml:79` |
| drift test | test (to create) | seeded graph equals `review_definition()` (`blog_review.rs:69`) |
| `crates/workflow/tests/blog_fanout.rs` | test (to create) | R08.1, R08.4 |
| `crates/actions/tests/blog_evidence.rs` | test (to create) | R08.2, R08.3 |

B08's foreach binding is referenced, not restated. `blog.review_certify`, `blog.claim_map`, the
editor agent and the fixer chain are B06's and are reused unchanged except where noted.

## Acceptance criteria

```gherkin
Feature: Review converges claim by claim

  @verify=R08.1
  Scenario: Each unresolved sentence gets a fresh verifier
    Given a claim map with six unresolved sentences
    When blog.review runs
    Then six verifier agent rows exist and each sees one sentence with its candidates only

  @verify=R08.2
  Scenario: Any failed sentence fails the article
    Given six verdicts with one failed
    When blog.review_converge runs
    Then it returns fail naming the sentence
    And a sentence whose only candidate is an open question is failed

  @verify=R08.3
  Scenario: All resolved converges to pass
    Given six resolved verdicts
    When blog.review_converge runs
    Then it returns pass and certify accepts the draft

  @verify=R08.4
  Scenario: blog.review is seeded and startable
    Given the workflow catalogue
    When the catalogue is installed
    Then blog.review has a published row and its drift test compares the seeded graph to review_definition()
```

Verify: R08.1 — `crates/workflow/tests/blog_fanout.rs::one_verifier_per_sentence` (to create)
Verify: R08.2 — `crates/actions/tests/blog_evidence.rs::converge_fails_on_one_failed` (to create)
Verify: R08.3 — `crates/actions/tests/blog_evidence.rs::converge_passes_all_resolved` (to create)
Verify: R08.4 — `crates/workflow/tests/blog_fanout.rs::review_is_seeded_and_startable` (to create)

## Dependencies

| Edge | Type | What R08 needs |
|---|---|---|
| B06 | hard | `blog.claim_map`, `blog.review_certify`, the L2 verdict contract and the three-attempt bound |
| B08 | hard | foreach binding and, specifically, a zero-iteration loop for a draft with nothing unresolved |
| R09 | soft | the `blog_review` row converge's pass certifies; R08 does not write it |
| R06 | soft | the draft shape is unchanged; the sentence set comes from the claim map |
| R11 | downstream | the variable-N run exercises six unresolved sentences |
| #1979 | unit | this plan is a slice of the phase-3 delivery unit |

## Out of scope

- The L2 editor rows 3, 6 and 12 and their quoting rules (B06).
- Changing the fixer scope or the three-attempt re-check bound (B06).
- Writing the `blog_review` row and the typed evidence tables (R09).
- Parallel verification; the engine is serial and this plan does not add concurrency.
- Publication, retrieval verification and the `blog.check` port (B06/B07).

## Open questions

1. **Zero-iteration loop.** Does B08's foreach accept an empty array, take `Done` immediately and
   let converge return pass? A clean draft depends on it; if not, R08 blocks on B08.
2. **The sentence ceiling.** What is the maximum number of unresolved sentences a review may fan
   out to before it refuses? The value must be stated once, not discovered from `max_iterations`.
   Settled at delivery: `SENTENCE_CAP = 96`, sized to the longest series band (origins 2200 words at
   about 23 words per sentence), so a legitimate 1800-word article plans in one bounded run; the
   live B-023 draft's 55 sentences failed the earlier 12-sentence value with `needs_split`.
3. **Verdict input shape.** Does converge consume the verifier outputs directly, or the claim map
   re-joined to them? The former is simpler and keeps the verifier's quoted evidence; the latter
   re-derives resolution and risks a second authority.
4. **The converge/certify boundary.** Converge is a separate action per this plan; is there a
   reason for certify to call it internally instead? If so, the refusal test must still name
   converge.
5. **Catalogue keying.** Which process or driver keys the seeded `blog.review` row, and does it
   start from a commission card the same way `blog.divergent_authoring` does?
