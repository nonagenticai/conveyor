-- 0202_task_owner_status_blocker.sql — work-package task ownership, status and blocker.
--
-- Forward only: expand/contract (migrations/README.md). A task gains an optional owner seat
-- (`owner_position_id`), a typed workflow status (`todo|in_progress|blocked|done`) and the
-- blocker text a blocked task must carry. The legacy `done` boolean stays authoritative for
-- older readers and is kept in step with `status` by the writers; the migration backfills the
-- existing `done = true` rows so no stored task disagrees with itself.
--
-- `owner_position_id` is tenant-safe: the composite FK `(tenant_id, owner_position_id)` targets
-- `position (tenant_id, id)` so a seat from another tenant cannot be named even though an FK
-- trigger bypasses RLS. `ON DELETE SET NULL (owner_position_id)` clears only the seat column
-- when the seat is removed, leaving the task and its tenant in place.
--
-- The status/blocker CHECK is additive and satisfied by every existing row after the backfill
-- (`todo` with a null blocker, or `done` with a null blocker). It does not tie `done` to `status`
-- at the database layer in this expand step: a prior release still writes only `done`, and a
-- cross-column CHECK would make that rollback path fail.
--
-- The backfill runs per tenant under FORCE RLS (the 0142/0182 pattern): `task` carries
-- `tenant_isolation` on `app_current_tenant()` and the migrate role is NOSUPERUSER NOBYPASSRLS,
-- so an unscoped UPDATE would match zero rows. Setting `app.current_tenant` per tenant makes each
-- tenant's `done = true` rows visible; the condition is idempotent (a row already at `done` is
-- untouched on a second apply).

ALTER TABLE position
    ADD CONSTRAINT position_tenant_id_key UNIQUE (tenant_id, id);

ALTER TABLE task
    ADD COLUMN owner_position_id uuid,
    ADD COLUMN status text NOT NULL DEFAULT 'todo',
    ADD COLUMN blocker text;

DO $$
DECLARE
    t uuid;
BEGIN
    FOR t IN SELECT id FROM tenant ORDER BY id LOOP
        PERFORM set_config('app.current_tenant', t::text, true);
        UPDATE task SET status = 'done'
         WHERE tenant_id = t AND done AND status <> 'done';
    END LOOP;
END
$$;

ALTER TABLE task
    ADD CONSTRAINT task_status_vocab
        CHECK (status IN ('todo', 'in_progress', 'blocked', 'done')),
    ADD CONSTRAINT task_blocker_required
        CHECK (status <> 'blocked' OR (blocker IS NOT NULL AND btrim(blocker) <> '')),
    ADD CONSTRAINT task_owner_position_fk
        FOREIGN KEY (tenant_id, owner_position_id)
        REFERENCES position (tenant_id, id)
        ON DELETE SET NULL (owner_position_id);

CREATE INDEX ix_task_owner ON task (tenant_id, owner_position_id)
    WHERE owner_position_id IS NOT NULL;
