---
document: merqi/M5V/video-editor-design
version: 2
status: draft
project: M5V
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5V — video-editing studio: architecture design

Status: design. This document is the build contract for the M5V delivery: a full multi-track
non-linear editor inside the conveyor web app, with AI proposals a human decides, preview and
proxy, partial re-render on the existing media executor, collaboration and tenant-isolated media
services. It contains no private hostname, repository slug or credential. Every action name,
scope and executor kind below is declared in `docs/design/data/actions.json` and implemented in
the action modules; counts that can move as slices land are owned by the registry tests, not by
this prose.

## 1. Authority and decisions

### 1.1 Decisions this design executes

| ID | Decision | Consequence for M5V |
|---|---|---|
| **D11** | M5V exists. The video-editing studio is in the content programme's first delivery, and this document is its architecture design. | The studio is a first-class product surface, not a blueprint phase or a side tool. |
| **D2 (amended for M5V)** | D2's "no Studio surface" rule stands for generic content production: no orchestrator service, no second scheduler, no second project store. It is **amended only for M5V**: one video-editing studio is a sanctioned surface, because editing is the delivery's product, not an orchestration UI. | The studio reads and writes the existing card, document, revision, job, message and service-endpoint records. It adds no service, scheduler or database. The amendment is recorded here and in the project brief; it is not a silent widening. |
| **`M5V-VIDEO`** (2026-12-30) | The owner ruled that M5V makes videos. SPEC_V2 D84 is superseded for M5V only. | Edit, mix, caption, render and export are in scope and run on the ffmpeg executor. A generated clip is refused as `unconfigured` when the tenant has no `video_gen` registration or no sealed credential for it, and no stand-in clip is stored. No provider is designated yet for the tenant's `video_gen` service (D10, D11). |
| **One record per fact** | A fact is stored once, in the record that owns it. | Project identity is a card. The timeline, media and render outputs are documents. Edits are document revisions. Comments are messages. Runs are jobs. There is no parallel timeline table, media catalogue or render database. |
| **No second scheduler/project store/render service** | Work runs on the existing job ledger and media executor. | `studio.render_start` enqueues executor jobs through the existing job store; `apps/media` is the only renderer. No external NLE service, no per-project render queue, no cron. |
| **The abandoned w2v estate is reference only** | It is never edited, run or imported. | Its capability list informs the requirements and the acceptance gap; its code and data are not a dependency. |

### 1.2 One record per fact

| Fact | Record | Owner surface | Not duplicated in |
|---|---|---|---|
| Video project identity, name, brief, status, ownership | `card` row of tenant card type `video_project` | `crates/store/src/card.rs` | a `video_project` table |
| Project settings (frame rate, resolution, loudness target, segment policy) | `card.meta.studio` JSON | card store | a settings service |
| The edit: tracks, clips, keyframes, cues | `document` row, `category = 'timeline'`, body JSON `studio.timeline/1` | document store | a timeline table or an EDL file store |
| Every edit's history and named versions | `revision` rows (full post-images) plus `document.meta.studio` | document revision writer | an event-sourcing store |
| Media assets, proxies, waveforms, render plans, segments, render outputs, proposals, manifests | `document` rows with `meta.studio.role` | document store | a media catalogue table |
| Comments, mentions and review notes | `message` rows in the project card's existing thread | collaboration/message store | a studio comments table |
| Renders, previews, proxies, transcription | `job` rows and their outputs | job ledger and `apps/media` | a second render queue |
| Presence | derived from recent action-invocation rows; no row of its own | action invocation log | a presence table or realtime service |
| Permissions | tenant role plus action scopes | RBAC and action registry | per-studio ACL table |

No new table is proposed for v1. The only candidate, presence, is derived (see §9.3); if the
invocation log cannot answer it, the smallest additive fallback is one table
`studio_presence(tenant_id, document_id, user_id, cursor_ticks, selection_hash, seen_at)` with a
60-second sweep — a fallback requiring an explicit owner decision, not a silent migration.

### 1.3 Reference estate, not dependency

The abandoned w2v estate is cited as evidence of the gap, never as code to port.

| It had | Its limit | M5V answer |
|---|---|---|
| Video preview, drag-reorder clip timeline, clip inspector (trim, anchor, caption, fit, speed, transition, grade, overlays, audio), music bed, per-clip regenerate | No export; only whole re-render; gated per blueprint | Multi-track timeline with tracks, clips, keyframes and cues; export and partial re-render; studio available per card, not per blueprint |
| Shot assembly by line id, clip in/out/speed/fit, per-clip transitions, captions none/burned-in/soft with word timing, -14 LUFS mastering, ducking/fades, title cards, Ken Burns | No first-class timeline, EDL or tracks; no undo/redo; no preview/proxy; no segment cache; no partial render | First-class `studio.timeline/1` document, revision-exact undo/redo, proxy preview, content-addressed segment cache, partial re-render |

## 2. Users and jobs to be done

| User | Job to be done | Rights and surface |
|---|---|---|
| **Content editor** | Take a brief and existing media to a finished cut: assemble, trim, split, ripple, grade, mix, caption, preview, render, export. | `studio:write` in the tenant; full editor UI; may accept AI proposals. |
| **Reviewer** | Watch a preview or final render, leave timecoded comments, approve or reject a cut without editing it. | `studio:read` plus message write; viewer UI; cannot apply timeline patches or start a paid render unless the tenant role allows it. |
| **AI actor** | Read the timeline and media, propose a typed patch with rationale, and answer questions about a cut. | `studio:read` + `studio:propose` only. It has **no** `studio:timeline_apply` and no timeline write scope; a human decides every proposal. |
| **Tenant admin** | Register media services and sealed credentials, set quotas and roles, recover a stuck render, inspect usage. | Tenant administration plus `studio:write`; service and quota surfaces; render finalize/recovery. |

The delivery item's story: *As a content editor, I want a full multi-track video editor in the
conveyor web app where AI proposes and I decide, so that a tenant can take a brief to a finished,
captioned, mixed video without leaving the product or hand-editing ffmpeg commands.*

## 3. Concepts and data model

### 3.1 The project is a card

The live card schema already carries every project field the studio needs:

| Card field | Studio meaning |
|---|---|
| `id` | The project id every document, proposal, message and render references. |
| `list_id`, `board_id` | The project's board position and visibility; moving the card moves the project in the tenant's work view. |
| `card_type_id` → `card_type.code = 'video_project'` | The tenant-scoped project type. `card_type` is deliberately its own row (not a catalogue entry), with `code`, `label`, `definition` and `is_active`; a tenant seeds or an admin creates `video_project` exactly as `meeting` and `incident` are seeded. The `definition` JSON declares the default track preset and the default project settings. |
| `name` | Project title. |
| `description` | The brief. |
| `position` | Ordering inside the project list. |
| `parent_card_id` | Optional programme/epic parent, using the existing subtask rule (same board). |
| `assignee_id` | The owning editor when one is named. |
| `archived_at` | Archive hides the project without deleting its documents. |
| `version` | Optimistic concurrency for project metadata, with the card store's normal ETag. |
| `meta.studio` | Project settings: `{"schema":"studio.project/1","fps":[30000,1001],"width":1920,"height":1080,"sample_rate":48000,"loudness_lufs":-14.0,"true_peak_db":-1.0,"default_transition":"fade","segment_max_ticks":2700000}`. |

The card's claim/lease columns are **not** used by the studio: editorial work is not a job claim,
and a lease would make two editors unable to collaborate. The card is chosen because it already
supplies board membership, search, tenancy, comments (thread subject kind `card`) and versioning;
a `video_project` table would be a second project store, which D2 forbids.

### 3.2 The timeline is a document

One active `document` row per project carries the edit:

