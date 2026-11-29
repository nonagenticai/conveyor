# The walk's accessibility record (W7)

Measured 2026-11-28 for S4 (#817) against `apps/walk` at its head, using the documented local
harness (the published server image + Postgres 18 + Redis, `DEV_AUTH_TOKEN=dev:alice`). The browser
is Playwright's chromium; every number below is printed by the specs, not estimated.

## Protocol

```bash
cd apps/walk
PLAYWRIGHT_CHANNEL=chromium DEV_AUTH_TOKEN=dev:alice npx playwright test e2e/a11y
```

- `e2e/a11y/keyboard.spec.ts` — the skip link, a room sheet, Escape, focus return.
- `e2e/a11y/layout.spec.ts` — the canvas as an image and out of the tab order; the palette as a
  keyboard path; 390 px and 200 % zoom with no horizontal scroll; the 44 px control target; the
  contrast ratio of ink on paper.

## Results

| Budget (`GEMBA-WALK-SPEC.md` §8) | Measured | Verdict |
|---|---|---|
| Every destination reachable by keyboard alone; the skip link precedes the HUD | `#screen` receives focus from the skip link; the palette opens from its button by Enter; Escape returns focus to the opener | met |
| The canvas is `role="img"`, named, and not focus-trapped | `role="img"`, `aria-label="Walk world"`, `tabIndex = -1` | met |
| Sheets manage focus (capture, escape, return) | focus is contained on open, Escape closes, focus returns to the opener | met |
| 390 px width: no horizontal page scroll | **511 px of content in a 390 px viewport**, and the page scrolled — the destination table widened every block above it. With `min-width: 0` on the destination and `max-width: 100%` on the table: **scrollWidth 390, no page scroll** | met **after a fix** |
| 200 % zoom: no horizontal page scroll | re-measured by halving the CSS viewport (195 px), which is what browser zoom actually does — the earlier row's `zoom: 2` on the root was not the same thing. At 195 px, **10 px of residual overflow remains** (the table's inner content) | **not met — open** |
| 16 px gutters | `.screen` computed **`padding: 14px`** at 390 px; now **16 px** | met **after a fix** |
| Controls at least 44 px | every visible control measured 44 px | met **after a fix** (below) |
| WCAG 2.2 AA contrast | heading **12.9:1**, body **6.1:1**, primary control **12.9:1** | met (AA needs 4.5:1 body, 3:1 large text) |

Raw annotations from the run:

```
a11y.contrast={"heading":12.889,"body":6.146,"button":12.889}
a11y.controls= every control 44 px (the full list is in the run's JSON report)
```

## The fix this record required

The first measurement found every control under the budget: `.button` **37 px**, `.map-room`
**34 px`, `.palette-row` **36 px** — no minimum height in `apps/walk/style.css`. The SPEC's 44 px is
not optional, so S4 adds `min-height: 44px` to those three control classes and nothing else. This is
a design-system change with a global effect, declared here and in the issue so it is reviewable: it
changes no layout logic, only the minimum size of a control. The same spec asserts it from now on,
so a regression fails CI rather than a later audit.

## The one promise not met

The Palette button's `title` reads "Search routes and actions (Ctrl/Cmd + K)", and **no handler for
that shortcut exists anywhere in the client** (`grep -rn 'KeyK\|metaKey\|ctrlKey' apps/walk/src`
returns nothing). The palette is still a keyboard path — Tab and Enter reach it, proved above — but
the advertised shortcut is a false promise. The shell is a parent-owned seam, so this is defect unit
**#914**, not an S4 edit; its spec case lands with that unit.

## Re-running

```bash
cd apps/walk && PLAYWRIGHT_CHANNEL=chromium DEV_AUTH_TOKEN=dev:alice npx playwright test e2e/a11y
```

The `walk` workflow runs the same specs on every PR and on every push to `main`.

### The horizontal-scroll row was wrong, and how it was found

An independent audit of PR #946 asked for the SPEC §8 gutter to be shown as a measurement rather
than assumed. Measuring it exposed two defects this record had marked **met**:

- The page scrolled horizontally at 390 px: `document.scrollWidth` was **511** in a **390** px
  viewport. A destination table has a content-driven min-width, and without `min-width: 0` on its
  flex/grid ancestors every block above it grew with it. Fixed in `style.css`; verified on the live
  client by injecting the rules and re-measuring (511 → 390, `pageScrolls` false).
- The gutter was **14 px**, not the 16 px SPEC §8 requires. Fixed in the mobile media query.

The 200 % row is now **not met**: at 195 CSS px the document still has 10 px of overflow. That is
recorded as an open gap with its measurement, not as a pass — the previous row claimed 0 px using a
`zoom: 2` root, which scales layout instead of emulating browser zoom.
