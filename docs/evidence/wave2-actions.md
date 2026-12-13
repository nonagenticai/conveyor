# The knowledge floor's lesson loop — unit #2390 evidence

Head of record: `issue/2390-wave2-catalog`. Baseline `origin/main@90532f9dfc` (2026-12-12).
Scenario ids: `W2.1`–`W2.4` in the unit issue.

## The defect, measured

`/knowledge` and `/knowledge/memory` each carried a single primary write
(`ScreenSpec.write = lessons.propose`) while the parity client
(`apps/walk/src/destinations/{knowledge,memory}.js`) opens the whole lesson lifecycle — propose,
review and promote — from the screen. The improvement loop could not finish on the game's
knowledge floor.

## The change

- **`data/screens.json`** — `/knowledge` and `/knowledge/memory` declare
  `lessons.propose` → `lessons.review` → `lessons.promote` in the parity client's order, with
  empty `initial` (additively: the existing write form and the action row coexist, the #2352 Jobs
  precedent). No row actions are added: the draft catalog's entries on `/knowledge/sources` and
  `/storyboards*` are out of this unit — the storyboard routes bypass the generic renderer
  (`spawn_storyboard`), and `knowledge.query`/`memory.recall` are form-invoked reads the catalog
  does not carry.
- **`tests/wave2_catalog.rs`** — `@verify=W2.1`, the native catalog contract: both routes load,
  each carries the three actions in order with their parity labels and no prefill.
- **`e2e/wave2.spec.ts`** — `@verify=W2.2`–`W2.4`: propose describes and submits the form's
  input, an ungranted lesson action draws nothing and issues nothing, and the signed-out demo
  draws no lesson control and makes no `/api` request.
- **`e2e/playwright.config.ts`** — the interaction project's match gains `wave2`.

## Verification

Head measured: `dd071125a0`. Runs at that head: `preflight.yml`
[49075389373](https://github.com/nonagenticai/conveyor/actions/runs/49075389373) **success**; the
push run [49075389259](https://github.com/nonagenticai/conveyor/actions/runs/49075389259)
(`bevy.yml`, paths-filtered) **native success · wasm success · e2e (render/boot smoke) success**;
the interaction dispatch
[49075395353](https://github.com/nonagenticai/conveyor/actions/runs/49075395353)
(`e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W2\.`) ran exactly the three W2
specs — **3 passed (6.8 min)**.

| Scenario | Result |
|---|---|
| W2.1 | PASS — the tagged native test `crates/walk-game/tests/wave2_catalog.rs` in the native job; `python3 scripts/build-walk-coverage.py --check --game` reports routes 68, actions 916, gaps 0 |
| W2.2 | PASS 4.6 min — lessons.propose is described under its own name, its typed title rides the invocation |
| W2.3 | PASS 1.7 min — an ungranted lessons.promote draws no control and issues no describe/invoke |
| W2.4 | PASS 31.9s — the signed-out demo draws none of the three controls and makes zero `/api` requests |

Non-compiling local gates: `cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 ·
`bash scripts/ci/tests/walk_game_e2e.sh` 0 · `git diff --check` 0 · coverage instrument 0 gaps.

## Known boundary, recorded not hidden

- The lesson actions open with empty `initial` (the parity client does the same); the describe
  supplies their fields at open time. The open question in the issue (a lesson picker rather than
  free input) is answered by parity: no picker.
- The route keeps its existing `write` (Propose a lesson) and adds the ordered actions, exactly
  as `/jobs` did in #2352.

## Deployed receipt (post-merge, not an acceptance id)

After the image publishes: signed in on `game.nonagentic.ai`, `/knowledge` and
`/knowledge/memory` draw Propose a lesson, Review a lesson and Promote a lesson; signed out, the
floor draws none of them with no `/api` traffic.
