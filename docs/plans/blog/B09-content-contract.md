# B09 — Content contract, taxonomy and site furniture

Baseline: conveyor `main@d8bb574bb927b90678a7858af2de4b84db610d0c`, measured 2026-12-06.
Owner of BLOG-SPEC v1 (homepage `docs/BLOG-SPEC.md`, 2026-12-06) sections §6, §7, §9, §10, §11,
§12. Baseline path evidence was read from the homepage worktree
`nonagentic_homepage/.worktrees/blog-visuals`; the homepage ref is pinned by B01.

## Context

This area is the contract every article must satisfy before it can be researched well, reviewed,
or published. It fixes the `<!--build … -->` manifest keys and their ranges, the closed label
vocabulary, the generated furniture that surrounds an article, the social card, the URL shape and
the styling/accessibility baseline. It exists so that a hundred articles are one body of work,
and so that the site build can generate everything that is not an argument. It owns §6 (front
matter), §7 (labels and generated furniture), §9 (role relevance), §10 (sharing), §11 (styling and
accessibility) and §12 (naming and URLs).

## Current state

The contract exists today only as Python in the homepage repo. `scripts/assemble.py:parse_manifest`
reads `<!--build\n…\n-->\n` with a regex anchored at byte 0, splits each line on the first `:` and
keeps loose `key: value` strings. `scripts/blog_check.py:parse_manifest` duplicates that parser
byte-for-byte with the comment "Same contract as scripts/assemble.py". That duplication is the
drift risk B09 removes.

`scripts/blog_check.py` is the enforcing checker. Its `SITE_KEYS`/`BLOG_KEYS`/`REQUIRED`/`KNOWN`
sets (lines 44–62) define the manifest: unknown keys are errors, `research:` is required for every
article with no publication-date gate; the only exemption is the reviewed `research-exempt`
constant `EXEMPT_DOSSIERS` (an author cannot create one); and `robots` is in `REQUIRED` although
BLOG-SPEC §6 does not list it. It checks `title` 10–60 chars and refuses
`": "` (a colon-suffix); `desc` must be a full `<meta name="description" content="…">` tag whose
content is 110–160 chars; `claim` is ≤200 chars, exactly one sentence, and must appear verbatim in
the hero lede (`<p class="lede…">`) under `_flat` normalisation (whitespace collapsed, no space
before punctuation); `series`, `audience`, `topics`
(2–5), `evidence`, role relevance and RQ stance are membership checks against
`docs/blog/taxonomy.json`; role ids are the backticked-kebab first cells of the tables in
`docs/blog/role-map.md` (`load_roles`); RQs come from `docs/blog/research-questions.md`; source ids
from `docs/blog/sources.toml` and declared sources must equal cited `<span class="cite">` sources;
dates must be ISO and `updated >= published`; `scripts:` entries are bare `.js` basenames;
`share-text` is ≤200 chars and ≤2 hashtags; `og-slug` must equal `blog-<slug>` and
`assets/og/blog-<slug>.png` must exist; the seven beats must be present in taxonomy order plus
`questions`; the slug is kebab-case, ≤6 words, and must not be `<slug>.html` in `I18N_PAGES`
(`load_i18n_basenames` reads it out of `scripts/build.py` by regex).

`docs/blog/taxonomy.json` is the single vocabulary: `beats.order`, 5 series, 3 audiences, 3
evidence levels, 4 RQ stances, 3 role relevance values and 18 topics. Role ids and families live
in `docs/blog/role-map.md`; the checker resolves ids but does not enumerate the families.

The furniture is already build-generated, not authored. `scripts/build.py` imports `blog_index`
and `feed`; `_article_furniture` inserts `blog_index.byline(fields, words)` after the hero `.lede`
and `blog_index.related_section(rec, records)` after `questions`; `_inject_share` inserts
`partials/share.html` with the canonical URL and `share-text` substituted at build time and
hard-fails on an unsubstituted token; manifests carrying `generated:` are stubs filled from the
article manifests by `blog_index.render` on every build. `scripts/assemble.py` documents that the
SEO/JSON-LD block is re-injected by `seo_a11y_fix.transform`. `blog_check.py` asserts in a comment
that "the build itself hard-fails on a declared og-slug with no card"; the hard-fail itself was not
located in `scripts/build.py` during this read and is treated below as needing a fixture proof.

## Target design

