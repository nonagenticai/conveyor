# Site and chat-bridge inventory — Wave 0

Unit: conveyor #2383. Measured 2026-12-12. Every row carries the command that produced it; a claim
without a command is a gap, not an observation. This document sizes the web-presence delivery
(`~/.claude/plans/claude-plans-do-a-critical-review-stage-composed-locket.md`) and is the gate for
chat-bridge's retirement.

Scope: nonagentic.ai, raisemytickets.com and merqi.nl and the hosts that serve their chat, book,
coaching, Poppy, agent-discovery and edge features. Excluded by owner ruling: the Athens brands
(`tsymeon-site`, `tsymeon-booking`, `tsymeon_chat`) — untouched. Excluded as product consoles, not
web presence: `agent.nonagentic.ai`, `portal.nonagentic.ai`, `auth`/`login`, `conveyor`/`game`,
Grafana, Helpdesk, `svg-demo`, `api`/`api-origin`, `hooks`.

## 1. Hosts → tunnel → VirtualService → backend → source

Command: `git -C gitops-production grep -n ... origin/main -- clusters/strato/services/cloudflared*/configmap.yaml clusters/strato/istio/app-hosts clusters/strato/services-istio clusters/strato/istio/n8n-access` (2026-12-12).

| host | tunnel | VirtualService | backend (ns/svc:port) | repo |
|---|---|---|---|---|
| nonagentic.ai, www.nonagentic.ai, commonpractice.nonagentic.ai | core `823ad3a8` | `services-istio/nonagentic-homepage` | `nonagentic-homepage/nonagentic-homepage:80` | nonagentic_homepage |
| web-chat.nonagentic.ai | apps `9612957a` | `istio/app-hosts` | `chat-bridge/chat-bridge:8080` | chat-bridge |
| commonpractice-app.nonagentic.ai | apps | `istio/app-hosts` | `commonpractice-backend:8790` + `commonpractice-frontend:3000` | commonpractice |
| books.nonagentic.ai | apps | `istio/app-hosts` | `book-fulfillment/book-fulfillment:8080` | book-fulfillment |
| coaching.nonagentic.ai | apps | `istio/app-hosts` | `commonpractice-coaching/…:8080` | commonpractice-coaching |
| raisemytickets.com, www.raisemytickets.com, **chat.raisemytickets.com** | rmt `a3dd0f36` | `services-istio/raisemytickets-site` | `raisemytickets-site:80` (nginx; `chat.` has its own server block serving `chat.html` at `/`) | raisemytickets-site |
| merqi.nl, www.merqi.nl | merqi `1b5c0ff2` | `services-istio/merqi-site` | `merqi-site:80`, path-routed `merqi-edge:80` | merqi-site, merqi-edge (archived) |
| api.merqi.nl | merqi | `services-istio/merqi-edge` | `merqi-edge:80` | merqi-edge (archived) |
| chat.merqi.nl | merqi | `istio/app-hosts` | `chat-bridge-merqi:8080` | chat-bridge-merqi (archived fork) |
| newsletter.merqi.nl | merqi | `services-istio/listmonk` | `oauth2-proxy` → `listmonk:9000` | upstream listmonk |
| `*.merqi.nl` | merqi | `istio/app-hosts` | redirect → `merqi.nl` | — |
| poppy.nonagentic.ai | apps | `istio/app-hosts` | `poppy-connector/poppy-connector:8791` | poppy-connector |
| chat.nonagentic.ai | apps | `services-istio/agent` | `agent-edge:8099` | agent |
| cust.nonagentic.ai | apps | `istio/n8n-access/virtualservices-hosts.yaml:409` | `care-bus/carebus-web` + `carebus-api:8095` | care-bus-agents |

Build command and image digest per site: §4. Gaps are named there, not assumed.

Live images, dumped from the cluster (`kubectl get deploy -A -o json`, 2026-12-12). The registry
host is private infrastructure and is not published here: `<registry>` is the estate registry named
in the machine table, not a placeholder for a missing fact.

