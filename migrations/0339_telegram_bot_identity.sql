-- 0339_telegram_bot_identity.sql — one active Telegram binding per bot identity, globally.
--
-- Forward only: never edit an applied migration (CONTRACT §2).
--
-- The bot id is learned through Telegram `getMe` and stored in `channel_binding.config` as
-- `external_id` (a decimal string). Telegram allows one webhook per bot, so two active bindings
-- (in the same or different tenants) claiming the same bot would silently fight over it. The
-- unique index is intentionally global — it carries no `tenant_id` — and `channel_binding`'s
-- RLS does not restrict index uniqueness, so the database itself refuses the second claimant.
-- Existing rows have no `external_id` key and stay valid (NULL is not indexed); an inactive
-- binding does not block another binding, and a re-bind rewrites the same row so it does not
-- conflict with itself.

CREATE UNIQUE INDEX channel_binding_telegram_bot_uniqueness
    ON channel_binding (channel_kind, (config ->> 'external_id'))
    WHERE channel_kind = 'telegram'
      AND active
      AND (config ->> 'external_id') IS NOT NULL
      AND (config ->> 'external_id') <> '';
