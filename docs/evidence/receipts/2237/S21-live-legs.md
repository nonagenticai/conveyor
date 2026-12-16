# S21 live legs — deployed provider and laya bridge

Unit: conveyor#2237 · measured 2026-12-15T05:59Z at `fa3f6da2fb350f00c7049eccaa9f2069f14ff692`.

Tokens: 1-day licence tokens minted through `POST /licenses/{id}/tokens` for tenant `nonagentic`
(licences `01a1e15d-f642-7793-b794-4a22f67b20d4` inference-router and
`01a1e252-ae03-7306-bb48-a82cd9dd76f3` laya; never written to the tree). The inference router was
reached through a port-forward to `svc/inference-router:8150`; laya at `https://api.nonagentic.ai/laya`.

Command:
```sh
CONVEYOR_EXTERNAL_INFERENCE_URL=http://127.0.0.1:38150 \
CONVEYOR_EXTERNAL_LAYA_URL=https://api.nonagentic.ai/laya \
CONVEYOR_LIVE_MODEL=tier-medium \
CONVEYOR_LIVE_INFERENCE_TOKEN=<token> CONVEYOR_LIVE_LAYA_TOKEN=<token> \
internal_agent_runtime --ignored --nocapture
```

Result: `test the_live_run_executes_against_the_real_router_and_laya ... ok` and
`test the_live_model_executes_the_compiled_prompt ... ok`; `2 passed; 0 failed` (89.25 s).
Recorded provider responses (same tokens, captured alongside the run):
router `tier-medium` chat completion 200 with `prompt_tokens 32`, `completion_tokens 12`,
`total_tokens 44`; laya `/v1/systemone` 200 `answers.accept.score 0.8159`, confidence 0.6318.
The ignored test also fixed a text/uuid SQL cast in its assertion helper
(`meta->>'run_id' = $2::text`).
