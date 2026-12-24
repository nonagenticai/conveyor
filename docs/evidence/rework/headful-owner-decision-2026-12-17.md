# Headful recording owner decision — 2026-12-17

- **Decision id:** D1 (conveyor#2961, RUP-SHORTCUT.3)
- **Date:** 2026-12-17
- **Scenario:** `@verify=RUP-SHORTCUT.3` — "headful is delivered or the contract is narrowed with
  evidence"
- **Status:** recorded; implemented in this branch

## Decision

Narrow conveyor#2438 to a **typed refusal**. Do not implement a headed browser window.

`media.record_browser` refuses every headed recording request with the stable typed code
`headful_not_supported`:

- the action input `headful: true` returns a field-scoped 422 error on `headful` whose `code` is
  `headful_not_supported` (never the generic `invalid_value`);
- `recording_config.headless: false` returns the same code on `recording_config.headless`;
- the executor refuses `headful: true`, top-level `headless: false` and
  `recording_config.headless: false` with `CapabilityError::Refused { code: "headful_not_supported" }`.
  The earlier silent coercion of `headless: false` to `--headless=new` when no `DISPLAY` existed is
  removed: the frame launcher is always `--headless=new`, and a headed request is refused before
  any browser starts.

The choice uses one code consistently at both layers and for both spellings (`headful` and
`headless: false`), because both ask for the same unsupported capability and the image has no
display. Requests that omit the option or pass `headful: false` / `headless: true` remain the
supported headless path.

## What was narrowed

Issue #2438 and PR #2757 promised that the declared `headful` option applies. The delivered code
refused `headful: true` mid-list of `RECORD_BROWSER_INPUTS` and accepted `recording_config.headless:
false` only by echoing it back while always launching `--headless=new`. This decision retires the
promise of a window rather than shipping a display-dependent behaviour, and removes the misleading
echo-only acceptance.

## What is now asserted

- `apps/media/src/browser/record.rs::tests::headful_and_headless_false_are_refused_with_the_typed_code`
  — executor parse refuses each headed spelling with `headful_not_supported`; `headful: false` is
  accepted. Mutation control: accepting headful makes `Plan::parse` succeed and fails the test.
- `crates/actions/src/media.rs::tests::headful_and_headless_false_are_refused_with_the_typed_code`
  — action layer returns field-scoped errors (`headful`, `recording_config.headless`) carrying
  the code `headful_not_supported`, not `invalid_value`.
- `apps/media/tests/browser_record.rs::capture_options_apply` — sends `headful: true`,
  top-level `headless: false` and `recording_config.headless: false` and asserts the typed
  refusal; the remaining capture-options request asserts `headless: true` and the options it
  actually applies (scale, dark scheme, wait selector, slow-mo, timeout, preset, pixels). The
  misleading `headless: false` echo assertion is removed.
- Schema/input docs (`RecordBrowserIn::headful`, `RecordBrowserIn::recording_config`,
  `record.rs` module table, `RECORD_BROWSER_INPUTS` comment) state the refusal.
