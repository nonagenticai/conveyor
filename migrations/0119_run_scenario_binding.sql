-- 0118_run_scenario_binding.sql — the run and its attempts carry the §5.8 scenario keys
-- (SPEC_V2 §5.8, decision D69, owner direction 2026-11-30; conveyor#1099).
--
-- A work package's run records the scenario plan it executes — a creation snapshot — and pins
-- the spec version it started from. Every `run_step` row, which is one attempt, records the
-- keys it verifies. The stored plan is what the step guard checks against: a step key outside
-- its run's plan is a caller error, not a typo to store.
--
-- The keys are the parsed spec's scenario-name slugs (the `@verify` ids); the scenarios
-- themselves stay on `work_package_spec`, and the parsed form is derived. A blank key is not a
-- scenario, and a repeated key would make the plan's count lie, so both are refused here as the
-- second door (the domain validator and the typed 422 refuse first).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE FUNCTION scenario_keys_are_unique(keys text[]) RETURNS boolean
    LANGUAGE sql IMMUTABLE PARALLEL SAFE
AS $$ SELECT cardinality($1) = cardinality(ARRAY(SELECT DISTINCT unnest($1))) $$;

ALTER TABLE run
    ADD COLUMN scenario_keys text[] NOT NULL DEFAULT '{}',
    -- bigint, not int: `work_package_spec.version` is bigint, and a silently truncated pin
    -- would name a version that never existed.
    ADD COLUMN work_package_spec_version bigint,
    ADD CONSTRAINT run_scenario_keys_no_blank
        CHECK (array_position(scenario_keys, '') IS NULL),
    ADD CONSTRAINT run_scenario_keys_unique
        CHECK (scenario_keys_are_unique(scenario_keys)),
    ADD CONSTRAINT run_work_package_spec_version_positive
        CHECK (work_package_spec_version IS NULL OR work_package_spec_version > 0);

ALTER TABLE run_step
    ADD COLUMN scenario_keys text[] NOT NULL DEFAULT '{}',
    ADD CONSTRAINT run_step_scenario_keys_no_blank
        CHECK (array_position(scenario_keys, '') IS NULL),
    ADD CONSTRAINT run_step_scenario_keys_unique
        CHECK (scenario_keys_are_unique(scenario_keys));
