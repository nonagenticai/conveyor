# CR-WALK-005 — the LOOK-3 transfer ceiling

Status: **Accepted — owner decision 2026-12-04.** The owner was asked: "The new Vice City look adds
about 80 KB to the game's download (12.66 MB instead of the current 12.58 MB limit). That extra
80 KB is what lets the game load the real photo textures and lighting. Which do you want?" and chose
**Approve bigger download**. This record carries that decision; no session signs for the owner.

CR-WALK-004 (Proposed) set the wasm + glue transfer row at 12 582 912 B (12.0 MB). CR-004 itself
says an increase above 12.0 MB is a new change request; this is that request.

## The row

| Row | Before | Measured at the LOOK-3 head | New ceiling |
|---|---|---|---|
| wasm + glue bytes, gzip (world + UI) | ≤ 12 582 912 B (CR-004, Proposed) | **12 661 565 B** (wasm 12 646 158 + glue 15 407) | **≤ 12 727 101 B** (measured + 64 KiB) |

Headroom: 65 536 B. The six runtime rows in CR-004 are unchanged.

## Why the increase

LOOK-3 (#1505, PR #1506) replaces the generated placeholder art with real, licensed assets:

- the `jpeg` decoder is what loads the photographic surface maps (the decoder alone was measured
  at ~174 KB gzip when LOOK-2 removed it);
- the custom `.walkcube` sky loader and the look's adoption code;
- the licensed fonts are assets, not wasm, so they do not count here.

The alternatives the owner declined: keep 12.0 MB and revert to generated surfaces (the room
loses the GTA reference read), or keep 12.0 MB with lower-resolution textures and fewer camera
effects (a weaker middle ground).

## What is not in this row

The look assets themselves — 1 049 423 B in 21 files under `web/assets/look` — are served as
assets outside the wasm+glue row and are fetched progressively after boot, so the 60 s Slow-4G
readiness row is not blocked.

## Evidence

`docs/evidence/walk-look2.md` §LOOK-3: the sources and licences, the measured bytes, the look
surface values and the frames. The committed bake is verified offline by
`scripts/walk-game/look-assets.py verify` in `bevy.yml` and by `crates/walk-game/tests/look_assets.rs`.

## Recording

- Decision: owner, 2026-12-04, via the session question ("Approve bigger download").
- Arithmetic: 12 646 158 + 15 407 = 12 661 565 B; + 65 536 B margin = 12 727 101 B.
- Scope: the transfer row only; runtime and accessibility rows are untouched.
