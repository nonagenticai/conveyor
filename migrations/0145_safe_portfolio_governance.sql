-- 0145_safe_portfolio_governance.sql — SAFe 6.0's portfolio governance instruments
-- (issue #1595 P5; SPEC_V2 §8.2 D79, proposed).
--
-- Expand-only. A **strategic theme** is a portfolio-level organising theme; a **value-stream
-- budget** is the funding guardrail for one value stream (one row per stream, whole cents). An
-- **epic** gains its value stream, its planning horizon, its lean business case and its funding
-- state and amount.
--
-- The guardrail rule (a funding update may not push the stream's funded total over the budget)
-- lives in the action/store under a `FOR UPDATE` lock of the budget row; the CHECKs here stop a
-- raw writer from storing a negative amount or an unknown vocabulary value.

-- ── 1. Strategic themes ────────────────────────────────────────────────────────────────
CREATE TABLE strategic_theme (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    portfolio_id uuid NOT NULL,
    key          text NOT NULL,
    name         text NOT NULL,
    description  text NOT NULL DEFAULT '',
    status       text NOT NULL DEFAULT 'active'
                 CHECK (status IN ('active', 'retired')),
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategic_theme_portfolio_fk FOREIGN KEY (portfolio_id) REFERENCES portfolio (id),
    CONSTRAINT strategic_theme_portfolio_key_key UNIQUE (tenant_id, portfolio_id, key),
    CONSTRAINT strategic_theme_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT strategic_theme_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX strategic_theme_portfolio_idx
    ON strategic_theme (tenant_id, portfolio_id, status, updated_at DESC, id);

-- ── 2. Value-stream budgets (the funding guardrail) ────────────────────────────────────
CREATE TABLE value_stream_budget (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    value_stream_id uuid NOT NULL,
    label           text NOT NULL DEFAULT '',
    amount_cents    bigint NOT NULL CHECK (amount_cents >= 0),
    meta            jsonb NOT NULL DEFAULT '{}'::jsonb,
    version         bigint NOT NULL DEFAULT 1,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT value_stream_budget_stream_fk FOREIGN KEY (value_stream_id)
        REFERENCES value_stream (id),
    CONSTRAINT value_stream_budget_stream_key UNIQUE (tenant_id, value_stream_id)
);

-- ── 3. The epic's governance half ──────────────────────────────────────────────────────
ALTER TABLE epic ADD COLUMN value_stream_id uuid;
ALTER TABLE epic ADD CONSTRAINT epic_value_stream_fk FOREIGN KEY (value_stream_id)
    REFERENCES value_stream (id);
ALTER TABLE epic ADD COLUMN horizon text NOT NULL DEFAULT 'now'
    CONSTRAINT epic_horizon_check CHECK (horizon IN ('now', 'next', 'later'));
ALTER TABLE epic ADD COLUMN business_case text NOT NULL DEFAULT '';
ALTER TABLE epic ADD COLUMN funding_state text NOT NULL DEFAULT 'unfunded'
    CONSTRAINT epic_funding_state_check CHECK (funding_state IN ('unfunded', 'funded', 'closed'));
ALTER TABLE epic ADD COLUMN funded_cents bigint
    CONSTRAINT epic_funded_cents_check CHECK (funded_cents >= 0);
CREATE INDEX epic_value_stream_idx ON epic (tenant_id, value_stream_id, funding_state)
    WHERE value_stream_id IS NOT NULL;

COMMENT ON COLUMN epic.value_stream_id IS
    'The value stream the epic is funded from (SPEC_V2 §8.2). The store requires the stream to '
    'be in the epic''s portfolio.';
COMMENT ON COLUMN epic.funded_cents IS
    'Whole cents. A funding update may not push the stream''s funded total over its '
    'value_stream_budget.amount_cents; the store locks the budget row before summing.';

-- ── 4. RLS for the two new tables ──────────────────────────────────────────────────────
ALTER TABLE strategic_theme ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategic_theme FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategic_theme FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE value_stream_budget ENABLE ROW LEVEL SECURITY;
ALTER TABLE value_stream_budget FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON value_stream_budget FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
