# Release receipt — `a58a34898f8f` (the deployed revision at 2026-12-07T22:30Z)

Unit: conveyor#1467 · branch `issue/1467-release-receipt` · measured 2026-12-07T23:0xZ–23:2xZ.

This receipt is the **deployed half**: every gate that can run at one revision on the deployed
app, with the executed test counts of that revision's own CI run. P1 (the real external agent
import) is **NOT PROVEN** and is recorded here as a named blocker, not elided.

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

## P1 — the real agent import: NOT PROVEN (blocked, named)

The agent platform's own importer was executed against the deployed `/mcp`:

```
POST https://agent.nonagentic.ai/api/connections/templates/conveyor_mcp/1/mcp-import
{"system":"conveyor-1"}   (system base_url = https://conveyor.nonagentic.ai/mcp, transport mcp,
                           auth_kind licence_bearer; tenant Demo Retail 01a15961-…)
→ 422 {"code":"licence_unavailable","message":"The conveyor licence cannot be minted right now."}
```

**Root cause (measured on the live licensing primary):** the agent mints a licence for
`App::Conveyor` (`agent/crates/agent-api/src/connectors/runtime.rs:388`), but **no bundle
contains the app `conveyor`**:

```
select b.key from bundle_app ba join app a on a.id=ba.app_id join bundle b on b.id=ba.bundle_id
  where a.key='conveyor';           -- no rows
```

The app row, its standard plan and its issuer exist (seeded by #1806, live); the tenant holds the
`agent` bundle (whose only member is `agent`); the `conveyor` bundle's members are coding, kag,
laya, procedures, requirements, secrets, skill-builder and workers — not `conveyor`. The mint
therefore finds no held bundle for the app and the import refuses. Unblocking unit: **the
conveyor app joins a bundle the tenant holds** (or the per-tenant `svc:<tenant>:conveyor` shape
the agent-proof tenant documents), seeded in `apps/licenses` and deployed; then this import is
re-run and P1's two scenarios are recorded here.

## Gate

- `bash scripts/ci/gate-affected.sh` — run at the lane's final head before the PR.
- `pr_contract.py` — the PR body at the same head.

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `release-proof-p2.1` | the tables above: run `47927749576`, `acceptance.py --sha a58a3489 --branch main --skip-commands`, the deployed OIDC run | contexts+probes PASS; 6470 nextest + 5 doctests; 3 passed (1.2m) — all at `a58a3489` | `a58a3489` |
| `release-proof-p1.1` | the mcp-import call above | **blocked**: 422 `licence_unavailable`; no bundle holds app `conveyor` | — (to record after the licensing unit) |
| `release-proof-p1.2` | the `/mcp` session (question → approval → completion, licence attribution) | not started — waits on P1.1 | — |

## Residuals

- **P1 waits on the licensing bundle membership** (a new unit with the measured queries above).
- The `acceptance.py` pagination fix ships with this lane; the daily acceptance schedule reds on
  commits with >100 check runs until it is on main.
- The **study-figures freshness step** in `acceptance.yml` is red on the schedule (separate
  observed failure, 2026-12-07T19:46Z) — not this unit's subject, recorded for its owner.
- The agent-platform template `conveyor_mcp` v1 and system `conveyor-1` (tenant Demo Retail)
  remain on the platform, draft, for the retry after the licensing unit lands.
