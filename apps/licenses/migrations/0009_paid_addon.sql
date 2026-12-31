-- 0009: the paid-only add-on storage. Table and constraints only; it grants nothing.
--
-- WHY (issue #4651, T11). A licence's paid-model calls draw from a separate paid-only add-on, so
-- exhausting that cap refuses paid models while local models keep working and are neither counted
-- toward nor rate limited by it. The add-on is licence storage beside the plan's shared token
-- budget, never a replacement for it.
--
-- DDL (additive, idempotent): `license_addon` holds one row per (licence, add-on code); `scope` is
-- the introspection scope (`paid`); the billing push marks the row `paid_only`.
--
-- NO DATA: owner ruling 2026-12-31, no tenant has paid model access now. No plan gains the
-- `inference-router:paid-addon` entitlement and no licence gains an add-on row, so every licence
-- introspects with an empty `addons` and pushes no paid-only budget. Granting the add-on is a
-- separate act on one named licence, never a side effect of a migration.
--
-- REPLAY: a no-op. It neither adds nor removes an add-on granted later.

CREATE TABLE IF NOT EXISTS license_addon (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    license_id uuid NOT NULL REFERENCES license(id) ON DELETE CASCADE,
    code text NOT NULL,
    scope text NOT NULL DEFAULT 'paid',
    cap_tokens bigint NOT NULL,
    remaining_tokens bigint NOT NULL,
    active boolean NOT NULL DEFAULT true,
    created_at timestamp with time zone NOT NULL DEFAULT now(),
    updated_at timestamp with time zone NOT NULL DEFAULT now(),
    CONSTRAINT ck_license_addon_cap_tokens_nonneg CHECK (cap_tokens >= 0),
    CONSTRAINT ck_license_addon_remaining_tokens_nonneg CHECK (remaining_tokens >= 0),
    CONSTRAINT uq_license_addon_license_code UNIQUE (license_id, code)
);
