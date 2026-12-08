-- conveyor#1821: the needs-review queue a run enters by an explicit `review.request`.
--
-- A run is queued only when a reviewer asks (there is no "needs-review" run status to read); one
-- row is one queued run. A repeated request on the same run keeps one open item — the partial
-- unique index below is the database's copy of that rule, so a direct INSERT cannot open a second
-- item either. Dismissal is terminal for the row: it records who, when and why, and the run may be
-- requested again as a fresh open row.
--
-- `reminded_at` makes the 24-hour reminder a once-only fact: the reminder pass selects open rows
-- with `reminded_at IS NULL` and stamps it, so a second pass never re-reminds. The pass is
-- tenant-scoped at the caller (see `crates/store/src/review.rs`): `review_item` is FORCE RLS and
-- there is no BYPASSRLS role, so the worker enumerates tenants and runs each inside a scope.
--
-- Every row is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on `app_current_tenant()`
-- (the 0128/0054 pattern). The store's reads and writes also carry an explicit `tenant_id` — RLS
-- is the backstop, not the only filter.
CREATE TABLE review_item (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    run_id         uuid NOT NULL,
    requested_by   text NOT NULL,
    state          text NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'dismissed')),
    dismiss_reason text,
    dismissed_by   text,
    dismissed_at   timestamptz,
    reminded_at    timestamptz,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT review_item_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    -- A dismissed row records the actor, the instant and the reason together; an open row
    -- records none of them. The action layer can therefore never leave a half-dismissed row.
    CONSTRAINT review_item_dismiss CHECK (
        (state = 'dismissed') = (dismissed_at IS NOT NULL)
        AND (state = 'dismissed') = (dismiss_reason IS NOT NULL)
        AND (state = 'dismissed') = (dismissed_by IS NOT NULL)
    )
);

-- One OPEN item per (tenant, run): the dismiss-then-request-again path inserts a new open row
-- because a dismissed row falls outside this partial index.
CREATE UNIQUE INDEX review_item_open_run
    ON review_item (tenant_id, run_id) WHERE state = 'open';

-- The queue read: this tenant's open items, oldest first.
CREATE INDEX review_item_queue
    ON review_item (tenant_id, state, created_at);

ALTER TABLE review_item ENABLE ROW LEVEL SECURITY;
ALTER TABLE review_item FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON review_item FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
