# B04 — The dossier and the evidence data model

## Context

Owns BLOG-SPEC §4 (citation discipline), §5 (evidence discipline), and §13 rows 5 and 15 — every
conveyor claim has a dated artefact, and the manifest names its dossier and every
citation is covered by one of its claims — together with §15 workflow steps 2–4 (research into a
dossier, then draft against it). This area defines what a dossier is, how evidence enters and
leaves it, and how a downstream step receives only the evidence it needs.

## Current state

Verified in this worktree at `issue-1711`, read-only:

- `crates/blog` does not exist (`ls crates` lists actions, analysis, api, … workflow, zipstore; no
  blog member). No `blog_*` table and no dossier action exists anywhere under `crates/`.
- The dossier today is a file in the homepage repo: `docs/blog/research/<slug>.toml`, validated by
  `scripts/research.py` (`check_dossier`). `scripts/blog_check.py` imports it
  (`blog_check.py:340-345`) and runs it when the manifest carries `research:`.
- `scripts/blog_check.py` already enforces the article half: source ids against
  `docs/blog/sources.toml` (`:285-311`), declared == cited, a citation only inside
  `<span class="cite">`, and dossier presence (`:322-351`); that pre-parity authority gated the
  dossier on `RESEARCH_SINCE = 2026-12-07` (`:52-54`), while the ported authority requires
  `research:` unconditionally with no publication-date gate (D2 in B09).
- Documents: text outputs are capped at `MAX_OUTPUT_BYTES = 1 MiB`
  (`crates/actions/src/documents/mod.rs:42`); uploads at `MAX_UPLOAD_BYTES = 10 MiB` (`:35`); the
  twelve-entry `ALLOWED_CONTENT_TYPES` (`:53`) includes `application/json`, `text/markdown`,
  `text/plain` and `application/pdf`, and does not include `text/html`.
- Prompt budgets are characters and refuse rather than truncate: `crates/actions/src/prompt/mod.rs:74-75`
  ("Refused, never truncated"), with the error code `prompt_over_budget` at `:124`.
- There is no typed evidence model, no token counting and no chunker in conveyor today.

## Target design

### Dossier TOML shape

The pilot record, and in corpus mode the import/export interchange:

```toml
# docs/blog/research/<slug>.toml
[meta]
slug   = "the-goal-is-throughput"
title  = "The goal is throughput, not local efficiency"
series = "origins"
rqs    = ["RQ-1:supports", "RQ-3:context"]   # §6 RQ-n:stance form

[[source]]
id = "goldratt-goal-30th"                     # must exist in docs/blog/sources.toml

[[source.claim]]
text     = "Goldratt argues the goal of a plant is throughput, not local efficiency."
chapters = ["ch. 12", "ch. 16"]               # required, every source claim
pages    = "pp. 128–131"                      # required, the cited span
quote    = "an hour lost at the bottleneck is an hour lost for the entire system"
page     = 130                                # required when quote is present; <= 15 words

[[artefact]]
claim = "Every dossier claim is stored in blog_claim"   # conveyor claim; merge assigns its id
kind  = "migration"                           # repo_path | pull_request | migration | metric | deployment
ref   = "crates/store/migrations/..._blog_claim.sql"
date  = "2026-12-06"                          # required, ISO date

[[open_question]]
text = "The edition of the 30th-anniversary printing is not yet confirmed."
```

A conveyor claim about a repository document is stored as `[[conveyor_claim]]` with its own
stable id (source-less; the database row keeps `source_id = null`), never as a `[[source.claim]]`
under a subscription source. Repository-path claims in a research reference are attributed there
and their `[[artefact]]` names the conveyor claim stable id; compose promotes an artefact-only
repository-path claim into `conveyor_claims` deterministically, and an artefact claim missing from
both claim arrays is refused `artefact_claim_unresolved` naming the source, artefact
index/kind/ref/date and missing claim text or id.

Rules the model enforces: a `[[source]]` needs an `id` that resolves in `sources.toml` and its
capture must not be a repository document (GitHub blob/raw/tree/edit URL, raw host or repository
path); every source needs at least one claim from its captured published source, not only
repository-path claims; a
`[[source.claim]]` needs `chapters` and `pages`; a `quote` is at most 15 consecutive words and
requires `page`; an `[[artefact]]` needs `claim`, `ref` and `date`, and its `kind` is one of the
five §5 claim types; `[meta].rqs` uses `RQ-n:stance`. Stable claim ids are assigned by
`blog.dossier_merge` and never hand-edited; in the pilot `[[artefact]].claim` carries the claim
text and merge assigns its id, in corpus mode it carries the assigned `stable_id`.

