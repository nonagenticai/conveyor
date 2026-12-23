---
document: merqi/M5T/inception-analysis
version: 1
status: draft
project: M5T
category: inception-analysis
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5T — Inception analysis

## Current state

Measured 2026-12-06 in the lane worktree at `origin/main@d8bb574bb` plus the claim commit
`0870b1ef2`. Repository facts cite `path:symbol`; facts outside the repository name the capability,
never a private host.

| Seam | Measurement |
|---|---|
| Action registry | **714 actions = 684 internal + 30 external** (`crates/actions/tests/registry.rs:165-166,1018`). The count is frozen; every new action moves the registry test, the OpenAPI/MCP manifests, the served-spec lock and the design data together. |
| Existing content actions | `produce.script` (internal transport; **sends no credential today**) and `produce.speech` (external tts, 1,200 s) in `crates/actions/src/produce/mod.rs` and `crates/actions/src/integrations/audio.rs`; `media.transcribe` (external asr, 600 s) and `media.generate_image` (external image_gen, 1,200 s) in `crates/actions/src/integrations/audio.rs` and `imagegen.rs`; twelve `media.*` executor actions in `crates/actions/src/media.rs`; six `analyse.*` under `crates/actions/src/analysis/`; `decks.render` in `crates/actions/src/deck.rs`; eight `youtube.*` in `crates/actions/src/youtube.rs`. |
| Blueprints | sixteen blueprints as data (`crates/produce/src/manifest.rs`, `crates/produce/blueprints/`) with **20 unresolved phase rows** (`crates/produce/blueprints/unresolved.json`) naming `produce.brief`, `produce.asset`, `produce.storyboard`, `produce.redesign`, `produce.deliver`, `analyse.inspect`, `analyse.assess` and `analyse.extract_frames`. |
| Migrations | head **0143** (141 files) in `migrations/`. The per-tenant endpoint precedent is `migrations/0043_tenant_inference_endpoint.sql`. |
| Tenant endpoint precedent | at the baseline the inference-only store (`tenant_inference.rs`) stored an inference destination only and the inference endpoint actions (`inference/endpoint.rs`) were exposed; the resolution helper is `invoke::tenant_service_url` (tenant row → deployment env → unconfigured). Since generalised to `crates/store/src/tenant_service_endpoint.rs` and `crates/actions/src/service_endpoint/mod.rs` (`service_endpoint.*`), with the credential order generalised across the service keys. |
| Toolkit binding | `seed/toolkits/*.json` binds speech→tts, transcription→asr, image_gen→image_gen, webscraper, media_discovery, lean4, retrieval→strata_rag, coding and scientific; `crates/actions/src/toolkits/`; **no per-tenant URL field** exists on any toolkit. |
| Transports | twelve transport files are declared in `crates/api/tests/externals_declared.rs`; `scripts/check-egress.py --check` is the repository gate; every other actions file must contain no `reqwest::`. |
| Video | provider submission/status shapes exist (Kling, Runway, Veo, Seedance, Sora; WAN local with no HTTP) in `crates/analysis/src/providers/mod.rs:14-55,83-127`, but hold **no credential and no transport**. Measured 2026-12-06: no Flux/WAN/LTX/ComfyUI or any video service exists on a serving host; the only image service is `image_gen`. |
| Public platform routes | `/image-gen/` is exposed and bound to app `conveyor`; the host does not check auth; `POST /v1/images/generations` is the verified shape. **`/tts/` and `/asr/` have no forward rule** and their licence tuples bind other apps. `/vllm/` and `/laya/` are exposed to their apps; **there is no video route**. Verified 2026-12-06 from the live edge and licence configuration. |
| Settings surface | the web settings screen covers the inference endpoint only; there is no per-service destination/credential page. |
| Project registration | M5T is a full SAFe project under tranche 15, parent #1290; the seed and live `development_projects` row register in this lane. The frozen programme counts 54/55/53 move to 55/56/54. |

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/produce/src/manifest.rs`, `crates/produce/blueprints/` | how does a blueprint phase declare its action, and which of the 20 unresolved rows must map to a new action versus an explicit out-of-v1 declaration? |
| `crates/actions/src/produce/mod.rs` (`produce.script`) | how is the internal inference call built, and why does it carry no credential today? |
| `crates/actions/src/integrations/audio.rs`, `imagegen.rs`, `crates/actions/src/media.rs` | which external call shapes, timeouts and credential hooks already exist for speech, transcription, image generation and the twelve executor kinds? |
| `migrations/0043_tenant_inference_endpoint.sql`, `crates/store/src/tenant_service_endpoint.rs` (was `tenant_inference.rs`), `crates/actions/src/service_endpoint/mod.rs` (was `inference/endpoint.rs`), `invoke::tenant_service_url` | what generalises from the inference-only endpoint to every service, and what must stay one row per `(tenant, service)`? |
| `crates/analysis/src/providers/mod.rs:14-55,83-127` | which provider submit/status shapes can `media.generate_video` reuse, and what must the transport add (credential, poll, result)? |
| `crates/analysis/` (`analyse.site`, `analyse.video`, `analyse.content` registered) | which rubric and report logic is reused by `analyse.assess`? |
| `crates/api/tests/externals_declared.rs`, `scripts/check-egress.py` | what is the allowlist procedure for the one new named transport? |
| `seed/toolkits/*.json`, `crates/actions/src/toolkits/`, `seed/tool_provenance.json` | which toolkit service keys must match the registry's service vocabulary, and where is the published provenance row? |
| `docs/plans/05-W2V-ABSORPTION.md` §3 | the 46 stage files / 9 primitives measurement: which single actions cover all nine, and what stays out (the video-publish operation, the site-inspection service)? |
| `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`, `D8-three-content-projects.md`, `D10-m5t-content-tool-estate.md` (decided 2026-12-06) | what is v1, what is out (video/render per D7), the three-project split, and the D6 supersession for M5T? |
| The licences service (the only mint; app `conveyor` exists) | how is a tenant token obtained and sealed as `<service>.token` without a second mint in conveyor? |
| The public platform edge | what is the prerequisite for `/tts/` and `/asr/`, and why is there no video route? |

## Build vs reuse

| Candidate | Decision | Boundary and reason |
|---|---|---|
| Action substrate, registry and mirror set | **reuse unchanged** | every new action carries declaration + `inventory::submit!`, OpenAPI, MCP, manifest, `served-spec.lock.json`, design data, registry counts/names, parity and tool provenance in one commit; no second registry. |
| Sixteen blueprints and the manifest | **reuse; reconcile** | blueprints are data; the 20 unresolved rows map to the new actions or become an explicit out-of-v1 row; no phase is silently omitted. |
| Twelve `media.*` executor actions (`apps/media`) | **reuse** | `produce.still`, `produce.render` and `analyse.extract_frames` enqueue existing executor kinds instead of re-implementing ffmpeg or browser capture. |
| `produce.script`, `produce.speech`, `media.transcribe`, `media.generate_image` | **reuse; fix `produce.script` only** | the only change is the credential order (tenant sealed token before the action secret); schemas and destinations stand. |
| Analysis library and `analyse.*` | **reuse; add three** | `analyse.inspect` calls the webscraper service, `analyse.assess` is pure over the analysis rubrics, `analyse.extract_frames` enqueues the executor. |
| `decks.render` and eight `youtube.*` | **reuse unchanged** | delivery stays `youtube.*`, separate from `produce.deliver`. |
| Per-tenant endpoint (inference-only) | **generalise** | migrations 0157 expand / 0158 contract after the merged 0156 (renumbered four times: 0144/0145 → 0150/0151 → 0151/0152 → 0156/0157 → 0157/0158 after the 2026-12-09 merge), `crates/store/src/tenant_service_endpoint.rs`, `service_endpoint.get|set|list|delete`, engine resolution **tenant row → `CONVEYOR_EXTERNAL_<SERVICE>_URL` → unconfigured**; rolling with a compatibility view, no dual-write, no second secret store. |
| Web settings | **replace the inference-only screen** | `/settings/services`, one row per registrable service, write-only credential, reset to default, server-supplied platform hint. |
| Video | **build one named transport** | `media.generate_video` (submit → poll → result) in `crates/actions/src/integrations/video.rs`; the External handler is a single POST with no poll. Provider mappings hold no credentials. No local video service exists; the contract test uses a local stub and the live leg is recorded blocked until a provider is designated. No fake pass. |
| New crate, vendor SDK, Python service, external repository | **refused** | Layout A: compose modules live in `crates/produce` (the `script.rs` pattern), the executor stays `apps/media`, only existing reqwest/serde are used; ADR 0007 keeps model servers as remote HTTP hosts and the conveyor owns the client. |
| Commercial multi-provider registry | **refused for v1** | one URL and one token per service per tenant; `tenant_registrable` v1 is inference, tts, asr, image_gen, video_gen and laya; the rest are deployment-only. |
| Second secret store or dual-write | **refused** | the sealed tenant-token path exists; 0157/0158 is a rolling expand/contract with a compatibility view only. |

The licence and contract constraint: the licences service is the only mint, and the platform
prerequisite (public `/tts/` and `/asr/` routes plus the app `conveyor` tuple, and the conveyor-tenant
licence) is a two-repository change outside this lane. It is recorded, not absorbed into the conveyor
diff.

## Risks

| Risk | What breaks if built the obvious way | Revealing check |
|---|---|---|
| Widening the `/tts/` and `/asr/` licence tuples to `conveyor` | every conveyor licence gains speech compute; path-bound metering bills speech as conveyor; ext_authz revocation lags | the prerequisite's own tests, a token-scoped POST returning 200, and the metrics denies kept first |
| The edge's ~100 s first-byte cap | long synthesis or transcription fails at the edge while working locally | the verified call path is recorded in the spec; a bounded long-input contract test |
| Rolling migration 0157/0158 (two replicas plus a `migrate` initContainer) | a dual-write or an early drop breaks the rollout window | the migration ledger and `--check-lock`; the compatibility view exists only for that window |
| New-action mirrors drift | a missing OpenAPI/MCP/manifest/lock/design-data row reds the contract and coverage gates late | registry counts and names, `parity_http_mcp`, served-spec lock, design data and tool provenance move in the same commit |
| The video stub read as a live capability | a contract test is claimed as an end-to-end proof that does not exist | the test names the stub; the live leg is recorded blocked; the acceptance line says so |
| Secret leakage | the URL is ordinary configuration, the token is not | `service_endpoint.get` returns `credential_present` only; the outbox event carries no credential; a test asserts the secret never appears in a response or log |
| One action, two destinations | metering and credential choice become ambiguous | one catalogue row = one destination; `produce.asset` splits into `produce.source_ingest` and `produce.asset_search` |
| A blueprint gap hidden as complete | a silent omit reads as v1 parity | `unresolved.json` empty or every remaining row explicit out-of-v1; the manifest test fails on a nameless phase |
| M2 gate short-circuited | M5A–M5C flows get built on M5T before the contract | M5T's acceptance names tools and credentials only; M5A–M5C remain blocked by M2 (D8) |
| Private references | the repository is public and gated | `scripts/ci/no-private-refs.sh`; service keys, environment variables and verified public routes only |

## Open questions

- The verified `asr` call path through the public edge (gateway rewrite versus direct route) — to be
  recorded in the spec once the prerequisite route exists.
- Which external video provider the owner designates for the live leg; until then the leg is blocked.
- The metering identity for speech and transcription calls made under the conveyor licence
  (path-bound versus token identity).

## Links

- Brief: `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md`
- Unit: #1725; programme parent #1290; related #1513
- Decisions: `D7-content-capability-scope.md`, `D8-three-content-projects.md`,
  `D10-m5t-content-tool-estate.md` (decided 2026-12-06)
- Absorption and inventory: `docs/plans/05-W2V-ABSORPTION.md`,
  `docs/plans/04-TOOL-ESTATE-INVENTORY.md`
- Spec and artefacts: `docs/plans/merqi/M5T/tool-estate-spec.md` (written); `architecture-analysis.md`
  and `statement-of-architecture-work.md` (both written)
- Programme contract: M2, the gate for M5A–M5C
