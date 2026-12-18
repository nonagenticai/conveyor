---
document: merqi/M5T/change-control
version: 1
status: draft
project: M5T
category: change-control
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# M5T — change control

The baseline this document controls is [baseline.md](baseline.md) v1, measured at
`origin/main@d8bb574bb` on 2026-12-06 plus the claim commit `0870b1ef2`. An approved baseline is
immutable: a scope, schedule or cost change is a change request, never an edit in place. The
programme-manager prepares the request; the Board or the owner decides; no session approves its
own change.

## Change requests

A change request is raised through the `changes.request` action (project-manager skill) and
carries:

- the identifier `CR-M5T-nnn` and the date;
- the affected baseline item — the part (P1–P9), the file set in [wbs.md](wbs.md), the scope or
  cost statement in [baseline.md](baseline.md), or the contract version;
- the cause: an owner direction, a measured defect, a dependency change, or a design discovery;
- the proposal and the alternative of doing nothing;
- the impact statement below, written before the decision;
- the requested decision and the decider.

A change after the delivery contract is approved is a **new contract version** and re-opens the
design gate and the Phase-G review. A change that forks a surface — a new crate, a second secret
store, a local video service, a second scheduler — is a change request, not an implementation
choice. A record without a named decider and date is `pending`, never approved.

Current requests:

