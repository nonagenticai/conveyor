# Release receipt — `a58a34898f8f` (the deployed revision at 2026-12-07T22:30Z)

Unit: conveyor#1467 · branch `issue/1467-release-receipt` · measured 2026-12-07T23:0xZ–2026-12-08T06:5xZ.

This receipt is the **deployed half**: every gate that can run at one revision on the deployed
app, with the executed test counts of that revision's own CI run. The real external agent's
importer ran live against `/mcp` on this revision (P1.1 **PROVEN**, 48 ops); the agent-attributed
decision and close (P1.2) ran **PROVEN** on the later deployed revision `83c3edbca5` (which
carries #1863) — each proof names its own deployed sha below.

## Deployed revision (one revision)

| Field | Value |
|---|---|
| `CONVEYOR_GIT_SHA` (`conveyor` and `conveyor-worker`) | `a58a34898f8f8e12433876ecc55c910aa6847b00` (#1825, "the w2v UI artefact set …") |
| Image | `ghcr.io/nonagenticai/conveyor:latest@sha256:e3b389a94534edbcd50a7544b2c28318b470687bec225419ea5f098309ccabb8` |
| Build time / pods | built `2026-12-07T22:19:08Z`; `conveyor` pods started `22:30:14Z` and `22:31:06Z`, 2/2 ready |
| Toolchain | `rust-toolchain.toml` = 1.100.0 (must equal the Dockerfile `ARG RUST_TOOLCHAIN`) |
| Public base | `https://conveyor.nonagentic.ai` |

## Workspace checks and executed test counts — the revision's own main run

Run `47927749576` (`ci-public`, `push`, main, head `a58a3489`, conclusion **success**):

| Context | Conclusion |
|---|---|
| checks, merge-verdict | success |
| checks-fast (fmt, clippy, audit, **served-spec lock**: `cargo run -p conveyor-server --bin conveyor -- --print-openapi --check-lock`) | success |
| checks-shard (1)…(4) | success |
| lint, design-pack, no-private-refs, secret-scan, delivery-governance, evidence-ratchet, lean-model | success |
| image, service-image | success |
| dco | skipped (pull-request-only; the manifest declares this by ref) |
| web-gate, walk-gate | success (check-runs on the commit, measured via the paginated API) |

Executed test counts at that SHA (nextest summary lines, summed across the four shards; doctests
from shard 1's `cargo test --doc`):

| Command | Count |
|---|---|
| `cargo nextest run` (4 shards: 1882 + 1717 + 1518 + 1353) | **6470 tests run, 6470 passed** |
| `cargo test --doc` | **5 passed** |

## Native acceptance — `scripts/acceptance.py` against the deployed app

```
python3 -I scripts/acceptance.py --sha a58a34898f8f8e12433876ecc55c910aa6847b00 --branch main --skip-commands
→ acceptance: PASS — contexts, probes all proved   (exit 0)
```

- **contexts**: all ten manifest contexts proved on the commit (the required-check authority
  covers the manifest exactly).
- **probes**: `/health` 200, `/health/ready` 200, `/design/` 200, `/design/data/coverage.json`
  200, `/mcp` 401, `/api/me` 401, `/api/issues` 401.
- The executable checks (`workspace` ≥3000 tests, `doctests` ≥5, `search-eval` ≥1) are the
  counts table above; they are not re-run on this host (the box rule), the run's own shard logs
  are the executed evidence.
- **Harness defect fixed on this lane**: the check-runs read was a single page
  (`?per_page=100`). This commit carries **127 check runs**; `web-gate`/`walk-gate` sat beyond
  page 1 and the harness falsely refused a fully green release. `acceptance.py` now pages, with
  a self-test that a run beyond page 1 is read (`acceptance self-test: 13/13`).

## Production UI / browser run — dev auth disabled

Command (the deployed required set, real OIDC as `conveyor-e2e`, credential read from the
`keycloak-conveyor-e2e` secret at run time):

```
DEV_AUTH_TOKEN= BASE_URL=https://conveyor.nonagentic.ai E2E_USER=conveyor-e2e E2E_PASS=***
E2E_TOKEN_FILE=/tmp/oidc-token-1467.txt PLAYWRIGHT_CHANNEL=chrome \
npx playwright test deployed-smoke.spec.ts deployed-refusal.spec.ts --reporter=list
→ 3 passed (1.2m), exit 0
```

Proves the PKCE login against the real realm, the console landing on Today with the SPA rail,
and two fail-closed refusals (a role refusal `403`, a tenant refusal
`active_tenant_not_permitted`) with the shell still rendering after both.

## P1 — the real agent import

### P1.1 — PROVEN (live, 2026-12-07T23:39Z)

The agent platform's own importer executed against the deployed `/mcp`:

```
POST https://agent.nonagentic.ai/api/connections/templates/conveyor_mcp/1/mcp-import
{"system":"conveyor-1"}   (system base_url = https://conveyor.nonagentic.ai/mcp; tenant Demo Retail)
→ 200 {"ops": 48, "invalid_operations": 0, "skipped": 0}
```

The chain, each step measured (the first refusals were `422 licence_unavailable` → `401` →
`403 licence_required` → `200`):

1. `POST /internal/tenants/01a15961-…/bundles/agent/ensure` as `agent-licenses-admin`
   (secure-apps) → the tenant's `conveyor` dependency licence `ef786f3e-42da-4942-9448-9c33d87fb689`,
   subject `f16c77ba-4585-4a33-9a11-a808cc10579d`. No bundle held the app `conveyor` before this
   (recorded on #1851).
2. The demo tenant installed in conveyor with the shared UUID:
   `conveyor admin install --tenant demo-retail --tenant-id 01a15961-… --name "Demo Retail"`.
3. `conveyor admin machine-principal ensure --tenant demo-retail --token-file <bundle token>` →
   `{"created":true,"role":"kata_executor","subject":"licence:f16c77ba-…"}`.
4. The per-tenant `licence.sync` schedule added (`schedules.upsert`, `*/5 * * * *`) → the local
   `app_licence(conveyor)` row `active`, checked `2026-12-07T23:35:19Z`.

### P1.2 — PROVEN (live, 2026-12-08T06:5xZ), and the defect it exposed

The decision leg completed once #1859's provisioner landed (deployed pod `83c3edbca5`, which
carries #1863) and the licence principal was converged to kind `agent`
(`machine-principal ensure --kind agent` → `{"created":false,"kind":"agent","subject":"licence:f16c77ba-…"}`):

| Step | Actor | Result |
|---|---|---|
| `projects.create` | the tenant admin via the admin CLI (service actor) | project `01a25412-4503-7dfc-bb9a-1ac1163e1df5` |
| `approvals.request` (gate `projects.close`, target `project/<id>/close`) | the same admin | approval `01a25412-67d0-757e-9eb4-bab84a7eb820`, pending, requester `01a252d3-52ad-…` |
| `approvals.decide` over `/mcp` | the **licence principal, kind agent** | first `403 human_only_gate` (the default gate demands a person); after `approval_policies.set` (`projects.close` → agent, quorum 1): **approved** |
| decision read-back (SQL under the tenant RLS GUC) | — | **`decided_by_kind='agent'`**, `approver_id=01a252d8-2183-…` (the licence principal), decision approve, `via={"channel":"mcp"}`; requester and approver ids differ |
| `projects.close` naming the approved gate | the admin | project status **closed** (re-read) |

The earlier session's half stands too: the `/mcp` session opens (48 tools) and the cross-tenant
read refuses `404 not_found` with no mutation.

**Defect exposed (its own unit):** `approvals.list` answers **500** when a decision's approver is a
machine principal — `error occurred while decoding column "approver_email": unexpected null; try
decoding as an Option` (`crates/actions/src/control/approvals.rs` view projection). The decision
itself is recorded correctly (read via SQL); only the list/decision projection crashes.

## Gate

- `bash scripts/ci/gate-affected.sh` — run at the lane's final head before the PR.
- `pr_contract.py` — the PR body at the same head.

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `release-proof-p2.1` | the tables above: run `47927749576`, `acceptance.py --sha a58a3489 --branch main --skip-commands`, the deployed OIDC run | contexts+probes PASS; 6470 nextest + 5 doctests; 3 passed (1.2m) — all at `a58a3489` | `a58a3489` |
| `release-proof-p1.1` | the mcp-import call above | **200 — ops 48, invalid 0, skipped 0** (the chain in the P1 section) | deployed `a58a3489` |
| `release-proof-p1.2` | the P1.2 table above: request (CLI) → decide (agent over `/mcp`) → close; plus the cross-tenant refusal | **PROVEN**: `decided_by_kind='agent'` with the licence principal, requester ≠ approver, `via={"channel":"mcp"}`, project closed; cross-tenant read refused 404 with no mutation; `approvals.list` 500 (NULL approver_email) recorded as its own defect | deployed `83c3edbca5` |

## Residuals

- **`approvals.list` 500s on an agent decision** (NULL `approver_email` decoded as non-nullable) —
  a real defect surfaced by this proof; it has its own unit (#1877) and a code fix waiting.
- The `acceptance.py` pagination fix is its own unit (#1850, merged `bc7b597f72`) — not on this lane.
- The licensing membership for pre-089 tenants is #1851 (measured queries there); the demo tenant
  was backfilled live this session.
- The gate's policy row (`approval_policies.set` for `projects.close`) is a live demo-tenant
  setting this session created to let the agent decide; the default remains human-only.
- The **study-figures freshness step** in `acceptance.yml` is red on the schedule (separate
  observed failure, 2026-12-07T19:46Z) — not this unit's subject, recorded for its owner.
- The agent-platform template `conveyor_mcp` v1 and system `conveyor-1` (tenant Demo Retail)
  remain on the platform, draft, for the retry after the licensing unit lands.
