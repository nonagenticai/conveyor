-- 0190_site_publish.sql — the site publish ledger (#2377 U3: `site.publish` / `site.verify`).
--
-- Expand-only. One row per (tenant, site, plan_sha): it records the repository, base branch,
-- head branch, PR and rendered files that carry one deterministic plan. A repeat publish of the
-- same plan adopts the open PR (the conflict clause updates the row); a changed plan is refused
-- before any row is written. `site.verify` reads the recorded branch and files back from GitHub
-- and requires every page to carry the plan marker.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern), and every statement in
-- the action layer also binds `tenant_id` explicitly.

CREATE TABLE site_publish (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    site          text NOT NULL CHECK (site ~ '^[A-Za-z0-9][A-Za-z0-9_-]*$'),
    plan_sha      text NOT NULL CHECK (plan_sha ~ '^[0-9a-f]{64}$'),
    repository_id uuid NOT NULL,
    base          text NOT NULL CHECK (btrim(base) <> '' AND base NOT LIKE '%/%'),
    branch        text NOT NULL CHECK (btrim(branch) <> ''),
    commit_sha    text NOT NULL,
    pr_number     bigint NOT NULL CHECK (pr_number > 0),
    pr_url        text NOT NULL,
    files         text[] NOT NULL DEFAULT '{}',
    adopted       boolean NOT NULL DEFAULT false,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT site_publish_tenant_site_plan_key UNIQUE (tenant_id, site, plan_sha),
    CONSTRAINT site_publish_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT site_publish_repository_fk
        FOREIGN KEY (repository_id) REFERENCES repository (id)
);

CREATE INDEX site_publish_site_updated_idx
    ON site_publish (tenant_id, site, updated_at DESC, id);

ALTER TABLE site_publish ENABLE ROW LEVEL SECURITY;
ALTER TABLE site_publish FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON site_publish FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