**One parser, one rule engine.** conveyor gains a pure builtin `blog.manifest_parse` that is the
only implementation of the manifest contract: article bytes → a typed `ArticleManifest`, plus
`BodyFacts` (section ids and order, `questions` presence, visible word count, claim occurrence,
citation spans, slug, stated OG path) and a list of rule findings with stable ids. It is pure: no
clock, no filesystem, no environment; the pinned vocabulary and the `I18N_PAGES` basename set are
inputs. `blog_check.py`'s duplicated parser is deleted when B06 ports the checker onto this tool.

**Vocabulary pinned, never forked.** Every article project records `content_ref`, the homepage
commit pinned by B01, and a `Vocabulary` snapshot parsed from `taxonomy.json`, `role-map.md`,
`research-questions.md`, `sources.toml`, `build.py:I18N_PAGES`, each with a sha256. conveyor reads
those files at `content_ref`; it never writes them and never vendors a copy. The only writer is
B07's publish PR. A vocabulary change is a homepage-repo migration (§16) and the same tool produces
the affected-article list from the corpus.

**Contract gate.** A `blog-contract` gate runs the `blog-content-contract` procedure at two points:
after the draft is attached and before B06's review, and in B07's publish preflight. It emits
`contract-evidence.json` with the `content_ref`, vocabulary digests, each manifest-field verdict,
the furniture-absence verdict, the OG-card probe, the slug/i18n collision result and the a11y
class check. Mechanical findings carry rule ids; judgement about argument, tone, analogy honesty
and whether a title is a teaser stays with B06's `blog-editor` (§13).

**Manifest rules** (the checker's enforced form; the plan adopts the checker where it is stricter
than the prose spec and records the difference):

| Key | Rule |
|---|---|
| `title` | 10–60 chars, carries the claim keyword, no `": "` colon-suffix |
| `desc` | full `<meta name="description" content="…">` tag, content 110–160 chars, states the claim |
| `claim` | ≤200 chars, exactly one sentence, verbatim in the hero lede (`<p class="lede…">`) under `_flat` normalisation |
| `series` | one of `origins, development, progress, lessons, research`; selects the word band |
| `audience` | 1–2 of `leader, consultant, technical`; first is primary |
| `roles` | `id:primary\|secondary\|context`, ids only from `role-map.md`, max 3 primary |
| `topics` | 2–5 ids from the 18 in `taxonomy.json` |
| `rqs` | `RQ-n:supports\|complicates\|refutes\|context`; id must exist in the register |
| `evidence` | `hypothesis \| demonstrated \| measured` |
| `sources` | ids from `sources.toml`; declared set == cited `<span class="cite">` set |
| `published`, `updated` | `YYYY-MM-DD`, `updated >= published` |
| `research` | relative `research/*.toml` dossier, ledger green — unconditional (no date gate); the reviewed `research-exempt` constant is the only exemption |
| `og-slug` | exactly `blog-<slug>`; card present at `assets/og/<og-slug>.png` |
| `share-text` | ≤200 chars, ≤2 hashtags, standalone; no "this article" (B09 refinement, see below) |
| `scripts` | comma-separated bare basenames ending `.js`, no `/` |
| site keys | `robots`, `theme`, `fonts`, `stylesheets`, `nav`, `footer`, `brand-title`, `brand-sub`, `mode`; any other key is an error |

**Checker-parity delivered rules.** Issue #2811 ported `scripts/blog_check.py:check_article` at
homepage `22b1cc1a` into `conveyor_blog::check`; the differential corpus in
`docs/blog/fixtures/` compares it message-for-message with the vendored oracle. Delivered
divergences: D1 `research.exempt` (only the reviewed constant is exempt); D2 unconditional
`research.required`, `research.path`, `research.missing`, the exact pure port of
`scripts/research.py:check_dossier` under `research.dossier` (with the no-capture-index boundary
documented in `crates/blog/src/ledger.rs`), `research.artefacts` (§13 row
5) and `research.rq_stance`; D3 `a11y.heading_label`; D4 `claim.lede` and `claim.verbatim` over the
hero lede under `_flat`; D5 the homepage citation locator regex (`sources.cited_not_declared` /
`sources.declared_not_cited` parity); D6 `section.repeated_id` and `questions.shape`; D7
`fixture.in_published_dir`; D8 no `share.self_reference` in `blog.check`. The ledger maps its
messages to rule ids as: unknown dossier source -> `sources.unknown`, citation/declaration without
a dossier claim -> `sources.cited_not_declared`, other structural ledger rules ->
`research.dossier`.

