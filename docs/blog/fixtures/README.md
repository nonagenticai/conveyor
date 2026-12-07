# B09 blog content-contract fixtures

The differential corpus for `crates/blog` (issue #1721). It is **test data only**: no runtime
code reads these files. The pipeline reads the homepage vocabulary at the pinned `content_ref`
(B01) and never a copy here.

## Layout

- `contract/` — one article per rule, plus the conforming `fields-clean.html`. Each violation
  fixture is a full, otherwise-clean article so the check yields exactly the rule under test.
  The `og-*.png` files are real IHDR-only PNGs used by the `og.dimensions` and clean-card cases.
- `corpus/` — the two articles the migration test runs against `taxonomy-renamed.json`.
- `homepage/` — **verbatim** copies of the homepage contract files at the pin:
  `taxonomy-pinned.json` (from `docs/blog/taxonomy.json`), `role-map.md`,
  `research-questions.md`, `sources.toml`, and the full `build.py`. They are not a conveyor
  vocabulary and are never read at runtime. `PINNED.sha256` records each file's sha256 at
  homepage commit `e181075b3bc3b1cce6c9fdb9193610d8a51f4afd`; the
  `pinned_homepage_fixtures_match_the_content_ref` test recomputes them, so any drift fails. The
  canonical names (`taxonomy.json`, `role-map.md`, …) exist only here as fixtures, never on the
  production path `docs/blog/<file>` (asserted by `production_holds_no_vocabulary_copy`).
- `taxonomy-renamed.json` — derived from `taxonomy-pinned.json` by renaming `throughput` to
  `flow-throughput`; the migration check must name every article still using the old id with
  `vocab.unknown_topic`.
- `differential/blog_check_oracle.py` — `scripts/blog_check.py:parse_manifest`, copied verbatim
  from the pin. It is the differential oracle, not a second checker; B06 deletes it with the
  Python parser it witnesses.

## Rule ids exercised

`manifest.missing_block`, `manifest.unknown_key`, `manifest.missing_key`, `title.range`,
`desc.range`, `claim.sentences`, `claim.verbatim`, `share.length`, `vocab.unknown_topic`,
`vocab.unknown_role`, `vocab.unknown_stance`, `roles.too_many_primary`, `furniture.authored`,
`og.missing`, `og.dimensions`, `slug.words`, `slug.i18n_collision`, `a11y.classes`,
`a11y.heading_order`, `a11y.img_alt`, `a11y.table_header`, `a11y.figure_caption`,
`a11y.contrast`.

## Regeneration

The fixtures were generated once and committed; they are the contract, so edit them deliberately.
Each article's visible word count sits inside the `development` band (600–1000) so no fixture
fails on `words.range` by accident.
