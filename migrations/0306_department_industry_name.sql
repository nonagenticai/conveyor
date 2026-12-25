-- 0263_department_industry_name.sql — R16-0 of the research capability: department names are
-- unique per industry, not per tenant (docs/plans/research-capability/README.md §4.2;
-- tracking issue #3423).
--
-- One tenant may hold several industries, and two industries may name the same department
-- (`evidence` under both `research` and `health-technology-assessment`). The `0001` constraint
-- `department_tenant_name_key` scoped the name to the whole tenant, so installing the research
-- template over an existing HTA tenant collided on the shared department name. The uniqueness
-- moves to `(tenant_id, industry_id, name)`: the same name is free in another industry and
-- still unique inside its own. Rows with no industry (legacy rows predating 0039) keep the old
-- tenant-wide invariant through the partial index below.
--
-- Expand-only: no row is rewritten or dropped; the previous release's reads and writes stay
-- valid (it may create departments only where they are unique, which is a subset of this
-- constraint). Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE department
    DROP CONSTRAINT IF EXISTS department_tenant_name_key;

ALTER TABLE department
    ADD CONSTRAINT department_industry_name_key UNIQUE (tenant_id, industry_id, name);

-- Legacy rows without an industry stay unique per tenant by name.
CREATE UNIQUE INDEX uq_department_tenant_name_unassigned
    ON department (tenant_id, name)
    WHERE industry_id IS NULL;
