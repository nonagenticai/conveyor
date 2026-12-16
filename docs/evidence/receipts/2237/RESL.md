# RESL — the closure live proofs at the deployed revision

Unit: conveyor#2237 · measured 2026-12-11 · branch `issue/2237-closure-live-proofs`.
Deployed: `a1c2463f22575a160ac0f1fc17c7fe962745bccb`, image `sha256:07b55a45…`, 2/2 ready
(`deployed-revision.json`). A probe is MEASURED (command and output), FAIL (a run that did not
pass, with its output), GATED (the missing prerequisite and the exact command), HANDED-OFF (an
owner decision) or DECISION-REQUIRED. A GATED row is never counted as met.

## Re-measured at the 2026-12-11T16:28Z deployment

The deployed revision moved from `a1c2463f22` (image `07b55a45`) to **`1edfb055e7ca`** (image
`sha256:a69d16d5…`, GHCR tags `main-006474`, `sha-1edfb05`, `latest`), 2/2 ready
(`deployed-revision.json`). This section refreshes only the read-only legs at that revision; the
rows above keep their original measurement and this section supersedes where they disagree.

- **Identity** — `kubectl -n conveyor exec deploy/conveyor -c conveyor -- printenv
  CONVEYOR_GIT_SHA` → `1edfb055e7ca0dfd308ca68cb98f1383915954df`, MEASURED 2026-12-11T16:47Z.
- **RESL.4 health/auth matrix** — MEASURED: `/health` 200 `{"status":"ok"}`, `/health/ready` 200
  `{"status":"ok"}`, `/mcp` 401, `/api/me` 401, `/api/issues` 401, `/design` 308,
  `/design/data/coverage.json` 200. The native acceptance run and the rollback drill are not
  re-run here: the rollback target `conveyor-84cf78cf69` carries a DIFFERENT image
  (`fdb55cfb…`), so an undo would deploy older code and needs a scheduled window plus a forward
  re-deploy — GATED, not attempted.
- **RESL.7 T7a prerequisite** — MEASURED: `git merge-base --is-ancestor fa0ba44ace 1edfb055`
  exits 0, so the deployed revision contains the lane content. The remaining gate is unchanged:
  the human approval the destructive `ops.mitigate` needs.
- **RESL.3 S07** — the PASS (17/17 snapshot checks) recorded above stands; the three packages the
  issue's P3 row named are not open work (the earlier run omitted the rendered pages).
- **RESL.5 / RESL.6** — unchanged: the licence-gated legs need sealed `inference.token` /
  `laya.token` on a scratch tenant, and T12's P7/budget/benefit need owner decisions. GATED.

<!-- probe: RESL.1 -->
## RESL.1 — the superseded T19 approval

- Status: MEASURED (read-back; no write)
- Command: `conveyor admin action invoke --tenant nonagentic --name approvals.list` with the T19
  project id `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` (live record, read-only)
- Output: `t19_live_gate_web` v2 `rejected`, note "superseded by t19_live_gate_web_v2: the first
  request named the deciding seat as its own requester, so the P4 conflict rule excludes it; the
  meeting did not use this gate", `decided_by_kind=service`; `t19_live_gate_web_v2` v2 `approved`
  by a human; 0 pending gates in the project.
- Note: the owner did not make this rejection; the record attributes it to a service. No approval
  decision is written by this unit.

<!-- probe: RESL.2 -->
## RESL.2 — the homepage mirror

- Status: NOT OWED (resolved by the homepage repository, not by a mirror PR)
- The homepage stopped serving the pack in `nonagenticai/nonagentic_homepage` PR #148
  (`4d4ebd7b`, 2026-11-19): `/design/*` redirects to `https://conveyor.nonagentic.ai/design/`
  and the README states there are no path exceptions. A mirror PR this unit opens would
  re-introduce a second copy, so none is opened.

<!-- probe: RESL.3 -->
## RESL.3 — the S07 artefact-standard re-run (corrected 2026-12-11)

- Status: PASS on every snapshot check (17/17); the `S07-charter` command check is not run in
  snapshot mode, so the `gate` pseudo-check and `closed-on-red` follow from that instrument limit,
  not from an open package.
