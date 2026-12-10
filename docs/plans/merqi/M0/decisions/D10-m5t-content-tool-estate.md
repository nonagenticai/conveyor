---
document: merqi/M0-decisions/D10-m5t-content-tool-estate
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D10 — M5T: the content tool estate

> Amended in part by D11 (the video editing studio; `produce.render` is deferred to M5V). D11 is
> carried on the M5V lane (#1749) and lands with that lane's PR; this record and the register note
> it as in flight until then.

## Context

D6 made one full capability design (M2) the gate for every implementation unit, and D7/D8 split the content capability into M5A–M5C, to be built after M2 and the owner's implementation decision. On 2026-12-06 the owner gave a new direction: the content tool estate is built now, before M5A–M5C, as a full SAFe delivery project. The measured state supports it: the production actions are largely absent, `produce.script` sends no service credential, no video service exists on the estate's GPU hosts, the platform has no `/tts/` or `/asr/` forward route for the conveyor app, and the w2v mappings describe video provider shapes but hold no credentials or transport.

## Decision

**Decided by the owner, 2026-12-06.**

1. **M5T is a delivery project — the content tool estate.** It delivers the production, analysis, asset/QC/delivery, video and website tool actions, the per-tenant service endpoint registry and the platform exposure. `produce.render` is deferred to the M5V video-editing-studio project (#1749) under CR-M5T-004 (owner, 2026-12-07); CR-M5T-004 also records the asset-phase reuse binding. It is delivered **before** M5A, M5B and M5C. Those three keep their D8 outcomes and boundaries and **consume M5T**; they are not re-scoped, and M5T does not implement their flows.
2. **Video/render is in v1.** D7's exclusion of video/render is superseded in part: `media.generate_video` is in the M5T delivery, and `produce.render` is deferred to the M5V video-editing-studio project (#1749) under CR-M5T-004 (owner, 2026-12-07). Real tenants use tenant-registered external video providers; no local video service is deployed or claimed, and the live leg is recorded blocked until a provider or service is designated.
3. **Website review/redesign tools are in the first delivery.** The website blueprint family resolves to `analyse.*` and `produce.redesign`/`produce.deliver` actions in M5T, ahead of M5C's flow and document deliverables. D7's documents-only output rule stands.
4. **Per-tenant service credentials are a conveyor capability.** The resolution order is **tenant row → deployment environment (`CONVEYOR_EXTERNAL_<SERVICE>_URL`) → `unconfigured`**; credentials are sealed per tenant per service and are write-only. The w2v repositories are reference input only — no runtime dependency, no edit, no registration migration.
5. **The authorisation and the D6 supersession.** The owner's 2026-12-06 direction authorises #1725 and runs the full implementation as a full SAFe project: all `merqi-proposed` artefacts, the ADR register, evidence and closure. D6's "no implementation before M2" is superseded in part **for M5T only**: M5T's build is authorised by this decision. M5A–M5C remain gated by M2 and the owner's implementation decision.

## Consequences

- M5T carries its own brief, inception, architecture analysis/design, SoAW, contract request, compliance review, WBS, baseline, registers, change control, stories, acceptance, DoR/DoD, evidence and closure — the full SAFe artefact set.
- D8's sequence becomes M5T first; M5A–M5C consume the tool estate and keep their own outcomes, acceptance and benefits.
- D7's video exclusion is partially withdrawn; its scope, analysis and documents-only rules otherwise stand. D6 continues to gate M5A–M5C.
- The w2v worktrees and branches are abandoned; no w2v repository is edited, deployed or registered. The migration is capability-level (the primitive actions), not a line-by-line port.
- The platform exposure (`/tts/` and `/asr/` forward routes, conveyor-tenant licence tuples) is a required prerequisite in the estate repositories, not part of the conveyor diff.
- Video needs a tenant-registered external provider or a designated service; until then the contract test uses a stub and the live claim is blocked, never faked.

## Evidence

- Owner direction, 2026-12-06 (this session): build now as a full SAFe project; one work package, one PR; platform URLs and conveyor-tenant licences; video via external providers.
- Measured 2026-12-06: no video service on the estate's GPU hosts; `produce.still`, `produce.render`, `produce.qc` and the `unresolved.json` blueprint phases absent; `produce.script` sends no credential; `/tts/` and `/asr/` forward rules absent and their licence tuples bound to w2v/speech; `/image-gen/` exposed for the conveyor app.
- `D6-design-first-delivery.md`, `D7-content-capability-scope.md`, `D8-three-content-projects.md`.
- #1725 (the claimed unit) and the M5T execution plan.

## Alternatives

- **Keep D6's gate: design M5T in M2 and build later** — rejected by the owner's 2026-12-06 direction; the tool estate is the prerequisite the content projects consume.
- **Keep video out (D7)** — rejected in part: video is in v1 via external providers; no local service claim.
- **Deliver the website tools inside M5C** — rejected: M5C consumes them; the first delivery carries the tools.
- **Migrate w2v modules line by line or depend on w2v at runtime** — rejected: capability-level migration, no runtime dependency.
- **One project with M5A–M5C** — rejected: D8's split stands; M5T precedes the three.

## Links

- `D6-design-first-delivery.md`
- `D7-content-capability-scope.md`
- `D8-three-content-projects.md`
- `D9-autonomous-content-and-budget.md`
- `../../M5T/adr-register.md`
- `../../M5T/tool-estate-spec.md` (the M5T architecture design, delivered later on this lane)
