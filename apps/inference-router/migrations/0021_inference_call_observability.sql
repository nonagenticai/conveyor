-- inference_call: per-call request-shape facts for shadow evaluation (owner direction 2026-12-18).
--
-- `prompt_tokens` is the provider-reported prompt token count when the response or the streaming
-- terminal usage chunk carried one; NULL when the call never produced usage (refused, or a stream
-- that closed before its usage chunk). `tool_count` is the number of tool definitions the request
-- declared (0 when none). `max_tokens` (0008) and `streamed` (0014) already exist and are
-- populated by every LedgerRow insert. Additive and nullable only.
--
-- 0021 is Rust-only (post the translated alembic head), like 0017–0020: `serve` never migrates,
-- and the deploy runs plain `service migrate` from the new image before the Deployment bump.
SET LOCAL lock_timeout = '5s';

ALTER TABLE inference_call ADD COLUMN prompt_tokens integer;
ALTER TABLE inference_call ADD COLUMN tool_count integer;

ALTER TABLE inference_call ADD CONSTRAINT ck_inference_call_prompt_tokens
    CHECK (prompt_tokens >= 0) NOT VALID;
ALTER TABLE inference_call ADD CONSTRAINT ck_inference_call_tool_count
    CHECK (tool_count >= 0) NOT VALID;