| Field | Value |
|---|---|
| `kind` | `document` (the taxonomy is `document | report | export | attachment`; a timeline is an editable document) |
| `category` | `timeline` |
| `card_id` | The `video_project` card |
| `title` | `<project title> — timeline` |
| `body` | Canonical JSON text of `studio.timeline/1` (§4). The column is text; JSON is carried as canonical UTF-8 with sorted keys and no insignificant whitespace, so `content_hash` is stable and patch diffs are exact. |
| `content_hash` | SHA-256 of the canonical body bytes. |
| `version` | The optimistic-concurrency `_version`; also the revision sequence (§4.7). |
| `meta.studio` | `{"schema":"studio.timeline/1","named_versions":[…],"last_operation":{…},"last_render":{"plan_document_id":…,"output_document_id":…}}` |

Exactly one active timeline exists per card; a second create is refused `409 timeline_exists`.
A timeline is never published: `publishable = false` permanently.

### 3.3 Media and outputs are documents

| Role (`meta.studio.role`) | Document `kind` | Bytes | Purpose |
|---|---|---|---|
| `media` | `document` | yes (`object_key`, `content_hash`, `meta.content_type`, `meta.size_bytes`) | An imported or generated asset in the media bin. `meta.studio` adds `width`, `height`, `duration_ticks`, `sample_rate`, `channels`, `source` (`upload | url_ingest | tts | image_gen | video_gen`). |
| `proxy` | `attachment` | yes (`video/mp4`) | A low-resolution proxy of one media asset; `parent_document_id` = the media document. |
| `waveform` | `attachment` | yes (`application/json`) | Peak data for audio scrubbing; parent = the media document. |
| `render-plan` | `document` | no body bytes required; body JSON `studio.render-plan/1` | The immutable plan of one render: segment keys, cached segment ids, settings, executor identity. |
| `segment` | `attachment` | yes (`video/mp4`) | One rendered segment; parent = its render-plan document; `meta.studio.segment_key`. |
| `render` | `export` | yes (`video/mp4`) | The final deliverable; `meta.studio` names the plan, loudness measurement, duration and caption mode. |
| `captions` | `export` | yes (`text/vtt` or `application/x-subrip`) | Exported caption sidecar. |
| `render-report` | `document` | body JSON `studio.render-report/1` | Hashes, durations, loudness, caption and segment provenance of a render. |
| `manifest` | `export` | body JSON `conveyor.delivery/1` | The delivery manifest over the render output and segment documents, written by the `produce.deliver` action / the `conveyor-produce::deliver` builder — never a second manifest format. Render-specific provenance lives in the `render-report` document and the output's meta. |
| `proposal` | `document` | body JSON `studio.proposal/1` | An AI patch, rationale and base version; status `active`, then `rejected` by decision (see §8). |

All rows carry `card_id`; all are tenant-isolated by the document store's existing tenant
predicate and RLS. The media bin is `documents.list` filtered by `card_id` and `role`, not a new
catalogue. Render plans and segments are documents so the executor can download them by id and the
API can re-check tenant and hash before rendering.

### 3.4 Revisions are the history

The document revision writer appends a full post-image per version:
`revision(entity_type, entity_id, seq, label, content, content_hash, author_id, status)`, with
`seq = document.version`. The timeline body and its `meta.studio` (minus volatile timestamps) are
inside the snapshot, so an operation record, the named-version table and the last-render pointer
are all revisioned with the edit. Undo, redo and named-version restore copy an old post-image into
a new version; history is forward-only, never rewritten.

### 3.5 Comments, proposals and presence

- **Comments** reuse the collaboration store: the project card already supports a message thread
  (`subject_kind = 'card'`), and a studio comment is a message in that thread with
  `meta.studio = {"timecode_ticks": n, "clip_id": "...", "document_id": "...", "track_id": "..."}`.
  No new subject kind and no new thread table.
- **Proposals** are documents (`role = proposal`), not messages, because they carry a typed patch
  that must be versioned, previewed and audited. The decision is recorded on the proposal document
  and in the timeline revision that acceptance writes.
- **Presence** is derived from the action-invocation log (§9.3), not stored in the timeline.

## 4. Timeline model

### 4.1 Timebase and invariants

- One integer timebase per timeline: `ticks_per_second = 90000`. It is exact for 24, 25, 30, 50
  and 60 fps and for 30000/1001 (3003 ticks per frame), so no float drift enters a cut.
- `frame_rate` is a rational `[num, den]`; `sample_rate` is an integer (default 48000).
- `duration_ticks` is derived as the maximum clip/caption end, rounded up to a frame; callers may
  not set a shorter duration.
- Track order is explicit (`index` ascending, lower index renders below for overlay tracks).
- Every id is a stable string minted by the client (`clip_<uuid>`, `trk_<uuid>`, `cue_<uuid>`);
  a patch never renames an id, so keyframes and comments keep pointing at the same object.

### 4.2 Track kinds

| Kind | Composition | Overlap | Audio |
|---|---|---|---|
| `video` | Base picture; one clip visible at a time | Refused | Clip audio is mixed when unmuted |
| `overlay` | Composited above video, by `index` then clip start | Allowed (e.g. title over B-roll) | Optional |
| `audio` | Narration/VO | Refused; use separate audio tracks for layering | Mixed, fades and ducking source |
| `music` | Music beds | Refused | Mixed; may declare `duck_under` |
| `caption` | Cue list; burn-in and sidecar export | Cues may not overlap | None |

A track carries `locked`, `muted`, `hidden`, `name`, `index`, `kind`, and `clips` (or `captions`
for caption tracks). Locked tracks refuse patches that touch their clips.

### 4.3 Clip fields

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable clip id. |
| `media_document_id`, `media_hash` | uuid, sha256 | The source document and the exact bytes the EDL was built from. A hash mismatch fails the render rather than rendering different media. |
| `source_in_ticks`, `source_out_ticks` | integer | Trim inside the source. |
| `start_ticks` | integer | Timeline placement. |
| `speed` | `{num, den}` | Rational speed; timeline duration = `(source_out - source_in) * den / num`. |
| `fit` | `contain | cover | stretch | none` | Maps source aspect into the project frame. |
| `transform` | `{x, y, scale, rotation_deg}` | Normalised offsets and scale; keyframeable. |
| `opacity` | 0.0–1.0 | Keyframeable. |
| `volume` | 0.0–2.0 | Linear gain; keyframeable. |
| `fade` | `{in_ticks, out_ticks}` | Visual fade for picture, gain ramp for audio. |
| `transition_in` / `transition_out` | `{kind, duration_ticks, alignment}` | `cut | fade | wipe | slide | dip_to_black`; alignment `start | center | end`. |
| `duck_under` | optional track id | Music/audio track lowers while the named track has signal. |
| `duck_db`, `duck_attack_ticks`, `duck_release_ticks` | numbers | Ducking contract; defaults −12 dB, 200 ms, 400 ms. |
| `effects` | array | `grade` (`lut`, `exposure`, `contrast`, `saturation`, `temperature`), `ken_burns` (`from`, `to`), `title` (text, font, colour) — each a closed object. |
| `keyframes` | array | `{property, at_ticks, value, easing}` with `property` a dotted path inside the clip (`transform.scale`, `opacity`, `volume`, `effects.grade.exposure`). |

### 4.4 Caption cues

`{"id","start_ticks","end_ticks","text","words":[{"text","start_ticks","end_ticks"}],"style":
{"font","size_pt","color","background","position","max_chars_per_line"}}`. Cues are sorted by
start, non-overlapping, and at most one active per tick. Word timing is optional; when present it
must lie inside the cue and drives only an explicitly selected `word` burn-in (§4.9); the default
`cue` mode burns the whole phrase and `karaoke` is refused by name.

### 4.5 Concrete timeline document

