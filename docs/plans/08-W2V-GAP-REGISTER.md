# 08 — W2V gap register: the ten gaps and the six unowned units

This plan extends `05-W2V-ABSORPTION.md`; it does not replace it. Plan 05 holds the disposition of
the legacy components and the production layer. This document holds the **measured** difference
between the legacy media product's feature surface and what conveyor carries across main and the
active lanes, and it specifies the six features that have no owner.

**Purpose.** Give every remaining legacy media feature exactly one disposition — owned by an issue,
unowned unit `U#`, or deployment configuration — so no session re-derives the gap set inside a
branch. The `U#` sections seed the issue drafts under `docs/plans/w2v-gap/issues/`.

**Authority.** Owner direction 2026-12-07: find every w2v feature still missing and specify the
units. Measured 2026-12-07 against the legacy frontend and orchestrator surfaces, from conveyor
`main@29229dce`, `issue/1725@b4243559`, `issue/1804@494338f2`, `lane/studio-tools@62dd11e2`,
`issue/1749@13df7f74` and `issue/1802@9310cdb0`.

## 1. Measured coverage

Condensed from the gap input. "State" is measured on the ref named; a row is not evidence of a
merged `main` state unless it says `main`.

| Capability | State | Ref | Measured evidence |
|---|---|---|---|
| Runs lifecycle: cancel/resume/nudge/retry, pause/checkpoints, regenerate, SSE events | implemented | `main@29229dce` | run surface and worker lifecycle; SSE events |
| Storyboard panels, scenes, versions, draft-from-brief | implemented | `issue/1804@494338f2` | #1804 storyboard surface |
| Voice preview, narration track, per-line VO | implemented | `issue/1804@494338f2` | #1804 storyboard surface |
| Public (unauthenticated) recording | implemented | `main@29229dce` | `apps/media/src/browser`, `media.record_browser` |
| Gherkin runner | implemented | `main@29229dce` | `apps/media/src/browser`, `media.run_gherkin` |
| HTML render | implemented | `main@29229dce` | `apps/media/src/browser`, `media.render_html` |
| Compile / concat / thumbnail / probe | implemented | `main@29229dce` | `apps/media/src/ffmpeg`; `media.compile_video`, `media.concat_audio`, `media.thumbnail`, `media.probe_video` |
| Video/audio measurement, OCR | implemented | `main@29229dce` | `crates/actions/src/media.rs`; `media.analyze_video`, `media.analyze_audio`, `media.ocr` |
| Deck rendering | implemented | `main@29229dce` | `crates/deck`; `decks.render` (plan 05 §7) |
| Web design / redesign | implemented | `issue/1725@b4243559` | #1725 produce/analyse surface |
| Site/brand/content analysis, report, inspect, assess | implemented | `issue/1725@b4243559` | #1725 `analyse.*` |
| Production family `produce.*` | implemented | `issue/1725@b4243559` | #1725 produce surface; not on `main` |
| Usage/metering, tenant admin, members/roles | implemented | `main@29229dce` | tenancy and metering surfaces |
| Provider slots / BYO provider keys | implemented | `main@29229dce`, `issue/1725@b4243559` | `services.rs`; #1725 provider surface |
| YouTube publish / OAuth / channel | implemented | `main@29229dce` | publish surface |
| Studio UI shell | implemented | `lane/studio-tools@62dd11e2` | #studio shell |

## 2. The ten gaps

Ordered product-critical first, as measured. A gap with no owner becomes one of the six units.

| # | Gap | Disposition |
|---|---|---|
| 1 | Multi-track timeline editor (trim/split/ripple/undo) | **owned by #1749** — design `docs/plans/merqi/M5V/video-editor-design.md` |
| 2 | Captions/subtitles (timing, burn-in/overlay, SRT/VTT) | **delivered by #1823** — the `/studio/captions` pane over #1819's `media.captions` pipeline (U1) |
| 3 | Authenticated browser recording | **delivered by #1802** — `produce.walkthrough` and the `apps/media` record executor (merged 2026-12-10, PR #1938) |
| 4 | Music library, audio bed/mix, ducking | **delivered by #1820** — the `music.*` library, the run's bed and the ducked compile; the `/studio/music` pane (U2) |
| 5 | Review inbox (needs-review queue, dismiss, 24 h reminder) | **delivered by #1821** — the needs-review queue, dismiss and the 24 h reminder (U3) |
| 6 | Timecoded annotations on run stages (CRUD, open→applied/dismissed) | **delivered by #1822/#1823** — `annotations.*`, `0159_run_annotation.sql`, the studio video pane's live panel (U4) |
| 7 | Storyboard branches and three-way merge (root/sibling) | **delivered by #1953** — `storyboards.fork/branches/diff/merge`; the client screen by **#2064 P7** (the storyboard review screen's branches panel, both clients) |
| 8 | App-review flow (mobile capture → assess → report) | **owned by #1992** — the capture/assessment/report chain, PR #2025 in the queue |
| 9 | Course assembly executor | **data delivered by #1725** (the sixteen blueprints, `unresolved.json` `= []`); the catalogue by #2064 (`produce.blueprints`) and the **executor by #2064** (`produce.run`; owner decision 2026-12-10 builds the primitive over the S13 workflow engine). The parameterised M5A–M5C flows remain gated by M2 (D8/D10) |
| 10 | Generated-video live leg | **deployment config** — video_gen endpoint; M5T S10; no code unit |
| — | Studio content-family surfaces: the captions pane, the annotations panel and the completeness sweep | **delivered by #1823** — `apps/web/e2e/studio-families.json` assigns every §1/§2 family to a pane, an owning unit or a deployment disposition; `apps/web/e2e/studio.spec.ts` sweeps it |

