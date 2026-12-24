-- 0025: Laya policy admin audit columns.
--
-- Admin writes through /api/admin/* store the acting principal on the history row alongside the
-- policy_updater worker's versions. Existing history rows were all written by the updater, so
-- the default backfills them as `policy_updater`. Forward-only and Rust-only (post the translated
-- alembic head), like 0017–0024.
SET LOCAL lock_timeout = '5s';

ALTER TABLE inference_laya_policy_history
    ADD COLUMN actor_kind text NOT NULL DEFAULT 'policy_updater',
    ADD COLUMN actor_ref_hash text;

ALTER TABLE inference_laya_policy_history
    ADD CONSTRAINT ck_inference_laya_policy_history_actor_kind
        CHECK (actor_kind IN ('policy_updater', 'super_admin', 'tenant_admin')),
    ADD CONSTRAINT ck_inference_laya_policy_history_actor_ref
        CHECK ((actor_kind = 'policy_updater' AND actor_ref_hash IS NULL)
            OR (actor_kind <> 'policy_updater' AND actor_ref_hash IS NOT NULL));
