-- inference_call: the deterministic route hint recorded on every call (shadow only).
--
-- Two nullable columns: `route_hint` is the abstract tier the router's rules would have chosen
-- (`tier-small` | `tier-medium` | `tier-high`), `route_hint_reason` the rule that fired
-- (`tools` | `short_prompt` | `long_prompt`). NULL means the hint mode was off. Neither column
-- is read by routing; they exist so a later enforcement decision is made on live rows.
--
-- ⛔ NEVER `migrate --baseline` a pre-0017 copy of the Python schema: baseline stamps every
-- embedded migration without running DDL, so it would record this one applied while the columns
-- are absent. `serve` never migrates; the deploy runs plain `service migrate` once from the new
-- image before the Deployment bump.
SET LOCAL lock_timeout = '5s';

ALTER TABLE inference_call ADD COLUMN route_hint text;
ALTER TABLE inference_call ADD COLUMN route_hint_reason text;

ALTER TABLE inference_call ADD CONSTRAINT ck_inference_call_route_hint
    CHECK (route_hint IN ('tier-small', 'tier-medium', 'tier-high')) NOT VALID;
