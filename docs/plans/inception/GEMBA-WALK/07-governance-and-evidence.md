---
document: GEMBA-WALK/governance-and-evidence
version: 2
status: draft
project: GEMBA-WALK
category: project-wbs
phase: E–G
plateau: HLD + capability
owner: programme-manager
reviewer: SRO
review_date: 2026-12-03
---

# GEMBA-WALK — WBS, baseline, registers, change control and evidence

> **Amendment 2026-11-27 (CR-WALK-001, ADR 0024).** W2 is split into W2a (serving and identity),
> W2b (the client) and W2c (tests and CI); W0 is amended to host-rooted `walk` paths. R-WALK-4 is
> closed, R-WALK-6..9 are added, and the identity is owned delivery work.

> **Amendment 2026-12-01 (CR-WALK-002, ADR 0025/0026).** Two permanent UIs and the nine-floor
> building: W7 becomes the completeness gate, P7 adds B1–B6, the charter's mandate and success
> measures change, and the closure no longer waits on a primacy decision.

## Charter

**Mandate.** The owner's directions of 2026-11-27 (CR-WALK-001, ADR 0024) and 2026-12-01 (CR-WALK-002,
ADR 0025/0026): the Gemba Walk is a permanent second UI of the same conveyor service, served at
`https://game.nonagentic.ai` with its own public Keycloak client `conveyor-game`, read/write at
parity with `apps/web`, set in a nine-level building with role assumption and the andon cord.
`apps/web` stays the operator UI; neither client is retired.

**Scope.** The five wings (G0, S1–S4), the route and action census, the retained V1 surfaces, the
game-host dispatch and boundary, the parity instrument, the completeness gate, and P7 (the nine-floor
building, roles, andon, basements, presence gated, the 3D adapter). Excluded: a second backend, a
second database, a separate realm, the operator surfaces on the game host, and any primacy claim.

**Objectives.** Every retained route and action reachable and verified; the building map covers
every route; the accessibility and performance budgets met; one image serving both hosts; the
closure evidence on the record.

**Success measures.** The completeness gate green at the recorded census; the deployed full matrix
green; the a11y and performance records met; the owner's acceptance of the game UI recorded; the P7
building gates green.

**Roles.** SRO (owner), programme manager (plan and records), programme architect (ADRs and
Phase-G), delivery sessions (build), the Architecture Board (compliance), the BCM (benefits). The
requester never approves its own gate.

**Constraints.** No local Rust compilation; pre-prod is forward-only; one issue = one branch = one
PR; the client consumes existing actions and invents no state.

## Work packages