### Five typed tables (corpus mode)

```
blog_claim
  id            uuid        primary key default gen_random_uuid()
  tenant_id     uuid        not null
  dossier_slug  text        not null
  stable_id     text        not null     -- c07, deterministic content id
  ordinal       integer     not null
  claim_text    text        not null
  source_id     text                     -- null = a conveyor claim
  chapters      text[]                   -- required when source_id is not null
  pages         text                     -- required when source_id is not null
  quote         text
  quote_page    integer                  -- required when quote is not null
  created_at    timestamptz not null default now()
  unique (tenant_id, dossier_slug, stable_id)

blog_artefact
  id            uuid        primary key default gen_random_uuid()
  tenant_id     uuid        not null
  claim_id      uuid        not null references blog_claim(id) on delete cascade
  kind          text        not null     -- repo_path | pull_request | migration | metric | deployment
  ref           text        not null
  observed_date date        not null
  note          text
  created_at    timestamptz not null default now()
  unique (claim_id, kind, ref)

blog_open_question
  id            uuid        primary key default gen_random_uuid()
  tenant_id     uuid        not null
  dossier_slug  text        not null
  stable_id     text        not null
  question_text text        not null
  status        text        not null default 'open'   -- open | resolved | waived
  created_at    timestamptz not null default now()
  unique (tenant_id, dossier_slug, stable_id)

blog_article_evidence
  id            uuid        primary key default gen_random_uuid()
  tenant_id     uuid        not null
  article_slug  text        not null
  claim_id      uuid        not null references blog_claim(id)
  beat          text        not null     -- claim | classical | transfer | mechanism | evidence | frontier | action | questions
  created_at    timestamptz not null default now()
  unique (tenant_id, article_slug, claim_id, beat)

blog_review
  id                uuid        primary key default gen_random_uuid()
  tenant_id         uuid        not null
  article_slug      text        not null
  checklist_version text        not null
  dossier_sha256    text        not null     -- the exact dossier bytes reviewed
  reviewer          text        not null
  verdict           text        not null     -- pass | fail | waived
  findings          jsonb       not null default '[]'::jsonb   -- per §13 row: check, verdict, evidence
  created_at        timestamptz not null default now()
  unique (tenant_id, article_slug, checklist_version, dossier_sha256)
```

One service, one database, one user: these tables live in conveyor's own database under conveyor's
own role; no other service reads them.

### The four actions

All four are pure functions in a new `conveyor-blog` crate at `crates/blog` — no I/O, no clock, no
network, no randomness. `crates/actions` wires them to documents and rows and registers them as
builtin actions.

**`blog.dossier_merge`** — in `{documents: [document_id | {inline_toml}], dedupe_key?}`; out
`{document_id, sha256, conflicts: [{stable_id, field, values}], stats: {sources, claims, artefacts,
open_questions, dropped}}`. Dedupe key: `(source_id, normalized chapters, pages, whitespace-collapsed
case-folded quote)`. The first occurrence in document order wins; a second row with the same key but
a different `text` or `pages` becomes a conflict entry, never a silent choice. `stable_id` is
`c` + 12 hex of SHA-256 over `(dossier_slug, source_id, chapters, pages, normalized quote/text)`.
Re-running on the same inputs is byte-identical. `[meta].rqs` is normalized against the evidence
the merged dossier justifies (`coherent_dossier_rqs`: design-only evidence downgrades `supports`/
`refutes` to `context`), so the merged dossier the review certifies and `blog.publish` ships agrees
with `blog.contract_build`'s effective RQ stances; `blog.contract_build` refuses a supplied dossier
whose `[meta].rqs` differs from the effective contract rqs with `dossier_rqs_incoherent`.

**`blog.dossier_validate`** — in `{dossier: document_id | inline, article?: {citations, declared_sources},
sources_registry?: document_id}`; out `{ok, errors[], warnings[], coverage: {cited_then_claimed,
claimed_not_cited, citation_not_in_claims}}`. Checks: every source id resolves; every source claim
has chapter(s) and pages; a quote is <= 15 consecutive words and has its page; every artefact
resolves to a claim and has `ref` + `date`; every citation is covered by a claim and declared ==
cited. Returns a verdict, never mutates.

**`blog.dossier_slice`** — in `{dossier: document_id, claim_ids: string[], beat?}`; out
`{document_id, sha256, claim_ids, claims, artefacts, open_questions}`. Returns only the named
claims, their artefacts, and open questions when `beat = "frontier"` (or when named explicitly).
It refuses `slice_covers_whole_dossier` when the resolved set equals every claim in the dossier,
and guarantees its `document_id` and `sha256` differ from the dossier's. This is the load-bearing
context tool: the slice is always a document, never an inline copy of the dossier.

