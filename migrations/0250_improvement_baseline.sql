-- 0250_improvement_baseline.sql — C1-D1: the standing process-performance baseline row
-- (decision 0041, Option A; conveyor#3342).
--
-- Forward only: never edited after this slice closes (migrations/README.md).
--
-- C1-D1 (docs/plans/maturity/C1-measurement-and-improvement.md §5–§6) names the baseline of a
-- configuration subject across all six subjects (role, job, process, procedure, prompt, tool)
-- with the instrument version, the held-out split digest, the noise band, the pinned
-- configuration refs, the pinned metric_threshold (level, version) and the reasoning/source
-- evidence. The composition proof in the decision pack
-- (docs/evidence/architecture-buildout/c1-baseline-model/README.md §2) found no single existing
-- row carries all of those for all six subjects: benchmark/eval subject_kind covers `process`
-- only, and kata target_surface covers procedure/prompt/knowledge/tool/job_config/code with
-- instrument_version_id pinned to eval_version. The owner chose Option A (2026-12-22): this
-- table is the typed baseline row; the existing instruments remain the measurement sources and
-- no metric is stored (D37).
--
-- Each row is an immutable version of a subject's baseline: `version` is assigned per
-- (tenant, subject_kind, subject_ref) on insert and an old version is never updated or erased.
-- The table carries FORCE ROW LEVEL SECURITY; the schema-wide runtime grant in
-- scripts/grants-runtime.sql covers it and the append-only revoke withholds UPDATE/DELETE.

CREATE TABLE improvement_baseline (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    subject_kind          text NOT NULL
                          CHECK (subject_kind IN ('role', 'job', 'process', 'procedure',
                                                  'prompt', 'tool')),
    subject_ref           text NOT NULL CHECK (btrim(subject_ref) <> ''),
    version               bigint NOT NULL CHECK (version >= 1),
    instrument_kind       text NOT NULL
                          CHECK (instrument_kind IN ('eval', 'benchmark', 'contract')),
    -- eval: instrument_version_id names the eval_version and instrument_version stays NULL.
    -- benchmark/contract: instrument_id names the suite/tool and instrument_version carries the
    -- required non-blank version string (the same union shape as kata, 0094/0116). The
    -- instrument_version_id FK carries no tenant component, matching the kata precedent (0066);
    -- every lookup pins tenant_id explicitly.
    instrument_version_id uuid,
    instrument_id         uuid,
    instrument_version    text,
    baseline_measurement  double precision NOT NULL
                          CHECK (baseline_measurement <> 'NaN'::double precision
                                 AND baseline_measurement <> 'Infinity'::double precision
                                 AND baseline_measurement <> '-Infinity'::double precision),
    noise_band            double precision NOT NULL
                          CHECK (noise_band >= 0
                                 AND noise_band <> 'NaN'::double precision
                                 AND noise_band <> 'Infinity'::double precision),
    split_digest          text NOT NULL CHECK (btrim(split_digest) <> ''),
    pinned_refs           jsonb NOT NULL DEFAULT '{}'::jsonb
                          CHECK (jsonb_typeof(pinned_refs) = 'object'),
    threshold_level       text NOT NULL
                          CHECK (threshold_level IN ('C0', 'C1', 'C2', 'C3', 'C4', 'C5')),
    threshold_version     bigint NOT NULL CHECK (threshold_version >= 1),
    reasoning             text NOT NULL CHECK (btrim(reasoning) <> ''),
    source_evidence       jsonb NOT NULL DEFAULT '{}'::jsonb
                          CHECK (jsonb_typeof(source_evidence) = 'object'),
    created_by            uuid,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT improvement_baseline_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT improvement_baseline_instrument_version_fk
        FOREIGN KEY (instrument_version_id) REFERENCES eval_version (id),
    CONSTRAINT improvement_baseline_instrument_shape CHECK (
        (instrument_kind = 'eval'
            AND instrument_version_id IS NOT NULL
            AND instrument_id IS NULL)
        OR (instrument_kind IN ('benchmark', 'contract')
            AND instrument_version_id IS NULL
            AND instrument_id IS NOT NULL)
    ),
    CONSTRAINT improvement_baseline_instrument_version CHECK (
        (instrument_kind = 'eval' AND instrument_version IS NULL)
        OR (instrument_kind IN ('benchmark', 'contract')
            AND instrument_version IS NOT NULL
            AND btrim(instrument_version) <> '')
    ),
    CONSTRAINT improvement_baseline_threshold_fk
        FOREIGN KEY (tenant_id, threshold_level, threshold_version)
        REFERENCES metric_threshold (tenant_id, level, version),
    CONSTRAINT improvement_baseline_version_key
        UNIQUE (tenant_id, subject_kind, subject_ref, version)
);

CREATE INDEX improvement_baseline_subject_idx
    ON improvement_baseline (tenant_id, subject_kind, subject_ref, version DESC);
CREATE INDEX improvement_baseline_tenant_created_idx
    ON improvement_baseline (tenant_id, created_at DESC, id DESC);

ALTER TABLE improvement_baseline ENABLE ROW LEVEL SECURITY;
ALTER TABLE improvement_baseline FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON improvement_baseline FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
