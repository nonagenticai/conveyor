-- 0216_inference_call_call_role.sql — prompt-management plan Unit 3: the ledger names the role a
-- model call played, and the prompt-audit cadence exclusion keys on that role instead of the
-- audit prompt's ref literal.
--
-- Expand only (migrations/README.md): one nullable column, two CHECKs every existing row
-- satisfies (`call_role` is NULL on every old row; `prompt_sha256` is already 64 lower-hex or
-- NULL), and an index replaced in place with the same name.
--
-- The prior release writes `prompt_ref = 'prompt_audit'` for the audit's own call (missing the
-- `@1` pin), so the `prompt_ref` predicate the index used to carry never matched it and an audit
-- could re-trigger the cadence it was servicing. `call_role = 'audit'` is the explicit fact the
-- new writer sets and the count excludes.

ALTER TABLE inference_call
    ADD COLUMN call_role text;

ALTER TABLE inference_call
    ADD CONSTRAINT inference_call_call_role
        CHECK (call_role IS NULL OR call_role IN ('subject','judge','audit','attempt')),
    -- Matches `run_context_call.prompt_sha256` (0205): a hash is 64 lower-hex characters.
    ADD CONSTRAINT inference_call_prompt_sha256_hex
        CHECK (prompt_sha256 IS NULL OR prompt_sha256 ~ '^[0-9a-f]{64}$');

DROP INDEX inference_call_audit_count_idx;
CREATE INDEX inference_call_audit_count_idx ON inference_call (tenant_id, created_at)
    WHERE call_role IS DISTINCT FROM 'audit';
