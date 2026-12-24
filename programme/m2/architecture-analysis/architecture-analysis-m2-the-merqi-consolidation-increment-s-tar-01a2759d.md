---
document_id: "01a2759d-1b79-7099-8ca6-95be00acad55"
version: 1
title: "Architecture analysis — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "architecture-analysis"
published_at: "2026-12-14T17:48:37.493584+00:00"
---

# Architecture analysis — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), ADM phase A, tranche 14, track `merqi`.
The analysis exists to justify one target architecture for the whole merqi capability before any
implementation unit is claimed (owner direction D6).

## Current state

- M1 supplies the measured inventory and the signed disposition register by reference
  (`docs/plans/merqi/M1/`, including `capability-inventory.md`, `disposition-register.md`,
  `duplication-map.md`, `procedure-inventory.md`, `benefit-baselines.md`).
- The live record carries one approved delivery contract, `01a26100-44bd-70f7-bd43-3d1701600ed8`
  (phase F, `live`, approved 2026-12-10), and eleven typed artefact rows for M2: four approved v2
  (stakeholder map 9 entries, drivers 16, requirements 15, solution concept 16), three draft
  (capability map 183 entries; client surfaces; content-run orchestration), and four superseded
  v1 rows.
- The published set document `01a26f72-4526-7471-9cbc-bc4944b823bb` records phase/plateau
  A–B / PSA and the five v2 artefact entries; the three HLD-phase artefacts sit at phase B/C.
- `docs/plans/merqi/M2/` is empty in this worktree: the analysis and design pack the brief
  requires has not landed as files, so the record is the only complete source.

## Options considered

- **One fabric versus a second stack.** Chosen: the content capability runs on the conveyor
  primitives — projects, work packages, processes, procedures, runs, documents, knowledge and
  tenant `service_endpoint` rows. No second scheduler, run store, provider store, secret store
  or event bus (contract `orchestration.invariant`).
- **Reuse existing action families versus new families.** Chosen: reuse `analyse.*` (9),
  `media.*` (19), `produce.*` (9), `decks.*` (1), `youtube.*` (10), `webscraper.*` (2) and the
  rest; genuine gaps are typed units (#2105–#2112, #2121, #2122, fabric-run, #1749).
- **Runtime dependency versus input-only.** Chosen: the four source repositories (sales,
  marketing, growth, Twenty) are read-only inputs; zero calls, schemas, deployments or
  credentials (D4). Twenty and growth default to no and reopen only on a measured M1 case.
- **One design versus three.** Chosen: one design covers M5A, M5B and M5C (owner decision
  2026-12-10); the full video studio is M5V on #1749.
- **Video/render in v1 versus deferred.** Chosen: in v1 through the tenant-registered external
  provider and `media.generate_video` delivered by M5T; `produce.render` deferred to M5V under
  CR-M5T-004 (D10 amendment, 2026-12-06).

## Risks

- A second scheduler or run table creeping in through an implementation shortcut — checked by
  the contract invariant and the fabric-run gap unit.
- The video provider is not designated, so the live transport leg is NOT-RUN — checked at the
  M5T registration; a missing provider is a typed refusal, never a guess.
- YouTube publishing remains credential-gated — checked at the publish unit.
- The capability map is still draft (183 entries), so coverage of every M1 row by exactly one
  family owner is asserted but not approved.
- Fresh-agent validation (M2.5) and the owner implementation decision are absent; without them
  the paused design is not a build authority.
- Budget crossing is only safe if every `captures_usage` action passes `enforce_run_budget`
  (D9/D45); a bypassing action would be a contract deviation.

## Dependency map

| Relation | Target | Evidence |
|---|---|---|
| needs | M0 | M2 `meta.depends_on`; the M0 definition set is the blueprint input |
| needs (brief) | M1 | the measured current state and signed drops |
| blocks | M3, M4, M5A, M5B, M5C | no delivery project starts without a live contract and the owner decision (D6) |
| related | M6 | only if M1 confirms an autonomy-governance gap the design cannot close |
| gap units | #2105–#2112, #2121, #2122 | actions/completeness gaps named in the contract body |
| studio | #1749 (M5V) | video studio W3–W8; `produce.render` deferred under CR-M5T-004 |