| workload | image |
|---|---|
| `nonagentic-homepage/nonagentic-homepage` | `<registry>/nonagentic-homepage:latest@sha256:f29a5866…` |
| `chat-bridge/chat-bridge` | `<registry>/chat-bridge:latest@sha256:2cbe49e9…`; env `CAREBUS_ENABLED=true`, channel key `wc_76ef…` (redacted) |
| `raisemytickets-site/raisemytickets-site` | `<registry>/raisemytickets-site:latest@sha256:6f402378…` |
| `merqi-site/merqi-site` | `<registry>/merqi-site:latest@sha256:7cf7ef7b…` |
| `book-fulfillment/book-fulfillment` | `<registry>/book-fulfillment:latest@sha256:4875469b…` |
| `commonpractice-coaching/commonpractice-coaching` | `<registry>/commonpractice-coaching:latest@sha256:f18a9947…` |
| `poppy-connector/poppy-connector` | `<registry>/poppy-connector:latest@sha256:81389a6e…` |
| `commonpractice/commonpractice` | backend `ghcr.io/nonagenticai/commonpractice-backend@sha256:96f1315b…`, frontend `…-frontend@sha256:8528ea1c…` |

Two facts the drain must carry that the plan's "one Deployment" phrasing hides:

- **chat-bridge is a transport today.** Its live env has `CAREBUS_ENABLED=true` with a care-bus
  channel key, so a nonagentic turn is answered on care-bus and chat-bridge relays it (and owns the
  Poppy/TAP/UCP/funnel paths in front of it). Cutover therefore moves both the transport contract and
  the turn's runtime.
- **care-bus is a stack, not one Deployment**: `carebus-api`, `carebus-web`, `carebus-interaction`,
  `carebus-orchestrator`, `carebus-researcher`, `carebus-tool-executor`, and ten named workers
  (`business-rules`, `crm`, `delivery`, `early-access`, `ebook`, `faq`, `handover`, `order`,
  `procedures`, …) plus Redis and `demo-backends` — 18 workloads. "Delete the namespace" is a
  multi-workload retirement, and the workers are where ebook/early-access/care logic actually runs
  today.
- `agent` runs 7 workloads (`api`, `edge`, `interaction`, `orchestrator`, `runner`, `web`, Redis) on
  one image `ghcr.io/nonagenticai/agent-api@sha256:0a9ddefa…` (+ `agent-web`), which is where the
  website channel and its surfaces would land.

Named gaps in this table (not assumed away): the three Bun/Node services (`commonpractice`,
`book-fulfillment`, `commonpractice-coaching`) do not have a static-site build command — their
build and test commands are their own repo CI, and the `websites` replacement does not inherit
them; §4 covers only the three static sites. The care-bus channel key is redacted by policy, not
missing.

## 2. Live capability probes

One row per capability per host, each with the literal command and the observed result. Probe
results are recorded with their date; a redacted token appears as `tok…redacted`.

### 2.1 nonagentic.ai — chat-bridge transport, agent-facing documents

Measured 2026-12-12. Tokens redacted; no handover, no studio write, no email.

