-- 0135_benefit_plan_structures.sql — #1591 (T10, MSP/TOGAF deepening U2): the guide's plan
-- artefacts become legal kinds, a plan binds to the benefit profiles it schedules, and the
-- benefits map records benefit-on-benefit dependencies.
--
-- The 2016 workshop guide pairs each of information, communications, quality, resource and
-- delivery with a strategy AND a plan (slides 41–48); only the seven `*_strategy` kinds and
-- `benefits_realization_plan` existed. It also asks a realization plan to say when each benefit
-- or group of benefits is expected (slide 41) and the benefits map to show dependencies between
-- benefits (slides 37–38). This migration supplies the vocabulary and the two edges; it does not
-- author content or backfill a plan.
--
-- Forward only: the kind CHECK is restated with 0101's 26 values plus six plan kinds; two new
-- tables; no existing row is rewritten.

ALTER TABLE governed_asset DROP CONSTRAINT governed_asset_kind_check;
ALTER TABLE governed_asset ADD CONSTRAINT governed_asset_kind_check CHECK (
    kind IN ('requirement', 'principle', 'adr', 'charter', 'closure', 'postmortem',
             'sop_source', 'mandate', 'programme_brief', 'blueprint', 'business_case',
             'refined_vision', 'benefits_strategy', 'benefits_realization_plan',
             'projects_dossier', 'minutes', 'lesson_source', 'tool_draft',
             'information_strategy', 'risk_strategy', 'issue_strategy',
             'monitoring_strategy', 'communications_strategy', 'quality_strategy',
             'resource_strategy', 'status_report',
             'information_plan', 'communications_plan', 'quality_plan', 'resource_plan',
             'programme_plan', 'preparation_plan')
);

-- ── governed_asset_benefit_binding — a plan schedules one or more benefit profiles ────────
-- The binding is the schedule's subject list: approving a `benefits_realization_plan` with no
-- bound profile is refused by the action (the CHECK here cannot see the asset's kind). Rows are
-- hard-deleted on unbind; a plan's history is the asset's own lifecycle, not this edge.
CREATE TABLE governed_asset_benefit_binding (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    governed_asset_id   uuid NOT NULL,
    benefit_profile_id  uuid NOT NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT governed_asset_benefit_binding_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT governed_asset_benefit_binding_asset_fk FOREIGN KEY (governed_asset_id)
        REFERENCES governed_asset (id) ON DELETE CASCADE,
    CONSTRAINT governed_asset_benefit_binding_profile_fk FOREIGN KEY (benefit_profile_id)
        REFERENCES benefit_profile (id) ON DELETE CASCADE,
    CONSTRAINT governed_asset_benefit_binding_key UNIQUE
        (tenant_id, governed_asset_id, benefit_profile_id)
);

-- The reverse read: which plans schedule this profile.
CREATE INDEX governed_asset_benefit_binding_profile_idx
    ON governed_asset_benefit_binding (tenant_id, benefit_profile_id);

ALTER TABLE governed_asset_benefit_binding ENABLE ROW LEVEL SECURITY;
ALTER TABLE governed_asset_benefit_binding FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON governed_asset_benefit_binding FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── benefit_dependency — one benefit depends on another ───────────────────────────────────
-- Direction: `benefit_id` depends on `depends_on_id`; the reverse is never implied. A cycle is
-- refused in the creating transaction (the store's advisory-locked recursive reach), which is
-- why there is no deferred constraint here. Both profiles must belong to `programme_id`; the
-- action and the store enforce it because a CHECK cannot span rows.
CREATE TABLE benefit_dependency (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id   uuid NOT NULL,
    benefit_id     uuid NOT NULL,
    depends_on_id  uuid NOT NULL,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT benefit_dependency_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT benefit_dependency_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id),
    CONSTRAINT benefit_dependency_benefit_fk FOREIGN KEY (benefit_id)
        REFERENCES benefit_profile (id) ON DELETE CASCADE,
    CONSTRAINT benefit_dependency_depends_on_fk FOREIGN KEY (depends_on_id)
        REFERENCES benefit_profile (id) ON DELETE CASCADE,
    CONSTRAINT benefit_dependency_not_self CHECK (benefit_id <> depends_on_id),
    CONSTRAINT benefit_dependency_key UNIQUE
        (tenant_id, programme_id, benefit_id, depends_on_id)
);

CREATE INDEX benefit_dependency_programme_idx
    ON benefit_dependency (tenant_id, programme_id);

ALTER TABLE benefit_dependency ENABLE ROW LEVEL SECURITY;
ALTER TABLE benefit_dependency FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON benefit_dependency FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The RLS policies and the table-level grants already cover both tables: the schema-wide grant
-- runs before the immutable/anchor revokes (see the runtime-grants test).
