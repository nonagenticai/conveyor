-- 0272_tool_row_timeout_backfill_general.sql — generalise the published tool timeout
-- backfill beyond media.generate_image (conveyor#3563).
--
-- `toolkits.publish` is content-idempotent (an unchanged manifest returns `unchanged` and
-- writes no new version), so a published row keeps the timeout it was published with even
-- after its action's budget or timeout class moves. 0270/0271 fixed media.generate_image
-- only; this migration raises every stale published row covered by the 2026-12-24 budget
-- alignment:
--   * timeout_class = 'slow' rows: slow now resolves to 1,500 s (was 1,200 s);
--   * timeout_class IS NULL rows dispatching an action whose current budget moved
--     (media.generate_svg 1200, produce.speech 1200, media.transcribe 600,
--      media.generate_image 1500, analyse.ocr 1200, analyse.vision 600,
--      studio.media_generate / studio.clip_regenerate / studio.clip_renarrate /
--      storyboards.panel_image / media.generate_video 1500).
-- Rows already at or above their target, draft/retired rows, and rows with a declared
-- timeout_class other than slow keep their stored timeout.
--
-- FORCE ROW LEVEL SECURITY is lifted for the migration transaction and restored before
-- commit (the 0102 / 0149 / 0166 / 0267 / 0271 pattern): a migration session runs with no
-- tenant GUC, so NO FORCE sees every tenant's rows. Data-only update within the 0269 CHECK
-- (1..=1500); expand-compatible (forward only).
ALTER TABLE tool NO FORCE ROW LEVEL SECURITY;

UPDATE tool
   SET timeout_secs = 1500,
       updated_at = now()
 WHERE status = 'published'
   AND timeout_class = 'slow'
   AND timeout_secs < 1500;

UPDATE tool
   SET timeout_secs = t.target_secs,
       updated_at = now()
  FROM (VALUES
        ('media.generate_image', 1500),
        ('media.generate_svg', 1200),
        ('produce.speech', 1200),
        ('media.transcribe', 600),
        ('analyse.ocr', 1200),
        ('analyse.vision', 600),
        ('studio.media_generate', 1500),
        ('studio.clip_regenerate', 1500),
        ('studio.clip_renarrate', 1500),
        ('storyboards.panel_image', 1500),
        ('media.generate_video', 1500)
       ) AS t(handler_action, target_secs)
 WHERE tool.status = 'published'
   AND tool.timeout_class IS NULL
   AND tool.handler_action = t.handler_action
   AND tool.timeout_secs < t.target_secs;

ALTER TABLE tool FORCE ROW LEVEL SECURITY;