| probe | command | result |
|---|---|---|
| llms.txt | `curl -sS https://nonagentic.ai/llms.txt` | `200 text/plain`, 3,750 B, real content |
| agents.md | `curl -sS https://nonagentic.ai/agents.md` | `200 text/markdown`, 12,832 B |
| agent hints | `curl 'https://nonagentic.ai/agent/hints?slot=head'` | **`404`** (site 404 page) |
| agent files | `curl https://nonagentic.ai/agent/files/llms.txt` | **`404`** |
| health | `curl https://web-chat.nonagentic.ai/health` | `200 {"ok":true}` |
| healthz | `curl https://web-chat.nonagentic.ai/healthz` | `200 ok` |
| Poppy discovery | `curl https://nonagentic.ai/.well-known/poppy.json` | `200`, protocol 1.0, **`auth.disabled: true`** |
| UCP discovery | `curl https://nonagentic.ai/.well-known/ucp` | `200`, version `2026-08-25`, REST endpoint |
| TAP directory | `curl https://nonagentic.ai/.well-known/http-message-signatures-directory` | `200`, one Ed25519/EdDSA key, 168 B |
| session create | `curl -X POST https://web-chat.nonagentic.ai/api/sessions -H 'origin: https://nonagentic.ai' -H 'content-type: application/json' -d '{}'` | `200`; keys `session_id`, `session_token` (redacted), `opening_message`; no body required |
| stream | `curl -N -m 8 'https://web-chat.nonagentic.ai/api/stream?t=tok…redacted'` | `200`; one `ready` frame, then no events for an empty session |
| AG-UI, bare prompt | `POST /api/agui` with `{"prompt":"…"}` | **`400 {"error":"thread_mismatch"}`** |
| AG-UI, real run | `POST /api/agui` with `{"threadId":"<session_id>","runId":"…","messages":[…]}` | `200`; 75 frames: `RUN_STARTED`, `RUN_FINISHED`, `TEXT_MESSAGE_START/CONTENT/END`, `STATE_SNAPSHOT`, `CUSTOM` |
| messages (SSE) | `POST /api/messages` with `{"message":"…"}` | `200`; events `note`, `replace`, `delta`, `done` |
| messages (JSON) | same + `accept: application/json` | `200`; keys `reply`, `notes`, `actions`, `relayed`, `state` |
| history | `GET /api/history?t=tok…redacted` | `200`; keys `messages`, `cursor`, `state`, `awaiting_operator`, `truncated` |
| CORS | `OPTIONS /api/sessions` with `origin: https://example.com` | `204`; **allow-origin pinned to `https://nonagentic.ai`**, origin not reflected, `vary: origin` |

Findings that size the port:
- The markdown layer is served statically by the site nginx (`llms.txt`, `agents.md`), while the
  dynamic `/agent/hints` and `/agent/files/*` routes are **absent live** — the gateway is not
  proxied today. Only the static half of agent discovery exists.
- Poppy, UCP and TAP discovery documents are all live (their DB flags are on in the deployment),
  and Poppy announces `auth.disabled: true`; the defaults in source (`pap`/`ucp`/`tap` OFF) are not
  the live state. The inventory records the live state.
- AG-UI requires `threadId === session_id` and a non-empty `messages[]`; a bare prompt is refused.
  That is a contract the Rust adapter must reproduce.
- The CORS allowlist is pinned per site, not reflected — the CORS header is defence in depth, not a
  selector.
- `/api/messages` has two response shapes (SSE frames vs folded JSON on `accept:
  application/json`), both consumed by the homepage widget.

### 2.2 raisemytickets.com — the widget is already on `agent`

Measured 2026-12-12:

| probe | command | result |
|---|---|---|
| RMT chat demo page | `curl -sS -o /tmp/rmt-chat.html -w '%{http_code} %{size_download}' https://chat.raisemytickets.com/` | `200 9485`; `<title>Ask RaiseMyTickets — live demo</title>` |
| widget script | `curl -sS -o /dev/null -w '%{http_code} %{size_download}' https://chat.nonagentic.ai/webchat/widget.js` | `200 68456` |
| agent health | `curl -sS -o /dev/null -w '%{http_code}' https://chat.nonagentic.ai/health` | `200` |
| session create | `curl -sS -X POST https://chat.nonagentic.ai/api/webchat/sessions -H 'content-type: application/json' -H 'origin: https://raisemytickets.com' -d '{"widget_key":"wk_qmkj2…"}'` | `201`; body has `display.title = "RaiseMyTickets"`, `display.colour = "#0B1437"`, `csat_enabled: true`, `attachments: true`, `session_token` redacted |

