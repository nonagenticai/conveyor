# S07 acceptance receipt — conveyor-e2e (fixture, complete)

## Revision

Revision: 4a429c6c51d0e9b7a3f2c8d1e0b6a5f4c3d2e1b0

## Targets

The six gate test targets, one run:

| # | target | result |
|---|---|---|
| 1 | revision_sequence | PASS |
| 2 | seed_idempotent | PASS |
| 3 | gin_indexes | PASS |
| 4 | relevance_eval | PASS |
| 5 | traceability | PASS |
| 6 | orphan_check | PASS |

## EXPLAIN

EXPLAIN (ANALYZE, BUFFERS) over the search query under enable_seqscan=off:

- Index Scan using requirements_search_gin (idx_scan +412 on a 50k-row load)
- Bitmap Index Scan on catalogue_entry_gin (idx_scan +318)

## search_eval

- `BASELINE=ab` — recall@5 0.81, MRR 0.66 (B meets the targets and B >= C)
- `BASELINE=c` — recall@5 0.62, MRR 0.48
- `GRID=1` — grid over A/B/C/D recorded
- §5.6 pgvector decision: no pgvector extension; tsvector with the GIN indexes above remains the retrieval index. Decision recorded.

## S07-artefact-standard

S07-artefact-standard re-run after publishing the seven A–D artefacts: PASS.

## Lesson

Lesson: the functional gate was owed and unrecorded at close; record the six-target run with the
EXPLAIN block as the close evidence, never a prose claim.

## §10.3 correction

Plan §10.3 assumes `outline`/`outline_node` exist; they do not exist — migration 0011 dropped
them, and S08 must not recreate them by assumption.
