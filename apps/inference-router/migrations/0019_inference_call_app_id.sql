-- inference_call: the caller-asserted X-App-Id, persisted for per-app usage attribution.
-- Nullable and forward-compatible: existing rows predate the header and stay NULL.
SET LOCAL lock_timeout = '5s';

ALTER TABLE inference_call ADD COLUMN app_id text;

ALTER TABLE inference_call ADD CONSTRAINT ck_inference_call_app_id_len
    CHECK (char_length(app_id) <= 256) NOT VALID;
