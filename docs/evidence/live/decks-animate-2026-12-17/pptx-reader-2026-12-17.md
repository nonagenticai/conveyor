# PowerPoint compatibility receipt — LibreOffice Impress GUI playback (2026-12-17)

Unit: conveyor#2961 RUP-SHORTCUT.9 (owner decision D4) · scenario `DECKS.READER.1` for #1976.

- **Fixture:** `docs/evidence/live/decks-animate-2026-12-17/sample.pptx` — sha256
  `0d51a14cd66fa167a320718d5cdb528371123fa9ceb8bd8861fccbbb8c517df8`, 26,604 bytes, 5 slides,
  produced by `crates/deck/examples/dump_animated_pptx.rs` (cargo-guard build, 2026-12-17).
- **Reader:** LibreOffice Impress **26.8.3.1** (build `861effc5289d539f15c4c18d1ba8579ffd78728b`),
  `/Applications/LibreOffice.app`, real GUI process (`SdXImpressDocument`), not headless.
- **How driven:** the GUI Impress process was started with
  `SAL_DISABLEGL=1 /Applications/LibreOffice.app/Contents/MacOS/soffice -env:UserInstallation=file:///tmp/ir2961-lo-uno5 --norestore --nologo --accept='socket,host=127.0.0.1,port=2002;urp;StarOffice.ComponentContext' docs/evidence/live/decks-animate-2026-12-17/sample.pptx`,
  then a Java UNO client connected to the socket, read the loaded `DrawPages`/animation trees,
  set page 1, called `XPresentation2.start()`, attached `XSlideShowListener`, and stepped
  `XSlideShowController.gotoNextEffect()` through the deck. Raw observation transcript:
  `/tmp/ir2961-java/playprobe4.out` (model dump: `/tmp/ir2961-java/modelprobe.out`).
- **Environment note:** the default OpenGL transitioner crashed 26.8.3.1 on this host
  (`OGLTransitionerImpl::initWindowFromSlideShowView` → `libepoxy` SIGABRT; crash report
  `~/Library/Logs/DiagnosticReports/soffice-2026-12-17-092012.ips`). With `SAL_DISABLEGL=1`
  the same deck played in the real GUI slideshow. The stale `.~lock.sample.pptx#` from the
  crashed attempt was removed before the successful run and after closing the reader.

## What Impress loaded

| Slide | Written transition | Loaded effect (Impress) | Type/subtype | Duration | Direction |
|---|---|---|---|---|---|
| 1 | fade 500 ms | DISSOLVE (31) | 37 / 101 | 0.5 s | true |
| 2 | wipe left 750 ms | FADE_FROM_RIGHT (3) | 1 / 1 | 0.75 s | false |
| 3 | push left 750 ms | ROLL_FROM_LEFT (11) | 35 / 97 | 0.75 s | true |
| 4 | dissolve 750 ms | DISSOLVE (31) | 40 / 0 | 0.75 s | true |
| 5 | uncover right 750 ms | **NONE (0)** | 0 / 0 | 0.75 s | true |

Entrance animation trees loaded by Impress (slides 2 and 3):

- Slide 2: on-click group with Title `Visibility` + `TransitionFilter` 0.5 s (fade); at begin 0.6 s
  Body `Visibility` + `TransitionFilter` 0.6 s + `Animate` attr `Y` values `[y+0.08, y]` (rise).
- Slide 3: on-click group with Title `AnimateSet Visibility` (appear) and Body `Visibility` +
  `TransitionFilter` 0.5 s (wipe), both at begin 0.0.

## Observed playback

The fullscreen slideshow ran (`isRunning=true`, `isFullScreen=true`, `slideCount=5`) and visited
slide indexes 0 → 1 → 2 → 3 → 4 → end.

Listener events (`XSlideShowListener`/`XAnimationListener`), milliseconds from presentation start:

- `slideTransitionStarted` at 5132, 8093, 9117 and 10128 ms (three distinct non-NONE transition
  effects for slides 2, 3, 4; slide 5's loaded effect was NONE, so its transition event carries no
  effect).
- Slide 2 entrances: `beginEvent` Title 2 `AnimateSet Visibility` 6728 ms and `TransitionFilter`
  0.5 s 6734 ms; `endEvent` 6787/7242 ms. Body 3 group begins at 0.6 s: `AnimateSet` 7316 ms,
  `TransitionFilter` 0.6 s 7320 ms, `Animate Y [y+0.08, y]` 7326 ms; all end 7584–7619 ms,
  followed by `slideAnimationsEnded` 7619 ms.
- Slide 3 entrances: Title 2 and Body 3 `AnimateSet Visibility` begin 8958/8960 ms, Body 3
  `TransitionFilter` 0.5 s begins 8963 ms; all end 8965–8997 ms with `slideAnimationsEnded`
  8997 ms.
- `slideEnded reverse=false` at 5128, 8087, 9113, 10125, 11733 ms; presentation ended
  (`running=false`) after the final `gotoNextEffect`.

**Honest limits:** `screencapture -x` failed with `could not create image from display` and
`osascript` System Events was denied assistive access (`-25211`), so no pixel screenshots were
captured; playback was observed through the real GUI Impress slideshow controller and its
listener events. Impress loaded the last slide's `uncover` transition as `NONE`, so that one
transition did not play in this reader. The full structured record, including every listener
event and the loaded animation node tree, is in `pptx-reader-2026-12-17.json`.