| ID | Request | Cause | Status |
|---|---|---|---|
| CR-M5T-001 | the unit contract rewrite: the nine-part work package supersedes the old docs-only P1–P4 | owner direction 2026-12-06; #1725 | decided (owner, 2026-12-06) — recorded in the issue and `registers.md` C-M5T-04 |
| CR-M5T-002 | the platform prerequisite is an external change set (licence tuples, ingress forward rules, route registry), not conveyor work | the measured public routes; M5T-ADR-002 | decided (owner, 2026-12-06) — tracked as D-M5T-01, not absorbed into this lane |
| CR-M5T-003 | baseline v1 approval | the inception set at S3/S4 | decided (owner, 2026-12-07) — recorded in `baseline.md` v1 |
| CR-M5T-004 | S9 scope: the asset phases reuse the registered `webscraper.scrape_bulk` and `media_discovery.search`; `produce.qc` and `produce.deliver` are built; `produce.render` is deferred to the new M5V video-editing-studio project (#1749) | owner direction 2026-12-07 (this session's design questions) | decided (owner, 2026-12-07) — recorded in the issue, this request and the M5T documents |
| CR-M5T-005 | the S14 integration renumbers the lane's migrations after main's `0150_benchmark_case_session`: `tenant_service_endpoint` 0150→0151 and `drop_tenant_inference_view` 0151→0152, in the files, the embedded ledger, the data-architecture catalogue and the lane documents | dependency change at the `origin/main` merges (588c60cc3, b8302f32f) | decided (owner, 2026-12-07) — accepted as an implementation-level change; no new contract version is opened, and the approved bodies' references are recorded as pre-change snapshots |
| CR-M5T-006 | a second renumber is required before the S14 PR: `origin/main` now carries `0151_run_step_provenance` through `0155_music_track` (and #1804's `0154_storyboard` has merged), so the lane's `tenant_service_endpoint` and `drop_tenant_inference_view` move from 0151/0152 to the next free 0156/0157 in the files, the embedded ledger, the data-architecture catalogue and the lane documents. The approved contract bodies (SoAW P6, delivery-contract C6, compliance F6/F17) cite 0151/0152 and are immutable, so this renumber changes what they cite | `gate-affected.sh` check 3 refuses a migration number added on both HEAD and origin/main; the approved bodies are immutable | decided (owner, 2026-12-07) — a **new contract version** is opened; the Board re-approves before the S14 PR, and this lane executes the renumber, the new-version request and the S14 gate/PR. Approved 2026-12-08: delivery contract `01a25730-263d-7575-965f-363c6d85a716` (approval `01a25730-52e1-7c57-8f6e-ee6ad66d5f07`) by `conveyor-approver` under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` |
| CR-M5T-007 | a third renumber is required before the merge: `origin/main` now carries `0156_review_item` (#1821 U3, merged via #1958), colliding with the lane's 0156, so the lane's migrations move 0156/0157 → **0157/0158** in the files, the embedded ledger, the data-architecture catalogue and the lane documents. The approved contract bodies cite pre-change numbers and are immutable | `gate-affected.sh` check 3; the migration ledger | recorded (session, 2026-12-09) — implementation-level, the CR-M5T-005 precedent; the next contract version carries the final numbers and the Board decides the version question |
| CR-M5T-008 | the tenant-registered GPU-service lane (#2030): `service_endpoint.test` probes a registered connection live, the registration carries closed per-service provider settings (additive migration 0162, renumbered from 0160 through main's 0160_benchmark_case_note.sql and 0161_storyboard_branch.sql at the 2026-12-10 merges), `service_endpoint.set` clears a credential without deleting the destination, the probe's transport refuses the SSRF address classes, and the services screen proves/tunes/clears the connection; the cluster's TTS, ASR and image-gen routes are proven through a tenant registration, video-gen stays blocked with evidence | owner direction 2026-12-10 (#2030): tenants register their own URLs and tokens for the cluster GPU services | decided (owner, 2026-12-10) — recorded in issue #2030; delivery under CR-M5T-008 |
| CR-M5T-009 | the BYO connections lane (#2106): `vlm` and `ocr` join the eight registrable services (label, environment variable, closed `model` setting, no platform hint until a route is verified), `video_gen`'s closed settings gain the provider dialect (kling, runway, veo, sora, seedance; an unknown value refused by the field error naming the key) and `model`, the services screen and its e2e show the eight rows and the video dialect/model inputs, and the gated live probe records `vlm`/`ocr` NOT-RUN until their routes answer and `video_gen` NOT-RUN with the exact command; the tenant row stays the destination and the probe/precedence/clear semantics are unchanged, so no migration, action or transport is added | owner direction 2026-12-10 (#2106): every GPU service is always a BYO registration; the owner's rows may use `https://api.nonagentic.ai/<service>` where verified; `vlm`/`ocr` join the vocabulary; video provider dialects/options are part of the video registration; no local video service, the live leg stays blocked with evidence | decided (owner, 2026-12-10) — recorded in issue #2106; delivery under CR-M5T-009 |
| CR-M5T-010 | BYO-only: every GPU service is a plain BYO registration in the tenant's application DB with a per-tenant credential issued by the service itself; remove upstream token minting (all `UpstreamService` mint branches, refresh worker, admin CLI, session minting used only for those rows) and the env-leg destination fallback for the eight registrable services; api.nonagentic.ai becomes tailnet-only (no Cloudflare) as the first slice; destination resolution is tenant row → `unconfigured`, credential resolution is run `credential_alias` → tenant sealed `<service>.token` → none; no platform hints | owner direction 2026-12-17 (#2441): all services are BYO credential only, there is no upstream token minting; internal cluster services are used only by the owner's tenants, registered in the application DBs like any other BYO service, with per-tenant API keys for all seven; api.nonagentic.ai redesigned tailnet-only first | decided (owner, 2026-12-17) — recorded in #2441 (owner answers); first slice delivered as gitops-production #5739; the rest under CR-M5T-010 |

New requests are registered in this table and in the live record when they are raised; none is
invented here.

### CR-M5T-004 impact

| Dimension | Impact |
|---|---|
| Scope | P7 loses the two asset actions and `produce.render`; it gains `produce.qc` and `produce.deliver` and the phase binding to the existing scraper/media actions. P8 keeps the `media.generate_video` transport. `produce.render` moves to M5V (#1749). |
| Schedule | S9 shrinks to QC, delivery, the phase/patch reconciliation and the mirrors; M5V's inception and registration start in the same session on its own lane. The S10–S14 sequence is unchanged. |
| Cost | One fewer internal action and no new transport; the M5T lane's CI budget is unchanged (one PR at S14). M5V has its own lane and budget. |
| Benefit | Unchanged: the enabling tool estate is delivered; the video-editing capability is now a named project rather than an unbuilt action. |
| Risk | R-M5T-21 records the deferred render; R-M5T-11's "asset splits" is corrected to the reuse binding. |
| Contract | C7 is amended; C8 is unchanged. The contract is still `pending`, so no new contract version is opened. |
| Architecture | The owner decision amends D7's video exclusion for the M5V studio (D11, on the M5V lane); D2's no-Studio-surface rule is amended for that project only. No second scheduler, store or transport. |

## Impact

Every request states its impact on all six dimensions; an impact statement that omits one is
returned, not decided.

| Dimension | What the request must state |
|---|---|
| Scope | the part and files added, removed or changed; the effect on the P1–P9 scope baseline and the out-of-scope list |
| Schedule | the session sequence S0–S14 and the gates affected; whether the serial order changes |
| Cost | the lane and CI budget effect (one PR, two full runs plus at most one fix run); any new runtime, service or host cost; no token-spend KPI is introduced |
| Benefit | the enabling-benefit status and any effect on M1's candidate baseline; the project claims no direct benefit |
| Risk | the register rows added, changed or closed (R-M5T-nn), with their check |
| Contract | whether the delivery contract version changes and which gate re-opens |
| Architecture | whether the change deviates from D2, D10, D7's amendment, D8 or ADR 0007; a deviation is a waiver or a new decision, never a silent fork |

The design gate and the Phase-G review are re-run only after the impact is recorded and the
decision is signed; a change does not retroactively approve work done before it.

### CR-M5T-005 impact

| Dimension | Impact |
|---|---|
| Scope | none: the renumbering changes filenames and references, not the P1–P9 scope. |
| Schedule | none: it is the S14 integration's mechanical consequence. |
| Cost | none: no new runtime, service or CI run. |
| Benefit | none. |
| Risk | I-M5T-07 records that the approved SoAW and delivery-contract bodies cite the pre-change numbers; the lane documents are corrected. |
| Contract | the live bodies are immutable and cite 0150/0151; the commitments (C6) are unchanged. The owner accepted the renumbering as an implementation-level change on 2026-12-07, so no new contract version is opened; the Phase-G review records the accepted change. |
| Architecture | none: the migrations remain the same expand/contract pair, renamed. |

### CR-M5T-006 impact

| Dimension | Impact |
|---|---|
| Scope | the two lane migrations are renamed 0151→0156 and 0152→0157 and every embedded reference follows (embedded ledger, data-architecture catalogue, lane documents); no action, store, schema or surface changes. |
| Schedule | S14 is unchanged in sequence: the renumber, the new-version request and the Board approval complete before the S14 gate and PR. |
| Cost | no new runtime or service; one delivery-contract version request and its approval; the lane's CI budget is unchanged (one PR). |
| Benefit | unchanged: the enabling tool estate is delivered; the contract cites the final migration numbers. |
| Risk | the migration collision is removed; I-M5T-08 records the renumbered citations in the approved bodies; no new risk rows. |
| Contract | the live delivery contract `01a25038-232f-7a77-8011-d7aef90d4267` is superseded by `01a25730-263d-7575-965f-363c6d85a716` (approval `01a25730-52e1-7c57-8f6e-ee6ad66d5f07`, approved 2026-12-08; C6 cites 0157/0158 and the 805-action set); the design gate and the Phase-G review re-open and are re-run at S14. |
| Architecture | no deviation from D2, D10, D7's amendment, D8 or ADR 0007; the approved bodies' pre-change references stay as recorded snapshots (as CR-M5T-005). |

### CR-M5T-008 impact

| Dimension | Impact |
|---|---|
| Scope | adds one internal action (`service_endpoint.test`), the closed `settings` member on `service_endpoint.set`/`get`/`list`, `clear_credential`, one additive migration (0162, a nullable settings column; renumbered from 0160 through main's 0160_benchmark_case_note.sql and 0161_storyboard_branch.sql at the merges), the probe transport in `crates/actions/src/service_endpoint/probe.rs`, the services-screen Test/settings/Clear path and its e2e. No P1–P9 item is removed; the registered destination stays the resolution authority. |
| Schedule | one lane (issue #2030) inside the M5T window; it lands before M5V (#1749) consumes the registered video_gen destination. The M5T S-series sequence is unchanged. |
| Cost | one internal action and one migration; no new runtime, service or host; one PR, two full CI runs plus at most one fix run; no token-spend KPI. |
| Benefit | enabling: a tenant can prove a registered connection and clear a token before a content job relies on it, so a GPU-service failure surfaces at registration rather than inside a job. M5A/M5B baselines stay `unmeasured`. |
| Risk | R-M5T rows unchanged; the probe is read-only, bounded (one GET, 3 s), never follows redirects and refuses loopback/link-local/metadata (test hatch is process-env only, never set in deployment); `video_gen` stays blocked with evidence (D10). |
| Contract | no contract change: this is delivery under the approved M5T contract at CR-M5T-008; the design gate and Phase-G review are not re-opened. |
| Architecture | no deviation from D2, D10, D7's amendment, D8 or ADR 0007: no new crate, no second secret store, no second scheduler; the one HTTP client is the declared service-endpoint transport on the egress allowlist. |

### CR-M5T-009 impact

Owner decision, 2026-12-10 (#2106):

> "Every GPU service is **always** stored in the BYO registration database; the owner's own rows
> may be `https://api.nonagentic.ai/<service>`; `vlm` and `ocr` join the vocabulary; video
> provider dialects/options are part of the video registration; no local video service, the live
> leg stays blocked with evidence."

| Dimension | Impact |
|---|---|
| Scope | adds the `vlm` and `ocr` rows to the static service vocabulary (`key`, `label`, `env_var`, the closed `model` setting; no platform hint until the route is verified) and widens `video_gen`'s closed settings from `["model"]` to `["provider", "model"]` with the five-value dialect set and a value-level refusal in `crates/actions/src/service_endpoint/`; extends the registration/probe/engine suites, the services screen and its e2e to the eight rows and the video dialect/model inputs. No P1–P9 item is removed; no migration, action, input schema, registry or transport is added (the 0157 service-shape check and the 0162 open `settings` object already carry both keys). |
| Schedule | one lane (issue #2106) inside the M5T window; it lands before M5V (#1749) consumes the registered video_gen destination. The M5T S-series sequence is unchanged. |
| Cost | no new runtime, service, host, action or migration; one PR, two full CI runs plus at most one fix run; no token-spend KPI. |
| Benefit | enabling: a tenant can register vision, OCR and a video provider dialect with its own URL and token, so a content job reaches its own destination or refuses visibly before it spends. The M5A/M5B content baselines stay `unmeasured`. |
| Risk | the two new keys are registrable but carry no verified public route at the baseline, so the live probe records NOT-RUN with the exact command rather than a fake pass; an unknown dialect is a 422 by name; the probe, precedence and credential-clear semantics are unchanged and re-proved by their suites; `video_gen` stays blocked with evidence (D10). No new R-M5T rows. |
| Contract | no contract change: delivery under the approved M5T contract at CR-M5T-009; the design gate and Phase-G review are not re-opened. |
| Architecture | no deviation from D2, D10, D7's amendment, D8 or ADR 0007: the provider dialects stay mapping data over the one submit/poll transport, with no new crate, no second secret store, no second scheduler and no local video service. |

### CR-M5T-010 impact

Owner decision, 2026-12-17 (#2441 answers):

> "all services are byo credential only, there is no upstream token minting ... investigate and
> redesign all services to match cluster standards and the direction that all are BYO and my
> internal cluster services are only used by my tenants (for all apps, registered in the
> application databases like any other byo service) ... Per-tenant API keys for all seven ...
> redesign api.nonagentic.ai tailnet-only first."

| Dimension | Impact |
|---|---|
| Scope | supersedes the env-leg/platform leg in the destination resolution (§2): for the eight registrable services only the tenant row `tenant_service_endpoint` remains, otherwise typed `unconfigured`. Supersedes the credential fallback to an action `auth` licence token for those services: run `credential_alias` → tenant sealed `<service>.token` → none/unconfigured. Removes upstream token minting: `UpstreamService` mint branches, `refresh_minted_tokens` and the `upstream_token.refresh` worker schedule, the `admin upstream-token` CLI, and session/licence minting used only for those rows; removes `CONVEYOR_EXTERNAL_{INFERENCE,TTS,ASR,IMAGE_GEN,VLM,OCR,LAYA,VIDEO_GEN}_URL` from the conveyor deployment and the `service_url()` env fallback in `invoke.rs` and the hand-written transports. Each of the seven internal services (inference-router, tts, asr, image_gen, vlm, ocr, laya) gains per-tenant API-key issuance/verification in its own application DB; the owner creates keys per tenant and registers them as BYO credentials in conveyor's tenant row. `api.nonagentic.ai` is tailnet-only (no Cloudflare), delivered first. No P1–P9 item is removed from #2441; P1/P2 run after this slice. |
| Schedule | first slice of #2441 (api.nonagentic.ai tailnet-only: gitops-production #5739) then the conveyor/service slices as cross-repo PRs; P1/P2 consumer calls and probes follow; P3–P5 are independent of this CR. |
| Cost | no new runtime, service or host; removes code, one worker schedule and matching tests; the service-side per-tenant key tables/APIs are one PR per service; `api.nonagentic.ai` loses its public DNS record and Cloudflare tunnel host. |
| Benefit | enabling: every service is reachable only with a tenant credential the tenant owns; no platform-minted upstream bearer and no deployment-configured fallback destination; the owner's tailnet-only services stop being exposed on the public internet. |
| Risk | the tailnet-only host removes public reachability (owner is the only user; `api-origin` untouched); a service without a per-tenant key path fails closed (typed `unconfigured`/`unauthorized`); the design must resolve how a per-tenant service key coexists with the ext_authz licence gate on `api.nonagentic.ai` before the route slices land; no R-M5T rows reopened by this request. |
| Contract | a contract change: the resolution and credential paragraphs of `tool-estate-spec.md` §2 and the mint chain in §7 are superseded; the delivery-contract version for #2441 is decided by the Board at the gate. |
| Architecture | no new crate, secret store or scheduler: the existing sealed `secret` row and `tenant_service_endpoint` are the only storage; internal services validate keys in their own application DBs like any other BYO service. |

## Decisions

| ID | Decision | Decider | Date | Record |
|---|---|---|---|---|
| CR-M5T-001 | approved: the nine-part unit contract replaces the old docs-only P1–P4 | owner | 2026-12-06 | #1725; D10; `registers.md` C-M5T-04 |
| CR-M5T-002 | approved: the platform prerequisite is external to the conveyor lane | owner | 2026-12-06 | D10; M5T-ADR-002; `registers.md` D-M5T-01 |
| CR-M5T-003 | approved: baseline v1 with the inception set | owner | 2026-12-07 | `baseline.md` v1; #1725 |
| CR-M5T-004 | approved: S9 reuses the existing asset actions, builds `produce.qc` and `produce.deliver`, and defers `produce.render` to M5V (#1749) | owner | 2026-12-07 | #1725; this request; `wbs.md` P7; `tool-estate-spec.md` §3 |
| CR-M5T-005 | accepted: the S14 migration renumbering is an implementation-level change; the approved bodies' pre-change references are snapshots; no new contract version | owner | 2026-12-07 | this request; `registers.md` I-M5T-07 |
| CR-M5T-006 | approved: the second migration renumber opens a new delivery-contract version; the Board re-approves before the S14 PR | owner | 2026-12-07 | this request; #1725; `registers.md` I-M5T-08; executed 2026-12-08: contract `01a25730-263d-7575-965f-363c6d85a716`, approval `01a25730-52e1-7c57-8f6e-ee6ad66d5f07` |
| CR-M5T-008 | approved: the tenant-registered GPU-service lane — the live probe, closed provider settings, credential clear, the SSRF-refusing transport and the screen path, proven through the cluster TTS/ASR/image-gen routes | owner | 2026-12-10 | #2030; this request; `tool-estate-spec.md` §2/§5 |
| CR-M5T-009 | approved: every GPU service is a BYO registration; `vlm`/`ocr` join the vocabulary and the video registration carries its provider dialect and model, with the live video leg blocked with evidence | owner | 2026-12-10 | #2106; this request; `tool-estate-spec.md` §2/§5/§8 |
| CR-M5T-010 | approved: BYO-only — no upstream token minting, no env-leg destination fallback for the eight registrable services, per-tenant API keys for the seven internal services, and api.nonagentic.ai tailnet-only first | owner | 2026-12-17 | #2441 owner answers; this request; gitops-production #5739 |

Rules:

- The requester never decides its own change; a distinct seat decides and the row records who and
  when.
- An approved change updates the WBS node, the baseline version and the affected registers in the
  same commit as the decision record.
- A rejected change is recorded with its reason; it is not deleted.
- A blocked decision is recorded as blocked; it is never fabricated as approved.

## Links

- Baseline under control: [baseline.md](baseline.md)
- WBS: [wbs.md](wbs.md)
- Registers: [registers.md](registers.md)
- Delivery contract: [delivery-contract.md](delivery-contract.md)
- Compliance review: [compliance-review.md](compliance-review.md)
- ADR register: [adr-register.md](adr-register.md)
- Unit: #1725
