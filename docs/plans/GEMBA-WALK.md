---
project: GEMBA-WALK
title: The Gemba Walk — the game UI beside the operator app
status: approved
depends_on: [P0, T18, T19]
spec_sections: ["§10.5", "§10.5.11", "§15.1 D64/D66/D67/D68"]
adds_tables: []
adds_actions: []
adds_events: []
adds_modules: [walk]
parity_ids: []
---

# GEMBA-WALK — the Gemba Walk client

Owner direction: 2026-11-26; amended 2026-11-27 (the game host and its own identity),
2026-12-01 (two permanent clients; the nine-floor building) and 2026-12-02 (the Bevy-only game UI; Leptos stays the normal web UI) · ADR:
`docs/decisions/0021-gemba-walk-client.md` (**Accepted** 2026-11-26 as a delegated rule decision),
`docs/decisions/0024-gemba-walk-host-and-identity.md` (**Accepted** 2026-11-27; supersedes 0021
decisions 1 and 4 in part), `docs/decisions/0025-two-client-uis.md` (**Accepted** 2026-12-01;
supersedes 0021's primacy clause), `docs/decisions/0026-nine-floor-renderer.md` (**Proposed**, the
nine-floor spike; amended by 0027) and `docs/decisions/0027-bevy-game-ui.md` (**Proposed**, the real
Rust/Bevy game UI: scope and effort) · Change request:
`docs/plans/inception/GEMBA-WALK/08-change-request-001-host-and-identity.md` and
`docs/plans/inception/GEMBA-WALK/10-change-request-002-nine-floor-building.md` and
`docs/plans/inception/GEMBA-WALK/12-change-request-003-bevy-game-ui.md` · Spec:
`docs/design/GEMBA-WALK-SPEC.md` · Procedural set: `docs/plans/inception/GEMBA-WALK/` · Baseline
re-measured at `main@01544010f` on 2026-11-27; the earlier baselines were `d958824f8`, `0d6db794b`,
`cedd84980` and `e2507c860`.

