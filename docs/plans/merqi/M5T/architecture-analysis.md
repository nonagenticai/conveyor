---
document: merqi/M5T/architecture-analysis
version: 1
status: draft
project: M5T
category: architecture-analysis
phase: B
plateau: HLD + capability
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5T — architecture analysis

Status: analysis. Every measurement below was taken in the lane worktree on the M5T base
(`origin/main@d8bb574bb`, 2026-12-06) plus the claim commit `0870b1ef2`. Repository facts cite
`path:symbol`; facts outside the repository name the capability, never a private host. The design
this analysis supports is `tool-estate-spec.md`; the decision record is `adr-register.md`.

## Current state

M5T addresses one gap: the conveyor registers content tools as actions, but the estate has no
per-tenant destination or credential for any service except inference, and the sixteen blueprints
still name twenty phases that no registered action satisfies. The table is the measured current
state; each row is a seam the design must move.

| Seam | Measurement at the baseline |
|---|---|
| Action registry | 714 actions = 684 internal + 30 external (`crates/actions/tests/registry.rs:165-166,1018`); the count is frozen by tests and moves with every new action |
| Content actions that exist | `produce.script` (internal transport, sends no credential today), `produce.speech` (external tts, 1,200 s), `media.transcribe` (external asr, 600 s), `media.generate_image` (external image_gen, 1,200 s), twelve `media.*` executor actions, six `analyse.*`, `decks.render`, eight `youtube.*` (`crates/actions/src/produce/mod.rs`, `crates/actions/src/integrations/audio.rs`, `crates/actions/src/integrations/imagegen.rs`, `crates/actions/src/media.rs`, `crates/actions/src/analysis/`, `crates/actions/src/deck.rs`, `crates/actions/src/youtube.rs`) |
| Blueprints | sixteen blueprints as data (`crates/produce/src/manifest.rs`, `crates/produce/blueprints/`) with 20 unresolved phase rows (`crates/produce/blueprints/unresolved.json`) naming `produce.brief`, `produce.asset`, `produce.storyboard`, `produce.redesign`, `produce.deliver`, `analyse.inspect`, `analyse.assess` and `analyse.extract_frames` |
| Per-tenant endpoint | inference only at the baseline: `migrations/0043_tenant_inference_endpoint.sql` (+ `0157_tenant_service_endpoint.sql`, `0158_drop_tenant_inference_view.sql`), `crates/store/src/tenant_service_endpoint.rs` (was `tenant_inference.rs`), `crates/actions/src/service_endpoint/mod.rs` (was `inference/endpoint.rs`), `invoke::tenant_service_url`; no other service had a tenant row at the baseline, and the credential order is now generalised by `service_endpoint.*` |
| Toolkit binding | `seed/toolkits/*.json` and `crates/actions/src/toolkits/` bind service keys (speech→tts, transcription→asr, image_gen, webscraper, media_discovery, lean4, retrieval→strata_rag, coding, scientific); no per-tenant URL field exists |
| Transports | twelve allowlisted transport files (`crates/api/tests/externals_declared.rs`); `scripts/check-egress.py` refuses `reqwest::` anywhere else |
| Credential gap | `produce.script` reaches the inference service without a credential; the tenant token and the action secret are not yet ordered for any service |
| Migrations | baseline head 0143 (141 files); the S14 renumber (CR-M5T-006) brings main to 0155 and M5T's migrations to 0156/0157 (154 files) |
| Video | provider submission/status mappings exist (Kling/Runway/Veo/Seedance/Sora; WAN local with no HTTP) in `crates/analysis/src/providers/mod.rs:14-55,83-127`, with no credential and no transport; measured 2026-12-06: no video process, listener or route exists on any serving host |
| Public platform routes | `/image-gen/` is exposed and bound to the `conveyor` app; `/tts/` and `/asr/` have no forward rule and their licence tuples bind other apps; there is no video route |
| Settings surface | the web settings page covers the inference endpoint only |
| Programme registration | M5T is tranche 15, parent #1290, unit #1725; the frozen programme counts 54/55/53 move to 55/56/54 when the seed row lands |

The reusability finding measured in the legacy production layer: 46 stage files implement 9
distinct operations (`narrate` ×9, `compile` ×8, `slides` ×7, `script` ×7, `record` ×7, `scan`
×3, `critique` ×2, `stitch` ×2, `thumbnail` ×1). The design therefore reuses the action substrate
and the executor, adds one action per primitive, and keeps blueprint content in the blueprint data
(`docs/plans/05-W2V-ABSORPTION.md` §3; `tool-estate-spec.md` §1).

The reuse decisions that follow:

