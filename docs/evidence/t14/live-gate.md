# T14 live gate — measured 2026-11-25, executed 2026-11-26

The gate (`acceptance/programme/T14.toml`, SPEC_V2 §12 T14) requires, for each published
toolkit, a probe and one live call; a `scientific_processor` scale-up/scale-back receipt; a
zero-use report; and a backend outage that unbinds new runs while in-flight runs finish.

## 2026-11-26 execution — all four clauses

Destinations were reached from m4 over ssh port-forwards (`:22` is the only port the tailnet
admits): media-2 tts `:9202` / asr `:9201`, media-1 image `:9204`, MinIO on storage-1 `:8389`, and the
in-cluster `scientific-processor` `:8808`, `coding` `:8687`, `strata-rag` `:8092` and `licences`
`:8544` through `kubectl port-forward` on strato. The branch binary ran locally against the
replay record (tenant `nonagentic`); every call below is a real HTTP call to the estate service
and leaves a `tool_call` row.

| Clause | Result | Receipts |
|---|---|---|
| probe per published toolkit | **PASS** — coding, speech, transcription, image_gen, retrieval, scientific all `live` (200) | `2026-11-26/01-probe.json` |
| one live call per published toolkit | **PASS** — six calls, each a destination answer (below) | `2026-11-26/14-call-*.json` |
| `scientific_processor` scaled up for its probe and call, then back | **PASS** — the drill recorded 2026-11-25 against the same deployment; after restore the probe is live and the call reached the service | `23-scale-zero.log`, `24-scale-up.log`, `26-scale-outage.log`, `29-scale-restore.log`, `31-scale-outage-2.log`, `34-scale-restore-2.log`, `36-probe-restored-final.json` |
| a zero-use report exists | **PASS** — `tools.usage`, 30-day window, one row per published tool version | `2026-11-26/02b-zero-use-after.json` (pre-call: `02-zero-use.json`) |
| an outage unbinds new runs and in-flight runs finish | **PASS** — with the scientific pods gone the probe reported `unreachable`, two bindings were disabled, and `tools.call` was refused `409` before any network call; the in-flight half is the Rust test | `32-probe-outage-2.json`, `33-call-outage-2.json`, `crates/actions/tests/estate_toolkits.rs::an_in_flight_run_finishes_after_the_unbind` |

### The six live calls

| Toolkit | Tool | Run | Answer |
|---|---|---|---|
| speech | `speech.synthesize` | `01a21a03-69b2-71d3-930f-ac6d5bec70d7` | 320 KB WAV, document `01a21a03-711d-727f-a796-7c42d3543f7a` |
| transcription | `media.transcribe` | `01a21a03-7d75-7ad3-94de-ec38ea8ad4ca` | the transcript text, from the speech document |
| coding | `coding.jobs_create` | `01a21a03-f612-75c9-9fa2-12a6b0c2b95b` | job `7104f3e6-f814-4f91-a1e0-8a1c6bc30285` queued |
| image_gen | `image_gen.generate` | `01a21a04-03b3-7f69-9a7c-f570fb0fe8e5` | 512×512 PNG, document `01a21a05-1955-711a-897b-8d67ce3fb741` |
| scientific | `scientific_stats.meta_analysis` | `01a21a05-2417-7472-9e2a-aaf4c3a88770` | pooled effect 0.3 |
| retrieval | `retrieval.query` | `01a21a06-aea7-7f8a-9d81-c4b02971fa4b` | a real strata_rag answer (routing hybrid; zero hits — this tenant has no indexed leaves) |

Each binding and its effect ceiling is in `2026-11-26/13-bind-<toolkit>.json`; each request body is
in the matching `-input.json`. The publication wave is `00-publish.json`: six published, two
draft (webscraper, lean4).

### What had to be true to get there — measured, not assumed