```json
{
  "schema": "studio.timeline/1",
  "timebase": { "ticks_per_second": 90000, "frame_rate": [30000, 1001], "sample_rate": 48000 },
  "duration_ticks": 5400000,
  "tracks": [
    {
      "id": "trk_video_1", "kind": "video", "index": 0, "name": "A-roll",
      "locked": false, "muted": false, "hidden": false,
      "clips": [
        {
          "id": "clip_01",
          "media_document_id": "0f0f0f0f-0000-4000-8000-000000000001",
          "media_hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
          "source_in_ticks": 0, "source_out_ticks": 1501500, "start_ticks": 0,
          "speed": { "num": 1, "den": 1 },
          "fit": "cover",
          "transform": { "x": 0.0, "y": 0.0, "scale": 1.0, "rotation_deg": 0.0 },
          "opacity": 1.0, "volume": 1.0,
          "fade": { "in_ticks": 15015, "out_ticks": 15015 },
          "transition_in": { "kind": "cut", "duration_ticks": 0, "alignment": "center" },
          "transition_out": { "kind": "fade", "duration_ticks": 30030, "alignment": "center" },
          "effects": [{ "kind": "grade", "lut": "neutral", "exposure": 0.0, "contrast": 1.0, "saturation": 1.0, "temperature": 0.0 }],
          "keyframes": [
            { "property": "transform.scale", "at_ticks": 0, "value": 1.0, "easing": "linear" },
            { "property": "transform.scale", "at_ticks": 450450, "value": 1.08, "easing": "ease_in_out" }
          ]
        }
      ]
    },
    {
      "id": "trk_overlay_1", "kind": "overlay", "index": 1, "name": "Titles",
      "locked": false, "muted": false, "hidden": false,
      "clips": [
        {
          "id": "clip_02",
          "media_document_id": "0f0f0f0f-0000-4000-8000-000000000002",
          "media_hash": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
          "source_in_ticks": 0, "source_out_ticks": 450450, "start_ticks": 900900,
          "speed": { "num": 1, "den": 1 },
          "fit": "none",
          "transform": { "x": 0.0, "y": 0.72, "scale": 0.65, "rotation_deg": 0.0 },
          "opacity": 0.9, "volume": 0.0,
          "fade": { "in_ticks": 15015, "out_ticks": 15015 },
          "keyframes": [], "effects": []
        }
      ]
    },
    {
      "id": "trk_audio_1", "kind": "audio", "index": 2, "name": "Narration",
      "locked": false, "muted": false, "hidden": false,
      "clips": [
        {
          "id": "clip_03",
          "media_document_id": "0f0f0f0f-0000-4000-8000-000000000003",
          "media_hash": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
          "source_in_ticks": 0, "source_out_ticks": 5400000, "start_ticks": 0,
          "speed": { "num": 1, "den": 1 }, "fit": "none",
          "volume": 1.0, "fade": { "in_ticks": 24024, "out_ticks": 48048 },
          "keyframes": [], "effects": []
        }
      ]
    },
    {
      "id": "trk_music_1", "kind": "music", "index": 3, "name": "Bed",
      "locked": false, "muted": false, "hidden": false,
      "clips": [
        {
          "id": "clip_04",
          "media_document_id": "0f0f0f0f-0000-4000-8000-000000000004",
          "media_hash": "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
          "source_in_ticks": 0, "source_out_ticks": 5400000, "start_ticks": 0,
          "speed": { "num": 1, "den": 1 }, "fit": "none",
          "volume": 0.55, "fade": { "in_ticks": 90090, "out_ticks": 180180 },
          "duck_under": "trk_audio_1", "duck_db": -12.0,
          "duck_attack_ticks": 18000, "duck_release_ticks": 36000,
          "keyframes": [], "effects": []
        }
      ]
    },
    {
      "id": "trk_caption_1", "kind": "caption", "index": 4, "name": "Captions",
      "locked": false, "muted": false, "hidden": false, "clips": [],
      "captions": [
        {
          "id": "cue_01", "start_ticks": 90090, "end_ticks": 270270,
          "text": "A finished cut needs one record, not five.",
          "words": [
            { "text": "A", "start_ticks": 90090, "end_ticks": 105105 },
            { "text": "finished", "start_ticks": 105105, "end_ticks": 150150 },
            { "text": "cut", "start_ticks": 150150, "end_ticks": 195195 },
            { "text": "needs", "start_ticks": 195195, "end_ticks": 225225 },
            { "text": "one", "start_ticks": 225225, "end_ticks": 240240 },
            { "text": "record,", "start_ticks": 240240, "end_ticks": 270270 }
          ],
          "style": { "font": "Inter", "size_pt": 48, "color": "#FFFFFF", "background": "#00000099", "position": "bottom", "max_chars_per_line": 42 }
        }
      ]
    }
  ]
}
```

### 4.6 Operation patches

`studio.timeline_apply` accepts a **closed subset of RFC 6902**: `add`, `remove`, `replace`,
`move`, `copy`, `test`. Paths are rooted at the timeline body (`/tracks/1/clips/0/volume`,
`/tracks/0/clips/0/keyframes`). Limits: at most 64 operations and 256 KiB of canonical patch per
apply; each apply is exactly one revision. `test` exists for guard rails (media hash, track id);
a failed test aborts the whole apply with no revision.

The server validates the resulting body against `studio.timeline/1` before writing:
ids unique and stable; no negative starts; video/audio/music clips non-overlapping; transition
duration ≤ half the shorter adjacent clip; fades ≤ clip duration; keyframe paths exist and lie
inside the clip; caption cues sorted and non-overlapping; every `media_document_id` is an active
document in the caller's tenant whose `content_hash` equals `media_hash`. A patch against a locked
track is refused `409 track_locked`.

Input shape:

```json
{
  "document_id": "…",
  "expected_version": 12,
  "patch": [{ "op": "replace", "path": "/tracks/0/clips/0/volume", "value": 0.8 }],
  "label": "lower the A-roll",
  "name_version": null,
  "dry_run": false
}
```

### 4.7 Concurrency, undo/redo, named versions, conflict diff

- **Optimistic concurrency** is the document `version` (`If-Match`). A save at a stale version is
  refused `409 version_mismatch` and returns a `studio.conflict/1` body: base version, head
  version, the submitted ops, and per path the base/head/incoming values.
- **Undo** is `studio.timeline_revert` to revision `head_seq − 1`; it writes a new version whose
  body equals that revision exactly and whose `meta.last_operation.kind = "undo"` names the redo
  target. **Redo** reverts to the seq named by the head's `redo_seq`. History is never deleted.
- **Named versions** are entries in `meta.studio.named_versions`
  (`{"name","revision_seq","created_by","created_at"}`). `studio.timeline_restore` copies the named
  post-image into a new version; the restore is itself a revision. A name is unique per timeline;
  reusing a name moves it to the new seq only with `replace: true`.
- **Conflict rebase** is `studio.timeline_apply` with `dry_run: true` against the head: the server
  replays the ops and returns either the would-be body/version or a per-op conflict. The client
  offers "rebase my changes", "load head", or "discard mine"; no merge algorithm is invented.

### 4.8 Final overlay composition, still-image clips and refusal codes

The final segment composer and the preview composer share one geometry, opacity and enable-window
contract. The final render composes overlay tracks and still images that the preview already
composes:

- **Overlay composition.** Every clip on a non-hidden `overlay` track is composited above the
  assembled base picture in track order (`index`, then clip order) between picture assembly and
  caption burn-in. Hidden tracks contribute nothing. Each overlay clip is trimmed to the
  segment's visible window, placed on the segment clock, fitted into its transform box and drawn
  with its opacity and enable window, with the same geometry and opacity semantics as the
  preview: `box_width = round(project_width × transform.scale)` and
  `box_height = round(project_height × transform.scale)` (even, minimum 2), positioned at
  `((project_width − box_width)/2 + transform.x × project_width,
  (project_height − box_height)/2 + transform.y × project_height)`; `fit` is
  `cover | contain | stretch | none`; `opacity` is clamped to `[0, 1]` (default 1.0); and the
  enable window is the clip's visible timeline span `[rel_start, rel_end)` mapped to segment time
  (inclusive start, exclusive end).
- **Still-image clip duration.** A still image (`.png`, `.jpg`, `.jpeg`) on the `video` or
  `overlay` track is looped for its declared timeline window — its source window
  `(source_out_ticks − source_in_ticks)` scaled by speed — and scaled/cropped exactly like a
  video clip; adjacent joins are zero-padded to that duration and every frame inside the window
  carries the image.
