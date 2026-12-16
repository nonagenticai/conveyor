# S14 search-relevance receipt — the shipped `search.query` beats the ILIKE floor

Unit: conveyor#2237 · measured 2026-12-15 at `fa3f6da2fb350f00c7049eccaa9f2069f14ff692`.

Command (`--ignored`, starts a `postgres:19` container and seeds the 128-asset corpus):

```sh
~/.claude/scripts/cargo-guard.py test -p conveyor-api --test search_eval -- --ignored --nocapture
```

Result: `test full_text_beats_the_ilike_floor ... ok`; `1 passed; 0 failed; 0 ignored` (8.40 s).

| intent | n | A recall@5 | B recall@5 | A MRR | B MRR |
|---|---|---|---|---|---|
| exact_key | 10 | 1.000 | 1.000 | 1.000 | 1.000 |
| title | 10 | 1.000 | 1.000 | 1.000 | 1.000 |
| body_phrase | 8 | 1.000 | 1.000 | 1.000 | 0.729 |
| paraphrase | 6 | 0.000 | 1.000 | 0.000 | 1.000 |
| typo | 6 | 0.167 | 1.000 | 0.167 | 1.000 |
| overall | 40 | 0.725 | 1.000 | 0.725 | 0.946 |

B−A recall@5 = 0.275 ≥ 0.20; no intent below 0.60 on the engine; the engine never loses to
the floor on any intent; the typo/paraphrase floor guards hold (B floor recall 0.167/0.000).
