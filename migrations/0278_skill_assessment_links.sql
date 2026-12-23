-- 0278_skill_assessment_links.sql — conveyor#3154 (WP-2, MSH.2): skill assessment links and
-- runtime owner.
--
-- Expand only:
--   * `architecture_skill_assessment.(tenant_id, job_key)` references the tenant's
--     `job_catalogue` position. NOT VALID: rows recorded before this migration (including the
--     recorded baseline and legacy free-text roles) are not scanned and stay readable; every new
--     write is checked by the constraint and by the action validation.
--   * `owner_role` names the seeded runtime role that owns the assessments (`architect`); the
--     column has a default so existing rows are valid without a backfill and the constraint
--     refuses a blank role. Added to both assessment tables.
-- No existing column is removed or narrowed. Forward only: never edit after this slice closes
-- (migrations/README.md).

ALTER TABLE architecture_skill_assessment
    ADD CONSTRAINT architecture_skill_assessment_job_fk
        FOREIGN KEY (tenant_id, job_key)
        REFERENCES job_catalogue (tenant_id, job_key) NOT VALID,
    ADD COLUMN owner_role text NOT NULL DEFAULT 'architect'
        CONSTRAINT architecture_skill_assessment_owner_role_not_blank
        CHECK (btrim(owner_role) <> '');

ALTER TABLE architecture_maturity
    ADD COLUMN owner_role text NOT NULL DEFAULT 'architect'
        CONSTRAINT architecture_maturity_owner_role_not_blank
        CHECK (btrim(owner_role) <> '');
