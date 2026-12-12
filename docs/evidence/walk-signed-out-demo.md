# The signed-out demo — unit #2265 evidence

Head of record: `issue/2265-signed-out-demo`. Baseline `origin/main@d6b669f44f` (builds on #2264's
merged session gate, `ebe66362d1`). Scenario ids: `DEMO.1`–`DEMO.6` in the unit issue.

## The defect, measured

Signed out, the destination panel held one source: the platform bridge. With no manifest every
action read settled `Denied`, so `/jobs` drew the three denial rows and the write block — the
commercial visitor saw a permission wall, no data and no honest way forward.

## The change

- **`destinations/demo/`** — 14 fixtures embedded with `include_str!` (rows authored from
  `seed/programme.json`, `seed/catalogue.json`, `seed/organisation.json`,
  `seed/capability.json`, `seed/output-standard.json` and `game.js makeState`; decisions,
  approvals/policies and runs have no seed and were authored in the domain vocabulary). A
  thread-local store serves `read_output`/`read_get`, `describe` answers the modelled actions, and
  `submit` applies the in-memory reducer. Two native tests: every action has non-empty `output.items`;
  publish grows the releases list by one and an unmodelled action errors.
- **`state.rs`** — `Source::{Live, Demo}` (demo = `SignedOut`); the read model takes the action's
  **output** (the `{"output":…}` envelope unwrapped exactly as the live `invoke` does); the demo
  branches never spawn a request; the console, board action and artefact paths refuse honestly;
  reads are **withheld while `Booting`** (a GET read would otherwise hit `/api` with nobody signed
  in), and the route sync reloads the open screen on the first settled frame.
- **`screen.rs`** — the SignedOut arm draws a keyed `dest.demo.label` ("Demo data — sign in for
  your tenant") and the `dest.signin` CTA, then falls through to the reads/write; the live grant
  gate is skipped in demo mode so the form draws (an unmodelled action shows its honest describe
  message instead of a permission wall). The pre-demo gate remains as a fallback for a build
  without demo data.
- **`plugin.rs`** — reloads the open screen when the boot settles.

## Verification

Head measured: `44b0874b4c`. Run [48886703347](https://github.com/nonagenticai/conveyor/actions/runs/48886703347)
(`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=(GATE|TENANT|DEMO)`):
jobs **native success · wasm success · e2e success**.

| Scenario | Result |
|---|---|
| DEMO.1 | PASS 53.2 s — `/jobs` signed out: three ready demo reads with rows, the demo label and CTA, zero `/api` |
| DEMO.2 | PASS 5.9 min — all ten prospect routes settle ready with rows, every catalog column key present (native test `every_prospect_route_row_carries_its_catalog_columns`) |
| DEMO.3 | PASS 3.2 min — `job_releases.publish` round-trips in memory (one new row), zero `/api` |
| DEMO.4 | PASS 55.2 s — an unmodelled write refuses with the demo's own sentence, zero `/api` |
| DEMO.5 | PASS 3.0 min — the label and CTA on three routes; signing in leaves the demo |
| DEMO.6 | PASS 5.8 min — the boot deep link (`/boards`, a raw GET read) plus the ten-route tour: zero `/api` |

Regression set at the same head: GATE.1–GATE.6 and TENANT.1–TENANT.3 all PASS (52.7 s / 3.4 / 2.2 /
2.2 / 3.3 / 2.5 min; 1.8 / 2.8 / 1.8 min). **GATE.1 evolved with this unit**: the signed-out door
is now the labelled demo, so its assertion is the label + CTA + ready demo reads + zero `/api`
instead of "nothing drawn".

The same interaction suite passed again at `4e626ca1b2` ([48896012902](https://github.com/nonagenticai/conveyor/actions/runs/48896012902), e2e success — the run whose native job caught the new column test's own envelope bug). The final head `6f83d80cb5` is compiled green by [48902353835](https://github.com/nonagenticai/conveyor/actions/runs/48902353835): native (with the three demo tests), wasm and the smoke suite.

Non-compiling local gates at the head: `cargo fmt --all -- --check` 0 · `cargo metadata --locked`
0 · `python3 scripts/build-walk-coverage.py --check --game` 0 (routes 67, actions 872, gaps 0).

## Audit findings closed in the loop

The first audit returned NO: a boot-time deep link to a GET-read screen (`/boards`) issued a real
`/api/projects` request while signed out and never reloaded, because `demo_pending` keyed on
`Denied`, which GET reads never are. Fixed by withholding reads in `Booting` + the settled-frame
reload, and DEMO.6 now starts from that deep link. A second audit note — the decision/run reducers
are reachable by no current screen write — is recorded: `job_releases.publish` is the one modelled
action a screen routes today; the other three remain for the action-surface follow-up.

## Deployed receipt (post-merge, not an acceptance id)

After the image carrying this merge is published: sign in nowhere and open `game.nonagentic.ai`
signed out — the ten prospect routes must draw the demo label and rows with no `/api` traffic; then
`fr-test` signs in and the live workspace replaces the demo.
