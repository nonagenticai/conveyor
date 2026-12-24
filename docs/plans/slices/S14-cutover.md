---
slice: S14
title: Independent deployment — deploy, seed, coexist with RM / Planka (FR retired 2026-12-23)
status: rewritten (2026-11-29, #29) — independent deployment and coexistence; FR is retired (2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS); RM/Planka are separate and not a gate
depends_on: [S00, S06b, S12, S13]
spec_sections: ["§3 D1/D7/D8/D13/D16", "§3 D19", "§4.5", "§8 S14", "§9"]
adds_tables: []
adds_actions: []
adds_events: []
adds_modules: []
parity_ids: ALL-USED (signed contract under parity/; acceptance gate parity/native.tsv)
---

# S14 — Independent deployment

Programme project: S14 · issues #8, #29

## 1. Objective

The new conveyor is deployed on its own repository, namespace, database and roles, secret, ingress
host and identity realm; seeded; a fresh tenant runs the required new-product processes; the native
acceptance map passes; one real `agent` task over `/mcp` passes against the deployed service; and
the new service's own rollback is tested.

The old fr / requirements_management / Planka services are **separate systems**. FR is retired
(2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS), so there is no live fr service to
coexist with; RM and Planka remain separate systems, and no change to, inactivity of, or
equivalence with them is a precondition, a step or a gate of this slice. The owner scope correction
of 2026-11-10 is authoritative (`docs/evidence/2026-11-10-plan-audit.md` §Scope correction); SPEC
D1, D7, D13 and D16 are read through it.

## 2. Starting state — preconditions are executable, not asserted

| # | Precondition | Check |
|---|---|---|
| P1 | S13 closed: the native engine, the process catalogue and the retained regression fixtures exist | `test -s docs/evidence/S13-ENGINE.md && test -s docs/evidence/S13-PROCESS.md`; `cargo test -p conveyor-workflow --test trace_diff` |
| P2 | S06b closed: the local agent-task evidence exists | `test -s docs/evidence/S06b-agent-task.md` with a `run_id`, a project id, one decided approval and the imported tool keys (`projects.create`, not `tool.*`) |
| P3 | the contract and its native map | `python3 scripts/check-parity.py --require-native`; the signed contract under `parity/` (its human summary is `parity/SUMMARY.md`) is the capability input; `parity/native.tsv` is the acceptance gate; every `used` id carries an `action:` / `test:` / `replacement:` / `dropped:` disposition. Historical `probe:` entries are provenance, never the gate |
| P4 | the new product's setup is installable (W6) | the install path publishes the process definitions, routing/matrix bindings, capability-agent configuration, knowledge bindings/credentials and schedules, tenant-scoped and versioned; a fresh tenant runs without test-only SQL. Check: `cargo test -p conveyor-store --test process_seed` and `cargo test -p conveyor-actions --test process_catalogue`; a second apply inserts nothing |
| P5 | port 8930 free | `lsof -nP -iTCP:8930 -sTCP:LISTEN` → empty; in-cluster: `kubectl get svc -A -o json \| jq -r '.items[].spec.ports[]?.port' \| grep -x 8930` → empty |
| P6 | the new service's own recovery target exists | the deployment records its `CONVEYOR_GIT_SHA` and image digest (`kubectl -n conveyor get deploy conveyor -o jsonpath='{.spec.template.spec.containers[0].image}'`), and the previous image/config pair is known. A release receipt is produced by §6 step 11, not assumed here |

⚠️ P2 is the **local** S06b evidence. The **live** `agent` task against the deployed conveyor is
S14's gate (§7), not its precondition.

⚠️ P2 proves S06b's tool contract, not the one live at deployment time. Before step 12, import the
deployed `/mcp` tool list into a scratch tenant and compare its op keys and schemas against S06b's
evidence. A difference is a recorded decision, never a silent pass: a renamed tool or a changed
schema strands the agent platform just as surely as a 500.

## 3. Scope

**IN:** repository and CI; namespace/service/database/roles/PgBouncer/secret; image automation;
the new ingress host; the new identity realm and clients; the licence; `migrate --seed` and the W6
install path; the new product's process rehearsals; the native acceptance; a separate `agent`
connection to `/mcp`; coexistence verification; the new service's own rollback.

**OUT:** any change to, inactivity of, copy of, or removal of fr, requirements_management, Planka
or n8n; data migration (D7 — the conveyor starts empty); the old card ledger; old-flow
re-authoring; the old `mcp_server` and the agent's existing registration; `licenses`/`billing`;
`kata-n8n`.

## 4. Source material

| path | read this | carry | do not carry |
|---|---|---|---|
| `SPEC.md` §3 D1/D7/D8/D13/D16/D19, §4.5, §8 S14, §9 | the identity and tenancy rules, the D19 seam, the slice's acceptance | the values in §5 and the gates in §7 | the old-system ordering language in D8/§9; the 2026-11-10 scope correction governs |
| `docs/evidence/2026-11-10-plan-audit.md` §Scope correction, §W6, §V2, §V3, §V4 | the coexistence rule, repeatable setup, native behavioural acceptance, independent deployment, the release receipt | the acceptance shape | replacement assumptions |
| `acceptance/native.toml`, `scripts/acceptance.py`, `.github/workflows/acceptance.yml` | the native harness (#8, PR #483) | the executable contexts and probes | a `docs/cutover/` tree (never committed) |
| `parity/native.tsv`, `scripts/check-parity.py`, `parity/SUMMARY.md` | the native map and the signed contract | the gate and the capability input | historical `probe:` entries as a gate |
| the new product's tests and UI (`crates/*/tests`, `apps/web`) | the V2 workflow checks in §5 | the commands | old-system equivalence |
| the deployment repository's service shapes | the namespace, deployment, service, network policy, secret, PgBouncer, image automation and ingress shapes | the shapes, consumed unchanged | editing the archetype from this repo |
| the historical source maps | product provenance and regression fixtures | the evidence classes | "no traffic" as proof; the 218-item census as a launch checklist |

## 5. Deliverables — fixed values and the workflow table

| Item | Value |
|---|---|
| repo | `nonagenticai/conveyor` (the archived prior repo keeps its historical name; it is not this service) |
| namespace / service | `conveyor` / `conveyor.conveyor.svc.cluster.local:8930` |
| host (D16) | `conveyor.nonagentic.ai` — a **new** host; FR is retired (2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS), so the old `fr.nonagentic.ai` host is gone, not re-pointed |
| DB | `conveyor`; `conveyor_migrate` owns the schema; `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS` |
| URLs | `DATABASE_URL` → PgBouncer; `DATABASE_MIGRATE_URL` → the primary |
| PgBouncer | `conveyor = host=<primary> port=5432 dbname=conveyor pool_size=12` |
| Keycloak (D13) | realm `conveyor`; `conveyor-web` public PKCE; `conveyor-backend` confidential service account |
| licence | `app_key=conveyor`; the active-licence read is synced into `app_licence` |
| ingress | the new host's VirtualService, the cloudflared app host, DNS ensured; the app does its own OIDC |
| agent seam (D19) | `https://conveyor.nonagentic.ai/mcp` (in-cluster `conveyor.conveyor.svc.cluster.local:8930/mcp`); `Authorization: Bearer <tenant licence>` resolves `app_user(kind='agent')`; the decision records `decided_by_kind='agent'`; tools `projects.create|get|close|execute`, `runs.list`, `approvals.list|decide|request`, `cards.get`, `events.list`; the old `mcp_server` and its other backends are untouched |
| andon | the `andon.engage` / `andon.release` actions; the engine reads `andon_state` |
| port | **8930** (never 8000) |

**Evidence tree (in-tree):** `acceptance/native.toml`, `scripts/acceptance.py`,
`.github/workflows/acceptance.yml`; `parity/native.tsv`, `scripts/check-parity.py`; and one
`docs/evidence/RELEASE-<sha>.md`. There is no `docs/cutover/` tree; a receipt that is not in-tree is
recorded as unmet, never asserted.

### The required new-product workflows (V2's shape)

Every row carries a real executable check. A missing required check, zero selected tests, or an
unexpected status fails the gate.

| Workflow | Native surface | Setup | Expected effects | Executable check |
|---|---|---|---|---|
| Fresh-tenant setup (W6) | catalogue + install path | new tenant; `migrate --seed`; the install path; no hand-written SQL | the 70 type files / 280 processes / 350 SOPs, capability agents, routing, schedules; a second run inserts nothing and creates no version 2 | `cargo test -p conveyor-store --test process_seed`; `cargo test -p conveyor-actions --test process_catalogue` |
| Card intake → active → `waiting_approval` → done | `projects.create`, `cards.*`, `runs.create` | board, lane, card type and process installed | card, root run, approval and terminal states; run `succeeded`; one activity row | `cargo test -p conveyor-api --test golden_path the_golden_path_claim_run_gate_approve_finish_and_move_to_done` |
| Process gate → approval → resume → terminal | process + SOP + capability agent | a published process with a gate | the gate parks; the approval resumes; a terminal result and a judge record | `cargo test -p conveyor-api --test mcp_tasks mcp_tasks_lifecycle_is_the_run_lifecycle`; `cargo test -p conveyor-server --test process_gate`; `cargo test -p conveyor-server --test process_step` |
| Cancellation and restart/retry | `runs.cancel`, the job lease | a live run and worker | cancel cascades; a restart/retry makes no duplicate paid call and no overlapping effect | `cargo test -p conveyor-actions --test process_cancel`; `cargo test -p conveyor-server --test run_retry`; `cargo test -p conveyor-api --test jobs_lease_two_workers` |
| Real agent `/mcp` lifecycle | `/mcp` + MCP tasks | a separate agent connection and a tenant licence | import names the operations; `decided_by_kind='agent'`; the approval is answered; completion and closing; a cross-tenant licence is refused with zero mutations | `cargo test -p conveyor-api --test mcp_agent one_licence_principal_task_creates_reads_decides_and_closes`; `cargo test -p conveyor-api --test machine_login` |
| Tenant and role refusals | the action API and `/mcp` | two tenants and two roles | `401`/`403`/`-32602` with no row written | `cargo test -p conveyor-api --test active_tenant`; `cargo test -p conveyor-api --test machine_login` |
| Search relevance | the search surface | a seeded corpus | the relevance eval beats its baseline | `cargo test -p conveyor-api --test search_eval -- --ignored` |
| Required browser flows | the web UI | the deployed app and the OIDC test user; dev-auth disabled | the required screens and refusals work with real OIDC | `npx playwright install chromium`; `BASE_URL="$BASE" npx playwright test -c apps/web/playwright.config.ts` |
| Health and auth surfaces | the app | the deployed service | `/health` 200, `/health/ready` 200, `/design/` 200, `/mcp` 401, `/api/me` 401 | `python3 scripts/acceptance.py --sha "$(git rev-parse HEAD)" --base-url "$BASE"` |
| Coexistence | the new deployment; FR retired (2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS) | the new deployment only | the new namespace/service/database/roles/host/secret are distinct; no `fr` host or workload remains to probe; nothing waits on the old services | `kubectl -n conveyor get deploy,svc`; the database/role assertion; the acceptance probes |

## 6. Build order

1. **Repository and CI.** The repository exists and its CI builds the image; the pipeline runs
   `checks`, the image build and the deploy trigger. Check: the run for the current head is green
   and the image digest is pinned.
2. **Database and roles**, direct on the primary: `conveyor_migrate` owns the schema;
   `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`; the database is new and owned by the migrator.
   New database, new user — never another service's role (D1).
3. **Deploy shape.** Namespace, deployment, service, network policy, secret, the migrator as an
   explicit pre-rollout step, the PgBouncer stanza and the image automation. The cross-namespace
   policies for the MCP call are present; a missing one is a silent refusal. Check:
   `kubectl -n conveyor get networkpolicy,deploy,svc`.
4. **Ingress.** The new host's VirtualService and cloudflared entry; the app does its own OIDC; the
   host is **not** added to the ext_authz required-host allowlist. Check:
   `curl -sf https://conveyor.nonagentic.ai/health`.
5. **Identity and licence.** The realm and both clients; the app row; the tenant licence; one
   `app_licence` sync; one Keycloak test user with a membership (the browser suite logs in with
   real OIDC; dev-auth is refused). Check: the realm reads back and the active licence is present.
6. **Seed and install.** `migrate --seed`, idempotent, no hand-written SQL: the default catalogue
   (70 type files / 280 processes / 350 SOPs), the routing/matrix bindings, the capability agents,
   the knowledge bindings and the schedules; one tenant; the first `super_admin` from its Keycloak
   `sub`; the licence sync. No operational data (D7). Check: the second apply inserts nothing.
7. **Fresh-tenant end-to-end.** Drive one card intake → active → `waiting_approval` → done on the
   new app with native actions only; prove new identities, routes and data ownership. Record the
   card, run, approval and one 204.
8. **Native acceptance.** Run `acceptance/native.toml` and every §5 check. Historical payloads may
   be regression fixtures; they are not a launch census (V2).
9. **Process lifecycle.** A process → gate → approval → resume → terminal result; cancellation and
   restart/retry (V3). Do not compare against old flows.
10. **New-service rollback drill, timed (≤ 15 min).** Record the previous image and configuration
    and the conveyor database recovery point; redeploy the previous image/configuration, restore
    the conveyor database if needed, `kubectl -n conveyor rollout status deploy/conveyor`, a health
    check and one native/agent check. A drill that needs a code change fails. The old services are
    not a rollback target.
11. **Release receipt (V4).** Record the SHA and toolchain, the executed test counts, the workspace
    checks, the served-spec lock check, the production UI build and browser results, the native
    acceptance and the real-dependency results at that one revision, in
    `docs/evidence/RELEASE-<sha>.md`.
12. **Agent integration.** Add a **separate** new-conveyor connection to `agent`; do not change the
    old registration. Import the deployed `/mcp` tool list, use the tenant licence, complete a
    question, an approval and a completion, and check a cross-tenant refusal. The old `mcp_server`
    and the agent's other backends are untouched (D19).
13. **Coexistence verification.** The new host is live; FR is retired (2026-12-23 audit: realm
    `fr` removed, no `fr` workloads or DNS), so there is no old fr host to verify; identities,
    routes, registrations and data ownership remain distinct, and nothing in the new service waits
    on the old services.
14. **Runbook.** The new service's image/configuration/database recovery, with the check that proves
    it runnable. No data migration in either direction.

## 7. Gate

```bash
set -euo pipefail
# Export before running; nothing here hard-codes a credential or a host.
#   export BASE=https://conveyor.nonagentic.ai
#   export TOK=<super_admin bearer>              CARD=<a seeded active card id>
#   export E2E_USER=<the Keycloak test user>     E2E_PASS=<its password>

# 1. The release receipt for the exact revision under test (V4).
sha=$(git rev-parse HEAD)
test -s "docs/evidence/RELEASE-$sha.md"

# 2. The native harness and the native acceptance map.
test -s acceptance/native.toml
python3 scripts/acceptance.py --self-test
python3 scripts/acceptance.py --sha "$sha" --base-url "$BASE"
python3 scripts/check-parity.py --require-native     # parity/native.tsv is the gate

# 3. The V2 workflow checks in §5, including the workspace, the browser suite and search.
cargo test --workspace
npx playwright install chromium
BASE_URL="$BASE" npx playwright test -c apps/web/playwright.config.ts
cargo test -p conveyor-api --test search_eval -- --ignored

# 4. The new app is alive; its auth surfaces refuse correctly.
test "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/health")" = 200
test "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/health/ready")" = 200
test "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/mcp")" = 401
test "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/api/me")" = 401

# 5. Andon on the new app (S06 §5.2).
test "$(curl -s -o /tmp/andon-engage.json -w '%{http_code}' -X POST "$BASE/api/actions/andon.engage/invocations" \
      -H "content-type: application/json" -H "authorization: Bearer $TOK" \
      -d '{"input":{"reason":"release gate"}}')" = 200 && jq -e . /tmp/andon-engage.json >/dev/null
test "$(curl -s -o /dev/null -w '%{http_code}' -X POST "$BASE/api/actions/runs.create/invocations" \
      -H "content-type: application/json" -H "authorization: Bearer $TOK" -d "{\"input\":{\"card_id\":\"$CARD\"}}")" = 409
test "$(curl -s -o /tmp/andon-release.json -w '%{http_code}' -X POST "$BASE/api/actions/andon.release/invocations" \
      -H "content-type: application/json" -H "authorization: Bearer $TOK" -d '{"input":{}}')" = 200 && jq -e . /tmp/andon-release.json >/dev/null

# 6. Coexistence: the new service exists with its own identity. FR is retired (2026-12-23 audit:
# realm `fr` removed, no `fr` workloads or DNS), so there is no live old-fr host to probe here.
kubectl -n conveyor get deploy,svc
test -n "$(kubectl -n conveyor get deploy conveyor -o name)"
# Historical only: the old https://fr.nonagentic.ai/health host is gone with FR (retired 2026-12-23).

# 7. The new-service rollback drill receipt (step 10) is present and timed ≤ 15 min.
test -s docs/evidence/S14-rollback-<date>.md && grep -qE '^minutes: ([0-9]|1[0-5])$' docs/evidence/S14-rollback-<date>.md
```

The gate never asserts the old services' absence, inactivity or non-reachability. A historical
reachability sample is provenance; the native map is what decides acceptance.

## 8. Traps

1. **The archived repository owns the old name.** If the name is ever re-created, the archived repo
   is renamed rather than deleted; history is not forfeited.
2. **FR and its old host are retired (2026-12-23 audit).** Realm `fr` is removed and no `fr`
   workloads or DNS remain; `fr.nonagentic.ai` is gone, not re-pointed. The old-app-host
   coexistence note is historical: `conveyor.nonagentic.ai` is the host, and there is no
   split-brain old host left.
3. **Stranding the agent platform.** D19 replaces the shared HMAC channel with a licence bearer on
   the conveyor's own `/mcp`. The tool surface and the task contract are versioned like an external
   API; a renamed tool or a changed schema is a recorded decision.
4. **No data migration (D7).** The conveyor starts empty; old records are not copied, and a
   produced record is not migrated back.
5. **Rollback is the new service's own** image, configuration and database recovery — never the old
   system's restoration.
6. **The old services are independent.** FR is retired (2026-12-23 audit: realm `fr` removed, no
   `fr` workloads or DNS); RM and Planka remain separate. No inactivity, equivalence or
   reachability check gates this slice.
7. **Historical `probe:` acceptances are provenance.** They are not the acceptance gate; the native
   map is.
8. **The ext_authz allowlist is an enumeration** — the conveyor host is not added to
   `AUTH_REQUIRED_HOSTS`.

## 9. Decisions closed here

1. The archived prior repository is renamed, never deleted; the operator authorises.
2. There is no warm window and no drop point of no return; FR is retired (2026-12-23 audit: realm
   `fr` removed, no `fr` workloads or DNS) and the new service runs independently of the old systems.
3. Deployment is host-parallel: the new host is additive; the old `fr.nonagentic.ai` host is gone
   with FR (retired 2026-12-23) and was never re-pointed.
4. The agent seam is D19: a tenant licence bearer on the conveyor's own `/mcp`; the old
   `mcp_server` and its other backends are untouched.
5. No old data is copied; the conveyor starts empty (D7); recovery concerns its own database.
6. The evidence is the V4 release receipt and the native harness; where a named receipt is absent,
   the row is unmet, never asserted.
7. No observation window and no old-system gate; FR is retired (2026-12-23 audit) and the old
   systems are not this slice's business.
8. FR is retired (2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS); the new service
   has no dependency on any old service.

## 10. Open questions

1. **Who signs the release receipt and the go decision?** Default: George, in writing, after the
   V2 checks and the rollback drill are green.
2. **Is there an observation window?** Default: none; FR is retired (2026-12-23 audit) and the new
   service runs independently.
3. **Are the old repositories or systems changed later?** Default: untouched; any change is a
   separate, later decision.
4. **First `super_admin`** — default `georgedekker`'s Keycloak subject.
5. **Licence minting path** — the measured path: register the app, mint the tenant licence, sync the
   active licence into `app_licence`.
6. **Data migration** — out of scope; default no.