**Sanctioned refinement — `share.self_reference`.** The homepage authority
`scripts/blog_check.py:540-548` at homepage `22b1cc1a` (blob `fe454bde268f`) has no
self-reference rule for `share-text`: it checks only length, hashtag count and shortness. The
prose spec's "must not say 'this article'" (§13 #8) is kept as a B09 refinement in
`check_article` only (`share.self_reference`, error severity) — `blog.check` /
`check_pinned` stays equal to the homepage and emits no `share.self_reference` finding. The
homepage parity comparator (`crates/blog/tests/parity.rs`) therefore excludes this finding;
an article clean under `blog.check` is not refused for sharing "this article" by the port.

**Furniture is derived, never authored.** Byline (published date, reading time, "Updated" only
when `updated != published`), related block (shared topics > same series > recency; renders
nothing with fewer than two articles), the listing's "The conveyor, in public" panel, JSON-LD and
`/blog/feed.xml` are all generated by the site build from manifests. The manifest's dates are the
only dates; no build timestamp, so the build stays byte-deterministic. Feed items link the
canonical `/blog/<slug>`, not `.html`. A source that contains a byline, related block, listing
panel, JSON-LD node or feed markup is refused by the contract gate.

**Social card.** 1200×630, title ≤60 chars over ≤3 lines, committed at
`assets/og/blog-<og-slug>.png`. B07 renders cards offline (`make og-cards` / `scripts/og_cards.py`)
and commits them; the build hard-fails on a declared `og-slug` with no card (BLOG-SPEC §10, §13
item 11). The contract gate probes the PNG's IHDR for 1200×630 and the title metadata produced by
the renderer.

**Naming, styling, accessibility.** `blog/<kebab-slug>.html`, served at `/blog/<slug>`; slug ≤6
words, no date, no series prefix, never an `I18N_PAGES` basename. Articles reuse `.measure`,
`.lede`, `.cite`, `.kn-table` + `<caption>`/`th scope`, `.fig` + `<figcaption>`, `.quote`,
`.kn-notice` and the `main#main > .hero > .wrap.hero-inner` shell; no new framework and no
per-article layout. WCAG AA contrast, no skipped heading level, alt text on every image, and
page-scoped `<style>` only for a figure (extracted to `/styles/<slug>.css`).

**Anti-patterns made mechanical where possible.** An invented label is `vocab.unknown`; a
colon-suffix title is `title.colon_suffix`; a share text containing a self-reference is
`share.self_reference`; authored furniture is `furniture.authored`; a missing card is
`og.missing`. "Teaser" as a judgement is not mechanised; B06 owns it.

## Critical assessment

The checker is Python in another repository: `scripts/blog_check.py` is in the homepage repo, not
in conveyor. B06 ports it; B09 must not create a second, divergent implementation in the meantime.
The port has to preserve exact behaviour (the regex-anchored manifest, the markdown-table role
extraction, the regex read of `I18N_PAGES` out of `build.py`) or the two gates will disagree in
opposite directions. The ported engine and the Python `blog_check.py` must share one corpus of
fixtures; `blog_check.py:187` warns that `fixture-*` files under `blog/` are served, so the shared
fixtures live under `docs/blog/fixtures/` and are passed explicitly.

The taxonomy, role map, RQ register and source registry are homepage data, not conveyor data. The
only correct conveyor behaviour is: read them at `content_ref`, record the digests, never fork.
Vendoring them would make a label change in one repo invisible in the other; writing them would
put content decisions in the pipeline. §16 makes a vocabulary change a corpus-wide migration, so
the tool must be able to list every affected article from the same parse it uses to enforce.

