---
document: merqi/M7/retirement-parity
version: 1
status: draft
project: M7
category: acceptance
owner: release-manager
reviewer: SRO
review_date: 2027-01-15
---

# M7 acceptance — a retired w2v service has measured capability parity (M7.1)

Status: **draft — prepared parity method and evidence plan.** This document is the local verify
target for M7.1 (`acceptance/programme/M7.toml`). Its presence satisfies the M7.1 presence check
only; **no service has been retired by M7 and no parity measurement has been executed**. The M1
drop register (9 rows) is unsigned (`signature: pending`), the M7 project row is draft, and
video/render retirement waits on the M5V render path (D10, CR-M5T-004). Every live clause is
live-pending. No owner, `approved_by` or approval row is written here (separation of duties).

## Scenario (M7.1)

From `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`:

> **M7.1 — a retired w2v service has measured capability parity.** Given a service proposed for
> retirement, when the parity check runs, then every used capability it served is reachable in
> conveyor, and the retirement is recorded with its evidence.

## Current measured state

- **The project is draft and gated on the content projects.** `seed/programme.json` records M7
  `status: "draft"`, `meta.measured_status: "proposed"` (top-level `measured_status` is null), `meta.depends_on` M3, M4, M5A, M5B, M5C; the
  brief declares blocked-by M5A, M5B, M5C. `docs/plans/merqi/M1/drop-register.md` lists nine
  recommended drop rows (DR-01–DR-09), every signature `pending`; a drop means not carried into
  conveyor (D4), not that a running old application is changed. `docs/plans/merqi/M1/disposition-register.md`
  carries 107 rows (77 keep, 4 refactor, 9 drop, 17 reuse).
- **The legacy inventory exists.** `docs/plans/merqi/M1/capability-inventory.md` measures 50
  actions in the six content/production families, 16 committed blueprints, 70 phases and 30 w2v
  reference surfaces (§2, §3, §5). `docs/plans/merqi/M1/drop-register.md` maps each drop row to
  its disposition; `docs/plans/05-W2V-ABSORPTION.md` and `docs/plans/08-W2V-GAP-REGISTER.md`
  record the absorption dispositions and remaining gaps.
- **One historical retirement is recorded, for dead deployments only.**
  `docs/evidence/2026-11-16-w2v-retirement.md` records that 17 namespace Deployments were `0/0`
  with no pod and 16 Services were removed, keeping data/PVs/secrets; `studio.nonagentic.ai`
  returned 404 and `w2v.nonagentic.ai` 308 after reconcile. That is evidence of removing dead
  deployments, not measured capability parity for any live v1 service.
- **The acceptance verify records exist without a parity verdict.**
  `docs/plans/merqi/M5A/acceptance/audio.md`, `docs/plans/merqi/M5A/acceptance/budget.md`,
  `docs/plans/merqi/M5B/acceptance/qc.md`, `docs/plans/merqi/M5B/acceptance/research.md`,
  `docs/plans/merqi/M5C/acceptance/review-report.md` and
  `docs/plans/merqi/M5C/acceptance/redesign-spec.md` are acceptance verify records marked
  live-pending; no M5A–M5C retirement parity record exists yet.
