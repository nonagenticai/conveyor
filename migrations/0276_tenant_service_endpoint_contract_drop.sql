-- 0276_tenant_service_endpoint_contract_drop.sql — conveyor#3334 P2: post-rollout contract drop. (renumbered from 0267 at the 2026-12-23 merge over lane/architecture-buildout 0267-0275)
--
-- 0232_tenant_service_endpoint_v2.sql copied the legacy `inference` / `llm` rows to the
-- canonical `llm_medium` key and `laya` to `decision_model`, together with their sealed
-- credentials (`inference.token` / `llm.token` -> `llm_medium.token`, `laya.token` ->
-- `decision_model.token`). It kept the legacy alias rows and legacy secret rows for rollback
-- safety during the rolling deploy. With the switched code live on every pod, this migration
-- removes them:
--
--   * `tenant_service_endpoint` rows whose `service` is a legacy alias (`inference`, `llm`,
--     `laya`);
--   * `secret` rows named `inference.token`, `llm.token` or `laya.token`.
--
-- The canonical `llm_medium` / `decision_model` rows and their `llm_medium.token` /
-- `decision_model.token` secrets are preserved. The `slot_sync_enqueue_endpoint` trigger only
-- enqueues for the canonical slot-synced services, so deleting the legacy aliases enqueues
-- nothing.
--
-- Both tables are FORCE RLS and a migration session carries no tenant GUC: NO FORCE is lifted
-- for the one transaction and restored before it ends (0232's precedent).
--
-- Deploy only after the #3233 switched code is live on every pod (conveyor#3334 deployment
-- prerequisite).

ALTER TABLE tenant_service_endpoint NO FORCE ROW LEVEL SECURITY;
ALTER TABLE secret NO FORCE ROW LEVEL SECURITY;

DELETE FROM secret
 WHERE name IN ('inference.token', 'llm.token', 'laya.token');

DELETE FROM tenant_service_endpoint
 WHERE service IN ('inference', 'llm', 'laya');

ALTER TABLE tenant_service_endpoint FORCE ROW LEVEL SECURITY;
ALTER TABLE secret FORCE ROW LEVEL SECURITY;
