-- 0239_strategy_architecture_join.sql — conveyor#3159 (C-U4, absorbs DU1): strategy/architecture
-- join anchors with tenant-composite FKs.
--
-- Expand-only, no new tables, no RLS change: `model`, `strategy_set` and `campaign` gain
-- nullable scope anchors, the anchors are bound by tenant-composite FKs
-- (`(tenant_id, x)` -> `(tenant_id, id)`), and at-most-one CHECKs and partial indexes back the
-- reads. Every new column is nullable with no default and no backfill: existing rows survive
-- unanchored and the prior release's reads/writes keep working.
--
-- Tenant-composite keys so every new FK carries `tenant_id` (FK checks bypass RLS).
-- `strategy_set` already carries `strategy_set_tenant_id_key UNIQUE (tenant_id, id)`
-- (0200_strategy_capability.sql); the three other unique keys are added here.
-- The three tables already carry ENABLE + FORCE ROW LEVEL SECURITY with `tenant_isolation`
-- (0009_s08_models.sql, 0200_strategy_capability.sql, 0208_campaign_lead_sales.sql), so no
-- policy statement is added. Forward only: never edit after this slice closes
-- (migrations/README.md).

-- ── Tenant-composite unique keys ─────────────────────────────────────────────────────────
-- `strategy_set_tenant_id_key` already exists (0200). These three are free at 0238.
ALTER TABLE programme ADD CONSTRAINT programme_tenant_id_key UNIQUE (tenant_id, id);
ALTER TABLE project   ADD CONSTRAINT project_tenant_id_key   UNIQUE (tenant_id, id);
ALTER TABLE portfolio ADD CONSTRAINT portfolio_tenant_id_key UNIQUE (tenant_id, id);

-- ── model: programme / portfolio anchors and composite project FK ────────────────────────
-- `model_project_fk` was a single-column FK (0009). It is replaced by the tenant-composite
-- FK; the ADD itself asserts no existing cross-tenant `model.project_id` row exists.
ALTER TABLE model ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid;
ALTER TABLE model DROP CONSTRAINT model_project_fk;
ALTER TABLE model ADD CONSTRAINT model_project_fk
  FOREIGN KEY (tenant_id, project_id) REFERENCES project (tenant_id, id);
ALTER TABLE model ADD CONSTRAINT model_programme_fk
  FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id);
ALTER TABLE model ADD CONSTRAINT model_portfolio_fk
  FOREIGN KEY (tenant_id, portfolio_id) REFERENCES portfolio (tenant_id, id);
ALTER TABLE model ADD CONSTRAINT model_scope_anchor_check
  CHECK (num_nonnulls(project_id, programme_id, portfolio_id) <= 1);
CREATE INDEX model_programme_idx ON model (tenant_id, programme_id)
  WHERE programme_id IS NOT NULL;
CREATE INDEX model_portfolio_idx ON model (tenant_id, portfolio_id)
  WHERE portfolio_id IS NOT NULL;

-- ── strategy_set: programme / portfolio anchors (at most one) ────────────────────────────
ALTER TABLE strategy_set ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid;
ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_programme_fk
  FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id);
ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_portfolio_fk
  FOREIGN KEY (tenant_id, portfolio_id) REFERENCES portfolio (tenant_id, id);
ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_scope_anchor_check
  CHECK (num_nonnulls(programme_id, portfolio_id) <= 1);
CREATE INDEX strategy_set_programme_idx ON strategy_set (tenant_id, programme_id)
  WHERE programme_id IS NOT NULL;
CREATE INDEX strategy_set_portfolio_idx ON strategy_set (tenant_id, portfolio_id)
  WHERE portfolio_id IS NOT NULL;

-- ── campaign: strategy set, programme and project anchors ────────────────────────────────
ALTER TABLE campaign ADD COLUMN programme_id uuid, ADD COLUMN project_id uuid,
  ADD COLUMN strategy_set_id uuid;
ALTER TABLE campaign ADD CONSTRAINT campaign_programme_fk
  FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id);
ALTER TABLE campaign ADD CONSTRAINT campaign_project_fk
  FOREIGN KEY (tenant_id, project_id) REFERENCES project (tenant_id, id);
ALTER TABLE campaign ADD CONSTRAINT campaign_strategy_set_fk
  FOREIGN KEY (tenant_id, strategy_set_id) REFERENCES strategy_set (tenant_id, id);
CREATE INDEX campaign_programme_idx ON campaign (tenant_id, programme_id)
  WHERE programme_id IS NOT NULL;
CREATE INDEX campaign_project_idx ON campaign (tenant_id, project_id)
  WHERE project_id IS NOT NULL;
CREATE INDEX campaign_strategy_set_idx ON campaign (tenant_id, strategy_set_id)
  WHERE strategy_set_id IS NOT NULL;
