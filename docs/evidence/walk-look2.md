# LOOK-2 — the reference look (issue #1407)

Measured 2026-12-04 on the reference M4 Pro, against the artifact built from the unit branch
`issue/1407-game-look2`, in Chromium under the machine-wide browser lease (ANGLE Metal Renderer:
Apple M4 Pro, WebGL2). The direction is the owner's (2026-12-03): the flat, stylised presentation
is superseded by the cinematic interior of the GTA 6 reference set.

## What changed

| Part | Before | After |
|---|---|---|
| P1 the character | 17 `AnimationPlayer`s with **no `AnimationGraphHandle`** — every target was silently skipped, so the whole floor stood in the glTF's bind pose (arms out) | every animation root is wired to the graph and holds a real stance; the avatar walks with the clip while it moves and freezes where it stops |
| P1 the wardrobe | nine identical blue-striped runners | each figure wears its own muted cloth colour, the player a pale one |
| P2 the light | one sun over a flat ambient of 650; no reflections | a generated sky as `EnvironmentMapLight` (diffuse + mip-prefiltered specular cubes), a named EV100 exposure, ambient cut to 420 |
| P3 the surfaces | seven 256 px noise patterns, no normal maps | sixteen generated images: albedo, metal-roughness and normal maps per material, tangents generated on every primitive |
| P3 the floor | grey terrazzo noise with dark chips, stretched over 5 m tiles | warm polished stone slabs with grout joints, a joint height field and a roughness map |
| P4 the camera | boom 4.4 m at 0.22 rad (a diorama angle), FOV 58 | boom 3.4 m at 0.10 rad, 1.66 m over the slab (eye level), 0.42 m over the shoulder, FOV 55 |
| P5 the deploy | the image copied `web/index.html`, `platform.js`, `web/pkg` — **never `web/assets`**, so the deployed host had no character model | `web/assets` ships; the model is 281 KB after the stripper |

## Machine-readable look surface

`state().look` on O1, measured in the browser:

| Field | Value | Meaning |
|---|---|---|
| `textured` | 21 | materials carrying a base-colour texture |
| `images` | 16 | generated images (albedo, roughness and normal per material) |
| `normalMapped` | 22 | materials carrying a normal map |
| `environment` | true | the camera carries the sky's `EnvironmentMapLight` |
| `exposure` | 9.7 | EV100, Bevy's Blender-calibrated default, named so it cannot drift |
| `lights` / `shadowLights` | 7 / 1 | the sun plus six ceiling fixtures; one shadow caster |
| `wired` / `targets` | 374 / 374 | every animated target names a player that has a graph |
| `players` | 17 | one per animated root (the avatar and one per figure) |
| `colliders` | 30 | solids on O1, rebuilt per floor |

## Engine limits — measured, not assumed

Recorded from the browser console at boot on this device:

- **SSAO is unavailable on wasm.** `ScreenSpaceAmbientOcclusionPlugin not loaded. GPU lacks
  support: Limits::max_storage_textures_per_shader_stage is less than 5.`
- **Volumetric fog and the GPU environment filter need compute.** `Disabling
  EnvironmentMapGenerationPlugin because compute is not supported on this platform.` and
  `AtmospherePlugin not loaded. GPU lacks support for compute shaders.`
- **`GeneratedEnvironmentMapLight` and reflection probes are out.** Probes need binding arrays
  WebGL2 does not have, so the camera-attached `EnvironmentMapLight` is the only IBL path.

The sky is therefore generated on the CPU and filtered by hand: the diffuse map is convolved over
a 0.95 rad cone at 16 px, and the specular map is a 64 px cube whose cone widens per mip. Light
shafts would need a WebGPU path; they are out of scope and recorded as such.

## Artifact and budgets

| Item | Value |
|---|---|
| wasm (raw, name section stripped) | 60,139,815 B |
| glue `walk_game.js` | 106,812 B |
| wasm gzip (level 9) | 12,367,426 B |
| **transfer measured (gzip wasm + glue)** | **12,474,238 B** |
| CR-WALK-004's proposed ceiling | 12,582,912 B |
| head-room | 108,674 B (0.9 %) |
| character model | 280,740 B (was 438,044 B) |