Consequence: `chat.raisemytickets.com` is a static `chat.html` served by the RMT site's own nginx,
and its widget is the **agent** platform widget (`chat.nonagentic.ai/webchat/widget.js`,
`data-widget=wk_qmkj2…`; the demo page uses a second key, `wk_xbcuzyp…`). RMT does **not** consume
chat-bridge or care-bus today. Stale comments in `snippets/security-headers*.conf` still name
`webchat.raisemytickets.com` as the backend; the live CSP points at `chat.nonagentic.ai`.

### 2.3 merqi.nl — static site, forked bridge, live edge

Measured 2026-12-12:

| probe | command | result |
|---|---|---|
| site | `curl -sS -o /dev/null -w '%{http_code}' https://merqi.nl/` | `200` |
| chat host root | `... https://chat.merqi.nl/` | `302` → `https://merqi.nl/` (nginx redirect) |
| chat bridge health | `... https://chat.merqi.nl/health` and `/healthz` | `200`, `200` |
| chat CORS | `curl -X OPTIONS https://chat.merqi.nl/api/sessions -H 'origin: https://merqi.nl' -H 'access-control-request-method: POST'` | `204` |
| edge health | `... https://api.merqi.nl/health` | `200` |
| newsletter | `... https://newsletter.merqi.nl/` and `/health` | **`503`** — Listmonk/oauth2-proxy path is not serving |
| widget | `git grep` in merqi-site | site-local `/chat-widget.js` (forked), no chat-bridge widget asset |

### 2.4 books.nonagentic.ai and coaching.nonagentic.ai — API hosts behind site pages

Measured 2026-12-12:

| probe | command | result |
|---|---|---|
| book fulfilment root | `curl -sS -o /dev/null -w '%{http_code} %{redirect_url}' https://books.nonagentic.ai/` | `302` → `https://nonagentic.ai/` (only `/api/*` is served) |
| book fulfilment health/stats | `...` `/health`, `/api/stats` | `200`, `200` |
| coaching root | `... https://coaching.nonagentic.ai/` | `302` → `https://nonagentic.ai/` |
| coaching health/stats | `...` `/health`, `/api/stats` | `200`, `200` |
| poppy connector root | `... https://poppy.nonagentic.ai/` | `404` at `/` — the MCP app has no root page; discovery is the Poppy path on the site hosts |



## 3. Retirement permission and branch disposition

### 3.1 Capability → home

Measured from chat-bridge `origin/main` on 2026-12-12 (`git show origin/main:src/…`, `git grep`).
"Home" is the owner-approved destination; "permission" is granted only where §2's probe passes.

