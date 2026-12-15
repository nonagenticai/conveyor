# Speech voice catalogue and language-aware narration

This page lists the voices `speech.voices` serves, how `produce.speech` selects a voice for a
requested language, how to register a tenant's TTS endpoint, and how to narrate with a supplied
audio document instead of synthesising.

## The catalogue (`speech.voices`)

`speech.voices` is a registered internal read with no input (`{}`, closed). It returns:

- `voices[]` — every voice in id order, each with `id`, `name`, `language` (display group),
  `language_code` (BCP-47), `gender` (`F`/`M`) and `default`;
- `default` — the one default narrator voice (`af_heart`);
- `languages` — the supported BCP-47 codes, sorted.

The catalogue is the Kokoro 82M set (54 voices) mirrored in `conveyor_produce::speech`:

| Language | Code | Voice id prefixes |
|---|---|---|
| American English | `en-US` | `af_`, `am_` |
| British English | `en-GB` | `bf_`, `bm_` |
| Spanish | `es-ES` | `ef_`, `em_` |
| French | `fr-FR` | `ff_` |
| Hindi | `hi-IN` | `hf_`, `hm_` |
| Italian | `it-IT` | `if_`, `im_` |
| Japanese | `ja-JP` | `jf_`, `jm_` |
| Portuguese | `pt-BR` | `pf_`, `pm_` |
| Mandarin Chinese | `zh-CN` | `zf_`, `zm_` |

Voices outside `VOICE_IDS` are not accepted by the host; `speech.voices` is the served list.

## Language-aware `produce.speech`

`produce.speech` accepts an optional `language` member (BCP-47, e.g. `en-US`, `en-GB`, `nl-NL`).
`crates/actions/src/integrations/audio.rs` exposes `plan_speech` and `speech_request_body`:

- no `language`: the request is unchanged (the host's default voice applies);
- a supported language: the canonical code is passed through and, when `voice` is absent, a voice
  for that language is selected (for example `en-GB` selects a `bf_*` British voice; bare `en`
  selects the default `af_heart` / `en-US`);
- an explicit `voice` that does not speak the requested language, or a language no configured
  voice/provider supports (for example `nl-NL` or `nl` on the English Kokoro catalogue): the call
  fails fast with the typed `422 voice_language_unsupported` before any synthesis HTTP call.

The licence gate is unchanged: a tenant must seal `licence.token` and the host must admit it.

## Registering a tenant TTS endpoint

A tenant may point speech at its own provider with `service_endpoint.set` (service `tts`,
`destination_url` an `https` base URL, optional `credential` sealed as `tts.token`, optional
closed `settings` `{model, voice}`). The engine resolves the tenant row first, then the
deployment's default TTS URL. A multilingual provider endpoint registered under `tts` receives
the request's `language` member; the Kokoro catalogue above is the default provider's contract.
A Dutch provider can be registered the same way once it serves `/api/tts/synthesize`.

## Supplied-audio narration

`produce.walkthrough` accepts either synthesised narration or a supplied WAV:

```json
{
  "html": "<html>…</html>",
  "narration": {"audio_document": "<stored audio/wav document id>"}
}
```

`narration.text` and `narration.audio_document` are mutually exclusive; passing both or neither
is refused with `422`. With `audio_document`, the composer skips `produce.speech` entirely — no
synthesis call is made — and hands the stored document to `media.mux_video` as the narration
input. The mux leg encodes the narration as AAC, 48 kHz, stereo and stream-copies the video.
