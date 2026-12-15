# Bevy: the floor controls' decisions move natively — plan (written 2026-12-11, after #2147)

Status: **follow-up unit, not yet claimed.** Written because #2147's verification exposed the gap
and the crate's architecture makes the obvious fix (native tests for the two floor-control systems)
impossible without this refactor. Do not fold into #2147 or any shipping PR.

## Why this exists

While validating #2147 (`issue/2147-walk-parity-gaps`), two e2e scenarios died together
(`G1970.P2.1` seat control, `G1970.P2.2` zone chips) with **no native signal anywhere**: neither
`sync_seat_controls` nor `sync_zone_chips` has a single test. A debugging card tried to add them and
hit three hard blockers, all verified at `326c34934e`:

1. **Module gating.** `crates/walk-game/src/lib.rs:29-30` — `#[cfg(target_arch = "wasm32")] pub mod
   world;`. The whole `world` module, including `world::input` where both systems live
   (`input.rs:989`, `input.rs:1116`), is not compiled by a native `cargo test -p walk-game`. A
   `#[cfg(test)] mod` inside it is dead code natively; an integration test under `tests/` cannot see
   it at all.
2. **Dependency gating.** `crates/walk-game/Cargo.toml` puts `bevy` (with `bevy_ui`, `bevy_text`,
   `bevy_ui_widgets`) under `[target.'cfg(target_arch = "wasm32")'.dependencies]`. Both systems
   consume `bevy::prelude::*` UI types (`Node`, `GlobalZIndex`, `Text`, the `spawn_button`/
   `spawn_line` bundles). Even un-gated, they cannot link natively.
3. **UI-layer gating.** `crates/walk-game/src/ui/mod.rs:16` gates `render` (hence `Theme`, `UiKey`,
   `button`, `style`) behind `wasm32`.

The crate's design is deliberate — "a host build never links a renderer" — so un-gating is **not**
the remedy. The remedy is the doctrine the crate already follows and #2147's own commit
`2f88f440d2` ("the floor's decisions move to the natively compiled model") already applied once:
**decisions live in natively compiled `model/*`; the wasm layer is a thin shell.**

## What is already native (do not re-extract)

- `model/seating.rs` — `seat_offer(position, stations, range)` (filters empty roles, nearest within
  range), `stand_offered(phase)`, `PlayerSeat` machine (`Free/Sitting/Seated/Standing`, `claim`,
  `release`, `walks`), `advance_paces`. Native tests exist.
- `model/building.rs` — `ZoneFilter::{chips, toggle, active, highlights}`, the six-zone palette from
  `Building::load()`. Native tests exist (`the_floor_renders_one_chip_per_zone_and_each_toggles`).

## What is still wasm-only and untested (the refactor)

In `world/input.rs`, the shell between those model decisions and the ECS:

- `sync_seat_controls` — chooses `SeatFamily::{Seated, Take, None}` from the seat phase + the offer
  result, writes the `SeatOffer` resource, and rebuilds the keyed control layer (`world.seat.take`,
  `world.seat.stand`, `world.seat.role`) only when the family changes; `seatable_stations` maps
  `rooms_on(level)` room ids to roles and filters `StationMarker` entities.
- `sync_zone_chips` — maps `filter.chips(&building.0)` to `floor.zone.<slug>` buttons plus the
  keyed state line `floor.zone.<slug>.state` ("on"/"off"), into the `ZoneChips` layer.

## The refactor

1. Extract the two remaining decisions into pure native functions in `model/*`:
   - `seating::seat_family(phase, offer: Option<Seat>) -> SeatFamily` (or the enum the shell uses) —
     seated → Seated; walking with an offer → Take; otherwise None.
   - `building::chip_states(zones, active) -> [(id, on)]` — the chip key + state-line fact per zone.
   Both pure, both in natively compiled modules, both unit-tested there.
2. Reduce `world/input.rs` to the shell: read the model decision, spawn/cull the keyed layer, write
   the state line. No decision logic left in the shell.
3. Add the coverage that was impossible before: integration tests under `crates/walk-game/tests/`
   (a new `test_*`-named file, no `@verify=` id — these are not contract scenarios) asserting the
   extracted decisions, and — if the shell's spawn/cull is ever extracted further — its keys.
4. Leave the e2e scenarios (`G1970.P2.1`, `G1970.P2.2` in `workstation.world.spec.ts`) untouched:
   they remain the end-to-end proof of the shell.

## Acceptance

- `cargo-guard test -p walk-game` green, including the new native decision tests.
- The two e2e scenarios still green in the interaction batch.
- No behavioural change in the game: the shell's family selection and chip state lines are
  byte-identical before/after (the e2e bridge facts prove it).
- One issue, one branch, one PR under rollup #1288; files touched: `model/seating.rs`,
  `model/building.rs`, `world/input.rs`, one new native test file.

## Out of scope

- Un-gating `world`/`ui`/`bevy` for native tests (rejected: against the crate's design, and it would
  drag a renderer dependency into every host build).
- Any change to the wasm size recipe (CR-WALK-005) or to #2147's six scenarios.