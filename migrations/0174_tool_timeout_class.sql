-- 0174_tool_timeout_class.sql — a published tool may declare a timeout class (conveyor#2359 P5).
--
-- The class is a publish-time declaration, not a second timeout: `toolkits.publish` resolves it
-- into the existing `tool.timeout_secs` column (fast = 30 s, standard = 300 s, slow = 1,200 s).
-- The broker and the pending/resume paths keep reading `timeout_secs` unchanged, so this adds a
-- declarative label and nothing that a caller must learn.
--
-- Additive and expand-compatible: the column is nullable, so every existing row stays valid, and a
-- binding that pins an older toolkit version keeps the `timeout_secs` it was published with. The
-- CHECK refuses a class the resolver cannot name, the database-side twin of `manifest::validate`.
ALTER TABLE tool ADD COLUMN timeout_class text
    CONSTRAINT tool_timeout_class_check
    CHECK (timeout_class IN ('fast', 'standard', 'slow'));

COMMENT ON COLUMN tool.timeout_class IS
    'The declared timeout class resolved into timeout_secs at publish (conveyor#2359 P5); '
    'NULL when the tool was published without one and timeout_secs came from the action budget.';
