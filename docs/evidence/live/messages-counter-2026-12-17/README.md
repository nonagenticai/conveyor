# IRMSG.3.1 live Messages counter receipt — 2026-12-17

Unit: conveyor#2961 RUP-SHORTCUT.9 (owner decision D4). Scenario `IRMSG.3.1`: "after the image
is deployed, one real turn moves `sum(increase(inference_router_tokens_total[10m]))`".

- **Deployed:** `inference-router-rust` 2/2, image
  `ghcr.io/nonagenticai/conveyor-inference-router:main-008448@sha256:15ffd3fdf12cfc7bf6963cbc331e87fe5443932d1f82b1398d398fadd71af74b`,
  deployment revision 141, config-revision `2026-12-16-provider-capabilities`; traffic pod
  `inference-router-rust-6b8587678-66wf4` (compute node redacted).
- **Access:** SSH port-forward to that pod `18150:8150` and `19150:9150` via the operator host; scraped
  `GET /metrics` before and after one real `POST /v1/messages` turn
  (`model=tier-medium`, `max_tokens=16`, one user message "Reply with the single word: ok").
- **Credential:** 1-day `api` licence token minted via the documented licences API
  (`POST /licenses/01a1e15d-f642-7793-b794-4a22f67b20d4/tokens?token_type=api&expires_days=1`,
  tenant `01a1cf6d-23af-7e0e-8b07-89c8f06bafb4` / app `inference-router`); raw token never
  stored in the tree. Redacted identity: token id `0854a88f-4390-443a-89ca-fa6533d597f9`,
  expires `2026-12-18T07:56:04Z`, sha256 prefix `c04e045433c0`.
- **Result (2026-12-17T07:56:45Z):** HTTP 200 response `model=local-llm`, content `ok`,
  usage `{input_tokens:30, output_tokens:2}`.
  `inference_router_tokens_total` delta on the scraped pod:
  `{provider="pgx-local",kind="prompt"} +30`, `{provider="pgx-local",kind="completion"} +2`;
  other series unchanged; **sum(increase) = 32 tokens**, positive (`delta_positive: true`).
  Pre: prompt 30,568,388 / completion 69,444; post: prompt 30,568,418 / completion 69,446.
- **Receipt:** `messages-counter-2026-12-17.json` (full pre/post series, deployed digest,
  response, timestamps, exact commands).
- **Re-run helper:** `python3 scripts/ci/capture_messages_counter.py --mint-file <0600 mint json>
  --out <receipt.json> --tenant-id 01a1cf6d-23af-7e0e-8b07-89c8f06bafb4` (token read from file,
  never argv/stdout; script opens the ssh tunnel, scrapes pre/post, asserts delta > 0).
