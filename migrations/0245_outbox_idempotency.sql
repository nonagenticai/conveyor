-- 0245_outbox_idempotency.sql — payload-hash outbox idempotency and the abandon run guard
-- (MECH.3.1, MECH.3.2).
--
-- Expand-only:
--   * `event.idempotency_key` is nullable, so every existing row and every raw-SQL writer keeps
--     working; new writers set it. The unique index is partial (`WHERE idempotency_key IS NOT
--     NULL`) and tenant-scoped, so an identical `(tenant, key)` write dedupes onto one row while
--     two tenants may hold the same key.
--   * `run.status` gains one value (`abandoned`) in a wider CHECK: every previously legal status
--     stays legal. `uq_run_live`'s partial predicate names only the three live statuses
--     (`queued`, `running`, `waiting_approval`), which is unchanged: an abandoned run is terminal
--     and frees the card's live-run slot, exactly as `cancelled` does.

ALTER TABLE event ADD COLUMN idempotency_key text;

CREATE UNIQUE INDEX uq_event_idempotency
    ON event (tenant_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;

ALTER TABLE run DROP CONSTRAINT run_status_check;

ALTER TABLE run
    ADD CONSTRAINT run_status_check
    CHECK (status IN ('queued', 'running', 'waiting_approval', 'succeeded',
                      'failed', 'cancelled', 'abandoned'));
