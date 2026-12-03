# The look and collision record — the cinematic interior

Measured 2026-12-03 for issue #1379, on the reference M4 Pro against the artifact built from the
unit branch `issue/1379-game-look`, in Chromium under the machine-wide browser lease (ANGLE
Metal Renderer: Apple M4 Pro, WebGL2). The look direction is the owner's (2026-12-03): the mock's
flat, stylised "Sims 3" presentation is superseded by a lit, textured, cinematic interior (the
GTA 6 reference set).

## What changed

| Part | Before | After |
|---|---|---|
| Collision | the avatar was clamped to ±15.3/±8.3 and walked through every desk, wall and fixture | 30 solids on O1 (stations and their chairs, columns, lift posts, the stair flight, the andon post, the planters), registered by the same pass that spawns the geometry; circle-vs-AABB movement with sliding, rebuilt on every floor change |
| The room | a bare slab, one flat material, one directional light | an enclosed shell: plaster walls with skirting and a panelled wainscot, a glass curtain wall with mullions, a ceiling with five emissive light coves, four concrete columns, a dusk city plate and a ground plate beyond the glazing |
| Materials | `StandardMaterial` with `perceptual_roughness: 0.92`, no textures | 21 textured materials from 7 generated, mipmapped images: terrazzo floor with a roughness map, woven carpets, wood grain, brushed metal, plaster, a lit-window city plate |
| Light | `Tonemapping::None`, ambient 380, one shadowless-key sun | ACES-fitted tonemapping, HDR + bloom (0.14), a 30 000 lux sun raking through the curtain wall with a shadow cascade, six 7 000 lm ceiling fixtures, ambient 650 |
| Camera | distance 7.2, pitch 0.34, FOV 50, no clipping | distance 4.4, pitch 0.22, FOV 58, clipped inside the storey's interior box |
| HUD | parchment/wood/teal | near-black glass, warm off-white ink, hot accent; contrast floors still asserted natively |
| Figures | one capsule per station | a built humanoid (trousers, torso, arms, head, hair) per station with a phase-offset idle sway; the player uses the same builder |

## Machine-readable look surface

`state()` now carries `look` and `floorBase`, and `window.__walkGame.collision()` publishes the
active floor's solids. On O1 the values measured in the browser are:

| Field | Value |
|---|---|
| textured materials | 21 |
| generated images | 7 |
| lights | 7 (sun + 6 ceiling fixtures) |
| shadow-casting lights | 1 (the sun) |
| bloom | true |
| tonemapping | `aces_fitted` |
| colliders | 30 |

## Artifact and budgets

| Item | Value |
|---|---|
| wasm (raw, name section stripped) | 54,811,061 B |
| glue `walk_game.js` | 106,812 B |
| wasm gzip (level 9) | 11,321,367 B |
| transfer measured (gzip wasm + glue) | 11,345,847 B |

CR-WALK-004's proposed transfer ceiling is 12.0 MB (12,582,912 B); the artifact is inside it.
`bevy_post_process` (bloom) is the one feature added; the tonemapping curve stays analytic, so
`tonemapping_luts` and its ~5 MB of ktx2/zstd data remain out of the build.

## F-UI0, five cold runs on this artifact

`crates/walk-game/e2e/fui0.mjs`, one run per browser-lease session (the batch outlives the
lease's 900 s cap; the limitation was recorded on #1283). Cold context each run, cache disabled,
Slow 4G and 4x CPU for the load row only.

| Metric | Median (min–max) | Ceiling | Verdict |
|---|---|---|---|
| bytes gzip (wasm+glue) | 11,345,847 (min 11,345,847, max 11,345,847) B | 12,582,912 B (CR-WALK-004 proposed) | PASS |
| bytes gzip, unamended row | 11,345,847 (min 11,345,847, max 11,345,847) B | 6,291,456 B (pre-registration) | MISS 1.80x |
| request count | 3 (min 3, max 3) | 6 | PASS |
| cold load → first interactive | 56,228 (min 56,222, max 56,351) ms | 4,000 ms | MISS (the pre-registration row; CR-WALK-004 splits it by artifact) |
| frame p50 / p95 | 16.7 / 16.8 ms | 16.9 / 33 ms | PASS |
| long tasks > 50 ms in the frame window | 0 (min 0, max 0) | 0 | PASS |
| long tasks > 50 ms during the throttled boot | 2 (min 2, max 2) | — (recorded) | — |
| heap after 5 min | 1.052x (1.036–1.085) | 1.5x | PASS |
| heap after 20 floor changes | 1.067x (1.052–1.101) | 1.5x | PASS |
| console errors | 0 across five runs | 0 | PASS |

The runtime rows are what the look had to preserve (six fixtures, one shadow cascade, bloom): the
frame budget holds. The two transfer rows are the pre-registration's own arithmetic, unchanged by
this unit; they were inside CR-WALK-004's proposed ceilings in the previous artifact and remain so.

## e2e

The full game suite at the head: **20/20** — `look.spec.ts` (5), `world.spec.ts` (2),
`building.spec.ts` (2), `ui.spec.ts` (2), `platform.spec.ts` (3), `destinations.spec.ts` (3),
`verify.spec.ts` (3).

The collision scenarios sample the avatar every 120 ms while it walks and assert the true
invariant — the avatar's circle never overlaps a published solid — plus a closest approach of the
avatar's radius, so "it stopped" is measured against the map the renderer built, not a guessed
path.

## Defects the browser found, each fixed

1. **The camera clip collapsed the boom.** The interior box is storey-local; the avatar and focus
   are world positions, so every floor above B3 clipped the boom to 12% and the camera sat on the
   avatar's shoulders. The clip now subtracts the storey base.
2. **The glass wall cast an opaque shadow.** Blended transparent surfaces still write the shadow
   map in Bevy, so the curtain wall shut the sun out of the whole floor. The pane is a
   `NotShadowCaster` now; the mullions still cast their stripes.
3. **A second directional light killed the sun.** Measured as a control: adding a shadowless
   directional fill removed the sunlit floor entirely. The fill is ambient + ceiling fixtures;
   no second directional light.
4. **The city plate was upside down.** The backdrop image was written top-down while the plane's
   v axis runs up the wall, so the sky sat underground and the view through the glazing was a
   dark navy void. The image is generated bottom-up now.
5. **The stair flight lost its fixture marker** in the scene rewrite, so the inventory reported
   `stairs: false` on every floor; the first step carries the marker again.
6. **The andon post sat on the camera's axis at the spawn point,** filling the opening frame with
   a red pole. The spawn moved to the aisle's west side.

## Visual evidence

Captured in the real browser at 1280×720 on the final artifact: the opening view over the sunlit
aisle (mullion shadows across the terrazzo), an orbit showing the bands and desks, the face of
the glazed wall with the dusk city, and the walk position. Paths are recorded on the issue.
