# Live connections — 2026-12-14 (tenant `nonagentic`, unit #2441)

Every value below is a real engine output recorded from
`https://conveyor.nonagentic.ai/api/actions/<action>/invocations` as the designated
`conveyor-approver` user (admin in `nonagentic`) with `X-Active-Tenant: nonagentic`. The raw
outputs are in `rows.json`, `probes.json` and `calls.json` beside this file; internal hostnames
are redacted in those files, and base64 payloads are replaced by their length.

## P1 — the rows and their probes (CON.P1.1–P1.3)

`service_endpoint.set` was called once per service with the public route as its destination and
no `credential` member (the tenant's sealed `<service>.token` is kept). Final
`service_endpoint.list`:

| Service | Source | Credential sealed | Probe state | HTTP |
|---|---|---|---|---|
| inference | tenant | yes | reachable | 200 |
| tts | tenant | yes | reachable | 200 |
| asr | tenant | yes | reachable | 200 |
| image_gen | env (rolled back — see below) | no | reachable | 200 |
| laya | tenant | yes | reachable | 200 |
| vlm | tenant | no | unexpected_status | 404 |
| ocr | tenant | no | unexpected_status | 404 |
| video_gen | unconfigured | no | unconfigured | — |

- vlm and ocr answer 404 at `https://api.nonagentic.ai/{vlm,ocr}/health`: their public routes do
  not exist (the tool-estate spec records "none verified"). They are registered, probed and
  **recorded, not counted** (CON.P1.3). Their missing consumer action is owned by #2474.
- image_gen was set to `https://api.nonagentic.ai/image-gen/`, probed reachable (health is
  unauthenticated), but `media.generate_image` then answered
  `403 action-upstream-unauthenticated — upstream service "image_gen" refused with 401
  (entitlement)`. The tenant holds no image-gen entitlement token. The row was **deleted**, so
  the env leg (the internal image-gen service, `AUTH_ENABLED=false`) is restored and the probe
  answers `source: env, reachable 200`. The BYO public row for image_gen is NOT-RUN with that
  typed refusal.
- video_gen: no provider is configured anywhere; `service_endpoint.test` answers
  `unconfigured` (CON.P3.2). Recorded last, as the owner ordered.

## P2 — the consumer calls (CON.P2.1–P2.5)

| Verify | Call | Result |
|---|---|---|
| CON.P2.1 | `produce.speech {text, voice:"af_heart"}` | PASS — WAV document `01a27399-0b8b-7378-908c-278250d05c3b`, 314,528 B, 6.55 s, provider `kokoro`, through the tts row |
| CON.P2.2 | `media.transcribe {document}` on that WAV | PASS — text document `01a27399-6fdb-7589-8632-51891f10ac02`, 87 B; verbatim: "Convey are live proof, 2026-12-14. The remaining tools answer through the tenant rouse." |
| CON.P2.3 | `media.generate_image {prompt, size:"512x512"}` | NOT-RUN through the public row — upstream 401 (entitlement); row rolled back. On the env leg the call exceeded Cloudflare's edge timeout (HTTP 524) and a 600 s in-cluster attempt timed out, so no 512×512 artefact is claimed today. The action itself was proven on this deployed build on 2026-12-13 (PNG document `01a27051-7ed0…`, 199,236 B). |
| CON.P2.4 | `produce.script {brief, target_duration_ms:8000}` | PASS — 8 shots, 11.1 s. A 20 s brief returned `502` at the edge (the generation exceeded the ~100 s edge budget): recorded as a known limit of the public inference route, not a pass. |
| CON.P2.5 | `laya.classify {model:"jev-latest", state, questions}` | PASS — choice `pass`, confidence 0.6326, probabilities `{fail:0.1837, pass:0.8163}`, model `laya-english-0.4.2`. The bridge requires `instructions` on every question (a missing one is 422). |

## P3 — honest records (CON.P3.1–P3.2)

- vlm/ocr: registered, probed 404, no consumer action exists; the gap is named for #2474.
- video_gen: `unconfigured`, NOT-RUN, owner-ordered last. Probe command:
  `POST /api/actions/service_endpoint.test/invocations {"input":{"service":"video_gen"}}`.

## Re-running

`bash scripts/ci/tests/service_connections_live.sh` re-reads the rows and probes every service
and asserts each answers a typed state. It needs `CONVEYOR_BASE_URL` and `CONVEYOR_TOKEN` and
without them exits 77. It never writes a row and never makes a paid consumer call.

## Post-deploy mint (this PR)

The image_gen bearer is now mintable: `conveyor admin upstream-token --tenant nonagentic --service image_gen --mint` seals `image_gen.token` on the tenant's `conveyor` app licence (`UpstreamService::ImageGen`), and `upstream_token.refresh` re-mints it every 15 minutes. After the image rolls, `service_endpoint.set {"service":"image_gen","destination_url":"https://api.nonagentic.ai/image-gen/"}` moves the row to the tenant leg; the live `media.generate_image` 512x512 receipt is recorded on #2441.