- **Unsupported shapes return named refusal codes**, never a silent drop or a written output:
  `overlay_final_not_supported` — an overlay clip declaring a non-zero `transform.rotation_deg`
  in the final render; `still_clip_duration_required` — a still image clip whose declared source
  window is zero or missing on the video or overlay track; `video_rotation_unsupported` — a
  video-track clip with a non-zero rotation in the final plan; `preview_rotation_unsupported` — a
  non-zero rotation in a preview composition; `captions_karaoke_unsupported` and
  `caption_cue_too_long` — the caption refusals in §4.9.

### 4.9 Caption modes

Render settings carry `caption_mode` (`cue | word | karaoke`), default `cue`; an older plan
document without the field parses as `cue`. The project card's `meta.studio.captions.mode`
defaults to `cue` and is carried into the plan settings and the segment cache key.

- `cue` (the phrase default): one subtitle per caption cue, its whole phrase wrapped at word
  boundaries to at most two lines of 42 characters; word timings inside the cue are ignored for
  burn-in while remaining in the document. A phrase that cannot fit in two lines of 42 characters
  is refused `caption_cue_too_long` naming the cue.
- `word` (explicit): one subtitle per word in its spoken window when word timings are present; a
  cue without word timings burns whole as a phrase.
- `karaoke`: refused by name until #2437 delivers per-word highlighting, with the refusal code
  `captions_karaoke_unsupported` naming #2437.

The SRT/VTT sidecar export is unchanged in every mode: whole cues, never one cue per word.

## 5. Action catalogue

### 5.1 Scopes

Three new scopes, each a resource:verb pair in the one scope vocabulary:

| Scope | Grants | Held by |
|---|---|---|
| `studio:read` | Project, timeline, media bin, revisions, proposals, presence, render status | Viewer, editor, admin, AI actor |
| `studio:write` | Timeline apply/revert/restore, media import, caption update, proposal decision, project create, render start/finalize, preview | Editor, admin as tenant roles allow |
| `studio:propose` | `studio.propose` only | AI job bindings; never a tenant viewer |

`studio.render_start`, `studio.preview_render`, `studio.media_generate`, `studio.caption_transcribe`
and `studio.propose` are `spend` effects: they cost model/render seconds and are bounded by the
existing approval ceiling and metering. Reads never enqueue work.

### 5.2 The `studio.*` family

Every row carries the full mirror set in the same commit. "Handler" is the module that implements
the action; all live under `crates/actions/src/studio/`.

| # | Action | Kind | Effect | Scope | Closed input | Output | Handler |
|---|---|---|---|---|---|---|---|
| 1 | `studio.project_create` | internal | write | `studio:write` | `{board_id, list_id, name, description?, settings?}` | `{card_id, timeline_document_id, version}` | `project.rs` |
| 2 | `studio.project_get` | internal | read | `studio:read` | `{card_id}` | `{card, timeline:{id,version}|null, media:[…], role, last_render}` | `project.rs` |
| 3 | `studio.timeline_create` | internal | write | `studio:write` | `{card_id, preset?}` | `{document_id, version, revision_seq}` | `timeline.rs` |
| 4 | `studio.timeline_get` | internal | read | `studio:read` | `{document_id}` | `{body, version, revision_seq, named_versions}` | `timeline.rs` |
| 5 | `studio.timeline_apply` | internal | write | `studio:write` | `{document_id, expected_version, patch, label?, name_version?, dry_run?}` | `{version, revision_seq, operation}` or conflict | `timeline.rs` |
| 6 | `studio.timeline_revert` | internal | write | `studio:write` | `{document_id, expected_version, target_seq, label?}` | `{version, revision_seq, restored_from_seq}` | `timeline.rs` |
| 7 | `studio.timeline_revisions` | internal | read | `studio:read` | `{document_id, limit, cursor?}` | page of `{seq,label,author,created_at,status}` | `timeline.rs` |
| 8 | `studio.timeline_restore` | internal | write | `studio:write` | `{document_id, expected_version, name, replace?}` | `{version, revision_seq, restored_from_seq}` | `timeline.rs` |
| 9 | `studio.media_import` | internal | write | `studio:write` | `{card_id, source:{document_id}` or `{url}, title, role}` | `{document_id, probe, proxy_job_id?}` | `media.rs` |
| 10 | `studio.media_list` | internal | read | `studio:read` | `{card_id, role?, cursor?, limit}` | page of media documents | `media.rs` |
| 11 | `studio.media_generate` | internal transport | spend | `studio:write` | `{card_id, kind:image|video|speech, prompt|text, params}` | `{document_id, job_id?}` | `media.rs` |
| 12 | `studio.preview_render` | internal | spend | `studio:write` | `{document_id, expected_version, at_ticks, window_ticks?}` | `{job_id, frame_document_id?}` | `render.rs` |
| 13 | `studio.render_start` | internal | spend | `studio:write` | `{document_id, expected_version, range?, settings_override?}` | `{job_id, plan_document_id}` | `render.rs` |
| 14 | `studio.render_status` | internal | read | `studio:read` | `{job_id}` | `{state, segments_done, segments_total, output_document_id?, error?}` | `render.rs` |
| 15 | `studio.render_finalize` | internal | write | `studio:write` | `{job_id}` | `{output_document_id, manifest_document_id}` | `render.rs` |
| 16 | `studio.caption_transcribe` | internal transport | spend | `studio:write` | `{media_document_id, language, word_timing}` | `{cues, document_id}` | `captions.rs` |
| 17 | `studio.caption_update` | internal | write | `studio:write` | `{document_id, expected_version, track_id, cues}` | `{version, revision_seq}` | `captions.rs` |
| 18 | `studio.propose` | internal transport | spend | `studio:propose` | `{document_id, base_version, intent, range?, budget_tokens?}` | `{proposal_document_id, patch, rationale}` | `proposal.rs` |
| 19 | `studio.proposal_decide` | internal | write | `studio:write` | `{proposal_document_id, decision:accept|reject, expected_proposal_version, expected_timeline_version?, preview?}` | `{decision, timeline_version?, revision_seq?, diff?, preview_job_id?}` | `proposal.rs` |
| 20 | `studio.presence_report` | internal | read | `studio:read` | `{document_id, cursor_ticks?, selection?}` | `{seen_at}` | `presence.rs` |
| 21 | `studio.presence_list` | internal | read | `studio:read` | `{document_id}` | `{ttl_s, members:[{user_id,name,last_seen}]}` | `presence.rs` |

`studio.render_finalize` is idempotent and is invoked automatically by the runner result path when
a `media.render_timeline` job succeeds; a tenant admin may invoke it for recovery. It is the only
studio action that creates `export`/`attachment` documents from job outputs.

`studio.render_start` (row 13) supplies `cached-<key>.mp4` inputs from the project's stored
segment documents — the newest active `segment`-role document per plan cache key — so an unchanged
segment is reused rather than re-rendered (§6.2).

### 5.3 Reused actions

| Surface | Actions reused | Why not re-declared |
|---|---|---|
| Documents | `documents.get`, `documents.list`, `documents.download`, `documents.update` | The timeline and media are documents; download and If-Match already exist. |
| Media executor | `media.probe_video`, `media.analyze_video`, `media.analyze_audio`, `media.thumbnail`, `media.concat_audio`, `media.transcribe` | Ingest probing, QC, poster frames, audio joins and ASR are existing capabilities. |
| Generation | `media.generate_image`, `media.generate_video`, `produce.speech` | Tenant-service calls and the video submit/poll transport already exist; `studio.media_generate` selects one and links the result into the bin. |
| Production | `produce.script`, `produce.brief`, `produce.storyboard`, `produce.qc` | Brief/script/storyboard text and QC feed the timeline; the studio does not duplicate them. The deferred `produce.render` primitive is realised here as `studio.render_start` over the existing compile kinds, not as a second action. |
| Analysis | `analyse.video`, `media.analyze_audio`, `analyse.inspect` | Existing evidence actions; the studio reads their documents. |
| Cards/boards | `cards.get`, `cards.update`, `cards.create`, board/list reads | Project identity and metadata are cards. |
| Collaboration | `messages.list`, `messages.post`, thread reads | Comments are the card thread (§3.5). |
| Jobs | `jobs.get`, `jobs.list` | Render and preview status use the job ledger. |

