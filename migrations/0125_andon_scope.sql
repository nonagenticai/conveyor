-- 0125_andon_scope.sql — the andon cord names the scope it stops (SPEC_V2 D78; issue #1258 P1;
-- docs/plans/inception/GEMBA-WALK/11-backend-feature-inventory.md §7 U15).
--
-- Today's cord is the tenant-global one. Every existing row becomes `scope_kind = 'tenant'`
-- with a NULL `scope_id`; DDL with a constant DEFAULT is what backfills them (it applies to
-- every existing row without a separate UPDATE, which FORCE RLS would hide from the owner).
-- A local cord is a second row on the same tenant.
--
-- `scope_id` is polymorphic by design: it names the row its `scope_kind` selects (a programme,
-- a project, a work package, …), so there is no FK — the kind's store read resolves it inside
-- the tenant (the `position_scope` rule of 0119). The CHECKs below are the model: the tenant
-- scope carries NO id, every local scope carries exactly one. The kind list is D78's.
--
-- ⚠️ NON-ADDITIVE (migrations/README.md § "Expand/contract is mandatory"): the tenant-only
-- primary key cannot coexist with a second row per tenant, so this migration drops it. An
-- application-only rollback to the prior release's `ON CONFLICT (tenant_id)` engage is
-- therefore refused; the deploy's rollback plan records `backward_compatible = false` and
-- names the schema restore path.
--
-- RLS is unchanged: `andon_state` keeps its `tenant_isolation` policy and FORCE.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE andon_state
    ADD COLUMN scope_kind text NOT NULL DEFAULT 'tenant',
    ADD COLUMN scope_id uuid;

ALTER TABLE andon_state DROP CONSTRAINT andon_state_pkey;

ALTER TABLE andon_state
    ADD CONSTRAINT andon_state_scope_kind_ck CHECK (scope_kind IN (
        'tenant', 'floor', 'group', 'agent', 'portfolio', 'programme', 'project',
        'work_package'
    )),
    -- A tenant cord is the whole tenant; a local cord must name the one row it stops.
    ADD CONSTRAINT andon_state_scope_id_ck CHECK (
        (scope_kind = 'tenant' AND scope_id IS NULL)
        OR (scope_kind <> 'tenant' AND scope_id IS NOT NULL)
    );

-- One row per (tenant, kind, scope row). NULLS NOT DISTINCT makes the tenant row's NULL
-- `scope_id` collide with itself instead of every engage inserting a second tenant row
-- (0119's `uq_position` uses the same rule).
CREATE UNIQUE INDEX uq_andon_state_scope ON andon_state (tenant_id, scope_kind, scope_id)
    NULLS NOT DISTINCT;
