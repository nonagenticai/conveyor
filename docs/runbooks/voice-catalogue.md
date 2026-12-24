# Speech voice catalogue and language-aware narration

This page lists the voices `speech.voices` serves, how `produce.speech` selects a voice for a
requested language, how to register a tenant's TTS endpoint, and how to narrate with a supplied
audio document instead of synthesising.

## The catalogue (`speech.voices`)

`speech.voices` is a registered internal read with no input (`{}`, closed). It returns:

- `voices[]` — every voice in id order, each with `id`, `name`, `language` (display group),
  `language_code` (BCP-47), `gender` (`F`/`M`) and `default`;
- `default` — the one default narrator voice (`aiden`);
- `languages` — the supported BCP-47 codes, sorted (`en-US`, `ja-JP`, `ko-KR`, `nl-NL`, `zh-CN`).

The catalogue mirrors the Qwen3-TTS CustomVoice checkpoint's nine speakers
(`mlx-community/Qwen3-TTS-12Hz-1.7B-CustomVoice-4bit`) plus the Dutch Piper voice
(`nl_NL-pim-medium`) in `conveyor_produce::speech`:

| Id | Name | Language group | Code | Gender | Default |
|---|---|---|---|---|---|
| `aiden` | Aiden | English | `en-US` | M | yes |
| `dylan` | Dylan | Beijing dialect | `zh-CN` | M | no |
| `eric` | Eric | Sichuan dialect | `zh-CN` | M | no |
| `ono_anna` | Ono Anna | Japanese | `ja-JP` | F | no |
| `ryan` | Ryan | English | `en-US` | M | no |
| `serena` | Serena | Mandarin Chinese | `zh-CN` | F | no |
| `sohee` | Sohee | Korean | `ko-KR` | F | no |
| `uncle_fu` | Uncle Fu | Mandarin Chinese | `zh-CN` | M | no |
| `vivian` | Vivian | Mandarin Chinese | `zh-CN` | F | no |
| `nl_NL-pim-medium` | Pim | Dutch | `nl-NL` | M | no |

The dialect speakers report `zh-CN` as their BCP-47 code while keeping their dialect as the
display language group. The legacy Kokoro id `af_heart` is mapped to `aiden` by the TTS host;
no other Kokoro id is accepted, and voices outside `VOICE_IDS` are not part of the served
catalogue. The Dutch voice is served by the same TTS host through its Piper route; its id is the
pinned Piper model name and it is selected by `language: "nl-NL"` (or the bare `nl`).

## Language-aware `produce.speech`

`produce.speech` accepts an optional `language` member (BCP-47, e.g. `en-US`, `ja-JP`, `nl-NL`).
`crates/actions/src/integrations/audio.rs` exposes `plan_speech` and `speech_request_body`:

- no `language`: the request keeps the caller's own voice fields unchanged (the host's default
  voice applies);
- a supported catalogue language: the canonical code is passed through and, when `voice` is
  absent, a voice for that language is selected — `en`/`en-US` selects `aiden`, `ja`/`ja-JP`
  selects `ono_anna`, `ko`/`ko-KR` selects `sohee`, `nl`/`nl-NL` selects `nl_NL-pim-medium`, and
  `zh`/`zh-CN` selects `dylan` (the first Chinese speaker in id order);
- an explicit `voice` whose own language does not match the requested language, or a language no
  configured voice/provider supports (for example `de-DE`): the call fails fast with the typed
  `422 voice_language_unsupported` before any synthesis HTTP call.

The licence gate is unchanged: a tenant must seal `licence.token` and the host must admit it.

## Registering a tenant TTS endpoint

A tenant may point speech at its own provider with `service_endpoint.set` (service `tts`,
`destination_url` an `https` base URL, optional `credential` sealed as `tts.token`, optional
closed `settings` `{model, voice, language}`). The engine resolves the tenant row first, then
the deployment's default TTS URL (`CONVEYOR_EXTERNAL_TTS_URL`).

A provider registration may declare the language it serves in `settings.language` (for example
`"nl-NL"`) alongside `settings.voice`. With that configured, `produce.speech` accepts a request
for that language and sends the configured voice and requested language to that endpoint; a
requested language that does not match the configured provider language (or a provider without a
configured language whose voice cannot speak it) is refused `422 voice_language_unsupported`
before synthesis. The Qwen3-TTS catalogue above is the default provider's contract.

## Supplied-audio narration

All three narration composers accept a supplied stored audio document to skip synthesis, but
they consume it differently.

### `produce.walkthrough`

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

### `produce.demo_film`

Each chapter's `narration` block takes exactly one of `text` and `audio_document` (both or
neither is refused). A supplied `audio_document` skips `produce.speech`, but the narration audio
— synthesised or supplied — is placed on the chapter's audio track in the
`media.render_timeline` segment; it is not handed to `media.mux_video` as an audio input. When
chapters carry `captions`, `media.mux_video` is invoked only to add the soft subtitle stream
(the rendered film and a caption sidecar, no audio input).

### `produce.vo_pack`

A `produce.vo_pack` scene accepts `text` and an optional `audio_document` together. Supplied
audio skips synthesis for that scene, while `text` is still used for the scene's word count and
timing manifest (blank text is allowed only when `audio_document` is supplied). The VO pack
stores the per-scene WAV documents and the timing manifest and does not mux video.
