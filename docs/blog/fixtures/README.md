# B09 blog content-contract fixtures

The differential corpus for `crates/blog` (issue #1721). It is **test data only**: no runtime
code reads these files. The pipeline reads the homepage vocabulary at the pinned `content_ref`
(B01) and never a copy here.

## Layout

- `contract/` — one article per rule, plus the conforming `fields-clean.html`. Each violation
  fixture is a full, otherwise-clean article so the check yields exactly the rule under test.
  The `og-*.png` files are real IHDR-only PNGs used by the `og.dimensions` and clean-card cases.
- `corpus/` — the two articles the migration test runs against `taxonomy-renamed.json`.
- `homepage/` — the pinned homepage contract files, used as the vocabulary snapshot:
  `taxonomy.v1.json`, `role-map.md`, `research-questions.md`, `sources.toml` and a `build.py`
  carrying the exact `I18N_PAGES` block. They are **fixtures pinned to homepage commit
  `e181075b3bc3`**, not a conveyor vocabulary. They are deliberately not named `taxonomy.json`:
  conveyor must hold no file the loader could mistake for the real vocabulary.
- `taxonomy-renamed.json` — the same taxonomy with `throughput` renamed to `flow-throughput`;
  the migration check must name every article still using the old id with `vocab.unknown_topic`.
- `differential/blog_check_oracle.py` — `scripts/blog_check.py:parse_manifest`, copied verbatim
  from the pin. It is the differential oracle, not a second checker; B06 deletes it with the
  Python parser it witnesses.

## Rule ids exercised

`manifest.missing_block`, `manifest.unknown_key`, `manifest.missing_key`, `title.range`,
`desc.range`, `claim.sentences`, `claim.verbatim`, `share.length`, `vocab.unknown_topic`,
`vocab.unknown_role`, `vocab.unknown_stance`, `roles.too_many_primary`, `furniture.authored`,
`og.missing`, `og.dimensions`, `slug.words`, `slug.i18n_collision`.

## Regeneration

The fixtures were generated once and committed; they are the contract, so edit them deliberately.
Each article's visible word count sits inside the `development` band (600–1000) so no fixture
fails on `words.range` by accident.
