-- 0145_drop_tenant_inference_view.sql — conveyor#1725 P6 (M5T): the contract half of the
-- service endpoint registry.
--
-- 0144 created `tenant_service_endpoint`, copied the inference row and kept the old name readable
-- through a compatibility view while the prior release drained. This step removes that scaffold:
-- the view and the retired single-purpose table go, leaving the registry as the only place a
-- tenant destination lives (one store, no dual-write).
--
-- ⚠️ Non-additive by design (migrations/README.md): a release embedding this migration cannot
-- roll back application-only. 0144 is the expand step that makes the rollout safe; this is the
-- contract once the fleet reads the new table.

DROP VIEW tenant_inference_endpoint;
DROP TABLE tenant_inference_endpoint_retired;