**`blog.dossier_export`** — in `{rows: typed claim/artefact/open-question rows for (tenant_id,
article_slug | dossier_slug)}`; out `{document_id, sha256, toml, bytes}`. Emits the exact TOML the
site repository expects at `docs/blog/research/<slug>.toml`, canonical key order, LF line endings,
trailing newline. Round trip: `export(rows)` → `merge` yields the same stable ids and the same
SHA-256.

### Documents-first pilot → corpus

- **Pilot (first articles):** dossier and slice are documents. `blog.dossier_merge` returns a
  document; the TOML file is the record for one article; the five tables do not exist. Content
  types stay inside the allowlist — `application/json` for slice/verdict payloads, `text/plain`
  for the TOML — so no `text/html` and no 1 MiB exception is needed.
- **Corpus:** the five tables become the live ledger. `blog.dossier_merge` writes rows,
  `blog.dossier_slice` queries rows, `blog.dossier_export` renders TOML for the repo, and importing
  an existing TOML goes through `merge`. The TOML is demoted to import/export interchange, not the
  live ledger.
- Both modes share the pure crate and the same ids, so a pilot dossier imports id-for-id.

### Context splitting

- Every producing step (research, merge, slice, draft-evidence, review) writes its full output as
  a document and returns only `{document_id, sha256}`.
- `run_step.output` carries ids and verdicts only — no evidence prose, no TOML body. A downstream
  step gets evidence by calling `blog.dossier_slice` with the claim ids its beat needs.
- A draft step names its beats and claim ids; it never receives the whole dossier. The prompt
  compiler is the backstop: an over-budget prompt is refused with `prompt_over_budget`, never
  truncated (`crates/actions/src/prompt/mod.rs:74-75`, `:124`), so a step that would stuff the
  dossier fails loudly and must slice.
- Budgets are characters today, not tokens. Slicing is by claim id and serialized size; this plan
  makes no token-accounting claim.

## Critical assessment

- **The model does not exist.** No `crates/blog`, no blog schema, no typed evidence model. The only
  dossier validator is Python in the homepage repo (`scripts/research.py`, imported by
  `scripts/blog_check.py`). Conveyor cannot today produce or validate a dossier; this plan builds
  the capability and does not describe one that exists.
- **No token counting or chunking.** Prompt budgets are characters (`prompt/mod.rs`), and nothing
  in the estate counts tokens or chunks text. The slice is claim-id-based; a selected claim set
  can still exceed the char budget and the refusal is the only protection. A token-budgeted slicer
  is a named gap, not a claim.
- **Documents are constrained.** `MAX_OUTPUT_BYTES = 1 MiB` (`documents/mod.rs:42`),
  `MAX_UPLOAD_BYTES = 10 MiB` (`:35`), twelve allowed content types (`:53`). `text/html` is not
  allowed, so an article body or HTML fragment cannot be stored as a document today. B04 stores
  TOML/JSON/plain text only; widening the allowlist or the ceiling is B08's.
- **`blog_check.py` is the authority.** Conveyor must not fork it. The Rust validator covers only
  the dossier/citation subset and must agree with it on shared fixtures; a divergent rule is a Rust
  defect, not a spec change.
- **The live dossier's exact key spelling is not verified here.** `pages` vs `page` and `chapters`
  vs `chapter` must be confirmed against `docs/blog/research/the-goal-is-throughput.toml` and
  `scripts/research.py:check_dossier` before export freezes; this session did not read that file.
- **Corpus mode is designed, not migrated.** No migration is written by this plan; the pilot ships
  documents-only.

## Tools and engine changes

- New workspace member `crates/blog` (`conveyor-blog`): `model.rs` (dossier types), `merge.rs`,
  `validate.rs`, `slice.rs`, `export.rs`; all pure.
- Four builtin actions registered through `crates/actions`: `blog.dossier_merge`,
  `blog.dossier_validate`, `blog.dossier_slice`, `blog.dossier_export`.
- Read-only golden fixtures shared with the homepage repo (`docs/blog/fixtures/`), copied into
  `crates/blog/tests/fixtures/` with expected verdicts.
- No platform change is owned here: document content types and size, and any prompt-budget change,
  are B08. The migration for the five tables lands with corpus mode and is B04's.

## Acceptance criteria

User story: As the evidence curator for the blog, I want one canonical dossier model with merge,
validate, slice and export, so that every article's citations resolve to claims and every producing
step receives only the evidence it needs.