| capability | routes | size | flag + default | tables | external calls | home |
|---|---|---|---|---|---|---|
| widget chat: session, message, stream, ack, history | `POST /api/sessions`, `/api/messages`, `GET /api/stream`, `POST /api/ack`, `/api/history`, `/health`, `/healthz` | `routes/sessions.ts` 1,423 + `bridge.ts`; `index.ts` 429 | no flag; `TELEGRAM_ENABLED=true`; `CAREBUS_ENABLED` **default false, live true** | `sessions`, `messages`, `blocked_ips` | inference-router, Telegram, care-bus when on | agent site channel (Wave 1 A1) |
| AG-UI + surface translation | `POST /api/agui` | `src/agui/*` 596 | no flag | `session_surfaces` | inference-router; Telegram escalation | agent (A2 + A3) |
| Poppy 1.0 | `.well-known/poppy.json`, oauth metadata, `/poppy-test-agent/*`, `POST /poppy/{token,revoke,conversations,feedback}`, `GET /poppy/tasks`, `/poppy/conversations/:id/{messages,events,handoff,handoff/cancel,close}` | `src/poppy/*` ≈2,000 | `pap` **OFF** | `poppy_clients/jti/sessions/tokens/events/message_ids/requests` | external client metadata/JWKS (safe-fetch), inference-router, Telegram | agent (Wave 2 P0–P3) |
| A2UI under Poppy | `/poppy/ui/card/:v.png`, `/poppy/ui/surface/:v.json`, `/poppy/ui/book/:lang`, `/poppy/ui/proof/:v.json` | `src/a2ui/*` 490 | `pap` **OFF** | none | none (local) | agent (A2 registry) |
| TAP signed agents | `GET /.well-known/http-message-signatures-directory`, verification on `/api/sessions`, `/api/messages`, `/api/agui`, `/ucp/*`, `/poppy/token` | `src/tap/*` 636 | `tap` **OFF** | `tap_nonces`, `sessions.agent_fetches` | external Signature-Agent directories | agent (Wave 3 T1) |
| UCP zero-price checkout | `GET /.well-known/ucp`, `/ucp-test-agent/profile.json`, `POST /ucp/catalog/{search,lookup}`, `/ucp/checkout-sessions`, `GET/PUT /ucp/checkout-sessions/:id`, `POST …/:id/{complete,cancel}` | `src/ucp/*` 1,257 | `ucp` **OFF** | `ucp_checkouts`, `ucp_idempotency` | external platform profile fetch, inference-router | agent (T1) |
| ebook | action inside `/api/messages` | `ebook.ts` 402, `ebook-editions.ts` 160, `book-links.ts` 145 | `EBOOK_ACTION_ENABLED` default **true**; `booklink` **OFF** | `agent_actions` | book-fulfillment, book-links OAuth, inference-router | agent action + plan/attachment (T2) |
| early access | classifier inside `/api/messages` | `early-access.ts` 574 | `ea` **OFF** + env | `agent_actions` | EA app endpoint, Keycloak CC, inference-router | agent action (T2) |
| signup decisions | `/api/telegram/webhook` callbacks (`ea1:`) | `signup-decisions.ts` 369, `keycloak-cc.ts` | Telegram on + decision env; no `ea` flag | none | Telegram, Keycloak CC, app decision endpoints | agent action + Telegram (T2) |
| studio authoring | `POST /api/site/{compile,author,critique,media/search}`, `/api/site/pages[/:slug]` CRUD, `/api/site/assets/:sha[/vectorize]`, `/api/site/vectorize-jobs/:uuid` | `routes/site.ts` 464, `site/*` ≈4,000 | `SITE_PUBLISH_ENABLED` default **true**; media/vectorize **false** | `site_pages`, `site_assets`, `site_vectorize_jobs` | inference-router, media-discovery, webscraper, unlimited-svg, Openverse | **not ported** — conveyor `site.plan`/`site.publish` + `websites` build |
| visitor intel | none (runs in the bridge) | `geo.ts` 361 | `VISITOR_INTEL_ENABLED` default **true** | `sessions.geo_json` | MaxMind local, ip-api.com, Nominatim | agent event enrichment → conveyor CRM (T3) |
| agent discovery | `GET /agent/files/{llms.txt,agents.md,skills/nonagentic-chat/SKILL.md}`, `GET /agent/hints?slot=head\|body` | `agent-gateway.ts` 217 | `md` **OFF** | `agent_fetches`, `agent_protocol_flags`, `agent_flag_changes` | none | static files from the `websites` build + agent fetch evidence |

Care-bus coupling, measured: only `CAREBUS_ENABLED` (+ channel key/secret) and the `carebus_*`
session columns (`0013`); when on, `/api/messages` sends via `carebusSend` and polls
`carebusEvents` instead of answering locally, care-bus owns the ebook action, and
`/api/telegram/webhook` relays operator replies. Poppy, A2UI, AG-UI, TAP, UCP, studio and discovery
are **not** care-bus-gated — they work with care-bus off. So the cutover has two independent halves:
the widget/turn path (care-bus → agent) and the protocol/funnel paths (chat-bridge → agent).

### 3.1a Retirement permission — the answer today

The permission is granted per capability only by a passing probe at its new home. **No capability
is fully homed today**, which is the sizing result this wave exists to produce.

