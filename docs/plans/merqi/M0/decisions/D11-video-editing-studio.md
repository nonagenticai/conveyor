---
document: merqi/M0-decisions/D11-video-editing-studio
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D11 — M5V: the video editing studio

## Context

D7 fixed v1 content creation without video/render, D8 split the content capability into M5A, M5B
and M5C, and D10 brought video into the content tool estate in part (`media.generate_video` and
`produce.render`). D2 left the former Studio SPA out: the orchestrator's role becomes procedures
and project types, not a second scheduler. The measured video path is a set of executor
primitives with no editing surface: the twelve `media.*` actions render whole films, documents
carry revisions but no timeline or operation model, and no studio action or screen exists. On
2026-12-07 the owner gave a new direction: the video-editing studio is a content programme
project of its own, built as a full multi-track NLE over the existing actions and stores.

## Decision

**Decided by the owner, 2026-12-07.**

1. **M5V exists as a content programme project** — the video editing studio — registered under the
   Merqi content programme alongside M5T and M5A–M5C.
2. **D7's video exclusion is superseded for the video-editing studio.** Video/render stays out of
   M5A–M5C's own scope; M5V is where video is edited, rendered and delivered, and it is the
   production vehicle for the video deliverables of M5A and M5B. D7's other rules stand.
3. **D2's "no Studio surface" is amended for M5V.** The studio is a web surface over registered
   actions and the existing stores — not a second orchestrator, scheduler or run service. D2's
   tool-and-procedure direction otherwise stands.
4. **The first build is a full multi-track NLE**: video, overlay, audio, music and caption tracks;
   trim, split, move, ripple, speed, fit and transition edits; preview; partial re-render;
   collaboration; and AI proposals that a human accepts before any timeline write.
5. **Generated media uses the tenant's registered services** — `tts`, `asr`, `image_gen` and
   `video_gen` — through the M5T tenant service registry and its sealed credentials.
6. **No second project, run or render store.** Renders run on the existing media executor, the
   timeline is a revisioned conveyor document, and projects are conveyor cards/work packages.
7. **The design is `docs/plans/merqi/M5V/video-editor-design.md`**, and the build is a dedicated
   multi-agent session including frontend.

## Consequences

- D10 is amended in part: `produce.render` is deferred from M5T to M5V; `media.generate_video`
  stays in M5T as the tenant-facing video tool. M5T's other outcomes are unchanged.
- M5A and M5B keep their outcomes and acceptance; their video deliverables are produced in M5V,
  which they consume.
- D11 authorises #1749's inception, design, registration and the dedicated build; the live and
  end-to-end acceptance wait on the M5T tool estate (#1725) and the deployment gate, and are
  never claimed early.
- The timeline, media bin and render plan are conveyor documents and executor jobs; a new store,
  scheduler or render service would be a deviation, not a design choice.
- AI never writes the timeline directly: an accepted proposal is an ordinary human-attributed
  revision, and a rejected one writes nothing.
- M5V carries its own brief, acceptance (M5V.1–M5V.10), DoR/DoD and evidence; the studio's
  frontend is part of the same delivery.

## Evidence

- Owner direction, 2026-12-07 (this session): M5V exists; the first build is a full multi-track
  NLE; generated media uses the tenant's registered services; no second project/run/render store;
  the build is a dedicated multi-agent session including frontend.
- Measured 2026-12-07 (#1749 current state): the `media.*` executor actions and document
  revisions exist; studio actions, a timeline document category, preview/proxy, proposal actions,
  segment render caching and collaboration are absent.
- `docs/plans/merqi/M5V/video-editor-design.md` (the design this decision commissions).
- `D2-w2v-scope.md`, `D7-content-capability-scope.md`, `D10-m5t-content-tool-estate.md`.

## Alternatives

- **Keep video out of the studio (D7 as-is)** — rejected by the owner's 2026-12-07 direction.
- **Rebuild the former Studio SPA or add a second orchestrator/scheduler** — rejected: D2 stands;
  the studio is a web surface over registered actions and a revisioned document, not a second
  scheduler.
- **Deliver the studio inside M5T** — rejected: M5T delivers tools and credentials; the studio is
  its own project with its own outcomes, acceptance and benefits.
- **A new render service or run/project store** — rejected: renders use the existing media
  executor and the timeline is a revisioned document.
- **AI edits the timeline directly** — rejected: proposals are typed patches; a human accepts,
  and only the acceptance writes a revision.

## Links

- `D2-w2v-scope.md`
- `D7-content-capability-scope.md`
- `D10-m5t-content-tool-estate.md`
- `DECISION-REGISTER.md`
- `../../M5V/video-editor-design.md`
- `../briefs/M5V-video-editing-studio.md`
