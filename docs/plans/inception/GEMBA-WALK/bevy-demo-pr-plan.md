# Bevy demo pull request plan

Finish the existing [#1572 signed-out demo](https://github.com/nonagenticai/conveyor/issues/1572) in one PR against `main`. The review route starts in Operations 1 (O1), where the player approaches a colleague and opens their workstation. The player then walks down to Basement 1 (B1) and takes the lift back to O1. The existing branch implements this route. The remaining work is to prove it in a browser and bring its release artifact within the approved transfer budget.

## Baseline on 2026-12-05

- Remote `main` was `dce4904ac`, 111 commits ahead of the shared checkout. It includes the Bevy integration, LOOK-3, tenant selection and the Bevy browser workflow. The game workflow runs render and boot smoke on pushes and selects the full suite on dispatch. [Bevy integration #1371](https://github.com/nonagenticai/conveyor/pull/1371) · [LOOK-3 #1506](https://github.com/nonagenticai/conveyor/pull/1506) · [Tenant selection #1551](https://github.com/nonagenticai/conveyor/pull/1551) · [Browser workflow #1558](https://github.com/nonagenticai/conveyor/pull/1558)
- `issue/1572-bevy-demo` was at `d31841ba9`, with a live claim and no PR. The branch adds character models and gait blending, colleague collision and dialogue, camera modes, a revised HUD, walkable stairs and a rideable lift. Playwright discovers both demo cases. The green Bevy run for implementation commit `757dee12a` contains native and wasm jobs. At `d31841ba9`, GitHub lists a green preflight. The two demo scenarios still need browser results for the proposed PR head. [Branch](https://github.com/nonagenticai/conveyor/tree/issue/1572-bevy-demo) · [Bevy build](https://github.com/nonagenticai/conveyor/actions/runs/47408497555) · [Preflight](https://github.com/nonagenticai/conveyor/actions/runs/47408524153)
- The downloadable `757dee12a` artifact totals **12,777,731 B** for wasm and glue recompressed with the Playwright server's Node gzip level-9 method. That is **50,630 B over** the **12,727,101 B** ceiling. The Linux CI log also records **12,808,477 B for wasm alone** using its `gzip -9` command. The three demo GLBs total **6,578,580 B on disk** and need their own cold-load measurements. [CI artifact](https://github.com/nonagenticai/conveyor/actions/runs/47408497555) · [CR-WALK-005](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/docs/plans/inception/GEMBA-WALK/14-change-request-005-look3-transfer-ceiling.md)
- The latest full software-render dispatch on the separate #1581 branch finished with 26 passes, 10 failures and 5 tests that did not run. Use the existing smoke profile for CI feedback and run the physical route at full quality on GPU-backed WebGL2. [#1581 test profile work](https://github.com/nonagenticai/conveyor/issues/1581) · [Dispatch report](https://github.com/nonagenticai/conveyor/actions/runs/47428364105)

## Spec boundaries

GEMBA-WALK-SPEC §2 specifies physical stairs and lifts, selectable camera modes and fast travel through the directory or palette. §§3, 5, 6.5 and 8 govern manifest authority, Bevy sheets, focus and keyboard access. Keep the workstation on the existing destination path, with sign-in and tenant selection before live work. Signed-out movement and local panels can be demonstrated without `/api` requests. SPEC V2 §10.5.11 preserves the shared action contract and §5.8 governs the work package and its PR evidence. [GEMBA-WALK-SPEC](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/docs/design/GEMBA-WALK-SPEC.md) · [SPEC V2](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/docs/SPEC_V2.md)

GEMBA-WALK-ECS §§1, 2 and 6 give the API authority over programme records and specify a headless fixed-step simulation. The demo currently runs avatar movement and lift timing in `walk-game`'s variable-frame `Update` schedule, alongside the separate `walk-world` simulation. Treat deterministic traversal and renderer integration as follow-up architecture work. Verify movement at different frame rates for this demo and keep local interaction tied to session and presentation state. [GEMBA-WALK-ECS](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/docs/design/GEMBA-WALK-ECS.md) · [Demo WorldPlugin](https://github.com/nonagenticai/conveyor/blob/d31841ba93145dbd489d2b7d132cd45e625a54ff/crates/walk-game/src/world/mod.rs)

## Implementation and review order

1. **Continue on the existing claim.** Coordinate with the current claimant and use the existing `issue/1572-bevy-demo` branch in an issue worktree. Check its merge result against current `main`, especially the browser workflow and tenant selection. Keep [#1581](https://github.com/nonagenticai/conveyor/issues/1581) as related CI work. [Delivery process](../../03-DELIVERY.md)
2. **Bring the release artifact within budget.** Rebuild the current head with the pinned Rust and wasm-bindgen versions and the existing strip step. Measure wasm and glue independently and total the gzip transfer. Measure the `png` feature cost introduced by the branch before choosing an optimization. If image encoding changes, check hair alpha and silhouettes in the game and update the asset recipe and hashes. Record the GLB payload and when those assets arrive. [Demo asset recipe and credits](https://github.com/nonagenticai/conveyor/blob/d31841ba93145dbd489d2b7d132cd45e625a54ff/web/assets/models/demo.LICENSE.md)
3. **Run both real-input paths on the same release artifact.** Use GPU-backed Chromium with full-quality rendering. Reuse the two demo tests and fix issues that prevent either scenario from passing. Check the return from the workstation to the world, regressions in keyboard directory and palette access, and sign-in and tenant selection with the existing specs. Use the established Bevy workflow for native, wasm and smoke evidence. [Demo tests](https://github.com/nonagenticai/conveyor/blob/d31841ba93145dbd489d2b7d132cd45e625a54ff/crates/walk-game/e2e/demo.world.spec.ts)
4. **Attach evidence and open one PR.** Use `#1572 walk: make the Bevy building playable as a visual demo` against `main` with `Closes #1572`. Carry the issue's story, Gherkin, INVEST and Definition of Done into the PR. Record one evidence entry per scenario with the command, result, artifact or capture, and head SHA. [Delivery process](../../03-DELIVERY.md) · [#1572 acceptance contract](https://github.com/nonagenticai/conveyor/issues/1572)

## Evidence required for review

| Check | Passing evidence |
| --- | --- |
| `P1.1` colleague and workstation | Real input reaches a colleague and stops at contact. Conversation opens the correct workstation. Both camera modes work. The existing sign-in state appears for live work and closing the panel restores movement. |
| `P2.1` stairs and lift | The player descends, briefly reverses and reaches B1 by walking. The player calls and enters the lift, selects O1 and rides back out. The trace shows intermediate avatar heights and arrival on the expected floor. |
| Regression checks | The `walk-world` and `walk-game` native suites pass, the release wasm builds and the Bevy smoke report is green. Directory and palette navigation, workstation close and keyboard focus, and tenant selection still work. Check that the signed-out demo issues no `/api` calls. |
| Runtime and visuals | Record the candidate SHA, a full-quality capture of the route, gzip sizes and the GLB payload. Use the current F-UI0 protocol for game readiness (60 s at Slow 4G under CR-WALK-004's split timing), steady-frame p95 (≤33 ms) and heap (≤1.5× after the five-minute soak and after 20 floor changes). |

Core verification commands

```sh
cargo test --locked -p walk-world -p walk-game
cargo check --locked -p walk-game --target wasm32-unknown-unknown
npm ci --prefix crates/walk-game/e2e
npm run --prefix crates/walk-game/e2e e2e -- demo.world.spec.ts
```

Build `web/pkg` with the Bevy workflow steps before the browser run. Report F-UI0 against the amended limits. The checked-in `fui0.mjs` still prints the original 6 MiB and 4 s thresholds. [Bevy workflow](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/.github/workflows/bevy.yml) · [CR-WALK-004 runtime rows](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/docs/plans/inception/GEMBA-WALK/13-change-request-004-fui0-transfer-ceilings.md) · [CR-WALK-005 transfer row](https://github.com/nonagenticai/conveyor/blob/dce4904acf9385907ed08ea0de207c6966fe2917/docs/plans/inception/GEMBA-WALK/14-change-request-005-look3-transfer-ceiling.md)

## Follow-up after the demo

The next product slice can prove one authenticated O1 workstation on real seeded tenant data through physical approach, directory and palette. Cover the manifest gate, keyboard focus return, Back and reload, and the server's refusal using the existing platform bridge. The wider visual roadmap also calls for a shared pointer and keyboard target resolver, deterministic traversal, the Kata lift and the remaining floor kit. Keep production rollout and client parity tied to their own evidence. [GEMBA-WALK-SPEC §§5–9 and 13](../../../design/GEMBA-WALK-SPEC.md) · [SPEC V2 §10.5.11](../../../SPEC_V2.md#10511-the-walk-client)
