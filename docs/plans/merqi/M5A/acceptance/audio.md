---
document: merqi/M5A/acceptance/audio
version: 1
status: draft
project: M5A
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5A acceptance — the audio path produces its asset (M5A.3)

Status: acceptance verify record authored from existing repository evidence. No live synthesis or
cost claim is made here; every live clause is marked live-pending.

## Scenario (M5A.3)

From `docs/plans/merqi/M0/briefs/M5A-content-creation.md`:

> **M5A.3 — the audio path produces its asset.** Given a content brief that needs narration, when
> the audio procedure runs, then the speech asset is produced through the registered audio action,
> and the asset is recorded as a conveyor artefact with its cost.

## Design grounded in the repository

- **`produce.speech` is a registered external action with a declared artefact and cost.**
  `crates/actions/src/integrations/audio.rs` declares `produce.speech` (`kind: External`, service
  key `tts`, `POST /api/tts/synthesize`, `effect: Spend`, `captures_usage: true`, idempotent,
  timeout 1,200,000 ms) and an `Artefact` mapping the response field `audio_base64` (base64,
  `audio/wav`, title `Narration`). Its auth is the tenant's sealed `licence.token`, never a
  platform token; the host licence gate refusal becomes a typed conveyor refusal. The same module
  declares `media.transcribe` (`asr`, `POST /v1/audio/transcriptions`, `text/plain` transcript
  artefact, `effect: Spend`, `captures_usage: true`).
- **The asset is stored as a conveyor document and metered.** The invocation engine stores the
  declared artefact as the tenant document and records the usage/ledger row;
  `crates/actions/tests/speech_transcribe.rs` carries the acceptance properties: a synthesis
  stores one WAV document and one ledger row, an unconfigured endpoint refuses before any call,
  transcription uploads the stored document as one multipart part and stores a second document,
  and an unknown document is refused before anything leaves the process. The licence-gated path
  presents the tenant's sealed credential and maps a gate refusal to a typed conveyor refusal.
- **A procedure reaches the audio action.** `seed/content-produce-procedures.json` carries the
  narrative procedure `merqi.process.narrative` (steps `produce.script` then `produce.speech`),
  and `crates/actions/tests/produce_procedures.rs` P6.4.2
  (`the_narrative_row_calls_produce_speech`) proves the database-resident row calls it;
  `seed/content-stages.json` carries the production stage rows whose action is `produce.speech`.
  `crates/actions/src/narration.rs` holds the narration direction shape
  (`voice`, `voice_acting`, `lexicon`) and `crates/actions/tests/speech_voices.rs` pins the
  `speech.voices` catalogue (nine Qwen3-TTS speakers, one default) registered in
  `crates/actions/src/produce/speech_voices.rs` and its pure catalogue in
  `crates/produce/src/speech.rs`. `crates/actions/src/media_mux.rs` consumes the speech document
  together with a narration in the mux path.
- **Boundary:** video/render is deferred to M5V under `D7`/`CR-M5T-004` and is not an audio
  acceptance claim.

## Sources

- `docs/plans/merqi/M0/briefs/M5A-content-creation.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/integrations/audio.rs`
- `crates/actions/src/produce/speech_voices.rs`
- `crates/produce/src/speech.rs`
- `crates/actions/src/narration.rs`
- `crates/actions/src/media_mux.rs`
- `crates/actions/tests/speech_transcribe.rs`
- `crates/actions/tests/speech_voices.rs`
- `crates/actions/tests/produce_procedures.rs`
- `seed/content-produce-procedures.json`
- `seed/content-stages.json`
- `crates/actions/tests/produce_phases.rs`

## Evidence status

The registered actions, seed rows, pure catalogue and tests exist in the repository. Their runtime
verdict belongs to the preflight/CI gate and is not claimed here; no live TTS call or usage
ledger row was produced for this record.

## Live clauses

| Clause | State |
|---|---|
| A live narration procedure on a deployed tenant calls the registered `produce.speech` action against the tenant's sealed endpoint and stores the WAV asset as a conveyor document | live-pending |
| The cost is recorded against the tenant's usage ledger and reconciles to the programme budget | live-pending |
| The speech asset and its cost are read back on the live campaign record | live-pending |
