# R01 — Render the article from prose

Unit: #1941. Programme rollup: #1940. Baseline: `main@6a5199d1b4fea99af0d1515156b5977184a55908`, measured 2026-12-09. Depends on B05 and B09.

## Context

R01 owns the phase-2 rendering step: `blog.render` turns the prose that B05's `synthesise` produces — the seven fixed beats plus three to five question pairs — and the article contract into the homepage `docs/blog/templates/article.html` shape, and stores the result as a typed document. Spec coverage: §3 (argument shape), §6 (front-matter contract), §7 (reading experience), §9 (role relevance), §11 (styling and accessibility). It is the seam between the reviewed draft (B05/B06) and publication (B07, R02), and it replaces the today's hand-authored article HTML with one deterministic action.

## Current state

- `blog.render` is ABSENT. No blog code calls `render_markdown`.
- The one renderer, `crates/render/src/markdown.rs:11-35` (`render_markdown`), escapes raw HTML (test at `crates/render/src/markdown.rs:72-89`); it cannot carry an injected `<span class="cite">`.
- The authoring workflow `crates/workflow/src/blog.rs:700-770` ends at `synthesise` (`:754`) and `shape.guard` (edges `:781-783`); no node stores a document, so the draft lives only in the run trace.
- The dossier reference accepts a document or inline TOML only (`crates/actions/src/blog/mod.rs:222-263`).
- `blog.publish` `check_plan` (`crates/actions/src/blog/publish.rs:135-196`) requires each published file to carry a `document_id`; the rendered article must therefore be a document, not an inline string.
- The target shape is the homepage `docs/blog/templates/article.html` (accepted as an allowed path at `crates/actions/src/integrations/research_evidence.rs:68`; homepage build references it at `docs/blog/fixtures/homepage/build.py:591`).

## Target design

One builtin action `blog.render`, registered like its `blog.*` peers, synchronous and deterministic.

Input: the article contract (title, description, claim, series, audience, sources, og-slug) and the draft (seven beats plus the questions block).
Output: one document, `text/html`, `format = blog-article`, whose body is the `article.html` shape:

- the build manifest block,
- the hero,
- one `<section id>` per beat in the fixed order `claim, classical, transfer, mechanism, evidence, frontier, action`,
- the questions section of three to five Q&A pairs.

**Citations.** Prose carries `{{cite:source-id, ch. N, pp. X–Y}}`. The blog renderer substitutes each marker with a `<span class="cite">…</span>` before the markdown pass, because `render_markdown` (`markdown.rs:11-35`) escapes raw HTML and must not be changed to trust prose. A marker naming an id absent from the contract `sources` is refused; the renderer never emits an unchecked span.

**Refusals**, each a stable code, with no HTML returned:

- the beat set or order differs from the seven fixed beats in order;
- a citation id not registered in the contract `sources`;
- a citation marker with no closing `}}` (`citation_unclosed`);
- a quotation longer than 15 words;
- a title over 60 characters (the card cap, `crates/actions/src/blog/og.rs:35`) or a description outside the contract bounds (B09 owns the bounds);
- raw HTML present in prose;
- the claim not repeated verbatim in the lede.

**Determinism.** Identical contract and draft produce byte-identical output; the document carries no clock value and is addressed by `sha256` (`crates/render/src/lib.rs:283` `sha256_hex`).

**Workflow node.** A new action node after `synthesise`/`shape.guard` in `crates/workflow/src/blog.rs:700-770` calls `blog.render` and stores the document, so the draft never leaves the run as an inline string.

## Critical assessment

- `render_markdown` escaping raw HTML is correct and is not weakened. The cite substitution is a separate blog step that emits a known-safe span; the markdown pass then runs on text carrying no raw HTML.
- No blog renderer exists today; R01 builds it. It is not a template engine — it emits one fixed shape and refuses rather than falling back to markdown-only.
- Determinism is a property of the output, not of a timestamp, so the stored bytes must exclude any clock or run id.
- The template lives in the homepage repository; conveyor consumes its shape at a pinned ref, and B09 owns that contract. R01 must not fork the template.
- The `blog.publish` seam already demands a `document_id` per file, so storing the article as a document is required by an existing contract, not a new one.
- The render node runs before `shape.guard`, so a draft the guard would reject still stores a document when the renderer's own refusals do not catch the same defect, and `idempotent = false` means a retry stores another. The renderer enforces the same beat, order, question-count and claim rules, which bounds the overlap; a future change may move the guard ahead of the render rather than duplicating the rules.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `blog.render` | builtin action (to create) | contract + draft → document `text/html` / `blog-article` |
| render node | workflow node (to create) | after `synthesise`/`shape.guard`; calls `blog.render` and stores the document |
| `blog-article` | document format (to create) | the typed stored article |
| `crates/actions/tests/blog_render.rs` | test (to create) | the six acceptance scenarios |