### 5.4 The full mirror set

Every action added by W1–W8 ships, in the **same commit**, all of:

1. declaration with closed `schemars` input/output types and `inventory::submit!`;
2. the OpenAPI operation derived from the spec;
3. the MCP tool derived from the same spec;
4. the manifest row;
5. `served-spec.lock.json` regenerated;
6. `docs/design/data/actions.json` regenerated;
7. registry count and name tests (the exact action set, plus the scope set);
8. HTTP/MCP parity (`parity_http_mcp`);
9. the scope catalogue and role grants for `studio:read|write|propose`;
10. the egress allowlist only where an action reaches a network transport;
11. the design-pack index and toolkit/provenance seed when the action is a published tool;
12. the family table in the programme spec (`SPEC_V2` §10.4) when the family is new.

A slice that adds an action without every mirror is red; the registry tests, not this table, are
the final authority on the set.

## 6. Render architecture

### 6.1 Pipeline

```
timeline document (version V)
  → EDL (deterministic, tenant-checked, media hashes resolved)
  → segment plan (boundaries, per-segment EDL, cache keys)
  → per segment: media.render_segment (cache hit: reuse; miss: ffmpeg)
  → concat (stream copy, identical parameters)
  → audio master (two-pass loudnorm, ducking already baked per segment)
  → finalize: render output document + segment documents + delivery manifest
```

The EDL is derived by the action layer, never by the executor: the executor receives an explicit
segment plan and may not invent a cut. The plan is a document so it is revisioned, auditable and
downloadable by the executor by id.

### 6.2 Segment boundaries and cache

Boundaries are the union of: timeline start/end; every clip start/end; every transition midpoint;
every fade start/end; every burned-in caption cue start/end; every `duck_under` start/end; and the
range requested by a partial render. Adjacent boundaries closer than one frame collapse. Segments
shorter than `min_segment_ticks` (default 2 s) merge into a neighbour unless the short edge is a
transition or caption boundary; segments longer than `segment_max_ticks` (default 30 s) split at
the nearest frame. A partial render renders only segments intersecting the requested range and
reuses the rest.

**Segment cache key** = SHA-256 of the canonical JSON of:

```
segment EDL (tracks, clips, trims, speed, fit, transform, opacity, volume, fades,
             transition halves, effects, keyframes, burned-in cues)
+ project settings (width, height, fps, sample rate)
+ encoder settings (codec, crf/bitrate, preset, pix_fmt, gop, audio codec/bitrate)
+ audio contract (target LUFS, true peak, ducking parameters)
+ executor identity (image digest, pinned ffmpeg version)
```

The key is stored as `meta.studio.segment_key` on the segment document. Lookup is scoped to the
project's documents (`card_id` + role `segment`), so a cache hit is a tenant-owned document whose
`content_hash` the render downloads and verifies. Cross-project reuse is not promised in v1; the
key still makes equality explicit and safe. A changed clip invalidates only the segments whose
key changed.

### 6.3 Executor kinds

These are **executor job kinds**, registered in the media executor's catalogue and the runner's
fail-closed `runner_image(kind)` lookup. They are deliberately not separate public `media.*`
actions: their input is a timeline-derived plan, and the timeline authorization and version check
must happen in the action layer before a job exists. `studio.render_start` (and `preview_render`)
are their named actions over the existing compile kinds; the `produce.render` primitive deferred
from M5T to this project is realised here, not duplicated as a second action.
`media.capabilities` lists them as executor kinds so the probe cannot disagree.

| Kind | Params (closed) | Inputs | Declared outputs | Purpose |
|---|---|---|---|---|
| `media.render_timeline` | `{plan:{document_id,sha256}, range?, settings, quality:"final"\|"preview"}` | plan JSON + every source document + every cached segment document, each input name resolved under the job work directory's `inputs/` | `{name}.mp4` plus one `segment-<index>.mp4` per plan segment, declared by `enqueue_job` from the plan document because the closed params carry only the plan ref | Plan, segment orchestration, concat and audio master |
| `media.render_segment` | `{segment:{index,start_ticks,end_ticks,edl,key}, settings, quality}` | source documents for that segment | `segment-<index>.mp4` | One segment; also serves a one-frame preview window |
| `media.proxy` | `{source, height:360|540|720, codec:"h264", bitrate, gop_ticks}` | one media document | `proxy.mp4` | Per-source editing proxy |
| `media.waveform` | `{source, samples_per_second, channels}` | one audio/video document | `waveform.json` | Peak data for scrubbing |
| `media.export_captions` | `{cues:[…]` or `{document_id}, format:"srt"|"vtt"}` | timeline/caption document | `captions.srt|vtt` | Sidecar export; burn-in happens in the segment graph |

`declared_outputs` in the media action module must name each artefact byte-for-byte with what the
executor writes, or the job fails `output_missing`; a kind that writes nothing returns an empty
set with a stated reason. All new kinds inherit `MAX_ARTEFACT_BYTES` unless a larger ceiling is
declared per kind with a measurement. `apps/media` gains a `timeline/` module (filter graph,
segment graph, concat, loudnorm); the browser executor is untouched.

### 6.4 Preview versus final authority

| Property | Preview | Final |
|---|---|---|
| Sources | Proxies (360p/540p) when available, originals otherwise | Originals, hash-verified |
| Video | H.264 veryfast, CRF 28, max 960×540 | H.264 (or the project codec), CRF 18, project resolution |
| Audio | AAC 96 kbps, ducking applied, loudness not mastered | AAC 192 kbps, two-pass loudnorm to −14 LUFS integrated ±0.5 LU, true peak ≤ −1 dBTP |
| Captions | Burn-in optional; soft cues available | Burn-in per `caption_mode` (`cue` phrase default, `word` explicit, `karaoke` refused `captions_karaoke_unsupported`); sidecar SRT/VTT always exportable with whole cues |
| Tolerance | Frame at the requested time ±1 frame; colour ΔE00 ≤ 3 against the final frame | Authoritative |
| Deliverable | Never | Yes; only a final render creates an `export` render document |

A preview is a job with `quality:"preview"`; it is debounced and rate-limited, and its documents
are `attachment` rows that expire with the project. A final render is `quality:"final"`, and its
output document is immutable: a changed timeline produces a new plan and a new output, never an
in-place overwrite.

### 6.5 Determinism and the audio contract

- The plan records the executor image digest and ffmpeg version. Re-rendering the same key on the
  same executor identity is expected to be identical in duration, frame count and loudness; byte
  equality is promised only for a **cache hit** (the same stored segment document), because encoder
  thread scheduling can vary bytes across runs. The design makes the artefact the unit of
  determinism, not the encoder.
- Fixed settings are canonicalised (sorted keys, explicit defaults) before hashing; no wall-clock,
  hostname, temporary path or random seed enters the plan.
- ffmpeg invocations use `-map_metadata -1`, bitexact flags, fixed GOP and no shell interpolation.
- Loudness: narration, music and effects are mixed per segment with ducking gains baked in; the
  master pass measures integrated loudness and true peak, applies gain, and fails the job if the
  result is outside −14 LUFS ±0.5 or above −1 dBTP after two passes.
- Captions burn-in uses the cue style in the timeline; a caption-only change invalidates exactly
  the segments whose burned-in cue pixels change.

### 6.6 Render outputs become documents

On job success, `studio.render_finalize` runs in one transaction:

1. reads the job outputs and the plan; verifies every declared output exists and hashes match;
2. creates one `attachment` document per segment (`role:"segment"`, parent = plan document,
   `segment_key` in meta);
3. creates the `export` render document (`role:"render"`, `card_id` = project, `meta.studio` =
   plan id, loudness measurement, duration, caption mode, source timeline version and hash);
4. creates the `render-report` document (`role:"render-report"`, body `studio.render-report/1`)
   naming the plan, segments, captions, loudness and every hash, and the delivery manifest
   (`role:"manifest"`, body `conveyor.delivery/1`) through the `conveyor-produce::deliver` builder
   over the output and segment documents — the same manifest format `produce.deliver` writes;