The prose spec and the checker already disagree in places, and the spec is the authority
(its preamble: "If the spec and the checker disagree, the checker is wrong and gets fixed"). Three
gaps matter here: the spec says `title` ≤60 while the checker enforces 10–60; `robots` is required
by the checker but absent from the §6 key list; `share-text` "must not say 'this article'" is a
checklist item (§13 #8) with no mechanical rule in the checker. For the title band and `robots`,
B09 adopts the stricter enforced behaviour now and records the spec fix; for `share-text` the rule
stays a B09 refinement in `check_article` only (see Sanctioned refinement — `share.self_reference`),
and `blog.check` stays equal to the homepage.

Two claims in the current state are not proven by inspection. `blog_check.py` comments that "the
build itself hard-fails on a declared og-slug with no card"; `scripts/build.py`'s OG handling was
not located, so the hard-fail might live in `blog_index.py` or be absent. And nothing today
prevents a build timestamp leaking into JSON-LD or a later build step. Both need a fixture proof
before the port is accepted, not a comment.

Rejected: a conveyor-owned taxonomy; generating labels from prose; per-article furniture; OG
cards rendered in CI (Chrome is not byte-deterministic and generation is a GPU call); a second
checker in conveyor before B06 retires the Python one; enforcing "teaser" mechanically.

## Tools and engine changes

- `blog.manifest_parse` — pure Rust builtin. Inputs: article HTML bytes, `Vocabulary` snapshot,
  `i18n_basenames`. Output: typed manifest fields (all keys, including optional site keys),
  `BodyFacts`, and findings with rule ids. Replaces `assemble.py:parse_manifest` +
  `blog_check.py:parse_manifest`.
- `blog.vocabulary_load` — pure Rust builtin. Inputs: `taxonomy.json`, `role-map.md`,
  `research-questions.md`, `sources.toml`, `build.py` (for `I18N_PAGES`), each with its ref.
  Output: a `Vocabulary` with the exact id sets and a sha256 per file; refuses malformed data
  rather than falling back to an empty set.
- `blog.contract_check` — pure Rust builtin. Consumes the two above plus the article's OG PNG
  bytes; owns the field, vocabulary, citation-parity, furniture-absence, slug/i18n, scripts,
  share-text and OG-dimension rules; emits `contract-evidence.json`.
- `blog-contract` gate and `blog-content-contract` procedure on the article project, invoked
  before B06 review and inside B07's publish preflight; one round trip, no browser.
- B08 owns registration, the pinned-ref materialisation of homepage files, and the evidence
  storage these tools write into; B09 does not restate B08's platform changes.

## Acceptance criteria

At the baseline none of the `blog.*` builtins exists. Each `Verify:` names the command the B09
unit must make green; where it cites a current Python behaviour, that behaviour exists today in
the homepage worktree.

```gherkin
Feature: The blog content contract, its taxonomy and its generated furniture

  @verify=B09.1
  Scenario: A manifest is parsed as loose key:value and unknown or missing keys are refused
    Given an article whose file begins with a <!--build block of `key: value` lines
    When blog.manifest_parse parses it
    Then it returns every key and value verbatim, the body after the block, and no findings
    And a misspelled key or a missing required key returns a rule finding, not a silent pass
  Verify: `conveyor builtin run blog.manifest_parse --fixture docs/blog/fixtures/contract/manifest-loose.html` equals `scripts/blog_check.py:parse_manifest` on every article in `blog/` at the pinned ref; `manifest-unknown-key.html` reports `manifest.unknown_key` and `manifest-missing-key.html` reports `manifest.missing_key`.

  @verify=B09.2
  Scenario: The field ranges and the claim are enforced exactly
    Given a manifest with a 61-character title, a 109-character description, a two-sentence claim, or a 201-character share text
    When blog.contract_check runs
    Then each violation is one finding with its rule id, and a conforming fixture is clean
    And the claim must appear verbatim in the hero lede under `_flat` normalisation
  Verify: `conveyor builtin run blog.contract_check --fixture docs/blog/fixtures/contract/fields-*.html` reports `title.range`, `desc.range`, `claim.sentences`, `claim.verbatim` and `share.length` on the named fixtures; on `fields-clean.html` it reports no finding beyond the unconditional `research.required` the fixture does not declare.

  @verify=B09.3
  Scenario: Labels come only from the pinned taxonomy and role map
    Given the vocabulary snapshot loaded from content_ref
    When an article names an invented topic, an unknown role id, four primary roles, or an unknown RQ stance
    Then each is refused with a vocabulary rule id
    And conveyor records the taxonomy and role-map digests and never writes either file
  Verify: `conveyor builtin run blog.contract_check --fixture docs/blog/fixtures/contract/vocab-unknown.html` reports `vocab.unknown_topic`, `vocab.unknown_role`, `roles.too_many_primary`, `vocab.unknown_stance`; `contract-evidence.json` carries the sha256 of `docs/blog/taxonomy.json` and `docs/blog/role-map.md` at content_ref, and no vocabulary file exists under conveyor.

  @verify=B09.4
  Scenario: Furniture is build-generated from manifest dates, never authored
    Given an article source containing a byline, a related block, or a JSON-LD node
    When the contract gate runs
    Then it refuses the authored furniture
    And the build's byline uses published/updated only; two builds at different clock values are byte-identical
  Verify: `conveyor builtin run blog.contract_check --fixture docs/blog/fixtures/contract/furniture-authored.html` reports `furniture.authored`; in the homepage checkout, `SOURCE_DATE_EPOCH=0 make build` and `SOURCE_DATE_EPOCH=1700000000 make build` produce identical `dist/`, and the rendered byline reads the manifest's `updated`, not a timestamp.

  @verify=B09.5
  Scenario: The social card is committed at the contract path and size
    Given an article declaring `og-slug: blog-<slug>`
    When the card at `assets/og/blog-<slug>.png` is absent, or is not 1200x630, or its title exceeds 60 characters over three lines
    Then the contract gate fails
    And a committed 1200x630 card passes
  Verify: `conveyor builtin run blog.contract_check --fixture docs/blog/fixtures/contract/og-missing.html` reports `og.missing`; `og-1200x600.png` reports `og.dimensions`; the clean fixture reports no OG finding.

  @verify=B09.6
  Scenario: Naming, URL and accessibility rules hold
    Given an article with a seven-word slug or a slug colliding with an I18N_PAGES basename
    When the contract gate runs
    Then both are refused
    And a conforming article is served at `/blog/<slug>` with the required classes and WCAG AA
  Verify: `conveyor builtin run blog.contract_check --fixture docs/blog/fixtures/contract/slug-long.html` reports `slug.words` and `slug-i18n.html` reports `slug.i18n_collision`; the clean fixture's canonical URL is `/blog/<slug>` and the homepage `make verify` reports no accessibility finding for the page.

  @verify=B09.7
  Scenario: A vocabulary change is a corpus-wide migration read at a pinned ref
    Given a label renamed in taxonomy.json at a new content_ref
    When the corpus is checked against the new snapshot
    Then every article using the old label is named in the migration report
    And no article passes until its manifest is migrated, and conveyor still holds no taxonomy copy
  Verify: `conveyor builtin run blog.contract_check --vocabulary docs/blog/fixtures/taxonomy-renamed.json --corpus blog/` lists every affected slug with `vocab.unknown_topic`; `git ls-files | grep taxonomy.json` under conveyor returns nothing, and the evidence names the old and new content_ref.
```
Verify B09.1: crates/blog/tests/manifest.rs::manifest_parse_matches_blog_check_parse_manifest (to create)
Verify B09.2: crates/blog/tests/contract.rs::field_ranges_and_claim_verbatim (to create)
Verify B09.3: crates/blog/tests/vocabulary.rs::unknown_label_refused_and_digests_recorded (to create)
Verify B09.4: crates/blog/tests/furniture.rs::authored_furniture_refused_and_build_deterministic (to create)
Verify B09.5: crates/blog/tests/og_card.rs::og_missing_and_dimensions (to create)
Verify B09.6: crates/blog/tests/slug.rs::slug_words_and_i18n_collision (to create)
Verify B09.7: python3 -I scripts/ci/check-blog-plans.py --plan B09

## Reuse sources

- `scripts/blog_check.py:SITE_KEYS`/`BLOG_KEYS`/`REQUIRED`/`KNOWN` (lines 44–62) — the enforced
  manifest key sets, nullability and rule ids the ported engine must reproduce.
- `scripts/blog_check.py:parse_manifest` — the checker's parser, duplicated byte-for-byte from
  `assemble.py` with the comment "Same contract as scripts/assemble.py"; its behaviour is the port
  target, and it is deleted when B06 moves the checker onto the new tool.
- `scripts/assemble.py:parse_manifest` — the original parser: a regex anchored at byte 0 over the
  `<!--build … -->` block, splitting each line on the first `:` into loose `key: value` strings.
- `docs/blog/taxonomy.json` — the single vocabulary today: `beats.order`, 5 series, 3 audiences,
  3 evidence levels, 4 RQ stances, 3 role relevance values and 18 topics.
- `docs/blog/role-map.md` — role ids and families; `load_roles` reads the backticked-kebab first
  cells of its tables.
- `docs/blog/research-questions.md` and `docs/blog/sources.toml` — the RQ register ids and source
  ids the manifest memberships and citation-parity rules are checked against.
- `scripts/build.py:I18N_PAGES` — read by `load_i18n_basenames` via regex; the basename set the
  slug-collision rule refuses.
- `scripts/blog_index.py:byline`/`related_section`/`render`, `scripts/build.py:_article_furniture`/
  `_inject_share` and `partials/share.html` — the already-generated byline, related block, stub
  fill and share partial that the contract keeps derived rather than authored.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Manifest parser | Port the existing behaviour into the pure `blog.manifest_parse` builtin; delete the Python duplicate | Two byte-identical parsers are the drift risk B09 exists to remove |
| Vocabulary and taxonomy | Read the homepage files at `content_ref`, record their sha256, vendor nothing | Vendoring makes a label change in one repo invisible in the other; writing them puts content decisions in the pipeline |
| Furniture (byline, related, listing panel, JSON-LD, feed) | Reuse the build's existing generation | It is already build-generated; authoring it is refused and determinism holds |
| OG card rendering | Reuse B07's offline `make og-cards` / `scripts/og_cards.py` | Chrome is not byte-deterministic and generation is a GPU call |
| Rule engine and rule ids | Port `blog_check.py` once, sharing its rule ids and fixture corpus | The two gates must not disagree in opposite directions |
| Styling and accessibility | Reuse `.measure`, `.lede`, `.cite`, `.kn-table`, `.fig`, the hero shell and page-scoped `<style>` | No new framework and no per-article layout |
| Fixtures | Reuse one shared corpus under `docs/blog/fixtures/`, passed explicitly | `blog_check.py:187` warns `fixture-*` files under `blog/` are served |

## Risks

- **A second, divergent checker before B06 retires the Python one.** Effect: the two gates disagree
  in opposite directions. Mitigation: B09 creates no implementation until B06 ports the checker, and
  the port shares `docs/blog/fixtures/` with `blog_check.py`.
- **Port drift from the Python behaviour.** Effect: a port that stops matching the regex-anchored
  manifest, the markdown-table role extraction or the regex read of `I18N_PAGES`. Mitigation: the
  port preserves exact behaviour and proves equality against `scripts/blog_check.py:parse_manifest`
  on every article at the pinned ref.
- **Claims asserted but not proven.** Effect: the OG hard-fail is unlocated in `scripts/build.py`
  and a build timestamp could leak into JSON-LD. Mitigation: a fixture run through `make build` and
  two builds at different `SOURCE_DATE_EPOCH` values must prove both before the port is accepted.
- **Spec and checker already disagree.** Effect: the title band (≤60 vs 10–60), `robots`, and the
  unmechanised "this article" share-text rule. Mitigation: adopt the checker's stricter title band
  and `robots` requirement now and record the spec amendment; keep the share-text "this article"
  rule as the documented B09 refinement in `check_article` only (see Sanctioned refinement), not in
  `blog.check`, rather than making the parity checker stricter than the homepage.
- **A build-clock timestamp breaking determinism.** Effect: non-byte-identical builds and drifting
  metadata. Mitigation: manifest dates are the only dates, and the contract refuses authored
  furniture.

## Dependencies

- None required to start: this area reads only the homepage's published contract files.
- `consumed_by` B05 (manifest authoring), B06 (ports the checker and shares rule ids and fixtures),
  B07 (renders OG cards, runs the build and the feed).
- `platform` B08 for builtin registration and pinned-ref materialisation.
- `unit` #1711; rollup #1709.

## Out of scope

- Porting `scripts/blog_check.py` (B06) and the review checklist's judgement (§13, B06).
- Rendering OG cards and publishing (B07); retrieval and sitemap (§8, B07).
- Changing the taxonomy's content, series or topics (homepage repo, §16, B10).
- The listing/filter UI and translation.

## Open questions

- Which title rule is the contract: the spec's ≤60 or the checker's 10–60? This plan enforces
  10–60 until the spec is amended, and records the amendment as the decision.
- Where is the build's OG hard-fail implemented? The checker's comment asserts it; a fixture run
  through `make build` must prove it before the port claims it.
- Is `robots` a required blog key (checker) or an optional site key (§6)? The plan follows the
  checker.
- Does JSON-LD carry `dateModified` from the manifest `updated`, and is that asserted anywhere?
  No rule id exists yet.
- Pinned-ref granularity: one homepage commit for the whole programme or one per article (B01).
- Feed item count and truncation policy are not specified; `/blog/feed.xml` is required (§7,
  §13 #16) but the size contract is open.