No change to `render_markdown`; no template engine; no new dependency.

## Acceptance criteria

```gherkin
Feature: The article renders from prose into the homepage article shape

  @verify=R01.1
  Scenario: Seven beats and questions render into the template shape
    Given a valid contract and a draft with the seven beats in order and three question pairs
    When blog.render runs
    Then the document carries the build manifest block, the hero, one section per beat in order, and the questions section
    And the document media type is text/html and its format is blog-article
    Verify: crates/actions/tests/blog_render.rs::seven_beats_render_into_the_article_shape asserts the manifest block, hero, seven ordered section ids and the questions section on the stored document.

  @verify=R01.2
  Scenario: A citation marker becomes a cite span
    Given prose containing {{cite:msp-5, ch. 4, pp. 61-74}} and a contract whose sources include msp-5
    When blog.render runs
    Then the marker becomes a span with class cite holding the citation
    And the span is not raw HTML that render_markdown would have escaped
    Verify: crates/actions/tests/blog_render.rs::a_citation_becomes_a_cite_span asserts the cite span is present and the citation text is preserved.

  @verify=R01.3
  Scenario: An unregistered citation id is refused
    Given prose containing {{cite:missing, ch. 1, pp. 1-2}} and a contract whose sources do not include missing
    When blog.render runs
    Then it refuses with a stable citation code and returns no HTML
    Verify: crates/actions/tests/blog_render.rs::unregistered_citation_refused asserts the typed refusal and an empty document.

  @verify=R01.4
  Scenario: Malformed prose and front matter are refused
    Given drafts with a beat missing, beats out of order, raw HTML in prose, or a claim absent from the lede
    When each is rendered
    Then each is refused with its own stable code and no HTML is returned
    Verify: crates/actions/tests/blog_render.rs::malformed_drafts_are_refused asserts the beat, raw-HTML and claim codes.

  @verify=R01.5
  Scenario: Quotation and front-matter caps are refused
    Given a quotation longer than 15 words, a title over 60 characters, or a description outside its bounds
    When each is rendered
    Then each is refused with its own stable code and no HTML is returned
    Verify: crates/actions/tests/blog_render.rs::caps_are_refused asserts the quotation, title and description codes.

  @verify=R01.6
  Scenario: Rendering is deterministic
    Given the same contract and draft
    When blog.render runs twice
    Then both outputs are byte-identical and carry the same sha256
    Verify: crates/actions/tests/blog_render.rs::rendering_is_deterministic asserts equal bytes and equal sha256.
```

Verify R01.1: `crates/actions/tests/blog_render.rs::seven_beats_render_into_the_article_shape` (to create)
Verify R01.2: `crates/actions/tests/blog_render.rs::a_citation_becomes_a_cite_span` (to create)
Verify R01.3: `crates/actions/tests/blog_render.rs::unregistered_citation_refused` (to create)
Verify R01.4: `crates/actions/tests/blog_render.rs::malformed_drafts_are_refused` (to create)
Verify R01.5: `crates/actions/tests/blog_render.rs::caps_are_refused` (to create)
Verify R01.6: `crates/actions/tests/blog_render.rs::rendering_is_deterministic` (to create)

## Dependencies

| Edge | Type | What R01 needs |
|---|---|---|
| B05 | hard | the draft: seven beats in order plus a 3–5 question block, with the claim verbatim from the manifest |
| B09 | hard | the article contract: front-matter fields, description bounds, section ids, the template shape |
| B07 | soft | the published file carries a `document_id`; R01 supplies the rendered document |
| R02 | downstream | figures are spliced into the rendered sections by R02's plan |
| #1941 | unit | this plan is a slice of the phase-2 delivery unit |

## Out of scope

- Figures and their splice (R02).
- The publish transport, OG card and retrieval verification (B07).
- Authoring the homepage template, taxonomy and labels (B09 and the homepage repository).
- Changing `render_markdown` or adding a general template engine.

## Open questions

1. **Description bounds.** B09 owns the exact description cap; does the contract carry a fixed bound or a per-series bound that R01 reads?
2. **Template ref.** Which pinned homepage ref does R01 consume the `article.html` shape from, so a template change is a deliberate bump?
3. **Cite substitution ordering.** Is the span inserted before or after the markdown pass, given `render_markdown` escapes raw HTML — the plan picks before, but the exact token boundary with inline formatting must be fixed by the test.
