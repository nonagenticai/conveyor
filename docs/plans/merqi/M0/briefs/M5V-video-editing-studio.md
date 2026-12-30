---
document: merqi/briefs/M5V-video-editing-studio
version: 1
status: draft
project: M5V
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5V — Video editing studio

## Outcome

A tenant's video work runs in the conveyor web app as a full multi-track non-linear editor — media
bin, video/overlay/audio/music/caption tracks, trim/split/ripple edits, preview, AI proposals a
human accepts, partial re-render and collaboration — with every render on the existing media
executor and every generated asset on the tenant's own registered service. The timeline is a
revisioned conveyor document, AI never writes it without human acceptance, and M5V is the
production vehicle for the video deliverables of M5A and M5B (D11).

**Owner ruling, 2026-12-30** (`M5V-VIDEO`, `docs/plans/architecture/owner-decisions-2026-12-30-m5v-video.md`):
M5V makes videos. No provider is designated yet for the tenant's `video_gen` service (D10, D11).
Generating new footage is refused as `unconfigured` when the tenant has no `video_gen` registration or
no sealed credential for it; editing, mixing, captioning, rendering and exporting do not use that
service.

## Boundary

**In:** a studio project opened from a card, holding one revisioned timeline document and a media
bin of tenant documents; video, overlay, audio, music and caption tracks with trim, split, move,
ripple, speed, fit and transition operations and exact undo/redo; proxy preview and scrubbing to a
requested time; the audio mix under the loudness contract with ducking; word-timed captions that
burn in and export as SRT; typed AI timeline proposals with a human accept/reject and no direct AI
write; a render plan, a full render and partial re-render on the existing media executor;
collaborative presence, comments and conflict diff; tenant-resolved `tts`, `asr`, `image_gen` and
`video_gen` through the M5T service registry and sealed credentials; the design
`docs/plans/merqi/M5V/video-editor-design.md` and the named acceptance tests.