| capability | live today (probe) | planned home | permission now |
|---|---|---|---|
| widget chat | live on chat-bridge for nonagentic.ai (§2.1 session/turn/stream/history all 200); live on `agent` for RMT (§2.2) | agent site channel, Wave 1 A1 | **no** — bridge stays; RMT already on the target |
| AG-UI | live (§2.1 real run 200, 75 frames) | agent, A3 | **no** |
| Poppy 1.0 | discovery live with `auth.disabled:true` (§2.1) | agent, Wave 2 P1–P3 | **no** |
| A2UI under Poppy | routes exist behind the live `pap` state; not probed individually | agent, A2 | **no** |
| TAP | directory live (§2.1) | agent, T1 | **no** |
| UCP | discovery live (§2.1) | agent, T1 | **no** |
| ebook action | not probed (no turn with an ebook request in this wave) | agent action, T2 | **no** |
| early access | not probed (classifier inside a turn) | agent action, T2 | **no** |
| signup decisions | not probed (Telegram webhook; `TELEGRAM_ENABLED=true` live) | agent action + Telegram, T2 | **no** |
| studio authoring | live by default (`SITE_PUBLISH_ENABLED=true`); not probed | **not ported** — conveyor `site.plan`/`site.publish` + `websites` | **no** — retire only when conveyor publishes |
| visitor intel | live by default (`VISITOR_INTEL_ENABLED=true`); internal, not a route | agent enrichment → conveyor CRM, T3 | **no** |
| agent discovery | `llms.txt`/`agents.md` static 200; `/agent/hints` and `/agent/files/*` **404** | static files from the `websites` build; hints route on agent | **partial** — the static half is already satisfied by generated files |

Consequence: chat-bridge can be archived only after Waves 1–3 and the conveyor publish path exist.
Until then the honest state is "chat-bridge keeps the protocol and funnel paths; care-bus keeps the
nonagentic turn", and the plan's cutover order (A1–A3, then P1–P3, then T1–T3, then archive) holds.



### 3.2 Branch disposition

Measured with `git ls-remote --heads origin`, `git fetch origin '+refs/heads/*:refs/remotes/origin/*' --prune`,
`git rev-list --count`, `git merge-base --is-ancestor`, `gh pr list --state all` (2026-12-12).
`merged` column: `a` = ancestor of origin/main, `s` = exact-head PR merged but ancestry NO (squash),
`-` = neither. Disposition: **drop** (merged or probe), **join** (open PR, work continues),
**inspect** (unmerged, no PR — port or drop at the owning wave).

chat-bridge — 27 live branches, 26 merged:

| branch | last commit | merged | PR | disposition |
|---|---|---|---|---|
| chore/p7-portal-staff-only | 2026-10-25 | s | #53 | drop |
| feat/booklink-widget | 2026-10-22 | s | #50 | drop |
| feat/early-access-tool | 2026-10-21 | s | #44 | drop |
| feat/ebook-ready-editions | 2026-10-21 | s | #48 | drop |
| feat/poppy-guest-auth | 2026-10-21 | s | #40 | drop |
| feat/privacy-terms-links | 2026-10-21 | s | #47 | drop |
| feat/realm-p1-per-target-token-url | 2026-10-21 | s | #49 | drop |
| feat/router-identity-headers | 2026-10-07 | s | #34 | drop |
| feat/tap-ucp | 2026-10-21 | s | #46 | drop |
| fix/db-connection-blip-not-fatal-rebased | 2026-09-22 | - | none at head; same work merged as #29 under `fix/db-connection-blip-not-fatal` | drop |
| fix/extract-transcript-framing | 2026-10-22 | s | #51 | drop |
| fix/link-note-copy | 2026-10-22 | s | #52 | drop |
| fix/signal-group-id-and-retry | 2026-06-11 | s | #1 | drop |
| fix/stream-error-frame | 2026-11-24 | s | #57 | drop |
| lane/agui-phase2 | 2026-12-05 | s | #77 | drop (content merged; AG-UI is ported from `main`, not this branch) |
| lane/card-etag | 2026-12-11 | a | #86 | drop |
| lane/carebus-cutover | 2026-11-27 | a | #61 | drop |
| lane/deps-latest | 2026-11-18 | s | #55 | drop |
| lane/drain-window-flake | 2026-12-12 | s | #96 | drop |
| lane/f012-input-validation | 2026-12-03 | a | #69 | drop |
| lane/game-demo-agent | 2026-11-27 | a | #58 | drop |
| lane/handoff-compound-guard | 2026-11-29 | s | #63 | drop |
| lane/page-canvas | 2026-12-11 | a | #84 | drop |
| lane/patch-metadata | 2026-12-11 | a | #85 | drop |
| lane/poppy-handoff-flake | 2026-12-05 | s | #75 | drop |
| lane/poppy-visual | 2026-12-04 | a | #71 | drop |
| lane/site-elements | 2026-12-10 | a | #83 | drop |

