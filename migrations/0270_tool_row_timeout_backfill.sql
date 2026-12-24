-- 0270_tool_row_timeout_backfill.sql — backfill existing media.generate_image rows to 1,500 s
-- (conveyor#3532, follow-up to #3501/#3503).
--
-- 0269 widened the `tool.timeout_secs` CHECK to 1,500 s and the action/broker/publish cap moved to
-- 1,500 s, but a toolkit row keeps the timeout it was published with. `toolkits.publish` is
-- content-idempotent (an unchanged manifest returns `unchanged` and writes no new version), and
-- `seed/toolkits/image_gen.json` is unchanged, so the existing published `image_gen.generate`
-- rows stayed at 300 s. Backfill those rows to the action's 1,500 s budget.
--
-- Scope: published rows dispatching `media.generate_image` whose stored timeout is below 1,500 s.
-- Rows already >= 1,500 s, draft/retired rows and other actions keep their stored timeout.
-- Explicit `timeout_class` declarations for other actions are untouched; rows for this action
-- target its 1,500 s budget. Data-only update within the 0269 CHECK: expand-compatible.
UPDATE tool
   SET timeout_secs = 1500,
       updated_at = now()
 WHERE status = 'published'
   AND handler_action = 'media.generate_image'
   AND timeout_secs < 1500;
