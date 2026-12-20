# 0021 — The Gemba Walk is a separate client, a candidate primary UI

Status: Accepted · Date: 2026-11-26 · Approved: 2026-11-26, rule decision under the published
delegation of 2026-11-22 (expiry 2027-02-18) — a delegated approval, not a human signature · Owner
direction: 2026-11-26 · Spec: SPEC_V2 §10.5.11, §15.1 D67
Supersedes in part: ADR 0013 decision 1 and its rejected "second frontend" alternative

## Context

The only spatial interface today is a local mock: a single self-contained HTML file whose world is a
hand-written canvas projection, whose programme state is a seeded fixture in `localStorage`, and
whose "reports" and "decisions" are generated in the browser. It has no authentication, no action
registry and no server. It is evidence of an interaction model, not an implementation.

The owner has directed that this game-style interface **may become the primary UI**, and therefore
must be specified with all features and all functionality — every read and every write. That
direction is incompatible with two current rulings if read literally:

- ADR 0013, decision 1: *"The app is the UI. Every V2 destination is a route in `apps/web`, one
  Leptos Router, one binary, port 8930."* Its alternatives list rejects *"SSR or a second
  frontend… a second application doubles the auth flow, the shell and the test harness."*
- The app-only rule (ADR 0013): *"Every V2 destination is a route in `apps/web` … not a page in
  the design pack."*

The existing rulings exist to prevent a second **operator console** built beside the app, and a mock
mistaken for an implementation. They do not settle whether a second **client** may exist when the
owner is considering replacing the first. This ADR settles that question and leaves the parity
decision open until it can be measured.

## Decision

