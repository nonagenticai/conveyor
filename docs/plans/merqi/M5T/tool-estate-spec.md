---
document: merqi/M5T-architecture-design/tool-estate-spec
version: 2
status: draft
project: M5T
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5T — content tool estate: tool-estate spec

Status: design. Every count, route and file path below was measured on the M5T lane base
(2026-12-06). Where a count can move as slices land, the registry test — not this table — is the
final authority. This document contains no private hostname, repository slug or credential; it
names service keys, environment variables and the public `https://api.nonagentic.ai/<service>`
routes only.

## 1. Authority and usage

**D2 stands.** Every content job is a conveyor project or work package. The tools are registered
**actions**; the sixteen blueprints are **data** (an ordered phase list whose phases name
registered actions); procedures, knowledge, project types and deliverable templates are **database
rows**. A stage definition, blueprint binding or flow that lives in application code is a defect.
No orchestrator service, scheduler or Studio surface is a target.

**D10 (owner direction, 2026-12-06) governs this increment.** The tool code is implemented and
migrated into the conveyor workspace now, as a full SAFe delivery project with the same artefact
set the other programme projects use.

- D10 supersedes D6's "no implementation before the design gate" **for M5T only**. D6's
  design-first discipline still applies to M5T itself: this spec, its typed artefact and the
  fresh-agent validation precede the build slices, and the owner's implementation decision opens
  P5–P9.
- D6 and D8 still gate **M5A, M5B and M5C**: they start no build unit before the M2 live contract
  and the owner's implementation decision. They are registered seed rows (2026-12-13, #2450) with
  their units open; the earlier dossier-candidate staging was superseded. See
  `docs/plans/merqi/00-INDEX.md`.
- D7's "video/render out of v1" is amended **for M5T in part**: `video_gen` is registrable and
  `media.generate_video` is delivered as a named submit/poll transport, because a real tenant
  supplies its own external video endpoint. `produce.render` remains a gated capability and its
  live leg is never claimed. The amendment is recorded as an M5T ADR against D7, not as a silent
  widening.

