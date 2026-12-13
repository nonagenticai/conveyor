-- 0179_tool_call_refused_input.sql — a refused tool call leaves its evidence (#2412).
--
-- The broker validated the input inside a read-only resolution transaction and returned before
-- the ledger write, so a `422 tool_input_invalid` left no `tool_call` row at all: the model's
-- arguments were unrecoverable and the refusal could not be diagnosed from the record (measured
-- on three live agent runs, 2026-12-12). The broker now writes one row for a schema refusal,
-- carrying the input the caller sent.
--
-- The input is the one thing the ledger has never held (it stored `input_hash` only). It is
-- stored after the tool's declared redaction and a size cap, so a diagnosis never persists a
-- credential or an unbounded document; every row that reached a destination keeps `NULL`.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE tool_call
    DROP CONSTRAINT tool_call_status_check;

ALTER TABLE tool_call
    ADD CONSTRAINT tool_call_status_check
        CHECK (status IN ('ok', 'precondition_failed', 'check_failed', 'pending',
                          'backend_error', 'refused'));

ALTER TABLE tool_call
    ADD COLUMN input jsonb;

COMMENT ON COLUMN tool_call.input IS
    'The redacted, size-capped input a refused call carried; NULL for every row that dispatched.';