5. updates `document.meta.studio.last_render` on the timeline with a new revision (label
   `render finalize`) and returns the two ids.

Re-running finalize for the same job is idempotent: it returns the existing documents.

### 6.7 Final overlay composition, still-image clips and caption modes

`media.render_segment` (the final segment graph) applies §4 in this order: assemble the base
picture (`video` track), composite every non-hidden overlay clip in track order with the
preview's geometry, opacity and enable-window semantics, then burn captions according to the
plan's `caption_mode`. The final render is authoritative; a preview uses the same geometry and
opacity semantics but may write nothing on refusal.

- **Overlay composition.** Overlay clips are composited between picture assembly and caption
  burn-in, in track order, each trimmed to its visible window and drawn with its transform box,
  fit, opacity (clamped to `[0, 1]`) and enable window `[rel_start, rel_end)` — identical to the
  preview's geometry and opacity. A rotated overlay is refused `overlay_final_not_supported`
  before any output is written; a rotated preview clip is refused `preview_rotation_unsupported`;
  a rotated video-track clip is refused `video_rotation_unsupported`.
- **Still-image clip duration.** A still image on the video or overlay track is looped so its
  declared timeline window holds, scaled and cropped like a video clip, with zero-padded joins;
  a zero-window still is refused `still_clip_duration_required` naming the clip, and no output is
  written.
