-- 0218_eval_prompt_subject.sql — Prompt-management plan Unit 5 (G3, SPEC_V2 D85): a prompt
-- recipe version is an eval subject.
--
-- Expand-only (migrations/README.md): re-list every existing `subject_kind` member (the 0062
-- lesson: a narrow re-add silently drops a member), add `prompt`, and require a prompt subject
-- to name its recipe pin in the existing `eval.prompt_ref` column. No column is added. Old rows
-- and the prior release's writes name one of the five existing kinds, so both CHECKs hold for
-- them unchanged.

ALTER TABLE eval DROP CONSTRAINT eval_subject_kind_check;
ALTER TABLE eval
    ADD CONSTRAINT eval_subject_kind_check
        CHECK (subject_kind IN ('completions', 'copilot', 'process', 'external', 'agent_run',
                                'prompt')),
    ADD CONSTRAINT eval_prompt_subject_pin
        CHECK (
            subject_kind <> 'prompt'
            OR (prompt_ref IS NOT NULL AND prompt_ref ~ '^[a-z][a-z0-9_]*@[1-9][0-9]*$')
        );