```gherkin
Feature: The blog dossier and evidence model
  Every article's evidence is a dossier: merged, validated, sliced to the consuming
  step, and exportable as the TOML the site repository expects.

  @verify=B04.1
  Scenario: Merge dedupes evidence and assigns stable ids
    Given two evidence documents claiming the same source chapter and page with the same quote
    When blog.dossier_merge runs on both
    Then the merged dossier holds one claim for that key and records the dropped duplicate in stats
    And every claim carries a deterministic stable id
    And merging the same inputs again produces a byte-identical dossier with the same sha256

  @verify=B04.2
  Scenario: Merge surfaces a conflict instead of silently choosing
    Given two evidence documents claiming the same key with different claim text
    When blog.dossier_merge runs
    Then the result lists the key in conflicts with both values
    And no claim is dropped from the dossier without appearing in conflicts

  @verify=B04.3
  Scenario: Validate refuses a claim without chapter, page, bounded quote and dated artefact
    Given a dossier with a source claim missing its chapter, a sixteen-word quote, and an artefact with no date
    When blog.dossier_validate runs
    Then it returns ok=false with one error per violation
    And it does not write the ledger

  @verify=B04.4
  Scenario: Validate proves citation coverage
    Given an article that lists a source it never cites and cites a source the dossier does not claim
    When blog.dossier_validate runs with the article's citations
    Then it reports declared-not-cited and citation-not-in-claims
    And a fully covered article returns ok=true

  @verify=B04.5
  Scenario: Slice returns the minimal evidence and never the whole dossier
    Given a dossier with twelve claims
    When blog.dossier_slice is called with claim_ids ["c07"]
    Then the slice contains c07 and its artefacts and no other claim
    And its document_id and sha256 differ from the dossier's
    And a request whose claim_ids cover every claim is refused with slice_covers_whole_dossier

  @verify=B04.6
  Scenario: A producing step returns ids and verdicts, and an over-budget prompt is refused
    Given a research step whose dossier exceeds the prompt char budget
    When the step runs
    Then the step result carries only document_id and sha256 plus its verdicts
    And the prompt compiler refuses with prompt_over_budget rather than truncating
    And the step succeeds only after it calls blog.dossier_slice

  @verify=B04.7
  Scenario: Export round-trips and agrees with the site checker
    Given typed claim, artefact and open-question rows for one article
    When blog.dossier_export renders TOML and blog.dossier_merge re-imports it
    Then the stable ids and sha256 are unchanged
    And on the shared fixtures blog.dossier_validate reaches the same verdict as scripts/blog_check.py --check
```

Verify: B04.1 — `cargo nextest run -p conveyor-blog --test merge verify_merge_dedupes_and_is_idempotent` (verdict from `preflight.yml`).
Verify: B04.2 — `cargo nextest run -p conveyor-blog --test merge verify_conflict_is_surfaced`.
Verify: B04.3 — `cargo nextest run -p conveyor-blog --test validate verify_refuses_unresolvable_citation`.
Verify: B04.4 — `cargo nextest run -p conveyor-blog --test validate verify_citation_coverage`.
Verify: B04.5 — `cargo nextest run -p conveyor-blog --test slice verify_slice_is_minimal_and_refuses_whole_dossier`.
Verify: B04.6 — `cargo nextest run -p conveyor-blog --test context verify_step_returns_ids_and_prompt_refuses_over_budget`.
Verify: B04.7 — `cargo nextest run -p conveyor-blog --test differential` with `python3 scripts/blog_check.py --check` on the same `docs/blog/fixtures/`; the test asserts the two verdicts agree.

## Reuse sources

- `nonagentic_homepage/scripts/research.py:check_dossier` — the dossier rules (chapters, pages,
  quote page, artefact ref and date) the Rust validator must agree with.
- `scripts/blog_check.py:285-311` — source-id resolution against `docs/blog/sources.toml` and
  declared == cited.
- `scripts/blog_check.py:52-54`, `:322-351` — the pre-parity homepage `RESEARCH_SINCE = 2026-12-07`
  date gate and dossier-presence rule; the ported authority requires `research:` unconditionally
  with no date gate (D2 in B09).
- `scripts/blog_check.py:340-345` — imports `check_dossier` when the manifest carries `research:`.
- `docs/blog/sources.toml` — the registry every `[[source]].id` resolves against.
- `docs/blog/research/<slug>.toml` — the TOML interchange `blog.dossier_export` must emit.
- `crates/actions/src/documents/mod.rs:42` `MAX_OUTPUT_BYTES`, `:35` `MAX_UPLOAD_BYTES`, `:53`
  `ALLOWED_CONTENT_TYPES` — the document envelope slices and verdicts live in.