1. **A separate client is authorised at `/walk/`.** It is a static sub-site served from the same
   image and origin as the API (the design pack's serving model), with its own assets, router,
   screens and Playwright suite. It adds no port.
2. **It is a candidate, not the primary.** `apps/web` remains the normative operator UI. The walk
   becomes primary only through the measured gate in decision 7, and that promotion is a runbook
   step, not a consequence of this ADR.
3. **It has full functionality through the existing contract.** Every read uses the literal `GET`
   routes or a read action; every write is
   `POST /api/actions/{name}/invocations` with the standard envelope and headers. It adds no table,
   action, event or decision store, and it renders no fixture. A capability the server does not
   expose is an honest gate, exactly as in `apps/web`.
4. **It uses the same identity.** auth-code + PKCE S256, access token in memory, PKCE verifier in
   `sessionStorage`, the dev cookie for local runs, and the same tenant header. The public OIDC
   client gains a `/walk/` redirect URI (or a dedicated public client if the identity operator
   prefers isolation); no token is ever stored in `localStorage`.
5. **The world is a renderer behind a port.** Records, tables, forms and decisions are DOM sheets in
   every case. The world implements a small `WorldView` interface. The simulation behind it is
   **`bevy_ecs 0.20.1`** in `crates/walk-world`, decided in **ADR 0022** (accepted 2026-11-26); the
   *renderer* is **canvas-2D** (ADR 0023, accepted 2026-11-27), measured against WebGL2 in the P0
   spike. WebGL2 remains a candidate behind the port, not a dependency. No `bevy_render`,
   `bevy_winit` or `bevy_asset` dependency is admitted.
6. **The spatial model never gates a capability.** Every room, record, form and decision has a
   deep link and a keyboard path. A user who never walks the world can use every feature.
7. **Primacy requires a measured parity gate.** The walk reaches parity when every §10.5 destination
   and every retained V1 route has a walk route and a Playwright spec asserting empty, error, happy
   and one refusal or write; every action in the frozen census is reachable and schema-rendered; the
   named write flows round-trip; the accessibility and performance budgets are met; and the owner
   signs the result. The instrument is `scripts/build-walk-coverage.py` and its record is
   `docs/evidence/walk-coverage.json` — never a prose claim.
8. **Primacy is reversible until `apps/web` is retired.** The surface is additive: removing the
   navigation link and the old-route redirect map restores the app with no data loss. Retirement of
   `apps/web` is a separate, later decision taken after a stabilisation period.
9. **The governing spec records the exception.** SPEC_V2 gains §10.5.11 (the client's boundary) and
   D67 (the owner ruling, the gate and the reversal path). The V2 coverage record (ADR 0013) is
   unchanged and continues to measure `apps/web`.

## Why

- The owner's direction is explicit, and the interaction model is genuinely different: a spatial,
  role-oriented walk is not a reskin of a sidebar console.
- A separate surface is the only way to evaluate a game engine without putting a frame loop and a
  WASM engine into the operator bundle, and the only way to retire either client without rewriting
  the other.
- The backend already supports it: 597 actions are registered, `actions.describe` carries the input
  and output JSON Schema, and every write already has an envelope, headers and a typed refusal. A
  second client therefore needs no backend fork; it needs a contract-faithful one.
- The risk this ADR accepts is duplication of shell, auth and tests. It is contained by one action
  registry, one decision store, one set of read models, a shared census, and a parity instrument
  that makes an omitted destination visible.

## Alternatives considered

- **A game mode inside `apps/web`.** Rejected: it couples a frame loop and (if Bevy) a WASM engine to
  the operator bundle, forces one release cadence on two very different surfaces, and makes the
  engine spike unmeasurable in isolation. It also cannot become a clean replacement path.
- **A reskin of `apps/web`.** Rejected: it delivers neither the spatial navigation nor the
  role/room model the owner asked for, at the cost of a full restyle of 43 screens.
- **An iframe or WebView of the mock.** Rejected: the mock has no authentication, no registry and no
  live rows; ADR 0013 already rejected embedding the design pack as a substitute for an
  implementation. It would make the coverage record lie.
- **A public read-only lens.** Rejected by the owner on 2026-11-26: the walk must have all
  functionality, so it must be able to write through the registry.
- **A second backend for the walk.** Rejected by AP-11 and AP-12, and by ADR 0013: one action registry,
  one decision store, no second source of truth.

## Consequences

- Positive: the game UI can be built and measured without weakening the app; either client can be
  retired without a backend change; the owner gets a real basis for the primary-UI decision.
- Cost: a second shell, auth flow and browser suite; two clients must track each destination's
  contract. The parity instrument and per-destination specs are the mitigation, and a change that
  updates one client without the other is visible in CI.
- Delivery: `docs/plans/03-DELIVERY.md` defaults to one plan = one issue. The walk is
  multi-session by shape; the plan's five-issue split — a dependency-bearing parent G0 and four
  file-disjoint wings S1–S4 — is **approved 2026-11-26** as the written exception (rule decision
  under the published delegation). The inception unit (#792) is the P0 §5 definition step, not a
  sixth split. `lane/` branches are not used for new work; the inception issue adopted the
  in-flight docs lane.
- Serving: a scoped `/walk/*` fallback in `crates/api/src/web.rs` (GET/HEAD only, non-asset paths)
  and a Dockerfile copy of the static output; both are serving changes, not API surface. Without the
  fallback, a walk deep link currently renders the operator app's `index.html`.
- Identity: an external redirect-URI registration is required before production sign-in works.
- Performance: if Bevy is selected, its wasm bundle and startup are the dominant risk; the P0 spike
  measures them and the canvas baseline remains a working fallback behind the same port.
- The design pack keeps its role: `/design/` is unchanged, and the walk does not ship inside it.

## Revisit triggers

- The parity gate cannot be met without adding backend surface (it must not be added).
- Bevy on the web misses the agreed budgets and the canvas baseline cannot close the gap.
- Maintaining two clients costs more than the primacy decision is worth.
- The owner declines primacy at P6; the walk remains an alternative client and this ADR stays
  proposed rather than accepted.

## Links

ADR 0001 (CSR by measurement) · ADR 0013 (the app is the UI) · SPEC_V2 §10.5, §10.5.11,
§15.1 D66/D67 · `docs/design/GEMBA-WALK-SPEC.md` · `docs/plans/GEMBA-WALK.md` ·
`docs/plans/inception/GEMBA-WALK/` (the published inception set) · accepted 2026-11-26; the
inception unit #792 publishes the set and the build issues are created after it.

## Superseded in part 2026-12-01

ADR 0025 keeps the separate client (decision 1), the shared contract (3), the identity (4, as
amended by ADR 0024), the port (5), the deep-link rule (6) and the reversibility principle (8), and
**supersedes decisions 2 and 7**: the walk is a permanent second UI beside `apps/web`, not a
candidate primary; the primacy gate is replaced by the completeness gate. The host and identity
decisions remain as ADR 0024 records them.