This plan is deliberately **not** a SPEC_V2 §12 `T##` slice. The programme-seed generator parses
only `docs/plans/slices/S*.md` and `**(T##)**` rows in §12, so a T-row would silently change
`seed/programme.json`; the frozen seed moves only by a reviewed data PR. The walk is registered as a
cross-cutting project in `docs/plans/00-INDEX.md`; the inception unit (#792) publishes the
MSP/TOGAF/SAFe set and registers the project, and the build issues G0/S1–S4 are created after the
publication gate.

## 1. Objective and gate

The conveyor has **two peer UIs** with the same core feature set — every read and every write
through the existing registry — for different audiences (ADR 0025, owner direction 2026-12-01):
`apps/web` (Leptos, the operator UI, unchanged) and this game client, built at
**`https://game.nonagentic.ai/`**, at the host root, as a permanent UI beside it, not a replacement. The client has its own public Keycloak client,
`conveyor-game`, and the operator origin's `/walk/*` redirects to the game host (ADR 0024).

**Gate (P6 → completeness):** every §10.5 destination and every retained V1 route has a walk route
and a Playwright spec asserting empty, error, happy and one refusal or write; every action in the
frozen census is reachable and schema-rendered; the named write flows round-trip with the correct
headers; the parity instrument is green with no expired exemption; accessibility and performance
budgets are met; the building map assigns every census route a home room. `apps/web` stays the
operator UI; no primacy decision and no retirement follow from the gate.

## 2. Starting state (measured, not assumed)

| Part | State | Evidence |
|---|---|---|
| Operator UI | Leptos CSR/WASM; **52** route patterns, **43** screen modules, **46** Playwright specs at this plan's baseline (2026-11-26); the current frozen census is 56 routes / 658 actions (§6) | `apps/web/src/app.rs`, `apps/web/src/screens/`, `apps/web/e2e/` |
| Backend contract | **658** registered actions (630 attributes + 28 manual registrations); manifest, `actions.describe` (input/output JSON Schema, effect, confirm, tenancy, spec_hash), invocation envelope, RFC 9457 problems, `next_cursor`, SSE | `docs/design/data/actions.json`, `apps/web/src/api.rs`, `crates/actions/src/views.rs` |
| Auth | auth-code + PKCE S256, token in memory, verifier in `sessionStorage`; dev cookie; `/config.json`; realm `conveyor`, public client `conveyor-web`, `aud`/`azp` pinned | `apps/web/src/auth.rs`, `crates/auth/src/{config,jwks}.rs`, `crates/api/src/web.rs` |
| Serving | the same image serves a static tree and a directory sub-site; the design pack is copied to `/out/site/design`; host dispatch does not exist yet, so a game host would serve the operator app | `crates/api/src/web.rs`, `Dockerfile:79-93` |
| Hosting | Cloudflare → `cloudflared-apps` → istio gateway → `conveyor-public-vs` → `conveyor:8930`; DNS by the `dns-ensure` CronJob; `game.nonagentic.ai` exists nowhere | gitops-production `clusters/strato/**` |
| Walk client | **absent**: `apps/walk` carries only `data/world.json`; no index, modules, specs, dev server, workflow or Dockerfile copy | `git ls-files apps/walk` at the branch |
| The mock | the nine-floor page at `docs/design/game.html` (replaced 2026-12-01 from the owner's file): a design reference with lifts, roles, andon, the embedded 56-route census and, since #1249, interactive workstation surfaces: the boards, monitors, racks and zone wall boards open the six operating walls (Architecture, Portfolio, Project, Kanban, Coach, Kata) plus the Programme, Council, Runtime and Strategy panels, and the retired single-floor page's archive is no longer embedded or loadable. It is not the client; the client still owes the destinations | `docs/design/game.html`, `docs/design/scripts/check-game.cjs` |
| Governance | ADR 0013/D64 say the app is the UI and reject a second frontend; ADR 0021 supersedes them **in part** for this client | `docs/decisions/0013-real-v2-ui.md`, `docs/SPEC_V2.md` §10.5.10, D64 |

The baseline counts are frozen by W0 into `docs/evidence/walk-census.json`. The gate is compared to
that census, not to a live manifest, so a later slice adding actions cannot make it unpassable; a
re-baseline is a signed commit that states what changed.

## 3. Scope

**IN** — a static client at `https://game.nonagentic.ai/` (one image, one service, a second host);
route parity with every `apps/web` path at the host root; the nine-floor building (Strategic 2/1,
Tactical 2/1, Operations 2/1, Basements −1/−2/−3), the destination rooms and the Kata tower; stairs
and lifts; role assumption from the tenant's configuration; the andon cord; the full read and write
contract; the DOM sheet system; the schema-driven action sheet; the 3D world port and its renderer
re-decision (ADR 0026); the parity instrument and its evidence; per-destination Playwright specs;
accessibility and performance budgets; the host dispatch, the `/walk` 308 and the game host's
boundary; its own public Keycloak client `conveyor-game`; the live sign-in proof; the two-client
operating model.

**OUT** — any new table, action, event, port or backend read model; a second decision store; a
replacement for `/design/`; native mobile; free-form chat/audio/video; customer care (D48); SSR; a
public unauthenticated mode in v1; pixel parity with the mock; deleting `apps/web` at all (two
permanent clients); a primacy claim; the backend features the building needs (presence, strategy,
cluster and hardware reads) until the next-session inventory and their owning slices deliver them.

**"All functionality" is defined as**: every §10.5 destination and every retained V1 route has a
walk route and a spec; every manifest action is reachable and form-renderable; every destination's
primary write flow is exercised end to end; every gate the server enforces is surfaced, never
pre-empted. It is not defined as pixel or copy parity with either existing client.

## 4. Relationship to the programme

- Not a §12 `T##` slice. The inception unit (#792) registers the project and publishes the
  inception set before any build issue is created; the registration is a reviewable data PR to
  `seed/programme.json` and `seed/programme-definition.json`, applied by `programmes.refresh` —
  never a hand edit of the live rows or of `docs/design/data/issues.json` (see §8.1).
- The V2 coverage instrument (D65, `scripts/build-v2-coverage.py`) continues to measure `apps/web`
  and is not touched. The walk's evidence is `docs/evidence/walk-coverage.json`.
- The design pack (`/design/`) keeps its public role and is not rebuilt or embedded.

## 5. Architecture decisions (normative; detail in the spec)

1. Served at `https://game.nonagentic.ai/`, at the root, from the same image and service as the
   API; the operator origin's `/walk/*` returns a 308 to the game host (ADR 0024, CR-WALK-001).
2. Route parity by construction: the walk path **is** the app path on the game host; `/` is the
   entrance. `/walk/*` remains only as the no-host dev/CI shape.
3. Full functionality through the existing contract; no backend surface.
4. The game UI is **Bevy-only**: the world and the work surfaces (record sheets, lists, tables,
   schema forms, confirmations, refusals, the HUD, the palette, the floor directory) are rendered
   and driven by the Bevy application. The normal web UI is **Leptos** (`apps/web`), unchanged; the
   JS walk client is the porting source and is retired at parity. There is no DOM game client or
   fallback (ADR 0027).
5. Roles are view presets; the manifest and server scopes own authority.
6. No fixtures; no client-side programme store; no published snapshot as the app's source.
7. `WorldView` port; the simulation is `bevy_ecs 0.20.1` in `crates/walk-world` (ADR 0022). The game
   UI is **Bevy-only** (ADR 0027): the world and the work surfaces are in the wasm application; the
   Leptos app is the normal web UI; the JS walk client is the porting source and the comparison,
   retired at parity; the canvas-2D and WebGL2 renderers are retained as renderer fallbacks. The
   nine-floor spike (ADR 0026, amended by 0027) measures the budgets before P8 starts (ADR 0023 is
   superseded in part).
8. Host dispatch in `crates/api/src/web.rs` and a router-level gate in `crates/api/src/lib.rs`:
   the game host serves the walk tree, `/config.json` and the API, refuses `/mcp` and `/design`,
   and never serves the operator index; the operator host keeps its behaviour and 308s `/walk/*`.
   Rust tests cover the matrix; the redirect target is `CONVEYOR_GAME_PUBLIC_URL`, never the
   request `Host`.
9. Schema-driven action sheet so no action is unreachable; unsupported schema falls back to a
   labelled JSON editor.
10. Parity is measured by a frozen census and per-destination specs, never by prose.
11. The game has its own public client `conveyor-game` in the `conveyor` realm (not a new realm);
    the API accepts the two-client `azp` allowlist against the `conveyor` audience, and the live
    proof is a real `conveyor-e2e` sign-in. `apps/web` and the walk are permanent peers (ADR 0025).
12. Two permanent clients, one contract: `apps/web` is the operator UI, the walk is the game UI, for
    different audiences with the same core feature set. No primacy decision, no freeze, no
    retirement (ADR 0025; supersedes ADR 0021's primacy clause).
13. The world is a nine-level building (SPEC §4.1): stairs connect adjacent levels, lifts stop at all
    nine, and the Kata tower runs from the Tactical 2 Kata Office to the basements.
14. First/third person is the only camera; there is no building or floor overview mode. The DOM floor
    directory is the accessible map and a keyboard fast path.
15. A player assumes a role from the tenant's configuration; the role changes the avatar, the
    default floor and the HUD emphasis, never a permission.
16. The andon cord uses the existing `andon.engage` / `andon.release` actions; the release is
    person-only (`403 person_required`), and the world renders the mirrored state without optimism.
17. Rooms with no backend read (BMC/OM/GTM on Strategic 2, the cluster on Basement −2, the hardware
    and OS on Basement −3) are honest not-yet-live gates, never fixtures.
18. Presence is gated: the building is shared server truth, but other players' avatars render only
    when a presence stream exists; until then the absence is explicit.

## 6. The parity model and instrument

`scripts/build-walk-coverage.py` (W0) is the only measure of walk parity. It must be able to run in
CI with no server and no database.

**Inputs**

The frozen census `docs/evidence/walk-census.json` is written once at W0 and re-baselined only by
a signed commit:

```json
{
  "baseline": {"date": "YYYY-MM-DD", "git_sha": "<40 hex>"},
  "routes": [{"pattern": "/boards", "view": "BoardIndex", "spec": "v1/board.spec.ts"}],
  "actions": [{"name": "cards.move", "kind": "internal", "scopes": ["cards:write"],
               "effect": "write", "confirm": "none", "tenancy": "tenant",
               "idempotent": true}],
  "counts": {"routes": 56, "actions": 658}
}
```

The census is built from:

- route patterns and views — `scripts/build-v2-coverage.py:app_routes()` and
  `app_route_views()` (its `ROUTE` regex, line 42), the same parser the V2 record uses;
- action names, scopes, kind, effect, confirm, tenancy and idempotence — parsed from the
  `#[action(...)]` attributes under `crates/actions/src/**/*.rs`; the parsed names are
  cross-checked against the 658 names in `docs/design/data/actions.json`, so a parse miss fails
  the build instead of shrinking the census;
- `apps/walk/src/router/routes/{core,portfolio-organisation,procedures-governance,measure-operations-utilities,v1}.js`
  — one row per surface (walk path, app path, room, spec file), composed by
  `apps/walk/src/router/registry.js`. One route file per delivery sibling; a sibling never edits
  another's file;
- `apps/walk/e2e/<wing>/*.spec.ts`.

The census holds no live manifest and no server state.

**Per-action states** (each machine-checkable):

| State | Check |
|---|---|
| `reachable` | the action name is in the census and the walk's action sheet can route to it |
| `schema-rendered` | `actions.describe`'s input schema produces a form or the documented JSON fallback |
| `write-roundtrip` | a named destination flow invokes the action in dev and refetches its read model |
| `approval-tested` | a destructive action without its approval is refused and the refusal is shown |
| `sse-updated` | a subscribed screen reflects the topic (where the topic exists) |

**Per-destination states** — `absent`, `read`, `write`, `verified`, with the spec path and the last
green run. `verified` requires all four states plus the Playwright spec.

**Behavioural parity** — for each named flow, the same scripted task runs against `apps/web` and the walk on the dev origin
(the game-host shape); the harness captures the `POST /api/actions/{name}/invocations` trace (names,
status, order) and compares it. Pixels are not compared.

**Exemptions** — a separate signed record, `docs/evidence/walk-exemptions.json`, holding
`{surface, reason, signer, expires}`; an expired exemption fails the gate. The owner or the plan's
named maintainer signs; the default expiry is 30 days.

**Output and check** — `docs/evidence/walk-coverage.json`, emitted by
`python3 scripts/build-walk-coverage.py`; `--check` exits non-zero when a census route has no
registry row, a census action lacks `reachable` or `schema-rendered`, a destination lacks its
spec, or an exemption is expired. The check runs in the walk workflow and in `web.yml` (or its
successor) once the walk app is on `main`; it needs no server, database or network.

## 7. Stages and exit gates

| Stage | Work | Exit gate |
|---|---|---|
| **P0** | Governance (ADR 0021 accepted; §10.5.11/D67 land with this unit), census + instrument, spike | The spike proves the PKCE S256 construction and records the exact dev issuer/redirect state (the game client and host are delivered by this unit under CR-WALK-001; the production proof is the deployed OIDC spec), SSE via fetch, schema forms for read/write/destructive with approval, all headers, a deep link served by the spike's own `/walk/*` fallback, and a static copy; it measures canvas-2D against WebGL2 and ADR 0023 records the measured budgets and selects canvas-2D (the simulation is `bevy_ecs` in `crates/walk-world`, ADR 0022). The production `web.rs` fallback and Dockerfile copy are W2 acceptance, not spike evidence; no unproven assumption enters P1 |
| **P1** | Foundation + Portfolio end-to-end | Sign-in (dev cookie in CI; the real `conveyor-game` PKCE sign-in in the deployed proof), tenant switch, manifest-driven nav, world entrance, Room `portfolio` read + **one real write**, deep link and back/forward, dev server, Dockerfile copy, the host dispatch + router gate + Rust host matrix, the Keycloak client and its read-back, spec green |
| **P2** | Read parity across §10.5 | Every destination renders its reads with loading/empty/partial/error/denied and the honest gate; each has its spec |
| **P3** | Write parity + gates | Every destination's writes go through the action sheet with `If-Match`/`Idempotency-Key`/approval, refusals shown verbatim, no optimistic mutation |
| **P4** | Retained V1 surfaces | All 56 route patterns have a walk route; the V1 families have reads and their writes; specs |
| **P5** | Slice-dependent surfaces | Meetings (T19), tools (T13–T15), operations (T7), ADM (T9), knowledge (T17) mirror `apps/web`'s state; S4 audits every gate, and a gate flips to live only when the owning slice does — as a follow-on issue on the sibling that owns the destination, never as an S4 edit |
| **P6** | Completeness gate | Instrument green; a11y/perf met; the building map covers every census route; owner signs the game UI's acceptance; two clients stay live (no primacy, no retirement) |
| **P7** | The nine-floor building | B1 world (floors, stairs, lifts, per-floor load/unload), B2 roles, B3 the andon cord, B4 the basements, B5 presence (gated), B6 the 3D adapter and its ADR 0026 spike. New issues after P6; the parent + S1–S4 split above is untouched |
| **P8** | The Bevy-only game UI | F-UI0 the nine-floor spike and budgets; F-UI1 simulation completion; F-UI2 the Bevy world; F-UI3 the building/assets; F-UI4 the Bevy UI framework; F-UI5 the 49-destination port and the 658-action manifest/describe flows; F-UI6 the platform bridge; F-UI7 verification and the accessible statement (the Leptos app is the accessible product; the game's canvas limitation is recorded; the JS client is the porting reference until parity); F-UI8 tests/perf/CI; F-UI9 rollout. The part branches and the agent schedule are in §7.1 (ADR 0027). Exit gate: the spike passes the budgets; the game reaches every destination; the JS client is retired at parity; the Leptos app is unchanged; the contract is unchanged; ADR 0027 Accepted |

**Identity is owned work, not an external prerequisite (2026-11-27).** CR-WALK-001 moves the game
client `conveyor-game` and the host into the unit: the realm-patch ConfigMap, the manual Job and
the admin-API read-back are delivery steps. The dev cookie still unblocks construction in CI; the
production sign-in is proven by the deployed OIDC spec as `conveyor-e2e`, never claimed from a
redirect.

**Rust builds.** No local cargo: the wasm compile, lint and tests run on GitHub-hosted
preflight/CI, and the issue records the run id; the PR opens only after that verdict, per the
repository's `CLAUDE.md`. The spike's throwaway workflow is deleted with the spike.

### 7.1 The Bevy-only game UI — effort and agent schedule (ADR 0027)

The owner fixed the target on 2026-12-02: the game UI is a **Bevy-only full web game** — the world
and the work surfaces in the engine — while the **Leptos app stays the normal web UI**. There is no
DOM game client or fallback; the JS walk client is the porting source and is retired at parity. The
game is built by Claude Code sessions with multiple agents, targeting **1–2 weeks of real execution
time if the work is sharded correctly**.

**Human effort** (the work itself; measured against `main@f072d0ecf` and the mock at #1249):

| WP | Scope | Person-weeks |
|---|---|---|
| F-UI0 | The nine-floor spike: full Bevy UI (world + a representative work surface) vs the JS client/canvas; wasm bytes, cold load, frame p50/p95, UI frame, heap, CI, GPU | 3–4 |
| F-UI1 | Simulation completion: building graph (9 floors, ~40 rooms, 56 walls, ~20 vertical links, 8 cords), vertical/stairs/lifts, andon, roles, agents, presence, projection, the §14 tests | 8–12 |
| F-UI2 | The Bevy world: crate/feature, wasm-bindgen, render plugins, scene, camera, flat-shaded materials, picking, animation, per-floor load/unload | 10–14 |
| F-UI3 | The building and assets: nine floors, rooms, desks, boards, racks, figures, stairs, lifts, cords; procedural first; glTF/PBR only on an art-direction change | 4–8 |
| F-UI4 | The Bevy UI framework: the design system, panels, tabs, lists, tables, schema forms, text input/IME/clipboard, scroll, modals, focus, keyboard, confirmations, refusals, toasts, zoom/contrast | 12–20 |
| F-UI5 | The destination port: 49 destinations and 56 routes, the 658-action manifest gate, `actions.describe` schema forms, reads, writes, refusals, SSE, loading/empty/error/denied, the entrance and the palette | 20–32 |
| F-UI6 | The platform bridge: PKCE/token in memory, fetch + problem mapping, manifest/describe cache, SSE, routing/history, tenant/config, prefs; thin JS bridge | 4–8 |
| F-UI7 | Verification and the accessible statement: the Bevy UI specs, the Leptos accessible path, the parity/contract tests, the game's canvas a11y limitation recorded | 4–8 |
| F-UI8 | Tests, performance, CI: native/wasm parity, replay, the browser UI spec, the budgets, the soak, the wasm build matrix | 8–12 |
| F-UI9 | Rollout and record: ADR/plan/runbook updates, the release receipt, the owner's acceptance | 2–3 |
| **Total** | | **75–121** (90–145 with 20% contingency) |

**Agent schedule** — the owner's 2026-12-02 direction fixes the execution shape: **one unit issue,
one game branch, one branch per distinct Bevy part, one final PR.** The parts are built to completion
across many Claude Code sessions (each with subagents; the box's limits apply and the browser lease
serialises the E2E work); a part merges into the game branch locally when its completion gate is
green, and the game branch merges to main only when the whole game is finished.

| Part branch | Owns | Work |
|---|---|---|
| **`issue/<n>-bevy-game`** (integration) | the merge target, the final PR head, the frozen contracts, the daily integration | hosting the parts; the final gate |
| `bevy/world` | `crates/walk-game/**` except `ui/`, `shell/`, `destinations/`, `platform/`; `web/`; `bevy.yml`; the host serving | F-UI0, F-UI2 |
| `bevy/simulation` | `crates/walk-world/**`, `apps/walk/src/world/**` | F-UI1 |
| `bevy/building` | `crates/walk-game/src/building/**`, `assets/**` | F-UI3 |
| `bevy/ui` | `crates/walk-game/src/ui/**`, `src/shell/**` | F-UI4 |
| `bevy/platform` | `crates/walk-game/src/platform/**`, `web/platform.js` | F-UI6 |
| `bevy/destinations` | `crates/walk-game/src/destinations/**`, `src/screens/**` | F-UI5 |
| `bevy/verify` | `e2e/**`, `docs/evidence/**` | F-UI7–F-UI9 |

**Calendar** — the critical path is **F-UI0 (days 1–4) → the UI API freeze (day 4) → F-UI5
(days 4–12) → integration/verification (days 10–16)**. `bevy/world` starts on day 1; `bevy/simulation`
starts after the spike's Go; `bevy/building`, `bevy/ui` and `bevy/platform` follow the world
skeleton; `bevy/destinations` follows the frozen UI API; `bevy/verify` starts with the harness and
closes the gate. The aggressive target stays **10–14 calendar days** with 5–8 concurrent sessions;
realistic **14–24 days**; the contingency is 3–4 weeks.

| Window | Parts | Milestone |
|---|---|---|
| day 0 | the docs amendment, the one unit issue, the game branch, the claim | the contracts are frozen |
| days 1–4 | `bevy/world` | the crate, the wasm build, the F-UI0 spike; Go/No-Go |
| days 4–10 | `bevy/simulation`, `bevy/building`, `bevy/ui`, `bevy/platform` (parallel, file-disjoint) | the nine-floor world, the content, the UI API, the bridge |
| days 6–14 | `bevy/destinations` (after the UI API freeze) | every destination and its writes |
| days 10–16 | `bevy/verify` + integration | the specs, the budgets, the soak, the evidence |
| contingency | +7–10 days if F-UI0 or F-UI4 slips | |

**Preconditions** — the F-UI0 spike returns Go **under the CR-WALK-004 rows** (bytes ≤ 12.0 MB;
app first interactive ≤ 4 000 ms with the wasm lazy; game ready after the lazy fetch ≤ 60 000 ms at
Slow 4G; the six runtime rows unchanged and passed as measured — `docs/evidence/walk-ui0.md`); the
UI framework API is frozen before
`bevy/destinations` branches; the 49 destinations use the shared form/table framework; the parts are
file-disjoint; the game branch is merged with main as main moves; the browser lease is serialised;
the platform bridge reuses the existing auth/API/SSE code. If any fails, the calendar reverts to
3–4 weeks.

**Comparison** — the hybrid (Bevy world + DOM sheets) was 34–52 person-weeks but is not the target;
the JS walk client is the current state and the porting source. The full game is the owner's target.

**Exclusions** — the backend U1–U16 (#1246); the Leptos app; the JS walk client's rewrite (it is
the porting source and is retired at parity); a PBR/glTF art budget beyond procedural primitives;
native apps; a second backend, table, action or event.

**Assumptions that move it** — a thin JS platform bridge reuses the existing auth/API/SSE; a
third-party Bevy UI crate or a small custom `bevy_ui` framework covers forms/tables/text input;
procedural geometry; the Bevy wasm under the ADR 0026 budgets; the 49 destinations use a shared
framework, not one bespoke screen at a time.

**Accessibility** — the game UI is canvas-only and is not screen-reader accessible; the **Leptos
app is the accessible product path** and stays unchanged. The game's limitation is recorded in
F-UI7 and, if required, is a separate research/build (AccessKit/bevy_a11y web is not ready). No DOM
fallback is added inside the game.

**Confidence** — low–medium; the UI framework and the 49-destination port are the drivers. F-UI0 and
F-UI4's first half re-baseline the rest; the 1–2 week target holds only under the preconditions.

## 8. Delivery model and the issue split

**The repository rule.** `docs/plans/03-DELIVERY.md` is the authority: one plan = one issue = one
branch = exactly one PR by default; a plan may be split into at most **five** file-disjoint
siblings only with the written exception, and `lane/` branches are retired. The exception below is
approved. **P8 amendment (owner direction 2026-12-02):** the Bevy game build is one unit delivered
by one game branch and one final PR, with one branch per distinct Bevy part merged into it locally
(the §7.1 part map). This is the owner's written exception for P8 — it *reduces* the issue count and
does not restore `lane/` branches or a second PR.

**Approved exception (2026-11-26) — one parent + four siblings (5 total).** Approved as the written
exception by the build's rule approver under the published delegation; the inception unit (#792) is
the P0 §5 definition step, not a sixth split. The walk is multi-session by shape (56 routes, 658
actions), so the parent keeps the dependency-bearing foundation and the siblings own disjoint
destination wings:

| Issue | Contains | Files it owns | Acceptance |
|---|---|---|---|
| **Parent G0** | W0 governance/census/instrument, W1 spike, W2 foundation + Portfolio, serving glue | `scripts/build-walk-coverage.py`, `docs/evidence/walk-census.json`, `docs/evidence/walk-exemptions.json`, the initial `docs/evidence/walk-coverage.json`, `spike/walk/**` (deleted), `apps/walk/index.html`, `src/main.js`, `src/auth/**`, `src/api/**`, `src/forms/**`, `src/router/registry.js`, `src/router/routes/core.js`, `src/shell/**`, `src/world/**`, `src/state/**`, `src/a11y/**`, `src/destinations/portfolio.js`, `e2e/shell/**`, `e2e/portfolio/**`, `dev-server.mjs`, `playwright.config.ts`, `crates/auth/src/{config,jwks}.rs`, `crates/api/src/{config,lib,web}.rs`, `crates/api/tests/web_hosts.rs`, `Dockerfile`, the walk workflow, the gitops client/host change (separate PR) | P0/W0/W1/W2 acceptance; Portfolio read + one write; the five route files exist as stubs; the host matrix and the live `conveyor-game` sign-in green |
| **S1** | W3/W4 for Portfolio & plan (except `portfolio.*`) + Organisation | `src/destinations/{programme,plan,validation,execution,decisions,runs,meetings,organisation,jobs,agents,tools,project-types}.js`, `src/router/routes/portfolio-organisation.js`, `e2e/portfolio-organisation/**` | Every owned destination `read` and `write`; specs assert empty/error/happy/refusal/write; instrument green for its rows |
| **S2** | W3/W4 for Procedures & authoring + Govern & design | `src/destinations/{procedures,processes,process-map,authoring,adm,architecture,requirements,models,copilot}.js`, `src/router/routes/procedures-governance.js`, `e2e/procedures-governance/**` | Same |
| **S3** | W3/W4 for Knowledge + Measure & improve + Operations + Utilities | `src/destinations/{knowledge,improve,evals,benchmarks,usage,prompt-audit,metering,operations,search,platform,settings,approvals}.js`, `src/router/routes/measure-operations-utilities.js`, `e2e/measure-operations-utilities/**` | Same |
| **S4** | W5 retained V1, W6 slice-gate audit, W7 P6 gate + primacy, W8 hardening | `src/destinations/v1/**`, `src/router/routes/v1.js`, `e2e/v1/**`, the regenerated `docs/evidence/walk-coverage.json`, the P6 runbook and redirect map | All 56 routes; every slice gate matches `apps/web`; P6 gate; a11y/perf; owner sign-off |

**P8's execution model (owner direction 2026-12-02)** supersedes the five-shard issue/PR split: P8 is
**one unit, one game branch (`issue/<n>-bevy-game`) and one final PR**, with one branch per distinct
Bevy part (the §7.1 part map). The parts do not get their own issues or PRs; a part merges into the
game branch locally when its completion gate is green, and the game branch merges to main only when
the whole game is finished. The UI framework API is frozen before `bevy/destinations` branches; a
part that needs a seam change stops and asks the integration owner. The part schedule and the 1–2
week target are in §7.1.

**Dependencies.** The parent `blocks` S1–S4. S1–S3 are parallel and file-disjoint. S4 is
`blocked-by` S1–S3. The parent creates all five route files as empty row lists, so a sibling fills
only its own file and the duplicate-PR guard (`block-duplicate-pr.py`) never sees overlapping
edits.

**Work-package map.** W0–W2 are parts of the parent; W3–W4 are the destination work distributed
across S1–S3 by wing; W5–W8 are S4. The stage table in §7 stays the content order; the split is by
file ownership, not by read/write phase, because a destination module owns both its reads and its
writes — splitting reads from writes would make the two issues touch the same files. Where a
retained V1 route is already a §10.5 destination owned by S1–S3, S4 reuses that module and its
route row, adding only the V1-retained spec trace; it never edits another sibling's file. Its
`src/destinations/v1/**` holds only V1 surfaces with no owning destination module. W6 is an audit:
a slice landing is a follow-on issue on the sibling that owns the destination, not an S4 edit, so
the four wings stay file-disjoint.

**Generated record.** `docs/evidence/walk-coverage.json` is emitted by the instrument, never
hand-edited, and is a build output on the rolling `walk-live` ref — a branch never commits it
(#1195, #1200). The one-source gate fails a tree that tracks it. Because it is not a branch
artifact, it cannot be a sibling conflict; every hand-edited file stays disjoint.

**Shared seams.** `src/api/manifest.js`, `src/shell/sheet-host.js`, `src/world/port.js`,
`src/forms/**` and `src/a11y/**` are parent-owned; siblings consume them and do not edit them. A
sibling that needs a seam change stops and asks the parent's owner rather than forking the
contract.

**If the split is withdrawn** by change control, the whole plan is one issue (`GEMBA-WALK`), the
stages are commits on one `issue/<n>-gemba-walk` branch, and the P6 gate closes the same PR. The
plan states both paths so no session has to improvise.

### 8.1 Inception and build runbook

1. **Precondition — done.** ADR 0021 is Accepted (2026-11-26, delegated rule decision) and this
   docs unit (#792) carries the inception set. The set is published on the project by #792 before
   any build issue is claimed: P0 §5 makes an unpublished inception a hard gate, not a waiver.
2. **The inception unit (#792) registers the project** (a reviewable data PR, not prose):
   - add `GEMBA-WALK` to `seed/programme.json` as a programme project (name, plan path,
     `track: "programme"`, tranche 0, the inception issue number in `meta.issues`) and to
     `seed/programme-definition.json` under `projects` with
     `{"adm_phase": "Preliminary", "plateau": "definition"}`;
   - apply it with the `programmes.refresh` action (or a deploy, which seeds the same file), then
     run `python3 scripts/build-coverage.py --check` and
     `node docs/design/scripts/check-coverage.cjs` — an unknown unit is the early failure; update
     the seed-count assertions in the Rust tests that pin the project count. Never hand-edit
     `docs/design/data/issues.json` — `.github/workflows/issue-registry.yml` owns it;
   - the seed is frozen: the tranche-0 row is the registration of record, and the project's
     `meta.issues` is the link the design site shows. A later unit is added to that list by a
     follow-up data PR (the frozen seed never follows a label on its own).
3. **Publish the inception set** on the project (`documents.compose` → `documents.publish`), verify
   the bodies hash-equal to `docs/plans/inception/GEMBA-WALK/`, create the 10 typed artefact rows,
   and record the Phase-A SoAW through the Board with a distinct approver. Publish the benefit
   profile with the baseline `unmeasured`. This is the gate before step 4.
4. **Create G0 and S1–S4 after publication.** Create them from `.github/ISSUE_TEMPLATE/unit.md` with
   the `GEMBA-WALK` label; do not create them before the project's seed row is on `main`, and add
   their numbers to that row's `meta.issues` in a follow-up data PR (the frozen seed does not
   follow labels). G0's Programme fields: Tranche 0 (cross-cutting); Brief = the
   published `project-brief` + ADR 0021 + this plan; ADM `Preliminary`/`definition`; Benefits
   B-WALK-1 (enabling). Parts W0/W1/W2, each with a BDD `Verify:`; dependencies as in §8; the game client and host as owned delivery work (CR-WALK-001).
5. **G0's W0 freezes the census and builds the instrument** exactly as §6. Commit
   `docs/evidence/walk-census.json`, `docs/evidence/walk-exemptions.json` and
   `scripts/build-walk-coverage.py`. Acceptance: the script reproduces 56 routes and 658 actions;
   `--check` returns non-zero for a missing registry row, an unreachable action, a missing spec
   and an expired exemption; it runs with no server or database.
6. **Record the spike and the engine ADR** (§7 P0 / §8 W1), then the foundation (§7 P1 / §8 W2).

## 9. Parity matrix (initial state at the baseline)

Every row started `absent` at the baseline. A row reaches `verified` only through §6; the W3/W4
rows were recorded on 2026-11-27 (#814/#877, #815/#874, #816/#880), and S4's two V1 routes remain.

| Surface | Walk route | Read | Write | Spec | Status |
|---|---|---|---|---|---|
| Organisation | `/organisation` (+ `/jobs`, `/agents`, `/tools`, `/project-types`) | §10.5 | §10.5 | `organisation.spec.ts` | verified |
| Procedures | `/procedures` (+ `/build/processes`, `/build/process-map`) | §10.5 | §10.5 | `procedures.spec.ts` | verified |
| Authoring | `/authoring` | §10.5 | §10.5 | `authoring.spec.ts` | verified |
| Portfolio | `/portfolio`, `/portfolio/:programme_id` | §10.5 | §10.5 | `portfolio.spec.ts` | verified |
| Meetings | `/meetings`, `/meetings/:id` | T19 | T19 | `meetings.spec.ts` | verified |
| Programme | `/programme` | §10.5 | §10.5 | `programme.spec.ts` | verified |
| Architecture (ADM) | `/design/adm` | §10.5 | §10.5 | `adm.spec.ts` | verified |
| Plan | `/plan` (+ `/board/:board_id`) | §10.5 | §10.5 | `plan.spec.ts` | verified |
| Improve | `/improve`, `/evals/*` | §10.5 | §10.5 | `improve.spec.ts` | verified |
| Operations | `/operations` | §10.5 | §10.5 | `operations.spec.ts` | verified |
| Tools | `/tools` | §10.5 | §10.5 | `tools.spec.ts` | verified |
| V1 retained (Today, boards, cards, runs, approvals, requirements, models, system architecture, processes, map, search, usage, prompt audit, evals, benchmarks, settings, copilot, platform) | the app path | the app's read contract | actions | the matching `apps/web` spec; S4: `e2e/v1/board.spec.ts`, `e2e/v1/cockpit.spec.ts` | verified except `/boards`, `/card/:card_id` (S4) |
| Utilities (palette, sign-in, tenant switch, theme) | `/` | `/api/me`, config | none | `shell`/`shell-login` | verified |

**Post-freeze surfaces (2026-11-27, #888).** Four `apps/web` routes landed after the census freeze
and are part of the parity target: `/feedback` (`feedback.spec.ts`), `/knowledge/sources`
(`sources.spec.ts`), `/knowledge/memory` (`memory.spec.ts`) and `/measure` (`measure.spec.ts`).
The census was re-frozen to 56 routes / 640 actions on that date; it now stands at 56 routes / 658
actions (U2, 2026-12-01), and `--gate=P6` still waits on S4's `/boards` and `/card/:card_id`.

**Building matrix (2026-12-02).** The nine-floor map in SPEC §4.1 gives every census route a home
room. The measured inventory at `docs/plans/inception/GEMBA-WALK/11-backend-feature-inventory.md`
(#1223; extended by #1246 on 2026-12-02) records, per capability, the required surface, the registry
citations, the primary-UI and game surfaces and the proposed unit; the rows below are its verdicts,
and a surface the server already serves no longer renders the gate:

| Surface | Home floor | State |
|---|---|---|
| Strategy — Business Model Canvas, Operating Model, Go-To-Market | Strategic 2 | absent — no action or plan in-repo; the inventory proposes the owning slice (U1) |
| Cluster intelligence | Basement −2 | present — the ops read family (`ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`, `ops.ci_status`) and its four gated writes; no new surface needed |
| Hardware and OS intelligence | Basement −3 | partial — `ops.host_status`, `ops.host_logs` and `ops.host_restart_unit` exist; the metric read is absent (inventory U3) |
| Andon | the Change Management side of every floor | the actions exist (`andon.engage`/`andon.release`) and the events `andon.engaged`/`andon.released` are on the tenant topic; the walk does not subscribe yet |
| Role assumption | the HUD and every floor | reads exist (`departments.list`, `positions.*`, `roles.policy_get`); define exists (`job_catalogue.create`); a seat's binding is set only at create, so re-binding/hire is the inventory's U4 |
| Presence | the building | absent — no stream or read; the walk renders its own avatar only (inventory U2) |

**The owner's 2026-12-02 re-scope.** The inventory also records the five core mechanics: agent
collaboration, meetings and agent-to-agent tasking (SPEC_V2 §6.6/§6.8; T20 U4); first-class
portfolios with programmes and solo projects, which supersedes D49's computed portfolio; full-stack
kata control and operations monitoring over the deployed dependencies; presence with stop and the
pause-inject-resume nudge; and an andon whose tenant-global cord is modelled with
tenant-configurable local scopes. The proposed units are **U1–U16**, the measured P7 backlog in the
order it records.

**The review and the schedule (2026-12-02).**
`docs/plans/inception/GEMBA-WALK/12-unit-rework-and-schedule.md` (#1251) is the review step the
inventory promises: every U1–U16 row carries its existing work (#1169 claimed and diverged 6/6;
#1182/#1183/#1194 blocked; T20 U1–U3, T4, T5 and T7 delivered), the rework D78 forces on built code
is registered (the computed `portfolio.in_flight`, the `andon_state` singleton, the position
`scope_kind` enum, the kata `Surface` enum and the five-department seed), and the units are ordered
T1–T5. T1 is #1169 (U14) plus U8 (#1257), U15 (#1258) and U2 (#1259); T2 the operations reads; T3
the client and model extensions; T4 the walk's P7 B1–B3; T5 the owner's strategy plans (U1).

## 10. Risks

| Risk | Mitigation |
|---|---|
| 658 actions and 56 routes is a multi-tranche build | schema-driven action sheet gives full reachability early; destinations are prioritised by the owner; the instrument makes gaps visible |
| A second shell/auth/test harness drifts from the app | one contract, one census, behavioural trace parity on named flows, per-destination specs; a change to a contract updates both |
| The world engine: wasm bundle and startup; the canvas renderer's density limit | the P0 spike measured canvas-2D (60 fps, 24 KB, 1.27 s cold load, stable heap); ADR 0023 selects it; the port keeps WebGL2 and the engine replaceable; the baseline is never deleted |
| No local Rust builds (owner rule) slows the Bevy loop | all wasm builds on GitHub-hosted CI; the baseline needs no Rust; the spike is CI-first |
| The game host leaks an operator surface | a router-level host gate before `mcp_auth`, a host-aware static dispatch, `app()` matrix tests, and live `/mcp` and `/design/*` 404 probes |
| The `azp` allowlist widens the replay guard | exactly two first-party ids, an optional game id never defaulted from the audience, and rejection tests |
| The Keycloak client drifts or the Job is skipped | a git-managed rep with a create-or-refuse preflight; the client, redirects, web origins, PKCE and audience mapper read back from the admin API |
| The live sign-in fails because the client or host is incomplete | the deployment order (image first, host second, Job third) and the deployed OIDC spec as the acceptance |
| Two clients make the coverage record ambiguous | D67 and §10.5.11 keep D65 measuring `apps/web`; the walk has its own record and gate |
| Scope creep into a second backend | the Do-Not list in the spec; any need for new surface is a stop-and-escalate, not an action |
| The mock's fixtures or embedded pack leak into the client | explicit Do-Not; no `localStorage` programme state; a test asserts no snapshot URL is fetched by a signed-in walk |
| The game UI is canvas-only and not screen-reader accessible | the **Leptos app** is the normal web UI and the accessible product path; the game's limitation is recorded in F-UI7; engine-only a11y (AccessKit/bevy_a11y web) is not assumed and is a separate research/build if required |
| The work is large (75–121 person-weeks; 90–145 with contingency) | the agent schedule targets **10–14 calendar days** with 5–8 concurrent sessions, realistic 14–24 days; F-UI0 is first and funds only on its measured budgets; the part map is §7.1. The F-UI0 result is a No-Go under the rows as first written because those two transfer rows are arithmetically inconsistent (6.0 MB implies ≥ 30 s against a 4 000 ms row); CR-WALK-004 re-baselines them to 12.0 MB and a split load row, and every measured row then passes — the verdict is Go under the amended rows |
| The Bevy UI framework (text input/IME/clipboard/tables/scroll/focus) is immature | F-UI4 is an early spike with a third-party crate or a small custom `bevy_ui` framework; the JS client remains the porting source and the comparison; if the quality bar is not met, stop and re-shard (no DOM fallback inside the game) |
| The destination port (49 destinations, 56 routes, 658 actions) dominates the cost | F-UI5 uses one shared schema-form/table/read-write framework and ports by wing; the JS client is the parity reference until retirement; no bespoke screen-by-screen rewrite |
| Five concurrent sessions drift or overlap files | the parent owns the shared seams and the frozen UI API; the streams are file-disjoint (§7.1); daily integration; one contract, one manifest/describe cache, parity tests per destination; no second backend or decision store |
| The Bevy wasm includes the UI and grows the bundle/CI | F-UI0 measures bytes, cold load, UI frame and heap; the wasm is a lazy asset; wasm-opt/LTO; the JS client is the budget-safe path if the spike misses |
| The simulation is a 2,450-line first slice, not the nine-floor world | F-UI1 is the critical path (building graph, vertical, andon, roles, agents, presence); the renderer cannot draw what the simulation lacks; the ECS §14 tests are the gate |
| The nine-floor scene exceeds the per-floor entity and render budgets | per-floor load/unload; the nine-floor spike sets the renderer and UI budgets in ADR 0026/0027 |
| The renderer stays a first draft | ADR 0026 measures canvas-2D, WebGL2 and Bevy-render on the nine-floor scene; ADR 0027 selects the Bevy-only game subject to that spike |
| The Bevy asset pipeline (glTF/PBR) expands the art budget | procedural geometry first; glTF/PBR only on an explicit art-direction change; F-UI3's low end assumes procedural |
| Bevy 0.x API and wasm-toolchain churn | pin exactly as the ECS contract does for `bevy_ecs`; an upgrade is its own issue; F-UI0 records the toolchain |
| The JS client retirement/porting drifts from the Bevy game | the JS client is the porting source and the parity reference; the contract tests cover both until retirement; one contract, no second backend |

## 11. Verification and definition of done

**Per issue** — the issue's own parts and acceptance criteria, its Playwright spec(s), the parity
instrument's rows, and a contract test for each write (headers, refusal, refetch). An issue is not
done because the screen renders; it is done when the state, the write and the refusal are proven.

**Unit and type** — `node --test apps/walk/src` and `tsc --noEmit` (JSDoc) pass; pure modules only.

**Browser** — `npx playwright test -c apps/walk/playwright.config.ts` with the dev server; every spec
asserts empty, error, happy and one refusal or write; auth and deep-link gates included. The
deployed `oidc` project additionally performs one real PKCE sign-in as `conveyor-e2e` against
`https://game.nonagentic.ai/` and asserts the Portfolio read.

**Host matrix** — Rust tests through `app()` cover the game entry and deep link, assets and the
missing-asset 404, the per-host `/config.json`, the refusal of `/mcp` and `/design`, the operator
origin unchanged, the `/walk` 308 with the query, and the hostile-`Host` redirect guard.

**Parity** — `python3 scripts/build-walk-coverage.py --check` exits 0; the record is published to
`walk-live` and hydrated for the P6 run, never committed; an expired exemption fails.

**Accessibility** — keyboard-only navigation of every wing; focus return; contrast from computed
styles; 200% zoom and 390 px width with no horizontal scroll.

**Performance** — the §9 budgets; a 5-minute soak; the engine protocol recorded for ADR 0022. For
the real Bevy game UI, F-UI0 records the nine-floor budgets in ADR 0026/0027, F-UI7/F-UI8 prove them,
and a miss returns to the WebGL2 fallback rather than shipping an unbudgeted wasm.

**The Bevy-only game UI** — the wasm app compiles for `wasm32-unknown-unknown` in CI; the native
simulation stays headless and lean; the wasm view matches the native frame view; the browser UI spec
covers the world, every destination, the schema forms, the writes and refusals, the SSE updates and
the wasm budgets; the JS client is the parity reference until retirement; the Leptos app remains the
normal web UI and the accessible product; the game's canvas a11y limitation is recorded (ADR 0027).

**The game e2e selection (#1581).** A dispatch runs the interaction project on the test-only low
render profile and the render project at full quality, one project per dispatch
(`e2e_project=interaction|render`), each report naming its specs: measured post-fix on the GPU-less
runner at `8bb4f6268`, the interaction set (26 tests — the unit's 22 plus main's four `WALK-O1`
workstation tests, measured at 16.7 min in run `47619802649`) runs 1.8 h (run `47622313190`) and
the render set (15 tests) 45.5 min (run `47620087314`), each well inside the unchanged 240-min job.
The split stays because the earlier measurement run (47495091196
ran 21 of 40 tests in 236 min) and the ~2× run-to-run variance leave each half with large headroom
and make a triage re-run cheap. Six scenarios are frame-bound at
the runner's ~1 s/frame and are named with their budgets instead of leaving the dispatch red: the
three look movement/collision scenarios ("a station stops the avatar", "a wall slides instead of
sticking", "a floor change rebuilds the collision map"; 720 s budgets, 12.1 min each in run
47428364105), the two demo scenarios (`WALK-DEMO.1`/`WALK-DEMO.2`; their own 60/85 s budgets in run
47495091196, passed in 9.1 s / 43.6 s on GPU Chrome), and the keyboard traversal (`P4.2`; >90 min in
CI, ~48 s on GPU Chrome). They sit in the config's `grepInvert`-excluded `FRAME_BOUND` set and the
`default: false` `frame` project, whose metadata records the budgets and the evidence in
`report.json`; they are part of the GPU-backed acceptance run and visual capture the visual plan
records against the same candidate build, never silently dropped. The per-push smoke set is
unchanged, and no spec's assertions are changed by the selection.

**Docs** — `python3 docs/design/scripts/build-docs.py` and `node docs/design/scripts/check-docs.cjs`
pass whenever a Markdown file changes.

**DoD for the project** — the P6 gate, not "the UI looks finished". Until P6 the plan's matrix is
the truth and `apps/web` remains normative.

## 12. Session guide

**Read order** — `CLAUDE.md` → `docs/SPEC.md` → `docs/plans/00-INDEX.md` →
`docs/plans/03-DELIVERY.md` → `docs/decisions/0021-gemba-walk-client.md` →
`docs/decisions/0024-gemba-walk-host-and-identity.md` →
`docs/decisions/0025-two-client-uis.md` → `docs/decisions/0026-nine-floor-renderer.md` →
`docs/decisions/0027-bevy-game-ui.md` →
`docs/plans/inception/GEMBA-WALK/README.md` (the MSP/TOGAF/SAFe set) →
`docs/plans/inception/GEMBA-WALK/10-change-request-002-nine-floor-building.md` →
`docs/plans/inception/GEMBA-WALK/12-change-request-003-bevy-game-ui.md` →
`docs/design/GEMBA-WALK-SPEC.md` (the building map, §4.1) → this plan → SPEC_V2 §10.5 (the
destination contracts) → `apps/web/src/api.rs` and `apps/web/src/auth.rs` (the client contract) →
the owning slice's plan for the destination.

**Commands** (available once W2 lands) —

```
node apps/walk/dev-server.mjs                       # :8932, proxies /api to :8930
npx playwright test -c apps/walk/playwright.config.ts
node --test apps/walk/src
npx tsc -p apps/walk --noEmit
python3 scripts/build-walk-coverage.py --check
python3 docs/design/scripts/build-docs.py && node docs/design/scripts/check-docs.cjs
```

**Rules**

- Claim the issue first (`issue-pickup`); no issue → no branch → no work. Work in
  `.worktrees/issue-<n>`, branch `issue/<n>-<slug>`, one PR with `Closes #<n>`. Slices are commits
  on that branch; they never get their own PR. `lane/` branches and the global lane protocol do
  not apply in this repository.
- The parent issue's five-sibling split is the only permitted split; a sibling that wants a sixth
  issue stops and asks the owner.
- No Rust compilation on local hardware; the compile/lint verdict is the repository's
  GitHub-hosted preflight, and the PR's CI is the final gate. Record the run id on the issue.
- No new table, action, event, port or decision store; if the walk seems to need one, stop and
  escalate — the answer is a contract-faithful screen, not a backend change.
- The engine ADR (0022) precedes any Bevy code beyond the spike; the real Bevy game UI follows
  ADR 0027 and its F-UI0 gate. Until then the canvas baseline is the implementation.
- No local Rust: the `render` feature's wasm build runs on the GitHub-hosted preflight/CI, never on
  this box; the issue records the run id.
- Contract tests per issue: manifest gating, headers, refusal, refetch.
- The Do-Not list in the spec is the review checklist for every PR.

## 13. Non-goals

A second backend or decision store; SSR; a native mobile app; chat/AV; customer care; replacing the
design pack; a public unauthenticated v1; pixel parity with the mock; retiring `apps/web` before the
P6 gate; adding a SPEC_V2 §12 `T##` row. A DOM game client or a DOM fallback inside the game is a
non-goal: the game is Bevy-only, the Leptos app is the normal web UI, and the game's canvas a11y
limitation is recorded (ADR 0027; SPEC §8). The only seed change is the sanctioned GEMBA-WALK
registration in the inception unit (#792); no other project's row moves.

## 14. The two-client operating model

Primacy is withdrawn by the owner's 2026-12-01 direction (ADR 0025): `apps/web` is the operator UI
and the walk is the game UI, permanently, for different audiences with the same core feature set.
Nothing in this section freezes or retires either client.

### 14.1 The completeness gate

```bash
cd apps/walk
npx playwright test                      # the suite writes test-results/walk-report.json
python3 ../../scripts/build-walk-coverage.py --check --require-verified --gate=P6 \
  --report test-results/walk-report.json
```

Exit 0 requires all of: no absent census row, every registered route verified **by that run's
report**, every action `schema-rendered`, an empty drift, and no expired exemption — the game UI's
completeness gate, not a primacy decision. The PR and the merge run both execute this step
(`.github/workflows/walk.yml`), so a regression fails CI rather than a later audit.

### 14.2 The evidence pack

| Record | What it proves |
|---|---|
| `docs/evidence/walk-coverage.json` + the run's report | every route has a passing spec; every action renders |
| `docs/evidence/walk-gate-audit.md` | every non-live state matches `apps/web` or is a recorded, sanctioned divergence |
| `docs/evidence/walk-a11y.md` | keyboard path, contrast, 390 px and 200 % zoom, 44 px controls |
| `docs/evidence/walk-perf.md` | shell bytes, frame budget, soak |
| the deployed full matrix (`e2e/deployed/full-matrix.spec.ts`) | the live host serves every top-level route after a real sign-in |

### 14.3 Each client's own release

1. Both clients ship from the same image and the same contract; a contract change updates both.
2. A new `apps/web` destination gets a walk route, a spec and a home room; the parity matrix is
   kept current.
3. The game host's boundary and the operator host's 308 stay as ADR 0024 records.

### 14.4 Rollback

The walk has no separate data store, so disabling the game host is a routing change, not a
migration. `apps/web` is untouched by any walk rollback, and the game's rollback never changes the
operator UI.

### 14.5 Roles

The **quality-manager** role certifies the gate run and the evidence pack; the **release-manager**
proves the deployed identity and the live matrix; the **owner** signs the game UI's acceptance. No
session records the owner's decision on their behalf.

## 15. Parity scope for the capability-envelope destinations (#2450)

The Capability scope destination (`/scope`) and the architecture-analysis surface inside
`/architecture` join this plan's parity target **additively**: the census, the §9 matrix and the P6
gate keep their existing rows and gain these two.

**Where the content already appears.** The same content is in the building: the ten diagrams and the
eight assessment documents in the `/architecture` room and the enterprise-architecture / knowledge
rooms on Strategic 1; the capability domains and state by tranche in the Programme room on
Tactical 1 (`/programme`); the outcome chain and product applications in the Strategy rooms on
Strategic 2 (whose route is the honest gate today); and the CMMI-5 loop at the Kata Office on
Tactical 2. `/scope` is a new census route; its home room is recorded in the building map at P6,
placed beside `/architecture` on Strategic 1, and W0's frozen census is re-baselined by a signed
commit to carry it.

**Read-only rule.** Both destinations project the coverage record, the documents index and the
architecture diagrams through the same registry reads `apps/web` uses: `projects.*` / `programmes.*`
/ `tranches.*`, `capabilities.*` / `business_capabilities.*`, `documents.*`, and `architecture.*` /
`models.*` / `model_elements.*`. The walk adds no write, table, action or fixture; a room whose
backing read is absent renders the honest gate naming the action and the owning slice.

**Parity evidence for P6.** A walk route `/scope` at the host root and the extended `/architecture`;
one registry row each (walk path, app path, room, spec); a Playwright spec under `apps/walk/e2e/`
asserting empty, error, happy and one refusal (a denied read) per destination; each recorded
`verified` in `docs/evidence/walk-coverage.json`; and `build-walk-coverage.py --check
--require-verified --gate=P6` green with no expired exemption. This is additive to the §9 parity
list and the §14.1 completeness gate.