- **The video/render boundary.** D10 (`docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md`)
  defers `produce.render` to M5V (#1749) under CR-M5T-004; a video/render service is retired by
  M7 only when the M5V render path measures parity (`docs/plans/merqi/M5V/video-editor-design.md`).

## Prepared parity method (per service)

1. **Inventory used capability.** Enumerate the capabilities a proposed service actually served,
   with read-only usage evidence (calls, rows, logs) taken from the source access the owner
   supplies. An inaccessible source is a blocker, not a substitute `unverified` claim (D4).
2. **Map to the conveyor replacement.** For each used capability, name the registered conveyor
   action or procedure that replaces it. The prepared map from the drop register is below; it is
   a plan derived from M1/05/08, **not** a measured parity result.
3. **Run the parity check.** Exercise the conveyor replacement end to end on the candidate
   build, capture the command, commit, timestamp and output, and compare the observable outcome
   with the legacy capability.
4. **Record the retirement.** Only when every used capability is reachable in conveyor does the
   owner sign the drop-register row; the retirement is recorded with its evidence, followed by
   the release receipt and live probe (M7.3).

| Drop row | Component (M1) | Prepared conveyor replacement (map only) |
|---|---|---|
| DR-01 | the Studio SPA | no conveyor surface proposed (out of programme); `apps/web` and the walk carry the client surfaces |
| DR-02 | app-inspection service | deferred outright by owner ruling 2026-11-15; no replacement claimed |
| DR-03 | image/video generation fan-out service | external HTTP model hosts; `media.generate_image` (`crates/actions/src/integrations/imagegen.rs:255`) and `media.generate_video` (`crates/actions/src/integrations/video.rs:204`) |
| DR-04 | video-publish operation (w2v) | `youtube.*` in `crates/actions/src/youtube.rs` |
| DR-05 | website-redesign service | `analyse.*` (`crates/actions/src/analysis/`) and `produce.redesign` (`crates/actions/src/produce/redesign.rs`) |
| DR-06 | six predecessor microservices | archived; subsumed by the site-analysis and content families (`crates/actions/src/analysis/`, `crates/actions/src/produce/script.rs`) |
| DR-07 | shared Python library of the w2v stack | dissolved into existing crates; no destination of its own |
| DR-08 | the orchestrator (scheduler, run store, API) | procedures and project types over the existing run engine (`crates/produce/blueprints/`, `crates/produce/src/manifest.rs`); no second scheduler |
| DR-09 | thin speech fan-out service | `produce.speech` and `media.transcribe` (`crates/actions/src/integrations/audio.rs`) |

## Sources

- `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`
- `docs/plans/merqi/M0/decisions/D2-w2v-scope.md`
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
- `docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md`
- `docs/plans/merqi/M1/capability-inventory.md`
- `docs/plans/merqi/M1/disposition-register.md`
- `docs/plans/merqi/M1/drop-register.md`
- `docs/plans/merqi/M5A/acceptance/audio.md`
- `docs/plans/merqi/M5A/acceptance/budget.md`
- `docs/plans/merqi/M5B/acceptance/qc.md`
- `docs/plans/merqi/M5B/acceptance/research.md`
- `docs/plans/merqi/M5C/acceptance/review-report.md`
- `docs/plans/merqi/M5C/acceptance/redesign-spec.md`
- `docs/plans/merqi/M5V/video-editor-design.md`
- `docs/plans/05-W2V-ABSORPTION.md`
- `docs/plans/08-W2V-GAP-REGISTER.md`
- `docs/evidence/2026-11-16-w2v-retirement.md`
- `crates/actions/src/integrations/imagegen.rs`
- `crates/actions/src/integrations/video.rs`
- `crates/actions/src/youtube.rs`
- `crates/actions/src/analysis/`
- `crates/actions/src/produce/redesign.rs`
- `crates/actions/src/produce/script.rs`
- `crates/actions/src/integrations/audio.rs`
- `crates/produce/blueprints/`
- `crates/produce/src/manifest.rs`
- `seed/programme.json`

## Evidence status

The M1 inventory, drop register (unsigned), absorption and gap plans, M5A–M5C acceptance verify
records and the historical dead-deployment retirement evidence exist in the repository at this
revision. No parity check was run for any service in this record, no drop-register row was
signed and no service was retired.

## Live clauses

| Clause | State |
|---|---|
| A service proposed for retirement has every used capability it served measured reachable in conveyor | live-pending |
| The parity check runs against a deployed conveyor build and its evidence is recorded | live-pending |
| The owner signs the drop-register row and the retirement is recorded with its evidence | live-pending |
| A video/render service is considered for retirement only after the M5V render path measures parity | live-pending |
