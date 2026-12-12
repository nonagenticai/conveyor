-- 0175_tool_scope_echo.sql — a declared scope echo on a tool (conveyor#2359 P7).
--
-- A tool that reads a scoped set may require its destination to echo the scope it was sent. The
-- declaration is `{sent_field, echo_pointer, required}` and lives on the published tool version,
-- so the broker judges a pinned version's own declaration, never a caller's. It is opt-in: a tool
-- that declares none is unchecked, and every existing row stays valid.
--
-- The broker verifies the echo BEFORE redaction (a redacted field could erase the echo) and
-- refuses a mismatch with 422 `scope_not_confirmed`; the ordinary mapping ledgers it `check_failed`.
-- The CHECK only holds the column to an object when present; the manifest is the authoring path.
ALTER TABLE tool ADD COLUMN scope_echo jsonb
    CONSTRAINT tool_scope_echo_check
    CHECK (scope_echo IS NULL OR jsonb_typeof(scope_echo) = 'object');

COMMENT ON COLUMN tool.scope_echo IS
    'The declared scope echo {sent_field, echo_pointer, required} the broker confirms before '
    'redaction (conveyor#2359 P7); NULL when the tool declares none and is unchecked.';
