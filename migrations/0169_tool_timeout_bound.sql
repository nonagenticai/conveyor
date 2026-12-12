-- 0169_tool_timeout_bound.sql — a published tool version may wait 1,200 s (conveyor#2312).
--
-- `media.generate_image` declares a 1,200 s budget because the shared image host serves one job
-- at a time: a measured 50-step 512² render took 647 s, the host's own ceiling is 900 s, and a
-- queued render can outlast both. 0055's inline CHECK capped every tool version at 300 s, so the
-- published row refused a default-step call before the action's own budget could ever apply.
--
-- The bound moves to 1,200 s — the same ceiling the broker (`tools.call` / `tools.resume`) and
-- the capability agent (0114) already carry. Widening a CHECK is expand-compatible: every
-- existing row satisfies the new bound, and the prior release still refuses above 300 at the
-- publish clamp it ships.
ALTER TABLE tool DROP CONSTRAINT tool_timeout_secs_check;
ALTER TABLE tool ADD CONSTRAINT tool_timeout_secs_check
    CHECK (timeout_secs BETWEEN 1 AND 1200);