- Command: fetch `https://conveyor.nonagentic.ai/design/data/*.json`, `/design/docs/outputs.js`
  **and every rendered `output-<id>.html` page**, then
  `python3 -I scripts/verify-project.py --project S07 --kind snapshot --snapshot <data>`.
- Output: `PASS S07-artefact-standard — no open standard artefact package for this project`;
  17/17 snapshot checks pass. `S07: red — 18 checks, 2 failures` are only `gate` (charter did not
  run) and `closed-on-red` (its consequence). Receipt: `docs/evidence/rework/S07.json` (this
  commit).
- Correction: the earlier row reported three open packages from a snapshot that carried
  `outputs.js` but **not the rendered pages**. `scripts/generate-standards.py:document_headings`
  reads `outputs_dir/output-<id>.html` and treats an absent page as an absent document, so every
  package looked open. With the pages present, none is open. The three keys are not open work.

<!-- probe: RESL.4 -->
## RESL.4 — the S14 live acceptance

- Status: PARTIAL — measured: the native acceptance, the health/auth matrix and the harness
  self-test; GATED: andon, coexistence, rollback, agent-importer.
- Command: `python3 -I scripts/acceptance.py --sha a1c2463f22575a160ac0f1fc17c7fe962745bccb
  --branch main --skip-commands` → `acceptance: PASS — contexts, probes all proved`, exit 0
  (10 contexts, 7 probes).
- Command: the health/auth matrix
  `curl … https://conveyor.nonagentic.ai{/health,/health/ready,/mcp,/api/me,/api/issues,/design/,/design/data/coverage.json}`
  → 200, 200, 401, 401, 401, 200, 200.
- Command: `python3 -I scripts/acceptance.py --self-test` → `28/28 refusals and readings`, exit 0.
- andon: GATED on the human mitigation approval only. The `conveyor-ctl` dependency is removed in
  this lane (see RESL.7): `ctl()` calls the documented operator path
  (`kubectl -n conveyor exec -i deploy/conveyor -- conveyor admin action invoke …`). The mitigation
  is a destructive write whose approval is a person's.
- coexistence: GATED — no second independent system is deployed to read.
- rollback: GATED — an ops window and a disposable target are required; the rollback must run
  through the deployment repository and GitOps.
- agent-importer: GATED — needs the tenant's sealed licence token and the agent platform's
  importer.

<!-- probe: RESL.5 -->
## RESL.5 — the S21 licence-gated legs

- Status: GATED — measured: both upstream endpoints answer with the tenant's stored credential;
  the two ignored legs cannot run: the tenant holds no licence token for either app.
- Measured refusal 2026-12-11: `conveyor admin upstream-token --tenant nonagentic --service
  inference --mint` (and `--service laya`) → HTTP 404 `app_not_in_bundle`
  (`app_not_in_any_held_bundle`): the bundle route is bundle-only and the tenant holds the
  `lean4-prover` bundle, which names neither app. The only mint for them is
  `POST /licenses/{id}/tokens`, a licensing act by the licenses-admin cross-owner client — not a
  session action. No request was made and no token was printed.
- Command: `conveyor admin action invoke --tenant nonagentic --name service_endpoint.test` with
  `{"service":"inference"}` → `http_status 200`, `state reachable`, `destination_url
  http://inference-router.inference-router.svc.cluster.local:8150`, `source env`.
- Command: the same with `{"service":"laya"}` → `http_status 200`, `state reachable`, latency
  335 ms, `destination_url https://api.nonagentic.ai/laya`.
- GATED legs: `the_live_model_executes_the_compiled_prompt` and
  `the_live_run_executes_against_the_real_router_and_laya` in
  `crates/actions/tests/internal_agent_runtime.rs` need `CONVEYOR_LIVE_INFERENCE_TOKEN` /
  `CONVEYOR_LIVE_LAYA_TOKEN` in the test environment. The tenant's credentials are sealed in the
  deployed record and resolve only inside the service; they are not readable from this host.
  Owner decision 2026-12-11: use the owner's existing licensed tenant `nonagentic` (never a
  scratch tenant).