**Out:** live streaming, multi-camera sync, 3D and mobile apps; a third-party plugin SDK; a second
render service, scheduler, project store or run store; a CRDT library or a second timeline store
(the timeline is a revisioned document); AI writing the timeline without a human acceptance;
editing or running the abandoned w2v repositories (reference only); publishing to YouTube (the
`youtube.*` family stays separate); a local video-generation service (`video_gen` is the tenant's
registered external provider); the M5A, M5B and M5C flows, which consume M5V; private hostnames,
repository slugs or credentials.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/actions/src/media.rs` — the twelve executor actions | which primitives render, probe, transcribe, analyse and compose today, and which are reused unchanged by the studio? |
| `apps/media/src/ffmpeg/` and `apps/media/src/browser/` — the executor kinds | how does a render job run on the existing executor, and what must be added for a timeline EDL rather than a whole film? |
| `crates/store/src/document.rs` — documents and revisions | what is the revision model the timeline document extends, and how are named versions and restores recorded? |
| `apps/web/src/app.rs` and `apps/web/src/screens/` — the Leptos route table | where does the studio screen mount, and what is the existing screen and component pattern? |
| `crates/actions/src/produce/` — the production family and compose transport | which composition and provenance shapes are reused for timeline patches and render manifests? |
| the M5T tenant service registry (`service_endpoint.*`) and its sealed credentials | how do `tts`, `asr`, `image_gen` and `video_gen` resolve tenant row → deployment default → unconfigured? |
| `docs/plans/05-W2V-ABSORPTION.md` §3–§4 | what does the stage-primitive measurement fix, and where is the production gap the studio closes? |
| `docs/SPEC_V2.md` §10.4–§10.5 | which action families and UI additions does the spec require for a new surface? |
| `docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md` and `D11-video-editing-studio.md` | what does the tool estate deliver, and what does D11 authorise for the studio? |

## Inception units

`analysis` (the measured action, store, screen and render gap, with the stage-primitive measurement
as the starting point) and `architecture` (the video-editor design: timeline document and operation
model, action vocabulary, executor and render plan, preview/proxy, collaboration, tenant services
and security).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| acceptance-blocked-by | #1725 | the end-to-end and live scenarios use the M5T registered tools and tenant service endpoints; the inception, design and registration proceed now |
| related | #1290 | the programme backlog rollup and native parent |
| related | #1513 | the M0 programme registration this project joins |

Blocker: none for the inception, design and registration — only the live and end-to-end acceptance
waits on #1725.

## Acceptance

```gherkin
Feature: the video editing studio

  @verify=M5V.1
  Scenario: a video project opens with a timeline and a media bin
    Given a tenant member on a board with a video project card
    When the studio opens the card and imports a stored document and a web URL
    Then the project returns one timeline document at revision 1 and two media documents
    And a second tenant can read neither document

  @verify=M5V.2
  Scenario: a multi-track edit is persisted, undone and redone
    Given a timeline with video, audio and caption tracks
    When the editor trims a clip, splits it, moves a clip to another track and applies a transition
    Then each operation writes a timeline revision with its operation record
    And undo restores the exact prior body and redo restores the edited body

  @verify=M5V.3
  Scenario: the preview composes two clips and an overlay at a requested time
    Given a timeline with two video clips and an overlay
    When the editor requests a preview frame at a given time
    Then a proxy render job returns a frame showing the composed layers
    And the frame is within the design's declared preview tolerance

  @verify=M5V.4
  Scenario: narration, music and captions mix to the loudness contract
    Given a narration track, a music bed and word-timed captions
    When the timeline is rendered
    Then ducking lowers the music under narration
    And the master measures -14 LUFS within the declared tolerance
    And the caption track burns in and exports as SRT

  @verify=M5V.5
  Scenario: an accepted proposal is an ordinary revision and a rejected one writes nothing
    Given a timeline and an AI actor
    When the AI proposes a cut and the human previews the diff and accepts it
    Then the accepted patch writes a normal timeline revision attributed to the human decision
    When the AI proposes a second cut and the human rejects it
    Then no timeline revision is written for the rejection

  @verify=M5V.6
  Scenario: editing one clip re-renders only the affected segments
    Given a rendered timeline with ten segments
    When one clip changes
    Then the render plan reuses the nine unchanged segment artefacts
    And only the changed segment is rendered again
    And the final output document is produced from the concatenation

  @verify=M5V.7
  Scenario: a stale save is refused with a diff and rebased
    Given the same timeline open in two editors at revision 5
    When the first editor saves revision 6
    And the second editor saves a patch against revision 5
    Then the second save is refused with a conflict and a diff
    And the second editor rebases and saves revision 7
    And presence and comments are visible to both

  @verify=M5V.8
  Scenario: generated media uses the tenant's service and sealed token
    Given a tenant that registered tts, image_gen and video_gen endpoints and tokens
    When the editor generates narration, a still and a clip
    Then each call goes to the tenant's destination with the tenant's sealed credential
    And no credential appears in a response, event or log

  @verify=M5V.9
  Scenario: a named version restores exactly after later edits
    Given a timeline with a named version "approved cut"
    When the editor applies further edits and restores the named version
    Then the timeline body equals the named version
    And the restore is recorded as a new revision

  @verify=M5V.10
  Scenario: a 60-second multi-track deliverable is produced from brief to export
    Given a video project brief and tenant-registered media services
    When the AI drafts, the human edits, captions and mixes, and the render runs
    Then a 60-second video document and its delivery manifest are produced
    And every phase resolves to a registered action with no unresolved reference
```

Verify: `crates/actions/tests/studio_media.rs` — M5V.1
Verify: `crates/actions/tests/studio_timeline.rs` — M5V.2
Verify: `apps/media/tests/render_frame.rs` and `apps/web/e2e/studio.spec.ts` — M5V.3
Verify: `apps/media/tests/render_timeline.rs` — M5V.4
Verify: `crates/actions/tests/studio_proposals.rs` — M5V.5
Verify: `apps/media/tests/render_timeline.rs` — M5V.6
Verify: `crates/actions/tests/studio_collab.rs` — M5V.7
Verify: `crates/actions/tests/studio_generate.rs` — M5V.8
Verify: `crates/actions/tests/studio_timeline.rs` — M5V.9
Verify: `apps/web/e2e/studio-end-to-end.spec.ts` — M5V.10

## Capabilities

Solution architecture, Rust delivery, media and browser pipelines, frontend (the Leptos studio UI),
collaboration and permissions, data modelling and rolling migrations, tenant services and
licensing, end-to-end acceptance.

## Plan

`docs/plans/merqi/M5V/video-editor-design.md` is the architecture design and WBS W1–W8, delivered
on #1749's lane. M5V runs as a dedicated multi-agent build including frontend: inception and design
(this brief and the design), then the P1–P8 slices — project/media/timeline, multi-track editing
and history, preview/proxies, audio/music/captions, AI proposals, render and partial re-render,
collaboration, and tenant services — and the end-to-end deliverable. D11 authorises the build; the
live and end-to-end scenarios wait on #1725 and the deployment gate, and are never claimed early.
M5V is enabling only: it is the production vehicle for M5A/M5B video deliverables and claims no
benefit of its own.
