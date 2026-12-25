-- 0271_job_industry_key.sql — R16-A of the research capability: a job key is unique per industry,
-- not per tenant (docs/plans/research-capability/README.md §4.2; tracking issue #3423).
--
-- One tenant may hold several industries, and two industries may name the same job key (for
-- example `researcher` under `research` and under a domain industry). The `0001`/`0040`
-- constraint `job_catalogue_tenant_key_key` scoped the job key to the whole tenant; the
-- uniqueness moves to `(tenant_id, industry_id, job_key)`. `industry_id` is NOT NULL, so the same
-- key is free in another industry and still unique inside its own.
--
-- Expand-only: no row is rewritten or dropped; the previous release's reads stay valid. Forward
-- only: never edit after this slice closes (CONTRACT §2).

-- The architecture buildout (0287_skill_assessment_links.sql) adds a NOT VALID composite FK
-- `architecture_skill_assessment(tenant_id, job_key) -> job_catalogue(tenant_id, job_key)` that
-- depends on the tenant-wide unique constraint this migration replaces. The 2026-12-25 merge
-- renumbered this lane after main's migrations, so the FK and the old unique exist here; move
-- the FK onto the per-industry unique target, carrying the optional industry on the assessment.
ALTER TABLE architecture_skill_assessment
    DROP CONSTRAINT IF EXISTS architecture_skill_assessment_job_fk;
ALTER TABLE architecture_skill_assessment
    ADD COLUMN IF NOT EXISTS industry_id uuid;
ALTER TABLE job_catalogue
    DROP CONSTRAINT IF EXISTS job_catalogue_tenant_key_key;
ALTER TABLE job_catalogue
    ADD CONSTRAINT job_catalogue_industry_key_unique UNIQUE (tenant_id, industry_id, job_key);
ALTER TABLE architecture_skill_assessment
    ADD CONSTRAINT architecture_skill_assessment_job_fk
        FOREIGN KEY (tenant_id, industry_id, job_key)
        REFERENCES job_catalogue (tenant_id, industry_id, job_key) NOT VALID;