## 3. The six unowned units

Every unit below is a **seed**, not an issue: the issue body (DoR, Gherkin `@verify` per scenario,
typed dependencies, per-scenario DoD) is drafted under `docs/plans/w2v-gap/issues/`. UML models are
authored under `docs/plans/w2v-gap/`; a BPMN draft exists only where the feature is a human process.
All artefact paths are **to create**.

### U1 — Captions/subtitles pipeline

- **Story seed.** As a producer, I want timed captions exported as SRT/VTT and optionally burned
  into the video, so that a published video is accessible and reviewable without a second tool.
- **In:** transcribe/storyboard text → a caption document with per-shot timing → SRT/VTT export →
  optional overlay/burn-in in `media.compile_video` (`apps/media/src/ffmpeg`).
- **Out:** word-level timing, multi-language translation, caption editing UI beyond text/offset.
- **Nearest capability.** Storyboard per-shot text on `issue/1804@494338f2`; the ffmpeg executor
  `apps/media/src/ffmpeg` (`media.compile_video`) on `main@29229dce`.
- **Depends.** related: #1804 (the text source). acceptance-blocked-by: none — see risk R1.
- **Artefacts (to create).** UML `docs/architecture/w2v-gap/models/w2v-gap.uml.json` — the captions sequence; BPMN — none (no human process beyond the caption review); issue draft `docs/plans/w2v-gap/issues/U1-captions.md`.
- **Note.** The legacy `captions.srt` route is the parity target; the ASR host returns text only.

### U2 — Tenant music library, audio bed and ducking

- **Story seed.** As a tenant producer, I want a rights-attested music library and a ducked audio
  bed, so that a video carries licensed music under the narration without manual mixing.
- **In:** tenant music CRUD with a rights attestation; attach a track to a run; ducking driven from
  the narration track in compile (`media.concat_audio` / `media.compile_video`).
- **Out:** rights *verification* (the attestation is a recorded human claim, risk R2); stem
  separation; the timeline editor's audio UI (#1749 owns it).
- **Nearest capability.** `apps/media/src/ffmpeg` audio/compile executors on `main@29229dce`;
  `produce.*` on `issue/1725@b4243559`.
- **Depends.** related: #1749 (consumes the mixed track), #1725 (produce path), #1804 (the narration/VO track the ducking keys to).
- **Artefacts (to create).** UML `docs/architecture/w2v-gap/models/w2v-gap.uml.json` — the music sequence; BPMN — none (no human process beyond the attestation); issue draft `docs/plans/w2v-gap/issues/U2-music-library.md`.

### U3 — Review inbox

- **Story seed.** As a reviewer, I want a needs-review queue with dismiss and a 24 h reminder, so
  that no deliverable waits unseen and stale items leave the queue.
- **In:** queue read; dismiss; 24 h reminder through the existing schedule/notification seam; the
  reviewed artefact linked from the item.