The unit *added* features and still came in under the ceiling because two dead weights were
removed: the character's embedded JPEG stripe map (157 KB, stripped by
`scripts/ci/strip-glb-image.py`, which reproduces the asset byte-for-byte) and the `jpeg` decoder
it forced into the wasm (~174 KB gzip).

## Defects the browser found — each fixed, each recorded in the code

1. **The walk cycle never worked.** `attach_players` skipped any root that already had an
   `AnimationPlayer`; the glTF loader inserts one but never a graph handle, so all 17 players had
   no graph and every character stayed in the bind pose. The published `wired`/`elapsed` fields
   are the instrument that now catches it.
2. **`Exposure::default()` is EV100 9.7, not 0.** Pinning 0.0 — which reads like "no exposure
   compensation" — is 2^9.7 ≈ 830× brighter and washed the whole frame to white.
3. **The environment intensity is in candela, not "1.0 is normal".** 1400 clipped the interior
   white before the exposure was understood; 700 with the sun at 30 000 lux is the recorded
   setting.
4. **Bevy probes `<asset>.meta` on every load.** With no meta file it 404s, and a browser console
   error reds the e2e specs. `AssetMetaCheck::Never` is correct for a game with no asset
   processor.
5. **A wood and a brushed-metal pattern did not tile.** `noise(u * 3.0, v * 64.0, 64, …)` shifts
   the lattice by a non-multiple of its period across the seam; `noise_xy` gives each axis its own
   period. The native test `the_height_fields_tile_exactly` now guards every height field.
6. **Normal maps need tangents.** Bevy's PBR fragment shader gates the whole normal-mapping block
   on `VERTEX_TANGENTS`, and its primitives do not write them; they are generated once per
   primitive.

## e2e

Command: `npx playwright test` in `crates/walk-game/e2e`, against a real conveyor server on 8951
(Postgres 18 + Redis containers, the published image migrated with `--dev-seed`, the game host
configured so `/config.json` answers `conveyor-game`).

`npx playwright test` in `crates/walk-game/e2e` on the merged tree (`origin/main` at 231cf9942): **25 passed, 0 failed**. The suite runs in no CI job, so this local run is its gate. It covers `look`, `world`, `building`, `ui`, `platform`, `destinations` and `verify`.

