-- 0181_tool_retirement.sql — recorded toolkit probes and the signed drop register (conveyor#2634,
-- merqi M7: the w2v caller matrix, the signed drop-register entry and the live absence probe).
--
-- Two evidence tables the M7 retirement scenarios need and the tool platform did not carry:
--
-- * `toolkit_probe` records each probe result `tools.probe` measured for one toolkit version
--   (`live | unreachable | unconfigured`), with the destination's HTTP status, latency and
--   detail. The signed drop entry names the passing probe result it rests on, so the probe is a
--   durable row rather than an answer that vanished with the response.
-- * `tool_drop_entry` is the separate signed drop-register row the M1 drop register requires: it
--   names the owner decision (`decision_ref`), the passing probe result, and — once the live
--   absence probe proves the destination no longer serves — the `not_found` absence result and
--   the closing timestamp. A signed entry is one row per toolkit version; the database refuses a
--   second signature for the same version and refuses a closed row without its absence evidence.
--
-- Every row is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on
-- `app_current_tenant()` (the 0128/0054 pattern). The store's reads and writes also carry an
-- explicit `tenant_id` — RLS is the backstop, not the only filter.
-- Ordinary mutable evidence rows: the runtime role needs UPDATE, which the schema-wide GRANT in
-- `scripts/grants-runtime.sql` already covers; do NOT add a per-table GRANT there.

CREATE TABLE toolkit_probe (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    toolkit_id      uuid NOT NULL,
    toolkit_key     text NOT NULL,
    toolkit_version bigint NOT NULL CHECK (toolkit_version >= 1),
    probe           text NOT NULL CHECK (probe IN ('live', 'unreachable', 'unconfigured')),
    http_status     int,
    latency_ms      bigint CHECK (latency_ms IS NULL OR latency_ms >= 0),
    detail          text,
    probed_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT toolkit_probe_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT toolkit_probe_toolkit_fk FOREIGN KEY (toolkit_id)
        REFERENCES toolkit (id) ON DELETE CASCADE,
    CONSTRAINT toolkit_probe_key_not_blank CHECK (btrim(toolkit_key) <> '')
);

-- The newest recorded probe for one toolkit version is the read the drop signature performs.
CREATE INDEX toolkit_probe_latest_idx
    ON toolkit_probe (tenant_id, toolkit_key, toolkit_version, probed_at DESC, id DESC);

ALTER TABLE toolkit_probe ENABLE ROW LEVEL SECURITY;
ALTER TABLE toolkit_probe FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON toolkit_probe FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE tool_drop_entry (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    toolkit_id          uuid NOT NULL,
    toolkit_key         text NOT NULL,
    toolkit_version     bigint NOT NULL CHECK (toolkit_version >= 1),
    -- The published owner decision that authorised this drop (a `document` row in the tenant).
    decision_ref        uuid NOT NULL,
    -- The result of the latest recorded probe at signing time; only `live` may be signed.
    probe_result        text NOT NULL CHECK (probe_result IN ('live', 'unreachable', 'unconfigured')),
    probe_http_status   int,
    signed_at           timestamptz NOT NULL DEFAULT now(),
    status              text NOT NULL DEFAULT 'signed' CHECK (status IN ('signed', 'closed')),
    -- The live absence probe's outcome: `not_found` is the only closing result.
    absence_result      text CHECK (absence_result IS NULL OR absence_result IN ('not_found')),
    absence_http_status int,
    absence_probed_at   timestamptz,
    closed_at           timestamptz,
    version             bigint NOT NULL DEFAULT 1 CHECK (version >= 1),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tool_drop_entry_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT tool_drop_entry_toolkit_fk FOREIGN KEY (toolkit_id)
        REFERENCES toolkit (id) ON DELETE CASCADE,
    CONSTRAINT tool_drop_entry_key_not_blank CHECK (btrim(toolkit_key) <> ''),
    -- One signed drop-register row per toolkit version.
    CONSTRAINT tool_drop_entry_version_key UNIQUE (tenant_id, toolkit_key, toolkit_version),
    -- A closed row carries its absence result and closing time.
    CONSTRAINT tool_drop_entry_closed_complete CHECK (
        status <> 'closed' OR (absence_result IS NOT NULL AND closed_at IS NOT NULL)
    )
);

CREATE INDEX tool_drop_entry_key_idx
    ON tool_drop_entry (tenant_id, toolkit_key, signed_at DESC, id DESC);

ALTER TABLE tool_drop_entry ENABLE ROW LEVEL SECURITY;
ALTER TABLE tool_drop_entry FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tool_drop_entry FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