- **Out:** the review *content* (critique/findings are `analyse.*` on #1725); approval semantics
  (`approvals.decide` remains the decision surface).
- **Nearest capability.** `crates/actions/src/control/approvals.rs` (`approvals.request/decide`)
  and the schedule seam declared at `docs/plans/00-INDEX.md` §S13 (`schedules.upsert`).
- **Depends.** related: #1804 (reviewed artefacts), #1749.
- **Artefacts (to create).** UML `docs/architecture/w2v-gap/models/w2v-gap.uml.json` — the inbox sequence; BPMN `docs/architecture/w2v-gap/review-and-annotation.bpmn` (the review/annotation process); issue draft `docs/plans/w2v-gap/issues/U3-review-inbox.md`.

### U4 — Timecoded annotations on run stages

- **Story seed.** As a producer, I want to annotate a run stage at a timestamp with an
  open→applied/dismissed lifecycle, so that feedback is actionable and its resolution is auditable.
- **In:** CRUD on annotations bound to a run/stage and timestamp; lifecycle transitions; list by
  run/stage.
- **Out:** the run viewer itself (runs lifecycle exists on `main@29229dce`); the storyboard
  annotation UI (U5/#1804 territory).
- **Nearest capability.** The runs lifecycle and stage I/O surface on `main@29229dce`; there is no
  annotation table today.
- **Delivered (#1822).** `annotations.create/list/update/apply/dismiss` over `run_annotation`
  (`0159_run_annotation.sql`, tenant RLS); a timecode validates against the run's own successful
  `media.probe_video` `duration_seconds`; the studio video pane's panel drives the family; its
  e2e is `annotation-8`.
- **Depends.** related: #1749 (the M5V timeline consumes the pointer), #1802 (recorded video stages are a timecode source); #1804's board notes are out of scope.
- **Artefacts (to create).** UML `docs/architecture/w2v-gap/models/w2v-gap.uml.json` — the annotations sequence; BPMN `docs/architecture/w2v-gap/review-and-annotation.bpmn` (the review/annotation process); issue draft `docs/plans/w2v-gap/issues/U4-timecoded-annotations.md`.

### U5 — Storyboard branches and three-way merge

- **Story seed.** As a producer, I want to branch a storyboard, edit each branch and three-way
  merge a root and sibling branch, so that alternative cuts are explored without losing the base.
- **In:** branch create/list, edit on a branch, three-way merge (root/sibling) with conflict
  reporting; extend #1804's panels/versions surface.
- **Out:** the timeline editor (#1749); the storyboard panels/versions that #1804 already builds
  (this unit adds only branching and merge).
- **Nearest capability.** #1804's storyboard surface on `issue/1804@494338f2` — the extension
  point; its action module is named there.
- **Depends.** **blocked-by: #1804** (the surface must land first). related: #1749.
- **Artefacts (to create).** UML `docs/architecture/w2v-gap/models/w2v-gap.uml.json` — the branches sequence; BPMN — none (algorithm, not a process); issue draft `docs/plans/w2v-gap/issues/U5-storyboard-branches-merge.md`.

### U6 — App-review flow

- **Story seed.** As an app owner, I want a mobile-app capture, an assessment and a report, so that
  an app release can be reviewed with the same evidence pipeline as a site.
- **In:** capture the app (public recording / supplied media), `analyse.*` assessment,
  `produce.*` report; one run with the review deliverable.
- **Out:** the legacy app-inspection service — **owner ruling 2026-11-15 (plan 04 §7.1, plan 05
  §2) deferred it outright**; this unit composes existing actions and must not resurrect it (risk
  R3).
- **Nearest capability.** `analyse.*` and `produce.*` on `issue/1725@b4243559`;
  `apps/media/src/browser` recording on `main@29229dce`; #1802 is the authenticated-browser
  analogue.
- **Depends.** related: #1725, #1802. acceptance-blocked-by: #1725 (the `produce.*` live leg).
- **Artefacts (to create).** UML `docs/architecture/w2v-gap/models/w2v-gap.uml.json` — the app-review sequence; BPMN — none (capture→assess→report is an automatic flow); issue draft `docs/plans/w2v-gap/issues/U6-mobile-app-review.md`.

## 4. Sequencing

Under the four-lane WIP cap (owner 2026-12-07, `03-DELIVERY.md` § CI budget), recommend:
**U1 → U3 → U4 → U2 → U5 → U6**. U1 is product-critical and independent; U3/U4 are self-contained
reads over surfaces already on `main`; U2 follows the compile path; U5 waits on #1804; U6 waits on
#1725's `produce.*`. At most two of these lanes open alongside the four active lanes, and none is
claimed before the cap admits it (`board.py --claim-check`).

## 5. Risks

- **R1 — ASR has no word timing.** The transcription host returns text only, so captions are
  **per-shot**, not word-timed. A U1 scenario must accept shot-level timing; a word-timed
  acceptance would be unachievable without a different ASR.
- **R2 — Music rights attestation.** The platform records a tenant's attestation; it cannot verify
  a licence. U2's acceptance is the recorded attestation and its refusal when absent, never a legal
  claim.
- **R3 — App-inspector absorptions.** The app-inspection service is deferred by owner ruling
  (plan 05 §2). U6 composes `analyse.*`/`produce.*`; any device-level inspection is a new owner
  decision, not an implicit scope.
- **R4 — Unmeasured paths.** The #1804 storyboard module and #1725 `produce.*` symbols are cited by
  branch, not yet by `path:symbol` on `main`; verify each at the issue baseline.
- **R5 — Public repository.** No private repository name, host or address may enter this register
  or the issue drafts; `scripts/ci/no-private-refs.sh` is a merge gate (plan 05 convention).

## 6. Deliberately out of scope

- **#1749 and #1802** — the timeline editor and authenticated browser recording; owned, and U6 consumes recording, never duplicates it.
- **#1725 estate internals** — the `produce.*`/`analyse.*` implementation and its provider slots;
  U6 consumes the family, it does not redesign it.
- Legacy tenancy/admin surfaces beyond the measured coverage table (offboarding, signups, service
  lab) — no measured conveyor gap is recorded for them here; they are not silently absorbed.

## 7. Re-measure

The branch refs are the measurement. Correct a row in the same PR that moves its branch (plan 05
§6). A closed unit leaves a `delivered by #N` row in §2.