The `@verify` scenarios this unit added: `LOOK.1.1`, `LOOK.1.2`, `LOOK.2.1`, `LOOK.3.1`,
`LOOK.4.1`. `LOOK.2.2` (a captured frame showing the sun's shadows) is recorded by the frames in
this unit's evidence rather than asserted from the state surface; `LOOK.5.1` is the deploy check
below.

## The frames

| Frame | What it shows |
|---|---|
| `walk-look2-walk.jpg` | the avatar mid-stride among figures standing at their stations — the walk cycle working |
| `walk-look2-room.jpg` | the stone floor with the sun's shadows across it, the curtain wall, the boards |

## LOOK-3 — the real assets (same unit, second slice, 2026-12-04)

The owner's follow-up: the reference read wants assets that exist on the internet, adapted for
the game — not more generated patterns. This slice keeps every LOOK-2 part and scenario and
replaces the placeholders as each download lands. The unit is still one branch and one PR.

### Sources and adaptation

Every source is CC0 or OFL and pinned by sha256 in `web/assets/look/manifest.json`; the licence
table with the conversion note per file is `web/assets/look/LICENSES.md`.

| Asset | Source | Adaptation |
|---|---|---|
| environment / reflections | ambientCG `IndoorEnvironmentHDRI003` 1K (EXR) | decoded to float, rotated so the brightest window sits at `SUN_EULER`, exposure-normalised, warmed, GGX-prefiltered into the 64 px specular cube + mips and the 16 px cosine diffuse cube; packed as `sky/sky.walkcube` (274 444 B) |
| floor | ambientCG `Terrazzo001` 1K | 512 px albedo (sRGB), OpenGL normal, roughness packed into G with metallic 0 in B |
| walls / ceiling / columns | Poly Haven `grey_plaster` 1K | same packing |
| timber | Poly Haven `wooden_floor_02` 1K | same packing, tint-neutral |
| city backdrop | Poly Haven `venice_sunset` 1K HDR | Radiance RGBE decoded, 120°×60° window, ACES tonemap, Vice City pink/purple/orange grade, deterministic skyline + landmark silhouettes, stored bottom-up for `Plane3d` (1024×512) |
| palms | Kenney Nature Kit `tree_palmDetailedTall.glb` | 7 instances outside the glazing, re-dressed as dark non-metallic silhouettes so their crowns sit in the window band |
| HUD / body / wordmark | Google Fonts `Barlow-Regular`, `BarlowCondensed-SemiBold`, `DMSerifDisplay-Regular` (OFL) | Latin subsets via fontTools, loaded as `Font` assets |

### What the runtime does

- `SkyCubeLoader` parses the `.walkcube` container and adopts it over the camera's analytic
  `EnvironmentMapLight`; a missing or malformed file leaves the LOOK-2 sky in place.
- The nine surface maps load with explicit sRGB/linear settings; the adopted CPU mip chains are
  built because the JPEG loader emits one level and WebGL2 samples an incomplete texture as
  black. The generated maps remain the fallback.
- `apply_look_font` re-fonts every default `TextFont` (Barlow), marks HUD labels condensed and the
  wordmark display; an unparsed font leaves FiraMono.
- `dress_floors` stamps the palms, the neon rail/uprights and the identity-uv wordmark plane onto
  each new `FloorRoot`; the four-way uv grid measured the plane's identity as the upright,
  unmirrored orientation.
- The camera gains `DistanceFog` (warm, 40–400 m), `Vignette`, `ChromaticAberration` and
  `LensDistortion`; the glass reflectance dropped to 0.28 because 0.75 mirrored the bright
  interior over the sunset.

### Engine limit measured again

`Disabling depth of field on this platform because depth textures aren't supported correctly`
(`bevy_post_process-0.20.1/src/dof/mod.rs:670`). DOF is out; SSAO, atmosphere and the GPU
environment filter remain out for the previously recorded reasons.

### Look surface (browser, O1, final head)

`skySource: "hdri"`, `backdrop: "hdri"`, `assetTextures: 9`, `fonts: 3`, `palms: 7`,
`palmModel: true`, `palmsDressed: 21`, `palmPosition: [-24, 2.8, 22]`, `neon: true`,
`fog/vignette/chromaticAberration/lensDistortion: true`, `environment: true`, `bloom: true`,
`exposure: 9.7`, `tonemapping: "aces_fitted"`, no console errors.

### Budget

| Item | Value |
|---|---|
| wasm gzip (level 9) | 12 646 158 B |
| glue gzip (level 9) | 15 407 B |
| **wire transfer (wasm + glue)** | **12 661 565 B** |
| CR-WALK-004 proposed ceiling | 12 582 912 B |
| over the proposed ceiling | 78 653 B |
| **new ceiling (measured + 64 KiB)** | **12 727 101 B** — **approved by the owner 2026-12-04** (CR-WALK-005) |
| committed look assets | 1 049 423 B in 21 files, outside the wasm row; loaded progressively |

The wasm delta is the `jpeg` decoder plus the look loader/code; the alternative (no runtime
decoder) forfeits the real-texture requirement. The owner approved the increase on 2026-12-04;
the decision and its arithmetic are CR-WALK-005. The assets are fetched after boot, so the 60 s
Slow-4G readiness row is not blocked.

### The frames

| Frame | What it shows |
|---|---|
| `walk-look3-boot.jpg` | the furnished O1: terrazzo, plaster, timber, the neon rail and the upright wordmark, the HUD's condensed/display faces |
| `walk-look3-glass.jpg` | the same floor through the curtain wall: the graded sunset skyline and the palm silhouettes |

### Gates

- The walk-game native tests (95 lib tests + 5 `tests/look_assets.rs`: manifest
  source/licence/hash, sky container, 512 px JPEGs, sfnt/glb) are green through the build guard.
- `npx playwright test` (crates/walk-game/e2e): **36 passed, 0 failed** against a current
  `sha-cb2b152` server stack (the suite now includes main's board spec).
- `python3 scripts/walk-game/look-assets.py verify` is now a `bevy.yml` step, so the committed
  bake is hashed offline in CI.
