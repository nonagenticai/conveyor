# Wave 5 — the improvement floor's coach and lesson loop — unit #2393 evidence

Code head of record: `issue/2393-wave5-actions@65438cfa9f` (the evidence commit follows it).
Baseline `origin/main@fe5fea6bd5`. Scenario ids `W5.1`–`W5.4` in the unit issue. Parity:
`apps/walk/src/destinations/{improve,prompt-audit}.js` at `origin/main`.

## The gap, measured

`/improve` and `/evals/improvement` carried only the `kata.open` primary write: the parity
client opens the whole improvement surface — twelve screen controls (kata.open, lessons.propose,
coach.interrupt and the nine kata acts), the coach queue (`coach.list`) and the lessons
(`lessons.list`) with their row actions — from the same screen. `/measure/prompt-audit` carried
the audit list, the findings list and the `prompt_audits.start` write, but not the
`prompt_audits.check` control nor the finding's `decide` row action.

## The change

- **`data/screens.json`** — `/improve` and `/evals/improvement`: the twelve screen actions in
  the parity client's order with empty prefills (the kata id is a schema form field; the lookup
  has no read index); the `coach.list` (index 0) and `lessons.list` (index 1) reads at
  `{limit: 50}` with their table columns; the coach row actions `coach.triage`/`coach.remedy`/
  `coach.escalate` (field `id`, key `interruption_id`) and the lesson row actions
  `lessons.review`/`lessons.promote` (field `id`, key `lesson_id`, `if_match_key: "version"`).
  The existing `kata.open` write stays and joins the ordered actions (the wave-2 `/knowledge`
  precedent, resolving the issue's open question 1).
- **`/measure/prompt-audit`** — `prompt_audits.check` joins the actions alongside
  `prompt_audits.start` (label "Check a draft for obsolete prompt text"); the findings table
  gains the `prompt_findings.decide` row action (field `id`, key `finding_id`, input `{}`).
- **`tests/wave5_catalog.rs`** — three tests pinning the surfaces, read indices, labels and
  row-action keys (W5.1): the two focused surface tests and the combined acceptance node
  `the_improvement_and_prompt_audit_surfaces_parse_in_parity_order`, the scenario's `Verify:`
  target.
- **`e2e/wave5.spec.ts`** — W5.2–W5.4; `playwright.config.ts`'s interaction regex includes
  `wave5`.
- **`scripts/ci/tests/walk_wave5_e2e.sh`** — the scenario attestation's harness for W5.2–W5.4:
  it checks each tagged spec test exists, is not skipped or focused, is selected by the
  interaction project, and carries its scenario's assertions (If-Match, withheld control,
  zero `/api` requests), printing `ok: W5.x`. The browser execution itself is the interaction
  dispatch recorded below.

## Acceptance routes (scenario attestation)

`scripts/ci/scenario_attest.py` attests each scenario at the PR head. The issue body's `Verify:`
lines name the executable route per scenario:

- **W5.1** — `crates/walk-game/tests/wave5_catalog.rs::the_improvement_and_prompt_audit_surfaces_parse_in_parity_order`:
  the nextest node in the `checks-shard` JUnit corpus (shard 3, `walk-game::wave5_catalog`).
- **W5.2–W5.4** — `bash scripts/ci/tests/walk_wave5_e2e.sh W5.x`: the bounded offline harness
  printing `ok: W5.x`; the harness is not the player — the browser run is the `bevy.yml`
  interaction dispatch below.

## Verification

Measured at `65438cfa9f`:

