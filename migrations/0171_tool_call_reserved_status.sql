-- TOOL.16 (#2219): a call's ledger row is now written BEFORE dispatch, as `reserved`, so a
-- simultaneous burst cannot admit more than the binding's per-minute limit (the committed row is
-- what the next session's count sees). Extend the status domain with that in-flight value.
--
-- Expand-only and backward-compatible: the new predicate is strictly wider, so every row and every
-- status the prior release writes still satisfies it. Metadata-only — no table rewrite. NOT VALID
-- skips a validation scan of the append-only ledger; new and updated rows are still enforced.
ALTER TABLE tool_call DROP CONSTRAINT tool_call_status_check;
ALTER TABLE tool_call
    ADD CONSTRAINT tool_call_status_check
    CHECK (status IN ('reserved', 'ok', 'precondition_failed', 'check_failed', 'pending',
                      'backend_error'))
    NOT VALID;
