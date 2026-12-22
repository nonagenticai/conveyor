---
document: merqi/briefs/M5T-content-tool-estate
version: 1
status: draft
project: M5T
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5T — Content tool estate and per-tenant service credentials

## Outcome

A tenant's content work runs on registered conveyor actions whose destination and credential are
tenant-addressable: creation (text, stills, audio, and video through the tenant's own video
provider), analysis (production QC, campaign performance, audience/market research, website
inspection) and website review/redesign all produce conveyor documents. Every action's destination
resolves **tenant row → deployment default → unconfigured**; a paid call carries the tenant's sealed
credential and no other tenant's; and the sixteen content blueprints load with every phase either
resolved to a registered action or declared explicitly out of v1. The tool code is built now: D10
supersedes D6 in part for M5T only, and M5A–M5C still wait for M2 and the owner's implementation
decision.

> **Amendment 2026-12-10 (owner decision, recorded on #2064).** The blueprint *executor* is built in
> #2064 as `produce.run`: a thin compile-and-start over the existing S13 workflow engine. A
> blueprint's phases become ordered nodes — a phase bound to a published procedure is a
> `procedure` node, every other phase an `action` node — validated by `validate_publish` and
> started by `workflow_runs`; a procedure-bound blueprint requires a card-scoped run. This
> supersedes the M2 gate for that primitive only. The M5A–M5C parameterised flows, their budgets
> and their provider design remain gated by M2 (D8/D10).

## Boundary

**In:** the published tool catalogue (one row per action with kind, effect and service); the
per-tenant service endpoint registry (migrations 0150 expand / 0151 contract after head 0149, the
store module, `service_endpoint.get|set|list|delete`, the engine's resolution and credential order,
and the `/settings/services` surface); the new creation tools (`produce.brief`, `produce.storyboard`,
`produce.still`, `produce.qc`, `produce.deliver`, `produce.redesign`), with the asset phases bound
to the existing `webscraper.scrape_bulk` and `media_discovery.search` (owner decision 2026-12-07,
CR-M5T-004), the analysis tools (`analyse.inspect`, `analyse.assess`, `analyse.extract_frames`) and
`media.generate_video`; the `produce.script` credential fix; blueprint reconciliation to an empty
or explicit out-of-v1 `unresolved.json`; the platform exposure and conveyor-tenant licences as a
prerequisite recorded here but changed in its own repositories; video through external providers,
with a local stub as the contract test and the live leg recorded blocked.

**Out:** the M5A, M5B and M5C flows, which consume M5T and remain gated by M2; `produce.render`,
deferred to the M5V video-editing-studio project (#1749, decision D11); a commercial
multi-provider registry (v1 is one URL and one token per service per tenant); a local video service
(none exists) or a live video claim before a provider is designated; any legacy repository edit or
runtime dependency; external publishing (documents only, D7); a second run store, document store or
secret store; a new crate, vendor SDK or Python service (ADR 0007 holds); private hostnames,
repository slugs or credentials.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/actions/tests/registry.rs:165-166,1018` | what is the frozen action baseline (714 = 684 internal + 30 external), and how do counts and names move per action? |
| `crates/produce/src/manifest.rs` + `crates/produce/blueprints/` + `unresolved.json` | which of the sixteen blueprints' phases already name an action, and which of the twenty unresolved rows remain? |
| `crates/actions/src/produce/mod.rs`, `integrations/audio.rs`, `integrations/imagegen.rs`, `media.rs`, `analysis/`, `deck.rs`, `youtube.rs` | which primitives are reused unchanged: script, speech, transcribe, image generation, the twelve `media.*` executor actions, six `analyse.*`, `decks.render` and eight `youtube.*`? |
| `migrations/0043_tenant_inference_endpoint.sql` + `crates/store/src/tenant_service_endpoint.rs` (was `tenant_inference.rs`) + `crates/actions/src/service_endpoint/mod.rs` (was `inference/endpoint.rs`) + `invoke::tenant_service_url` | what is the per-tenant destination and sealed-token precedent, and exactly what generalises to every service? |
| `crates/actions/src/integrations/` + `crates/api/tests/externals_declared.rs` + `scripts/check-egress.py` | which transport declarations exist, and what does the allowlist require for the one new named video transport? |
| `crates/analysis/src/providers/mod.rs:14-55,83-127` | which provider submission/status shapes exist (Kling, Runway, Veo, Seedance, Sora), and why do they hold no credential or transport? |
| `seed/toolkits/*.json` + `crates/actions/src/toolkits/` + `seed/tool_provenance.json` | which toolkit binds each service, and where is the per-tenant URL absent? |
| `docs/plans/05-W2V-ABSORPTION.md` §3 | what does the 46-stage-files / 9-primitives measurement fix about one action per primitive? |
| `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`, `D8-three-content-projects.md` and `D10-m5t-content-tool-estate.md` (decided 2026-12-06) | what is the v1 scope, the three-project split, and the D6 supersession that lets the tool code land now? |
| The public platform edge, verified 2026-12-06 | why is `/image-gen/` callable by app `conveyor` while `/tts/` and `/asr/` have no forward rule and licence tuples bound to other apps, and why is there no video route? |
| The licences service (the only mint; app `conveyor` exists) | how is a tenant token obtained and sealed as `<service>.token` without a second mint? |

## Inception units

`analysis` (the measured action, blueprint and platform gap) and `architecture` (the tool-estate
spec: service vocabulary, resolution and credential order, registry schema and actions, the
catalogue, and the blueprint reconciliation).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| related | #1513 | the M0 programme registration and definition pack that defines this project and its tranche ordering; no shared file or unit of work |
| related | #1290 | the Merqi programme parent; this unit registers under it |
| related | M2 | the programme contract; M5T supplies the tools and credentials M2's capability design names, and M5A–M5C remain gated by it |
| blocks | M5A, M5B, M5C | each content project runs only on the registered tools and tenant credentials M5T delivers |
| blocked-by | none | the tool code, registry and documents land in this lane under D10; the platform exposure is a recorded prerequisite with its own change, not a blocking issue |

## Acceptance

```gherkin
Feature: the content tool estate is catalogue-complete and tenant-addressable

  @verify=M5T.1
  Scenario: the tool catalogue is published
    Given the registered action set and the sixteen content blueprints
    When the M5T catalogue is published
    Then every action row carries its kind, effect and service
    And the catalogue's counts and names match the registry test

  @verify=M5T.2
  Scenario: the creation tools are registered and their phases resolve
    Given the blueprint phases for brief, storyboard, stills, source ingest and asset search
    When the creation actions are added
    Then produce.brief, produce.storyboard, produce.still, produce.qc and produce.deliver are in the registry
    And produce.script and produce.speech are reused
    And the source-ingest and asset-search phases bind to webscraper.scrape_bulk and media_discovery.search
    And each of those blueprint phases resolves to a registered action

  @verify=M5T.3
  Scenario: the analysis and website tools are registered and their phases resolve
    Given the blueprint phases for inspection, assessment, frame extraction and redesign
    When the analysis and website actions are added
    Then analyse.inspect, analyse.assess, analyse.extract_frames and produce.redesign are in the registry
    And the website blueprint families resolve to registered actions

  @verify=M5T.4
  Scenario: all sixteen blueprints load with no silent gap
    Given the sixteen blueprints as data
    When the manifest loads
    Then every phase names a registered action or is declared explicitly out of v1
    And unresolved.json is empty or every remaining row is explicit out-of-v1
    And the manifest test passes

  @verify=M5T.5
  Scenario: a tenant registers an endpoint and its credential is used
    Given a tenant whose service has only the deployment default
    When the tenant registers a destination URL and a token for that service
    Then a tool's call goes to the tenant's URL with the tenant's sealed token
    And the tenant row wins over the deployment default
    And the secret is never returned or logged

  @verify=M5T.6
  Scenario: a video deliverable is produced end to end
    Given a video service implementing the submit/poll shape
    When the generated-video and render phases run
    Then media.generate_video submits to and polls the tenant's service
    And the render phase enqueues media.compile_video or media.produce_video
    And the deliverable lands as a conveyor document
    And the live leg is recorded blocked until a provider is designated

  @verify=M5T.7
  Scenario: website review produces documents and changes nothing live
    Given a website review procedure in the v1 scope
    When it runs
    Then the review report and the redesign specification/mockup are conveyor documents on the work
    And no live website is modified, deployed or redesigned
```

Verify: `docs/plans/merqi/M5T/tool-estate-spec.md` — M5T.1
Verify: `crates/actions/tests/registry.rs` (to update) and `crates/produce/tests/manifest.rs` (to update) — M5T.2
Verify: `crates/actions/tests/registry.rs` (to update) and `crates/produce/tests/manifest.rs` (to update) — M5T.3
Verify: `crates/produce/tests/manifest.rs` (to update) and `crates/produce/blueprints/unresolved.json` (to update) — M5T.4
Verify: `crates/actions/tests/service_endpoint_engine.rs` — M5T.5
Verify: `crates/actions/tests/video_contract.rs` — M5T.6
Verify: `docs/plans/merqi/M5T/acceptance/website-review.md` — M5T.7

## Capabilities

Solution architecture, Rust delivery, data modelling and rolling migrations, licensing and metering,
media and browser pipelines, frontend settings, platform edge configuration.

## Plan

`docs/plans/merqi/M5T/inception-analysis.md` is the measured starting point. M5T runs as a full SAFe
project under #1725: brief and inception (this pair), architecture analysis and design, typed
artefact and SoAW, contract and compliance review, WBS/baseline/registers, registration and
publication, then the tool slices P5–P9 (platform and licences, registry substrate, registry engine
and web, production core, QC/delivery and the asset-phase reuse, video, analysis/website, closure) and the live
proof. The delivery contract and compliance review are prepared, never signed by a session; M5A–M5C
stay gated by M2 (D8). Video's live leg is not an acceptance claim until a provider is designated.
