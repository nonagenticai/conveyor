# B09 / B04 blog fixtures

The differential corpus for `crates/blog` (issue #1721). It is **test data only**: no runtime
code reads these files. The pipeline reads the homepage vocabulary at the pinned `content_ref`
(B01) and never a copy here.

## Layout

- `contract/` — one article per rule, plus the conforming `fields-clean.html`. Each violation
  fixture is a full, otherwise-clean article so the check yields the intended rule(s) under
  test. The issue #2811 divergence fixtures also live here: `conveyor-as-a-game-of-life.html`
  and `research-exempt-other.html` (D1), `research-required.html`, `research-clean.html`,
  `research-artefacts.html`, `research-rq-stance.html` (D2), `heading-label.html` (D3),
  `claim-lede-body.html`, `claim-no-lede.html`, `claim-flat-whitespace.html` (D4),
  `citation-locators.html`, `citation-prefix-only.html` (D5), `sections-repeated.html`,
  `questions-shape.html` (D6), `fixture-sample.html` (D7), `share-self-reference.html` (D8),
  and the failing-ledger pairs `research-ledger-failing.html` (primary claim missing its page
  span), `research-ledger-citation.html` (citation span outside the claim's pages/chapter) and
  `research-ledger-declared.html` (declared source with no dossier claim), each naming its dossier
  under `homepage/research/`. The older fixtures that name no `research:` dossier (all contract
  fixtures predating D1–D8 except the reviewed exempt exemplar) predate the unconditional
  `research:` rule, so both checkers also emit `research.required` on them. The `og-*.png` files
  are real IHDR-only PNGs used by the `og.dimensions` and clean-card cases.
- `corpus/` — the two articles the migration test runs against `taxonomy-renamed.json`.
- `dossier/` — B04's typed-dossier corpus: `*.toml` dossiers, one violation each, plus the clean
  dossier and the artefacts-only case. `cite-*.toml` pairs with a `.html` article (a
  `<span class="cite">(source, ch. N, pp. X–Y)</span>` citation) and a `.declared` sidecar (the
  manifest `sources:` ids) for the coverage verdict. `cite-loose` (a proper citation outside a
  span), `cite-unmarked` (an in-span `p.` citation, which the pinned checker does not count) and
  `cite-uncovered` (an unregistered source) exercise the pinned blog_check.py rule at `:291`/`:301`.
- `homepage/` — **verbatim** copies of the homepage contract files at the pin:
  `taxonomy-pinned.json` (from `docs/blog/taxonomy.json`), `role-map.md`,
  `research-questions.md`, `sources.toml`, and the full `build.py`. They are not a conveyor
  vocabulary and are never read at runtime. `PINNED.sha256` records each file's sha256 at
  homepage commit `e181075b3bc3b1cce6c9fdb9193610d8a51f4afd`; the
  `pinned_homepage_fixtures_match_the_content_ref` test recomputes them, so any drift fails. The
  canonical names (`taxonomy.json`, `role-map.md`, …) exist only here as fixtures, never on the
  production path `docs/blog/<file>` (asserted by `production_holds_no_vocabulary_copy`).
  `homepage/research/` holds the supporting dossier TOMLs that the issue #2811 divergence
  fixtures resolve their `research:` field against in the differential tests; they are not
  covered by `PINNED.sha256`.
- `taxonomy-renamed.json` — derived from `taxonomy-pinned.json` by renaming `throughput` to
  `flow-throughput`; the migration check must name every article still using the old id with
  `vocab.unknown_topic`.
- `differential/blog_check_oracle.py` — `scripts/blog_check.py:parse_manifest`, copied verbatim
  from the pin. It is the differential oracle, not a second checker; B06 deletes it with the
  Python parser it witnesses.
- `differential/dossier_oracle.py` — `scripts/research.py:check_dossier` plus the
  `blog_check.py` declared==cited rule, copied from the same pin with the registry parameterised.
  The B04.7 test compares its `ok` to `conveyor_blog::validate`'s on every `dossier/` fixture;
  a divergent rule is a Rust defect.
- `differential/blog_check_article_oracle.py` — `scripts/blog_check.py:check_article` and its
  helpers plus the vendored `research.check_dossier`, copied verbatim from homepage commit
  `22b1cc1a` (blog_check blob `fe454bde268f`, research.py blob `7cad71f332`) with the file
  wiring changed: `--home`, `--og-dir`, `--research-root`, and the article display path mapped to
  the production `blog/<slug>.html` so messages do not depend on argv. The parity and CP.12 tests
  compare `conveyor_blog::check` to it over the whole corpus. The Rust port implements the
  homepage ledger's capture-index-free behaviour (`captured = {}`): filesystem capture-index/capture
  file/size/sha256 checks remain a documented boundary because `CheckInput` carries no filesystem
  or capture input.

## Rule ids exercised

`manifest.missing_block`, `manifest.unknown_key`, `manifest.missing_key`, `title.range`,
`title.colon_suffix`, `desc.tag`, `desc.range`, `claim.empty`, `claim.length`,
`claim.sentences`, `claim.verbatim`, `claim.lede`, `share.length`, `share.hashtags`,
`share.short`, `vocab.unknown_series`, `vocab.unknown_audience`, `vocab.unknown_topic`,
`vocab.unknown_evidence`, `vocab.unknown_role`, `vocab.unknown_relevance`,
`vocab.unknown_rq`, `vocab.unknown_stance`, `audience.count`, `topics.count`,
`roles.too_many_primary`, `furniture.authored`, `og.missing`, `og.slug_mismatch`,
`og.dimensions`, `slug.kebab`, `slug.words`, `slug.i18n_collision`, `a11y.classes`,
`a11y.heading_order`, `a11y.heading_label`, `a11y.img_alt`, `a11y.table_header`,
`a11y.figure_caption`, `a11y.contrast`, `beats.missing`, `beats.order`,
`section.repeated_id`, `questions.missing`, `questions.shape`, `date.order`, `date.format`,
`scripts.basename`, `sources.unknown`, `sources.citation_outside_span`,
`sources.cited_not_declared`, `sources.declared_not_cited`, `sources.origins_empty`,
`research.exempt`, `research.required`, `research.path`, `research.missing`,
`research.dossier`, `research.artefacts`, `research.rq_stance`,
`fixture.in_published_dir`. `share.self_reference` is a `check_article` refinement only;
`blog.check` emits none (D8).

`a11y.heading_label` (BLOG-SPEC §8.1) refuses an `<h2>` phrased as a beat label instead of the
reader's question. The vocabulary loader therefore requires `taxonomy.json` to carry a
non-empty `beats.labels` object, matching the homepage `taxonomy_problems` rule; a missing or
empty map is refused as an invalid vocabulary before any article is checked.

## Regeneration

The fixtures were generated once and committed; they are the contract, so edit them deliberately.
Each article's visible word count sits inside the `development` band (600–1000) so no fixture
fails on `words.range` by accident.
