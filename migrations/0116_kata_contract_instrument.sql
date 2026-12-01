-- 0116_kata_contract_instrument.sql — the contract-test instrument class (v1-p119-1 kata half, #976).
-- Renumbered from 0115 at the #1037 collision: production's ledger had already applied
-- 0115_document_body_size_1m.sql (from a lane image deployed before it merged), so 115 is taken
-- by those exact bytes and this file must be a NEW version.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- A kata opens only with a named instrument and a success threshold. Two instrument shapes exist
-- today — an eval version and a benchmark suite — and both carry a numeric `threshold`. A
-- contract test's threshold is a sentence, not a number: "drift detected and refused with a typed
-- error; contract test green". This migration adds the third shape:
--
--   * `kata.instrument_kind` accepts `contract`;
--   * `kata.threshold_text` carries the textual threshold, required exactly when the instrument
--     is a contract (the CHECK below), so a contract kata cannot open without its own sentence
--     and an eval/benchmark kata cannot smuggle one in;
--   * `kata_measurement.instrument_kind` accepts `contract` as well, so the instrument kind the
--     kata records can be written on its measurement row unchanged.

ALTER TABLE kata ADD COLUMN threshold_text text;

ALTER TABLE kata DROP CONSTRAINT kata_union_instrument_kind;
ALTER TABLE kata ADD CONSTRAINT kata_union_instrument_kind
    CHECK (instrument_kind IS NULL OR instrument_kind IN ('eval', 'benchmark', 'contract'));

ALTER TABLE kata ADD CONSTRAINT kata_contract_threshold_text
    CHECK (instrument_kind <> 'contract'
           OR (threshold_text IS NOT NULL AND btrim(threshold_text) <> ''));

ALTER TABLE kata_measurement DROP CONSTRAINT kata_measurement_union_instrument_kind;
ALTER TABLE kata_measurement ADD CONSTRAINT kata_measurement_union_instrument_kind
    CHECK (instrument_kind IS NULL OR instrument_kind IN ('eval', 'benchmark', 'contract'));

COMMENT ON COLUMN kata.threshold_text IS
    'The textual success threshold, present exactly when instrument_kind = contract (v1-p119-1).';
