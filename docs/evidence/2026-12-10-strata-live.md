# S15 strata live receipt — 2026-12-10

The ignored live targets ran against a real `strata_rag` on this box, not a stub.

- Stack: the repo's `strata` compose profile (`strata-db` Postgres 19 + `strata-rag`), image
  `ghcr.io/nonagenticai/strata-rag@sha256:c8fb7f7b5ad1567684585c1e698c5bae7f7a0d8721b636e0b1b3e08f7077ae16`
  (amd64 under emulation), embeddings/rerank at the estate text host. The platform-owner variable
  is deliberately unset: the property tests run as an ordinary tenant.
- Command: `CONVEYOR_STRATA_RAG_URL=http://127.0.0.1:8092 ~/.claude/scripts/cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`
- Result at the lane head: `test result: ok. 3 passed; 0 failed` — `pinned_version_does_not_change_pinned_hits` (STRATA.1), `two_cards_yield_two_documents` (STRATA.2), and the existing ingest/query/prune target.
- First attempt lesson: a shared-target build served a sibling worktree's `conveyor-store` metadata
  (`set_publishable_tx` arity), the documented stale-artifact race; touching the crate roots fixed it.

## Measured deviation recorded

strata_rag dedupes **byte-identical** text to one document id across distinct `source_id`s. S15
property (f) as written ("two cards with identical note bodies produce two documents") therefore
cannot hold at the strata layer; the per-card guarantee is the conveyor's own document rows. The
test pins the no-merge property with distinct per-card bodies and records the upstream dedupe here.

## Teardown

The compose profile (containers and the `strata-db` volume) is stopped after the run; the web e2e
stack (serve/worker/stubs, `pg-2115`, `redis-2115`) is stopped separately.
