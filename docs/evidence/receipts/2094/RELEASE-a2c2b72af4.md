<!-- receipt-revision: a2c2b72af481a41b06967e6f69a7be176d568863 -->
<!-- receipt-image: sha256:e08ffda7124921e65fec6f8a9695c9424fad944cde21dff4a16d1d996087d2c2 -->
# Release receipt — `a2c2b72af4` (the deployed revision at 2026-12-10T17:12Z)

Unit: conveyor#2094 · branch `issue/2094-receipts` · measured 2026-12-10T20:57Z.
Programme: tranche 0 — programme integrity. ADM phase/plateau G, unchanged.

This is the **deployed half** at one revision: the deployed identity, the probes that can run at
that revision, and the disposition of every probe that cannot. A probe is `MEASURED` (command and
output) or `GATED` (the missing prerequisite and the exact command). Nothing here is asserted.

## Deployed revision (one revision)

| Field | Value |
|---|---|
| `CONVEYOR_GIT_SHA` (`deploy/conveyor`) | `a2c2b72af481a41b06967e6f69a7be176d568863` (#2126, "study: re-measure §5 after the SRE-grant probe host's retirement") |
| Image | `ghcr.io/nonagenticai/conveyor:latest@sha256:e08ffda7124921e65fec6f8a9695c9424fad944cde21dff4a16d1d996087d2c2` |
| Pods | `conveyor-6bf679fc9-hpcl5` started `2026-12-10T17:12:23Z`; `conveyor-6bf679fc9-tb4vc` started `2026-12-10T17:13:09Z`; 1/1 ready on the deployment |
| Public base | `https://conveyor.nonagentic.ai` |
| Origin | the revision is on `origin/main` (`a2c2b72af4`, commit time `2026-12-10 16:08:44 +0000`) |
| `ca155fada` | **not an ancestor** of the deployed revision — see the `ops-live-proof` runtime item |
| Measured by | `kubectl -n conveyor get deploy conveyor` and `kubectl -n conveyor exec deploy/conveyor -- printenv CONVEYOR_GIT_SHA`, recorded in `deployed-revision.json` |

## Probes

<!-- probe: native-acceptance -->
### native-acceptance — the live native acceptance run

- Status: MEASURED
- Command: `python3 -I scripts/acceptance.py --sha a2c2b72af481a41b06967e6f69a7be176d568863 --branch main --skip-commands`
- Output: `acceptance: PASS — contexts, probes all proved`
- Detail: all 10 required contexts proved on the commit (`checks`, `image`, `service-image`,
  `lint`, `no-private-refs`, `secret-scan`, `design-pack`, `web-gate`, `walk-gate`, `dco`), and
  the manifest covers all 10; the 7 probes returned `/health` 200, `/health/ready` 200,
  `/design/` 200, `/design/data/coverage.json` 200, `/mcp` 401, `/api/me` 401, `/api/issues` 401.
- Exit: 0, at `a2c2b72af4`.

<!-- probe: health-auth -->
### health-auth — the health and auth probe receipts

- Status: MEASURED
- Command: `curl -s -o /dev/null -w '%{http_code}' https://conveyor.nonagentic.ai{/health,/health/ready,/mcp,/api/me,/api/issues,/design,/design/data/coverage.json}`
- Output: `/health` 200 `{"status":"ok"}`; `/health/ready` 200 `{"status":"ok"}`; `/mcp` 401;
  `/api/me` 401; `/api/issues` 401; `/design/` 200; `/design/data/coverage.json` 200 — the
  unauthenticated surfaces refuse, the public surfaces answer.

<!-- probe: andon -->
### andon — the andon action probe receipts

- Status: GATED
- Prerequisite: an operator write into the tenant ops namespace. `scripts/ops-live-proof.sh`
  requires `CONVEYOR_SSH_KEY` and `CONVEYOR_HOST`, and its mitigation step is a **destructive**
  write whose approval is a human decision (the script requests the gate and stops).
- Command: `bash scripts/ops-live-proof.sh inject` then `open`, `triage`, `request`, `wait`,
  `mitigate`, `resolve`, `assert`, `cleanup`, around the human approval.
- Missing: the operator key/host are not present in this session; the approval is a person's.

<!-- probe: coexistence -->
### coexistence — the coexistence verification

- Status: GATED
- Prerequisite: a second independent system with distinct new identities, routes, registrations
  and data ownership (S14's independent-system/coexistence ruling); T0's runtime and deploy half
  (#2018) owns the live window.
- Command: the coexistence run recorded in S14's plan, under distinct tenant identities, reading
  both systems' registrations and data ownership.
- Missing: no second system is deployed for this unit to read.

<!-- probe: rollback -->
### rollback — the rollback drill with a measured duration ≤15 minutes

- Status: GATED
- Prerequisite: an ops window and a disposable target. The rollback is destructive
  (`kubectl -n conveyor rollout undo deploy/conveyor`) and must run through the deployment
  repository and GitOps, not conveyor's applier (P4.2).
- Command: `kubectl -n conveyor rollout undo deploy/conveyor`, timed end to end; the bound is
  ≤15 min, measured from the undo to `/health` at the restored digest.
- Missing: no ops window in this session; the drill is not run as a side effect of a docs unit.

<!-- probe: search-eval -->
### search-eval — the ignored `search_eval` run receipt

- Status: GATED
- Prerequisite: a database at the S07 baseline and `RM_READONLY_URL` for baseline C; the run is
  `#[ignore]`d and heavy, and the box rule keeps full suites off this host.
- Command: `BASELINE=ab cargo test -p conveyor-api --test search_eval -- --ignored --nocapture`;
  `BASELINE=c RM_READONLY_URL="$RM_READONLY_URL" cargo test -p conveyor-api --test search_eval --
  --ignored --nocapture`; `GRID=1 cargo test -p conveyor-api --test search_eval -- --ignored
  --nocapture`.
- Missing: the run belongs to P3 (S07), whose receipt records it; it is not run on this host.

<!-- probe: acceptance-self-test -->
### acceptance-self-test — a per-revision acceptance self-test receipt

- Status: MEASURED
- Command: `python3 -I scripts/acceptance.py --self-test`
- Output: `acceptance self-test: 22/22 refusals and readings`
- Detail: includes `a short page ends the read`, `probes: /health -> 200`, `a transient 503 that
  recovers is reachable`, `a persistent 503 is still refused`, `a 404 is refused without a retry`.
- Exit: 0. The self-test is not a merge gate; it is the per-revision harness check.

<!-- probe: agent-importer -->
### agent-importer — the deployed agent-app task and the agent importer check (S14's gate)

- Status: GATED
- Prerequisite: the agent platform's importer against the deployed `/mcp`, with the tenant's
  sealed licence token (the owner-approved scratch-tenant chain, #2084) — a production licensing
  act.
- Command: `POST https://agent.nonagentic.ai/api/connections/templates/conveyor_mcp/1/mcp-import`
  with `{"system":"conveyor-1"}`, then the deployed agent-app task and the cross-tenant refusal.
- Missing: no sealed `inference.token`/`laya.token` in this session; #2084 owns the mint.

## Verdict

The deployed identity is `a2c2b72af4` / image `sha256:e08ffda7…`, on `origin/main`, 1/1 ready.
The native acceptance, health/auth probes and the acceptance self-test are **measured at that
revision**; the six remaining probes are recorded with their prerequisite and exact command.
The release is **not signed**: the owner/SRO accepts go-live (release-manager never signs).
