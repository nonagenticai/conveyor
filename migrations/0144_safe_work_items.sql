-- 0144_safe_work_items.sql — SAFe 6.0's work-item taxonomy (issue #1595 P3; SPEC_V2 §8.2 D79,
-- proposed).
--
-- Expand-only. A **business capability** is a portfolio-level ability the organisation needs
-- (distinct from the AI-agent `capability` aggregate, which keeps its name); an **epic** is a
-- portfolio-level hypothesis with a kanban state; a **feature** is tranche-scoped (the tranche is
-- the ART), names its epic and its team, and is a business feature or an enabler. A **card (the
-- story) names the feature it delivers**.
--
-- Nothing is dropped or renamed. `business_capability` is deliberately additive: renaming a live
-- aggregate would be blast radius with no conformance gain. The two table comments make the
-- distinction readable from the schema itself.

-- ── 1. The business capability (distinct from the AI-agent `capability`) ───────────────
CREATE TABLE business_capability (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    portfolio_id uuid NOT NULL,
    parent_id    uuid,
    key          text NOT NULL,
    name         text NOT NULL,
    description  text NOT NULL DEFAULT '',
    status       text NOT NULL DEFAULT 'active'
                 CHECK (status IN ('active', 'retired')),
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT business_capability_portfolio_fk FOREIGN KEY (portfolio_id)
        REFERENCES portfolio (id),
    CONSTRAINT business_capability_parent_fk FOREIGN KEY (parent_id)
        REFERENCES business_capability (id),
    CONSTRAINT business_capability_portfolio_key_key UNIQUE (tenant_id, portfolio_id, key),
    CONSTRAINT business_capability_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT business_capability_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX business_capability_portfolio_idx
    ON business_capability (tenant_id, portfolio_id, status, updated_at DESC, id);
CREATE INDEX business_capability_parent_idx
    ON business_capability (tenant_id, parent_id) WHERE parent_id IS NOT NULL;

-- ── 2. The epic (portfolio-level, with the SAFe portfolio-kanban state) ────────────────
CREATE TABLE epic (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    portfolio_id uuid NOT NULL,
    key          text NOT NULL,
    name         text NOT NULL,
    description  text NOT NULL DEFAULT '',
    state        text NOT NULL DEFAULT 'funnel'
                 CHECK (state IN ('funnel', 'reviewing', 'analyzing', 'portfolio_backlog',
                                  'implementing', 'done')),
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT epic_portfolio_fk FOREIGN KEY (portfolio_id) REFERENCES portfolio (id),
    CONSTRAINT epic_portfolio_key_key UNIQUE (tenant_id, portfolio_id, key),
    CONSTRAINT epic_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT epic_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX epic_portfolio_state_idx ON epic (tenant_id, portfolio_id, state, updated_at DESC, id);

-- ── 3. The feature (tranche-scoped: the tranche is the ART) ────────────────────────────
-- A feature is a business feature when `enabler_kind` is null and an enabler otherwise. The
-- team, when named, is joined to the feature's tranche; the store refuses a non-member before
-- the write and the trigger below keeps a raw writer honest.
CREATE TABLE feature (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    tranche_id   uuid NOT NULL,
    epic_id      uuid,
    team_id      uuid,
    key          text NOT NULL,
    name         text NOT NULL,
    description  text NOT NULL DEFAULT '',
    enabler_kind text CHECK (enabler_kind IN ('exploration', 'architecture', 'infrastructure',
                                              'compliance')),
    status       text NOT NULL DEFAULT 'active'
                 CHECK (status IN ('active', 'retired')),
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT feature_tranche_fk FOREIGN KEY (tranche_id) REFERENCES programme_tranche (id),
    CONSTRAINT feature_epic_fk FOREIGN KEY (epic_id) REFERENCES epic (id),
    CONSTRAINT feature_team_fk FOREIGN KEY (team_id) REFERENCES team (id),
    CONSTRAINT feature_tranche_key_key UNIQUE (tenant_id, tranche_id, key),
    CONSTRAINT feature_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT feature_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX feature_tranche_idx ON feature (tenant_id, tranche_id, status, updated_at DESC, id);
CREATE INDEX feature_epic_idx ON feature (tenant_id, epic_id) WHERE epic_id IS NOT NULL;
CREATE INDEX feature_team_idx ON feature (tenant_id, team_id) WHERE team_id IS NOT NULL;

-- A raw writer cannot name a team that is not in the feature's tranche. The action layer
-- pre-checks and returns a 422 with the field name; this trigger is the database backstop.
CREATE FUNCTION feature_team_in_tranche() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.team_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM tranche_team tt
         WHERE tt.tenant_id = NEW.tenant_id
           AND tt.tranche_id = NEW.tranche_id
           AND tt.team_id = NEW.team_id
    ) THEN
        RAISE EXCEPTION 'feature team % is not a member of tranche %', NEW.team_id, NEW.tranche_id
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER feature_team_membership
    BEFORE INSERT OR UPDATE OF team_id, tranche_id ON feature
    FOR EACH ROW EXECUTE FUNCTION feature_team_in_tranche();

-- ── 4. The story → feature link ─────────────────────────────────────────────────────────
ALTER TABLE card ADD COLUMN feature_id uuid;
ALTER TABLE card ADD CONSTRAINT card_feature_fk FOREIGN KEY (feature_id) REFERENCES feature (id);
CREATE INDEX card_feature_idx ON card (tenant_id, feature_id) WHERE feature_id IS NOT NULL;

COMMENT ON COLUMN card.feature_id IS
    'The SAFe feature this card (story) delivers (SPEC_V2 §8.2). The store requires the feature '
    'to be in the board project''s tranche (the ART); a project with no tranche cannot link one.';

-- ── 5. The capability disambiguation, readable from the schema ─────────────────────────
COMMENT ON TABLE capability IS
    'The AI-agent capability aggregate (SPEC_V2 §4.5): what an agent can be asked to do. The '
    'business capability is business_capability (SPEC_V2 §8.2).';
COMMENT ON TABLE business_capability IS
    'A business capability (SAFe/TOGAF, SPEC_V2 §8.2): an ability the organisation needs. A '
    'feature realises one through a trace_link(kind=realises) edge.';

-- ── 6. RLS for the three new tables ────────────────────────────────────────────────────
ALTER TABLE business_capability ENABLE ROW LEVEL SECURITY;
ALTER TABLE business_capability FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON business_capability FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE epic ENABLE ROW LEVEL SECURITY;
ALTER TABLE epic FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON epic FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE feature ENABLE ROW LEVEL SECURITY;
ALTER TABLE feature FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON feature FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
