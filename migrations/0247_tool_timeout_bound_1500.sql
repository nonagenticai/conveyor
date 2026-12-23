-- 0247_tool_timeout_bound_1500.sql — a published tool version may wait 1,500 s (conveyor#3501).
--
-- `media.generate_image` declares a 1,500 s action budget because the shared image host's
-- bounded worst case is the 120 s GPU admission-lock wait + the 300 s idle-park wake under the
-- lock + the 900 s engine render ceiling. 0169 widened the tool bound to 1,200 s, while the
-- broker (`tools.call` / `tools.resume`) and the published row still enforced 1,200 s, so a
-- default-step render through the toolkit path could be abandoned before the action's own
-- budget. 0247 widens the CHECK to match the action budget and the broker.
--
-- Widening a CHECK is expand-compatible: every existing row satisfies the new bound, and the
-- prior release still refuses above 1,200 at the publish clamp it ships.
ALTER TABLE tool DROP CONSTRAINT tool_timeout_secs_check;
ALTER TABLE tool ADD CONSTRAINT tool_timeout_secs_check
    CHECK (timeout_secs BETWEEN 1 AND 1500);
