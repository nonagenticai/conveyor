# S07 acceptance receipt — conveyor-e2e (fixture, short: no EXPLAIN block)

## Revision

Revision: 4a429c6c51d0e9b7a3f2c8d1e0b6a5f4c3d2e1b0

## Targets

| # | target | result |
|---|---|---|
| 1 | revision_sequence | PASS |
| 2 | seed_idempotent | PASS |
| 3 | gin_indexes | PASS |
| 4 | relevance_eval | PASS |
| 5 | traceability | PASS |
| 6 | orphan_check | PASS |

## search_eval

- `BASELINE=ab` — recall@5 0.81
- `BASELINE=c` — recall@5 0.62
- `GRID=1` — grid recorded
- §5.6 pgvector decision: no pgvector. Decision recorded.

## S07-artefact-standard

S07-artefact-standard re-run after publishing the seven A–D artefacts: PASS.

## Lesson

Lesson: record the run.

## §10.3 correction

`outline`/`outline_node` do not exist; migration 0011 dropped them.
