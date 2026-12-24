-- 0276_waiver_review_calendar_tenant_fk.sql — conveyor#3339 (WFK.1–WFK.2, renumbered from the
-- issue's planned 0240 at pickup; 0243 was the next free id): the architecture review calendar's
-- waiver reference becomes a tenant-composite foreign key.
--
-- 0241 created `architecture_review_calendar` with a single-column
-- `waiver_id` foreign key (constraint `architecture_review_calendar_waiver_fk`).
-- A foreign-key check bypasses RLS, so a row could name another tenant's waiver id if
-- row-level security were bypassed. This
-- migration adds the tenant-composite unique key on `architecture_waiver` and replaces the
-- constraint with `FOREIGN KEY (tenant_id, waiver_id) REFERENCES architecture_waiver (tenant_id,
-- id) ON DELETE CASCADE`, mirroring the 0242 strategy/architecture join pattern.
--
-- Expand-only: no table, column, nullability or RLS change; no backfill. Existing calendar rows
-- were written through the tenant-scoped path, so every `(tenant_id, waiver_id)` resolves to a
-- waiver in the same tenant and the new FK validates them. Forward only: never edit after this
-- migration lands (migrations/README.md).

ALTER TABLE architecture_waiver
    ADD CONSTRAINT architecture_waiver_tenant_id_key UNIQUE (tenant_id, id);

ALTER TABLE architecture_review_calendar
    DROP CONSTRAINT architecture_review_calendar_waiver_fk;

ALTER TABLE architecture_review_calendar
    ADD CONSTRAINT architecture_review_calendar_waiver_fk
    FOREIGN KEY (tenant_id, waiver_id)
    REFERENCES architecture_waiver (tenant_id, id)
    ON DELETE CASCADE;