- `crates/actions/src/prompt/mod.rs:74-75` "Refused, never truncated", `:124` `prompt_over_budget` —
  the backstop that refuses an over-budget step instead of truncating.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Dossier TOML shape | Reuse as interchange | `blog_check.py` is the authority at the site repo and the TOML is what it expects |
| Dossier validation | Build a Rust subset, differential against `blog_check.py` | Conveyor must not fork the checker; a divergent rule is a Rust defect |
| Merge, slice, export | Build in a new pure `crates/blog` crate | No typed evidence model, merge, slice or export exists in conveyor |
| Evidence documents | Reuse the documents store | `application/json`, `text/plain` and `text/markdown` are already allowed |
| Context budget | Reuse the refusal path | Budgets are characters today; refusal is the only protection and no token counting exists |
| Five ledger tables | Build only at corpus mode | The pilot ships documents-only and this plan writes no migration |
| Ledger storage | Build in conveyor's own database and role | One service, one database, one user; no other service reads them |

## Risks

- **Unverified key spelling (`pages` vs `page`, `chapters` vs `chapter`)** — effect: export freezes
  the wrong shape; mitigation: confirm against `docs/blog/research/the-goal-is-throughput.toml` and
  `check_dossier` before export freezes.
- **Document ceilings (1 MiB output, `text/html` not allowed)** — effect: article HTML cannot be
  stored; mitigation: store TOML/JSON/plain text only, widening is B08.
- **No token counting or chunking** — effect: a claim-id slice can still exceed the char budget;
  mitigation: the `prompt_over_budget` refusal, and a token-budgeted slicer is a named gap.
- **Validator drift from `blog_check.py`** — effect: conveyor and site disagree on a dossier;
  mitigation: shared `docs/blog/fixtures/` and a differential test that fails on a divergent rule.
- **Stable-id normalization open** — effect: a paraphrase edit changes an id, or two claims on one
  page collide; mitigation: deterministic SHA-256 over the key, recorded as an open question.
- **Corpus mode is designed, not migrated** — effect: a pilot may be mistaken for the live ledger;
  mitigation: the pilot is documents-only and the migration lands with corpus mode.

## Dependencies

- **B01** — the workflow and step contract must carry `{document_id, sha256}` and verdicts in
  `run_step.output`; B04 defines the payload, B01 wires the step.
- **B08** — document content types (no `text/html` today), the 1 MiB output / 10 MiB upload
  ceilings, and any prompt-budget change.
- **B09** — `docs/blog/sources.toml`, the taxonomy, and the manifest `research:` field B04 validates
  against.
- **B03** — research acquisition produces the evidence documents that `blog.dossier_merge`
  consumes; B03 depends on B04 for the shape.
- **B05 / B06 / B10** — authoring consumes slices, review runs validate and writes `blog_review`,
  governance reads coverage and review metrics.
- **External, read-only** — homepage `docs/blog/research/*.toml`, `scripts/research.py`,
  `scripts/blog_check.py`, `docs/blog/sources.toml`.

## Out of scope

- Acquiring books, media or web evidence (B03).
- Authoring article HTML, beats or figures (B05, B09).
- Running `scripts/blog_check.py` inside conveyor or duplicating its front-matter rules.
- Token counting, chunking and a token-budgeted slicer.
- Widening `text/html` or the 1 MiB output cap (B08).
- Cross-tenant evidence reuse and publication (B07).

## Open questions

1. Exact live dossier key spelling: confirm `pages` vs `page` and `chapters` vs `chapter` against
   `docs/blog/research/the-goal-is-throughput.toml` and `scripts/research.py:check_dossier` before
   export freezes. This plan's shape is the target, not a verified parse of that file.
2. Corpus trigger: how many pilot articles before the five tables replace documents, and does
   `blog_review` need one row per checklist item for metrics or is the per-run `findings` jsonb
   enough?
3. Stable-id normalization: is claim text part of the id when a quote already identifies the claim?
   Including it makes a paraphrase edit a new id; excluding it can collide two claims on one page.
4. Does `blog.dossier_slice` ever need to split one claim whose serialized size alone exceeds the
   prompt budget? If so, chunking becomes a B08 dependency rather than a slice rule.
5. Authoring sequence for `[[artefact]].claim`: merge assigns ids, but a pilot author writes the
   artefact row first. Confirm `[[artefact]].claim` may carry claim text that merge converts to a
   stable id, or require a two-pass write.