nonagentic_homepage — 32 live branches, 27 merged, 2 open PRs, 3 unmerged:

| branch | last commit | merged | PR | disposition |
|---|---|---|---|---|
| issue/200-blog-dist | 2026-12-10 | a | #221 | drop |
| issue/238-dist-gate-errors | 2026-12-11 | a | #240 | drop |
| lane/a2ui-canvas | 2026-12-10 | a | #234 | drop |
| lane/agui-widget | 2026-12-05 | s | #169 | drop |
| **lane/authoring-contract** | 2026-12-12 | - | **OPEN #269** (4 ahead, 0 behind) | **join** |
| lane/blog-b005 | 2026-12-11 | a | #242 | drop |
| lane/blog-mechanism-followup | 2026-12-12 | a | #268 | drop |
| lane/blog-mechanism-hardening | 2026-12-11 | a | #256 | drop |
| lane/blog-progress-2026-12 | 2026-12-11 | a | #260 | drop |
| lane/canvas-entry | 2026-12-11 | a | #239 | drop |
| lane/canvas-hardening | 2026-12-11 | a | #248 | drop |
| lane/card-honesty | 2026-12-11 | a | #237 | drop |
| lane/chat-widget-links | 2026-11-28 | s | #153 | drop |
| lane/css-bust | 2026-12-11 | a | #244 | drop |
| lane/dist-repair | 2026-12-11 | a | #243 | drop |
| lane/dist-sync | 2026-12-11 | a | #245 | drop |
| lane/game-delivery-standard | 2026-11-30 | s | #157 | drop |
| lane/game-demo | 2026-11-27 | a | #149 | drop |
| lane/game-diagrams | 2026-11-30 | a | #159 | drop |
| lane/knowledge-proof | 2026-12-10 | s | #204 | drop |
| lane/lang-banner-chat-layering | 2026-11-29 | s | #154 | drop |
| lane/live-canvas | 2026-12-11 | a | #235 | drop |
| lane/org-chart-raci | 2026-11-30 | s | #155 | drop |
| lane/poppy-dist-refresh | 2026-11-19 | s | #148 | drop (divergent lineage, 237 ahead; content merged) |
| lane/probe-evidence | 2026-12-11 | a | #247 | drop |
| lane/refresh-dispatch-truth | 2026-12-11 | a | #266 | drop |
| lane/refresh-durability | 2026-12-11 | a | #236 | drop |
| lane/refresh-rollout | 2026-12-11 | a | #246 | drop |
| lane/svg-demo-widget | 2026-12-07 | s | #196 | drop |
| **lane/truth-claims** | 2026-12-12 | - | **OPEN #241** (3 ahead, 9 behind) | **join** |
| probe/fresh-dist-nocommit | 2026-12-11 | - | CLOSED #263 (probe) | drop |
| slice/lineage-article | 2026-12-07 | - | none (5 ahead) | **inspect** — port the article content or drop at the site-port wave |