| Candidate | Decision |
|---|---|
| action substrate, registry and the mirror set | reuse unchanged; every new action carries its mirrors in one commit |
| sixteen blueprints and the manifest | reuse; reconcile the 20 unresolved rows |
| twelve `media.*` executor actions | reuse; new producer actions enqueue existing executor kinds |
| `produce.script`, `produce.speech`, `media.transcribe`, `media.generate_image` | reuse; fix only `produce.script`'s credential |
| analysis library and six `analyse.*` | reuse; add `analyse.inspect`, `analyse.assess`, `analyse.extract_frames` |
| `decks.render` and eight `youtube.*` | reuse unchanged |
| inference-only tenant endpoint | generalise to `(tenant, service)` with a rolling expand/contract |
| inference-only settings page | replace with `/settings/services` |
| video | build one named submit/poll transport; no local service |
| new crate, vendor SDK, Python service, external repository | refused (Layout A; ADR 0007) |
| second secret store, dual-write | refused |

## Options considered

### Crate layout

| Option | Shape | Cost | Verdict |
|---|---|---|---|
| **A — no new crate (recommended)** | external declarations in `crates/actions/src/integrations/` (`video.rs` the one new named transport); compose logic as pure modules in `crates/produce` (the `script.rs` pattern); executor unchanged | one new transport file; existing reqwest/serde only | **chosen** — smallest diff, reuses the allowlist and the registry, ADR 0007 holds |
| B — a new `crates/content-tools` crate | splits the action families into a new crate with its own dependency set | a second home for actions, a new dependency surface, the registry and mirror set touched twice | rejected — forks the surface the design is supposed to reuse |
| C — an external Python service | a separate service owning compose and provider calls | new runtime, deploy, auth and secret store; a second scheduler | rejected — violates D2, ADR 0007 and the one-service boundary |

### Tenant endpoint registry

| Option | Shape | Cost | Verdict |
|---|---|---|---|
| **A — generic `tenant_service_endpoint` with expand/contract (recommended)** | one row per `(tenant, service)`; migrations 0157 expand (copy inference rows, compatibility view) and 0157 contract; one sealed-token path reused | two migrations; a rolling window with a compatibility view | **chosen** — generalises the proven inference precedent without a second store |
| B — add a URL field to each toolkit | destination stored with the toolkit binding | a write on a data file that is not tenant-scoped; credentials have no home | rejected — wrong ownership boundary and no RLS story |
| C — one table per service | `tenant_tts_endpoint`, `tenant_asr_endpoint`, and so on | five tables, five stores, five policies, count drift | rejected — the generic table is the same shape with one policy |

### Credential storage

| Option | Shape | Cost | Verdict |
|---|---|---|---|
| **A — the existing sealed `<service>.token` path (recommended)** | tenant token sealed through the existing secrets machinery; the licence JSON envelope is unwrapped by the engine | no new store; the write-only discipline already exists | **chosen** — one owner for secrets, the deletion path reused |
| B — a second secret table or column | credential stored beside the endpoint row | a second store, a second deletion path, a second leak surface | rejected |

### Video

| Option | Shape | Cost | Verdict |
|---|---|---|---|
| **A — one named submit/poll transport, tenant-supplied endpoint, local stub test (recommended)** | `media.generate_video` in `crates/actions/src/integrations/video.rs`; submit → poll → result; tenant URL plus sealed token; live leg blocked | one transport; a stub; no serving cost | **chosen** — the only option that is honest about the measured estate |
| B — reuse the External handler | a single POST to the provider | cannot poll; a submit-only call cannot return an artefact | rejected by the measured provider shapes |
| C — deploy a local video service | stand up a video model server | GPU capacity that does not exist; a new service and route | rejected — measured: no video service anywhere; D7's exclusion stands except for the tenant endpoint |

## Risks

The architecture-shaping risks and their revealing checks; `registers.md` carries owners,
appetite and review points.

