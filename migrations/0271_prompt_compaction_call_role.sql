-- Expand-only: prompt preparation's agent compaction call is an inference call with
-- prompt_ref = 'prompt_compact@1'; the ledger's call_role vocabulary gains `compaction` so the
-- call is attributable without pretending to be a subject, judge, audit or attempt.
ALTER TABLE inference_call DROP CONSTRAINT inference_call_call_role;
ALTER TABLE inference_call
    ADD CONSTRAINT inference_call_call_role
        CHECK (call_role IS NULL OR call_role IN ('subject','judge','audit','attempt','compaction'));
