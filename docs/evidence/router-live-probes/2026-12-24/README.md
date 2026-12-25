# Inference-router live probes — 2026-12-24 (conveyor#626 re-audit)

The deferred live probes of conveyor#626, run against the **deployed** inference-router from an
`agent`-namespace pod. Raw stdout is in `live-probe-output.txt` beside this file (first block:
the service-wide probes; second block: `--probe R626.P3.live503` against one router pod).

## Target (measured via the cluster, 2026-12-24)

- Service: the in-cluster inference-router service on port 8150 (public alias
  `https://api.nonagentic.ai/inference-router`).
- Deployment image at the run:
  `ghcr.io/nonagenticai/conveyor-inference-router:main-009974@sha256:86b6f26e2df19e461727f49b598d6934d9302e2b0e59f5a4cb921c3bafe9ebde`.
- Pods: `inference-router-rust-577496ccb7-bqkmw` (started 2026-12-24T15:18:07Z) and
  `inference-router-rust-577496ccb7-gscfx` (15:18:18Z), both on that digest. (The router rolled
  twice during the session: `main-009926` → `main-009971` → `main-009974`; these probes are the
  final run against `main-009974`.)
- Providers enabled at the time: `pgx-local` (the in-cluster `local-llm` provider) and
  `mini3-local`.
- Run: 2026-12-24T15:20Z–15:23Z from `deploy/agent-api` (ns `agent`), which holds the tenant's
  43-character licence bearer in its process environment. The bearer is never printed or written;
  it is passed to the probe script as `INFERENCE_ROUTER_TOKEN` via `bash -c`.
- The service-wide probes are invoked through the normal service address. The `R626.P3.live503`
  queue-shed probe targets one router pod directly so both of its requests share that pod's
  single dry-run provider semaphore (the service has two replicas, each with its own semaphore).

## Results

| Probe | Request | Observed | Verdict |
|---|---|---|---|
| R626.P1.stop | `model:"default"`, `stop:[" five"]`, prompt asking for one..ten | `200`, `content:"one two three four"`, `finish_reason:"stop"`, `served_provider:"pgx-local"`, `served_model:"local-llm"` | PASS — the stop sequence cut the answer |
| R626.P1.knobs | `top_p:0.9`, `presence_penalty:0.0`, `parallel_tool_calls:false`, `chat_template_kwargs:{"enable_thinking":false}` | `200`, `served_provider:"pgx-local"` | PASS — documented knobs accepted and forwarded |
| R626.P1.null | assistant replay with `content:null` + tool call + tool result | `200`, non-empty content | PASS — null content reaches upstream as `""` |
| R626.P2.sentinels | model omitted, `""`, and `"gemma"` | all three `200`, `served_provider:"pgx-local"`, `served_model:"local-llm"` | PASS |
| R626.P2.unknown | `model:"claude-sonnet-5-5"` | `404`, `x-ir-error-classification: unknown_model`, no upstream call | PASS |
| R626.P3.upstream502 | `X-Provider: pgx-local`, undeclared model | `502`, `x-ir-error-classification: upstream_error`, **no** `Retry-After` | PASS |
| R626.P3.live503 | holder: long `tier-low` request on one pod; second: short `tier-low` request | second waited 2026-12-24T15:20:51Z → 15:22:51Z (the 120 s slot timeout), then `503`, `x-ir-error-classification: queue_rejected`, `retry-after: 5`, `{"detail":"Pinned provider 'mini3-local' failed: mini3-local: provider concurrency slot wait timed out"}` | PASS — a live 503 carrying `Retry-After: 5` |

## Scope notes

- **Bounded queue-shed probe:** `mini3-local` has `max_concurrent: 1` and the router's
  `INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT=120`. The probe holds that one slot with a long
  `tier-low` request and the second request waits the full timeout; both connections are closed
  at the end, releasing the slot. It is opt-in (`--probe R626.P3.live503`) because it takes ~2
  minutes and occupies one provider slot for that window.
- **Copilot and scientific client retries** are proven by their deterministic stub-server tests
  (`crates/api/tests/copilot_retry.rs::a_transient_router_failure_is_retried_and_three_in_a_row_are_not`
  and `apps/scientific/src/clients/inference.rs::tests::a_transient_failure_is_retried_and_a_refusal_is_not`);
  the clients' retry loops run against 502/429/400 stubs because the healthy production router
  answers 200. The live probes above confirm the router status codes the clients classify.
- **P7** (the one live foreign `model_ref`, `cap.kanban_coach.handle_error.v2` → `local-llm`,
  version 2) was completed live in PR #634 and is recorded on the issue; it is not re-run here.

## Re-running

```bash
INFERENCE_ROUTER_TOKEN=<43-char licence bearer> \
  bash scripts/probes/router_live_probe.sh --host <router-host> --port <router-port>
# bounded queue-shed probe (single router pod; ~2 minutes):
INFERENCE_ROUTER_TOKEN=<43-char licence bearer> \
  bash scripts/probes/router_live_probe.sh --host <one-router-pod> --port <router-port> \
    --probe R626.P3.live503
```

The offline contract test (`bash scripts/ci/tests/router_live_probes.sh`) needs no network and can
be run on any host. The script never prints the bearer.
