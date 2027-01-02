-- 0340_issue_registry_snapshot.sql — conveyor#4779: the last good issue list per tenant repository.
--
-- Expand only: one new table; never edit after this lane merges (migrations/README.md).
--
-- One row per (tenant, repository) holds the last complete GitHub issue list loaded for that
-- repository. `loaded_at` is the moment the list was loaded (the age a fresh server reports),
-- `confirmed_at` is when the same list was last confirmed unchanged, and `written_at` is the
-- last changed write (the pause between changed lists). A tenant or repository delete removes
-- the row through the foreign keys. FORCE RLS with the `tenant_isolation` policy follows the
-- `record_snapshot` pattern (0126_record_snapshot.sql).

CREATE TABLE issue_registry_snapshot (
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id uuid NOT NULL,
    issues        text NOT NULL,
    loaded_at     timestamptz NOT NULL,
    confirmed_at  timestamptz NOT NULL DEFAULT now(),
    written_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, repository_id),
    CONSTRAINT issue_registry_snapshot_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT issue_registry_snapshot_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE
);

CREATE INDEX ix_issue_registry_snapshot_repository
    ON issue_registry_snapshot (repository_id);

ALTER TABLE issue_registry_snapshot ENABLE ROW LEVEL SECURITY;
ALTER TABLE issue_registry_snapshot FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON issue_registry_snapshot FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