Consequence for the plan: branch debt does **not** block the archives. Only three branches need a
human decision before the site port (`slice/lineage-article`) or are live work to join
(`lane/authoring-contract`, `lane/truth-claims`); the other 56 are merged or probes and can be
deleted with their repo. The clone trap is recorded so the next session fetches all heads:
`git fetch origin '+refs/heads/*:refs/remotes/origin/*' --prune`.


## 4. Per-site recreation checklist

Measured from each repo's `origin/main` on 2026-12-12 (`git ls-tree -r --name-only origin/main`,
`git show origin/main:<path>`). Counts are the file's own output, not the earlier plans' quotes.

| | nonagentic.ai | raisemytickets.com | merqi.nl |
|---|---|---|---|
| repo HEAD measured | `649c505f` | `1d7a014` | `edb061a` |
| source HTML pages (excl. `dist/`) | 409 | 11 | 6 |
| `dist/` HTML files | 764 | 6 | 32 |
| locales | 10 (`ar de es fr he nl pl ru zh` + `en` at root) | 1 (`en`) | 8 (`ar de en es fr he nl pl`) |
| pages per locale | 44 | 1 | 4 |
| sitemap `<loc>` | 421 | 4 | 32 |
| hreflang alternates | present (4,070 occurrences) | none | none |
| nginx `location` blocks | 25 | 5 | 1 |
| `return 301` | 18 (locale-aware; `.html`→extensionless; `w2v`/`studio`→applications, `system`→non-agentic, `demo`→commonpractice, `early-access`→applications, `lineage`→`/blog/lineage`, `/design`→conveyor.nonagentic.ai, `/blog/`→`/blog`, `game.html`→`/game`, commonpractice→subdomain) | 1 (http→https) | 1 (http→https) |
| `try_files` / `alias` | 9 / 0 | 3 / 0 | 1 / 0 |
| security headers | `snippets/security-headers.conf` (CSP, XFO, XCTO, Referrer, Permissions, COOP, CORP, Reporting-Endpoints); `image-cors.conf`, `poppy.conf` carry narrower sets | `security-headers.conf` + `security-headers-chat.conf` (chat adds `unsafe-inline` and `chat.nonagentic.ai`) | `security-headers.conf` (CSP allows `api`/`chat.merqi.nl`); no HSTS |
| build | `make build` → `scripts/build.py` | same | same |
| QA | `make verify` = build + audit + repos-check + python unittest + `node --test` (5) + `a2ui_check` + `blog_check` + `blog_index` + `link_check` + `perf_check` + visuals + dist-drift | `make verify` = build + i18n extract/audit/leak + dist-drift | `make verify` = build + audit + `node --test` + python unittest + staged dist diff |
| CI | `ci-cd.yaml`, `dist-sync.yaml`, `knowledge-refresh.yaml`, `main-andon.yaml` | `ci-cd.yaml` | `ci-cd.yaml` |
| Python to remove | 20,470 LOC / 60 files | 2,163 LOC / 10 files | 3,040 LOC / 14 files |

What the new stack must support, taken from the differences rather than assumed:
- Locale fan-out is 10 / 1 / 8 with `en` implicit at the root; route generation is per site.
- hreflang alternates exist only on nonagentic.ai; the sitemap generator must emit them per site,
  not as a global rule.
- nonagentic.ai carries 18 locale-aware legacy 301s plus extensionless and cross-subdomain
  hand-offs; the other two carry only http→https. Redirects are content, per site.
- One shared header-snippet pattern with divergent CSP/HSTS; the generator must allow a per-site
  CSP, and the chat variant is a separate server block (RMT's `chat.` host serves `chat.html`).
- All three builds are Python with a committed `dist/` and a drift gate; the replacement must keep
  a drift gate per site, and the main site's gate is the strictest (it also runs link/perf/a2ui).

