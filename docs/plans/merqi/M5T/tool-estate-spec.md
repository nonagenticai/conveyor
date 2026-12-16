---
document: merqi/M5T-architecture-design/tool-estate-spec
version: 1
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
lookup (the key is uppercased; underscores, never hyphens).

| Key | What it is | Registrable v1 | Platform hint |
|---|---|---|---|
| `inference` | OpenAI-compatible chat/completions | yes | deployment default; a tenant may register any compatible `/v1` base, `/vllm/v1` being a compatible example |
| `tts` | speech synthesis | yes | `https://api.nonagentic.ai/tts/` |
| `asr` | transcription | yes | `https://api.nonagentic.ai/asr/` |
| `image_gen` | image generation | yes | `https://api.nonagentic.ai/image-gen/` |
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
2. `CONVEYOR_EXTERNAL_<SERVICE>_URL` in the deployment environment;
3. **`unconfigured`** — a visible, typed refusal. There is never a guessable default host.

`source` reports which leg won: `tenant`, `env`, `platform` (a verified platform hint applied as
default) or `unconfigured`. Only verified hints are advertised: `image_gen`, `tts`, `asr` and
`laya` today; `video_gen` advertises none.

**Credential resolution**, highest precedence first:

1. the run's `credential_alias` (the existing run-scoped secret mechanism);
2. the tenant's sealed `<service>.token`;
3. the action's declared `auth` secret (e.g. the licence-token envelope);
4. none, when the action declares the credential optional.

The licence JSON envelope `{token, expires_at, source}` keeps working: the engine unwraps it and
forwards only the token as the bearer. Secrets are write-only end to end — the API returns
`credential_present: true|false` and never the value; the outbox event carries the service and the
source, never the credential. The destination URL is ordinary configuration and may be shown.

## 3. Tool catalogue

One row per action. "Kind" is the declared action kind; "effect" is the intended effect class
(declared exactly at implementation). Timeouts are the measured declarations where one exists;
new actions inherit the bound of the leg they call.

| Action | Kind | Effect | Service / path | Timeout | Blueprint phases | Status |
|---|---|---|---|---|---|---|
| `produce.script` | internal transport | spend | `inference` `/api/chat/completions` | 120 s (own transport; inference actions declare 60 s) | script (7) | exists — credential fix |
| `produce.speech` | external | spend | `tts` `/api/tts/synthesize` | 1,200 s | narration (9) | exists |
| `media.transcribe` | external | spend | `asr` `/v1/audio/transcriptions` (direct) | 600 s | captions | exists |
| `media.generate_image` | external | spend | `image_gen` `/v1/images/generations` | 1,200 s | assets, stills | exists |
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
"fall through to the environment, then `unconfigured`"; the store never invents a host.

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
- `delete` removes the row (reset to env/platform) and removes the sealed `<service>.token`
  through the existing deletion path; it returns the new source.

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
| the image host | the image model server, OpenAI-images dialect, no auth | `image_gen` |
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
catalogue in §3 is the delta; the registry test carries the exact final count.