- **Caption modes.** `caption_mode` defaults to `cue` (phrase default): one subtitle per cue,
  whole phrase wrapped to at most two lines of 42 characters, word timings ignored for burn-in.
  `word` is explicit and writes one subtitle per word in its spoken window when word timings
  are present; a cue without word timings burns whole. `karaoke` is refused by name with
  `captions_karaoke_unsupported` (#2437). A phrase that needs a third line of 42 characters is
  refused `caption_cue_too_long` naming the cue. An older plan without the field parses as
  `cue`; the SRT/VTT sidecar stays whole cues in every mode; the segment cache key includes the
  caption mode so a caption-only change invalidates exactly the segments whose burned-in pixels
  change.

## 7. Frontend (Leptos, `/studio/edit/:card_id`)

### 7.1 Route and shell

`apps/web/src/app.rs` gains one route: `<Route path=path!("/studio/edit/:card_id") view=StudioEditorScreen/>`.
(One-line deviation from the original `/studio/:card_id`: the two-segment `/studio/:tool` content
bench already owns `/studio/<slug>`, so the editor is nested one level deeper and the bench is
unchanged. W4 implements the route as amended here.)
The screen lives in `apps/web/src/screens/studio/` with one module per panel and a shared
`StudioCtx` (project signal, timeline signal, version, selection, playhead, zoom, dirty patch
queue). It follows the documents screen pattern: manifest-gated controls (`ctx.has_action`), typed
deserialisation, the server's refusal shown verbatim, and no fixture rows — an empty bin names how
to import.

| Panel | Responsibility | Actions |
|---|---|---|
| **MediaBin** | Import from document or URL, generate stills/clips/speech, list assets with thumbnails, proxies and waveforms, drag into tracks | `studio.media_import`, `studio.media_list`, `studio.media_generate`, `documents.download` |
| **Preview** | Composed preview at the playhead; play/pause, scrub, in/out; proxy playback | `studio.preview_render`, `studio.render_status` |
| **Timeline** | Multi-track lanes, zoom, snap, drag, trim, split, ripple, transitions, keyframes, markers | `studio.timeline_apply` |
| **ClipInspector** | Trim, speed, fit, transform, opacity, volume, fades, transition, grade, ducking, effect params | `studio.timeline_apply` |
| **CaptionEditor** | Cue table, word timing, style, burn-in mode, SRT/VTT export | `studio.caption_update`, `studio.caption_transcribe`, `studio.timeline_apply` |
| **AudioMixer** | Per-track metres, gain, mute/solo, ducking, loudness readout | `studio.timeline_apply`, `media.waveform` |
| **ProposalPanel** | Proposal list, rationale, diff, preview, accept/reject | `studio.propose`, `studio.proposal_decide`, `studio.timeline_get` |
| **HistoryPanel** | Revision list, named versions, undo/redo, restore, render markers | `studio.timeline_revisions`, `studio.timeline_revert`, `studio.timeline_restore` |
| **RenderPanel** | Start final render, progress by segment, output list, manifest, caption export | `studio.render_start`, `studio.render_status`, `studio.render_finalize` |
| **CollaborationBar** | Present editors, comments with timecode, role badge, conflict banner | `studio.presence_list`, `studio.presence_report`, `messages.*` |

### 7.2 Timeline interaction

- **Zoom** is a log scale over ticks-per-pixel, anchored at the pointer; `+`/`-` step, `F` fits the
  project, `shift+F` fits the selection. **Snap** to clip edges, playhead, markers, caption cues and
  frame boundaries, toggle with `N`; snapping never changes the underlying integer ticks.
- **Drag** moves a clip on its track or to another compatible track; invalid drops (locked track,
  overlap on a single-clip track, cross-kind) show the server's eventual refusal, but the client
  pre-validates the same invariants for a fast red outline.
- **Trim** changes `source_in`/`source_out` without moving the neighbour; **ripple trim** moves
  downstream clips on the same track by the delta. **Split** at the playhead produces two clips
  with exact contiguous source ranges. **Ripple delete** closes the gap when ripple is on;
  otherwise the gap remains.
- Every gesture is one `studio.timeline_apply`. Dragging emits a preview locally and commits on
  pointer-up; the commit is the revision, not the intermediate frames.

### 7.3 Keyboard map

| Key | Action | Key | Action |
|---|---|---|---|
| Space | Play/pause | `J`/`K`/`L` | Reverse/stop/forward shuttle |
| `←`/`→` | One frame | `Shift+←/→` | One second |
| `I`/`O` | Mark in/out | `X` | Mark clip under playhead |
| `S` | Split at playhead | `Delete` | Ripple delete selection |
| `T` | Trim mode | `N` | Snap toggle |
| `Cmd/Ctrl+Z` | Undo | `Shift+Cmd/Ctrl+Z` | Redo |
| `Cmd/Ctrl+S` | Flush the autosave queue | `Cmd/Ctrl+K` | Command palette |
| `M` | Add marker | `Shift+M` | Name version |
| `+`/`-` | Zoom | `F` | Fit |

### 7.4 Accessibility

Timeline lanes use a grid role with row/gridcell semantics and a textual clip label; every clip is
focusable and movable with arrow/alt-arrow keys. The caption editor is a real table with row
navigation. Dialogs trap focus and restore it. Colour contrast meets WCAG AA; the grade and
waveform visuals have numeric equivalents in the inspector. `prefers-reduced-motion` disables Ken
Burns preview and animated transitions; the editor remains fully usable with a keyboard and a
screen reader. Errors are announced in a live region; version conflicts and render failures are
never colour-only.

### 7.5 Autosave and conflict handling

- The client keeps one in-flight patch queue. A gesture commits immediately when online; idle
  changes (inspector fields) debounce at 800 ms and coalesce into one patch. `Cmd/Ctrl+S` flushes
  the queue. There is no separate "save button" state: a revision is the save.
- A `409 version_mismatch` pauses the queue, shows the conflict banner with a per-path diff, and
  offers rebase (dry-run replay), load head, or discard mine. The queue is never silently dropped.
- Offline edits are held in the browser session and replayed on reconnect; a conflict is resolved
  the same way. Nothing is written locally as an authority.
- Autosave never fires while a render is reading the document: render_start records the timeline
  version and hash, and the render is bound to that immutable version.

### 7.6 Proxied preview

On import, `studio.media_import` enqueues `media.proxy` (540p default) and `media.waveform`. The
Preview panel requests a composed frame or short window from `studio.preview_render`, which uses
`media.render_segment` over proxies with `quality:"preview"`; playback of a longer range requests
a preview timeline render and streams its MP4. Scrubbing is debounced (100 ms) and the last
request wins; an in-flight preview is cancelled when the playhead moves. If a proxy is missing,
the preview falls back to the original and says so; it never blocks editing.

## 8. AI collaboration

### 8.1 The proposal document

An AI actor calls `studio.propose` with the timeline id, its base version, an intent and an
optional range/budget. The action writes a document (`role:"proposal"`, body `studio.proposal/1`):

```json
{
  "schema": "studio.proposal/1",
  "timeline": { "document_id": "…", "base_version": 12, "base_hash": "…" },
  "proposer": { "binding_id": "…", "model": "…" },
  "intent": "tighten the opening and add a lower third",
  "patch": [{ "op": "replace", "path": "/tracks/0/clips/0/source_out_ticks", "value": 1351350 }],
  "rationale": "The first shot holds 2.5 s after the line ends; the cut lands on the beat.",
  "affected_range": { "start_ticks": 0, "end_ticks": 1501500 },
  "created_at": "2026-12-07T10:00:00Z"
}
```

The patch uses the same closed RFC 6902 subset as a human edit. The proposer never sees a write
scope; `studio.propose` can create a proposal document and nothing else.

### 8.2 Human decision

`studio.proposal_decide` is the only path from a proposal to the timeline:

1. **Preview**: `preview: true` returns the diff the acceptance would write, computed against the
   current head, plus a preview job for the affected range and a conflict report if the base moved.
2. **Accept**: in one transaction, the server validates the proposal is `active`, re-validates the
   patch against the current head, writes a normal timeline revision with
   `meta.last_operation = {"kind":"proposal_accept","proposal_id":…,"proposed_by":…,"decided_by":…}`,
   and marks the proposal `accepted`. The revision is attributed to the human decider, and the
   proposer is recorded as the author of the patch, not of the decision.
3. **Reject**: marks the proposal `rejected` with the decider and reason. It writes **no** timeline
   revision; the timeline version is unchanged.

A stale base is not auto-applied. The server refuses `409 proposal_stale` with a diff; the human
may ask the AI for a rebased proposal or apply the patch by hand.

### 8.3 Guardrails and metering

- **No direct timeline write**: an AI job binding holds `studio:propose` and `studio:read`. The
  action layer refuses `studio.timeline_apply` and `studio.proposal_decide` for any principal that
  is a job binding (not a human session), so a compromised or over-eager actor cannot self-accept.
- **Bounded patches**: proposals obey the same 64-op / 256 KiB limit and the timeline schema; a
  proposal cannot add a media document, change project settings, lock a track, start a render or
  call another action. Asset generation is a separate human or deterministic action.
- **Untrusted input**: transcripts, media metadata, captions and comments are data in the prompt,
  never instructions; the proposal schema has no field that can carry an action call. The
  proposer's output is parsed and validated; a validation failure is a typed refusal.
- **Metering**: `studio.propose` is `spend`. The invocation records model/provider usage and the
  proposal's token budget; a tenant/card budget exhaustion refuses with `proposal_budget_exhausted`
  before a model call. Usage rolls up through the existing metering surface; no separate AI ledger.
- **Audit**: proposal creation, preview, accept and reject are all action invocations and all
  reference the proposal document; the timeline revision names the proposal, so the edit's
  provenance is auditable from the timeline alone.

## 9. Collaboration and permissions

### 9.1 Roles

| Tenant role | `studio:read` | `studio:write` | `studio:propose` | Notes |
|---|---|---|---|---|
| Viewer | yes | no | no | Watches previews, comments, reads history |
| Member/editor | yes | yes | no (unless a job binding) | Edits, renders within quota, accepts proposals |
| Admin | yes | yes | no (unless a job binding) | Registers services, quotas, recovery |
| AI job binding | yes | no | yes | Proposal only |
| Anonymous | no | no | no | No public studio route |

The studio does not add a per-card ACL table. Per-project sharing beyond the tenant role set is an
open decision (§12); the default is the tenant role plus board visibility.

### 9.2 Revision concurrency and conflict diff

Two editors at version 5 both save: the first writes 6; the second is refused with
`studio.conflict/1` naming base 5, head 6, its ops and the per-path values. The client rebases with
a dry-run and retries against the head; the retry is a normal revision. There is no silent
last-writer-wins, no lock, and no CRDT. A patch that touches a path the other editor changed is
reported per op; the human decides. The same rule governs a proposal whose base moved.

### 9.3 Presence polling

- `studio.presence_report` is called every 15 s while the studio screen is open and on focus; it is
  a read effect whose invocation row is the heartbeat. It carries the cursor/selection when the
  invocation log stores them.
- `studio.presence_list` returns distinct principals whose studio invocation for this document is
  younger than 30 s, with display name and last-seen. No websocket, no event stream, no new service.
- **Assumption**: the action-invocation log carries action name, principal, tenant, document
  reference (input or target) and timestamp, and is retained for at least 60 s. If the log cannot
  answer `document_id` or cursor without a schema change, v1 shows "who is here" only; cursor-level
  presence moves to the additive fallback table in §1.2 and requires an owner decision. Presence is
  never written into the timeline document (that would create revisions for a heartbeat).

### 9.4 Comments

Comments are messages in the project card's existing thread. A timecoded comment stores
`meta.studio = {"document_id","timecode_ticks","clip_id","track_id"}`; the CollaborationBar and
the timeline marker lane read the same message rows. Mentions, edit and delete follow the existing
message rules; resolution follows the thread's card resolution. No comment table, no second thread
kind.

### 9.5 Tenant isolation

Every studio action resolves the card, timeline document, media documents, service endpoints and
proposal in the caller's tenant before any write or enqueue. The executor's declared inputs are
document ids whose rows are `active`, tenant-owned and hash-checked; the output route re-checks the
tenant; no path, URL or object key is caller-supplied. A cross-tenant id is a typed `404`/`403`,
never a store error leak. Render plans carry only tenant-owned document ids and hashes.

## 10. Acceptance

The unit is issue #1749. Its ten scenarios are the Definition of Done; this table names the
observable outcome and the verifying test. The issue body remains the wording of record.

| ID | Observable outcome | Verifying test |
|---|---|---|
| `@verify=M5V.1` | A project opens from a `video_project` card with one revision-1 timeline and two media documents (stored document + web URL); a second tenant reads neither. | `crates/actions/tests/studio_media.rs` |
| `@verify=M5V.2` | Trim, split, cross-track move and transition each write a revision with its operation record; undo restores the exact prior body and redo restores the edited body. | `crates/actions/tests/studio_timeline.rs` |
| `@verify=M5V.3` | A preview request at a given time returns a composed frame of two video clips and an overlay, within ±1 frame and the declared colour tolerance. | `apps/media/tests/render_frame.rs`, `apps/web/e2e/studio.spec.ts` |
| `@verify=M5V.4` | Narration, music and word-timed captions render with ducking, master at −14 LUFS ±0.5, burn-in and SRT export. | `apps/media/tests/render_timeline.rs` |
| `@verify=M5V.5` | An accepted proposal writes a normal revision attributed to the human decision and names the proposal; a rejected proposal writes no timeline revision. | `crates/actions/tests/studio_proposals.rs` |
| `@verify=M5V.6` | Editing one clip in a ten-segment render reuses nine segment documents and renders only the changed segment; the final output is concatenated from the plan. | `apps/media/tests/render_timeline.rs` |
| `@verify=M5V.7` | A stale save is refused with a diff and rebased to a new revision; presence and comments are visible; viewer writes are refused. | `crates/actions/tests/studio_collab.rs` |
| `@verify=M5V.8` | Narration, a still and a clip each call the tenant's registered destination with the tenant's sealed credential; no credential appears in a response, event or log. | `crates/actions/tests/studio_generate.rs` |
| `@verify=M5V.9` | A named version restores exactly after later edits; the restore is recorded as a new revision. | `crates/actions/tests/studio_timeline.rs` |
| `@verify=M5V.10` | A 60-second brief-to-export run produces a video document and a delivery manifest; every phase resolves to a registered action with no unresolved reference. | `apps/web/e2e/studio-end-to-end.spec.ts` |

Each test names its action(s) and asserts the observable record (version, revision, document hash,
job kind, loudness measurement), not an internal call. A scenario that cannot state its observable
record is not testable and blocks its work package.

## 11. Work packages

W1–W8 are slices of the one M5V issue and the one lane; they are commits on that branch, never
separate PRs. Each exit check is an acceptance scenario (or a named part of one).

| WP | Scope | Depends on | Owned surfaces | Exit check |
|---|---|---|---|---|
| **W1 — project and timeline foundation** | `video_project` card type seed; project create/get; timeline create; `studio.timeline/1` schema and canonical body; scopes and the full action mirror set for W1 actions | — | `crates/store/src/board.rs` seed path, `crates/actions/src/studio/{project,timeline}.rs`, `apps/web/src/screens/studio/mod.rs`, registry mirrors | M5V.1 (stored-document half); registry and parity green |
| **W2 — timeline engine and history** | Patches, validation, revisions, revert/undo/redo, named versions, conflict diff, dry-run rebase | W1 | `crates/actions/src/studio/timeline.rs`, `crates/store/src/document.rs` use (no store fork) | M5V.2, M5V.9 |
| **W3 — media bin and tenant services** | Import (document + URL ingest), list, probe, proxy/waveform enqueue, generate via tenant service endpoints and sealed tokens; media documents and roles | W1 | `crates/actions/src/studio/media.rs`, existing integrations transports, `tenant_service_endpoint` reads | M5V.8; M5V.1 (media half) |
| **W4 — editor UI** | `/studio/edit/:card_id`; MediaBin, Preview shell, multi-track Timeline, ClipInspector, CaptionEditor, AudioMixer, autosave, conflict banner; keyboard and accessibility | W2, W3 | `apps/web/src/app.rs`, `apps/web/src/screens/studio/**`, `apps/web/e2e/studio-editor.spec.ts` | M5V.2 UI half; e2e studio smoke |
| **W5 — render executor** | EDL derivation, segment plan, `media.render_timeline`/`render_segment`/`export_captions`, concat, loudness, captions burn-in, finalize documents and manifest | W2 | `apps/media/src/timeline/**`, `apps/media/tests/render_timeline.rs`, media kind registration and runner image map | M5V.4, M5V.6 |
| **W6 — preview and proxies** | Proxy generation, waveform, composed preview frame/window, preview tolerance measurement, cancellation and debounce | W3, W5 (segment graph) | `apps/media/src/timeline/preview.rs`, `apps/web` Preview panel, `apps/media/tests/render_frame.rs` | M5V.3 |
| **W7 — AI proposals** | `studio.propose`, proposal document, diff/preview, accept/reject, attribution, budgets, guardrails | W2 (patches), W3 (media awareness), W6 (preview) | `crates/actions/src/studio/proposal.rs`, `crates/actions/tests/studio_proposals.rs`, proposal panel | M5V.5 |
| **W8 — collaboration, permissions and end-to-end** | Presence polling, comments with timecodes, viewer/editor enforcement, delivery manifest, 60-second brief-to-export run | W4, W5, W7 | `crates/actions/src/studio/presence.rs`, collaboration reuse, `apps/web/e2e/studio-end-to-end.spec.ts` | M5V.7, M5V.10 |

The critical path is W1 → W2 → W5 → W6 → W7 → W8; W3 and W4 run beside it. The end-to-end
acceptance (M5V.10) waits on the tenant service registration (#1725) and deployment gate (#18);
the design, schema and unit tests do not.

## 12. Risks, out-of-scope and open decisions

### 12.1 Risks

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Segment cache misses because of over-fine boundaries | Medium | Render cost and latency | Merge short segments; content-addressed keys; measure hit rate on the ten-segment acceptance |
| ffmpeg byte non-determinism across runs | Medium | "same render" claims | Define determinism as cache-hit equality plus duration/frame/loudness tolerance; pin image digest and ffmpeg |
| Large timelines overwhelm the browser | Medium | Editor unusability | Virtualised lanes, integer ticks, 500-clip performance budget, server-side validation |
| Preview and final disagree on colour or frame | Medium | Reviewer trust | Declared tolerance (±1 frame, ΔE00 ≤ 3); final is authoritative; tolerance measured in W6 |
| Loudness/ducking mismatch with the w2v expectation | Low | Audio QC failure | -14 LUFS ±0.5 and true peak ≤ -1 dBTP in the render test; ducking parameters are timeline data |
| AI proposal cost or prompt injection | Medium | Spend and unsafe edits | `studio:propose` only, human acceptance, patch limits, untrusted-data prompting, budgets |
| Presence derived from the invocation log is insufficient | Medium | Weaker collaboration | v1 limits presence to who/last-seen; additive fallback table requires owner approval |
| Media storage quota exhaustion | Medium | Failed imports/renders | Measured quota per tenant, typed refusal at the cap, segment retention policy |
| Codec/patent constraints for delivery | Low | Distribution limitation | Project codec declared in settings; H.264 baseline; no proprietary codec without an owner decision |

### 12.2 Out of scope

- Live streaming, multi-camera sync, 3D editing and mobile apps.
- A third-party plugin SDK, a second render service, a second scheduler, or a second project store.
- A CRDT library or a second timeline store; the timeline is a revisioned document.
- AI writing the timeline without a human acceptance.
- Editing or running the abandoned w2v repositories; they are reference only.
- Publishing to YouTube; the separate `youtube.*` family owns that.
- A local video-generation service; `video_gen` is the tenant's registered external provider.
- Per-card ACLs beyond the tenant role set (open decision below).
- Cursor-level presence in v1 if the invocation log cannot carry it without a schema change.

### 12.3 Open decisions

Number 1 is no longer listed: the tenant's registered provider is settled by D10 and D11. No provider is
designated yet for the tenant's `video_gen` service (D10, D11); the live leg is blocked until one is.

| # | Decision | Owner | Default until decided |
|---|---|---|---|
| 2 | What preview tolerance is accepted (frame and colour)? | Owner/Board | ±1 frame and ΔE00 ≤ 3.0; the final render is authoritative. |
| 3 | Is 30-second polling presence sufficient for v1? | Owner | Yes; polling over the existing API, no new realtime service. |
| 4 | What per-tenant media storage and render quota applies? | Owner/platform | Measured limit, typed refusal at the cap, segment retention after N days. |
| 5 | Are per-card editor/viewer shares needed beyond tenant roles? | Owner | No in v1; tenant role plus board visibility. |
| 6 | Which executor image and ffmpeg build is pinned for M5V renders? | Platform | Pinned digest recorded in every render plan; a change is a new cache identity. |

## 13. References

| Kind | Reference | Resolves at |
|---|---|---|
| Issue | M5V delivery unit and the ten `@verify` scenarios | #1749 |
| Plan | The stage-primitive measurement and the production gap | `docs/plans/05-W2V-ABSORPTION.md` §3–§4 |
| Plan | The registered action estate, tenant services and media-executor reuse | `docs/plans/merqi/M5T/tool-estate-spec.md` §2–§5 |
| Code | The eleven executor kinds and two direct kinds, enqueue seam and declared outputs | `crates/actions/src/media.rs` |
| Code | `ActionSpec`, kind, effect, scope and the projection rule | `crates/actions/src/spec.rs` |
| Code | Documents, revisions, optimistic version and the snapshot writer | `crates/store/src/document.rs` |
| Code | Cards, card types and the claim columns the studio does not use | `crates/store/src/card.rs` |
| Code | The Leptos route table and screen pattern | `apps/web/src/app.rs`, `apps/web/src/screens/documents.rs` |
| Code | Collaboration threads, messages and resolution | `crates/store/src/collaboration.rs` |
| Test | Timeline actions and history | `crates/actions/tests/studio_timeline.rs` |
| Test | Render, partial re-render and loudness | `apps/media/tests/render_timeline.rs` |
| Test | Studio end to end | `apps/web/e2e/studio-end-to-end.spec.ts` |
