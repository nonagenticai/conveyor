# RESL — the closure live proofs at the deployed revision

Unit: conveyor#2237 · measured 2026-12-11 · branch `issue/2237-closure-live-proofs`.
Deployed: `a1c2463f22575a160ac0f1fc17c7fe962745bccb`, image `sha256:07b55a45…`, 2/2 ready
(`deployed-revision.json`). A probe is MEASURED (command and output), FAIL (a run that did not
pass, with its output), GATED (the missing prerequisite and the exact command), HANDED-OFF (an
owner decision) or DECISION-REQUIRED. A GATED row is never counted as met.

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

- Status: HANDED-OFF
- Owner decision 2026-12-11: the mirror PR leaves this unit; programme-manager owns it.
- Command: `make verify` in `nonagenticai/nonagentic_homepage`, then its own PR.

<!-- probe: RESL.3 -->
## RESL.3 — the S07 artefact-standard re-run

- Status: FAIL (the re-run ran; it does not pass)
- Command: `python3 -I scripts/verify-project.py --project S07 --snapshot <live design data>
  --kind snapshot` (snapshot fetched from `https://conveyor.nonagentic.ai/design/data/*.json` and
  `/design/docs/outputs.js` at the deployed revision)
- Output: `FAIL S07-artefact-standard — 3 mandatory artefact package(s) open:
  std-pmp-closure-review-s07:S07, std-pmp-project-brief-s07:S07,
  std-togaf-architecture-artifact-s07:S07`; the other S07 checks pass except `S07-charter`
  (a command check, not run in snapshot mode). `S07: red — 18 checks, 3 failures`.
- Consequence: the S07 artefact standard is open work, not merely a re-run owed.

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
- andon: GATED — `scripts/ops-live-proof.sh` requires `conveyor-ctl`, which is absent from this
  host, and its mitigation is a destructive write whose approval is a person's. The fixture was
  not injected: without the CLI the incident lifecycle could not be opened and the failing pod
  would linger. Command: `bash scripts/ops-live-proof.sh inject → open → triage → request`, then a
  human decides, then `wait → mitigate → resolve → assert → cleanup`.
- coexistence: GATED — no second independent system is deployed to read.
- rollback: GATED — an ops window and a disposable target are required; the rollback must run
  through the deployment repository and GitOps.
- agent-importer: GATED — needs the tenant's sealed licence token and the agent platform's
  importer.

<!-- probe: RESL.5 -->
## RESL.5 — the S21 licence-gated legs

- Status: PARTIAL — measured: both upstream endpoints answer with the tenant's stored credential;
  GATED: the two ignored legs (a real provider completion).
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

- Status: GATED — the prerequisite is now satisfiable, the operator CLI is not.
- Content check (measured): `git merge-base --is-ancestor fa0ba44ace a1c2463f22` exits 0 and
  `crates/actions/tests/destructive_gate.rs` is tracked at the deployed sha. `ca155fada` itself is
  unreachable from main; its tree is identical to `ca639fe64b` on a rescue branch, and the #526
  rework merge `fa0ba44ace` carries the content.
- Gated: `bash scripts/ops-live-proof.sh` requires `conveyor-ctl` (absent on this host) and a
  human approval for its destructive mitigation.

<!-- probe: P8 -->
## P8 — the package C live scenarios

- `STRATA.1`, `STRATA.2`, `STRATA.5`: GATED — the live tenant has no `strata_rag` service
  endpoint configured (`service_endpoint.list` names inference, tts, asr, image_gen, video_gen,
  vlm, ocr, laya only).
- `STRATA.6`: GATED — the check needs a tenant bearer; the deployed registry is readable, but the
  machine token holds no scopes (measured in #2143).
- `REL.1`: GATED — `scripts/verify-claims.py` has no `--claim` flag; the issue's command is stale
  and must name the script's real interface.
- `REL.3`: GATED — same as RESL.5.
- `REL.5`, `REL.6`: GATED — a clean `conveyor-e2e` environment and the deployed MinIO.
- `REL.7`: GATED — same as RESL.7.
- `REL.8`: GATED — an ops window and a disposable tenant; destructive.
- `UI.16`: GATED — the release acceptance harness's 1k-card fixture.
- `SEED.3`: GATED — a sealed `laya.token` in the test environment.

## Verdict

At `a1c2463f22`: the deployed identity, the native acceptance, the health/auth matrix, the
acceptance self-test, both upstream reachability probes and the T19 read-back are **measured**.
The S07 artefact standard **fails** (3 open packages). The rest are **gated** on an operator CLI
absent from this host, a sealed token not readable here, a second system, an ops window, or an
owner decision. No GATED row is counted as met; no receipt is invented.
