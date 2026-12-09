---
document: merqi/M5T-adr-register
version: 1
status: draft
project: M5T
category: adr-register
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# M5T — architecture decision register

## Register

Each row is an architecture decision of record for M5T. D10 is the governing M5T decision and lives in the M0 decision set; the M5T ADRs record the estate's technical choices. A row names its reference, title, date and governing project; the decision text follows under Decisions.

| Reference | Title | Date | Governing project | Status |
|---|---|---|---|---|
| D10 | M5T content tool estate: delivery project, video and website in v1, per-tenant service credentials | 2026-12-06 | M0 (governs M5T) | decided |
| M5T-ADR-001 | Crate layout A: no new crate; compose in `crates/produce`, external declarations in `crates/actions/src/integrations` | 2026-12-06 | M5T | decided |
| M5T-ADR-002 | Platform URLs and conveyor-tenant licences | 2026-12-06 | M5T | decided |
| M5T-ADR-003 | Video via external providers; no local video service | 2026-12-06 | M5T | decided; supersedes D7's video exclusion in part (replacement: D10 §2) |
| D7 | Content capability scope: video/render out of v1 | 2026-12-04 | M0 (governs M5A–M5C) | superseded in part by D10 (2026-12-06) |
| D6 | Design-first delivery: no implementation before M2 | 2026-12-04 | M0 | superseded in part for M5T by D10 (2026-12-06); M5A–M5C remain gated |

## Status and supersession

- `decided` requires an owner answer and a date.
- `superseded` and `superseded in part` name the replacement reference; the superseded text stays readable in its own record.
- D10 supersedes D7's video exclusion in part — replacement: D10 §2, recorded as M5T-ADR-003 — and D6's implementation gate in part for M5T only — replacement: D10 §5. D7's remaining scope and D6's gate for M5A–M5C stand.
- No M5T ADR is superseded as at 2026-12-06. M5T-ADR-001 confirms the existing ADR 0007: model servers stay remote HTTP hosts and conveyor owns the client and compose code.

## Decisions

### D10 — M5T content tool estate

Date 2026-12-06. Governing project M0; applies to M5T. M5T is the content tool estate, delivered before M5A–M5C, which keep their D8 outcomes and consume it. Video/render is in v1 and the website review/redesign tools are in the first delivery. Per-tenant service credentials resolve tenant row → deployment environment → `unconfigured`, with w2v as reference only and no runtime dependency. The owner's 2026-12-06 direction authorises #1725 as a full SAFe project and supersedes D6's implementation gate for M5T only. Record: `../../M0/decisions/D10-m5t-content-tool-estate.md`.

### M5T-ADR-001 — Crate layout A: no new crate

Date 2026-12-06. Governing project M5T. External service declarations live in `crates/actions/src/integrations/` (`video.rs` is the one new named transport); model-backed compose logic is a pure module in `crates/produce` (the `script.rs` pattern); the executor stays `apps/media`; dependencies stay within the existing reqwest/serde set. No vendor SDK, no Python service, no external repository.

### M5T-ADR-002 — Platform URLs and conveyor-tenant licences

Date 2026-12-06. Governing project M5T. Tenants use `https://api.nonagentic.ai/<service>`. The platform exposure adds the `/tts/` and `/asr/` forward routes and widens their licence tuples to the `conveyor` app; licences are registered for the conveyor tenant with a short-expiry metered token; conveyor creates no second mint or secret store.

### M5T-ADR-003 — Video via external providers

Date 2026-12-06. Governing project M5T. `video_gen` is tenant-registrable (URL plus sealed token) and real tenants use external providers (Kling/Runway/Veo/Seedance/Sora). `media.generate_video` is the one new named transport (submit → poll → result). No local video service exists or is deployed; the contract test uses a stub and the live leg is recorded blocked until a provider or service is designated. Supersedes D7's video exclusion in part.

## Links

- `../../M0/decisions/D10-m5t-content-tool-estate.md`
- `../../M0/decisions/D6-design-first-delivery.md`
- `../../M0/decisions/D7-content-capability-scope.md`
- `../../M0/decisions/D8-three-content-projects.md`
- `../../M0/decisions/DECISION-REGISTER.md`
- `tool-estate-spec.md` (the M5T architecture design, delivered later on this lane)
