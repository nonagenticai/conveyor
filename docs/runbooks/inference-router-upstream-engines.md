# The router's upstream engines: ds4.c and vLLM

The local `local-llm` provider has two interchangeable engines behind the same alias and port.
The switch is operator state on pgx; the router config and the upstream envelope do not change.

## The invariant

The router's `/chat/completions` upstream body carries **no explicit JSON null**:

- `temperature` is always present (it has a default);
- `max_tokens` is omitted when the caller set no cap;
- a message's `reasoning_content`, `tool_call_id` and `tool_calls` are omitted when unset;
- `tool_choice`, `stop` and the sampling extensions are already conditional.

ds4.c rejects an explicit null with `400 invalid JSON request`; vLLM treats absent and null the
same. Omission is the one spelling both engines accept. It is enforced in
`apps/inference-router/src/provider/openai.rs:chat_payload` and `normalise_messages`, and locked
by `an_absent_budget_is_omitted_not_null` and `unset_message_fields_are_omitted_not_null`.

## Engines

| Engine | Model | Reasoning control | Notes |
|---|---|---|---|
| ds4.c | DeepSeek V4.1 Flash (`deepseek-v4.1-flash`) | advertises a top-level `reasoning_effort` | rejects explicit nulls; `/health` is 404 — use `/v1/models` as the liveness check |
| vLLM | Inkling-2-Mini | `chat_template_kwargs.reasoning_effort`; `enable_thinking` is ignored | expects `content: ""` on a tool-call replay |

Both answer to `local-llm` on the same local port; the router names only `local-llm`.

## Switching

The only supported switch is the pgx host's `switch-engine.sh`, shipped by the private estate
gitops host-config:

```bash
switch-engine.sh ds4    # build/download first if the pack or the engine is absent
switch-engine.sh vllm   # the rollback; the pack and binaries stay on disk
```

The service description and the private host README name the engine, never the pack. After a
switch, `/v1/models` must list `local-llm` (or the native id) and one router completion must
return 200.

## The catalog profile (Inkling-era values)

The private provider catalog's `pgx-local` entry is shared by both engines. Current values:

```yaml
model: local-llm
force_chat_template_kwargs: true
reasoning_dialect: reasoning_effort   # false -> "none", true -> "high"
min_completion_tokens: 4096           # raise-only floor; Inkling spends ~130 reasoning tokens
```

The endpoint is the private in-cluster service and is not repeated in this public repository.
Keep this block as the rollback profile: if a DS4-specific tweak changes any value, restore it
before switching back to vLLM/Inkling.

What must not be deleted while DS4 is live:

- the `content: null -> ""` rewrite (vLLM templates);
- `chat_template_kwargs` forwarding and the `reasoning_effort` dialect (Inkling reads it;
  `enable_thinking` is dropped);
- the `min_completion_tokens` floor (applied only when the caller set a cap — an absent cap is
  omitted now);
- the stream reader accepting both `reasoning_content` and vLLM's `reasoning`.

Under DS4 the forced `chat_template_kwargs` are tolerated but their effect is unmeasured; do not
assume `reasoning_effort: none` bounds DS4's reasoning.

## Probe matrix (2026-12-03, ds4.c)

All bodies post to the local `/v1/chat/completions` with `model: local-llm`, `max_tokens: 32` and
`temperature: 0`. The baseline also carries `chat_template_kwargs: {"reasoning_effort":"none"}`.

| Variant | Result |
|---|---|
| baseline, no nulls | 200 |
| assistant message with `reasoning_content: "x"` | 200 |
| assistant `tool_calls` + tool `tool_call_id` + `tools` | 200 |
| baseline + `max_tokens: null` and the three null message fields | 400 `invalid JSON request` |
| `stream: true`, with and without `stream_options` | 200 (SSE) |
| a null value inside `chat_template_kwargs` | 200 |

Re-run the control and the baseline after any engine or router change; a 400 on the baseline is
the null regression, not a bad prompt.

## Rollback checklist

1. `switch-engine.sh vllm`.
2. `/v1/models` lists `local-llm`.
3. One router completion returns 200.
4. No conveyor change is expected: the null omission is engine-neutral, and the Inkling-specific
   code above is still in place.