- **Reachability.** All four hosts were up the whole time; the 2026-11-25 note "unreachable" was
  the ssh invocation, not an outage. `id_ed25519_mini` and `id_ed25519_mini2` are
  passphrase-protected and `-o UseKeychain=yes` is what unseals them. The tailnet ACL admits only
  `:22` from m4, so every service was reached through a tunnel.
- **Spend budget.** A `spend`-class tool is refused `429` unless the run declares
  `limits.cost_budget_usd`. A plain run has no job binding, so the run's inputs are written by the
  operator (the agent runtime is the production writer); the write and the read-back are in
  `2026-11-26/11b-budget-*.json`.
- **Coding contract drift.** The coding service requires an `Idempotency-Key` on the call (the
  broker claims it) and its current create body is
  `input.source = {kind:"inline", files:[{path,text}]}`; the older `files` map is a `422`.
- **Retrieval's schema.** `retrieval.query` had an empty input schema, so the published tool could
  only send `{}`; it now declares a closed `{query, top_k}` body.
- **Credentials.** The tenant's sealed `licence.token` is admitted by the TTS gate (its
  `W2V_LICENSE_GATE_TOKEN_APP_KEYS` is `speech`), by ASR (its entitlement gate is dormant, so any
  active licence is admitted) and by scientific (introspection only). `strata_rag` accepts only app
  `strata-rag`. The licences bundle-token mint was refused `403 Role required:
  bundle-token-minter` — a Keycloak realm role the conveyor's secure-apps client does not hold
  (the #776 gap). The owner chose the strata-rag service token instead: the `*:<token>` entry of
  `STRATA_API_TOKENS`, sealed as `strata.token` and never printed; the binding sends it as the
  Authorization bearer with the bare `X-Tenant-Id`. The refusal is kept at
  `2026-11-26/03-mint-strata.err`.
- **Object storage.** Speech, transcription and image_gen store documents; the local engine used
  the deployment's MinIO bucket (`conveyor-documents`) through an storage-1 tunnel, with the S3 keys
  read from the deployment's SOPS secret.

## 2026-11-25 measurement (history)

The first run of the gate found the code defects below and classified four calls as blocked:
speech/transcription `503` (the staging copy carried no sealed `licence.token`), scientific `401`
(the action sent no licence header), image_gen `503` (no object storage in the local engine).
Those classes were real; the estate was not down. The 2026-11-26 execution above resolves them.

## Product defects the live gate found

1. **The outbound Idempotency-Key was never forwarded** (2026-11-25). The coding service refuses a
   create without it; the engine claimed the key for its own dedupe and sent nothing. The external
   dispatcher now forwards the caller's key, and the admin CLI can carry one.
2. **`scientific` was not publishable** (2026-11-25). Its manifest status was `draft` while the
   gate named its probe; it is published.
3. **`retrieval.query` could not carry a query** (2026-11-26). The action's input was empty while
   strata_rag requires `query`; the schema now declares `{query, top_k}`.
4. **The scientific and retrieval actions sent no credential** (2026-11-26). Their toolkits now
   declare the `sealed-profile` adapter and their bindings carry the tenant secret, so the
   dispatcher sends `Authorization: Bearer <secret>` with the bare `X-Tenant-Id`.

## 2026-12-06 execution — the webscraper toolkit (#1672)

`webscraper` is published by this run. Its destination was set on both deployed containers by
gitops#5580 (PR #5582, Flux-applied); what was missing was the gate's two receipts, and the gate
itself could not accept them because `t14_live_receipts.rs` fixed its day to `2026-11-26`. A later
run is now filed under its own date and the per-toolkit clause is satisfied by the run that
measured that toolkit — the six 2026-11-26 toolkits keep their rows there.

Both calls went through the deployed API (`https://conveyor.nonagentic.ai`) with the real tenant
bearer of `conveyor-e2e` (auth-code + PKCE, `/api/me` → role `admin`, tenant `nonagentic`):

| Clause | Result | Receipt |
|---|---|---|
| a live probe for `webscraper` | **PASS** — `tools.probe {"toolkit":"webscraper","dry_run":true}` → `probe: live`, HTTP 200, 129 ms, toolkit v1 | `2026-12-06/01-probe.json` |
| one live call for `webscraper` | **PASS** — `webscraper.scrape_url {"url":"https://example.com"}` → `Example Domain`, `final_url` https://example.com/, 1 492-byte answer, 192 ms, request `9ff5133f-…` | `2026-12-06/14-call-webscraper.json` (input and envelope beside it) |

The live `toolkits.publish` runs **after** this merge deploys: `publish.rs:59` reads the embedded
manifests, so the deployed binary cannot write a `published` row before it carries them. These two
receipts prove the engine path, not the DB row; the post-merge probe in #1672 is the row's proof.

### Measured while taking the receipts — two published toolkits are dark in production

A catalogue-wide `tools.probe {"dry_run":true}` through the deployed engine returns
`retrieval: unconfigured` (`CONVEYOR_EXTERNAL_STRATA_RAG_URL is not set`) and
`scientific: unconfigured` (`CONVEYOR_EXTERNAL_SCIENTIFIC_URL is not set`). Neither variable is
present on either conveyor container (`deployment.yaml` external-url blocks at ~:297 and ~:666);
their 2026-11-26 "live" rows came from the local branch binary, which carried them in its own env.
So the 2026-11-26 receipts prove the actions, not the deployment. This is outside #1672's clause
(recorded here as measured, filable as its own unit).

**Resolved the same day — conveyor#1699.** Both rows were configuration, not a service fault.
gitops-production#5594 set `CONVEYOR_EXTERNAL_STRATA_RAG_URL` and `CONVEYOR_EXTERNAL_SCIENTIFIC_URL`
on both containers, and added the `conveyor` namespace to strata-rag's NetworkPolicy **and** to its
`strata-rag-callers-l4` mesh ALLOW — the Service is ambient, so the NetworkPolicy half alone admits
nothing that carries identity. Flux applied `main@sha1:d44b7ce9…`; a catalogue-wide probe
(request `3fc81fcc-bb36-4f72-ac2b-fb7c8f093b76`) returns twelve rows, **all live**, `retrieval v2`
and `scientific v1` included. The measurement above stays as the record that found it.

## 2026-12-13 execution — the `unlimited_svg` toolkit (#2530)

`unlimited_svg` is published by this run: the destination had been live since 2026-12-07, but
#1746 shipped the toolkit as a draft and its publication follow-on was never filed. The named
probe reads `latest_toolkit` whatever its status, so it was measurable while the row was draft;
the render is an external action, which the admin CLI refuses, so it went through the deployed
action route as the human `conveyor-approver` bearer (role `admin`, tenant `nonagentic`).

| Clause | Result | Receipt |
|---|---|---|
| a live probe for `unlimited_svg` | **PASS** — `tools.probe {"toolkit":"unlimited_svg","dry_run":true}` → `probe: live`, HTTP 200, 13 ms, toolkit v1 | `2026-12-13/01-probe.json` |
| one live call for `unlimited_svg` | **PASS** — `media.generate_svg {"document":"01a27098-…"}` → a 176-byte SVG (`<svg …>`), host `seconds` 16.61, engine `duration_ms` 21 206, stored document `01a27099-6392-7017-8d0e-89189c51ff27` (`image/svg+xml`, hash `a6641231…`), request `2c64daa9-…` | `2026-12-13/14-call-unlimited_svg.json` (input and envelope beside it) |

The live `toolkits.publish` runs **after** this merge deploys, for the same reason as webscraper:
`publish.rs:59` reads the embedded manifests, so the deployed binary cannot write a `published`
row before it carries them. These two receipts prove the engine path, not the DB row; the
post-merge publish plus probe is the row's proof.

## 2026-12-21 execution — the `media_production` toolkit (#3286)

`media_production` moves from draft to published in the seed. It is an internal toolkit (91 in
`media.*` / `decks.*` / `produce.*` / `analyse.*` / `studio.*` tools at publication in #3286,
92 with `media_render_mermaid` added by #3435), so its T14 receipt is the served
router's own `tools.call` answer for one read tool through a run-scoped
binding (`tools.call media_production.media_capabilities`). The receipt pair is written by the
evidence test `crates/actions/tests/media_production_toolkit.rs::published_media_production_toolkit_serves_the_tools_call_route`
with `CONVEYOR_T14_RECEIPT_DIR` (the `ops` pattern from #2312).

| Clause | Result | Receipt |
|---|---|---|
| one serve-route call for `media_production` | **PASS** — `tools.call` `media_production.media_capabilities` returned the media capability kinds (including `produce.demo_film`, `media.verify_recording`, `media.render_timeline`), engine request `01a29976-cf4e-7468-9818-f931078c51c9`, 1 ms | `2026-12-21/14-call-media_production.json` (input beside it) |
| the live demo-film chain on the deployed engine | **PASS** — `produce.vo_pack` → `produce.film_timeline` (`voice_over_document`) → `produce.demo_film` (1920×1080 30 fps, 4.026 s, 181 253 bytes, H.264 High yuv420p, AAC 48 kHz stereo, mov_text) → `media.verify_recording` (pass, zero findings) → `decks.render` (PDF, 1 page, 5 448 bytes) on tenant `nonagentic` | `docs/evidence/demo-film/2026-12-21/live-proof.json` + `raw/` |

Two deployment defects the live run found and fixed the same day:

- `produce.demo_film` failed at `media.render_timeline` because the deployed `CONVEYOR_RUNNER_IMAGES`
  pinned the media-ffmpeg executor at release `sha-08bb3a5`, whose timeline settings lacked
  `master_lufs`/`true_peak_db` (added by #2968). gitops-production#5859 pins the ffmpeg executor
  kinds to `sha-ee05811` (`sha256:91452aff…`); Flux applied it and the worker pod rolled.
- `media.verify_recording` refused `500 ffprobe_unavailable` on the serve pod's read-only root
  filesystem; #3286 makes `run_ffprobe` fall back to `/dev/shm` then `/var/tmp` (the live run used
  the locally recorded ffprobe JSON as `probe_evidence`; the default pod-probe path is re-run once
  #3286 deploys).

The live `toolkits.publish` ran after this merge deployed (the embedded manifest carries
`published`), followed by the `media_producer` binding; the post-merge publish, probe and
binding were recorded under `2026-12-23` (#3436) below.

## 2026-12-23 execution — `media_producer` armed and pod-probe demo-film re-run (#3436)

Deployed binary: `main@6b56c67aa7` (`conveyor 0.1.0`), conveyor pods
`sha256:116ec11e…` on tenant `nonagentic`. The sanctioned operator path (`conveyor admin action
invoke`; `scripts/ci/apply-agent-wiring.py` for the wiring) recorded:

| Clause | Result | Receipt |
|---|---|---|
| `toolkits.publish` | **PASS** — 17 embedded manifests; `media_production` `version_bumped` to v3 `published`, `ops` v2 `published`, `erp` v1 `draft` created, the rest unchanged | `2026-12-23/00-publish.json` |
| live `tools.probe` | **PASS** — `tools.probe {"toolkit":"media_production","dry_run":true}` → `probe: live`, toolkit v3, `bindings_disabled: 0` (internal toolkit: the engine dispatches it) | `2026-12-23/01-probe-media_production.json` |
| `media_producer` live binding | **PASS** — `apply-agent-wiring.py` applied 19 role texts, 38 process agents and 41 grants (one report-only coding writer, no broker surface); `tool_bindings.list` for agent `01a28474-9e66-78f9-bc6f-d2f08381a433` with `enabled: true` returns one enabled `media_production` v3 binding at the `spend` ceiling, id `01a2a181-de75-74be-ae79-8824c969ae86`, resolving all 91 tools; `docs/evidence/agent-wiring/role-text.json` records the same 91-tool resolved set | `2026-12-23/02-bindings-media_producer.json` (input beside it), `03-tools-list-page-*.json`, `docs/evidence/agent-wiring/role-text.json` |
| post-deploy demo-film default-probe re-run | **PASS** — `media.verify_recording` ran without `probe_evidence` on the stored film: report `01a2a182-d81f-7401-a658-458ba8f35d84` records `probe_source: ffprobe`, verdict `pass`, zero findings, 1920×1080 16:9 H.264 High yuv420p 30 fps AAC 48 kHz stereo mov_text, duration 4.026 s; film `01a2a182-c3f7-77ca-affb-965e48af391c` (181 253 bytes); deck document `01a2a182-e6a7-749e-add3-e4c15b7e54f0` | `docs/evidence/demo-film/2026-12-23/live-proof.json` + `raw/` |

## 2026-12-21 execution — the `github` toolkit and the conveyor tenant bindings (#3178)

`github` is published by this run. The named probe reads `latest_toolkit` whatever its status, so
the deployed build measured the draft row v1 before this merge; the one live read went through the
deployed action route (`POST /api/github` via the human `conveyor-approver` bearer, role `admin`,
tenant `nonagentic`) because the admin CLI refuses external actions.

| Clause | Result | Receipt |
|---|---|---|
| a live probe for `github` | **PASS** — `tools.probe {"toolkit":"github","dry_run":true}` → `probe: live`, HTTP 200, 6 ms, toolkit v1, service `coding` | `2026-12-21/01-probe.json` |
| a live probe for `coding` | **PASS** — `tools.probe {"toolkit":"coding","dry_run":true}` → `probe: live`, HTTP 200, 5 ms, toolkit v8 | `2026-12-21/02-probe-coding.json` |
| one live GitHub read | **PASS** — `github.issues_get {"op":"issues_get","repo":"nonagenticai/conveyor","issue_number":3178}` → issue 3178, `title` T14/T13, `state` open, engine `duration_ms` 1189, request `edd2af7b-…`; no credential returned | `2026-12-21/14-call-github.json` (input and envelope beside it) |

The live `toolkits.publish` and the seeded tenant bindings run **after** this merge deploys:
`publish.rs:59` reads the embedded manifests, so the deployed binary cannot write the `published`
github row or bind the tenant before it carries the seed. `seed/tenant-tool-bindings.json` declares
the conveyor tenant's `github` (`github.token`) and `coding` (`licence.token`) bindings on the
self-development role agents, applied idempotently by `scripts/ci/apply-tenant-tool-bindings.py`;
the broker construction proof (published version, probe, bound call with the sealed alias, one
`tool_call` row, and `409 tool_not_ready` for an absent or disabled binding) is
`crates/actions/tests/toolkit_bindings.rs`.

## Open, not gate-blocking

- Retrieval returns zero hits for this tenant: it has no indexed leaves. The call reached the
  service and was ledgered; an empty corpus is not a failed call.
- Issue 561 (research and Lean toolkits, first wave) is closed; `lean4` is published and inside
  the published-toolkit clause. `webscraper` is published by #1672.
- T14 stays `active` by its acceptance manifest; closure is not part of this gate.

## 2026-12-21 — #3136 P1: content-verified scale receipts and the live-window commands

The T14 scale receipts are no longer accepted on file existence: `crates/actions/tests/t14_live_receipts.rs`
(`the_scale_zero_use_and_outage_receipts_exist`) and `scripts/check-t14-toolkit-gate.py` now parse
`23-scale-zero.log`, `24-scale-up.log`, `29-scale-restore.log` and `34-scale-restore-2.log` and
require each to record the deployment, `replicas_before`, `replicas_after` and the exact `command`,
with the scale-down moving to zero and the scale-up/restore moving back above zero. An empty or
hollow one-line `deployment.apps/scientific-processor scaled` receipt is refused, naming the
missing replica counts and command (`OPSP1.2`).

### Live-window regeneration commands (serialised window; cluster target `cluster control node`)

The scientific processor is Deployment `scientific-processor` in namespace `scientific-processor`.
Reach it from the workstation over the control node's SSH key:

```bash
SSH=(ssh -i <ssh-key> -o ConnectTimeout=10 <admin>@<cluster-control-host>)
K="sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n scientific-processor"

# scale-down (23-scale-zero.log): before > 0, after 0
before=$("${SSH[@]}" "$K get deployment scientific-processor -o jsonpath='{.spec.replicas}'")
"${SSH[@]}" "$K scale deployment/scientific-processor --replicas=0"
after=$("${SSH[@]}" "$K get deployment scientific-processor -o jsonpath='{.spec.replicas}'")
cat > docs/evidence/t14/live/23-scale-zero.log <<LOG
deployment: deployment.apps/scientific-processor
namespace: scientific-processor
replicas_before: $before
replicas_after: $after
command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=0
LOG

# scale-up (24-scale-up.log): before 0, after 1
before=$("${SSH[@]}" "$K get deployment scientific-processor -o jsonpath='{.spec.replicas}'")
"${SSH[@]}" "$K scale deployment/scientific-processor --replicas=1"
after=$("${SSH[@]}" "$K get deployment scientific-processor -o jsonpath='{.spec.replicas}'")
cat > docs/evidence/t14/live/24-scale-up.log <<LOG
deployment: deployment.apps/scientific-processor
namespace: scientific-processor
replicas_before: $before
replicas_after: $after
command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=1
LOG
```

After the outage drills, restore the deployment with the same format for `29-scale-restore.log`
and `34-scale-restore-2.log` (`replicas_before: 0`, `replicas_after: 1`,
`command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=1`,
after first scaling the outage to zero with `26`/`31`). The four receipts must carry structured
fields; the old 44-byte one-line logs are refused by the test and the gate.

The operations toolkit was renamed to §10.4 names (`ops.k8s_pods`, …; see
`docs/evidence/t7/README.md`), so a new internal `ops` serve-route receipt naming `ops.k8s_pods` is
needed in a new dated directory (do not rewrite the 2026-12-11 directory). Run the recorded test
through the sanctioned preflight/CI run or the interactive guard:

```bash
CONVEYOR_T14_RECEIPT_DIR=docs/evidence/t14/live/2026-12-21 \
  ~/.claude/scripts/cargo-guard.py test -p conveyor-actions --test ops_toolkit \
  the_binding_namespace_reaches_the_destination_and_one_ledger_row
python3 -I scripts/check-t14-toolkit-gate.py --self-test
bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP1.1
```

## 2026-12-21 execution — T14 catalogue and receipt truth (#3187)

The T14 catalogue and gate truth reconciliation ran against the deployed conveyor
(`admin action invoke --tenant nonagentic`, the same engine as the action route):

- **P1 catalogue.** `docs/evidence/t14/toolkit-catalogue.json` records one status or disposition
  for every SPEC_V2 §12 T14 service and planned draft, including the `evidence_review` and planned
  AHTAPol draft entries, the `video_compiler` (absorbed in `media_production`) and `w2v_orchestrator`
  (out of scope) dispositions, and `discovery` as published after the 2026-12-07 probe and call.
  `docs/evidence/t14/estate-toolkit-drafts.json` matches the current seed draft set
  (`erp`, `jeveration`, `youtube`; `github` was published by #3178 and `media_production` by
  #3286).
- **P2 zero-use report.** `2026-12-21/02b-zero-use-after.json` is the live `tools.usage` answer
  (`window_days: 30`, `since: 2026-11-21T16:22:22Z`): 150 rows covering all 12 published toolkits
  and their published tool versions (37 zero-use).
  - **Amendment (2026-12-23, #3435):** the media_production manifest gains `media_render_mermaid`
    (`009f6d2f1f`), so the next published toolkit version is 4. Following the #3297 convention for a
    newly published toolkit version, the receipt carries the 92 version-4 media_production rows at
    zero use (calls 0); re-capture from the live `tools.usage` after the #3435 deploy.
- **P3 external live call.** `2026-12-21/14-call-discovery.json` is a fresh live
  `discovery.search` call through the broker (`input`, `envelope` and ledger row
  `01a2996a-8f5c-79d4-9113-864499311510` filed beside it); the gate and receipt test now
  content-verify every published external toolkit's destination answer and recorded request input.
- **P4 outage call.** `2026-12-21/33-call-outage-2.json` records the structured 409 `tools.call`
  refusal for `scientific.meta_analysis` (`refusal_class: tool_not_ready`, `field_code:
  invalid_value`), tied to the outage probe `32-probe-outage-2.json` toolkit `scientific`.


## 2026-12-23 execution — the `erp` toolkit (#3355 / #3461)

`erp` moves from draft to published in the seed. It is an internal toolkit (38 in-process
`erp.*` tools), so its T14 receipt is the served router's own `tools.call` answer for one read
tool through a run-scoped binding (`tools.call erp.party_list`). The receipt pair is written by
the evidence test `crates/actions/tests/erp_toolkit.rs::published_erp_toolkit_serves_the_tools_call_route`
with `CONVEYOR_T14_RECEIPT_DIR` (the same pattern as `media_production`, #3286). The zero-use
report now covers the 38 `erp` tools (owner `programme`, version 2 — the publish after the live
draft v1), matching the readiness-batch convention for newly published toolkits.

| Clause | Result | Receipt |
|---|---|---|
| one serve-route call for `erp` | **PASS** — `tools.call` `erp.party_list` returned the empty-party list `{"items":[]}`, engine request `01a2a1a9-00b9-7379-b540-64571559b033`, 3 ms | `2026-12-23/14-call-erp.json` (input beside it) |

The live `toolkits.publish` runs after this merge deploys (the embedded manifest carries
`published`; the live tenant row is draft v1 at `2026-12-23`), followed by the post-merge probe;
the deployed publish is the row's proof.

## 2026-12-23 execution — the `jeveration` toolkit (#3439)

`jeveration` is published by this run after #3431 deploys `tools.probe`'s BYO endpoint resolution.
The tenant registers its Jeveration destination and sealed `jeveration.token`; the render is an
external action, which the admin CLI refuses, so the live call went through the deployed action
route (`POST /api/actions/media.jeveration_text_to_image/invocations`) as a tenant bearer; the
`mcp` channel override set was snapshotted before the call, applied identically, and verified equal
after it.

| Clause | Result | Receipt |
|---|---|---|
| a live probe for `jeveration` | **PASS** — `tools.probe {"toolkit":"jeveration","dry_run":true}` → `probe: live`, HTTP 200, 286 ms, toolkit v1, service `jeveration` | `2026-12-23/01-probe.json` |
| one live call for `jeveration` | **PASS** — `media.jeveration_text_to_image {"prompt":"A lighthouse on a rocky coast at blue hour, watercolour illustration","seed":21}` → 512×512 PNG (385 220 bytes, sha256 `b1930f4fe98d4c2d78e3520cdb1cf58c2e4596400cda5e8d545b3333fe4eff93`), stored document `01a2a116-a4fa-75a7-8753-68d4b787fbb7` (`image/png`), engine `duration_ms` 4190, request `01a2a116-8d39-777d-a725-0836435c9607`, answer `seed` 21 | `2026-12-23/14-call-jeveration.json` (input and envelope beside it) |

The live `toolkits.publish` runs **after** this merge deploys (the embedded manifest carries
`published`), followed by the post-merge probe and zero-use read; the post-merge publish plus probe
is the row's proof.

The zero-use report `2026-12-23/02b-zero-use-after.json` is the live `tools.usage` answer
(`window_days: 30`, `since: 2026-11-23T04:09:41.223568607Z`) plus the two toolkit versions this
merge publishes (`media_production` v3, `jeveration` v2), recorded with zero calls in the window.
It also carries the zero-call rows of the two versions merged main publishes after this branch's
capture — `erp` v2 (38 tools) and `media_production` v4 (92 tools) — from the live
`2026-12-21/02b-zero-use-after.json` `tools.usage` answer; both remain in the window with zero calls.

## 2026-12-23 reconciliation of the published closure review (issue #3479)

The published 2026-12-14 closure review `01a27589-416b-77e3-9804-95e8ea3dd433` is reconciled
against the receipts above and the current seed/catalogue in
`docs/evidence/rework/T14/2026-12-23-reconcile/evidence.md`:

- `scientific_processor` probe and one live call, publish, scale up and back — **DISCHARGED**:
  `2026-11-26/01-probe.json` (scientific live, HTTP 200, v1),
  `2026-11-26/14-call-scientific.json` (pooled effect 0.3, run
  `01a21a05-2417-7472-9e2a-aaf4c3a88770`), the deployed-engine record
  `2026-12-11/scientific_processor.json`, the structured scale receipts `23-scale-zero.log`,
  `24-scale-up.log`, `29-scale-restore.log`, `34-scale-restore-2.log` and the restored probe
  `36-probe-restored-final.json`. `scripts/check-t14-toolkit-gate.py` now also content-checks
  the 2026-12-11 deployed receipt.
- the four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) — **DISCHARGED**
  (superseded): `retrieval` is published (`seed/toolkits/retrieval.json`, probe and call
  2026-11-26); `artifacts`, `billing` and `worker_management` v1 are the #450 residue rows
  retired live by decision `01a249c2-3204-708c-b3b2-ba0d36bdbec4` (issue #1610 AGEST.3,
  `toolkits.list` reads each `v1 retired`); `billing_and_licence_reads` is the `internal_action`
  disposition; `erp` was published by #3461 (`seed/toolkits/erp.json` `status: published`, 38
  tools, dated 2026-12-23 serve-route receipt `2026-12-23/14-call-erp.json`) and `jeveration`
  was published by #3439 (`seed/toolkits/jeveration.json` `status: published`, 1 tool, dated
  2026-12-23 T14 probe `2026-12-23/01-probe.json` and call `2026-12-23/14-call-jeveration.json`),
  so the current draft set is `youtube`, `draft_by_design` in
  `docs/evidence/t14/estate-toolkit-drafts.json` (recorded 2026-12-23).
- the 2026-11-26 six-toolkit catalogue vs the live re-measure — **DISCHARGED**: the current
  `docs/evidence/t14/toolkit-catalogue.json` (recorded 2026-12-21, `erp` entry updated
  2026-12-23) records one status or disposition for all 27 subjects (16 published, 1 draft, 10
  disposition) and matches `seed/toolkits/`; `estate-toolkit-remeasure.json` keeps the
  2026-12-10 historical measurement; `2026-12-21/02b-zero-use-after.json` re-measures the live
  published set (408 rows, 15 toolkits, 295 zero-use).

## 2026-12-24 reconciliation — superseding T14 closure review (issue #3610)

After #3439 / merged #3572 published `jeveration`, the superseding closure review
`01a2a8a6-afd1-73dc-a449-4c14c70c5d07` (act pack
`docs/evidence/rework/T14/2026-12-24-jeveration-reconcile/`) restates the current record:
16 published toolkits (including `jeveration`), 1 draft (`youtube`, #3059), the catalogue at 27
entries (16 published / 1 draft / 10 disposition), and the newest zero-use report
`2026-12-23/02b-zero-use-after.json` (`window_days` 30, `since` 2026-11-23T04:09:41.223568607Z;
438 rows covering the 16 published toolkits, 324 flagged zero-use). `## Open items` is `None.`.
It supersedes the 2026-12-24 09:26 review `01a2a75e-eb9d-761e-8c4f-fb848202a177`.