**2026-12-07 owner decision.** S9 reuses the existing `webscraper.scrape_bulk` and
`media_discovery.search` for the asset phases rather than declaring `produce.source_ingest` and
`produce.asset_search`; `produce.qc` and `produce.deliver` are built in S9; `produce.render` is
deferred to the M5V video-editing-studio project (#1749, decision D11). CR-M5T-004 records the
change.

**Capability-level migration, not a line port.** The legacy production layer implements the same
stage primitives per blueprint: `narrate` ×9, `compile` ×8, `slides` ×7, `script` ×7, `record`
×7, `scan` ×3, `critique` ×2, `stitch` ×2, `thumbnail` ×1 — **46 stage files are 9 distinct
operations**. M5T delivers one action per primitive and keeps the blueprint's real content where
it belongs: in its ordering and parameters. Porting 46 files as 46 modules would reproduce the
sprawl inside one repository and is out of scope.

Usage rule: a caller reaches a tool through the action registry (`/api/actions`), a blueprint run
is a project/work package, and a long-running media job is an executor job behind an internal
action. Nothing in that chain is hardcoded per blueprint.

Design constraints carried by every slice:

1. One action = one destination. `produce.asset` splits; it is never one action with two services.
2. Secrets are write-only: never returned, logged, outboxed or placed in an event payload.
3. Outbound HTTP lives only in an allowlisted transport; every other action file stays
   `reqwest::`-free and `scripts/check-egress.py` is the gate.
4. ADR 0007 holds: model servers stay remote HTTP hosts; the conveyor owns the client and compose
   code, not the model runtime.

## 2. Service vocabulary and resolution

Service keys align with the toolkit `service` field and with the `CONVEYOR_EXTERNAL_<SERVICE>_URL`
lookup (the key is uppercased; underscores, never hyphens). `image_gen` is BYO only: it has no
deployment environment variable and resolves from the tenant row alone.

| Key | What it is | Registrable v1 | Platform hint |
|---|---|---|---|
| `inference` | OpenAI-compatible chat/completions | yes | deployment default; a tenant may register any compatible `/v1` base, `/vllm/v1` being a compatible example |
| `tts` | speech synthesis | yes | `https://api.nonagentic.ai/tts/` |
| `asr` | transcription | yes | `https://api.nonagentic.ai/asr/` |
| `image_gen` | image generation | yes | none — the tenant row is the only destination; the public route is licence-gated to app `conveyor` and the required bearer is `image_gen.token` |
| `video_gen` | video generation | yes | none — the tenant registers an external provider endpoint; the closed settings carry its dialect (Kling, Runway, Veo, Sora, Seedance) and model (CR-M5T-009) |
| `vlm` | vision/language model | yes | none verified — the gateway catch-all 401 and `/vlm/health` 404 were measured; the tenant row is the only destination (CR-M5T-009) |
| `ocr` | OCR | yes | none verified — `/ocr/health` 404 was measured; the tenant row is the only destination (CR-M5T-009) |
| `laya` | agent/workflow service | yes | `https://api.nonagentic.ai/laya/` |
| `webscraper` | URL capture, crawl, screenshots | no (deployment-only) | — |
| `media_discovery` | stock/asset search | no | — |
| `lean4` | proof checker | no | — |
| `scientific` | scientific HTTP client | no | — |
| `coding` | coding jobs | no | — |
| `strata_rag` | retrieval | no | — |
| `ops` | internal operator surface | not a destination | — |

The legacy alias `llm` normalises to `inference` at every boundary (store, action input, web).
The registrable set is **eight** services: `inference`, `tts`, `asr`, `image_gen`, `video_gen`,
`vlm`, `ocr`, `laya` (CR-M5T-009 adds `vlm` and `ocr`).

**Destination resolution**, highest precedence first:

1. the tenant's row in `tenant_service_endpoint`;
2. `CONVEYOR_EXTERNAL_<SERVICE>_URL` in the deployment environment, where the service defines one;
3. **`unconfigured`** — a visible, typed refusal. There is never a guessable default host.

`image_gen` has no environment leg and no platform hint: its tenant row is the only destination.
`source` reports which leg won: `tenant`, `env`, `platform` (a verified platform hint applied as
default) or `unconfigured`. Only verified hints are advertised: `tts`, `asr` and `laya` today;
`image_gen` and `video_gen` advertise none.

> **Superseded by CR-M5T-010 (owner decision 2026-12-17, #2441):** for the eight registrable
> services the resolution is **the tenant row only → `unconfigured`**; the env leg and platform
> hints are removed, there is no upstream token minting, and the credential is the tenant's sealed
> `<service>.token` (plus run `credential_alias`). The service keys are per-tenant API keys issued
> by each internal service. See `change-control.md` CR-M5T-010.

**Credential resolution**, highest precedence first:

1. the run's `credential_alias` (the existing run-scoped secret mechanism);
2. the tenant's sealed `<service>.token` (for `image_gen`, the required `image_gen.token` minted on
   the active `conveyor` licence);
3. the action's declared `auth` secret (e.g. the licence-token envelope);
4. none, when the action declares the credential optional.

A run's `credential_alias` is a grant of one secret, not a first choice. A call that carries one
sends exactly that secret, or is refused `409 tool_not_ready` naming the alias before anything is
called: when it is not sealed, holds no bearer token (a GitHub App credential, a key), or holds a
minted licence token for a destination that may not receive one. Steps 2 to 4 apply only to a call
without an alias. For `strata_rag` and `strata_ingest`, the alias `<service>.token` names the
service's own credential: the sealed secret or, for the deployment URL, the minted licence token.

A toolkit whose tools run inside conveyor (`ops`, `media_production`, `erp`, `youtube`, `research`)
sends no such bearer: its handlers open the service credentials they need themselves. An alias there
would name one secret while the work used another, so `tool_bindings.create` and
`tool_bindings.update` refuse it (`422`, field `credential_alias`, code `not_used_by_tool`), and a
call through a row that already carries one is refused `409 tool_not_ready`. Clearing the alias
repairs the row.

The seeded `github` and `coding` bindings (`seed/tenant-tool-bindings.json`) name no alias. The coding
service serves both toolkits, reads no credential of ours on its in-cluster address and takes the
tenant from the engine's tenant header. For GitHub it uses its own mounted user token first and its
App otherwise. Condition: if conveyor's address for the coding service ever moves to a gateway, a
token is required and these bindings must name one again.

Before a rollout, `conveyor admin binding-credentials --tenant <slug>` lists every enabled binding
with the KIND of secret its alias names (`raw_bearer`, `minted_envelope`, `token_envelope`, `app_json`,
`no_bearer`, `missing`, `unreadable`) and what a call does with it. It reads in a read-only
transaction, calls nothing and never prints a secret.

A licence-gated destination's refusal maps to `403 action-licence-refused` naming the required
app key: `speech` for `tts`, `transcription` for `asr`, and `conveyor` for `image_gen`.

The licence JSON envelope `{token, expires_at, source}` keeps working: the engine unwraps it and
forwards only the token as the bearer. Secrets are write-only end to end — the API returns
`credential_present: true|false` and never the value; the outbox event carries the service and the
source, never the credential. The destination URL is ordinary configuration and may be shown.

### 2.1 The seven-service live BYO surface (measured 2026-12-14, #2441)

The deployed tenant carries the owner's BYO surface: seven services are **live-registered**
with `https://api.nonagentic.ai/...` as the tenant URL, and `video_gen` is the eighth
registrable service recorded **unconfigured — NOT-RUN**. The measured rows, probes and calls
are committed in `docs/evidence/live-connections/2026-12-14/README.md` (`rows.json`,
`probes.json`, `calls.json`). The named vlm and ocr consumer actions are `analyse.vision` and
`analyse.ocr` (#2484, U8).

<!-- byo-surface:start -->
- service: `inference` | state: live-registered | tenant_url: `https://api.nonagentic.ai/inference-router` | consumer: `produce.script` | live: tenant probe reachable 200; produce.script PASS | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_INFERENCE_URL` → `unconfigured` | refusal: typed `503 action-service-unconfigured` naming `inference`; never a guessable default host
- service: `tts` | state: live-registered | tenant_url: `https://api.nonagentic.ai/tts/` | consumer: `produce.speech` | live: tenant probe reachable 200; produce.speech PASS | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_TTS_URL` → verified platform hint → `unconfigured` | refusal: typed `503 action-service-unconfigured` naming `tts`
- service: `asr` | state: live-registered | tenant_url: `https://api.nonagentic.ai/asr/` | consumer: `media.transcribe` | live: tenant probe reachable 200; media.transcribe PASS | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_ASR_URL` → verified platform hint → `unconfigured` | refusal: typed `503 action-service-unconfigured` naming `asr`
- service: `image_gen` | state: live-registered | tenant_url: `https://api.nonagentic.ai/image-gen/` | consumer: `media.generate_image` | live: public BYO row NOT-RUN as measured 2026-12-13 (typed `403 action-upstream-unauthenticated` — upstream service "image_gen" refused with 401 entitlement; row then rolled back to the env leg reachable 200; the env leg is removed by #2972 and the live proof continues on #2441 after deployment) | resolution: tenant row `tenant_service_endpoint` only (no env fallback and no platform hint) → `unconfigured`; credential: run `credential_alias` → sealed required `image_gen.token`; settings: registered `model` and default `size` forwarded in the request | refusal: typed `503 action-service-unconfigured` naming `image_gen.token` and licence app `conveyor`, or `403 action-licence-refused` naming licence app `conveyor`
- service: `vlm` | state: live-registered | tenant_url: `https://api.nonagentic.ai/vlm/` | consumer: `analyse.vision` (#2484, U8) | live: tenant probe unexpected_status 404; no consumer call claimed | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_VLM_URL` → `unconfigured`; credential: run `credential_alias` → sealed `vlm.token` → action `auth` → none | refusal: typed `503 action-service-unconfigured` naming `vlm`; no request leaves the process
- service: `ocr` | state: live-registered | tenant_url: `https://api.nonagentic.ai/ocr/` | consumer: `analyse.ocr` (#2484, U8) | live: tenant probe unexpected_status 404; no consumer call claimed | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_OCR_URL` → `unconfigured`; credential: run `credential_alias` → sealed `ocr.token` → action `auth` → none | refusal: typed `503 action-service-unconfigured` naming `ocr`; no request leaves the process
- service: `laya` | state: live-registered | tenant_url: `https://api.nonagentic.ai/laya/` | consumer: `laya.classify` | live: tenant probe reachable 200; laya.classify PASS | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_LAYA_URL` → verified platform hint `https://api.nonagentic.ai/laya/` → `unconfigured` | refusal: typed `503 action-service-unconfigured` naming `laya`
- service: `video_gen` | state: unconfigured — NOT-RUN | tenant_url: none (tenant registers an external provider endpoint) | consumer: `media.generate_video` | live: unconfigured; probe command `POST /api/actions/service_endpoint.test/invocations {"input":{"service":"video_gen"}}` | resolution: tenant row `tenant_service_endpoint` → env `CONVEYOR_EXTERNAL_VIDEO_GEN_URL` → `unconfigured` (no platform hint) | refusal: typed `503 action-service-unconfigured` naming `video_gen`; live leg blocked, never a fake pass
<!-- byo-surface:end -->

## 3. Tool catalogue

One row per action. "Kind" is the declared action kind; "effect" is the intended effect class
(declared exactly at implementation). Timeouts are the measured declarations where one exists;
new actions inherit the bound of the leg they call.

| Action | Kind | Effect | Service / path | Timeout | Blueprint phases | Status |
|---|---|---|---|---|---|---|
| `produce.script` | internal transport | spend | `inference` `/api/chat/completions` | 120 s (own transport; inference actions declare 60 s) | script (7) | exists — credential fix |
| `produce.speech` | external | spend | `tts` `/api/tts/synthesize` | 1,200 s | narration (9) | exists |
| `media.transcribe` | external | spend | `asr` `/v1/audio/transcriptions` (direct) | 600 s | captions | exists |
| `media.generate_image` | external | spend | `image_gen` `/v1/images/generations` | 1,500 s | assets, stills | exists |
| `produce.brief` | internal transport | spend | `inference`, one leg | inference bound | brief (`action_reel`, `demo_video`, `generic`, `promo`) | exists (S8) |
| `produce.storyboard` | internal transport | spend | `inference`, one leg | inference bound | storyboard (`generic`) | exists (S8) |
| `produce.still` | internal | write | enqueues `media.render_html` | enqueue | stills, slides, thumbnails | exists (S8) |
| `webscraper.scrape_bulk` (was `produce.source_ingest`) | external | read | `webscraper` | 300 s | source ingest, scan/crawl (`generic`) | reuse — owner decision 2026-12-07 |
| `media_discovery.search` (was `produce.asset_search`) | external | read | `media_discovery` | 60 s | assets, asset search (`action_reel`, `promo`, `generic`) | reuse — owner decision 2026-12-07 |
| `produce.qc` | pure internal | read | media evidence (probe/analysis rows) | 30 s | QC, `audit_video` | new (S9) |
| `produce.render` | internal | write | enqueues `media.compile_video` / `media.produce_video` | enqueue | render, generated video | deferred to M5V (#1749, D11) |
| `produce.deliver` | pure internal | write | documents + manifest; `youtube.*` stays separate | 30 s | deliver (`web_design`, `web_design_v2`) | new (S9) |
| `produce.redesign` | internal transport | spend | `inference`, one leg; mockups separate | inference bound | redesign (`web_design`, `web_design_v2`) | exists (S11) |
| `media.generate_video` | internal named transport | spend | `video_gen` submit → poll → result | submit + bounded poll | generated video | exists (S10); live leg blocked |
| `analyse.inspect` | external | read | `webscraper` (+ a `media.run_gherkin` phase) | service bound | inspect, capture (`app_review`) | exists (S11) |
| `analyse.vision` | external | spend | `vlm` tenant destination | service bound | analyse, vision (`app_review`, image understanding) | declared (#2484, U8) |
| `analyse.ocr` | external | spend | `ocr` tenant destination | service bound | OCR extraction (`audit_video`, documents) | declared (#2484, U8) |
| `analyse.assess` | pure internal | read | `crates/analysis` rubrics | — | analyse, report (website family) | exists (S11) |
| `analyse.extract_frames` | internal | write | enqueues `media.thumbnail` (ffmpeg) | enqueue | extract frames (`audit_video`) | exists (S11) |

Reuse rules:

- Existing `media.*` (twelve executor kinds plus `media.transcribe` and
  `media.generate_image`), `analyse.*` (six, including `analyse.site`/`analyse.video`),
  `decks.render`, the eight `youtube.*` actions and `webscraper.*` are reused, not re-declared.
- `produce.asset` is retired as a name: ingest phases bind to the existing
  `webscraper.scrape_bulk`, search phases to the existing `media_discovery.search`; no new action
  is declared for either (owner decision 2026-12-07).
- `produce.publish_youtube` maps to `youtube.*`; it is not a new action.
- The model-backed compose actions (`brief`, `storyboard`, `redesign`) share **one** internal
  transport; `produce.script` is its first caller. The video transport is the **one** new named
  transport, because the engine's External handler is a single POST with no poll.
- Every action slice carries the full mirror set in the same commit: declaration +
  `inventory::submit!`, OpenAPI, MCP, manifest, `served-spec.lock.json`,
  `docs/design/data/actions.json`, registry count/name tests, HTTP/MCP parity, the egress
  allowlist when applicable, and the toolkit/provenance seed where the action is a published tool.

## 4. Native implementation map

**Layout A — no new crate.**

| Concern | Where |
|---|---|
| External declarations (tts/asr) | `crates/actions/src/integrations/audio.rs` |
| External declaration (image) | `crates/actions/src/integrations/imagegen.rs` |
| External declaration (inference) | `crates/actions/src/integrations/inference.rs` |
| Video submit/poll transport | `crates/actions/src/integrations/video.rs` (new) |
| Content family actions | `crates/actions/src/produce/` (family modules over the existing `produce.rs` pattern) |
| Analysis actions | the existing analysis family modules |
| Pure compose logic | `crates/produce` as pure modules (the `script.rs` pattern): prompt assembly, answer parsing, shot/brief/storyboard shaping — no IO, no network |
| Executor | `apps/media` unchanged: new producer actions enqueue existing executor kinds |

Dependencies: existing `reqwest`/`serde` only. No vendor SDK, no Python service, no external
repository, no second scheduler. Model servers are remote HTTP hosts (ADR 0007); the conveyor owns
the client, the credential handling and the compose logic.

The egress rule: `crates/api/tests/externals_declared.rs` and `scripts/check-egress.py` gate the
allowlist. `video.rs` is the one new file that owns HTTP (submit, poll, result fetch, bounded
timeout); it joins the allowlist with an explicit exemption and a check-egress proof in the same
commit. Every other new file is a declaration and must stay `reqwest::`-free.

## 5. Per-tenant service endpoint registry

**Schema.** Migrations **0157 (expand)** and **0158 (contract)** follow the merged head 0155.

```
tenant_service_endpoint(
  tenant_id       uuid        not null references tenant(id),
  service         text        not null,
  destination_url text        not null,
  updated_by      uuid        null,
  created_at      timestamptz not null default now(),
  updated_at      timestamptz not null default now(),
  primary key (tenant_id, service)
)
```

- CHECK `service` in the vocabulary of §2 (normalised: `llm` never stored).
- CHECK `destination_url` is an `https://` URL. Internal placement is expressed by the deployment
  environment, never by a tenant row.
- RLS enabled **and forced**, policy `tenant_isolation` on `app.current_tenant`, matching the
  estate's other tenant tables.
- 0157 creates the table, **copies** the existing inference-endpoint rows (service `inference`),
  and creates a compatibility view over the retired single-purpose table so a rolling deploy
  (two replicas plus the migrate init container) never reads an empty destination.
- 0158 drops the compatibility view and the retired table. **No dual-write** and no second secret
  store at any point; the `set` action is the only writer.

**Store** — `crates/store/src/tenant_service_endpoint.rs`: `destination(tenant, service)`,
`list(tenant)`, `set_destination(...)`, `delete_destination(...)`. `None` from the store means
"fall through to the environment where the service defines one, then `unconfigured`" (`image_gen`
defines none, so its row is the only destination); the store never invents a host.

**Actions** — `service_endpoint.get | set | list | delete` in
`crates/actions/src/service_endpoint/`, scopes `tenants:read` (get, list) and `tenants:write`
(set, delete):

- `set` validates the key against the registrable set and the URL against the CHECK, seals a
  supplied credential as `<service>.token` through the existing secrets path (licence envelope
  preserved), appends an outbox event **without** the credential, and returns
  `{service, source, credential_present}`.
- `get` returns `service`, `source`, `resolved_url` (tenant/env only), `credential_present` and
  `platform_default_url` only where a hint is verified.
- `list` returns one row per registrable service with the `get` fields.
- `delete` removes the row (reset to env/platform where the service defines them; `image_gen`
  returns to `unconfigured`) and removes the sealed `<service>.token` through the existing
  deletion path; it returns the new source.

**Engine.** Generalise `invoke::tenant_service_url` from inference-only to the whole vocabulary,
apply the credential order of §2, and **fix `produce.script`**, which today sends no credential:
it must resolve `inference.token` (or the run alias) like every other inference caller. A
mock-transport test proves precedence: tenant row beats env, env beats unconfigured, alias beats
tenant token, tenant token beats action secret.

**Web.** `/settings/services` replaces the inference-only settings page: one row per registrable
service, an editable URL, a **write-only** credential input with a `credential_present` badge, a
reset-to-default control, and the server-supplied platform hint. Its e2e follows the existing
inference-usage pattern. No credential is ever rendered back.

**Tests.** Store unit tests plus an RLS test; migration ledger and lock check; action validation
(reject non-registrable keys, non-https URLs, unknown fields); engine precedence (mock transport);
web e2e; the `unresolved`/blueprint manifest stays green throughout.

## 6. Blueprint reconciliation

The sixteen blueprints already run as data; the manifest type is in `crates/produce`. The
transitional ledger `crates/produce/blueprints/unresolved.json` names twenty phases with no
registered action. Each row is resolved as follows (twelve blueprints carry all twenty rows; the
remaining four already resolve and are kept green by the manifest test):

| Blueprint | Phase | Unresolved action | Resolved to |
|---|---|---|---|
| `action_reel` | brief | `produce.brief` | `produce.brief` |
| `action_reel` | `assets` | `produce.asset` | split into `source_ingest` (`webscraper.scrape_bulk`) then `asset_search` (`media_discovery.search`) |
| `app_review` | inspect | `analyse.inspect` | `analyse.inspect` |
| `app_review` | analyse | `analyse.assess` | `analyse.assess` |
| `audit_video` | extract_frames | `analyse.extract_frames` | `analyse.extract_frames` |
| `cro_audit` | analyse | `analyse.assess` | `analyse.assess` |
| `demo_video` | brief | `produce.brief` | `produce.brief` |
| `generic` | brief | `produce.brief` | `produce.brief` |
| `generic` | source_ingest | `produce.asset` | `webscraper.scrape_bulk` |
| `generic` | storyboard | `produce.storyboard` | `produce.storyboard` |
| `generic` | asset_search | `produce.asset` | `media_discovery.search` |
| `growth_bundle` | analyse | `analyse.assess` | `analyse.assess` |
| `promo` | brief | `produce.brief` | `produce.brief` |
| `promo` | `assets` | `produce.asset` | split into `source_ingest` (`webscraper.scrape_bulk`) then `asset_search` (`media_discovery.search`) |
| `seo_audit` | analyse | `analyse.assess` | `analyse.assess` |
| `web_design` | redesign | `produce.redesign` | `produce.redesign` |
| `web_design` | deliver | `produce.deliver` | `produce.deliver` (S9) |
| `web_design_v2` | redesign | `produce.redesign` | `produce.redesign` |
| `web_design_v2` | deliver | `produce.deliver` | `produce.deliver` (S9) |
| `website_review` | analyse | `analyse.assess` | `analyse.assess` |

`produce.render` is bound by no blueprint phase in v1: the render phases name the existing
`media.compile_video` / `media.produce_video` kinds, and the render primitive is deferred to M5V
(#1749, D11).

Rules:

- The website family (`website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit`,
  `app_review`) resolves to `analyse.site`/`analyse.inspect`/`analyse.assess` plus
  `produce.redesign`/`produce.deliver`; it produces documents only, never a live site change.
- Render and generated-video phases resolve through `produce.render` and the `media.*` video
  kinds; `produce.publish_youtube` resolves to `youtube.*`.
- At P8 `unresolved.json` is **empty**. If a row genuinely cannot be delivered in v1 it moves to
  an explicit out-of-v1 list with a reason and an owner decision — it is never silently dropped.
  The expected outcome is the empty file, asserted by the manifest test and the registry count.

## 7. Platform and licence

The licences service is the only mint; the app key `conveyor` already exists. The public
`/image-gen/` route is exposed and bound to `conveyor`; `/tts/` and `/asr/` are **not** exposed
(metrics denies only) and their authorization tuples still bind them to other apps. The platform
prerequisite is therefore:

1. **Authorization tuples** — widen `/tts/` and `/asr/` to include `conveyor`, keeping the
   incumbent apps primary. Update the unit tests and the end-to-end parametrisation in the same
   change; the `/metrics` denies stay.
2. **Ingress forward rules** — add, after the `/image-gen/` block, `/tts/` → the tts service's
   internal listener (port 9202) and `/asr/` → the asr listener (9201), both with
   `rewrite.uri: /`. The metrics denies stay first. No DNS or tunnel edit: the host is already
   VirtualService-routed.
3. **Route registry** — append `/tts/` and `/asr/` rows. The file's omission of `/image-gen/`
   contradicts its own header and is corrected in the same change.
4. **ASR dialect** — the gateway rewrites `/api/asr/transcribe` to `/api/transcribe`; direct
   routing serves `/asr/api/transcribe`. The verified path is recorded here and asserted by the
   live proof; the action declares the direct path.

**Conveyor-tenant mint chain** (licences routes; idempotent): create or resolve the licence with
`POST /licenses/user/{tenant-id}` and `X-Tenant-Id: conveyor`, body `{app_id, plan_id}`; resolve
ids with `GET /licenses?app_id=&plan_id=`; mint with
`POST /licenses/{license_id}/tokens?token_type=api&expires_days=365`. The raw token is returned
once, sealed immediately as `<service>.token` (and `licence.token` for the licence-gated media
hosts), and never printed. The app's licence seed must exist in the licences service before
minting; a missing seed is recorded blocked, never worked around.

Verification: `GET https://api.nonagentic.ai/tts/health` → 200 and `/asr/health` → 200; a POST
with the conveyor-tenant token → 200.

Risks and mitigations:

| Risk | Mitigation |
|---|---|
| Every conveyor licence gains speech compute | short-expiry, metered token; revocation is per licence |
| Path-bound metering bills speech as conveyor | accept for v1 and record it; per-service metering is a follow-on decision |
| ext_authz revocation lag | short expiry; the host's licence gate is the second check |
| ~100 s edge first-byte cap on long synthesis | keep synthesis on the direct internal path or chunk; the edge exposes health and short calls only |
| Tuple widening weakens an existing app's isolation | keep incumbents primary, add `conveyor` only, and keep the metrics denies |

## 8. Video

**Measured, 2026-12-06: there is no local video service anywhere in the model estate.**

| Host role | What actually runs | Classification |
|---|---|---|
| the image host | the image model server, OpenAI-images dialect; the public route is licence-gated to app `conveyor` with sealed `image_gen.token` | `image_gen` |
| the speech/transcription host | tts, asr and a text endpoint; a prepared image plist is image, not video | `tts`, `asr` |
| the LLM host | LLM serving only | `inference` |

No Flux/WAN/LTX/ComfyUI/video process, plist, listener or route exists. The provider mappings in
`crates/analysis/src/providers/` describe Kling/Runway/Veo/Seedance/Sora submission and status
shapes but hold no credentials and no transport.

Design:

- `video_gen` is **tenant-registrable** (URL + token). Real tenants use an **external provider**;
  the tenant's endpoint is the destination and the transport attaches the tenant's key.
- `media.generate_video` is the one new **named transport**: submit (POST) → poll (GET) → result
  fetch, with an idempotency key covering the whole job and a bounded poll budget. It is not an
  `External` action because that handler is a single POST with no poll.
- The v1 wire contract is the generic submit/poll/result shape. Provider-specific dialects
  (Kling/Runway/Veo/Seedance/Sora) are mapping-table rows over that contract, not new transports;
  selecting a dialect for a live tenant is a follow-on decision, not a v1 claim.
- Development: no local video service is built. The contract test runs against a **local stub**
  implementing submit/poll/result and asserts the poll loop, the tenant key attachment, the
  artefact storage and the timeout path.
- The **live leg is recorded blocked** until the owner designates an external provider or deploys
  a video service. The stub is a contract test, never a live proof. No fake pass.

**Live BYO posture measured 2026-12-14 (#2441).** The seven live-registered services —
`inference`, `tts`, `asr`, `image_gen`, `vlm`, `ocr` and `laya` — use
`https://api.nonagentic.ai/...` tenant URLs (the measured rows and probes are in
`docs/evidence/live-connections/2026-12-14/README.md`). `video_gen` is the eighth registrable
service and is **unconfigured — NOT-RUN**: no provider endpoint is configured, the probe on
`video_gen` answers `unconfigured`, and its typed refusal is `503 action-service-unconfigured`
naming `video_gen`. The named vlm and ocr consumer actions are `analyse.vision` and
`analyse.ocr` (#2484, U8); each resolves the tenant row (`tenant_service_endpoint`) then the
env leg (`CONVEYOR_EXTERNAL_<SERVICE>_URL`) then refuses with typed
`503 action-service-unconfigured` naming the service, and resolves its credential run
`credential_alias` → sealed `<service>.token` → action `auth` → none. No vlm/ocr consumer call
is claimed until their routes answer.

## 9. Work-package order and sessions

Serial, because every action slice moves the same registry, count and lock files.

| Package | Deliverable | Exit check |
|---|---|---|
| P1 | D10, D7/D8 amendments, M5T ADR register | decision files; ADR verifier |
| P2 | brief/inception, architecture analysis, this spec, typed artefact + render, SoAW | artefact map; model-artefacts check |
| P3 | delivery-contract request, Phase-G review, WBS, baseline, registers, change control | live + docs gates; Board/owner signs |
| P4 | M5T registered: seed row, live project row, dossier/playbook/index, design pack | greps + live row + coverage |
| P5 | platform exposure + conveyor-tenant licences | public health 200; token POST 200 |
| P6 | registry substrate: migrations 0157/0158, store, vocabulary, `service_endpoint.*` | store/action/RLS tests; ledger |
| P7 | production core (`brief`, `storyboard`, `still`, shared compose transport), then QC and delivery; the asset phases reuse the existing scraper and media actions | action counts; phases; QC test |
| P8 | video, analysis actions, website family, blueprint closure | contract test; `unresolved` empty |
| P9 | live proof, gates, one PR | verification table; PR `Closes` the unit |

Session sequence (slices are commits on the M5T lane; the PR opens once, at the end):

S0 contract + charter → S1 D10/ADR → S2 brief/inception → S3 this design + artefact + SoAW →
S4 governance + publication → S5 platform + licences → S6 registry substrate → S7 registry
engine + web → S8 production core → S9 QC/delivery and the asset-phase reuse → S10 video → S11
analysis/website → S12 closure (`unresolved` empty, manifest, served-spec lock, mirrors) →
S13 live proof → S14 full gate + one PR.

Each action slice includes its mirrors in the same commit. Preflight on the lane is the compile
loop; the PR's CI and its merge are the only full runs; at most one fix run after a red. The
action catalogue in §3 is the delta; the measured legacy coverage catalogue in §10 mirrors the
325-row register (#2474) and the registry test carries the exact final count.

## 10. Legacy coverage catalogue (measured register)

This catalogue mirrors the measured 325-row register in
[coverage-register.json](coverage-register.json) and its readable summary
[coverage-register.md](coverage-register.md) (#2474). Every register row id appears
exactly once below with its owner and state; the gate is
`bash scripts/ci/tests/spec_covers_register.sh`. `state` is `owned` when the row is
assigned to a delivery issue (the issue number and its unit key are shown) and
`dropped` when it is covered by a signed M1 drop register row (`DR-nn`). The snapshot
is `docs/plans/merqi/M5T/legacy-source.json` (sha256
`a29c4a431faffa30dd372ba1f197067c5022c07ed4eba46d9014a31f1abd8ca7`).

<!-- coverage-catalogue:start -->
### 10.1 Project types (16 rows)

- `type|action_reel` — owner: issue #2118 — state: owned — note: video family
- `type|app_review` — owner: issue #2121 — state: owned — note: app-review family
- `type|audiobook` — owner: issue #2118 — state: owned — note: video family
- `type|course` — owner: issue #2118 — state: owned — note: video family
- `type|cro_audit` — owner: issue #2119 — state: owned — note: audit family
- `type|demo_video` — owner: issue #2118 — state: owned — note: video family
- `type|generic` — owner: issue #2118 — state: owned — note: video family
- `type|growth_bundle` — owner: issue #2119 — state: owned — note: audit family
- `type|lesson` — owner: issue #2118 — state: owned — note: video family
- `type|marketing_scorecard` — owner: issue #2119 — state: owned — note: audit family
- `type|promo` — owner: issue #2118 — state: owned — note: video family
- `type|seo_audit` — owner: issue #2119 — state: owned — note: audit family
- `type|showcase` — owner: issue #2118 — state: owned — note: video family
- `type|web_design` — owner: issue #2120 — state: owned — note: design family
- `type|web_design_v2` — owner: issue #2120 — state: owned — note: design family
- `type|website_review` — owner: issue #2119 — state: owned — note: audit family

### 10.2 Stages (140 rows)

- `stage|action_reel|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|action_reel|footage_probe` — owner: issue #2477 (U1) — state: owned
- `stage|action_reel|shot_analysis` — owner: issue #2477 (U1) — state: owned
- `stage|action_reel|segment_select` — owner: issue #2477 (U1) — state: owned
- `stage|action_reel|music_select` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|action_reel|cut_plan` — owner: issue #2477 (U1) — state: owned
- `stage|action_reel|graphics_design` — owner: issue #2477 (U1) — state: owned
- `stage|action_reel|narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|action_reel|compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|action_reel|render_manifest` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|app_review|app_inspect` — owner: issue #2409 — state: owned — note: app-inspection unit
- `stage|app_review|app_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|app_review|app_review_script` — owner: issue #2477 (U1) — state: owned
- `stage|app_review|app_review_record` — owner: issue #2477 (U1) — state: owned
- `stage|app_review|app_review_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|app_review|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle
- `stage|audiobook|audiobook_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|audiobook|audiobook_plan` — owner: issue #2477 (U1) — state: owned
- `stage|audiobook|audiobook_segment` — owner: issue #2477 (U1) — state: owned
- `stage|audiobook|audiobook_cast` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|audiobook|audiobook_direct` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|audiobook|audiobook_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|audiobook|audiobook_qa` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|audiobook|audiobook_stitch` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|course|course_outline` — owner: issue #2477 (U1) — state: owned
- `stage|course|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|course|media_discovery` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|course|course_compile_lessons` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|course|course_stitch` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|course|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle
- `stage|course|ai_image_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|course|course_thumbnail` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|cro_audit|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|cro_audit|cro_audit_scan` — owner: issue #2477 (U1) — state: owned
- `stage|cro_audit|cro_audit_script` — owner: issue #2477 (U1) — state: owned
- `stage|cro_audit|cro_audit_slides` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|cro_audit|cro_audit_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|cro_audit|cro_audit_record` — owner: issue #2477 (U1) — state: owned
- `stage|cro_audit|cro_audit_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|demo_video|demo_video_gen` — owner: issue #2477 (U1) — state: owned
- `stage|demo_video|script_doctor` — owner: issue #2477 (U1) — state: owned
- `stage|demo_video|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|demo_video|claim_finish` — owner: issue #2477 (U1) — state: owned
- `stage|demo_video|retention_plan` — owner: issue #2477 (U1) — state: owned
- `stage|demo_video|reconcile_timeline` — owner: issue #2477 (U1) — state: owned
- `stage|demo_video|voice_director` — owner: issue #2416 — state: owned — note: verbatim/voice direction unit
- `stage|demo_video|demo_video_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|demo_video|demo_video_record` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|demo_video|demo_video_footage_direction` — owner: issue #2477 (U1) — state: owned
- `stage|demo_video|demo_video_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|demo_video|demo_video_footage_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|demo_video|demo_video_encode_master` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|demo_video|final_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|demo_video|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle
- `stage|demo_video|render_manifest` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|generic|brief_intake` — owner: issue #2477 (U1) — state: owned
- `stage|generic|script_draft` — owner: issue #2477 (U1) — state: owned
- `stage|generic|storyboard_draft` — owner: issue #2433 — state: owned — note: storyboard unit
- `stage|generic|narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|generic|video_render` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|generic|ai_image_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|generic|ai_video_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|generic|motion_graphics_gen` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|generic|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|generic|media_discovery` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|growth_bundle|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle
- `stage|lesson|lesson_script` — owner: issue #2477 (U1) — state: owned
- `stage|lesson|lesson_slides` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|lesson|lesson_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|lesson|ai_image_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|lesson|lesson_record` — owner: issue #2477 (U1) — state: owned
- `stage|lesson|lesson_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|lesson|ai_video_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|lesson|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|lesson|media_discovery` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|marketing_scorecard|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|marketing_scorecard|marketing_scorecard_scan` — owner: issue #2477 (U1) — state: owned
- `stage|promo|promo_analyze` — owner: issue #2477 (U1) — state: owned
- `stage|promo|promo_script` — owner: issue #2477 (U1) — state: owned
- `stage|promo|promo_storyboard` — owner: issue #2433 — state: owned — note: storyboard unit
- `stage|promo|promo_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|promo|promo_render` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|promo|promo_footage_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|promo|promo_review` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|promo|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle
- `stage|promo|promo_image_prompts` — owner: issue #2477 (U1) — state: owned
- `stage|promo|ai_image_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|promo|promo_visual_director` — owner: issue #2477 (U1) — state: owned
- `stage|promo|promo_slides` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|promo|promo_footage_direction` — owner: issue #2477 (U1) — state: owned
- `stage|promo|promo_sound_director` — owner: issue #2477 (U1) — state: owned
- `stage|promo|promo_html` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|promo|ai_video_gen` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|promo|promo_motion_brief` — owner: issue #2477 (U1) — state: owned
- `stage|promo|motion_graphics_gen` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|promo|site_capture` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|promo|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|promo|media_discovery` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|seo_audit|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|seo_audit|seo_audit_scan` — owner: issue #2477 (U1) — state: owned
- `stage|seo_audit|seo_audit_script` — owner: issue #2477 (U1) — state: owned
- `stage|seo_audit|seo_audit_slides` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|seo_audit|seo_audit_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|seo_audit|seo_audit_record` — owner: issue #2477 (U1) — state: owned
- `stage|seo_audit|seo_audit_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|showcase|demo_video_gen` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|script_doctor` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|showcase|claim_finish` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|retention_plan` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|reconcile_timeline` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|voice_director` — owner: issue #2416 — state: owned — note: verbatim/voice direction unit
- `stage|showcase|demo_video_narrate` — owner: issue #2480 (U4) — state: owned — note: narration/audio
- `stage|showcase|demo_video_record` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|showcase|showcase_slides` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|showcase|demo_video_sound_director` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|demo_video_footage_direction` — owner: issue #2477 (U1) — state: owned
- `stage|showcase|demo_video_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|showcase|demo_video_footage_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|showcase|demo_video_encode_master` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|showcase|final_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|showcase|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle
- `stage|showcase|render_manifest` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|web_design|web_design` — owner: issue #2120 — state: owned — note: design family
- `stage|web_design_v2|brand_extract` — owner: issue #2435 — state: owned — note: brand unit
- `stage|web_design_v2|design` — owner: issue #2120 — state: owned — note: design family
- `stage|web_design_v2|verify` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|web_design_v2|assemble` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|website_review|website_critique` — owner: issue #2481 (U5) — state: owned — note: critique/QA
- `stage|website_review|website_redesign` — owner: issue #2120 — state: owned — note: design family
- `stage|website_review|website_review_script` — owner: issue #2477 (U1) — state: owned
- `stage|website_review|website_review_record` — owner: issue #2477 (U1) — state: owned
- `stage|website_review|site_capture` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|website_review|source_ingest` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|website_review|media_discovery` — owner: issue #2478 (U2) — state: owned — note: capture/ingest/assets
- `stage|website_review|website_review_visual_director` — owner: issue #2477 (U1) — state: owned
- `stage|website_review|website_review_slide_plan` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|website_review|website_review_slides` — owner: issue #2479 (U3) — state: owned — note: slides/motion
- `stage|website_review|website_review_compile` — owner: issue #2482 (U6) — state: owned — note: compile/render
- `stage|website_review|growth_bundle` — owner: issue #2483 (U7) — state: owned — note: growth bundle

### 10.3 Clients (41 rows)

- `client|ai_content_generation_client` — owner: issue #1725 — state: owned — note: M5T catalogue client
- `client|analysis_scorecard_client` — owner: issue #2119 — state: owned — note: audit scorecard capability; audits family
- `client|app_inspector_client` — owner: issue #2409 — state: owned — note: app inspection
- `client|base` — owner: drop DR-07 — state: dropped — note: shared Python client library dissolved into conveyor crates (DR-07)
- `client|bdd_playwright_client` — owner: issue #1725 — state: owned — note: M5T catalogue tool client
- `client|billing_client` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); conveyor billing.* is native
- `client|brand_extractor_client` — owner: issue #2435 — state: owned — note: brand capability
- `client|critique_client` — owner: issue #2436 — state: owned — note: critique capability
- `client|design_client` — owner: issue #2120 — state: owned — note: design family; produce.redesign carries the capability
- `client|downstream_credential` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); credential resolution is native
- `client|frontend_test_runner_client` — owner: issue #1725 — state: owned — note: M5T catalogue tool client
- `client|gpu_busy` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); no orchestrator-local GPU lease is carried
- `client|identity_inviter` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); tenancy is native
- `client|keycloak_admin` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); identity is native
- `client|licenses_client` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); licences.get is native
- `client|media_discovery_client` — owner: issue #2110 — state: owned — note: media capability
- `client|ocr_client` — owner: issue #2484 (U8) — state: owned — note: the named analyse.ocr consumer unit (#2484); the legacy OCR tool client
- `client|schemas.ai_content_generation` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.analysis_scorecard` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.app_inspector` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.bdd_playwright` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.brand_extractor` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.critique` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.design` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.keycloak` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.licenses` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.media_discovery` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.slide_service` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.transcription_worker` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.tts` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.tts_gateway` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|schemas.video_analyzer` — owner: drop DR-07 — state: dropped — note: shared Python schema module dissolved into conveyor crates (DR-07)
- `client|service_auth` — owner: drop DR-07 — state: dropped — note: shared Python client library (DR-07); service auth is native
- `client|slide_service_client` — owner: issue #1725 — state: owned — note: M5T catalogue client
- `client|transcription_worker_client` — owner: issue #2110 — state: owned — note: media transcription capability
- `client|tts_client` — owner: issue #1725 — state: owned — note: M5T catalogue client
- `client|tts_gateway_client` — owner: issue #1725 — state: owned — note: M5T catalogue client
- `client|video_analyzer_client` — owner: issue #2110 — state: owned — note: media analysis capability
- `client|video_compile` — owner: issue #2110 — state: owned — note: media compile capability
- `client|video_production_client` — owner: issue #2110 — state: owned — note: media production capability
- `client|youtube_upload_client` — owner: issue #2442 — state: owned — note: youtube capability

### 10.4 API routes (44 rows)

- `route|src/api/routes/admin.py` — owner: drop DR-08 — state: dropped — note: native administration route of the orchestrator API (DR-08)
- `route|src/api/routes/annotations.py` — owner: issue #2417 — state: owned — note: review inbox/annotations unit
- `route|src/api/routes/artifact_proxy.py` — owner: drop DR-08 — state: dropped — note: orchestrator run-store artifact serving (DR-08)
- `route|src/api/routes/audit.py` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08)
- `route|src/api/routes/auth.py` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08); identity is native
- `route|src/api/routes/blueprints.py` — owner: issue #2118 — state: owned — note: video family blueprints
- `route|src/api/routes/brand.py` — owner: issue #2435 — state: owned — note: brand capability
- `route|src/api/routes/critique.py` — owner: issue #2436 — state: owned — note: critique capability
- `route|src/api/routes/deliverables.py` — owner: issue #2439 — state: owned — note: projects/deliverables capability
- `route|src/api/routes/fixes.py` — owner: issue #2416 — state: owned — note: verbatim/fixes unit
- `route|src/api/routes/health.py` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08)
- `route|src/api/routes/internal_provider_slots.py` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08)
- `route|src/api/routes/media.py` — owner: issue #2110 — state: owned — note: media capability
- `route|src/api/routes/media_understanding.py` — owner: issue #2110 — state: owned — note: media analysis/transcription capability
- `route|src/api/routes/music.py` — owner: issue #2434 — state: owned — note: music capability
- `route|src/api/routes/projects.py` — owner: issue #2439 — state: owned — note: projects/deliverables capability
- `route|src/api/routes/provider_requirements.py` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08)
- `route|src/api/routes/redesign.py` — owner: issue #2120 — state: owned — note: design family; produce.redesign carries the capability
- `route|src/api/routes/review_inbox.py` — owner: issue #2417 — state: owned — note: review inbox/annotations unit
- `route|src/api/routes/runs/events.py` — owner: drop DR-08 — state: dropped — note: orchestrator run store events (DR-08)
- `route|src/api/routes/runs/lifecycle.py` — owner: drop DR-08 — state: dropped — note: orchestrator run store lifecycle (DR-08)
- `route|src/api/routes/runs/read.py` — owner: drop DR-08 — state: dropped — note: orchestrator run store read (DR-08)
- `route|src/api/routes/runs/stages.py` — owner: issue #2417 — state: owned — note: stage annotations/elements/restamp belong to the annotation surface; run-store outputs are native
- `route|src/api/routes/runs/usage.py` — owner: drop DR-08 — state: dropped — note: orchestrator usage route (DR-08); usage capture is native
- `route|src/api/routes/service_lab.py` — owner: issue #1725 — state: owned — note: M5T catalogue service lab
- `route|src/api/routes/signup_approvals.py` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08)
- `route|src/api/routes/storyboard.py` — owner: issue #2433 — state: owned — note: storyboard unit
- `route|src/api/routes/tenancy/api_keys.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/audit.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/connections.py` — owner: drop DR-08 — state: dropped — note: native provider-connection administration (DR-08)
- `route|src/api/routes/tenancy/defaults.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/invites.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/limits.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/me.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/members.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/music.py` — owner: issue #2434 — state: owned — note: music library capability
- `route|src/api/routes/tenancy/offboarding.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/partner.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tenancy/tenant.py` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `route|src/api/routes/tts.py` — owner: issue #1725 — state: owned — note: M5T catalogue speech client
- `route|src/api/routes/uploads.py` — owner: issue #2478 (U2) — state: owned — note: content ingest surface
- `route|src/api/routes/uploads_video.py` — owner: issue #2478 (U2) — state: owned — note: video-source ingest surface
- `route|src/api/routes/verbatim.py` — owner: issue #2416 — state: owned — note: verbatim/fixes unit
- `route|src/api/routes/youtube.py` — owner: issue #2442 — state: owned — note: youtube capability

### 10.5 Frontend surfaces (28 rows)

- `ui|/active-runs` — owner: drop DR-08 — state: dropped — note: orchestrator run store read (DR-08)
- `ui|/admin/onboarding` — owner: drop DR-08 — state: dropped — note: native administration route of the orchestrator API (DR-08)
- `ui|/audit` — owner: drop DR-08 — state: dropped — note: native administration route (DR-08)
- `ui|/provision` — owner: drop DR-08 — state: dropped — note: native administration route of the orchestrator API (DR-08)
- `ui|/request-audit` — owner: drop DR-08 — state: dropped — note: native administration route of the orchestrator API (DR-08)
- `ui|/tenants` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/admin` — owner: drop DR-08 — state: dropped — note: native administration route of the orchestrator API (DR-08)
- `ui|/api-keys` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/members` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/providers` — owner: drop DR-08 — state: dropped — note: native provider-connection administration (DR-08)
- `ui|/services/[slot]` — owner: issue #1725 — state: owned — note: M5T catalogue service lab
- `ui|/usage` — owner: drop DR-08 — state: dropped — note: orchestrator usage route (DR-08); usage capture is native
- `ui|/workspace-audit` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/` — owner: drop DR-01 — state: dropped — note: Studio SPA root; the SPA is not a target (DR-01)
- `ui|/critique` — owner: issue #2436 — state: owned — note: critique capability
- `ui|/critique/[id]` — owner: issue #2436 — state: owned — note: critique capability
- `ui|/invite/accept` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/license-upgrade` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/music` — owner: issue #2434 — state: owned — note: music capability
- `ui|/no-workspace` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)
- `ui|/projects` — owner: issue #2439 — state: owned — note: projects/deliverables capability
- `ui|/projects/[pid]` — owner: issue #2439 — state: owned — note: projects/deliverables capability
- `ui|/projects/[pid]/deliverables/[did]` — owner: issue #2439 — state: owned — note: projects/deliverables capability
- `ui|/projects/[pid]/runs/[id]` — owner: drop DR-08 — state: dropped — note: orchestrator run store read (DR-08)
- `ui|/projects/[pid]/runs/[id]/stages/[stage]` — owner: issue #2417 — state: owned — note: stage annotations/elements/restamp belong to the annotation surface; run-store outputs are native
- `ui|/projects/[pid]/runs/[id]/studio` — owner: drop DR-01 — state: dropped — note: Studio SPA; not a target (DR-01)
- `ui|/projects/new` — owner: issue #2439 — state: owned — note: projects/deliverables capability
- `ui|/settings` — owner: drop DR-08 — state: dropped — note: native tenancy administration (DR-08)

### 10.6 QA loops (6 rows)

- `qa|evaluation/models` — owner: issue #2481 (U5) — state: owned — note: QA loops
- `qa|evaluation/rubrics/_kernel` — owner: issue #2481 (U5) — state: owned — note: QA loops
- `qa|evaluation/rubrics/_text` — owner: issue #2481 (U5) — state: owned — note: QA loops
- `qa|evaluation/rubrics/script_craft` — owner: issue #2481 (U5) — state: owned — note: QA loops
- `qa|evaluation/scoring` — owner: issue #2481 (U5) — state: owned — note: QA loops
- `qa|stages/audiobook/qa` — owner: issue #2481 (U5) — state: owned — note: QA loops

### 10.7 End-to-end variants (50 rows)

- `variant|action_reel_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|app_review_happy_path` — owner: issue #2121 — state: owned — note: app-review family
- `variant|audiobook_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|course_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|cro_audit_happy_path` — owner: issue #2119 — state: owned — note: audit family
- `variant|demo_video_calibration` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_captions_only` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_claim_finish` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_footage_relief` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_full_chain` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_full_chain_todomvc` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_gen_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|demo_video_relief` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|dual_run_frame_md5` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|generic_full_chain` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|growth_bundle_happy` — owner: issue #2119 — state: owned — note: audit family
- `variant|happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|icp_from_url_happy` — owner: issue #2435 — state: owned — note: ICP/brand
- `variant|icp_from_url_no_token` — owner: issue #2435 — state: owned — note: ICP/brand
- `variant|lesson_motion_slides_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|lesson_two_voice_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|marketing_scorecard_happy_path` — owner: issue #2119 — state: owned — note: audit family
- `variant|matrix` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|motion_graphics_gen_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|multi_source_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|offline_smoke` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|panel_image_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|promo_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|promo_resolution_2k_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|promo_shotlist_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|promo_shotlist_url_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|promo_title_card_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|score_artifact_happy` — owner: issue #2436 — state: owned — note: score/critique
- `variant|score_artifact_no_token` — owner: issue #2436 — state: owned — note: score/critique
- `variant|score_delta_happy` — owner: issue #2436 — state: owned — note: score/critique
- `variant|seo_audit_happy_path` — owner: issue #2119 — state: owned — note: audit family
- `variant|service_lab_image_generate` — owner: issue #2441 — state: owned — note: service lab
- `variant|service_lab_ocr_extract` — owner: issue #2441 — state: owned — note: service lab
- `variant|service_lab_video_generate` — owner: issue #2441 — state: owned — note: service lab
- `variant|service_lab_vlm_unavailable` — owner: issue #2441 — state: owned — note: service lab
- `variant|showcase_bed_tail_jazz` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|showcase_happy_path` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|showcase_relief_overrun` — owner: issue #2118 — state: owned — note: video/generic family
- `variant|storyboard_merge` — owner: issue #2433 — state: owned — note: storyboard
- `variant|tenant_isolation` — owner: drop DR-08 — state: dropped — note: tenant isolation is native conveyor tenancy; the orchestrator test variant is not carried (DR-08)
- `variant|web_design_happy_path` — owner: issue #2120 — state: owned — note: design family
- `variant|web_design_v2_happy_path` — owner: issue #2120 — state: owned — note: design family
- `variant|website_review_50s` — owner: issue #2119 — state: owned — note: audit family
- `variant|website_review_happy_path` — owner: issue #2119 — state: owned — note: audit family
- `variant|website_review_variants_happy_path` — owner: issue #2119 — state: owned — note: audit family

<!-- coverage-catalogue:end -->
