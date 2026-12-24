# Inference-router live probes — 2026-12-24 (conveyor#626 re-audit)

The deferred live probes of conveyor#626, run against the **deployed** inference-router from an
`agent`-namespace pod. Raw stdout is in `live-probe-output.txt` beside this file.

## Target (measured via the cluster, 2026-12-24)

- Service: `inference-router.inference-router.svc.cluster.local:8150` (public alias
  `https://api.nonagentic.ai/inference-router`).
- Deployment image:
  `ghcr.io/nonagenticai/conveyor-inference-router:main-009926@sha256:0edad9000678700394443848fc80ab583bc69205d756dda5489ece2ccb0c642f`.
- Pods: `inference-router-rust-856f959cdf-h5vhp` (started 2026-12-24T13:23:30Z) and
  `inference-router-rust-856f959cdf-tpp2k` (started 2026-12-24T13:23:41Z), both on that digest.
- Providers enabled at the time: `pgx-local` (`http://vllm.internal:8001/v1`, model `local-llm`)
  and `mini3-local`.
- Run: 2026-12-24T14:46:43Z–14:47:06Z from `deploy/agent-api` (ns `agent`), whose container holds
  the tenant's 43-character licence bearer in its environment. The bearer is never printed or
  written; it is passed to the probe script as `INFERENCE_ROUTER_TOKEN`.
- Command (from a host with cluster access):

  ```bash
  ssh -i ~/.ssh/strato-vps admin@100.81.177.99 \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n agent exec -i deploy/agent-api -c agent-api -- \
       bash -c 'TMPDIR=/dev/shm INFERENCE_ROUTER_TOKEN=\$INTERACTION_LLM_TOKEN exec bash -s'" \
    < scripts/probes/router_live_probe.sh
  ```

## Results

| Probe | Request | Observed | Verdict |
|---|---|---|---|
| R626.P1.stop | `model:"default"`, `stop:[" five"]`, prompt asking for one..ten | `200`, `content:"one two three four"`, `finish_reason:"stop"`, `served_provider:"pgx-local"`, `served_model:"local-llm"` | PASS — the stop sequence cut the answer |
| R626.P1.knobs | `top_p:0.9`, `presence_penalty:0.0`, `parallel_tool_calls:false`, `chat_template_kwargs:{"enable_thinking":false}` | `200`, `content:"OK. 😊"`, `served_provider:"pgx-local"` | PASS — documented knobs accepted and forwarded |
| R626.P1.null | assistant replay with `content:null` + tool call + tool result | `200`, `content:"Hi there! 👋 How can I help you today?"` | PASS — null content reaches upstream as `""` |
| R626.P2.sentinels | model omitted, `""`, and `"gemma"` | all three `200`, `served_provider:"pgx-local"`, `served_model:"local-llm"` | PASS |
| R626.P2.unknown | `model:"claude-sonnet-5-5"` | `404`, `x-ir-error-classification: unknown_model`, no upstream call | PASS |
| R626.P3.upstream502 | `X-Provider: pgx-local`, undeclared model | `502`, `x-ir-error-classification: upstream_error`, **no** `Retry-After` | PASS |

## Gaps and controls

- **A live 503 carrying `Retry-After` was not induced.** Both enabled providers answer; the only
  router paths that produce a 503 are an upstream 429/503 or a queue shed after the 120 s
  `INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT`. Inducing either would mean an upstream outage or
  saturating a production provider's slots for two minutes. The pacing is proven by the routing
  fixtures (`a_shed_503_carries_retry_after`, `an_upstream_429_is_a_503_with_its_own_retry_after`,
  `a_pinned_upstream_503_is_paced_even_without_a_hint`), and the probe script's 503+`Retry-After`
  classification is proven against a loopback stub by
  `bash scripts/ci/tests/router_live_probes.sh R626.P3.4` — including a control stub that omits
  `Retry-After`, which must make the probe fail. The live 502 path above records the no-pacing
  case.
- **Copilot and scientific client retries** are proven by their deterministic stub-server tests
  (`crates/api/tests/copilot_retry.rs::a_transient_router_failure_is_retried_and_three_in_a_row_are_not`
  and `apps/scientific/src/clients/inference.rs::tests::a_transient_failure_is_retried_and_a_refusal_is_not`).
  No transient failure was injected into the deployed clients; the live probes confirm the router
  path the clients use answers 200 / 404 / 502 as classified above.
- **P7** (the one live foreign `model_ref`, `cap.kanban_coach.handle_error.v2` → `local-llm`,
  version 2) was completed live in PR #634 and is recorded on the issue; it is not re-run here.

## Re-running

```bash
INFERENCE_ROUTER_TOKEN=<43-char licence bearer> \
  bash scripts/probes/router_live_probe.sh --host <host> --port <port>
```

The offline contract test (`bash scripts/ci/tests/router_live_probes.sh`) needs no network and can
be run on any host. The script never prints the bearer.