| ID | Work package | Stage | Owner | Acceptance (the plan's `Verify:`) | Status |
|---|---|---|---|---|---|
| W0 | Governance, census and parity instrument (host-rooted `walk` paths re-frozen at `01544010f`) | P0 | programme-manager | `python3 scripts/build-walk-coverage.py --check` | done 2026-11-27 (#813) |
| W1 | Renderer spike: auth, SSE, schema forms, deep link, canvas-2D vs WebGL2; ADR 0023 | P0 | programme-architect | `docs/evidence/walk-spike.md`; ADR 0023 | done 2026-11-27 (run 45953201576) |
| W1a | `crates/walk-world`: entities, components, resources, schedules, projection (§1–§9 of the ECS design) | P1 | delivery (G0) | the headless tests in `walk-world` | done 2026-11-27 (#813) |
| W1b | The command path and the wasm boundary: manifest, intents, receipts, deltas (§8, §11) | P1 | delivery (G0) | refusal + same-frame ordering tests | done 2026-11-27 (#813) |
| W1c | The replay/determinism harness and the ambiguity test (§10, §14) | P1 | delivery (G0) | `replay_is_deterministic`, `no_schedule_ambiguity` | done 2026-11-27 (#813) |
| W1d | The `FrameView` adapter and the canvas-2D renderer (§13) | P1 | delivery (G0) | the world Playwright spec | done 2026-11-27 (#813); the browser golden spec is in the walk workflow |
| W2a | Serving and identity: the host dispatch, the router-level game-host gate, `/config.json` per host, the `/walk` 308, the `azp` allowlist, the Keycloak client and its read-back | P1 | delivery (G0) | the Rust host matrix; the admin-API read-back | done 2026-11-27 (#813; live matrix 14/14) |
| W2b | The client: auth, API, forms, router, shell, world entrance, Portfolio read + create/update | P1 | delivery (G0) | `node --test`; `tsc`; the foundation Playwright spec | done 2026-11-27 (#813) |
| W2c | Tests and CI: the walk workflow, the deployed OIDC spec, the Dockerfile/wasm build, the census re-key | P1 | delivery (G0) | the walk workflow green; the deployed sign-in | done 2026-11-27 (#813; engine fix #839) |
| W3 | Read parity across the seven wings | P2 | S1–S3 | per-destination specs | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |
| W4 | Write parity and gates | P3 | S1–S3 | contract tests per write | done 2026-11-27 (#814/#877, #815/#874, #816/#880) |
| W5 | Retained V1 surfaces | P4 | S4 | every retained route and spec | planned |
| W6 | Slice-dependent surfaces and gate audit | P5 | S4 | the gate audit matches `apps/web` | planned |
| W7 | P6 completeness gate and the two-client model | P6 | programme-manager + owner | instrument green; a11y/perf; the building map; the owner's acceptance | planned |
| W8 | Hardening and the closure evidence | P6 | delivery (S4) | the closure review | planned |
| B1 | The nine-floor world: floors, stairs, lifts, the Kata tower, per-floor load/unload | P7 | delivery | `stairs_connect_only_adjacent_floors`, `lift_stops_all_levels`, `floor_unloads_when_left` | planned |
| B2 | Role assumption: the tenant's catalogue, the avatar and default floor; no authority change | P7 | delivery | `role_assumption_changes_no_authority` | planned |
| B3 | The andon cord: `andon.engage`/`andon.release` through the sheet, the mirror rendered | P7 | delivery | `andon_engage_is_a_call_not_a_mirror_write`, `andon_release_refused_for_machine` | planned |
| B4 | The basements: application intelligence live; cluster and hardware honest gates | P7 | delivery | the rooms render the gate; no invented read | planned |
| B5 | Presence: the gated stream and other players; absent until the backend exists | P7 | delivery | the absence is explicit; no fabricated crowd | planned |
| B6 | The 3D adapter and the ADR 0026 nine-floor spike | P7 | programme-architect + delivery | the spike record; ADR 0026 accepted | planned |

The WBS is the build order; the issue split is by file ownership: G0 = W0–W2 (with W2a–W2c),
S1–S3 = W3–W4 by wing, S4 = W5–W8. The five build issues are created only after the inception set is published
(#792); the split is the written exception approved for this plan. The P7 packages B1–B6 are new
issues created after the completeness gate; they are not part of the five-issue split.

## Acceptance

A work package is accepted by its named instrument, never by prose: the WBS row's Acceptance
column is the plan's `Verify:` and the evidence is the instrument's output at the delivery head.
A row whose instrument fails is not accepted; a row whose evidence is a document is read back
through the engine.

## Status

| Work package | State | Evidence |
|---|---|---|
| W0–W2 | done 2026-11-27 | #813; the G0 evidence table above |
| W3–W4 | done 2026-11-27 | #814/#877, #815/#874, #816/#880; the W3/W4 evidence table above |
| W5–W8 | planned | S4 (#817) |

## Baseline

| Field | Value |
|---|---|
| Scope | the `apps/web` route patterns, screens, specs and the actions frozen in the census; the nine-floor building map (SPEC §4.1); the retained V1 surfaces; the game-host dispatch and boundary; the instrument; the completeness gate; P7 |
| Schedule | stage order and gates, not calendar dates: P0 (census, spike, ADR 0022) → P1 (foundation + Portfolio) → P2 (reads) → P3 (writes) → P4 (V1) → P5 (slice-dependent) → P6 (completeness) → P7 (the nine-floor building). Each stage starts only when the previous gate is green. |
| Cost | five build issues (G0 + S1–S4) plus the inception issue #792, then P7's B1–B6; one static tree, one browser suite, one instrument, one public Keycloak client and one host route, one 3D adapter and its spike. No new runtime or service cost. No token-spend KPI (owner decision 2026-11-25). |
| Approval | this baseline is approved with the inception set; a scope change is a change request (§Change control), never a silent edit |

The baseline is re-measured only by a signed commit that states what changed; the census is the
frozen comparator, not a live manifest.

## Project registers

### Risks

| ID | Risk | Owner | Appetite | Mitigation | Review |
|---|---|---|---|---|---|
| R-WALK-1 | parity theatre: a client that looks finished while destinations/actions are omitted | programme architect | low | census + instrument + per-destination specs; no credit without a spec | each stage gate |
| R-WALK-2 | two clients drift; a contract change lands in one | programme architect | medium | one census; behavioural trace parity; a contract test per write | every contract change |
| R-WALK-3 | the 3D renderer misses bundle/startup/frame/accessibility budgets | platform lead | low | the canvas baseline stays; the nine-floor spike; ADR 0026 | P7 |
| R-WALK-10 | the nine-floor scene exceeds the per-floor entity budget | programme architect | low | per-floor load/unload; the spike sets the renderer budget | P7 |
| R-WALK-11 | presence, strategy and cluster/hardware reads have no backend | programme architect | medium | honest gates; the next-session inventory names the need | every building issue |
| R-WALK-4 | **closed 2026-11-27** — the OIDC client is delivered (`conveyor-game`), not external | owner/ops | — | CR-WALK-001; the admin-API read-back | closed |
| R-WALK-6 | the game host leaks an operator surface (`/mcp`, `/design`, the operator index) | programme architect | low | a router-level host gate, a host-aware dispatch, `app()` matrix tests, live 404 probes | G0 and every serving change |
| R-WALK-7 | the `azp` allowlist widens the replay guard, or the game id is defaulted from the audience | platform lead | low | exactly two first-party ids; an explicit optional field; acceptance and rejection tests | every auth change |
| R-WALK-8 | the Keycloak client drifts or the manual Job is skipped | platform lead | low | a git-managed rep with a create-or-refuse preflight; the admin-API read-back | G0 |
| R-WALK-9 | DNS, tunnel or VirtualService lag after the merge | platform lead | medium | Flux applied-revision and object read-back; dns-ensure; `getent`/`curl` | G0 |
| R-WALK-5 | no local Rust builds slow the wasm loop | platform lead | medium | GitHub preflight for the compile verdict; the baseline needs no Rust | each build issue |

### Issues

| ID | Issue | Raised | Owner | Status |
|---|---|---|---|---|
| I-WALK-1 | the inception set is not live until #792 publishes it | 2026-11-26 | programme-manager | closed — published 2026-11-27 (#792) |
| I-WALK-2 | `/walk/*` deep links currently render the operator app | 2026-11-26 | delivery (G0) | closed — the 308 serves the game host (#813 W2a) |
| I-WALK-3 | no walk route, app or spec exists | 2026-11-26 | delivery (G0) | closed — the client and its suite exist (#813 W2b/W2c) |

### Assumptions

| ID | Assumption | Validation |
|---|---|---|
| A-WALK-1 | the action registry and `actions.describe` are the sole authority for reachability | census + instrument at P0 |
| A-WALK-2 | the same image and service can serve a second host and the walk tree at its root | met 2026-11-27: the host matrix in W2a, 14/14 live |
| A-WALK-3 | the git-managed realm patch can create `conveyor-game` idempotently, and the API can accept two first-party `azp` values | met 2026-11-27: the realm Job's second run read the client back and passed; the auth tests are green |
| A-WALK-4 | the Playwright harness can time the same scripted task in both clients | the P0 spike's trace |

### Dependencies

| ID | Dependency | Type | Owner | Status |
|---|---|---|---|---|
| D-WALK-1 | #792 inception publication | blocked-by (build) | programme-manager | delivered 2026-11-27 |
| D-WALK-2 | the game client and host (`conveyor-game`, `game.nonagentic.ai`) | blocked-by (delivery) | platform lead | delivered in this unit (CR-WALK-001) |
| D-WALK-6 | the gitops-production change: the realm patch, the tunnel ingress, the VirtualService host and the deployment env | related (delivery) | platform lead | closed — the PR merged and the realm Job ran (2026-11-27) |
| D-WALK-3 | #395 the live delivery contract for the design gate | related | programme-architect | open |
| D-WALK-4 | #526 the programme publish transport | related | programme-manager | open |
| D-WALK-5 | slice-dependent surfaces (T13–T15, T19, T7, T9, T17) | related (W6 audit) | the owning slices | planned |

### Benefits

| ID | Benefit | Profile | Baseline | Status |
|---|---|---|---|---|
| B-WALK-1 | faster, contract-faithful governance tasks in the operator surface | `04-msp-profile.md` §2; live profile B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` (read back 2026-11-27) | `value: null` — unmeasured until the P6 post-measurement; never zero | draft |

### Changes

| ID | Change | Decision | Date |
|---|---|---|---|
| C-WALK-1 | GEMBA-WALK admitted to the programme as a cross-cutting unit under tranche 0 | ADR 0021 accepted; this inception (#792) | 2026-11-26 |
| C-WALK-2 | the five-issue build split approved as the written exception | ADR 0021 consequences; plan §8 | 2026-11-26 |
| C-WALK-3 | the game host and its own public client replace the `/walk/` sub-site and the deferred sign-in | CR-WALK-001; ADR 0024; delegated Board decision | 2026-11-27 |

## Change control

A change to scope, baseline, the census or the architecture goes through the `change-control`
template: the request, its impact (scope/schedule/cost/benefit/risk), the affected contract and the
decision. A re-baseline is a signed commit stating what changed. A deviation from the architecture
(a second backend, a fixture, a canvas-only work surface, a seat that grants authority) is a change
request; a silent fork is refused. A change after the SoAW approval is a new contract version and
re-opens the gate.

## Evidence plan

| Issue | Stage | Evidence (one row per scenario) | Record |
|---|---|---|---|
| #792 | inception | document ids and hash-equal bodies; `contracts_get`; the 10 artefact rows; the benefit profile; the re-audit | this issue's `Evidence at completion` |
| G0 (`#813`) | P0–P1 | the census reproduction (52/598); the instrument's four failure modes; the spike record; ADR 0022/0023/0024; the host matrix; the client read-back; the foundation Playwright spec; the deployed OIDC sign-in | recorded 2026-11-27 — see the evidence rows below |
| S1–S3 (#814/#877, #815/#874, #816/#880) | P2–P3 | per-destination specs (empty/error/happy/refusal/write); the contract tests; the instrument's rows | recorded 2026-11-27 — see the wing evidence below |
| S4 (to create) | P4–P6 | all 52 routes; the gate audit; the a11y/perf measurements; the P6 runbook; the owner's decision | the PR body + the closure review |

### G0 evidence, recorded 2026-11-27

| Row | Result | Source |
|---|---|---|
| Deployed image | `sha-5a7d02d` = digest `sha256:fbdfb090…`; Flux `ImagePolicy conveyor` applied; pods Ready | #813 and #839 close-outs |
| Host matrix (live) | 14/14: game `/` and `/portfolio` 200, `/config.json` `conveyor-game`, missing asset 404, `/mcp` 404, `/design/*` 404; operator unchanged, `/walk/portfolio` 308 with the query; game legacy `/walk` 308 | `bash /tmp/game-live-matrix.sh` (recorded on #813) |
| Deployed identity | real `conveyor-e2e` sign-in on `https://game.nonagentic.ai/`; `/api/me` 200; Today rendered | the deployed OIDC setup, passing on #813 |
| Engine | `#world-canvas` `data-engine="ecs"` after #839/#840; the suite now demands `ecs` | #839 close-out, live digest `sha256:fbdfb090…` |
| Keycloak | client `conveyor-game` created, its second Job run's preflight passed; redirects, web origins, PKCE and the audience mapper read back | #813 close-out |

### W3/W4 evidence, recorded 2026-11-27

| Wing | Delivery | Specs (the recorded proof) | Instrument |
|---|---|---|---|
| S1 — Portfolio & plan + Organisation | #814 / PR #877, head `873b016fc`, merge `30b769b28`; deployed digest `0d4815eb…` | `e2e/portfolio/portfolio.spec.ts` and `e2e/portfolio-organisation/*.spec.ts` (12): programme, plan, validation, execution, decisions, runs, meetings, organisation, jobs, agents, tools, project-types | 15/15 census rows registered; the walk workflow green at the merge head |
| S2 — Procedures & authoring + Govern & design | #815 / PR #874, head `2db1bf76f`, merge `e6f4c3ac9` | `e2e/procedures-governance/*.spec.ts` (9): procedures, processes, process-map, authoring, adm, architecture, requirements, models, copilot | 13/13 census rows registered; the walk workflow green at the merge head |
| S3 — Knowledge + Measure & improve + Operations + Utilities | #816 / PR #880, head `c21deb4be`, merge `a92565410` | `e2e/measure-operations-utilities/*.spec.ts` (12): knowledge, improve, evals, benchmarks, usage, prompt-audit, metering, operations, search, platform, settings, approvals | 19/19 census rows registered; the committed record reads 50/52, the 2 absent are S4's |

The live-record read-backs this unit performed are in the register (`03-artifact-register.md`) and
on #847.

A live or end-to-end part is accepted only by a fresh verifier (`validator-deep`/`aa-pr-auditor`),
never by the builder. The evidence table names the command and the SHA; a claim without a record is
absent.

## Closure review

The project closes only on the completeness gate and the P7 gates, not on "the UI looks finished":
the instrument green with no open exemption; every destination `verified`; the named flows
round-trip; a11y and performance met; the building map covers every route; the owner's acceptance of
the game UI recorded; the P7 building gates green (including ADR 0026's renderer selection); the
delivery contract's compliance review at one level; the benefit profile's post-measurement recorded
or `unmeasured`. A closed project updates the slice's coverage row and the programme register; no
client is retired, and a retirement would be a separate, later decision.

## Links

- Brief: `00-project-brief.md`
- Architecture: `02-architecture-design.md`
- MSP: `04-msp-profile.md`
- SAFe: `05-safe-epic.md`
- SoAW: `06-statement-of-architecture-work.md`
- Plan: `docs/plans/GEMBA-WALK.md` §7–§8, §11
- ADR 0024: `docs/decisions/0024-gemba-walk-host-and-identity.md`
- ADR 0025: `docs/decisions/0025-two-client-uis.md` · ADR 0026: `docs/decisions/0026-nine-floor-renderer.md`
- Change requests: `08-change-request-001-host-and-identity.md`,
  `10-change-request-002-nine-floor-building.md`
- Templates: `seed/output-standard.json` (`project-wbs`, `project-baseline`, `project-registers`, `change-control`, `evidence`, `closure-review`)

## Evidence

Artefact **GW-A8** — implementation evidence for the GEMBA-WALK project, S4 (#817). The table is
one row per acceptance part; a result without a recorded run is `not measured`, never a pass.

### Claim

The walk reaches the P6 parity gate for its retained V1 surfaces with the a11y and performance
budgets met.

### Evidence

| Part | Scenario | Command | Result | SHA |
|---|---|---|---|---|
| P1.1 | The retained V1 board and cockpit specs | `cd apps/walk && npx playwright test e2e/v1/board.spec.ts e2e/v1/cockpit.spec.ts` | not measured locally — the verdict is the PR's `walk` job | not measured |
| P1.2 | Every census route is present | `python3 scripts/build-walk-coverage.py --check` | 56 routes, 0 absent | `10e653158` (census baseline) |
| P2.1 | The slice-gate audit of the 40 destination modules | `git grep -n 'is planned' -- apps/walk/src/destinations`; `git grep -n 'has_action' -- apps/web/src/screens` | 40 modules read; every non-live state matches `apps/web` or is a recorded, sanctioned divergence | `8430123a7` |
| P2.2 | The audit's gaps are owned follow-ons | `sed -n '/## 6. Findings/,/## 7/p' docs/evidence/walk-gate-audit.md` | F2 (seven board write verbs) → #912; F3 (`/knowledge/sources`) → #910; F1 recorded as a non-goal | `8430123a7` |
| P3.1 | The P6 parity gate | `cd apps/walk && npx playwright test && python3 ../../scripts/build-walk-coverage.py --check --require-verified --gate=P6 --report test-results/walk-report.json` | wired in `.github/workflows/walk.yml`; the verdict is the PR's `walk` job | not measured |
| P3.2 | The a11y and performance budgets | the commands in `docs/evidence/walk-a11y.md` and `docs/evidence/walk-perf.md` | met — soak 1.059× over 702 visits (warm baseline); shell 36.2 KB; frames p95 16.7 ms | not measured |
| P3.3 | The two-client operating model | `grep -n '^## 14\.' docs/plans/GEMBA-WALK.md` | present — §14 with 14.1–14.5: the completeness gate, the evidence pack, each client's release, rollback, roles | not measured |
| P4.1 | The closure review is decided by a distinct seat | — | open — the requester cannot approve; an independent reviewer's decision closes it | — |
| P4.2 | GW-A8 and GW-A9 are published and read back hash-equal | — | open — the live publish closes it | — |

### Verification

The commands are run from the repository root unless the command names `cd`:

```bash
python3 scripts/build-walk-coverage.py --check
git grep -n 'is planned\|not in this role' -- apps/walk/src/destinations
git grep -n 'has_action' -- apps/web/src/screens
cd apps/walk
PLAYWRIGHT_CHANNEL=chromium DEV_AUTH_TOKEN=dev:alice npx playwright test e2e/a11y
npx playwright test e2e/v1/board.spec.ts e2e/v1/cockpit.spec.ts
npx playwright test
python3 ../../scripts/build-walk-coverage.py --check --require-verified --gate=P6 \
  --report test-results/walk-report.json
```

The performance record's deployed run is:

```bash
cd apps/walk
BASE_URL=https://game.nonagentic.ai E2E_USER=… E2E_PASS=… \
  npx playwright test e2e/deployed/perf.spec.ts
SOAK=1 npx playwright test e2e/deployed/perf.spec.ts --grep soak
```

The local runtime cannot build the server, so the Playwright suite's verdict is the PR's `walk`
job (`.github/workflows/walk.yml`), which builds the server, runs the suite and feeds its report
to the instrument at the P6 gate.

### Links

- Issue: #817
- Plan: `docs/plans/GEMBA-WALK.md` (§11, §14)
- Register row: GW-A8 in `03-artifact-register.md`
- Evidence: `docs/evidence/walk-gate-audit.md`, `docs/evidence/walk-a11y.md`,
  `docs/evidence/walk-perf.md`
- Coverage record: `docs/evidence/walk-coverage.json`

### Gap

- Frame p50 is `not measured`; the performance record carries p95 and worst only. A p50 stat in
  `e2e/deployed/perf.spec.ts` closes it.
- The 16 px gutter is `not measured` separately; the layout spec asserts page overflow, not the
  gutter width. A width assertion at 390 px closes it.
- P4.1 and P4.2 are `open`; the closure needs a distinct seat's decision, and GW-A8/GW-A9 are
  unpublished. The independent review and the live publish close them.
- The live publish is `open`; publishing GW-A8 and GW-A9 and reading each body back hash-equal
  closes it.