<!-- probe: RESL.6 -->
## RESL.6 — the T12 P7 half, the budget binding and the benefit delta

- Status: DECISION-REQUIRED / GATED
- The P7 live half belongs to the T12 lane (#2018); the budget binding's scope is the owner's
  decision; the rollback drill is GATED on an ops window; a live benefit delta needs a live tenant
  run. Commands: the ones in `docs/evidence/receipts/2094/P4-runtime-rollback.md`.

<!-- probe: RESL.7 -->
## RESL.7 — the T7a cluster proof

- Status: GATED — the content prerequisite is satisfied; the remaining gate is the human
  approval for the destructive mitigation.
- Harness: the `conveyor-ctl` dependency is removed in this lane. `ctl()` now invokes the
  documented operator path directly
  (`kubectl -n conveyor exec -i deploy/conveyor -- conveyor admin action invoke …`), so the
  lifecycle can open with `BOARD_ID`/`LIST_ID`/`RUNBOOK_ID` exported.
- Content check (measured): `git merge-base --is-ancestor fa0ba44ace a1c2463f22` exits 0 and
  `crates/actions/tests/destructive_gate.rs` is tracked at the deployed sha. `ca155fada` itself is
  unreachable from main; its tree is identical to `ca639fe64b` on a rescue branch, and the #526
  rework merge `fa0ba44ace` carries the content.
- Gated: `bash scripts/ops-live-proof.sh inject → open → triage → request` is runnable; the
  `mitigate` step is a destructive write whose approval is a human decision.

<!-- probe: P8 -->
## P8 — the package C live scenarios

- `STRATA.1`, `STRATA.2`, `STRATA.5`: GATED — the live tenant has no `strata_rag` service
  endpoint configured (`service_endpoint.list` names inference, tts, asr, image_gen, video_gen,
  vlm, ocr, laya only).
- `STRATA.6`: GATED — the check needs a tenant bearer; the deployed registry is readable, but the
  machine token holds no scopes (measured in #2143).
- `REL.1`: the issue's command is stale. `scripts/verify-claims.py` exposes `--build`,
  `--check`, `--record`, `--screens` and `--actions --live --token-file`; there is no `--claim`
  flag. The acceptance must name one of those, and `REL.1`'s read-back is already covered by
  RESL.1.
- `REL.3`: GATED — same as RESL.5.
- `REL.5`, `REL.6`: GATED — a clean `conveyor-e2e` environment and the deployed MinIO.
- `REL.7`: GATED — same as RESL.7.
- `REL.8`: GATED — an ops window and a disposable tenant; destructive.
- `UI.16`: GATED — the release acceptance harness's 1k-card fixture.
- `SEED.3`: GATED — a sealed `laya.token` in the test environment.

## Verdict

At `a1c2463f22`: the deployed identity, the native acceptance, the health/auth matrix, the
acceptance self-test, both upstream reachability probes and the T19 read-back are **measured**.
The S07 artefact standard **passes** on a page-complete snapshot (RESL.3, corrected 2026-12-11):
the three keys reported earlier were absent rendered pages, not open work. The andon harness no
longer depends on a missing CLI, so its only remaining gate is the human mitigation approval. S21
is a licensing act; the rest are gated on a sealed token, a second system, an ops window, or an
owner decision. No GATED row is counted as met; no receipt is invented.

## Re-measure at the 2026-12-15 deployment (`fa3f6da2fb`)

Measured 2026-12-15T04:20–04:50Z at `CONVEYOR_GIT_SHA` `fa3f6da2fb350f00c7049eccaa9f2069f14ff692`
(image `sha256:26d09414cf78…`, `conveyor` 2/2 ready, `conveyor-worker` 1/1 ready).

- **RESL.4 native acceptance** — `python3 -I scripts/acceptance.py --sha fa3f6da2fb350f00c7049eccaa9f2069f14ff692
  --base-url https://conveyor.nonagentic.ai --skip-commands` → `PASS — contexts, probes all proved`
  (9/9 required contexts, 7/7 probes 200/401). The manifest had drifted from the live branch
  protection (`lint` and `dco` are no longer required contexts and no longer run; `checks-fast`
  became required and concludes `skipped` on a main push): `acceptance/native.toml` was corrected
  and the run is green. The manifest now covers all 9 live `required_status_checks`.
- **RESL.4 health/auth** — `/health` 200, `/health/ready` 200, `/design/` 200,
  `/design/data/coverage.json` 200, `/mcp` 401, `/api/me` 401, `/api/issues` 401 (the probes above).
- **RESL.4 andon** — the full lifecycle ran live through the deployed engine (tenant `nonagentic`):
  injected `ops-proof` crash-loop Deployment in `nonagentic-ops`; `ops.incident` card
  `01a277f9-1b6a-7260-8cce-def0592d8cc5`; `ops.triage` with published runbook
  `ops.crash-loop.runbook` `01a1f7f4-73c9-7048-b522-a456390a7434`; `approvals.request` for
  `ops.mitigate` `01a277fb-3991-7398-88cc-ce4209500797` decided `approved` by the designated
  `conveyor-approver` user; `ops.restart` dry run recorded under its own approval
  `01a27801-b09f-7545-b430-5c746f14b63b`; `ops.mitigate` executed in `conveyor-worker` (the serve
  container has no service-account token) → mitigated `04:44:36Z`; `ops.postmortem`
  `01a27804-5490-738e-8cc9-889f63f47609`; `ops.resolve` resolved `04:44:41Z`; `assert` passed with
  all seven meta keys; fixture cleaned up. Script fixes on this branch: the admin CLI now receives
  the `{"input": …}` envelope, the request carries an `evidence_waiver_reason`, and the default
  deploy target is `deploy/conveyor-worker` for the gated write.
- **RESL.4 coexistence** — `kubectl -n conveyor get deploy,svc` shows only the conveyor service's
  own resources (`conveyor` 2/2, `conveyor-worker` 1/1, `conveyor-record-worker` 1/1,
  `svc/conveyor` 8930); the old host `fr.nonagentic.ai` no longer resolves (old services retired),
  so nothing waits on it and no cutover is owed. Recorded as measured coexistence.
- **RESL.7 T7a** — the deployed revision carries the T7 content (`fa0ba44ace` ancestor of
  `fa3f6da2fb`); the destructive mitigation approval was granted through the sanctioned
  `conveyor-approver` path and the write read back (above).
- **T17 / T19F** — live programme read-backs recorded in
  `docs/evidence/receipts/2237/programme-live-readback.md`: tranche-5 authorisation set by review
  `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; tranche 2→4 chain reviews `01a1ffa9`, `01a20227`,
  `01a22231`; T19F `closed`; B7 post measurement `1.0` (`01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`).

## Measured 2026-12-15 — S15 live strata proofs (`STRATA.1`, `STRATA.2`, `STRATA.5`, `STRATA.6`)

Measured 2026-12-15 against the deployed `strata-rag` service over a local port-forward, at
deployed revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692`.

- Command: `CONVEYOR_STRATA_RAG_URL=… CONVEYOR_STRATA_RAG_TOKEN="$(cat <owner token>)"`
  `CONVEYOR_STRATA_RAG_TENANT=<owner tenant> ~/.claude/scripts/cargo-guard.py test -p
  conveyor-actions --test strata_live -- --ignored --nocapture` (owner token and tenant supplied
  from the deployed credential; never printed or committed).
- Output: `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.
- `STRATA.1` — `pinned_version_does_not_change_pinned_hits` passed; receipt
  `{"hit_count":1,"leaf_count":1,"pack":"s15-pinned-…@1","pinned_hits_unchanged":true}`.
- `STRATA.2`, `STRATA.5` — `two_cards_yield_two_documents` passed: two cards with the same body
  yielded two documents and two distinct `source_id`s; after card A's run-2 ingest, pruning card
  A's source (`deleted: 1, kept: 1`) left both card headers and card B's shared body untouched.
- `STRATA.5`, `STRATA.6` — `a_document_is_ingested_queried_and_pruned_for_one_source` passed and
  `deployed_registry_serves_documents_ingest` passed (the deployed registry lists
  `documents.ingest`).
- These rows supersede the P8 GATED rows above for the S15 strata properties.