- Push run [49294873340](https://github.com/nonagenticai/conveyor/actions/runs/49294873340)
  (`bevy.yml`, push): **native success · wasm success · e2e success** (render/boot smoke).
  `preflight.yml` [49294874160](https://github.com/nonagenticai/conveyor/actions/runs/49294874160)
  **success** (fmt + clippy `--all-targets -D warnings`).
- Interaction dispatch
  [49296244352](https://github.com/nonagenticai/conveyor/actions/runs/49296244352)
  (`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W5`):
  **native success (1.0 m) · wasm success (7.1 m) · e2e success — 3 passed (7.5 m)**.

| Scenario | Result |
|---|---|
| W5.1 | PASS — `wave5_catalog` 2 tests in the native job of run 49296244352 (and 49294873340); coverage `routes 71 · actions 931 · gaps 0` |
| W5.2 | PASS 3.9 m — `lessons.promote` carried `If-Match: 2` from the row's `version` and `lesson_id` from the row |
| W5.3 | PASS 3.0 m — the withheld `coach.escalate` drew no control or cell and issued nothing; exactly the twelve granted controls |
| W5.4 | PASS 36.6 s — the signed-out demo drew no improvement control and made zero `/api` requests |

## Known boundaries (recorded, not hidden)

- **The kata acts open with an empty input.** The parity client prefills the id from a
  `kata.get` lookup or a typed field; `kata.get` is not a declared read on either route (no
  path parameter names an improvement), so the pointer form `@<index>:…` cannot express it.
  The action sheet asks the player for the id (or the describe schema's fields), as the other
  empty-prefill controls do.
- **`prompt_findings.decide` is offered on every finding row.** Parity renders the control only
  when `finding.status === 'open'`; the row-action schema has no visibility precondition, so
  the catalog offers it and the server's state guard answers a decided finding.
- **`prompt_audits.check` is a read-effect action in the registry**
  (`crates/actions/src/prompt_audit/audits.rs:180`); it is catalogued in the action row because
  the issue and parity name it as a control. Its button label is the sheet title "Check a draft
  for obsolete prompt text" (the drafted catalog's label); parity's button text is the shorter
  "Check a draft" (`prompt-audit.js:117`).
- **`lessons.review` / `lessons.promote` are state-guarded on the server** (no
  `require_precondition`; `crates/actions/src/lesson.rs`), while `LessonView` carries `version`
  and the issue's W5.1/W5.2 require the row actions to declare `if_match_key: "version"` and
  the invocation to carry `If-Match: 2`. The field exists, the key fires and W5.2 proves the
  header is sent; the server's own guard on these two actions is the state transition.
- **`inference_usage.report` is not added to `/measure/usage` or `/metering`.** The action
  requires concrete `since`/`until` timestamps (`crates/actions/src/inference/usage.rs`), which
  the catalog's static input resolver cannot compute (parity computes now−30 d at runtime); the
  issue's P1 acceptance and Out-of-scope bullet omit the usage routes. A relative-window input
  convention is its own unit.
- **`prompt_audits.get` is not added as a row action.** The issue names "the finding decide row
  action"; the audit's detail sheet is a read opened through the console, not a row control.
- **Write form and action row coexist (`kata.open`, `prompt_audits.start`).** The renderer draws
  both `spawn_actions` and `spawn_write` (`screen.rs:630,648`), so the write action appears in
  the ordered action row and as the write form — the wave-2 `/knowledge` and wave-4 `/evals`
  precedent (`#2352` Jobs). Issue open question 1's default says "stays the write; no duplicate
  control"; W5.1 asks for the catalog's twelve screen actions. Delivered per the scenario and
  the precedent; the owner may drop the write form for these screens in a renderer unit.

## Independent verdict

`validator-deep` (fresh agent) returned **YES** on `e4e51d621e` across scope, catalog parity,
server contract, W5.1–W5.4 tests, evidence/DoD and out-of-scope. Its three findings are the
boundaries above: the write/action coexistence (finding 1), the two omitted draft items
(`inference_usage.report`, `prompt_audits.get` — finding 2), and the `prompt_audits.check`
button label (finding 3). None blocked the unit.

## Non-compiling local gates

`cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 · `bash
scripts/ci/tests/walk_game_e2e.sh` 0 · `git diff --check` 0 ·
`python3 scripts/build-walk-coverage.py --check --game` `routes 71 · actions 931 · gaps 0` ·
`python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json`
71 routes grounded · `cargo test -p walk-game --locked` (whole crate, through cargo-guard) all
tests passed including `wave5_catalog` (2).
