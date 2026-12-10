# The UI API — frozen at F-UI4 (P4.3, issue #1283)

This is the interface `bevy/destinations` (F-UI5) and `bevy/platform` (F-UI6) build on. It is
frozen when the `bevy/ui` part merges into the game branch: the destinations part consumes it
unchanged, and any change is a change to this file first, on its own commit.

**Framework decision** (issue #1283 open question 2, default taken): `bevy_ui` plus the official
headless `bevy_ui_widgets` behaviours and a custom token-driven styling layer.
`bevy_feathers` is the editor's theme — a complete opinionated shell — and was rejected.
The text input's editing contract (typing, selection, Home/End, word movement, copy/cut/paste,
IME composition and the async wasm paste) is `bevy_ui_widgets::TextInput` +
`bevy_text::EditableText`; the app never re-implements it.

**Browser limits, measured 2026-12-03 (Chrome, macOS, Playwright).** Typing, selection and
multiline editing are proven in `ui.spec.ts`. The clipboard and IME paths are not exercisable
there: macOS Chrome's native menu consumes Cmd+A/C/V before the page, and the web backend does
not deliver logical modifier keys, so the widget's `ButtonInput<Key>`-based modifier detection
cannot fire; IME composition has no Playwright driver. Both remain the widget's platform API;
a DOM `copy`/`paste`/`composition` bridge in `web/` is the follow-up if in-field use demands it.

## The status surface (`ui/render/bridge.rs`)

`window.__walkGame.ui()` returns the frame's read-only UI facts, contract version
`UI_API_VERSION = 1`:

| field | meaning |
|---|---|
| `version` | the contract version above |
| `focus` / `focusVisible` | the focused node's `UiKey`, and whether the ring is visible |
| `modal` | the topmost open layer key: `palette`, `directory`, `lab`, `lab.confirm`, or null |
| `widgets` | the widget families with at least one spawned entity this frame |
| `values` | every text field's value, keyed by its `UiKey` |
| `toasts` | `{kind: info\|success\|refusal, text}` in order |
| `zoom` / `contrast` / `hudBackground` | `UiScale`, the token mode, and the painted HUD colour |
| `floor` | the world's active floor |
| `lab`, `palette`, `directory` | the shell surfaces' state (tab, query, results, rooms, …) |
| `nodes` | `key → [x, y, w, h]` in logical pixels for every `UiKey` node, for real-pointer tests |
| `scrolls` | `key → ScrollPosition.y` for every scroll area |

`ui_json()` is exported by `ui/render/bridge.rs`; `web/index.html` wires it onto
`window.__walkGame.ui`. Nothing reads the surface back into the app.

## Design tokens (`ui/tokens.rs`, native)

`Tokens` is the only source of a colour, size or spacing value: `standard()` and
`high_contrast()`, selected by `Contrast` (`UiConfig` resource). The standard set is ported from
`apps/walk/style.css`; the native tests assert every meaning-carrying ink is ≥ 7:1 on its surface
(≥ 4.5:1 for muted), and that the high-contrast set never lowers a ratio. `ui/render/style.rs`
converts tokens to Bevy components (`color`, `to_hex`, `shade`, `TextRole`), and every painter
reads `Theme` (the resolved `Tokens`), so a contrast change repaints without per-widget literals.

## Widget families (`ui/render/widgets/`)

All builders take `&mut Commands` and an `Entity` parent (no child-spawner lifetimes leak into the
API), give every interactive node a `UiKey`, and return the entities the caller needs.

| module | frozen surface |
|---|---|
| `panel` | `PanelSpec { eyebrow, title, subtitle, header }` (LOOK-3 adds the optional image header), `spawn_panel(..) -> Entity` |
| `button` | `ButtonSpec { key, label, kind }` (`ButtonKind::{Default, Primary, Ghost, Danger}`), `spawn_button(..) -> Entity`; emits `bevy_ui_widgets::Activate` |
| `tabs` | `TabItem { key, label }`, `spawn_tabs(..) -> (Entity, Vec<Entity>)`, `TabKey`, `selected_key(..)`; selection is the list's `SelectedTab` |
| `list` | `ListRowSpec { title, subtitle }`, `ListSpec { key, rows, active, max_height }`, `spawn_list(..) -> (Entity, Vec<Entity>)`, `RowKey`, `select_row(..)`, `key_rows(..)`; emits `ValueChange<Entity>` / `ReselectListRow` |
| `table` | `TableColumn { label, width }`, `TableRowSpec { cells }`, `TableSpec`, `spawn_table(..) -> (Entity, Vec<Entity>)`; rows are list items (same events) |
| `input` | `InputSpec { key, label, hint, initial, multiline }`, `spawn_input(..) -> (block, editable)`; the editable entity carries `EditableText` + `TextInput` |
| `form` | `FormSpec { key, fields: Vec<FieldSpec>, submit, notify, initial }` (P6 addition: `notify` — the widget toasts on validation; a screen that owns the submit sets false and reports the server's outcome itself. D1 addition, additive: `initial` seeds named fields — the board's sheet edits the row it holds), `Forms` registry, `FormRuntime { fields, slots, errors, submitted, pending, attempts, notify }`, `spawn_form(..)`; validation is `ui::form::validate`, errors render verbatim (`name: required`) |
| `scroll` | `ScrollSpec { key, lines, height }`, `spawn_scroll(..) -> Entity`; wheel + PageUp/PageDown |
| `modal` | `ModalSpec { key, title, width }`, `ModalStack { open, is_open, top, close }`, `open_modal(..) -> dialog Entity`, `close_modal(..)`; the barrier root traps focus and closes on Esc/backdrop |
| `toast` | `ToastKind::{Info, Success, Refusal}`, `Toasts::push(..)`, 4 s lifetime |
| `confirm` | `ConfirmSpec { key, title, body, confirm, require_approval, success }`, `open(..)`; `APPROVAL_REQUIRED` is the JS shell's refusal verbatim |

Shared: `UiKey(String)` on every focusable node (`ui/render/focus.rs`), `Theme`, `UiConfig`,
`KeyboardCapture { blocked, typing }` — the world's input systems read `blocked` (a modal is open
or a text field has focus); the shortcut keys read `typing` (a text field has focus), so a bracket
typed into a field is that field's character and not a zoom step (#1970 P4.3).

## The shell (`src/shell/`)

`ShellPlugin` owns the HUD (`hud::sync` rebuilds it on floor/token change; every entrance has a
button and a key), the palette (`palette::open`, ranked by the native `ui::palette::filter`), the
directory (`directory::open`), and the UI lab (`lab::open`). The palette's entries are
`PaletteEntry { key: "floor:<n>" | "room:<level>:<id>" | "command:<slug>", kind, title,
subtitle }`; `command_entries()` is the shell's own list.

Frozen keys: `Ctrl/Cmd+Shift+P` palette (`Ctrl/Cmd+K` alias), `F3` directory, `F2` UI lab,
`F4` contrast, `[`/`]` zoom,
`Esc` close, `Tab`/`Shift+Tab` focus, `Up/Down` move, `Enter/Space` activate. The native
`ui::keymap::SHORTCUTS` table is the single source the HUD hint and the tests read.

## What the destinations part may and may not do

May: spawn any widget family, add palette entries by extending `command_entries()` (or its own
`PaletteEntry` list), open modals with its own layer keys, push toasts, submit through `Forms`.

May not: change a `UiKey` the e2e specs read, change a builder's signature, bypass the `Forms`
validation or the `confirm` approval gate, or paint with a literal colour outside `Tokens`.
