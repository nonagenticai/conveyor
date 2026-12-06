-- 0143_inference_refusal_ledger.sql — conveyor#1660: a refused inference call leaves a classified
-- ledger row.
--
-- 0024 records every model call the engine MADE, but the engine only captured calls that
-- completed: a provider refusal (401/403, a malformed request, a 5xx outage) vanished with no row
-- to attribute it to. The refusal arm writes the same `inference_call` row with zero usage,
-- `cache_status = 'unknown'` and `outcome = 'refused'`, plus the two facts this migration adds:
--
--   * `status_code` — the UPSTREAM provider's HTTP status, never our own response's. NULL when
--     no status was seen (a transport failure or timeout).
--   * `cause` — the failure class the domain derives from that status
--     (`classify_upstream_status`, crates/domain/src/inference.rs):
--       entitlement   401/402/403/407        the credential or plan cannot make this call;
--       request       400/409/413/415/422    the request is malformed for the model, including
--                     and any other status   every status the rule does not name above;
--       configuration 404/405/410            the route/model/deployment does not exist;
--       outage        408/425/429, 5xx,      the provider failed or throttled the call;
--                     and no status
--     NULL on a successful call: only a refusal has a cause.
--
-- The checks are the model: a status is an HTTP status (100-599) or absent, a cause is one of the
-- four classes or absent, and an `ok` row never carries a cause. `cause` stays nullable because
-- this is an expand step and the pre-existing non-`ok` rows (the old writer's `error`/`timeout`)
-- were never classified — the refusal arm itself always writes one.
--
-- Forward only and additive (migrations/README.md): two nullable columns and checks every
-- existing row satisfies. The prior release neither reads nor writes them.

ALTER TABLE inference_call
    ADD COLUMN status_code int,
    ADD COLUMN cause text;

ALTER TABLE inference_call
    ADD CONSTRAINT inference_call_status_code_range
        CHECK (status_code IS NULL OR status_code BETWEEN 100 AND 599),
    ADD CONSTRAINT inference_call_cause_valid
        CHECK (cause IS NULL OR cause IN ('entitlement','request','configuration','outage')),
    -- A successful call's classification would be a lie; only a refusal carries a cause.
    ADD CONSTRAINT inference_call_cause_not_ok
        CHECK (cause IS NULL OR outcome <> 'ok');
