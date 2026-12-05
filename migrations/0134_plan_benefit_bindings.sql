-- 0134_plan_benefit_bindings.sql — the six guide-named plan kinds, the plan↔profile binding,
-- and benefit-on-benefit dependencies (T10; SPEC_V2 §8.3, D62).
--
-- The MSP guide names a plan beside each strategy, but only `benefits_realization_plan` existed
-- as a `*_plan` kind, so the plan half of each governance pair could not be a governed asset.
-- This migration adds the six plan kinds, records which benefit profiles a plan schedules, and
-- records that one benefit depends on another (the benefits map's dependency half).
--
-- `benefit_link`'s five-level CHECK is deliberately NOT weakened: a map edge still runs
-- output → capability → outcome → benefit → objective. A dependency edge is a different
-- relation and lives in its own table.
--
-- Forward only (CONTRACT §2). 0101 is the last migration to restate the kind CHECK; this one
-- carries its 26 kinds forward unchanged and appends the six plan kinds.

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

-- ── governed_asset_benefit_profile — the profiles a plan schedules ──────────────────────
-- A plan that schedules no benefit is a wish with a title. The approval gate reads this table;
-- the binding is an explicit pair, never inferred from prose.
CREATE TABLE governed_asset_benefit_profile (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    asset_id            uuid NOT NULL,
    benefit_profile_id  uuid NOT NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT governed_asset_benefit_profile_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT governed_asset_benefit_profile_asset_fk
        FOREIGN KEY (asset_id) REFERENCES governed_asset (id) ON DELETE CASCADE,
    CONSTRAINT governed_asset_benefit_profile_profile_fk
        FOREIGN KEY (benefit_profile_id) REFERENCES benefit_profile (id) ON DELETE CASCADE,
    CONSTRAINT governed_asset_benefit_profile_key
        UNIQUE (tenant_id, asset_id, benefit_profile_id)
);
CREATE INDEX governed_asset_benefit_profile_asset_idx
    ON governed_asset_benefit_profile (tenant_id, asset_id);

ALTER TABLE governed_asset_benefit_profile ENABLE ROW LEVEL SECURITY;
ALTER TABLE governed_asset_benefit_profile FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON governed_asset_benefit_profile FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── benefit_dependency — one benefit depends on another ─────────────────────────────────
-- The dependency half of the benefits map. A cycle is refused by the action in the same
-- transaction that inserts the edge; the self-edge is refused by the CHECK as well.
CREATE TABLE benefit_dependency (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id        uuid NOT NULL,
    from_benefit_id     uuid NOT NULL,
    to_benefit_id       uuid NOT NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT benefit_dependency_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT benefit_dependency_programme_fk
        FOREIGN KEY (programme_id) REFERENCES programme (id),
    CONSTRAINT benefit_dependency_from_fk
        FOREIGN KEY (from_benefit_id) REFERENCES benefit_profile (id) ON DELETE CASCADE,
    CONSTRAINT benefit_dependency_to_fk
        FOREIGN KEY (to_benefit_id) REFERENCES benefit_profile (id) ON DELETE CASCADE,
    CONSTRAINT benefit_dependency_not_self CHECK (from_benefit_id <> to_benefit_id),
    CONSTRAINT benefit_dependency_key
        UNIQUE (tenant_id, from_benefit_id, to_benefit_id)
);
CREATE INDEX benefit_dependency_programme_idx
    ON benefit_dependency (tenant_id, programme_id);

ALTER TABLE benefit_dependency ENABLE ROW LEVEL SECURITY;
ALTER TABLE benefit_dependency FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON benefit_dependency FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
