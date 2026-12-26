-- 0287_research_bitemporal.sql — R20-N of the research capability (session-8 source-delta
-- register S14; PLAN.md § R20-N; tracking issue #3423): bitemporal assertions.
--
-- A claim, an observation and an ordinary guideline entry each carry two half-open intervals
-- beside their frozen settlement stamps (`created_at`, `accepted_at`, ...):
--
--   * valid time — `[valid_from, valid_to)`: the period the assertion is about;
--   * knowledge time — `[known_from, known_to)`: the period the record is the current
--     knowledge (a retroactive correction is a superseding row whose `valid_from` lies in the
--     past, known from the instant it was recorded).
--
-- `valid_to` and `known_to` are open-ended (`NULL`) until ended; a closed interval must end
-- strictly after it starts (half-open). The settlement stamps are untouched.
--
-- Expand only: four defaulted/nullable columns and their interval CHECKs on each of the three
-- append-only assertion tables.
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_claim
    ADD COLUMN valid_from timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN valid_to   timestamptz,
    ADD COLUMN known_from timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN known_to   timestamptz,
    ADD CONSTRAINT research_claim_valid_interval_chk
        CHECK (valid_to IS NULL OR valid_to > valid_from),
    ADD CONSTRAINT research_claim_known_interval_chk
        CHECK (known_to IS NULL OR known_to > known_from);

ALTER TABLE research_observation
    ADD COLUMN valid_from timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN valid_to   timestamptz,
    ADD COLUMN known_from timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN known_to   timestamptz,
    ADD CONSTRAINT research_observation_valid_interval_chk
        CHECK (valid_to IS NULL OR valid_to > valid_from),
    ADD CONSTRAINT research_observation_known_interval_chk
        CHECK (known_to IS NULL OR known_to > known_from);

ALTER TABLE research_guideline
    ADD COLUMN valid_from timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN valid_to   timestamptz,
    ADD COLUMN known_from timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN known_to   timestamptz,
    ADD CONSTRAINT research_guideline_valid_interval_chk
        CHECK (valid_to IS NULL OR valid_to > valid_from),
    ADD CONSTRAINT research_guideline_known_interval_chk
        CHECK (known_to IS NULL OR known_to > known_from);

CREATE INDEX research_claim_bitemporal_idx
    ON research_claim (tenant_id, valid_from, valid_to, known_from, known_to);
CREATE INDEX research_observation_bitemporal_idx
    ON research_observation (tenant_id, valid_from, valid_to, known_from, known_to);
CREATE INDEX research_guideline_bitemporal_idx
    ON research_guideline (tenant_id, valid_from, valid_to, known_from, known_to);