| Risk | What breaks | Check |
|---|---|---|
| the `/tts/` and `/asr/` tuple widening grants speech compute to every `conveyor` licence | licence isolation weakens | short-expiry metered token; incumbents stay primary; the metrics denies stay first |
| path-bound metering bills speech and transcription as conveyor | cost attribution is wrong | recorded as a v1 accepted deviation; per-service metering is a follow-on decision |
| ext_authz revocation is slow | a revoked licence still reaches the model | short expiry; the host's licence gate is the second check |
| the edge's ~100 s first-byte cap | long synthesis or transcription fails at the edge while working locally | the direct internal path for long calls; the edge exposes health and short calls; the verified path is in the spec |
| rolling migration 0157/0158 | a dual-write or an early drop breaks the rollout window | compatibility view for the window only; migration ledger and `--check-lock` |
| mirror drift on a new action | OpenAPI/MCP/manifest/lock/design-data red late | all mirrors in the same commit; registry count/name, parity and served-spec lock tests |
| the video stub is read as a live capability | a contract test is reported as an end-to-end proof | the test names the stub; the live leg is recorded blocked in the contract and the compliance review |
| secret leakage | a token in a response, log or event | `get` returns `credential_present` only; the outbox event carries no credential; a test asserts the value never appears |
| one action, two destinations | metering and credential choice become ambiguous | one catalogue row = one destination; `produce.asset` splits |
| a blueprint gap is hidden as complete | a silent omit reads as v1 parity | `unresolved.json` empty, or every remaining row explicit out-of-v1 with an owner decision |
| M2 is short-circuited | M5A–M5C flows get built on M5T before the contract | M5T's acceptance names tools and credentials only; M5A–M5C remain gated by M2 (D8) |
| private references reach a public repository | the no-private-refs gate reds | `scripts/ci/no-private-refs.sh`; service keys, environment variables and verified public routes only |

## Dependency map

The parts are serial because every action slice moves the same registry, count and lock files.
The external dependencies sit beside the sequence and are never absorbed into the conveyor diff.

| Node | Depends on | Why |
|---|---|---|
| P1 decisions and ADR register | S0 claim and contract | the unit and the decision record come first |
| P2 design set | P1 | the design cites the governing decisions |
| P3 governance and contract request | P2 | the delivery contract commits to the design |
| P4 registration | P3 | the project registers against the approved baseline |
| P5 platform exposure and licences | the external platform change | the routes and the mint must exist before a live proof |
| P6 registry substrate | P5; migrations head 0149 | the tenant row and the token need a destination to resolve to |
| P7 production core and delivery tools | P6 | every action resolves a destination and a credential through the registry |
| P8 video, analysis and blueprint closure | P7 | the video transport and the analysis actions complete the catalogue |
| P9 live proof, gates, PR | P5–P8 | the proof table is the accumulation of every part |

External dependencies: the platform prerequisite (licence tuples plus ingress forward rules and
the route registry, in two estate repositories or owner-applied); the conveyor-tenant licence
mint; the Board/owner signature on the delivery contract; and M2, which gates M5A–M5C but not
M5T. The design gate cannot open until the delivery contract is live (#395).

## Decisions

| Reference | Decision | Effect on this analysis |
|---|---|---|
| D2 (M0) | every content job is a conveyor project; tools are actions; blueprints are data; procedures and knowledge are rows | the design adds actions, never an orchestrator |
| D10 (owner, 2026-12-06) | build the tool estate now as a full SAFe project; video and website in v1; per-tenant service credentials | authorises the implementation and this project; supersedes D6 in part for M5T only |
| D6 (M0) | design-first; no implementation before M2 | stands for M5A–M5C; superseded for M5T by D10 |
| D7 (M0) | video/render out of v1 | amended in part: `video_gen` is registrable and `media.generate_video` is a named transport; the render live leg stays gated |
| D8 (M0) | three content projects | M5A–M5C consume M5T and remain gated by M2 |
| D9 (M0) | budget | no token-spend KPI; the session/CI budget is the cost baseline |
| ADR 0007 | model servers stay remote HTTP hosts; conveyor owns the client and compose code | Layout A; no model runtime in this repository |
| M5T-ADR-001/002/003 | Layout A; platform URLs and conveyor-tenant licences; video via external providers | recorded in `adr-register.md` |

## Artefacts

- Brief: `../M0/briefs/M5T-content-tool-estate.md`
- Inception analysis: [inception-analysis.md](inception-analysis.md)
- Architecture design: [tool-estate-spec.md](tool-estate-spec.md)
- ADR register: [adr-register.md](adr-register.md)
- Typed artefacts: `docs/architecture/m5t/manifest.json`,
  `docs/architecture/m5t/models/m5t-component-estate.uml.json`,
  `docs/architecture/m5t/models/m5t-tenant-endpoint-resolution.uml.json`,
  `docs/architecture/m5t/artefacts/application_communication.json`,
  `docs/architecture/m5t/artefacts/process_application_realization.json`
- Statement of architecture work: [statement-of-architecture-work.md](statement-of-architecture-work.md)
- Delivery contract request: [delivery-contract.md](delivery-contract.md)
- Compliance review: [compliance-review.md](compliance-review.md)
- WBS, baseline, registers and change control: [wbs.md](wbs.md), [baseline.md](baseline.md),
  [registers.md](registers.md), [change-control.md](change-control.md)
- Unit: #1725; programme parent #1290
